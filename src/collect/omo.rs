//! Passive, bounded reader for configured OmO task records.
//!
//! The caller supplies the Beads row fields and current attempt context. This
//! module never invokes a tracker or agent command and never enumerates the
//! task directory. Each requested task is opened by its validated task ID.

use chrono::{DateTime, Utc};
use serde::de::{DeserializeSeed, IgnoredAny, MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

mod claim;
mod discovery;
pub mod history;
pub(crate) use claim::stored_claim;
pub(crate) use discovery::discover;
mod observation;
mod released;
mod retention;
mod runtime;
pub use observation::PresenceState;
pub(crate) use released::{confirmed_release, Release};
mod sessions;
mod stream;
mod work_policy;
pub use runtime::resolve_runtime_session;
pub(crate) use work_policy::{bounded_output, WorkPolicy};

const MAX_RECORD_BYTES: u64 = 256 * 1024;
const MAX_BATCH_RECORDS: usize = 256;
const MAX_WORKERS_PER_BEAD: usize = 16;
const MAX_STRING: usize = 512;

/// Explicit metadata paths and task-record location for one project.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct OmoConfig {
    /// Directory containing `<task_id>.json`; it is read directly, never scanned.
    pub task_directory: PathBuf,
    /// Optional bounded snapshots from the independent current-worker observer.
    pub observation_directory: Option<PathBuf>,
    /// Exact project session-log directory for direct coordinator identity.
    pub session_directory: Option<PathBuf>,
    /// Explicit native RPC registry for resolving in-process session switches.
    pub runtime_directory: Option<PathBuf>,
    /// Trusted installed work CLI, outside any viewed checkout.
    pub work_policy_executable: Option<PathBuf>,
    /// Beads metadata path to the active attempt ID.
    pub attempt_path: String,
    /// Beads metadata path to the dispatch receipt object.
    pub dispatch_path: String,
    /// Optional explicit workflow readiness signal; never inferred from checks.
    pub acceptance_ready_path: Option<String>,
    /// Beads metadata path to the current attempt's check record.
    pub check_path: String,
    /// Maximum age of a task record, in seconds.
    pub freshness_seconds: u64,
    /// Maximum bytes read from one task record.
    pub max_record_bytes: u64,
}

impl Default for OmoConfig {
    fn default() -> Self {
        Self {
            task_directory: PathBuf::new(),
            observation_directory: None,
            session_directory: None,
            runtime_directory: None,
            work_policy_executable: None,
            attempt_path: "metadata.qrclipWork.attempt".into(),
            dispatch_path: "metadata.qrclipDispatch".into(),
            acceptance_ready_path: None,
            check_path: "metadata.qrclipWork.checked".into(),
            freshness_seconds: 120,
            max_record_bytes: MAX_RECORD_BYTES,
        }
    }
}

impl OmoConfig {
    /// Validate project-specific settings before use.
    pub fn validate(&self) -> Result<(), &'static str> {
        if !self.task_directory.is_absolute() {
            return Err("OmO task_directory must be an absolute path");
        }
        if self
            .observation_directory
            .as_ref()
            .is_some_and(|p| !p.is_absolute())
        {
            return Err("OmO observation_directory must be an absolute path");
        }
        if self
            .session_directory
            .as_ref()
            .is_some_and(|path| !path.is_absolute())
        {
            return Err("OmO session_directory must be an absolute path");
        }
        if self
            .runtime_directory
            .as_ref()
            .is_some_and(|path| !path.is_absolute())
        {
            return Err("OmO runtime_directory must be an absolute path");
        }
        if self
            .work_policy_executable
            .as_ref()
            .is_some_and(|path| !path.is_absolute())
        {
            return Err("OmO work_policy_executable must be an absolute path");
        }
        if self.attempt_path.is_empty()
            || self.dispatch_path.is_empty()
            || self.check_path.is_empty()
        {
            return Err("OmO metadata paths must not be empty");
        }
        if self.max_record_bytes == 0 || self.max_record_bytes > MAX_RECORD_BYTES {
            return Err("OmO max_record_bytes must be between 1 and 262144");
        }
        Ok(())
    }
}

/// Normalized state derived from current-attempt evidence.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ActivityState {
    Working,
    Finished,
    AwaitingAcceptance,
    Failed,
    Cancelled,
    Unknown,
    Conflict,
}

/// Execution evidence is independent of ownership and terminal activity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExecutionState {
    Active,
    Inactive,
    Unknown,
}

/// State, identity, provenance and evidence for one bead's current activity.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Activity {
    pub state: ActivityState,
    /// Fresh observer presence, independent of execution and terminal panes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub worker_presence: Option<PresenceState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub worker_execution: Option<ExecutionState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub worker_identity: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub coordinator_presence: Option<PresenceState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub coordinator_identity: Option<String>,
    pub project: String,
    pub bead_id: String,
    pub attempt_id: Option<String>,
    pub task_id: Option<String>,
    pub worker_name: Option<String>,
    /// Display label only; never a handle or an identity.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub worker_nickname: Option<String>,
    pub worker_type: Option<String>,
    pub effective_model: Option<String>,
    pub child_session: Option<String>,
    pub coordinator: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub coordinator_model: Option<String>,
    pub observed_at: Option<DateTime<Utc>>,
    pub fresh: Option<bool>,
    /// Previously confirmed attribution retained for display, not live evidence.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub outdated: bool,
    pub acceptance_ready: bool,
    pub evidence: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub workers: Vec<Activity>,
}

impl Activity {
    /// A current delegated child with independently qualified active execution.
    /// Coordinator activity, cached task state and presence alone are excluded.
    pub fn has_active_delegated_worker(&self) -> bool {
        if self.outdated
            || self.state != ActivityState::Working
            || self.attempt_id.as_deref().is_none_or(str::is_empty)
        {
            return false;
        }
        let qualified = |worker: &Activity| {
            worker.attempt_id == self.attempt_id
                && worker.state == ActivityState::Working
                && worker.fresh == Some(true)
                && worker.worker_execution == Some(ExecutionState::Active)
                && worker.worker_identity.is_some()
                && worker.child_session.is_some()
                && worker.task_id.is_some()
                && worker.worker_type.as_deref() != Some("direct")
        };
        if self.workers.is_empty() {
            qualified(self)
        } else {
            self.workers.iter().any(qualified)
        }
    }

    /// Short display label for the effective model, preserving unknown models.
    pub fn model_label(&self) -> Option<&str> {
        self.effective_model.as_deref().map(short_model)
    }

    /// The coordinator model independently of a delegated worker's model.
    pub fn coordinator_model_label(&self) -> Option<&str> {
        self.coordinator_model.as_deref().map(short_model)
    }

    /// Known worker model, or an explicitly labelled coordinator owner.
    pub fn owner_label(&self) -> Option<String> {
        self.model_label()
            .map(str::to_owned)
            .or_else(|| {
                self.coordinator_model
                    .as_deref()
                    .map(|model| format!("{} (coord)", short_model(model)))
            })
            .or_else(|| {
                self.child_session
                    .as_deref()
                    .map(|id| format!("worker {}", id.chars().take(8).collect::<String>()))
            })
            .or_else(|| {
                self.coordinator
                    .as_deref()
                    .map(|id| format!("coord {}", id.chars().take(8).collect::<String>()))
            })
    }

    /// A fresh matched running task is positive execution evidence. A busy
    /// terminal, old receipt or stored in-progress status is not.
    pub fn execution_state(&self) -> ExecutionState {
        if self.outdated
            || self.attempt_id.as_deref().is_none_or(str::is_empty)
            || self.state == ActivityState::Conflict
        {
            return ExecutionState::Unknown;
        }
        if !self.workers.is_empty() {
            let mut unknown = false;
            for worker in &self.workers {
                let state = if worker.attempt_id != self.attempt_id {
                    ExecutionState::Unknown
                } else {
                    worker.execution_state()
                };
                if state == ExecutionState::Active {
                    return ExecutionState::Active;
                }
                unknown |= state == ExecutionState::Unknown;
            }
            return if unknown {
                ExecutionState::Unknown
            } else {
                ExecutionState::Inactive
            };
        }
        if let Some(execution) = self.worker_execution {
            return execution;
        }
        match self.state {
            ActivityState::Working if self.fresh == Some(true) => ExecutionState::Active,
            ActivityState::Finished
            | ActivityState::AwaitingAcceptance
            | ActivityState::Failed
            | ActivityState::Cancelled
                if self.fresh != Some(false) =>
            {
                ExecutionState::Inactive
            }
            _ => ExecutionState::Unknown,
        }
    }

    /// Headless presence is measured separately from a worker's execution.
    pub fn presence_state(&self) -> PresenceState {
        if self.outdated || self.state == ActivityState::Conflict {
            return PresenceState::Unknown;
        }
        if !self.workers.is_empty() {
            let states: Vec<_> = self.workers.iter().map(Self::presence_state).collect();
            if states.contains(&PresenceState::LiveBusy) {
                return PresenceState::LiveBusy;
            }
            if states.contains(&PresenceState::LiveIdle) {
                return PresenceState::LiveIdle;
            }
            return PresenceState::Unknown;
        }
        self.worker_presence.unwrap_or(PresenceState::Unknown)
    }

    /// Human-readable state for a detail pane.
    pub fn state_label(&self) -> &'static str {
        match self.state {
            ActivityState::Working => "Working",
            ActivityState::Finished => "Finished; outcome not inferred",
            ActivityState::AwaitingAcceptance => "Awaiting acceptance",
            ActivityState::Failed => "Failed",
            ActivityState::Cancelled => "Cancelled",
            ActivityState::Unknown => "Activity unknown",
            ActivityState::Conflict => "Conflicting activity evidence",
        }
    }
}

fn short_model(model: &str) -> &str {
    let compact = model.rsplit('/').next().unwrap_or(model);
    match compact {
        "GPT-6 Luna" | "gpt-6-luna" => "Luna",
        "GPT-6.1 Sol" | "gpt-6.1-sol" => "Sol",
        "mixed" => "Mixed models",
        other => other.strip_prefix("gpt-").unwrap_or(other),
    }
}

/// One requested Beads row as generic JSON values or `Bead.row.fields()`.
#[derive(Debug, Clone)]
pub struct BeadInput {
    pub project: String,
    pub bead_id: String,
    pub fields: Value,
    /// Persistent Beads status, if the caller wants it in conflict checks.
    pub bead_status: Option<String>,
}

impl BeadInput {
    pub fn from_bead(project: impl Into<String>, bead: &crate::model::types::Bead) -> Self {
        Self {
            project: project.into(),
            bead_id: bead.id.clone(),
            fields: Value::Object(bead.row.fields()),
            bead_status: Some(format!("{:?}", bead.status)),
        }
    }
}

/// A bounded collection with per-bead results, including missing/unsupported inputs.
#[derive(Debug, Clone, Default)]
pub struct ActivityBatch {
    pub activities: BTreeMap<(String, String), Activity>,
}

type StreamKey = (String, String, String, String, String);

/// Cached parsed task records. Call `collect` once per snapshot; repeated task IDs
/// in the batch are read only once. Cache lifetime is the Reader lifetime.
pub struct Reader {
    config: OmoConfig,
    discovered: bool,
    observations: observation::Observations,
    records: BTreeMap<String, CachedRecord>,
    sessions: sessions::Sessions,
    streams: stream::Streams,
    stream_eligible: BTreeMap<StreamKey, bool>,
    attribution: BTreeMap<(String, String), retention::Confirmed>,
    attribution_conflicts: std::collections::BTreeSet<(String, String)>,
}

/// Only collector metadata survives parsing. Unknown values (including nested
/// conversation data) are consumed with IgnoredAny, never materialized as Value.
#[derive(Debug, Clone, PartialEq)]
struct NativeRecord(Value, Option<String>);

#[derive(Clone, Copy)]
enum NativeFields {
    Task,
    Model,
    String,
    Version,
    Notification,
}

impl<'de> DeserializeSeed<'de> for NativeFields {
    type Value = Value;

    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<Value, D::Error> {
        deserializer.deserialize_any(self)
    }
}

impl<'de> Visitor<'de> for NativeFields {
    type Value = Value;

    fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
        formatter.write_str("native task metadata")
    }

    fn visit_map<M: MapAccess<'de>>(self, mut map: M) -> Result<Value, M::Error> {
        let mut fields = serde_json::Map::new();
        while let Some(key) = map.next_key::<String>()? {
            let kind = match (self, key.as_str()) {
                (Self::Task, "version" | "pid") => Some(Self::Version),
                (Self::Task, "notification") => Some(Self::Notification),
                (Self::Notification, "run_epoch") => Some(Self::Version),
                (Self::Task, "effective_model" | "resolved_model") => Some(Self::Model),
                (
                    Self::Task,
                    "task_id" | "project" | "bead_id" | "attempt_id" | "coordinator"
                    | "parent_session_id" | "child_session_id" | "model" | "effectiveModel"
                    | "agent_type" | "workerType" | "name" | "workerName" | "status" | "updated_at"
                    | "created_at" | "nickname",
                )
                | (Self::Model, "display" | "provider" | "model_id") => Some(Self::String),
                _ => None,
            };
            if let Some(kind) = kind {
                // Match serde_json::Value's last-value-wins duplicate semantics,
                // including a final value of the wrong type replacing a string.
                fields.insert(key, map.next_value_seed(kind)?);
            } else {
                map.next_value::<IgnoredAny>()?;
            }
        }
        Ok(
            if matches!(self, Self::Task | Self::Model | Self::Notification) {
                Value::Object(fields)
            } else {
                Value::Null
            },
        )
    }

    fn visit_seq<S: SeqAccess<'de>>(self, mut seq: S) -> Result<Value, S::Error> {
        while seq.next_element::<IgnoredAny>()?.is_some() {}
        Ok(Value::Null)
    }

    fn visit_str<E: serde::de::Error>(self, value: &str) -> Result<Value, E> {
        Ok(if matches!(self, Self::String | Self::Model) {
            Value::String(value.to_owned())
        } else {
            Value::Null
        })
    }

    fn visit_u64<E: serde::de::Error>(self, value: u64) -> Result<Value, E> {
        Ok(if matches!(self, Self::Version) {
            Value::from(value)
        } else {
            Value::Null
        })
    }

    fn visit_i64<E: serde::de::Error>(self, value: i64) -> Result<Value, E> {
        Ok(if matches!(self, Self::Version) && value >= 0 {
            Value::from(value)
        } else {
            Value::Null
        })
    }

    fn visit_f64<E: serde::de::Error>(self, _: f64) -> Result<Value, E> {
        Ok(Value::Null)
    }

    fn visit_bool<E: serde::de::Error>(self, _: bool) -> Result<Value, E> {
        Ok(Value::Null)
    }

    fn visit_unit<E: serde::de::Error>(self) -> Result<Value, E> {
        Ok(Value::Null)
    }
}

impl<'de> Deserialize<'de> for NativeRecord {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let mut fields = NativeFields::Task.deserialize(deserializer)?;
        // Keep display metadata out of the existing observation readback
        // comparison, so it cannot qualify or disqualify worker activity.
        let nickname = fields
            .as_object_mut()
            .and_then(|record| record.remove("nickname"))
            .and_then(|value| {
                let nickname = value.as_str()?;
                if nickname.chars().any(|ch| {
                    ch.is_control()
                        || matches!(ch, '\u{061c}' | '\u{200e}'..='\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
                }) {
                    return None;
                }
                let nickname = nickname.trim();
                (!nickname.is_empty()).then(|| nickname.chars().take(MAX_STRING).collect())
            });
        Ok(Self(fields, nickname))
    }
}

#[derive(Clone)]
enum CachedRecord {
    Parsed(NativeRecord, SystemTime, u64),
    Stale(NativeRecord, SystemTime, u64, String),
    Missing,
    Invalid(String),
}

impl Reader {
    pub fn new(config: OmoConfig) -> Self {
        Self {
            config,
            discovered: false,
            observations: Default::default(),
            records: BTreeMap::new(),
            sessions: sessions::Sessions::default(),
            streams: stream::Streams::default(),
            stream_eligible: Default::default(),
            attribution: Default::default(),
            attribution_conflicts: Default::default(),
        }
    }

    pub(crate) fn discovered(config: OmoConfig) -> Self {
        Self {
            discovered: true,
            ..Self::new(config)
        }
    }

    /// Collect all supplied beads; at most 256 distinct task files are read.
    pub fn collect(&mut self, inputs: &[BeadInput]) -> ActivityBatch {
        self.sessions.begin_collection();
        self.observations.refresh(&self.config);
        self.stream_eligible.clear();
        self.attribution_conflicts.clear();
        let mut batch = ActivityBatch::default();
        let mut coordinator_times = BTreeMap::new();
        let dispatch_path = self.config.dispatch_path.as_str();
        let referenced = inputs
            .iter()
            .flat_map(|input| referenced_task_ids(input, dispatch_path))
            .collect::<std::collections::BTreeSet<_>>();
        self.records
            .retain(|task_id, _| referenced.contains(task_id));
        let mut ordered_inputs = inputs.iter().collect::<Vec<_>>();
        ordered_inputs.sort_by_key(|input| {
            input
                .bead_status
                .as_deref()
                .is_some_and(|status| status.eq_ignore_ascii_case("closed"))
        });
        for input in ordered_inputs {
            let mut activity = self.read_one(input);
            let coordinator_at = self.coordinator_identity(&mut activity);
            if activity.workers.is_empty() {
                self.session_identity(&mut activity);
            }
            for worker in &mut activity.workers {
                let _ = self.coordinator_identity(worker);
                self.session_identity(worker);
            }
            if !activity.workers.is_empty() {
                let workers = std::mem::take(&mut activity.workers);
                activity = aggregate(activity, workers);
            }
            if activity.attempt_id.is_none() {
                continue;
            }
            let key = (input.project.clone(), input.bead_id.clone());
            if let Some(at) = coordinator_at {
                coordinator_times.insert(key.clone(), at);
            }
            batch.activities.insert(key, activity);
        }
        if self.config.runtime_directory.is_some() && self.config.observation_directory.is_none() {
            let coordinators = batch
                .activities
                .values()
                .filter_map(|a| a.coordinator.clone())
                .collect::<std::collections::BTreeSet<_>>()
                .into_iter()
                .collect::<Vec<_>>();
            self.streams.refresh(&self.config, &coordinators);
            for activity in batch.activities.values_mut() {
                if activity.workers.is_empty() {
                    let eligible = stream_key(activity)
                        .and_then(|key| self.stream_eligible.get(&key).copied());
                    if self.config.observation_directory.is_none() {
                        self.streams.apply(activity, eligible);
                    }
                } else {
                    let mut workers = std::mem::take(&mut activity.workers);
                    for worker in &mut workers {
                        let eligible = stream_key(worker)
                            .and_then(|key| self.stream_eligible.get(&key).copied());
                        if self.config.observation_directory.is_none() {
                            self.streams.apply(worker, eligible);
                        }
                    }
                    *activity = aggregate(activity.clone(), workers);
                }
            }
        }
        let mut owners =
            BTreeMap::<(String, String), std::collections::BTreeSet<(String, String)>>::new();
        for (key, activity) in &batch.activities {
            for worker in &activity.workers {
                if let Some(task_id) = &worker.task_id {
                    owners
                        .entry((activity.project.clone(), task_id.clone()))
                        .or_default()
                        .insert(key.clone());
                }
            }
        }
        for ((project, task_id), keys) in owners {
            if keys.len() > 1 {
                for key in keys {
                    self.attribution_conflicts.insert(key.clone());
                    if let Some(activity) = batch.activities.get_mut(&key) {
                        activity.evidence.push(format!("task {task_id} is shared by multiple current beads in project {project}; ownership is not exclusive"));
                        for worker in &mut activity.workers {
                            if worker.task_id.as_deref() == Some(task_id.as_str()) {
                                worker.evidence.push(format!("task {task_id} is shared by multiple current beads in project {project}; ownership is not exclusive"));
                            }
                        }
                    }
                }
            }
        }
        if self.config.acceptance_ready_path.is_none() {
            for input in inputs {
                if let Some(activity) = batch
                    .activities
                    .get_mut(&(input.project.clone(), input.bead_id.clone()))
                {
                    apply_guarded_review(&self.config, input, activity);
                }
            }
        }
        self.retain_attribution(inputs, &mut batch, &coordinator_times);
        batch
    }

    fn coordinator_identity(&mut self, activity: &mut Activity) -> Option<DateTime<Utc>> {
        if activity.attempt_id.as_deref().is_none_or(str::is_empty) {
            return None;
        }
        use observation::CoordinatorObservation::{Ambiguous, Missing, Observed};
        let observed = activity.coordinator.as_deref().map_or(Missing, |session| {
            self.observations
                .coordinator(&self.config, &activity.project, session, Utc::now())
        });
        let observed_at = match observed {
            Observed(baseline) => {
                activity.coordinator_presence = Some(baseline.presence);
                activity.coordinator_identity = Some(baseline.identity);
                activity.coordinator_model = baseline.model;
                activity.evidence.push("fresh public coordinator context supplies ownership presence only; coordinator activity is not execution on every owned bead".into());
                Some(baseline.observed_at)
            }
            Ambiguous => {
                self.attribution_conflicts
                    .insert((activity.project.clone(), activity.bead_id.clone()));
                activity
                    .evidence
                    .push("coordinator observation is ambiguous".into());
                None
            }
            Missing => None,
        };
        if let Some((directory, session)) = self
            .config
            .session_directory
            .as_ref()
            .zip(activity.coordinator.as_ref())
        {
            match self.sessions.verify(directory, session) {
                Ok(()) => {
                    if activity.coordinator_model.is_none() {
                        activity.coordinator_model = self.sessions.model(directory, session);
                    }
                    activity.evidence.push(format!("coordinator ownership from current attempt and verified session {session}; ownership may be shared across beads"));
                }
                Err(reason) => activity
                    .evidence
                    .push(format!("coordinator identity unavailable: {reason}")),
            }
        }
        observed_at
    }

    fn session_identity(&mut self, activity: &mut Activity) {
        if activity.attempt_id.as_deref().is_none_or(str::is_empty)
            || activity.effective_model.is_some()
            || activity.state == ActivityState::Conflict
        {
            return;
        }
        let linked = if let Some(task) = &activity.task_id {
            if !safe_id(task)
                || activity
                    .child_session
                    .as_deref()
                    .is_none_or(|child| !safe_id(child))
            {
                return;
            }
            self.config.task_directory.parent().map(|parent| {
                (
                    parent
                        .join("children")
                        .join(task)
                        .join("sessions")
                        .join(task),
                    activity.child_session.clone(),
                    "worker",
                )
            })
        } else if activity.worker_type.as_deref() == Some("direct") {
            self.config
                .session_directory
                .as_ref()
                .zip(activity.coordinator.as_ref())
                .map(|(directory, session)| {
                    (directory.clone(), Some(session.clone()), "coordinator")
                })
        } else {
            None
        };
        let Some((directory, session, role)) = linked else {
            return;
        };
        let identity = match session {
            Some(session) => self.sessions.verify(&directory, &session).map(|()| session),
            None => self.sessions.discover(&directory),
        };
        match identity {
            Ok(session) => {
                if role == "worker" {
                    activity.child_session = Some(session.clone());
                }
                activity.effective_model = self.sessions.model(&directory, &session);
                activity.evidence.push(format!("{role} identity from verified session header {session}; model from structured model_change metadata when available; identity only, not bead liveness or acceptance"));
            }
            Err(reason) => activity
                .evidence
                .push(format!("{role} identity unavailable: {reason}")),
        }
    }

