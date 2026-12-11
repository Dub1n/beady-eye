//! Bind the deliberately narrow embedded tracker backend used by inspection.

use super::{digest, hex_digest, parse, process, read_file, MAX_INPUT};
use anyhow::{bail, ensure, Context, Result};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::{
    io::ErrorKind,
    os::unix::fs::MetadataExt,
    path::{Path, PathBuf},
    process::Command,
    sync::atomic::AtomicBool,
    time::Duration,
};

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Binding {
    bd: PathBuf,
    database: String,
    pub identity: String,
}

#[derive(Deserialize)]
struct TrackerMetadata {
    backend: String,
    database: String,
    dolt_mode: String,
    dolt_database: String,
    dolt_data_dir: Option<String>,
}

#[derive(Deserialize)]
struct Where {
    schema_version: u8,
    path: PathBuf,
    database_path: PathBuf,
    redirected_from: Option<PathBuf>,
}

#[derive(Deserialize)]
struct TrackerContext {
    schema_version: u8,
    bd_version: String,
    backend: String,
    beads_dir: PathBuf,
    repo_root: Option<PathBuf>,
    is_redirected: bool,
    dolt_mode: String,
    database: String,
}

impl Binding {
    pub(super) fn load(project: &Path, stop: &AtomicBool) -> Result<Self> {
        ensure!(
            project.canonicalize()? == project,
            "project path changed since resolution"
        );
        let beads = project.join(".beads");
        for name in ["redirect", ".env", "routes.jsonl"] {
            match beads.join(name).symlink_metadata() {
                Ok(_) => bail!("coordinator refuses redirected or routed trackers"),
                Err(error) if error.kind() == ErrorKind::NotFound => {}
                Err(error) => return Err(error).context("inspect Beads route"),
            }
        }
        let metadata = config_hash(&beads.join("metadata.json"))?
            .context("a fresh embedded `.beads/metadata.json` is required")?;
        let fields: TrackerMetadata = parse(&metadata.0, "parse embedded tracker metadata")?;
        ensure!(
            fields.backend == "dolt" && fields.database == "dolt" && fields.dolt_mode == "embedded"
                && fields.dolt_data_dir.as_deref().is_none_or(str::is_empty)
                && !fields.dolt_database.is_empty() && fields.dolt_database.len() <= 64
                && fields.dolt_database.bytes().all(|b| b.is_ascii_alphanumeric() || b"_-".contains(&b)),
            "only the default project-local embedded Dolt layout can activate; use --export for source previews"
        );
        let db = beads.join("embeddeddolt");
        let database = db.join(&fields.dolt_database);
        let dolt = database.join(".dolt");
        let noms = dolt.join("noms");
        let dirs = [project, &beads, &db, &database, &dolt, &noms]
            .into_iter()
            .map(|path| {
                let info = path
                    .symlink_metadata()
                    .with_context(|| format!("inspect {}", path.display()))?;
                ensure!(
                    info.is_dir() && path.canonicalize()? == path,
                    "tracker directories must be real and project-local"
                );
                Ok((info.dev(), info.ino()))
            })
            .collect::<Result<Vec<_>>>()?;
        let manifest = noms
            .join("manifest")
            .symlink_metadata()
            .context("open Dolt manifest")?;
        ensure!(
            manifest.is_file() && manifest.nlink() == 1,
            "tracker manifest must be an unaliased regular file"
        );
        let configs = ["config.yaml", "config.local.yaml"]
            .into_iter()
            .map(|name| Ok(config_hash(&beads.join(name))?.map(|(_, hash)| hash)))
            .collect::<Result<Vec<_>>>()?;
        let bd = process::executable("bd")?;
        let executable = bd.metadata()?;
        let identity = digest(&(
            dirs,
            metadata.1,
            configs,
            executable.dev(),
            executable.ino(),
            executable.len(),
            executable.mtime(),
            executable.mtime_nsec(),
        ))?;
        let binding = Self {
            bd,
            database: fields.dolt_database,
            identity,
        };
        let where_: Where = binding.read(project, &["where"], stop)?;
        ensure!(
            where_.schema_version == 1
                && where_.path == beads
                && where_.database_path == db
                && where_.redirected_from.is_none(),
            "bd where did not confirm the embedded tracker route"
        );
        let route: TrackerContext = binding.read(project, &["context"], stop)?;
        ensure!(
            route.schema_version == 1
                && route.bd_version == "1.3.4"
                && route.backend == "dolt"
                && route.beads_dir == beads
                && route.repo_root.as_deref().is_none_or(|p| p == project)
                && !route.is_redirected
                && route.dolt_mode == "embedded"
                && route.database == binding.database,
            "bd context did not confirm Beads 1.3.4 and the expected local embedded database"
        );
        Ok(binding)
    }

    pub(super) fn read<T: DeserializeOwned>(
        &self,
        project: &Path,
        args: &[&str],
        stop: &AtomicBool,
    ) -> Result<T> {
        let mut command = Command::new(&self.bd);
        process::isolated_env(&mut command);
        command
            .current_dir(project)
            .env("BEADS_DIR", project.join(".beads"))
            .envs([
                ("BEADS_DOLT_AUTO_START", "0"),
                ("BEADS_DOLT_SHARED_SERVER", "false"),
                ("BD_DOLT_SHARED_SERVER", "false"),
                ("BD_DOLT_AUTO_START", "false"),
                ("BD_ROUTING_MODE", "manual"),
                ("BD_ROUTING_DEFAULT", "."),
                ("BD_DISABLE_METRICS", "1"),
                ("BD_NO_HOOKS", "true"),
                ("GIT_MASTER", "1"),
            ])
            .args(["--sandbox", "--readonly", "--json"])
            .args(args);
        let bytes = process::Live::start(&mut command)
            .context("start read-only bd")?
            .wait(Duration::from_secs(12), usize::try_from(MAX_INPUT)?, stop)?
            .checked()
            .with_context(|| format!("bd {}", args.join(" ")))?;
        parse(&bytes, "parse read-only bd response")
    }
}

fn config_hash(path: &Path) -> Result<Option<(Vec<u8>, String)>> {
    match read_file(path, 64 * 1024) {
        Ok(bytes) => {
            let hash = hex_digest(&bytes);
            Ok(Some((bytes, hash)))
        }
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error).with_context(|| format!("read {}", path.display())),
    }
}
