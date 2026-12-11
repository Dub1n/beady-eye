//! Explicit official-CLI capture for inspection, separate from activation binding.

use super::{hex_digest, parse, process, MAX_INPUT};
use anyhow::{ensure, Context, Result};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::{
    path::{Path, PathBuf},
    process::Command,
    sync::atomic::AtomicBool,
    time::{Duration, Instant},
};

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Capture {
    project_dir: PathBuf,
    bd: PathBuf,
    route: Route,
    started_at: DateTime<Utc>,
    captured_at: DateTime<Utc>,
    sha256: String,
}

// Only public routing identity from `bd context`, never credential files.
// Ignore additional context fields (worktree, role, sync settings) without
// retaining them. Known identity fields stay typed, validated and compared.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub(super) struct Route {
    schema_version: u8,
    bd_version: String,
    backend: String,
    beads_dir: PathBuf,
    repo_root: PathBuf,
    is_redirected: bool,
    dolt_mode: String,
    database: String,
    project_id: Option<String>,
    server_host: Option<String>,
    server_port: Option<u16>,
}

impl Capture {
    pub(super) fn read(project: &Path, stop: &AtomicBool) -> Result<(Self, Vec<u8>)> {
        let beads = project.join(".beads");
        ensure!(
            project.canonicalize()? == project
                && beads.symlink_metadata()?.is_dir()
                && beads.canonicalize()? == beads,
            "fresh export requires a real project-local .beads directory"
        );
        let bd = process::executable("bd")?;
        let invoke = |args: &[&str]| -> Result<Vec<u8>> {
            let mut command = Command::new(&bd);
            process::isolated_env(&mut command);
            command
                .current_dir(project)
                .env("BEADS_DIR", &beads)
                .envs([
                    ("BEADS_DOLT_AUTO_START", "0"),
                    ("BD_DOLT_AUTO_START", "false"),
                    ("BD_ROUTING_MODE", "manual"),
                    ("BD_ROUTING_DEFAULT", "."),
                    ("BD_DISABLE_METRICS", "1"),
                    ("BD_NO_HOOKS", "true"),
                    ("GIT_MASTER", "1"),
                ])
                .args(["--sandbox", "--readonly"])
                .args(args);
            process::Live::start(&mut command)
                .context("start official read-only bd export adapter")?
                .wait(Duration::from_secs(12), usize::try_from(MAX_INPUT)?, stop)?
                .checked()
        };
        let started_at = Utc::now();
        let started = Instant::now();
        let route: Route = parse(&invoke(&["--json", "context"])?, "parse bd export context")?;
        ensure!(
            route.schema_version == 1
                && route.bd_version == "1.3.4"
                && route.backend == "dolt"
                && route.beads_dir == beads
                && route.repo_root == project
                && !route.is_redirected
                && matches!(route.dolt_mode.as_str(), "embedded" | "server")
                && (route.dolt_mode != "server"
                    || (route
                        .server_host
                        .as_ref()
                        .is_some_and(|host| !host.trim().is_empty())
                        && route.server_port.is_some_and(|port| port != 0)))
                && !route.database.is_empty(),
            "bd export context did not confirm the supported project and Dolt route"
        );
        // Beads 1.3.4 combines configured created_by exclusions with CLI flags;
        // there is no demonstrated flag bypass. Refuse before reading a subset.
        let config = invoke(&["--json", "config", "show"])?;
        unfiltered_config(&config)?;
        // `--all` includes issues/wisps of every status and type, plus memories.
        let args = ["export", "--all"];
        let bytes = invoke(&args)?;
        let repeated = invoke(&args)?;
        let config_after = invoke(&["--json", "config", "show"])?;
        unfiltered_config(&config_after)?;
        ensure!(
            config == config_after,
            "bd effective config changed during capture"
        );
        let after: Route = parse(&invoke(&["--json", "context"])?, "parse bd export context")?;
        let captured_at = Utc::now();
        ensure!(
            route == after
                && bytes == repeated
                && project.canonicalize()? == project
                && beads.canonicalize()? == beads,
            "bd export changed during capture: discard this snapshot and read again"
        );
        ensure!(
            started.elapsed() <= Duration::from_secs(30)
                && captured_at >= started_at
                && (captured_at - started_at).num_milliseconds() <= 30_000,
            "bd export capture is stale or its observation clock changed"
        );
        Ok((
            Self {
                project_dir: project.to_owned(),
                bd,
                route,
                started_at,
                captured_at,
                sha256: hex_digest(&bytes),
            },
            bytes,
        ))
    }
}

fn unfiltered_config(bytes: &[u8]) -> Result<()> {
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Entry {
        key: String,
        value: String,
        source: String,
    }
    let entries: Vec<Entry> = parse(bytes, "cannot determine bd effective export config")?;
    let mut keys = std::collections::BTreeSet::new();
    for entry in &entries {
        ensure!(
            !entry.key.is_empty() && !entry.source.is_empty() && keys.insert(entry.key.as_str()),
            "cannot determine bd effective export config"
        );
        if entry.key == "export.exclude_owners" {
            ensure!(
                entry.value.is_empty(),
                "bd export has configured creator exclusions; complete inspection refused"
            );
        }
    }
    // Official config show includes these defaults even when exclusions are unset.
    // An empty/partial response must not be mistaken for a known empty setting.
    ensure!(
        keys.contains("export.auto") && keys.contains("export.path"),
        "cannot determine bd effective export config"
    );
    Ok(())
}
