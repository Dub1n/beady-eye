//! Optional, private audit of material viewer claims, not tracker writes.
use crate::collect::omo::{Activity, ExecutionState, PresenceState};
use crate::config::Config;
use crate::model::snapshot::Snapshot;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::path::Path;

const MAX_CLAIMS: usize = 8192;
const MAX_LINE: usize = 16384;

#[derive(Default)]
pub(super) struct Observations {
    written: BTreeMap<(String, String), Value>,
    file: Option<(u64, u64)>,
}

fn private_archive(path: &Path, append: bool) -> Option<File> {
    let parent = path.parent()?;
    if !path.is_absolute() || parent.canonicalize().ok()? != parent {
        return None;
    }
    // SAFETY: geteuid has no arguments or memory preconditions.
    let uid = unsafe { libc::geteuid() };
    for directory in parent.ancestors() {
        let meta = fs::symlink_metadata(directory).ok()?;
        if !meta.is_dir()
            || (meta.uid() != uid && meta.uid() != 0)
            || (meta.mode() & 0o022 != 0 && meta.mode() & 0o1000 == 0)
        {
            return None;
        }
    }
    let file = OpenOptions::new()
        .read(!append)
        .create(append)
        .append(append)
        .mode(0o600)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(path)
        .ok()?;
    let meta = file.metadata().ok()?;
    (meta.is_file() && meta.uid() == uid && meta.nlink() == 1 && meta.mode() & 0o077 == 0)
        .then_some(file)
}

/// A bounded tail can identify positive changes, never prove their absence.
pub(super) fn recent_changes() -> BTreeMap<(String, String), chrono::DateTime<chrono::Utc>> {
    let Some(path) = std::env::var_os("BDI_BEADS_LIFECYCLE_ARCHIVE") else {
        return BTreeMap::new();
    };
    let Some(mut file) = private_archive(Path::new(&path), false) else {
        return BTreeMap::new();
    };
    const TAIL: u64 = 256 * 1024;
    let Ok(meta) = file.metadata() else {
        return BTreeMap::new();
    };
    let end = meta.len();
    let start = end.saturating_sub(TAIL);
    let mut tail = Vec::new();
    if file.seek(SeekFrom::Start(start)).is_err()
        || file.take(end - start).read_to_end(&mut tail).is_err()
    {
        return BTreeMap::new();
    }
    changes_in_tail(&tail, start != 0)
}

fn changes_in_tail(
    tail: &[u8],
    starts_mid_file: bool,
) -> BTreeMap<(String, String), chrono::DateTime<chrono::Utc>> {
    use chrono::{DateTime, Utc};
    let mut changes: BTreeMap<_, DateTime<Utc>> = BTreeMap::new();
    let mut lines = tail.split_inclusive(|byte| *byte == b'\n');
    if starts_mid_file {
        lines.next();
    }
    for line in lines.filter(|line| line.ends_with(b"\n") && line.len() <= MAX_LINE) {
        let Ok(row) = serde_json::from_slice::<Value>(line) else {
            continue;
        };
        if row["version"].as_u64() != Some(1)
            || row.get("kind").is_some()
            || !matches!(row["operation"].as_str(), Some("create" | "update"))
        {
            continue;
        }
        let (Some(project), Some(bead), Some(revision)) = (
            row["project"].as_str(),
            row["beadId"].as_str(),
            row["trackerUpdatedAt"].as_str(),
        ) else {
            continue;
        };
        let Ok(revision) = revision.parse::<DateTime<Utc>>() else {
            continue;
        };
        changes
            .entry((project.to_owned(), bead.to_owned()))
            .and_modify(|previous| *previous = (*previous).max(revision))
            .or_insert(revision);
    }
    changes
}

fn observed_worker_axes(
    activity: Option<&Activity>,
) -> (Option<ExecutionState>, Option<PresenceState>) {
    activity
        .filter(|a| !a.outdated)
        .map_or((None, None), |a| (a.worker_execution, a.worker_presence))
}

