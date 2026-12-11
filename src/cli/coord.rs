//! Explicit BDI coordinator commands; the viewer has no dependency on this loop.

use anyhow::{bail, Context, Result};
use clap::{Args, Subcommand};
use serde::{de::DeserializeOwned, Serialize};
use sha2::{Digest, Sha256};
use std::{
    fs::OpenOptions,
    io::{self, Read},
    os::unix::fs::OpenOptionsExt,
    path::{Path, PathBuf},
    process::ExitCode,
};

mod export;
mod governed;
mod graph;
mod plan;
mod process;
mod run;
mod settings;
mod store;

pub(super) const MAX_INPUT: u64 = 32 * 1024 * 1024;

#[derive(Debug, Args)]
pub(super) struct Coordinator {
    #[command(subcommand)]
    command: Action,
}

#[derive(Debug, Subcommand)]
enum Action {
    /// Reconcile and review a disposable subtree through the authorized work writer.
    Governed(governed::Governed),
    /// Preview an ownership tree or an entire tracker without dispatch.
    Plan {
        #[arg(long)]
        project_dir: PathBuf,
        #[arg(
            long,
            value_name = "PROJECT:FULL_ID",
            required_unless_present = "all_issues"
        )]
        root: Option<graph::Key>,
        /// Inventory every issue and edge; this preview cannot activate.
        #[arg(long, value_name = "PROJECT", conflicts_with = "root")]
        all_issues: Option<graph::Project>,
        /// Preview an offline export instead of opening the project's tracker.
        #[arg(long, conflicts_with = "read_export")]
        export: Option<PathBuf>,
        /// Fresh official bd read-only export; inspection only, never activation.
        #[arg(long, conflicts_with = "orchestrate")]
        read_export: bool,
        /// Emit the complete preview as compact JSON.
        #[arg(long)]
        compact: bool,
        #[command(flatten)]
        overrides: settings::Overrides,
    },
    /// Run the preview in the foreground; no writes to the checkout or tracker.
    Activate {
        #[arg(long)]
        plan: PathBuf,
        /// Fresh private directory outside the checkout.
        #[arg(long)]
        run_dir: PathBuf,
        /// Attest this is an independent disposable checkout and tracker.
        #[arg(long)]
        disposable: bool,
    },
    /// Read the last persisted status, not a process liveness probe.
    Status {
        #[arg(long)]
        run_dir: PathBuf,
    },
}

impl Coordinator {
    pub(super) fn run(&self) -> Result<ExitCode> {
        match &self.command {
            Action::Governed(governed) => governed.run(),
            Action::Plan {
                project_dir,
                root,
                all_issues,
                export,
                read_export,
                compact,
                overrides,
            } => {
                let project = project_dir
                    .canonicalize()
                    .context("resolve project directory")?;
                let scope = match (root, all_issues) {
                    (Some(root), None) => graph::Scope::Tree(root.clone()),
                    (None, Some(project)) => graph::Scope::AllIssues(project.clone()),
                    _ => bail!("select one ownership root or an entire tracker"),
                };
                let input = plan::Input {
                    project,
                    scope,
                    overrides: overrides.clone(),
                    read_export: *read_export,
                    export: export
                        .as_ref()
                        .map(|path| path.canonicalize())
                        .transpose()
                        .context("resolve offline export")?,
                };
                let preview = plan::Preview::build(input)?.0;
                if *compact {
                    super::print_document(&serde_json::to_string(&preview)?)?;
                } else {
                    document(&preview)?;
                }
                Ok(ExitCode::SUCCESS)
            }
            Action::Activate {
                plan,
                run_dir,
                disposable,
            } => {
                if !disposable {
                    bail!(
                        "activation requires --disposable and an independent checkout and tracker"
                    );
                }
                run::activate(plan, run_dir)
            }
            Action::Status { run_dir } => {
                document(&run::read_status(run_dir)?)?;
                Ok(ExitCode::SUCCESS)
            }
        }
    }
}

fn document(value: &impl Serialize) -> Result<()> {
    Ok(super::print_document(&serde_json::to_string_pretty(
        value,
    )?)?)
}

fn digest(value: &impl Serialize) -> Result<String> {
    Ok(hex_digest(&serde_json::to_vec(value)?))
}

fn hex_digest(bytes: &[u8]) -> String {
    const HEX: &[u8] = b"0123456789abcdef";
    let mut hex = String::with_capacity(64);
    for byte in Sha256::digest(bytes) {
        hex.push(char::from(HEX[usize::from(byte >> 4)]));
        hex.push(char::from(HEX[usize::from(byte & 0x0f)]));
    }
    hex
}

fn read_file(path: &Path, limit: u64) -> io::Result<Vec<u8>> {
    let file = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(path)?;
    let info = file.metadata()?;
    if !info.is_file() || info.len() > limit {
        return Err(io::Error::other("expected a bounded regular file"));
    }
    let mut bytes = Vec::new();
    file.take(limit + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > limit {
        return Err(io::Error::other("file grew past the size limit"));
    }
    Ok(bytes)
}

fn parse<T: DeserializeOwned>(bytes: &[u8], context: &'static str) -> Result<T> {
    // Serde's message can embed a rejected value from the source row.
    serde_json::from_slice(bytes).map_err(|error| {
        anyhow::anyhow!(
            "{context} at line {}, column {}",
            error.line(),
            error.column()
        )
    })
}
