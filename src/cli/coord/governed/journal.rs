use super::super::{
    parse,
    plan::{Input, Source},
    read_file,
};
use super::policy::Pin;
use anyhow::{ensure, Result};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs::{self, File, OpenOptions},
    io::Write,
    os::unix::fs::{MetadataExt, OpenOptionsExt},
    path::{Path, PathBuf},
};

#[derive(Serialize, Deserialize)]
pub(super) struct Journal {
    pub input: Input,
    pub store: Source,
    pub policy: Pin,
    pub plan_digest: String,
    pub leases: BTreeMap<String, Lease>,
    pub recovered: BTreeMap<String, Recovery>,
    pub actions: u16,
    pub pending: Option<Pending>,
}

#[derive(Serialize, Deserialize)]
pub(super) struct Lease {
    pub attempt: String,
    pub parent: Option<String>,
    pub ancestry: Vec<String>,
    pub reviewer: String,
    pub stage: Stage,
    pub detached: bool,
}

#[derive(Serialize, Deserialize)]
pub(super) struct Recovery {
    pub bead: String,
    pub prior_owner: String,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub(super) enum Stage {
    Working,
    Submitted,
    Rejected,
    Accepted,
}

#[derive(Serialize, Deserialize)]
pub(super) struct Pending {
    operation: String,
    bead: String,
}

pub(super) struct Location(PathBuf);

impl Location {
    pub(super) fn new(path: &Path) -> Result<Self> {
        let path = path.canonicalize()?;
        let meta = fs::metadata(&path)?;
        ensure!(
            meta.is_dir() && meta.mode() & 0o077 == 0,
            "run directory must be private"
        );
        Ok(Self(path))
    }

    pub(super) fn read(&self) -> Result<Journal> {
        parse(
            &read_file(&self.0.join("governed.json"), 256 * 1024)?,
            "invalid governed journal",
        )
    }

    pub(super) fn save(&self, state: &Journal) -> Result<()> {
        let entry = self.0.join("governed.next");
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&entry)?;
        serde_json::to_writer(&mut file, state)?;
        file.write_all(b"\n")?;
        file.sync_all()?;
        fs::rename(entry, self.0.join("governed.json"))?;
        File::open(&self.0)?.sync_all()?;
        Ok(())
    }
}

impl Journal {
    pub(super) fn begin(&mut self, operation: &str, bead: &str, at: &Location) -> Result<()> {
        ensure!(
            self.pending.is_none(),
            "a prior transition has no confirmed outcome; inspect before continuing"
        );
        ensure!(
            self.actions < 128,
            "governed action limit reached; request a new plan"
        );
        self.actions += 1;
        self.pending = Some(Pending {
            operation: operation.into(),
            bead: bead.into(),
        });
        at.save(self)
    }

    pub(super) fn finish(&mut self, at: &Location) -> Result<()> {
        self.pending = None;
        at.save(self)
    }
}
