use super::super::{hex_digest, parse, read_file};
use anyhow::{ensure, Context, Result};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    os::unix::fs::MetadataExt,
    path::{Path, PathBuf},
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Policy {
    pub version: u8,
    pub project: PathBuf,
    pub root: String,
    pub writer: PathBuf,
    pub work_policy: PathBuf,
    pub selection_label: String,
    pub fixture: String,
    pub operator: String,
    pub worker: String,
    pub root_approver: String,
    pub parent_owners: BTreeMap<String, String>,
    credentials: BTreeMap<String, String>,
    #[serde(default)]
    pub stopped: BTreeMap<String, Stopped>,
    pub activity: Option<Activity>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Activity {
    pub task_directory: PathBuf,
    pub observation_directory: PathBuf,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Stopped {
    pub bead: String,
    pub assignee: String,
    pub status: String,
    pub coordinator: String,
    pub evidence: String,
}

#[derive(Serialize, Deserialize, PartialEq, Eq)]
pub(super) struct Pin {
    pub path: PathBuf,
    pub digest: String,
    pub writer_digest: String,
    work_policy_digest: String,
    activity_places: Vec<(u64, u64)>,
}

pub(super) fn private_external(path: &Path, project: &Path) -> Result<()> {
    ensure!(
        path.is_absolute() && path.canonicalize()? == path && !path.starts_with(project),
        "operator files must use canonical absolute paths outside the checkout"
    );
    let metadata = path.symlink_metadata()?;
    ensure!(
        metadata.is_file() && metadata.nlink() == 1 && metadata.mode() & 0o077 == 0,
        "operator files must be private unaliased regular files"
    );
    Ok(())
}

fn valid_atom(value: &str) -> bool {
    super::super::graph::valid_id(value)
}

impl Policy {
    pub(super) fn load(path: &Path, project: &Path) -> Result<(Self, Pin)> {
        private_external(path, project)?;
        let bytes = read_file(path, 128 * 1024)?;
        let policy: Self = parse(&bytes, "invalid governed operator policy")?;
        ensure!(
            policy.version == 1
                && policy.project == project
                && valid_atom(&policy.fixture)
                && valid_atom(&policy.selection_label)
                && policy.parent_owners.len() <= 64
                && policy.stopped.len() <= 64
                && policy.credentials.len() <= 68,
            "unsupported policy or policy does not bind this project"
        );
        ensure!(
            policy.writer.is_absolute()
                && policy.writer.canonicalize()? == policy.writer
                && !policy.writer.starts_with(project),
            "writer must be an explicitly trusted external executable"
        );
        let writer = policy.writer.symlink_metadata()?;
        ensure!(
            writer.is_file() && writer.mode() & 0o111 != 0 && writer.mode() & 0o022 == 0,
            "writer must be executable and not writable by group or other"
        );
        private_external(&policy.work_policy, project)?;
        let unique_hashes = policy.credentials.values().collect::<BTreeSet<_>>();
        ensure!(
            unique_hashes.len() == policy.credentials.len()
                && policy.credentials.iter().all(|(actor, hash)| {
                    valid_atom(actor)
                        && hash.len() == 64
                        && hash
                            .bytes()
                            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
                }),
            "credentials must pin distinct SHA-256 values and valid principals"
        );
        ensure!(
            policy.operator != policy.worker
                && policy.operator != policy.root_approver
                && policy.worker != policy.root_approver,
            "operator, worker and root approver must be distinct"
        );
        for actor in [&policy.operator, &policy.worker, &policy.root_approver] {
            ensure!(
                policy.credentials.contains_key(actor),
                "a required principal has no credential"
            );
        }
        for (bead, actor) in &policy.parent_owners {
            ensure!(
                valid_atom(bead)
                    && policy.credentials.contains_key(actor)
                    && actor != &policy.worker
                    && actor != &policy.operator,
                "parent owners must be explicitly credentialed non-worker reviewers"
            );
        }
        let mut activity_places = Vec::new();
        if let Some(activity) = &policy.activity {
            for dir in [&activity.task_directory, &activity.observation_directory] {
                ensure!(
                    dir.is_absolute() && dir.canonicalize()? == *dir && !dir.starts_with(project),
                    "activity sources must be canonical directories outside the checkout"
                );
                let info = dir.symlink_metadata()?;
                ensure!(
                    info.is_dir() && info.mode() & 0o022 == 0,
                    "activity directory is not trusted"
                );
                activity_places.push((info.dev(), info.ino()));
            }
            ensure!(
                activity_places[0] != activity_places[1],
                "activity inputs must use different directories"
            );
        }
        let pin = Pin {
            path: path.to_owned(),
            digest: hex_digest(&bytes),
            writer_digest: hex_digest(&read_file(&policy.writer, 16 * 1024 * 1024)?),
            work_policy_digest: hex_digest(&read_file(&policy.work_policy, 128 * 1024)?),
            activity_places,
        };
        Ok((policy, pin))
    }

    pub(super) fn actor(&self, credential: &Path) -> Result<&str> {
        private_external(credential, &self.project)?;
        let bytes = read_file(credential, 4096)?;
        ensure!(bytes.len() >= 24, "credential file is too short");
        let supplied = hex_digest(&bytes);
        self.credentials
            .iter()
            .find(|(_, expected)| {
                supplied
                    .bytes()
                    .zip(expected.bytes())
                    .fold(0, |diff, (a, b)| diff | (a ^ b))
                    == 0
            })
            .map(|(actor, _)| actor.as_str())
            .context("invalid governed credential")
    }
}
