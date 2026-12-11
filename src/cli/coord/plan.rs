use super::{digest, export, graph, hex_digest, parse, read_file, settings, store, MAX_INPUT};
use anyhow::{bail, ensure, Context, Result};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeSet, path::PathBuf, sync::atomic::AtomicBool};

pub(super) const SCHEMA: u8 = 3;

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Input {
    pub project: PathBuf,
    pub scope: graph::Scope,
    pub overrides: settings::Overrides,
    pub export: Option<PathBuf>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub read_export: bool,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Preview {
    schema: u8,
    pub digest: String,
    pub input: Input,
    pub settings: settings::Settings,
    contract: InspectionContract,
    pub source: Source,
    pub nodes: Vec<graph::Node>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct InspectionContract {
    runtime: String,
    role: String,
    prompt_profile: String,
    tools: Vec<String>,
    owned_paths: Vec<PathBuf>,
    expected_exit_code: i32,
    requires_successful_terminal_event: bool,
}

impl Default for InspectionContract {
    fn default() -> Self {
        Self {
            runtime: "omo_print_json".into(),
            role: "inspection".into(),
            prompt_profile: "graph_brief_v1".into(),
            tools: Vec::new(),
            owned_paths: Vec::new(),
            expected_exit_code: 0,
            requires_successful_terminal_event: true,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum Source {
    OfflineExport { sha256: String },
    LocalEmbedded { tracker: store::Binding },
    BdExport { capture: Box<export::Capture> },
}

#[derive(Deserialize)]
struct Ready {
    id: String,
}

impl Preview {
    pub(super) fn tree_root(&self) -> Result<&graph::Key> {
        match &self.input.scope {
            graph::Scope::Tree(root) => Ok(root),
            graph::Scope::AllIssues(_) => bail!("an entire tracker inventory cannot activate"),
        }
    }

    pub(super) fn build(input: Input) -> Result<(Self, String)> {
        Self::observe(input, &AtomicBool::new(false))
    }

    pub(super) fn observe(input: Input, stop: &AtomicBool) -> Result<(Self, String)> {
        ensure!(
            input.project.is_dir() && input.project.canonicalize()? == input.project,
            "expected a canonical project directory"
        );
        let settings = settings::Settings::load(&input.project, &input.overrides)?;
        ensure!(
            !settings.orchestrates() || matches!(input.scope, graph::Scope::Tree(_)),
            "orchestration requires an explicit ownership root"
        );
        ensure!(
            !input.read_export || (input.export.is_none() && !settings.orchestrates()),
            "fresh export reads are inspection only and cannot combine with offline input"
        );
        let (source, beads, ready) = if input.read_export {
            let (capture, bytes) = export::Capture::read(&input.project, stop)?;
            (
                Source::BdExport {
                    capture: Box::new(capture),
                },
                parse_export(&bytes)?,
                None,
            )
        } else if let Some(export) = &input.export {
            let bytes =
                read_file(export, MAX_INPUT).context("read bounded offline Beads export")?;
            let beads = parse_export(&bytes)?;
            (
                Source::OfflineExport {
                    sha256: hex_digest(&bytes),
                },
                beads,
                None,
            )
        } else {
            let tracker = store::Binding::load(&input.project, stop)?;
            let beads = tracker.read(
                &input.project,
                &[
                    "list",
                    "--all",
                    "--include-gates",
                    "--include-ephemeral",
                    "--include-templates",
                    "--include-infra",
                    "--limit",
                    "0",
                    "--max-rows",
                    "10000",
                    "--brief",
                ],
                stop,
            )?;
            let readiness: Vec<Ready> =
                tracker.read(&input.project, &["ready", "--limit", "0"], stop)?;
            let ready: BTreeSet<_> = readiness.into_iter().map(|bead| bead.id).collect();
            (Source::LocalEmbedded { tracker }, beads, Some(ready))
        };
        ensure!(
            beads.len() <= 10000,
            "the tracker exceeds the coordinator's row bound"
        );
        // Beads readiness can be stricter than the subset of edge types we
        // understand. Export previews never grant permission to dispatch.
        let nodes = graph::ownership(&input.scope, beads, ready.as_ref())?;
        for id in &settings.allowed_beads {
            ensure!(
                nodes
                    .iter()
                    .any(|node| node.id == *id && node.eligible_type && !node.ownership_parent),
                "allow-listed bead {id} is not an ordinary work leaf in this ownership tree"
            );
        }
        let shape = graph::shape(&nodes)?;
        let mut contract = InspectionContract::default();
        if settings.orchestrates() {
            contract.role = "software_task_planning".into();
            contract.prompt_profile = "software_task_note_v1".into();
        }
        let mut preview = Self {
            schema: SCHEMA,
            digest: String::new(),
            input,
            settings,
            contract,
            source,
            nodes,
        };
        preview.digest = preview.fingerprint()?;
        Ok((preview, shape))
    }

    pub(super) fn fingerprint(&self) -> Result<String> {
        digest(&(
            self.schema,
            &self.input,
            &self.settings,
            &self.contract,
            &self.source,
            &self.nodes,
        ))
    }
}

fn parse_export(bytes: &[u8]) -> Result<Vec<graph::Bead>> {
    #[derive(serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Memory {
        #[serde(rename = "_type")]
        kind: String,
        key: String,
        value: String,
    }
    #[derive(serde::Deserialize)]
    enum IssueTag {
        #[serde(rename = "issue")]
        Issue,
    }
    #[derive(serde::Deserialize)]
    struct TaggedIssue {
        #[serde(rename = "_type")]
        _kind: IssueTag,
    }
    let mut beads = Vec::new();
    let mut memory_keys = std::collections::BTreeSet::new();
    for line in bytes
        .split(|&b| b == b'\n')
        .filter(|line| !line.iter().all(u8::is_ascii_whitespace))
    {
        let row: serde_json::Value = parse(line, "parse Beads export row")?;
        if row.get("_type").and_then(serde_json::Value::as_str) == Some("issue") {
            let _: TaggedIssue = parse(line, "parse tagged Beads issue export row")?;
            // Flattening buffers fields through Serde's content model, which
            // cannot supply RawValue to the proof decoder. Validate the tag
            // separately, then decode the Bead from the original JSON bytes.
            beads.push(parse(line, "parse tagged Beads issue export row")?);
        } else if row.get("_type").is_some() {
            // Official persistent memories are not issues. Validate the exact
            // tagged format, then discard content; the full byte digest retains
            // their integrity binding without exposing keys/values in previews.
            let memory: Memory = parse(line, "invalid tagged Beads export record")?;
            ensure!(
                memory.kind == "memory"
                    && !memory.key.trim().is_empty()
                    && memory_keys.insert(memory.key),
                "invalid or duplicate tagged Beads export record"
            );
            drop(memory.value);
        } else {
            beads.push(parse(line, "parse Beads issue export row")?);
        }
    }
    Ok(beads)
}
