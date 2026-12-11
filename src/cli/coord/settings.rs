use super::{graph::valid_id, read_file};
use anyhow::{bail, ensure, Context, Result};
use clap::Args;
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    io::ErrorKind,
    path::Path,
};

#[derive(Clone, Debug, Default, Args, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub(super) struct Overrides {
    /// Built-in inspect/strict or a named project preset.
    #[arg(long)]
    preset: Option<String>,
    /// Exact provider/model; required for activation (may come from config).
    #[arg(long)]
    model: Option<String>,
    #[arg(long)]
    max_attempts: Option<u16>,
    #[arg(long)]
    worker_seconds: Option<u16>,
    /// How long to wait at quiescence for tracker changes.
    #[arg(long)]
    idle_seconds: Option<u16>,
    /// Reconcile only explicitly approved ordinary software leaves.
    #[arg(long, requires = "allow_bead")]
    orchestrate: bool,
    /// Approve this full bead ID for a tool-free software planning worker.
    #[arg(long, value_name = "FULL_ID", requires = "orchestrate")]
    allow_bead: Vec<String>,
}

#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Config {
    default_preset: Option<String>,
    defaults: Preferences,
    presets: BTreeMap<String, Preferences>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Guard {
    #[default]
    Unguarded,
    Strict,
}

#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Preferences {
    guard: Option<Guard>,
    model: Option<String>,
    max_attempts: Option<u16>,
    worker_seconds: Option<u16>,
    idle_seconds: Option<u16>,
}

#[derive(Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Settings {
    preset: String,
    pub guard: Guard,
    pub model: Option<String>,
    pub max_attempts: u16,
    pub worker_seconds: u16,
    pub idle_seconds: u16,
    pub allowed_beads: BTreeSet<String>,
}

impl Settings {
    pub(super) fn load(project: &Path, flags: &Overrides) -> Result<Self> {
        let allowed_beads: BTreeSet<_> = flags.allow_bead.iter().cloned().collect();
        let has_allowlist = !allowed_beads.is_empty();
        ensure!(
            flags.orchestrate == has_allowlist
                && allowed_beads.len() <= 64
                && allowed_beads.len() == flags.allow_bead.len()
                && allowed_beads.iter().all(|id| valid_id(id)),
            "orchestration requires 1–64 distinct full bead IDs; use --orchestrate with --allow-bead"
        );
        let config = match read_file(&project.join("bdi-coord.toml"), 64 * 1024) {
            Ok(bytes) => {
                toml::from_str(std::str::from_utf8(&bytes)?).context("parse bdi-coord.toml")?
            }
            Err(error) if error.kind() == ErrorKind::NotFound => Config::default(),
            Err(error) => return Err(error).context("read bdi-coord.toml"),
        };
        let preset = flags
            .preset
            .as_deref()
            .or(config.default_preset.as_deref())
            .unwrap_or("inspect");
        if config.presets.contains_key("inspect") || config.presets.contains_key("strict") {
            bail!("project presets cannot redefine inspect or strict");
        }
        let mut resolved = Self {
            preset: preset.to_owned(),
            guard: Guard::Unguarded,
            model: None,
            max_attempts: 1,
            worker_seconds: 90,
            idle_seconds: 0,
            allowed_beads,
        };
        resolved.apply(&config.defaults);
        match preset {
            "inspect" => {}
            "strict" => resolved.guard = Guard::Strict,
            name => resolved.apply(
                config
                    .presets
                    .get(name)
                    .context("unknown coordinator preset")?,
            ),
        }
        // A finite post-outcome window gives an independent tracker writer
        // time to publish acceptance even when no other worker can start.
        if flags.orchestrate && resolved.idle_seconds == 0 {
            resolved.idle_seconds = 5;
        }
        if let Some(model) = &flags.model {
            resolved.model = Some(model.clone());
        }
        resolved.max_attempts = flags.max_attempts.unwrap_or(resolved.max_attempts);
        resolved.worker_seconds = flags.worker_seconds.unwrap_or(resolved.worker_seconds);
        resolved.idle_seconds = flags.idle_seconds.unwrap_or(resolved.idle_seconds);
        if !(1..=16).contains(&resolved.max_attempts)
            || !(1..=300).contains(&resolved.worker_seconds)
            || resolved.idle_seconds > 60
        {
            bail!("coordinator bounds: max-attempts 1..=16, worker-seconds 1..=300, idle-seconds 0..=60");
        }
        if let Some(model) = &resolved.model {
            let segment = |s: &str| {
                !s.is_empty()
                    && s.len() <= 80
                    && s.as_bytes()[0].is_ascii_alphanumeric()
                    && s.bytes()
                        .all(|c| c.is_ascii_alphanumeric() || b"-_.".contains(&c))
            };
            if !model
                .split_once('/')
                .is_some_and(|(p, m)| segment(p) && segment(m))
            {
                bail!("coordinator model must use an exact provider/model name");
            }
        }
        Ok(resolved)
    }

    pub(super) fn orchestrates(&self) -> bool {
        !self.allowed_beads.is_empty()
    }

    pub(super) fn permits(&self, id: &str) -> bool {
        !self.orchestrates() || self.allowed_beads.contains(id)
    }

    fn apply(&mut self, preferences: &Preferences) {
        // A stricter default cannot be widened by choosing another preset.
        if preferences.guard == Some(Guard::Strict) {
            self.guard = Guard::Strict;
        }
        if let Some(model) = &preferences.model {
            self.model = Some(model.clone());
        }
        self.max_attempts = preferences.max_attempts.unwrap_or(self.max_attempts);
        self.worker_seconds = preferences.worker_seconds.unwrap_or(self.worker_seconds);
        self.idle_seconds = preferences.idle_seconds.unwrap_or(self.idle_seconds);
    }
}
