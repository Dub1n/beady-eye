//! Display-only attribution across a temporary loss of an observation source.

use super::{
    path_value, Activity, ActivityBatch, ActivityState, BeadInput, CachedRecord, ExecutionState,
    NativeRecord, OmoConfig, PresenceState, Reader, MAX_BATCH_RECORDS, MAX_STRING,
    MAX_WORKERS_PER_BEAD,
};
use chrono::{DateTime, Utc};
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(PartialEq, Eq)]
struct TrackerIdentity {
    attempt: [Value; 4],
    receipts: Vec<[Value; 5]>,
}

impl TrackerIdentity {
    fn read(config: &OmoConfig, input: &BeadInput) -> Option<Self> {
        let attempt = path_value(&input.fields, &config.attempt_path)?;
        let attempt = if attempt.is_string() {
            [
                identity_value(Some(attempt))?,
                Value::Null,
                Value::Null,
                Value::Null,
            ]
        } else {
            fields(attempt, ["id", "coordinator", "mode", "name"])?
        };
        attempt[0].as_str().filter(|id| !id.is_empty())?;
        let dispatch = path_value(&input.fields, &config.dispatch_path);
        let receipts = match dispatch {
            None | Some(Value::Null) => &[],
            Some(Value::Array(receipts)) => receipts.as_slice(),
            Some(dispatch) => match dispatch.get("tasks") {
                Some(tasks) => tasks.as_array()?.as_slice(),
                None => std::slice::from_ref(dispatch),
            },
        };
        if receipts.len() > MAX_WORKERS_PER_BEAD {
            return None;
        }
        let receipts = receipts
            .iter()
            .map(|receipt| {
                fields(
                    receipt,
                    [
                        "attemptId",
                        "taskId",
                        "toolCallId",
                        "childSession",
                        "outcome",
                    ],
                )
            })
            .collect::<Option<_>>()?;
        Some(Self { attempt, receipts })
    }
}

fn identity_value(value: Option<&Value>) -> Option<Value> {
    match value {
        None | Some(Value::Null) => Some(Value::Null),
        Some(Value::String(text)) if text.len() <= MAX_STRING => Some(Value::String(text.clone())),
        Some(Value::Number(number)) => Some(Value::Number(number.clone())),
        Some(_) => None,
    }
}

fn fields<const N: usize>(value: &Value, names: [&str; N]) -> Option<[Value; N]> {
    let object = value.as_object()?;
    let mut result = std::array::from_fn(|_| Value::Null);
    for (slot, name) in result.iter_mut().zip(names) {
        *slot = identity_value(object.get(name))?;
    }
    Some(result)
}

type NativeIdentity = [Value; 10];

pub(super) struct Confirmed {
    tracker: TrackerIdentity,
    native: Vec<NativeIdentity>,
    display: Activity,
    coordinator_at: Option<DateTime<Utc>>,
    interrupted: bool,
}

impl Reader {
    /// The policy evaluator is unavailable. Do not read native sources or
    /// republish prior execution, even if the last observation was recent.
    pub(crate) fn attribution_unavailable(&mut self, inputs: &[BeadInput]) -> ActivityBatch {
        let mut batch = ActivityBatch::default();
        self.attribution = inputs
            .iter()
            .filter_map(|input| {
                let key = (input.project.clone(), input.bead_id.clone());
                let mut previous = self.attribution.remove(&key)?;
                if TrackerIdentity::read(&self.config, input).as_ref() != Some(&previous.tracker) {
                    return None;
                }
                batch
                    .activities
                    .insert(key.clone(), previous.display.clone());
                previous.interrupted = true;
                Some((key, previous))
            })
            .collect();
        batch
    }

    pub(super) fn retain_attribution(
        &mut self,
        inputs: &[BeadInput],
        batch: &mut ActivityBatch,
        coordinator_times: &BTreeMap<(String, String), DateTime<Utc>>,
    ) {
        let observing = self.config.observation_directory.is_some();
        let mut retained = BTreeMap::new();
        for input in inputs {
            let key = (input.project.clone(), input.bead_id.clone());
            let Some(current) = batch.activities.get_mut(&key) else {
                continue;
            };
            if current.state == ActivityState::Conflict || self.attribution_conflicts.contains(&key)
            {
                continue;
            }
            let Some(tracker) = TrackerIdentity::read(&self.config, input) else {
                continue;
            };
            let coordinator_at = coordinator_times.get(&key).copied();
            let previous = self.attribution.remove(&key);
            let Some(native) = self.native_identity(current) else {
                if let Some(mut previous) = previous.filter(|old| {
                    observing
                        && old.tracker == tracker
                        && leaves(current)
                            .iter()
                            .filter_map(|worker| worker.task_id.as_ref())
                            .any(|task| {
                                matches!(
                                    self.records.get(task),
                                    Some(CachedRecord::Missing | CachedRecord::Stale(..))
                                )
                            })
                        && leaves(current).iter().all(|worker| {
                            worker.task_id.is_none()
                                || !self
                                    .records
                                    .get(worker.task_id.as_deref().unwrap_or_default())
                                    .is_some_and(|record| {
                                        matches!(record, CachedRecord::Invalid(_))
                                    })
                        })
                }) {
                    previous.interrupted = true;
                    let evidence = std::mem::take(&mut current.evidence);
                    *current = previous.display.clone();
                    current.evidence = evidence;
                    retained.insert(key, previous);
                }
                continue;
            };
            if let Some(mut previous) =
                previous.filter(|old| old.tracker == tracker && old.native == native)
            {
                if observing && previous.waiting_for_observation(current, coordinator_at) {
                    previous.interrupted = true;
                    *current = previous.display.clone();
                    retained.insert(key, previous);
                    continue;
                }
            }
            if retained.len() < MAX_BATCH_RECORDS && confirmed(current, observing) {
                let mut display = current.clone();
                mark_outdated(&mut display);
                retained.insert(
                    key,
                    Confirmed {
                        tracker,
                        native,
                        display,
                        coordinator_at,
                        interrupted: false,
                    },
                );
            }
        }
        self.attribution = retained;
    }

