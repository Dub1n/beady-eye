//! Read-only discovery of the local, workspace-keyed native task store.
use super::{read_bounded, OmoConfig};
use crate::config::Project;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

pub(crate) fn discover(project: &Project) -> Option<OmoConfig> {
    if !project.observe_omo || project.database.is_some() {
        return None;
    }
    let root = std::env::var_os("OMO_AGENT_DIR")
        .or_else(|| std::env::var_os("OMO_CODING_AGENT_DIR"))
        .map(PathBuf::from)
        .or_else(|| std::env::home_dir().map(|home| home.join(".omo/agent")))?;
    let workspace = project.path.canonicalize().ok()?;
    let directory = registered_tasks(&root, &workspace)?;
    Some(OmoConfig {
        task_directory: directory,
        ..OmoConfig::default()
    })
}

fn registered_tasks(root: &Path, workspace: &Path) -> Option<PathBuf> {
    if !root.is_absolute() || root.canonicalize().ok()? != root {
        return None;
    }
    let index = root.join("rpc/task-stores.json");
    if index.canonicalize().ok()? != index {
        return None;
    }
    let (bytes, _) = read_bounded(&index, 256 * 1024).ok()??;
    let index: serde_json::Value = serde_json::from_slice(&bytes).ok()?;
    let stores = index.get("stores")?.as_object()?;
    if index.get("version")?.as_u64()? != 1 || stores.len() > 1024 {
        return None;
    }
    let hash: String = Sha256::digest(workspace.to_str()?.as_bytes())
        .iter()
        .take(6)
        .map(|byte| format!("{byte:02x}"))
        .collect();
    let name = workspace.file_name()?.to_str()?;
    let store = root
        .join("projects")
        .join(format!("{name}-{hash}"))
        .join("senpi-task");
    if !stores.contains_key(store.to_str()?) {
        return None;
    }
    let tasks = store.join("tasks");
    (tasks.canonicalize().ok()? == tasks && tasks.is_dir()).then_some(tasks)
}