    fn read_one(&mut self, input: &BeadInput) -> Activity {
        let mut result = empty_activity(input);
        let attempt = path_value(&input.fields, &self.config.attempt_path);
        let attempt_object = attempt.and_then(Value::as_object);
        result.attempt_id = attempt
            .and_then(|value| {
                value
                    .as_str()
                    .or_else(|| value.get("id").and_then(Value::as_str))
            })
            .map(|value| bounded(value.to_owned()));
        if let Some(attempt) = attempt_object {
            result.coordinator = attempt
                .get("coordinator")
                .and_then(Value::as_str)
                .map(|s| bounded(s.to_owned()));
            result.worker_name = attempt
                .get("name")
                .and_then(Value::as_str)
                .map(|s| bounded(s.to_owned()));
            result.worker_type = attempt
                .get("mode")
                .and_then(Value::as_str)
                .map(|s| bounded(s.to_owned()));
        }
        let Some(dispatch) = path_value(&input.fields, &self.config.dispatch_path) else {
            if result.worker_type.as_deref() == Some("direct") {
                apply_review_readiness(&self.config, input, &mut result, true);
            }
            result.evidence.push("dispatch metadata missing".into());
            return result;
        };
        if dispatch.is_null() {
            if result.worker_type.as_deref() == Some("direct") {
                apply_review_readiness(&self.config, input, &mut result, true);
            }
            result.evidence.push("no current dispatch receipt".into());
            return result;
        }
        let receipts: Vec<&Value> = if let Some(tasks) = dispatch.as_array() {
            tasks.iter().collect()
        } else if let Some(tasks) = dispatch.get("tasks") {
            match tasks.as_array() {
                Some(tasks) => tasks.iter().collect(),
                None => {
                    result.state = ActivityState::Conflict;
                    result
                        .evidence
                        .push("dispatch tasks must be an array".into());
                    return result;
                }
            }
        } else {
            vec![dispatch]
        };
        if receipts.is_empty() || receipts.len() > MAX_WORKERS_PER_BEAD {
            result.state = ActivityState::Conflict;
            result.evidence.push(format!(
                "dispatch worker count must be between 1 and {MAX_WORKERS_PER_BEAD}"
            ));
            return result;
        }
        let mut workers = receipts
            .iter()
            .map(|receipt| self.read_receipt(input, result.clone(), receipt))
            .collect::<Vec<_>>();
        let mut task_owners = BTreeMap::<String, usize>::new();
        for worker in &workers {
            if let Some(task_id) = &worker.task_id {
                *task_owners.entry(task_id.clone()).or_default() += 1;
            }
        }
        for worker in &mut workers {
            if worker
                .task_id
                .as_ref()
                .is_some_and(|id| task_owners.get(id).copied().unwrap_or(0) > 1)
            {
                worker.state = ActivityState::Conflict;
                worker
                    .evidence
                    .push("duplicate task receipt within current attempt".into());
            }
        }
        aggregate(result, workers)
    }

    fn read_receipt(
        &mut self,
        input: &BeadInput,
        mut result: Activity,
        receipt: &Value,
    ) -> Activity {
        if receipt.is_array() || receipt.get("tasks").is_some() {
            result.state = ActivityState::Conflict;
            result
                .evidence
                .push("nested worker dispatch is unsupported".into());
            return result;
        }
        let Some(dispatch) = receipt.as_object() else {
            result.state = ActivityState::Conflict;
            result
                .evidence
                .push("worker receipt must be an object".into());
            return result;
        };
        let dispatch_attempt = field(dispatch, "attemptId").and_then(string_value);
        let task_id = field(dispatch, "taskId")
            .and_then(string_value)
            .map(|s| bounded(s.to_owned()));
        let receipt_session = field(dispatch, "childSession")
            .and_then(string_value)
            .map(|s| bounded(s.to_owned()));
        if result
            .attempt_id
            .as_deref()
            .is_none_or(|a| Some(a) != dispatch_attempt)
        {
            result
                .evidence
                .push("dispatch receipt does not match current attempt".into());
            return result;
        }
        result.task_id = task_id.clone();
        // The prospective source requires a verified admission. Do not leak
        // an early receipt hint into its session fallback or live-pane join.
        // The legacy reader retains its explicit receipt-owned log identity.
        result.child_session = (self.config.observation_directory.is_none() && !self.discovered)
            .then(|| receipt_session.clone())
            .flatten();
        let Some(task_id) = task_id else {
            result
                .evidence
                .push("current dispatch has no task ID".into());
            return result;
        };
        if !safe_id(&task_id) {
            result.state = ActivityState::Conflict;
            result
                .evidence
                .push("task ID is not a safe filename component".into());
            return result;
        }
        let record = self.record(&task_id);
        let (value, modified, source_stale) = match record {
            CachedRecord::Parsed(value, modified, _) => (value, modified, None),
            CachedRecord::Stale(value, modified, _, reason) => (value, modified, Some(reason)),
            CachedRecord::Missing => {
                result.evidence.push("native task record missing".into());
                return result;
            }
            CachedRecord::Invalid(reason) => {
                result.evidence.push(reason);
                return result;
            }
        };
        let NativeRecord(value, nickname) = value;
        let last_known = source_stale.is_some();
        let updated_at = text(&value, "updated_at")
            .and_then(|v| DateTime::parse_from_rfc3339(&v).ok())
            .map(|v| v.with_timezone(&Utc));
        result.observed_at = updated_at.or_else(|| {
            modified
                .duration_since(SystemTime::UNIX_EPOCH)
                .ok()
                .map(|d| DateTime::<Utc>::from(SystemTime::UNIX_EPOCH + d))
        });
        if !value.is_object() {
            result
                .evidence
                .push("unsupported native task record shape".into());
            return result;
        }
        if value
            .get("version")
            .and_then(Value::as_u64)
            .is_some_and(|version| version != 1)
        {
            result
                .evidence
                .push("unsupported native task record version".into());
            return result;
        }
        let Some(record_task) = text(&value, "task_id") else {
            result
                .evidence
                .push("native task record has no task_id".into());
            return result;
        };
        let record_project = text(&value, "project");
        let record_bead = text(&value, "bead_id");
        let record_attempt = text(&value, "attempt_id");
        let mut conflicts = Vec::new();
        if record_task != task_id {
            conflicts.push("task ID mismatch");
        }
        if record_project
            .as_deref()
            .is_some_and(|v| v != input.project)
        {
            conflicts.push("project mismatch");
        }
        if record_bead.as_deref().is_some_and(|v| v != input.bead_id) {
            conflicts.push("bead ID mismatch");
        }
        if record_attempt
            .as_deref()
            .is_some_and(|v| Some(v) != result.attempt_id.as_deref())
        {
            conflicts.push("attempt mismatch");
        }
        let attempt_coordinator = result.coordinator.clone();
        let record_parent = text(&value, "parent_session_id");
        let record_coordinator =
            text(&value, "coordinator").or_else(|| text(&value, "parent_session_id"));
        if record_coordinator
            .as_deref()
            .zip(result.coordinator.as_deref())
            .is_some_and(|(a, b)| a != b)
        {
            conflicts.push("coordinator mismatch");
        }
        if record_parent
            .as_deref()
            .zip(attempt_coordinator.as_deref())
            .is_some_and(|(a, b)| a != b)
            || record_parent
                .as_deref()
                .zip(record_coordinator.as_deref())
                .is_some_and(|(a, b)| a != b)
        {
            conflicts.push("parent session mismatch");
        }
        let mut observer_conflict = false;
        let observed = if self.config.observation_directory.is_some() && !last_known {
            match self
                .observations
                .qualify(&self.config, input, receipt, &value, Utc::now())
            {
                Ok(observed) => Some(observed),
                Err(reason) => {
                    observer_conflict = reason.is_conflict();
                    if matches!(reason, observation::QualificationError::MissingGeneration) {
                        self.attribution_conflicts
                            .insert((input.project.clone(), input.bead_id.clone()));
                    }
                    result
                        .evidence
                        .push(format!("current-worker observer: {}", reason.reason()));
                    if let Some(reason) = self.observations.reason {
                        result.evidence.push(reason.into());
                    }
                    None
                }
            }
        } else {
            None
        };
        let record_session = text(&value, "child_session_id");
        if self.config.observation_directory.is_none()
            && record_session
                .as_deref()
                .zip(receipt_session.as_deref())
                .is_some_and(|(a, b)| a != b)
        {
            conflicts.push("child session mismatch");
        }
        if !conflicts.is_empty() {
            result.state = ActivityState::Conflict;
            result
                .evidence
                .extend(conflicts.into_iter().map(str::to_owned));
            return result;
        }
        if self.config.observation_directory.is_some() && observed.is_none() {
            // Opting into prospective admissions must not fall back to an old
            // receipt pin after observed deletion/reuse or a conflicting cache.
            result.state = if observer_conflict {
                ActivityState::Conflict
            } else {
                ActivityState::Unknown
            };
            result.child_session = None;
            result.worker_execution = Some(ExecutionState::Unknown);
            result.worker_presence = Some(PresenceState::Unknown);
            result.evidence.push("prospective observer configured: missing or invalid admissions cannot use the legacy receipt-child fallback".into());
            return result;
        }
        // A reusable task ID does not identify the child dispatched for this
        // attempt. Optional task metadata and timestamps cannot replace that pin.
        let explicit_child = field(dispatch, "childSession").and_then(string_value);
        if observed.is_none()
            && (!explicit_child.is_some_and(safe_id)
                || record_session.as_deref() != explicit_child
                || !attempt_coordinator.as_deref().is_some_and(safe_id)
                || record_parent.as_deref() != attempt_coordinator.as_deref())
        {
            result.state = ActivityState::Unknown;
            // Do not let session lookup promote a receipt whose readable task
            // record cannot corroborate that receipt's child identity.
            result.child_session = None;
            result.evidence.push(
                "native task is unverified: matching receipt child and independently recorded native parent are required; task status and identity are not attributed to this Bead".into(),
            );
            if let Some(status) = text(&value, "status") {
                result.evidence.push(format!(
                    "unverified reusable task file reports status: {}",
                    bounded(status)
                ));
            }
            if let Some(reason) = source_stale {
                result.evidence.push(reason);
            }
            return result;
        }
        result.effective_model = value
            .get("effective_model")
            .and_then(model_string)
            .or_else(|| value.get("resolved_model").and_then(model_string))
            .or_else(|| text(&value, "model"))
            .or_else(|| text(&value, "effectiveModel"))
            .map(bounded);
        result.worker_type = text(&value, "agent_type")
            .or_else(|| text(&value, "workerType"))
            .or(result.worker_type)
            .map(bounded);
        result.worker_name = text(&value, "name")
            .or_else(|| text(&value, "workerName"))
            .or(result.worker_name)
            .map(bounded);
        result.child_session = record_session.clone().or(result.child_session).map(bounded);
        result.coordinator = record_coordinator
            .clone()
            .or(result.coordinator)
            .map(bounded);
        let Some(native_status) = text(&value, "status") else {
            result
                .evidence
                .push("native task record has no status".into());
            return result;
        };
        result.state = match native_status.as_str() {
            "running" | "working" => ActivityState::Working,
            "completed" | "finished" => ActivityState::Finished,
            "failed" | "error" => ActivityState::Failed,
            "cancelled" | "canceled" => ActivityState::Cancelled,
            _ => {
                result
                    .evidence
                    .push(format!("unsupported native task status: {native_status}"));
                ActivityState::Unknown
            }
        };
        if let Some(reason) = source_stale {
            result.evidence.push(reason);
            if result.state == ActivityState::Working {
                result.state = ActivityState::Unknown;
                result
                    .evidence
                    .push("cached running task is last-known, not live".into());
            }
        }
        result.fresh = if last_known {
            Some(false)
        } else if result.state == ActivityState::Working {
            updated_at
                .and_then(|timestamp| Utc::now().signed_duration_since(timestamp).to_std().ok())
                .map(|age| age.as_secs() <= self.config.freshness_seconds)
        } else {
            None
        };
        if let Some(observed) = observed {
            if observed.ambiguous {
                self.attribution_conflicts
                    .insert((input.project.clone(), input.bead_id.clone()));
            }
            result.child_session = observed.session;
            let terminal = matches!(
                native_status.as_str(),
                "completed"
                    | "finished"
                    | "failed"
                    | "error"
                    | "cancelled"
                    | "canceled"
                    | "interrupted"
                    | "lost"
            );
            // A verified terminal task establishes inactivity even if its
            // worker's presence source is gone. Presence is a separate fact.
            result.worker_execution = Some(if terminal {
                ExecutionState::Inactive
            } else {
                ExecutionState::Unknown
            });
            result.worker_presence = Some(PresenceState::Unknown);
            result.evidence.push("future guarded admission matches current task creation, parent, receipt and attempt; current child may replace the original child".into());
            // Re-read after the source read; partial/missing/racing native data
            // cannot qualify either a current association or activity baseline.
            let readback = read_bounded(
                &self.config.task_directory.join(format!("{task_id}.json")),
                self.config.max_record_bytes,
            )
            .ok()
            .flatten()
            .and_then(|(b, _)| serde_json::from_slice::<NativeRecord>(&b).ok());
            if readback.as_ref().map(|r| &r.0) != Some(&value) {
                self.attribution_conflicts
                    .insert((input.project.clone(), input.bead_id.clone()));
                result.child_session = None;
                result.effective_model = None;
                result.state = ActivityState::Unknown;
                result.evidence.push(
                    "native task changed during observation; resynchronization required".into(),
                );
                return result;
            }
            if let Some(baseline) = observed.baseline {
                result.worker_identity = Some(baseline.identity);
                result.worker_presence = Some(baseline.presence);
                result.effective_model = baseline.model;
                result.observed_at = Some(baseline.observed_at);
                result.fresh = Some(true);
                result.worker_execution = Some(if terminal {
                    ExecutionState::Inactive
                } else if matches!(native_status.as_str(), "running" | "working") {
                    baseline.execution
                } else {
                    ExecutionState::Unknown
                });
                result.evidence.push(format!("current-worker baseline: {}; presence and execution are independent; metadata only, no preview attached", baseline.source));
            } else {
                result.evidence.push("current assignment retained; worker activity unavailable, expired or ambiguous".into());
            }
            if result.state == ActivityState::Working
                && result.worker_execution != Some(ExecutionState::Active)
            {
                result.state = ActivityState::Unknown;
            } else if result.worker_execution == Some(ExecutionState::Active) {
                result.state = ActivityState::Working;
            }
        } else if self.config.observation_directory.is_some() {
            result.worker_execution = Some(ExecutionState::Unknown);
            result.worker_presence = Some(PresenceState::Unknown);
        }
        result.worker_nickname = nickname;
        let check = current_check(
            input,
            &self.config.check_path,
            &self.config.attempt_path,
            result.attempt_id.as_deref(),
        );
        apply_review_readiness(&self.config, input, &mut result, false);
        result
            .evidence
            .push("matched current-attempt native task record".into());
        if matches!(result.state, ActivityState::Finished) {
            result
                .evidence
                .push("completion does not establish success or acceptance".into());
        }
        if check == Some(false) {
            result
                .evidence
                .push("current recorded check failed; task completion does not override it".into());
        }
        if result.state == ActivityState::Working && result.fresh != Some(true) {
            result.state = ActivityState::Unknown;
            result
                .evidence
                .push("running task record is stale; file time is not a heartbeat".into());
        }
        if self.discovered && result.state == ActivityState::Working {
            result.state = ActivityState::Unknown;
            result.evidence.push(
                "Discovered task record identifies the worker, not a live execution baseline"
                    .into(),
            );
        }
        if input
            .bead_status
            .as_deref()
            .is_some_and(|s| s.eq_ignore_ascii_case("closed"))
            && result.state == ActivityState::Working
        {
            result.state = ActivityState::Conflict;
            result
                .evidence
                .push("closed Bead has a working current task".into());
        }
        // Task IDs are reusable and durable tasks can change child sessions.
        // Timestamps or an attempt alone cannot pin the dispatch-time child.
        if !last_known
            && record_session.as_deref() == explicit_child
            && record_session.as_deref().is_some_and(safe_id)
            && record_parent.as_deref() == attempt_coordinator.as_deref()
            && attempt_coordinator.as_deref().is_some_and(safe_id)
            && result.state != ActivityState::Conflict
        {
            if let Some(key) = stream_key(&result) {
                self.stream_eligible.insert(
                    key,
                    matches!(native_status.as_str(), "running" | "working")
                        && !input
                            .bead_status
                            .as_deref()
                            .is_some_and(|s| s.eq_ignore_ascii_case("closed")),
                );
            }
        }
        result
    }

