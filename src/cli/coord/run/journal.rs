//! Private, atomically published status for the foreground coordinator.

use crate::cli::coord::{graph::Node, parse, read_file, MAX_INPUT};
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File, OpenOptions},
    io::{self, Write},
    os::unix::fs::OpenOptionsExt,
    path::{Path, PathBuf},
};

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Phase {
    Active,
    Quiescent,
    AttemptLimit,
    Stale,
    Stopped,
    Failed,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum State {
    Reserved,
    Running,
    Exited,
    Failed,
    TimedOut,
    Stopped,
    OutputLimit,
    Unconfirmed,
}

#[derive(Deserialize, Serialize)]
pub(super) struct Attempt {
    pub bead: String,
    pub state: State,
    pub exit_code: Option<i32>,
    pub native_terminal: bool,
}

#[derive(Deserialize, Serialize)]
pub(in crate::cli::coord) struct Status {
    pub schema: u8,
    pub plan_digest: String,
    pub project: PathBuf,
    pub root: String,
    pub(super) phase: Phase,
    pub reason: Option<String>,
    pub(super) attempts: Vec<Attempt>,
    pub nodes: Vec<Node>,
}

impl Status {
    pub(super) fn persist(&self, dir: &Path) -> Result<()> {
        let staged = dir.join("status.next");
        let mut file = private_file(&staged)?;
        serde_json::to_writer_pretty(&mut file, self)?;
        file.write_all(b"\n")?;
        file.sync_all()?;
        fs::rename(staged, dir.join("status.json"))?;
        File::open(dir)?.sync_all()?;
        Ok(())
    }
}

pub(super) fn private_file(path: &Path) -> io::Result<File> {
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(path)
}

pub(in crate::cli::coord) fn read_status(dir: &Path) -> Result<Status> {
    parse(
        &read_file(&dir.join("status.json"), MAX_INPUT)?,
        "parse coordinator status",
    )
}
