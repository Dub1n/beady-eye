//! Invoke the existing trusted project work writer, never a Beads update.

use super::{policy::Policy, Context};
use crate::cli::coord::{parse, process};
use anyhow::{ensure, Result};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_json::{json, Value};
use std::{path::PathBuf, process::Command, sync::atomic::AtomicBool, time::Duration};

pub(super) struct Writer<'a> {
    pub policy: &'a Policy,
    pub actor: &'a str,
    pub stop: &'a AtomicBool,
}

#[derive(Deserialize)]
struct Grant {
    version: u8,
    project: Option<PathBuf>,
    level: String,
    #[serde(default, rename = "trustedFixtures")]
    fixtures: Vec<String>,
}

#[derive(Deserialize)]
pub(super) struct Current {
    pub id: String,
    pub status: String,
    pub assignee: Option<String>,
    #[serde(default)]
    pub dependencies: Vec<Dependency>,
    pub metadata: Metadata,
}

#[derive(Deserialize)]
pub(super) struct Dependency {
    pub id: String,
    pub dependency_type: String,
}

#[derive(Deserialize)]
pub(super) struct Metadata {
    #[serde(rename = "qrclipWork")]
    pub work: Work,
    #[serde(rename = "qrclipDispatch")]
    pub dispatch: Option<Value>,
}

#[derive(Deserialize)]
pub(super) struct Work {
    pub version: u8,
    pub paths: Vec<String>,
    pub attempt: Option<Attempt>,
    pub accepted: Option<Value>,
    pub checked: Option<Checked>,
    pub fixture: Option<Value>,
    pub refresh: Option<Value>,
}

#[derive(Deserialize)]
pub(super) struct Checked {
    pub passed: bool,
}

#[derive(Deserialize, Serialize, PartialEq, Eq)]
pub(super) struct Attempt {
    pub id: String,
    pub mode: String,
    pub coordinator: String,
}

#[derive(Deserialize)]
pub(super) struct Prepared {
    pub id: String,
    pub attempt: String,
}

#[derive(Deserialize)]
pub(super) struct Accepted {
    pub id: String,
    pub accepted: bool,
}

impl Writer<'_> {
    pub(super) fn authorize(&self) -> Result<()> {
        let grant: Grant = self.call("policy", None)?;
        ensure!(
            grant.version == 1
                && grant.project.as_ref() == Some(&self.policy.project)
                && matches!(grant.level.as_str(), "management" | "delegation")
                && grant.fixtures.contains(&self.policy.fixture),
            "project writer did not grant management and the pinned review fixture"
        );
        Ok(())
    }

    pub(super) fn show(&self, id: &str) -> Result<Current> {
        let current: Current = self.call("show", Some(json!({ "id": id })))?;
        ensure!(
            current.id == id
                && current.metadata.work.version == 1
                && current.metadata.work.fixture.is_none()
                && !current.metadata.work.paths.is_empty(),
            "writer did not resolve the requested ordinary managed work"
        );
        Ok(current)
    }

    pub(super) fn call<T: DeserializeOwned>(
        &self,
        verb: &'static str,
        input: Option<Value>,
    ) -> Result<T> {
        let mut cmd = Command::new(&self.policy.writer);
        process::isolated_env(&mut cmd);
        cmd.current_dir(&self.policy.project)
            .env("BDI_WORK_POLICY", &self.policy.work_policy)
            .env("QRCLIP_AGENT_SESSION", self.actor)
            .env("BD_DISABLE_METRICS", "1")
            .arg(verb);
        if let Some(input) = input {
            cmd.arg(serde_json::to_string(&input)?);
        }
        let output = process::Live::start(&mut cmd)
            .with_context(|| format!("start work writer {verb}"))?
            .wait(Duration::from_secs(60), 2 * 1024 * 1024, self.stop)?;
        // Writer error text may contain issue data. Only a recognized code is
        // printable; unknown errors leave the reserved transition for review.
        if !matches!(output.end, process::End::Exited(code) if code.success()) {
            let code = serde_json::from_slice::<WriterError>(&output.stderr)
                .ok()
                .map(|error| error.code);
            anyhow::bail!(
                "work writer {verb} did not complete: {}",
                match code.as_deref() {
                    Some(
                        "ownership" | "blocked" | "capability" | "unverified" | "state"
                        | "recovery" | "trusted-fixture" | "stale-input",
                    ) => code.as_deref().unwrap_or("unknown"),
                    _ => "inspect the project writer and tracker before retrying",
                }
            );
        }
        parse(&output.stdout, "invalid project writer response")
    }
}

#[derive(Deserialize)]
struct WriterError {
    code: String,
}