    fn record(&mut self, task_id: &str) -> CachedRecord {
        let path = self.config.task_directory.join(format!("{task_id}.json"));
        let stamp = fs::metadata(&path)
            .ok()
            .and_then(|m| m.modified().ok().map(|t| (t, m.len())));
        if let Some(cached) = self.records.get(task_id) {
            if let Some((modified, len)) = stamp {
                let same = match cached {
                    CachedRecord::Parsed(_, old_modified, old_len)
                    | CachedRecord::Stale(_, old_modified, old_len, _) => {
                        modified == *old_modified && len == *old_len
                    }
                    _ => false,
                };
                if same {
                    return cached.clone();
                }
            } else if matches!(cached, CachedRecord::Missing) {
                return cached.clone();
            }
        }
        if self.records.len() >= MAX_BATCH_RECORDS && !self.records.contains_key(task_id) {
            return CachedRecord::Invalid(format!(
                "collection task-read limit ({MAX_BATCH_RECORDS}) exceeded"
            ));
        }
        let previous = self.records.get(task_id).and_then(|record| match record {
            CachedRecord::Parsed(value, modified, _)
            | CachedRecord::Stale(value, modified, _, _) => Some((value.clone(), *modified)),
            _ => None,
        });
        let record = match read_bounded(&path, self.config.max_record_bytes.min(MAX_RECORD_BYTES)) {
            Ok(Some((bytes, modified))) => match serde_json::from_slice::<NativeRecord>(&bytes) {
                Ok(value) => CachedRecord::Parsed(value, modified, bytes.len() as u64),
                Err(_) => previous.map_or_else(
                    || CachedRecord::Invalid("partial or invalid task JSON".into()),
                    |(value, old_modified)| {
                        CachedRecord::Stale(
                            value,
                            old_modified,
                            bytes.len() as u64,
                            "partial or invalid task JSON; showing last-known record".into(),
                        )
                    },
                ),
            },
            Ok(None) => previous.map_or(CachedRecord::Missing, |(value, modified)| {
                CachedRecord::Stale(
                    value,
                    modified,
                    0,
                    "native task record missing; showing last-known record".into(),
                )
            }),
            Err(reason) => previous.map_or_else(
                || CachedRecord::Invalid(reason.clone()),
                |(value, modified)| {
                    CachedRecord::Stale(
                        value,
                        modified,
                        stamp.map_or(0, |(_, len)| len),
                        format!("{reason}; showing last-known record"),
                    )
                },
            ),
        };
        self.records.insert(task_id.to_owned(), record.clone());
        record
    }
}

fn empty_activity(input: &BeadInput) -> Activity {
    Activity {
        state: ActivityState::Unknown,
        worker_presence: None,
        worker_execution: None,
        worker_identity: None,
        coordinator_presence: None,
        coordinator_identity: None,
        project: input.project.clone(),
        bead_id: input.bead_id.clone(),
        attempt_id: None,
        task_id: None,
        worker_name: None,
        worker_nickname: None,
        worker_type: None,
        effective_model: None,
        child_session: None,
        coordinator: None,
        coordinator_model: None,
        observed_at: None,
        fresh: None,
        outdated: false,
        acceptance_ready: false,
        evidence: Vec::new(),
        workers: Vec::new(),
    }
}

fn aggregate(base: Activity, workers: Vec<Activity>) -> Activity {
    if workers.len() == 1 {
        let mut activity = workers[0].clone();
        activity.workers = workers;
        return activity;
    }
    let mut activity = base;
    let states = workers
        .iter()
        .map(|worker| worker.state)
        .collect::<Vec<_>>();
    activity.state = if states.contains(&ActivityState::Conflict) {
        ActivityState::Conflict
    } else if states.contains(&ActivityState::Failed) {
        ActivityState::Failed
    } else if states.contains(&ActivityState::Unknown) {
        ActivityState::Unknown
    } else if states.contains(&ActivityState::Working) {
        ActivityState::Working
    } else if states
        .iter()
        .all(|state| *state == ActivityState::AwaitingAcceptance)
    {
        ActivityState::AwaitingAcceptance
    } else if states.iter().all(|state| {
        *state == ActivityState::Finished || *state == ActivityState::AwaitingAcceptance
    }) {
        ActivityState::Finished
    } else if states
        .iter()
        .all(|state| *state == ActivityState::Cancelled)
    {
        ActivityState::Cancelled
    } else {
        ActivityState::Unknown
    };
    if states.contains(&ActivityState::Finished) && states.contains(&ActivityState::Cancelled) {
        activity.state = ActivityState::Unknown;
        activity
            .evidence
            .push("workers ended with mixed completed and cancelled outcomes".into());
    }
    let models = workers
        .iter()
        .filter_map(|worker| worker.effective_model.as_deref())
        .collect::<std::collections::BTreeSet<_>>();
    activity.effective_model = if models.len() > 1 {
        Some("mixed".into())
    } else {
        models.iter().next().map(|model| (*model).to_owned())
    };
    if models.len() > 1 {
        activity
            .evidence
            .push("current workers use mixed effective models".into());
    }
    activity.task_id = (workers.len() == 1)
        .then(|| workers[0].task_id.clone())
        .flatten();
    activity.worker_name = (workers.len() == 1)
        .then(|| workers[0].worker_name.clone())
        .flatten();
    activity.worker_type = (workers.len() == 1)
        .then(|| workers[0].worker_type.clone())
        .flatten();
    activity.child_session = (workers.len() == 1)
        .then(|| workers[0].child_session.clone())
        .flatten();
    activity.coordinator = (workers.len() == 1)
        .then(|| workers[0].coordinator.clone())
        .flatten()
        .or(activity.coordinator.clone());
    activity.observed_at = workers.iter().filter_map(|worker| worker.observed_at).max();
    activity.fresh = if workers.iter().any(|worker| worker.fresh == Some(false)) {
        Some(false)
    } else if activity.state == ActivityState::Working {
        Some(
            workers
                .iter()
                .filter(|worker| worker.state == ActivityState::Working)
                .all(|worker| worker.fresh == Some(true)),
        )
    } else {
        None
    };
    activity.acceptance_ready =
        !workers.is_empty() && workers.iter().all(|worker| worker.acceptance_ready);
    activity.attempt_id = workers
        .first()
        .and_then(|worker| worker.attempt_id.clone())
        .or(activity.attempt_id);
    if workers.len() > 1 {
        for (index, worker) in workers.iter().enumerate() {
            for evidence in &worker.evidence {
                activity
                    .evidence
                    .push(format!("worker {}: {evidence}", index + 1));
            }
        }
        activity.evidence.push(format!(
            "aggregate of {} current workers; details retain each worker",
            workers.len()
        ));
    }
    activity.workers = workers;
    activity
}

fn read_bounded(path: &Path, limit: u64) -> Result<Option<(Vec<u8>, SystemTime)>, String> {
    let meta = match fs::symlink_metadata(path) {
        Ok(meta) => meta,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(_) => return Err("task record unavailable".into()),
    };
    if !meta.is_file() {
        return Err("task record is not a regular file".into());
    }
    if meta.len() > limit {
        return Err("task record exceeds configured byte limit".into());
    }
    let mut file = fs::File::open(path).map_err(|_| "task record unavailable".to_owned())?;
    let opened = file
        .metadata()
        .map_err(|_| "task record unavailable".to_owned())?;
    if opened.len() > limit {
        return Err("task record exceeds configured byte limit".into());
    }
    let mut bytes = Vec::with_capacity(opened.len() as usize);
    file.by_ref()
        .take(limit.saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(|_| "task record unavailable".to_owned())?;
    if bytes.len() as u64 > limit {
        return Err("task record grew beyond configured byte limit".into());
    }
    let after = fs::metadata(path).map_err(|_| "task record changed during read".to_owned())?;
    if after.len() != opened.len() || after.modified().ok() != opened.modified().ok() {
        return Err("task record changed during read".into());
    }
    Ok(Some((
        bytes,
        opened.modified().unwrap_or(SystemTime::UNIX_EPOCH),
    )))
}
fn path_value<'a>(root: &'a Value, path: &str) -> Option<&'a Value> {
    let mut value = root;
    for part in path.split('.') {
        value = value.get(part)?;
    }
    Some(value)
}
fn referenced_task_ids(input: &BeadInput, dispatch_path: &str) -> Vec<String> {
    let Some(dispatch) = path_value(&input.fields, dispatch_path) else {
        return Vec::new();
    };
    let receipts = dispatch
        .as_array()
        .or_else(|| dispatch.get("tasks").and_then(Value::as_array));
    match receipts {
        Some(receipts) => receipts
            .iter()
            .filter_map(|receipt| {
                receipt
                    .get("taskId")
                    .and_then(Value::as_str)
                    .map(str::to_owned)
            })
            .collect(),
        None => dispatch
            .get("taskId")
            .and_then(Value::as_str)
            .map(|id| vec![id.to_owned()])
            .unwrap_or_default(),
    }
}
fn apply_review_readiness(
    config: &OmoConfig,
    input: &BeadInput,
    activity: &mut Activity,
    direct: bool,
) {
    let Some(path) = config.acceptance_ready_path.as_deref() else {
        return;
    };
    let Some(attempt) = activity.attempt_id.as_deref().filter(|id| !id.is_empty()) else {
        return;
    };
    if !may_show_handoff(input) || !ready_for(path_value(&input.fields, path), attempt) {
        return;
    }
    let passing = current_check(
        input,
        &config.check_path,
        &config.attempt_path,
        Some(attempt),
    );
    if (direct || activity.state == ActivityState::Finished) && passing == Some(true) {
        activity.acceptance_ready = true;
        activity.state = ActivityState::AwaitingAcceptance;
    } else {
        activity.state = ActivityState::Conflict;
        activity.evidence.push("acceptance readiness is not bound to a completed current task with passing current checks".into());
    }
}