    fn native_identity(&self, activity: &Activity) -> Option<Vec<NativeIdentity>> {
        leaves(activity)
            .iter()
            .filter_map(|worker| worker.task_id.as_ref())
            .map(|task| {
                let CachedRecord::Parsed(NativeRecord(record, _), _, _) = self.records.get(task)?
                else {
                    return None;
                };
                let [task, project, bead, attempt, parent, coordinator, child, created, pid] =
                    fields(
                        record,
                        [
                            "task_id",
                            "project",
                            "bead_id",
                            "attempt_id",
                            "parent_session_id",
                            "coordinator",
                            "child_session_id",
                            "created_at",
                            "pid",
                        ],
                    )?;
                let epoch =
                    identity_value(record.get("notification").and_then(|n| n.get("run_epoch")))?;
                Some([
                    task,
                    project,
                    bead,
                    attempt,
                    parent,
                    coordinator,
                    child,
                    created,
                    pid,
                    epoch,
                ])
            })
            .collect()
    }
}

fn leaves(activity: &Activity) -> &[Activity] {
    if activity.workers.is_empty() {
        std::slice::from_ref(activity)
    } else {
        &activity.workers
    }
}

fn confirmed(activity: &Activity, observing: bool) -> bool {
    if activity.workers.is_empty() && activity.task_id.is_none() {
        return activity.coordinator_identity.is_some();
    }
    leaves(activity).iter().all(|worker| {
        if observing {
            worker.worker_identity.is_some() && worker.fresh == Some(true)
        } else {
            worker.task_id.is_some()
                && worker.child_session.is_some()
                && match worker.state {
                    ActivityState::Working => worker.fresh == Some(true),
                    ActivityState::Finished
                    | ActivityState::AwaitingAcceptance
                    | ActivityState::Failed
                    | ActivityState::Cancelled => worker.fresh != Some(false),
                    ActivityState::Unknown | ActivityState::Conflict => false,
                }
        }
    })
}

impl Confirmed {
    fn waiting_for_observation(
        &self,
        current: &Activity,
        coordinator_at: Option<DateTime<Utc>>,
    ) -> bool {
        let workers = || leaves(&self.display).iter().zip(leaves(current));
        if changed(
            &self.display.coordinator_identity,
            &current.coordinator_identity,
        ) || workers().any(|(old, new)| {
            changed(&old.worker_identity, &new.worker_identity)
                || changed(&old.child_session, &new.child_session)
        }) {
            return false;
        }
        // A frame may reappear before its original TTL expires. After a
        // known gap, seeing the same observation is not reconnection.
        let waiting = |old: Option<DateTime<Utc>>, new: Option<DateTime<Utc>>| {
            old.is_some() && (new.is_none() || (self.interrupted && new <= old))
        };
        waiting(self.coordinator_at, coordinator_at)
            || workers().any(|(old, new)| {
                old.worker_identity.is_some()
                    && (new.worker_identity.is_none() || waiting(old.observed_at, new.observed_at))
            })
    }
}

fn changed(old: &Option<String>, new: &Option<String>) -> bool {
    old.as_ref()
        .zip(new.as_ref())
        .is_some_and(|(old, new)| old != new)
}

fn mark_outdated(activity: &mut Activity) {
    activity.outdated = true;
    activity.state = ActivityState::Unknown;
    activity.worker_presence = Some(PresenceState::Unknown);
    activity.worker_execution = Some(ExecutionState::Unknown);
    activity.coordinator_presence = None;
    activity.fresh = Some(false);
    activity.acceptance_ready = false;
    activity.evidence.clear();
    for worker in &mut activity.workers {
        mark_outdated(worker);
    }
}

impl Activity {
    pub(crate) fn mark_archived_change(&mut self) {
        let evidence = std::mem::take(&mut self.evidence);
        mark_outdated(self);
        self.evidence = evidence;
        self.evidence.push(
            "A newer guarded change is archived for this bead; awaiting a tracker refresh.".into(),
        );
    }
}
