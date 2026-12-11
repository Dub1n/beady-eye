use super::journal::{private_file, Attempt, State};
use crate::cli::coord::{plan::Preview, process};
use anyhow::{ensure, Context, Result};
use serde::Deserialize;
use std::{
    fs::File,
    io::Write,
    os::unix::fs::MetadataExt,
    path::{Path, PathBuf},
    process::Command,
};

pub(super) struct Runtime {
    binary: PathBuf,
    identity: Binary,
    model: String,
}

#[derive(PartialEq, Eq)]
struct Binary {
    device: u64,
    inode: u64,
    bytes: u64,
    modified: (i64, i64),
}

impl Binary {
    fn read(path: &Path) -> std::io::Result<Self> {
        let m = path.metadata()?;
        Ok(Self {
            device: m.dev(),
            inode: m.ino(),
            bytes: m.len(),
            modified: (m.mtime(), m.mtime_nsec()),
        })
    }
}

impl Runtime {
    pub(super) fn load(model: &str) -> Result<Self> {
        let binary = process::executable("omo")?;
        let identity = Binary::read(&binary)?;
        Ok(Self {
            binary,
            identity,
            model: model.to_owned(),
        })
    }

    pub(super) fn start(&self, preview: &Preview, bead: &str) -> Result<process::Live> {
        ensure!(
            self.identity == Binary::read(&self.binary)?,
            "OmO executable changed during the run"
        );
        let task = if preview.settings.orchestrates() {
            "Give a brief implementation-and-verification checklist for an ordinary software task. \
            No task details are supplied; do not invent any. Decline security testing or \
            offensive work. Your note does not implement, close, or accept the bead."
        } else {
            "In two short sentences identify the planned bead and explain that \
            your inspection result is not a Beads acceptance."
        };
        let prompt = format!(
            "You are a tool-free BDI worker. Do not ask for tools, \
            make changes, or claim acceptance. No project files or issue text \
            were supplied. {task}\n\
            Bead: {bead}\nRoot: {}",
            preview.tree_root()?.id,
        );
        let mut cmd = Command::new(&self.binary);
        process::isolated_env(&mut cmd);
        cmd.current_dir(&preview.input.project).args([
            "-p",
            "--mode",
            "json",
            "--no-session",
            "--no-extensions",
            "--no-skills",
            "--no-context-files",
            "--no-prompt-templates",
            "--no-themes",
            "--no-tools",
            "--no-ask-user",
            "--no-approve",
            "--no-model-fallback",
            "--no-recommended-models",
            "--no-nested-agents",
            "--pi-rules-disabled",
            "--offline",
            "--model",
            &self.model,
            "--",
            &prompt,
        ]);
        process::Live::start(&mut cmd).context("spawn bounded OmO print worker")
    }
}

pub(super) struct Streams(File, File);

impl Streams {
    pub(super) fn open(dir: &Path, index: usize) -> Result<Self> {
        Ok(Self(
            private_file(&dir.join(format!("worker-{index}.jsonl")))?,
            private_file(&dir.join(format!("worker-{index}.stderr")))?,
        ))
    }

    pub(super) fn write(mut self, output: process::Output) -> Result<()> {
        self.0.write_all(&output.stdout)?;
        self.1.write_all(&output.stderr)?;
        self.0.sync_all()?;
        self.1.sync_all()?;
        Ok(())
    }
}

#[derive(Deserialize)]
struct Event {
    #[serde(rename = "type")]
    kind: String,
    #[serde(default)]
    messages: Vec<Message>,
}

#[derive(Deserialize)]
struct Message {
    role: String,
    #[serde(rename = "stopReason")]
    stop_reason: Option<String>,
}

impl Attempt {
    pub(super) fn record(&mut self, output: &process::Output) {
        self.native_terminal = output
            .stdout
            .split(|&b| b == b'\n')
            .filter_map(|line| serde_json::from_slice::<Event>(line).ok())
            .rfind(|event| event.kind == "agent_end")
            .and_then(|event| {
                event
                    .messages
                    .into_iter()
                    .rfind(|message| message.role == "assistant")
            })
            .and_then(|message| message.stop_reason)
            .is_some_and(|reason| reason == "stop");
        self.state = match output.end {
            process::End::Exited(status) => {
                self.exit_code = status.code();
                if !status.success() {
                    State::Failed
                } else if self.native_terminal {
                    State::Exited
                } else {
                    State::Unconfirmed
                }
            }
            process::End::TimedOut => State::TimedOut,
            process::End::Stopped => State::Stopped,
            process::End::OutputLimit => State::OutputLimit,
        };
    }
}