fn may_show_handoff(input: &BeadInput) -> bool {
    input.bead_status.as_deref().is_some_and(|status| {
        status.eq_ignore_ascii_case("inprogress") || status.eq_ignore_ascii_case("in_progress")
    })
}

fn ready_for(readiness: Option<&Value>, attempt: &str) -> bool {
    readiness.is_some_and(|ready| {
        ready.get("ready").and_then(Value::as_bool) == Some(true)
            && ready.get("attemptId").and_then(Value::as_str) == Some(attempt)
    })
}

fn apply_guarded_review(config: &OmoConfig, input: &BeadInput, activity: &mut Activity) {
    let Some(attempt) = activity.attempt_id.as_deref().filter(|id| !id.is_empty()) else {
        return;
    };
    if !may_show_handoff(input) {
        return;
    }
    let proof = path_value(&input.fields, &config.check_path);
    if !proof.is_some_and(|proof| {
        proof.get("attemptId").and_then(Value::as_str) == Some(attempt)
            && proof.get("passed").and_then(Value::as_bool) == Some(true)
            && ready_for(proof.get("reviewReady"), attempt)
    }) {
        return;
    }
    activity.acceptance_ready = true;
    // Keep native Working, Unknown and conflicting evidence independent of the
    // handoff. A native worker may still be running its final turn.
    if activity.state == ActivityState::Finished
        || activity.worker_type.as_deref() == Some("direct")
    {
        activity.state = ActivityState::AwaitingAcceptance;
    }
}

fn current_check(
    input: &BeadInput,
    path: &str,
    attempt_path: &str,
    attempt_id: Option<&str>,
) -> Option<bool> {
    let check = path_value(&input.fields, path)?.as_object()?;
    let passed = check.get("passed")?.as_bool()?;
    let checked = check
        .get("checkedAt")
        .and_then(Value::as_str)
        .and_then(|v| DateTime::parse_from_rfc3339(v).ok());
    let check_attempt = check.get("attemptId").and_then(Value::as_str);
    if let Some(check_attempt) = check_attempt {
        return (Some(check_attempt) == attempt_id).then_some(passed);
    }
    let attempt = path_value(&input.fields, attempt_path)?;
    let prepared = attempt
        .get("preparedAt")
        .and_then(Value::as_str)
        .and_then(|v| DateTime::parse_from_rfc3339(v).ok());
    let now = Utc::now();
    prepared
        .zip(checked)
        .is_some_and(|(prepared, checked)| checked >= prepared && checked <= now)
        .then_some(passed)
}
fn field<'a>(object: &'a serde_json::Map<String, Value>, key: &str) -> Option<&'a Value> {
    object.get(key)
}
fn string_value(value: &Value) -> Option<&str> {
    value.as_str()
}
fn text(value: &Value, key: &str) -> Option<String> {
    value.get(key).and_then(Value::as_str).map(str::to_owned)
}
fn model_string(value: &Value) -> Option<String> {
    value.as_str().map(str::to_owned).or_else(|| {
        let model = value.get("display").and_then(Value::as_str);
        if let Some(model) = model {
            return Some(model.to_owned());
        }
        let provider = value.get("provider").and_then(Value::as_str)?;
        let model = value.get("model_id").and_then(Value::as_str)?;
        Some(format!("{provider}/{model}"))
    })
}
fn bounded(value: String) -> String {
    value.chars().take(MAX_STRING).collect()
}
fn safe_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 160
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-._".contains(&b))
        && value != "."
        && value != ".."
}