impl Observations {
    pub(super) fn record(&mut self, cfg: &Config, snapshot: &Snapshot) {
        let Some(path) = std::env::var_os("BDI_BEADS_LIFECYCLE_ARCHIVE") else {
            self.written.clear();
            self.file = None;
            return;
        };
        let Some(mut file) = private_archive(Path::new(&path), true) else {
            return;
        };
        let Ok(meta) = file.metadata() else { return };
        let identity = Some((meta.dev(), meta.ino()));
        if self.file != identity {
            self.written.clear();
            self.file = identity;
        }
        let roots: BTreeMap<_, _> = cfg
            .read()
            .filter(|project| project.database.is_none())
            .filter_map(|project| Some((project.name.as_str(), project.path.canonicalize().ok()?)))
            .collect();
        let mut current = BTreeMap::new();
        for node in snapshot.trees.iter().flat_map(|tree| &tree.beads) {
            let Some(root) = roots.get(node.project.as_str()) else {
                continue;
            };
            let Some(project) = root.to_str() else {
                continue;
            };
            let key = (project.to_owned(), node.id.clone());
            if current.contains_key(&key) || current.len() >= MAX_CLAIMS {
                continue;
            }
            let a = node.activity.as_ref();
            let (observed_execution, observed_presence) = observed_worker_axes(a);
            let claim = json!({
                "version": 1,
                "kind": "viewer-observation",
                "project": project,
                "beadId": node.id,
                "status": node.status,
                "issueType": node.issue_type,
                "trackerUpdatedAt": node.updated_at,
                "trackerRevisionId": node.metadata.get("bdiLifecycleRevision"),
                "assignee": node.assignee,
                "attemptId": a.and_then(|a| a.attempt_id.as_ref()),
                "coordinator": a.and_then(|a| a.coordinator.as_ref()),
                "childSession": a.and_then(|a| a.child_session.as_ref()),
                "taskId": a.and_then(|a| a.task_id.as_ref()),
                "state": a.map(|a| a.state),
                "activityObserved": a.is_some(),
                "sourceObservedAt": a.and_then(|a| a.observed_at),
                "fresh": a.and_then(|a| a.fresh),
                "outdated": a.is_some_and(|a| a.outdated),
                "execution": node.execution_state(),
                "presence": a.map(|a| a.presence_state()),
                "observedWorkerExecution": observed_execution,
                "observedWorkerPresence": observed_presence,
                "coordinatorPresence": a.and_then(|a| a.coordinator_presence),
                "assigned": node.assigned(),
                "live": node.agent_live(),
                "displayReady": a.is_some_and(|a| a.acceptance_ready && !a.outdated),
            });
            if self.written.get(&key) != Some(&claim) {
                let mut row = claim.clone();
                row["at"] = json!(snapshot.generated_at);
                let Ok(mut bytes) = serde_json::to_vec(&row) else {
                    continue;
                };
                bytes.push(b'\n');
                // One append; never continue a partial record into another writer's line.
                if bytes.len() > MAX_LINE
                    || !matches!(file.write(&bytes), Ok(n) if n == bytes.len())
                {
                    continue;
                }
            }
            current.insert(key, claim);
        }
        self.written = current;
    }
}

#[cfg(test)]
mod tests {
    use super::{changes_in_tail, observed_worker_axes, Activity, ExecutionState, PresenceState};

    #[test]
    fn archive_retains_current_worker_observation_without_overriding_display_conflict() {
        let mut activity: Activity = serde_json::from_value(serde_json::json!({
            "state": "Conflict", "project": "grove", "bead_id": "grv-1",
            "attempt_id": "attempt-a", "worker_execution": "active",
            "worker_presence": "live_busy", "acceptance_ready": false, "evidence": []
        }))
        .unwrap();
        assert_eq!(activity.execution_state(), ExecutionState::Unknown);
        assert_eq!(activity.presence_state(), PresenceState::Unknown);
        assert_eq!(
            observed_worker_axes(Some(&activity)),
            (Some(ExecutionState::Active), Some(PresenceState::LiveBusy))
        );
        activity.outdated = true;
        assert_eq!(observed_worker_axes(Some(&activity)), (None, None));
    }

    #[test]
    fn only_complete_writer_rows_supply_bead_specific_reconnect_revisions() {
        let tail = br#"uncorrelated fragment
{"version":1,"project":"/grove","beadId":"grv-1","operation":"update","trackerUpdatedAt":"2026-01-03T00:00:00Z"}
{"version":1,"project":"/grove","beadId":"grv-1","operation":"update","trackerUpdatedAt":"2026-01-02T00:00:00Z"}
{"version":1,"project":"/hill","beadId":"grv-1","operation":"create","trackerUpdatedAt":"2026-01-01T00:00:00Z"}
{"version":1,"kind":"viewer-observation","project":"/grove","beadId":"grv-2","trackerUpdatedAt":"2026-01-04T00:00:00Z"}
{"version":1,"project":"/grove","beadId":"grv-3","operation":"create","trackerUpdatedAt":"2026-01-05T00:00:00Z"}"#;
        let rows = changes_in_tail(tail, true);
        assert_eq!(rows.len(), 2);
        assert_eq!(
            rows[&("/grove".into(), "grv-1".into())].to_rfc3339(),
            "2026-01-03T00:00:00+00:00"
        );
        assert_eq!(
            rows[&("/hill".into(), "grv-1".into())].to_rfc3339(),
            "2026-01-01T00:00:00+00:00"
        );
    }
}
