//! Stored claim attribution, independent of optional runtime sources.
use super::{empty_activity, safe_id, Activity, BeadInput};
use crate::model::types::{Bead, Status};

pub(crate) fn stored_claim(project: &str, bead: &Bead) -> Option<Activity> {
    if !matches!(
        bead.status,
        Status::Hooked | Status::InProgress | Status::Blocked
    ) {
        return None;
    }
    let id = bead.assignee.as_deref()?.strip_prefix("omo:")?;
    if !safe_id(id) {
        return None;
    }
    let input = BeadInput::from_bead(project, bead);
    let work = input.fields.pointer("/metadata/qrclipWork")?;
    if work.get("version")?.as_u64()? != 1 {
        return None;
    }
    let attempt = work.get("attempt")?;
    let session = attempt
        .get("coordinator")?
        .as_str()
        .filter(|id| safe_id(id))?;
    let mode = attempt.get("mode")?.as_str()?;
    if attempt.get("id")?.as_str()? != id || !matches!(mode, "direct" | "delegate") {
        return None;
    }
    let mut activity = empty_activity(&input);
    activity.attempt_id = Some(id.to_owned());
    activity.coordinator = Some(session.to_owned());
    activity.worker_type = Some(mode.to_owned());
    activity.evidence.push(
        "Stored claim: Beads assignee matches the guarded attempt and its recorded coordinator; not execution or acceptance evidence".into(),
    );
    Some(activity)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collect::bd::parse_beads;
    use serde_json::json;

    #[test]
    fn only_current_guarded_assignments_supply_a_stored_owner() {
        for (status, assignee, session, version, expected) in [
            ("hooked", "omo:attempt-1", "owner-one", 1, true),
            ("in_progress", "omo:attempt-1", "owner-one", 1, true),
            ("closed", "omo:attempt-1", "owner-one", 1, false),
            ("open", "omo:attempt-1", "owner-one", 1, false),
            (
                "blocked",
                "omo:attempt-1:check:later",
                "owner-one",
                1,
                false,
            ),
            ("in_progress", "omo:attempt-2", "owner-one", 1, false),
            ("in_progress", "omo:attempt-1", "bad/session", 1, false),
            ("in_progress", "omo:attempt-1", "owner-one", 2, false),
        ] {
            let bead = json!([{"id":"dun-7","title":"mast","status":status,
                "assignee":assignee,"created_by":"creator","metadata":{"qrclipWork":{"version":version,
                "attempt":{"id":"attempt-1","coordinator":session,"mode":"delegate"}}}}]);
            let bead = parse_beads(&bead.to_string()).unwrap().remove(0);
            assert_eq!(
                stored_claim("dunwich", &bead).is_some(),
                expected,
                "{status}: {assignee}, {session}, version {version}"
            );
        }
    }
}