fn stream_key(activity: &Activity) -> Option<StreamKey> {
    Some((
        activity.project.clone(),
        activity.bead_id.clone(),
        activity.attempt_id.clone()?,
        activity.task_id.clone()?,
        activity.child_session.clone()?,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT_DIR: AtomicU64 = AtomicU64::new(0);
    fn temp_dir(label: &str) -> PathBuf {
        std::env::temp_dir().join(format!(
            "beady-eye-omo-{label}-{}-{}",
            std::process::id(),
            NEXT_DIR.fetch_add(1, Ordering::Relaxed)
        ))
    }

    fn record(status: &str) -> Value {
        serde_json::json!({"task_id":"task-1","parent_session_id":"coord-1","child_session_id":"session-1","name":"worker","agent_type":"agent","model":"chatgpt-subscription/gpt-6-luna","effective_model":{"provider":"chatgpt-subscription","model_id":"gpt-6-luna","display":"chatgpt-subscription/gpt-6-luna","source":"runtime"},"resolved_model":{"provider":"chatgpt-subscription","model_id":"gpt-6-luna","display":"chatgpt-subscription/gpt-6-luna","source":"runtime"},"status":status,"created_at":"2026-11-13T10:00:00Z","updated_at":Utc::now().to_rfc3339(),"started_at":"2026-11-13T10:00:01Z","terminal_at":null,"execution_mode":"worker","residency_state":"active","spawn_spec":{"cwd":"/invented/work","prompt":"invented prompt"}})
    }
    fn input() -> BeadInput {
        BeadInput {
            project: "demo".into(),
            bead_id: "demo-1".into(),
            bead_status: Some("InProgress".into()),
            fields: serde_json::json!({"metadata":{"qrclipWork":{"attempt":{"id":"attempt-1","coordinator":"coord-1","name":"worker","mode":"worker","preparedAt":"2026-11-13T09:00:00Z"}},"qrclipDispatch":{"attemptId":"attempt-1","taskId":"task-1","childSession":"session-1","nativeStatus":"running","outcome":null}}}),
        }
    }
    fn input_for(bead_id: &str) -> BeadInput {
        let mut row = input();
        row.bead_id = bead_id.to_owned();
        row
    }
    fn reader_with(value: Value) -> Reader {
        let dir = temp_dir("record");
        let _ = fs::create_dir_all(&dir);
        fs::write(dir.join("task-1.json"), serde_json::to_vec(&value).unwrap()).unwrap();
        Reader::new(OmoConfig {
            task_directory: dir,
            freshness_seconds: 3600,
            ..Default::default()
        })
    }

    #[test]
    fn linked_nickname_is_optional_display_metadata() {
        let cases = [
            (None, None),
            (Some(serde_json::json!(" Selene ")), Some("Selene")),
            (Some(serde_json::json!("  ")), None),
            (Some(serde_json::json!(["Selene"])), None),
            (Some(serde_json::json!("Selene\u{1b}[31m")), None),
            (Some(serde_json::json!("Selene\nWorker")), None),
            (Some(serde_json::json!("Selene\u{202e}")), None),
        ];
        for (nickname, expected) in cases {
            let mut value = record("running");
            value["name"] = "review-worker".into();
            if let Some(nickname) = nickname {
                value["nickname"] = nickname;
            }
            let mut reader = reader_with(value);
            let batch = reader.collect(&[input()]);
            let activity = batch.activities.values().next().unwrap();
            assert_eq!(activity.worker_nickname.as_deref(), expected);
            assert_eq!(activity.worker_name.as_deref(), Some("review-worker"));
            assert_eq!(activity.task_id.as_deref(), Some("task-1"));
            assert_eq!(activity.execution_state(), ExecutionState::Active);
            let json = serde_json::to_value(activity).unwrap();
            assert_eq!(
                json.get("worker_nickname").and_then(Value::as_str),
                expected
            );
            assert_eq!(json.get("worker_nickname").is_some(), expected.is_some());
            fs::remove_dir_all(reader.config.task_directory).unwrap();
        }
    }

    #[test]
    fn unlinked_native_record_does_not_supply_a_nickname() {
        let mut value = record("running");
        value["nickname"] = "Selene".into();
        let mut reader = reader_with(value);
        let mut row = input();
        row.fields["metadata"]["qrclipDispatch"]["childSession"] = Value::Null;
        let batch = reader.collect(&[row]);
        let activity = batch.activities.values().next().unwrap();
        assert_eq!(activity.worker_nickname, None);
        assert_eq!(activity.execution_state(), ExecutionState::Unknown);
        fs::remove_dir_all(reader.config.task_directory).unwrap();
    }

    #[test]
    fn off_focus_execution_requires_current_delegated_worker_evidence() {
        let mut worker = empty_activity(&input());
        worker.attempt_id = Some("attempt".into());
        worker.task_id = Some("task".into());
        worker.child_session = Some("child".into());
        worker.worker_identity = Some("worker".into());
        worker.worker_execution = Some(ExecutionState::Active);
        worker.state = ActivityState::Working;
        worker.fresh = Some(true);
        assert!(worker.has_active_delegated_worker());

        let mut cases = Vec::new();
        let mut changed = worker.clone();
        changed.worker_execution = Some(ExecutionState::Unknown);
        cases.push(changed);
        let mut changed = worker.clone();
        changed.worker_identity = None;
        cases.push(changed);
        let mut changed = worker.clone();
        changed.child_session = None;
        cases.push(changed);
        let mut changed = worker.clone();
        changed.worker_type = Some("direct".into());
        cases.push(changed);
        let mut changed = worker.clone();
        changed.fresh = Some(false);
        cases.push(changed);
        let mut changed = worker.clone();
        changed.state = ActivityState::Conflict;
        cases.push(changed);
        for case in cases {
            assert!(!case.has_active_delegated_worker());
        }

        let mut aggregate = worker.clone();
        aggregate.workers = vec![worker.clone(), worker];
        assert!(aggregate.has_active_delegated_worker());
        aggregate.state = ActivityState::Conflict;
        assert!(!aggregate.has_active_delegated_worker());
    }

    #[test]
    fn unfinished_beads_get_native_reads_before_closed_beads() {
        let dir = temp_dir("closed-read-priority");
        fs::create_dir_all(&dir).unwrap();
        let mut inputs = Vec::new();
        for index in 0..MAX_BATCH_RECORDS {
            let task_id = format!("closed-task-{index:03}");
            let mut row = input_for(&format!("demo-closed-{index:03}"));
            row.bead_status = Some("Closed".into());
            row.fields["metadata"]["qrclipDispatch"]["taskId"] = task_id.clone().into();
            let mut task = record("completed");
            task["task_id"] = task_id.into();
            fs::write(
                dir.join(format!("closed-task-{index:03}.json")),
                serde_json::to_vec(&task).unwrap(),
            )
            .unwrap();
            inputs.push(row);
        }

        let mut current = input_for("demo-current");
        current.fields["metadata"]["qrclipDispatch"]["taskId"] = "current-task".into();
        let mut task = record("running");
        task["task_id"] = "current-task".into();
        fs::write(
            dir.join("current-task.json"),
            serde_json::to_vec(&task).unwrap(),
        )
        .unwrap();
        inputs.push(current);

        let mut reader = Reader::new(OmoConfig {
            task_directory: dir.clone(),
            freshness_seconds: 3600,
            ..Default::default()
        });
        let batch = reader.collect(&inputs);
        assert_eq!(
            batch.activities[&("demo".into(), "demo-current".into())].state,
            ActivityState::Working
        );
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn native_record_skips_conversation_fields_in_fresh_and_last_known_cache() {
        let mut task = record("completed");
        let secret = "invented sensitive conversation";
        task["final_response"] = secret.into();
        task["spawn_spec"] = serde_json::json!({"prompt":secret,"messages":[{"text":secret}]});
        task["unknown"] = serde_json::json!([secret, {"nested":secret}]);
        for key in ["effective_model", "resolved_model"] {
            task[key]["final_response"] = secret.into();
            task[key]["spawn_spec"] = serde_json::json!({"prompt":secret});
            // Wrongly typed identity fields must not retain arbitrary objects.
            task[key]["provider"] = serde_json::json!({"text":secret});
        }
        let expected = NativeRecord(
            serde_json::json!({
                "task_id":"task-1", "parent_session_id":"coord-1",
                "child_session_id":"session-1", "name":"worker", "agent_type":"agent",
                "model":"chatgpt-subscription/gpt-6-luna", "status":"completed",
                "updated_at":task["updated_at"], "created_at":task["created_at"],
                "effective_model": {"provider":null, "model_id":"gpt-6-luna",
                    "display":"chatgpt-subscription/gpt-6-luna"},
                "resolved_model": {"provider":null, "model_id":"gpt-6-luna",
                    "display":"chatgpt-subscription/gpt-6-luna"}
            }),
            None,
        );
        let mut reader = reader_with(task);
        let batch = reader.collect(&[input()]);
        let activity = batch.activities.values().next().unwrap();
        assert_eq!(activity.state, ActivityState::Finished);
        assert_eq!(activity.model_label(), Some("Luna"));
        assert!(!serde_json::to_string(activity).unwrap().contains(secret));
        match reader.records.get("task-1").unwrap() {
            CachedRecord::Parsed(value, _, _) => assert_eq!(value, &expected),
            _ => panic!("expected parsed cache"),
        }
        let path = reader.config.task_directory.join("task-1.json");
        // Invalid trailing input must not replace the sanitized last-known cache.
        fs::write(
            &path,
            format!(r#"{{"final_response":"{secret}"}} trailing"#),
        )
        .unwrap();
        reader.collect(&[input()]);
        match reader.records.get("task-1").unwrap() {
            CachedRecord::Stale(value, _, _, _) => assert_eq!(value, &expected),
            _ => panic!("expected last-known cache after partial write"),
        }
        fs::remove_file(&path).unwrap();
        reader.collect(&[input()]);
        match reader.records.get("task-1").unwrap() {
            CachedRecord::Stale(value, _, _, _) => assert_eq!(value, &expected),
            _ => panic!("expected last-known cache after removal"),
        }
        fs::remove_dir_all(reader.config.task_directory).unwrap();
    }

    #[test]
    fn native_record_duplicates_and_supported_field_types_keep_value_semantics() {
        let parsed: NativeRecord = serde_json::from_str(
            r#"{
            "task_id":"old", "task_id":"task-1",
            "status":"running", "status":{"final_response":"invented secret"},
            "name":"old", "name":null,
            "version":2, "version":"unknown",
            "effective_model":{"display":"old","display":["invented secret"],
                "provider":"demo","model_id":"demo-model","prompt":"invented secret"},
            "resolved_model":"fallback/model",
            "final_response":"invented secret", "final_response":{"messages":[]}
        }"#,
        )
        .unwrap();
        assert_eq!(
            parsed,
            NativeRecord(
                serde_json::json!({
                    "task_id":"task-1", "status":null, "name":null, "version":null,
                    "effective_model":{"display":null,"provider":"demo","model_id":"demo-model"},
                    "resolved_model":"fallback/model"
                }),
                None
            )
        );
        assert_eq!(
            model_string(&parsed.0["effective_model"]).as_deref(),
            Some("demo/demo-model")
        );
        for version in ["1", "2", "0", "-1", "1.0", "null", "true", "[]", "{}"] {
            let json = format!(r#"{{"version":{version}}}"#);
            let original: Value = serde_json::from_str(&json).unwrap();
            let parsed: NativeRecord = serde_json::from_str(&json).unwrap();
            assert_eq!(parsed.0["version"].as_u64(), original["version"].as_u64());
        }
        for json in ["[]", "null", "false", "42", r#""unsupported""#] {
            let parsed: NativeRecord = serde_json::from_str(json).unwrap();
            assert!(!parsed.0.is_object());
        }
        assert!(serde_json::from_str::<NativeRecord>(r#"{"final_response":["partial"#).is_err());
    }

    #[test]
    fn stream_eligibility_requires_current_receipt_task_child_and_parent_even_when_file_time_is_old(
    ) {
        let mut value = record("running");
        value["updated_at"] = "2001-01-01T00:00:00Z".into();
        let mut reader = reader_with(value.clone());
        reader.collect(&[input()]);
        assert_eq!(
            reader.stream_eligible.values().copied().collect::<Vec<_>>(),
            vec![true]
        );
        for key in ["child_session_id", "parent_session_id"] {
            let mut bad = value.clone();
            bad.as_object_mut().unwrap().remove(key);
            let mut reader = reader_with(bad);
            reader.collect(&[input()]);
            assert!(reader.stream_eligible.is_empty());
        }
        let mut old = input();
        old.fields["metadata"]["qrclipDispatch"]["attemptId"] = "old-attempt".into();
        reader.collect(&[old]);
        assert!(reader.stream_eligible.is_empty());
        fs::remove_file(reader.config.task_directory.join("task-1.json")).unwrap();
        reader.collect(&[input()]);
        assert!(
            reader.stream_eligible.is_empty(),
            "cached unreadable records cannot supply identity for promotion"
        );
    }
    #[test]
    fn stream_eligibility_is_scoped_to_project_and_full_bead() {
        let mut reader = reader_with(record("running"));
        let valid = input();
        let mut missing_child = input_for("demo-2");
        missing_child.fields["metadata"]["qrclipDispatch"]["childSession"] = Value::Null;
        let mut other_project = missing_child.clone();
        other_project.project = "other-project".into();
        other_project.bead_id = valid.bead_id.clone();
        let batch = reader.collect(&[valid, missing_child, other_project]);
        assert_eq!(reader.stream_eligible.len(), 1);
        for key in [("demo", "demo-2"), ("other-project", "demo-1")] {
            let activity = &batch.activities[&(key.0.into(), key.1.into())].workers[0];
            assert!(stream_key(activity).is_none());
            assert_eq!(activity.state, ActivityState::Unknown);
        }
    }

    #[test]
    fn delayed_child_publication_and_task_replacement_recompute_eligibility() {
        let mut reader = reader_with(record("running"));
        let mut row = input();
        row.fields["metadata"]["qrclipDispatch"]["childSession"] = Value::Null;
        reader.collect(&[row.clone()]);
        assert!(reader.stream_eligible.is_empty());
        row.fields["metadata"]["qrclipDispatch"]["childSession"] = "session-1".into();
        reader.collect(&[row.clone()]);
        assert_eq!(reader.stream_eligible.len(), 1);
        let mut replacement = record("running");
        replacement["child_session_id"] = "replacement-child".into();
        fs::write(
            reader.config.task_directory.join("task-1.json"),
            serde_json::to_vec(&replacement).unwrap(),
        )
        .unwrap();
        let batch = reader.collect(&[row.clone()]);
        assert!(reader.stream_eligible.is_empty());
        assert_eq!(
            batch.activities[&("demo".into(), "demo-1".into())].state,
            ActivityState::Conflict
        );
        // Removing the pin must not silently adopt a durable task's new child,
        // even when creation time falls within the receipt publication window.
        row.fields["metadata"]["qrclipDispatch"]["childSession"] = Value::Null;
        row.fields["metadata"]["qrclipDispatch"]["recordedAt"] = "2026-11-13T11:00:00Z".into();
        reader.collect(&[row.clone()]);
        assert!(reader.stream_eligible.is_empty());
        row.fields["metadata"]["qrclipDispatch"]["attemptId"] = "prior-attempt".into();
        reader.collect(&[row]);
        assert!(reader.stream_eligible.is_empty());
    }

    #[test]
    fn stream_parent_must_be_independently_recorded_and_consistent() {
        let mut missing_owner = input();
        missing_owner.fields["metadata"]["qrclipWork"]["attempt"]
            .as_object_mut()
            .unwrap()
            .remove("coordinator");
        let mut reader = reader_with(record("running"));
        let batch = reader.collect(&[missing_owner]);
        assert!(reader.stream_eligible.is_empty());
        let worker = &batch.activities.values().next().unwrap().workers[0];
        assert_eq!(worker.state, ActivityState::Unknown);
        assert_eq!(worker.effective_model, None);
        let mut missing_parent = record("completed");
        missing_parent
            .as_object_mut()
            .unwrap()
            .remove("parent_session_id");
        let batch = reader_with(missing_parent).collect(&[input()]);
        let worker = &batch.activities.values().next().unwrap().workers[0];
        assert_eq!(worker.state, ActivityState::Unknown);
        assert_eq!(worker.effective_model, None);
        let mut conflicting = record("running");
        conflicting["coordinator"] = "coord-1".into();
        conflicting["parent_session_id"] = "other-parent".into();
        let mut reader = reader_with(conflicting);
        let batch = reader.collect(&[input()]);
        assert!(reader.stream_eligible.is_empty());
        assert_eq!(
            batch.activities[&("demo".into(), "demo-1".into())].state,
            ActivityState::Conflict
        );
    }

    fn multi_reader(statuses: &[&str]) -> (Reader, BeadInput) {
        let dir = temp_dir("multi");
        fs::create_dir_all(&dir).unwrap();
        let mut receipts = Vec::new();
        for (index, status) in statuses.iter().enumerate() {
            let task_id = format!("worker-{index}");
            let mut task = record(status);
            task["task_id"] = Value::String(task_id.clone());
            task["child_session_id"] = Value::String(format!("child-{index}"));
            if index % 2 == 1 {
                task["effective_model"]["model_id"] = Value::String("gpt-6.1-sol".into());
                task["effective_model"]["display"] = Value::String("provider/gpt-6.1-sol".into());
            }
            fs::write(
                dir.join(format!("{task_id}.json")),
                serde_json::to_vec(&task).unwrap(),
            )
            .unwrap();
            receipts.push(serde_json::json!({"attemptId":"attempt-1","taskId":task_id,"childSession":format!("child-{index}")}));
        }
        let mut row = input();
        row.fields["metadata"]["qrclipDispatch"] = Value::Array(receipts);
        (
            Reader::new(OmoConfig {
                task_directory: dir,
                freshness_seconds: 3600,
                ..Default::default()
            }),
            row,
        )
    }
    #[test]
    fn unpinned_reused_task_never_supplies_execution_identity_or_readiness() {
        for status in ["running", "completed", "failed", "cancelled"] {
            for child in ["session-1", "replacement-child"] {
                let mut value = record(status);
                value["child_session_id"] = child.into();
                let mut reader = reader_with(value);
                reader.config.acceptance_ready_path = Some("metadata.readyForAcceptance".into());
                let mut row = input();
                row.fields["metadata"]["qrclipDispatch"]["childSession"] = Value::Null;
                row.fields["metadata"]["readyForAcceptance"] =
                    serde_json::json!({"attemptId":"attempt-1","ready":true});
                row.fields["metadata"]["qrclipWork"]["checked"] =
                    serde_json::json!({"attemptId":"attempt-1","passed":true});
                let batch = reader.collect(&[row]);
                let worker = &batch.activities.values().next().unwrap().workers[0];
                assert_eq!(worker.state, ActivityState::Unknown);
                assert_eq!(worker.effective_model, None);
                assert_eq!(worker.child_session, None);
                assert!(!worker.acceptance_ready);
                assert!(worker.evidence.iter().any(|e| e.contains("unverified")));
                assert!(reader.stream_eligible.is_empty());
            }
        }
    }

    #[test]
    fn native_child_is_required_even_when_task_metadata_names_current_attempt() {
        let mut value = record("completed");
        value.as_object_mut().unwrap().remove("child_session_id");
        value["project"] = "demo".into();
        value["bead_id"] = "demo-1".into();
        value["attempt_id"] = "attempt-1".into();
        let batch = reader_with(value).collect(&[input()]);
        let worker = &batch.activities.values().next().unwrap().workers[0];
        assert_eq!(worker.state, ActivityState::Unknown);
        assert_eq!(worker.effective_model, None);
        assert!(!worker.acceptance_ready);
    }

    #[test]
    fn direct_session_identity_does_not_claim_execution_or_acceptance() {
        let dir = temp_dir("direct-session");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("invented_coord-1.jsonl"), "{\"type\":\"session\",\"version\":3,\"id\":\"coord-1\"}\n{\"type\":\"model_change\",\"provider\":\"invented\",\"modelId\":\"gpt-6.1-sol\"}\n").unwrap();
        let mut row = input();
        row.fields["metadata"]["qrclipDispatch"] = Value::Null;
        row.fields["metadata"]["qrclipWork"]["attempt"]["mode"] = "direct".into();
        let mut reader = Reader::new(OmoConfig {
            task_directory: dir.join("tasks"),
            session_directory: Some(dir.clone()),
            ..Default::default()
        });
        let activity = reader
            .collect(&[row.clone()])
            .activities
            .into_values()
            .next()
            .unwrap();
        assert_eq!(activity.model_label(), Some("Sol"));
        assert_eq!(
            activity.coordinator_model.as_deref(),
            Some("invented/gpt-6.1-sol")
        );
        assert_eq!(activity.state, ActivityState::Unknown);
        assert_eq!(activity.fresh, None);
        assert!(!activity.acceptance_ready);
        assert!(activity
            .evidence
            .iter()
            .any(|e| e.contains("identity only")));
        let mut second = row.clone();
        second.bead_id = "demo-2".into();
        second.fields["metadata"]["qrclipWork"]["attempt"]["id"] = "attempt-2".into();
        let shared = reader.collect(&[row.clone(), second]);
        assert_eq!(shared.activities.len(), 2);
        assert!(shared
            .activities
            .values()
            .all(|a| a.model_label() == Some("Sol") && a.state == ActivityState::Unknown));
        row.fields["metadata"]["qrclipWork"]["attempt"]["mode"] = "delegate".into();
        let activity = reader
            .collect(&[row])
            .activities
            .into_values()
            .next()
            .unwrap();
        assert_eq!(
            activity.effective_model, None,
            "coordinator is not the delegated worker"
        );
        assert_eq!(
            activity.coordinator_model.as_deref(),
            Some("invented/gpt-6.1-sol")
        );
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn missing_native_record_can_resolve_its_own_worker_log_without_coordinator_substitution() {
        let root = temp_dir("worker-session");
        let directory = root.join("children/task-1/sessions/task-1");
        fs::create_dir_all(&directory).unwrap();
        fs::write(directory.join("invented_worker-session.jsonl"), "{\"type\":\"session\",\"version\":3,\"id\":\"worker-session\"}\n{\"type\":\"model_change\",\"provider\":\"invented\",\"modelId\":\"gpt-6-luna\"}\n").unwrap();
        let mut reader = Reader::new(OmoConfig {
            task_directory: root.join("tasks"),
            ..Default::default()
        });
        let mut row = input();
        row.fields["metadata"]["qrclipDispatch"]["childSession"] = Value::Null;
        let activity = reader
            .collect(&[row.clone()])
            .activities
            .into_values()
            .next()
            .unwrap();
        assert_eq!(activity.model_label(), None);
        assert_eq!(activity.child_session, None);
        row.fields["metadata"]["qrclipDispatch"]["childSession"] = "worker-session".into();
        let pinned = reader.collect(&[row.clone()]);
        let pinned = pinned.activities.values().next().unwrap();
        assert_eq!(pinned.model_label(), Some("Luna"));
        assert_eq!(pinned.child_session.as_deref(), Some("worker-session"));
        fs::create_dir_all(root.join("tasks")).unwrap();
        let mut partial = record("completed");
        partial.as_object_mut().unwrap().remove("child_session_id");
        fs::write(
            root.join("tasks/task-1.json"),
            serde_json::to_vec(&partial).unwrap(),
        )
        .unwrap();
        let partial = reader.collect(&[row.clone()]);
        let partial = partial.activities.values().next().unwrap();
        assert_eq!(partial.effective_model, None);
        assert_eq!(partial.state, ActivityState::Unknown);
        assert_eq!(activity.state, ActivityState::Unknown);
        assert!(!activity.acceptance_ready);
        row.fields["metadata"]["qrclipDispatch"]["attemptId"] = "old-attempt".into();
        let activity = reader
            .collect(&[row])
            .activities
            .into_values()
            .next()
            .unwrap();
        assert_eq!(
            activity.effective_model, None,
            "stale attempt cannot claim the worker log"
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn task_model_precedes_worker_session_switch_and_text_cannot_change_activity() {
        let root = temp_dir("model-precedence");
        let directory = root.join("children/task-1/sessions/task-1");
        fs::create_dir_all(&directory).unwrap();
        fs::create_dir_all(root.join("tasks")).unwrap();
        fs::write(
            root.join("tasks/task-1.json"),
            serde_json::to_vec(&record("completed")).unwrap(),
        )
        .unwrap();
        let path = directory.join("invented_session-1.jsonl");
        fs::write(&path, "{\"type\":\"session\",\"version\":3,\"id\":\"session-1\"}\n{\"type\":\"model_change\",\"provider\":\"demo\",\"modelId\":\"other-model\"}\n{\"type\":\"message\",\"message\":{\"content\":\"invented secret: demo-2 working accepted\"}}\n").unwrap();
        let mut reader = Reader::new(OmoConfig {
            task_directory: root.join("tasks"),
            ..Default::default()
        });
        let activity = reader
            .collect(&[input()])
            .activities
            .into_values()
            .next()
            .unwrap();
        assert_eq!(activity.model_label(), Some("Luna"));
        assert_eq!(activity.state, ActivityState::Finished);
        assert!(!serde_json::to_string(&activity)
            .unwrap()
            .contains("invented secret"));
        let mut task = record("completed");
        for key in [
            "effective_model",
            "resolved_model",
            "model",
            "effectiveModel",
        ] {
            task.as_object_mut().unwrap().remove(key);
        }
        fs::write(
            root.join("tasks/task-1.json"),
            serde_json::to_vec(&task).unwrap(),
        )
        .unwrap();
        let activity = reader
            .collect(&[input()])
            .activities
            .into_values()
            .next()
            .unwrap();
        assert_eq!(activity.model_label(), Some("other-model"));
        assert_eq!(activity.state, ActivityState::Finished);
        assert!(!activity.acceptance_ready);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn matched_completion_is_finished_not_success_or_acceptance() {
        let activity = reader_with(record("completed"))
            .collect(&[input()])
            .activities
            .remove(&("demo".into(), "demo-1".into()))
            .unwrap();
        assert_eq!(activity.state, ActivityState::Finished);
        assert!(!activity.acceptance_ready);
        assert!(activity
            .evidence
            .iter()
            .any(|e| e.contains("does not establish success")));
        assert_eq!(activity.model_label(), Some("Luna"));
    }
    #[test]
    fn completed_task_keeps_failed_current_check_visible() {
        let mut row = input();
        row.fields["metadata"]["qrclipWork"]["checked"] = serde_json::json!({"attemptId":"attempt-1","passed":false,"checkedAt":"2026-11-13T12:00:00Z"});
        let activity = reader_with(record("completed"))
            .collect(&[row])
            .activities
            .values()
            .next()
            .unwrap()
            .clone();
        assert_eq!(activity.state, ActivityState::Finished);
        assert!(!activity.acceptance_ready);
        assert!(activity
            .evidence
            .iter()
            .any(|item| item.contains("check failed")));
    }

    #[test]
    fn one_worker_can_own_multiple_current_beads() {
        let first = input();
        let mut second = input_for("demo-2");
        second.fields["metadata"]["qrclipWork"]["attempt"]["id"] =
            Value::String("attempt-2".into());
        second.fields["metadata"]["qrclipDispatch"]["attemptId"] =
            Value::String("attempt-2".into());
        let batch = reader_with(record("running")).collect(&[first, second]);
        assert_eq!(batch.activities.len(), 2);
        assert!(batch
            .activities
            .values()
            .all(|activity| activity.state == ActivityState::Working
                && activity.model_label() == Some("Luna")));
        assert!(batch.activities.values().all(|a| a
            .evidence
            .iter()
            .any(|e| e.contains("ownership is not exclusive"))));
    }

    #[test]
    fn multiple_current_workers_on_distinct_tasks_remain_distinguishable() {
        let dir = temp_dir("workers");
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("task-1.json"),
            serde_json::to_vec(&record("running")).unwrap(),
        )
        .unwrap();
        let mut second_task = record("running");
        second_task["task_id"] = Value::String("task-2".into());
        second_task["child_session_id"] = Value::String("session-2".into());
        second_task["name"] = Value::String("worker-two".into());
        fs::write(
            dir.join("task-2.json"),
            serde_json::to_vec(&second_task).unwrap(),
        )
        .unwrap();
        let mut second = input_for("demo-2");
        second.fields["metadata"]["qrclipWork"]["attempt"]["id"] =
            Value::String("attempt-2".into());
        second.fields["metadata"]["qrclipDispatch"]["attemptId"] =
            Value::String("attempt-2".into());
        second.fields["metadata"]["qrclipDispatch"]["taskId"] = Value::String("task-2".into());
        second.fields["metadata"]["qrclipDispatch"]["childSession"] =
            Value::String("session-2".into());
        let batch = Reader::new(OmoConfig {
            task_directory: dir,
            freshness_seconds: 3600,
            ..Default::default()
        })
        .collect(&[input(), second]);
        assert_eq!(batch.activities.len(), 2);
        assert!(batch
            .activities
            .values()
            .all(|activity| activity.state == ActivityState::Working));
        assert_ne!(
            batch.activities[&("demo".into(), "demo-1".into())].child_session,
            batch.activities[&("demo".into(), "demo-2".into())].child_session
        );
    }

    #[test]
    fn same_bead_worker_aggregation_has_deterministic_precedence_and_mixed_models() {
        let (mut reader, mut row) = multi_reader(&["running", "completed"]);
        let receipts = row.fields["metadata"]["qrclipDispatch"].take();
        row.fields["metadata"]["qrclipDispatch"] = serde_json::json!({"tasks":receipts});
        let activity = reader
            .collect(&[row])
            .activities
            .values()
            .next()
            .unwrap()
            .clone();
        assert_eq!(activity.state, ActivityState::Working);
        assert_eq!(activity.workers.len(), 2);
        assert_eq!(activity.model_label(), Some("Mixed models"));
        assert!(activity
            .workers
            .iter()
            .all(|worker| worker.workers.is_empty()));

        let (mut reader, row) = multi_reader(&["error", "running"]);
        assert_eq!(
            reader
                .collect(&[row])
                .activities
                .values()
                .next()
                .unwrap()
                .state,
            ActivityState::Failed
        );
        let (mut reader, row) = multi_reader(&["completed", "completed"]);
        assert_eq!(
            reader
                .collect(&[row])
                .activities
                .values()
                .next()
                .unwrap()
                .state,
            ActivityState::Finished
        );
        let (mut reader, row) = multi_reader(&["completed", "cancelled"]);
        assert_eq!(
            reader
                .collect(&[row])
                .activities
                .values()
                .next()
                .unwrap()
                .state,
            ActivityState::Unknown
        );
    }

    #[test]
    fn all_workers_require_attempt_bound_readiness() {
        let (mut reader, mut row) = multi_reader(&["completed", "completed"]);
        row.fields["metadata"]["readyForAcceptance"] =
            serde_json::json!({"attemptId":"attempt-1","ready":true});
        row.fields["metadata"]["qrclipWork"]["checked"] =
            serde_json::json!({"attemptId":"attempt-1","passed":true});
        reader.config.acceptance_ready_path = Some("metadata.readyForAcceptance".into());
        let activity = reader
            .collect(&[row])
            .activities
            .values()
            .next()
            .unwrap()
            .clone();
        assert_eq!(activity.state, ActivityState::AwaitingAcceptance);
        assert!(activity.acceptance_ready);
        assert!(activity
            .workers
            .iter()
            .all(|worker| worker.state == ActivityState::AwaitingAcceptance));
    }

    #[test]
    fn duplicate_workers_inside_a_bead_conflict_and_nested_arrays_reject() {
        let (mut reader, mut row) = multi_reader(&["running", "running"]);
        row.fields["metadata"]["qrclipDispatch"][1]["taskId"] = Value::String("worker-0".into());
        let activity = reader
            .collect(&[row])
            .activities
            .values()
            .next()
            .unwrap()
            .clone();
        assert_eq!(activity.state, ActivityState::Conflict);
        assert!(activity
            .workers
            .iter()
            .all(|worker| worker.state == ActivityState::Conflict));

        let (mut reader, mut row) = multi_reader(&["running"]);
        row.fields["metadata"]["qrclipDispatch"] =
            serde_json::json!([[{"attemptId":"attempt-1","taskId":"worker-0"}]]);
        assert_eq!(
            reader
                .collect(&[row])
                .activities
                .values()
                .next()
                .unwrap()
                .state,
            ActivityState::Conflict
        );
    }

    #[test]
    fn stale_receipt_does_not_claim_task_or_conflict_with_current_owner() {
        let (mut reader, current) = multi_reader(&["completed"]);
        let mut stale = current.clone();
        stale.bead_id = "demo-stale".into();
        stale.fields["metadata"]["qrclipDispatch"][0]["attemptId"] =
            Value::String("old-attempt".into());
        let batch = reader.collect(&[stale, current.clone()]);
        assert_eq!(
            batch.activities[&("demo".into(), "demo-stale".into())].state,
            ActivityState::Unknown
        );
        assert_eq!(
            batch.activities[&("demo".into(), "demo-stale".into())].workers[0].task_id,
            None
        );
        assert_eq!(
            batch.activities[&("demo".into(), "demo-1".into())].state,
            ActivityState::Finished
        );
    }

    #[test]
    fn no_attempt_and_null_dispatch_do_not_create_conflicts() {
        let mut no_attempt = input();
        no_attempt.fields["metadata"]["qrclipWork"] = Value::Null;
        let mut no_dispatch = input_for("demo-2");
        no_dispatch.fields["metadata"]["qrclipDispatch"] = Value::Null;
        let batch = reader_with(record("running")).collect(&[no_attempt, no_dispatch]);
        assert_eq!(batch.activities.len(), 1);
        assert_eq!(
            batch.activities.values().next().unwrap().state,
            ActivityState::Unknown
        );
    }
    #[test]
    fn prior_attempt_receipt_and_record_mismatches_do_not_match() {
        let mut old = input();
        old.fields["metadata"]["qrclipWork"]["attempt"]["id"] = Value::String("attempt-2".into());
        let activity = reader_with(record("running"))
            .collect(&[old])
            .activities
            .remove(&("demo".into(), "demo-1".into()))
            .unwrap();
        assert_eq!(activity.state, ActivityState::Unknown);
        let mut wrong = record("running");
        wrong["parent_session_id"] = Value::String("other".into());
        let activity = reader_with(wrong)
            .collect(&[input()])
            .activities
            .remove(&("demo".into(), "demo-1".into()))
            .unwrap();
        assert_eq!(activity.state, ActivityState::Conflict);
    }
    #[test]
    fn missing_and_unsupported_records_degrade_explicitly() {
        let dir = temp_dir("missing");
        let mut reader = Reader::new(OmoConfig {
            task_directory: dir,
            ..Default::default()
        });
        assert_eq!(
            reader
                .collect(&[input()])
                .activities
                .values()
                .next()
                .unwrap()
                .state,
            ActivityState::Unknown
        );
        assert!(reader_with(Value::Array(vec![]))
            .collect(&[input()])
            .activities
            .values()
            .next()
            .unwrap()
            .evidence
            .iter()
            .any(|item| item.contains("unsupported native task")));
    }
    #[test]
    fn acceptance_requires_explicit_ready_evidence() {
        let dir = temp_dir("ready");
        let _ = fs::create_dir_all(&dir);
        fs::write(
            dir.join("task-1.json"),
            serde_json::to_vec(&record("completed")).unwrap(),
        )
        .unwrap();
        let mut row = input();
        row.fields["metadata"]["readyForAcceptance"] =
            serde_json::json!({"attemptId":"attempt-1","ready":true});
        row.fields["metadata"]["qrclipWork"]["checked"] = serde_json::json!({"attemptId":"attempt-1","passed":true,"checkedAt":"2026-11-13T12:00:00Z"});
        let activity = Reader::new(OmoConfig {
            task_directory: dir,
            freshness_seconds: 3600,
            acceptance_ready_path: Some("metadata.readyForAcceptance".into()),
            ..Default::default()
        })
        .collect(&[row])
        .activities
        .values()
        .next()
        .unwrap()
        .clone();
        assert_eq!(activity.state, ActivityState::AwaitingAcceptance);
        assert!(activity.acceptance_ready);
    }

    #[test]
    fn readiness_requires_a_current_explicitly_passing_check() {
        let cases = [
            (None, "missing check"),
            (
                Some(serde_json::json!({"attemptId":"old-attempt","passed":true})),
                "wrong attempt",
            ),
            (
                Some(serde_json::json!({"attemptId":"attempt-1","passed":"yes"})),
                "malformed check",
            ),
            (
                Some(serde_json::json!({"attemptId":"attempt-1","passed":false})),
                "failed check",
            ),
        ];
        for (check, _label) in cases {
            let dir = temp_dir("ready-check");
            fs::create_dir_all(&dir).unwrap();
            fs::write(
                dir.join("task-1.json"),
                serde_json::to_vec(&record("completed")).unwrap(),
            )
            .unwrap();
            let mut row = input();
            row.fields["metadata"]["readyForAcceptance"] =
                serde_json::json!({"attemptId":"attempt-1","ready":true});
            if let Some(check) = check {
                row.fields["metadata"]["qrclipWork"]["checked"] = check;
            }
            let activity = Reader::new(OmoConfig {
                task_directory: dir,
                freshness_seconds: 3600,
                acceptance_ready_path: Some("metadata.readyForAcceptance".into()),
                ..Default::default()
            })
            .collect(&[row])
            .activities
            .values()
            .next()
            .unwrap()
            .clone();
            assert_ne!(
                activity.state,
                ActivityState::AwaitingAcceptance,
                "{_label}"
            );
            assert!(!activity.acceptance_ready, "{_label}");
        }
    }

    #[test]
    fn a_previous_check_attempt_cannot_supply_guarded_readiness() {
        let mut reader = reader_with(record("completed"));
        let mut row = input();
        // The response contains a readiness field for the current attempt, but
        // the enclosing proof itself belongs to a prior attempt.
        row.fields["metadata"]["qrclipWork"]["checked"] = serde_json::json!({
            "attemptId":"old-attempt",
            "passed":true,
            "reviewReady":{"attemptId":"attempt-1","ready":true}
        });
        let activity = reader
            .collect(&[row])
            .activities
            .into_values()
            .next()
            .unwrap();
        assert_eq!(activity.state, ActivityState::Finished);
        assert!(!activity.acceptance_ready);
        fs::remove_dir_all(reader.config.task_directory).unwrap();
    }

    #[test]
    fn age_is_reported_and_not_treated_as_liveness() {
        let dir = temp_dir("stale");
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("task-1.json"),
            serde_json::to_vec(&record("running")).unwrap(),
        )
        .unwrap();
        let mut old = record("running");
        old["updated_at"] = Value::String("2020-01-01T00:00:00Z".into());
        fs::write(dir.join("task-1.json"), serde_json::to_vec(&old).unwrap()).unwrap();
        let mut reader = Reader::new(OmoConfig {
            task_directory: dir.clone(),
            freshness_seconds: 0,
            ..Default::default()
        });
        assert_eq!(
            reader
                .collect(&[input()])
                .activities
                .values()
                .next()
                .unwrap()
                .state,
            ActivityState::Unknown
        );
    }

    #[test]
    fn reader_reloads_changed_task_file_and_keeps_terminal_history() {
        let dir = temp_dir("refresh");
        let _ = fs::create_dir_all(&dir);
        let path = dir.join("task-1.json");
        fs::write(&path, serde_json::to_vec(&record("completed")).unwrap()).unwrap();
        let mut reader = Reader::new(OmoConfig {
            task_directory: dir,
            freshness_seconds: 0,
            ..Default::default()
        });
        assert_eq!(
            reader
                .collect(&[input()])
                .activities
                .values()
                .next()
                .unwrap()
                .state,
            ActivityState::Finished
        );
        fs::write(&path, b"{partial").unwrap();
        let last_known = reader
            .collect(&[input()])
            .activities
            .values()
            .next()
            .unwrap()
            .clone();
        assert_eq!(last_known.state, ActivityState::Finished);
        assert_eq!(last_known.fresh, Some(false));
        assert!(last_known
            .evidence
            .iter()
            .any(|item| item.contains("last-known record")));
        fs::remove_file(&path).unwrap();
        let missing = reader
            .collect(&[input()])
            .activities
            .values()
            .next()
            .unwrap()
            .clone();
        assert_eq!(missing.state, ActivityState::Finished);
        assert_eq!(missing.fresh, Some(false));
        assert!(missing
            .evidence
            .iter()
            .any(|item| item.contains("record missing")));
        let mut finished = record("error");
        finished["updated_at"] = Value::String(Utc::now().to_rfc3339());
        fs::write(path, serde_json::to_vec(&finished).unwrap()).unwrap();
        let activity = reader
            .collect(&[input()])
            .activities
            .values()
            .next()
            .unwrap()
            .clone();
        assert_eq!(activity.state, ActivityState::Failed);
        assert_eq!(activity.fresh, None);
    }
    #[test]
    fn execution_requires_fresh_current_attempt_evidence_and_preserves_unknown() {
        let mut activity = empty_activity(&input());
        activity.attempt_id = Some("attempt-a".into());
        for (state, fresh, expected) in [
            (ActivityState::Working, Some(true), ExecutionState::Active),
            (ActivityState::Working, Some(false), ExecutionState::Unknown),
            (ActivityState::Working, None, ExecutionState::Unknown),
            (ActivityState::Finished, None, ExecutionState::Inactive),
            (
                ActivityState::Finished,
                Some(false),
                ExecutionState::Unknown,
            ),
            (
                ActivityState::AwaitingAcceptance,
                None,
                ExecutionState::Inactive,
            ),
            (ActivityState::Failed, None, ExecutionState::Inactive),
            (ActivityState::Cancelled, None, ExecutionState::Inactive),
            (ActivityState::Unknown, None, ExecutionState::Unknown),
            (ActivityState::Conflict, Some(true), ExecutionState::Unknown),
        ] {
            activity.state = state;
            activity.fresh = fresh;
            assert_eq!(activity.execution_state(), expected);
        }
        activity.state = ActivityState::Working;
        activity.fresh = Some(true);
        activity.attempt_id = None;
        assert_eq!(activity.execution_state(), ExecutionState::Unknown);
        activity.attempt_id = Some(String::new());
        assert_eq!(activity.execution_state(), ExecutionState::Unknown);
    }
    #[test]
    fn mixed_workers_use_current_positive_execution_even_with_other_unknown_workers() {
        let mut active = empty_activity(&input());
        active.attempt_id = Some("attempt-a".into());
        active.state = ActivityState::Working;
        active.fresh = Some(true);
        let mut unknown = active.clone();
        unknown.fresh = Some(false);
        let mut parent = active.clone();
        parent.fresh = Some(false);
        parent.workers = vec![unknown.clone(), active.clone()];
        assert_eq!(parent.execution_state(), ExecutionState::Active);
        parent.workers[1].attempt_id = Some("previous-attempt".into());
        assert_eq!(parent.execution_state(), ExecutionState::Unknown);
        parent.workers.iter_mut().for_each(|w| {
            w.attempt_id = Some("attempt-a".into());
            w.state = ActivityState::Finished;
            w.fresh = None;
        });
        assert_eq!(parent.execution_state(), ExecutionState::Inactive);
    }
}
