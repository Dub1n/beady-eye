use super::digest;
use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

mod proof;
mod scope;

pub(super) use scope::{valid_id, Key, Project, Scope};

#[derive(Debug, Deserialize)]
pub(super) struct Bead {
    pub id: String,
    issue_type: String,
    status: String,
    assignee: Option<String>,
    parent: Option<String>,
    #[serde(default)]
    priority: u8,
    #[serde(default)]
    dependencies: Vec<Edge>,
    metadata: Option<proof::Metadata>,
    #[serde(default)]
    ephemeral: bool,
    #[serde(default)]
    pinned: bool,
    #[serde(default)]
    is_template: bool,
    #[serde(default)]
    labels: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
struct Edge {
    depends_on_id: String,
    #[serde(rename = "type")]
    kind: String,
}

impl Bead {
    fn recorded_acceptance(&self) -> bool {
        self.status == "closed"
            && self
                .metadata
                .as_ref()
                .is_some_and(|record| record.matches_owner(self.assignee.as_deref()))
    }

    fn work_leaf(&self) -> bool {
        matches!(
            self.issue_type.as_str(),
            "task" | "bug" | "feature" | "chore"
        ) && !self.ephemeral
            && !self.pinned
            && !self.is_template
    }
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Disposition {
    NonWork,
    OwnershipParent,
    UnsupportedDependency,
    DependencyCycle,
    RecordedAccepted,
    ClosedWithoutAcceptance,
    NotOpenUnassigned,
    WaitingForBlocker,
    NotReady,
    Ready,
}

#[derive(Debug, Deserialize, Serialize)]
pub(super) struct Node {
    pub id: String,
    pub parent: Option<String>,
    pub blockers: BTreeMap<String, Blocker>,
    pub disposition: Disposition,
    /// Export-only ancestry evidence; never changes native admission checks.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inherited_readiness: Option<InheritedReadiness>,
    pub priority: u8,
    pub kind: String,
    pub status: String,
    assigned: bool,
    pub eligible_type: bool,
    pub ownership_parent: bool,
    unsupported_edges: BTreeSet<String>,
    /// Present in a full inventory; protects edges that do not influence
    /// readiness from disappearing from the preview.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    dependencies: Option<Vec<Edge>>,
    /// Optional workflow projection for the explicit coordinator, never a grant.
    #[serde(default)]
    pub governance: Governance,
    #[serde(default)]
    pub related: BTreeSet<String>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub(super) enum InheritedReadiness {
    Clear,
    WaitingForBlocker { ancestor: String, blocker: String },
    Unavailable { ancestor: String },
    OwnershipCycle { ancestor: String },
}

#[derive(Debug, Default, Deserialize, Serialize)]
pub(super) struct Governance {
    pub labels: Vec<String>,
    pub assignee: Option<String>,
    pub managed: bool,
    pub submitted_check: bool,
    pub ordinary: bool,
    pub recorded_accepted: bool,
    pub relations_supported: bool,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Blocker {
    Missing,
    Open,
    ClosedWithoutAcceptance,
    RecordedAccepted,
    ClosedGate,
}

impl Blocker {
    pub(super) fn satisfied(&self) -> bool {
        matches!(self, Self::RecordedAccepted | Self::ClosedGate)
    }
}

pub(super) fn ownership(
    requested: &Scope,
    beads: Vec<Bead>,
    ready: Option<&BTreeSet<String>>,
) -> Result<Vec<Node>> {
    let mut index = BTreeMap::new();
    let mut parents = BTreeMap::new();
    let mut children = BTreeMap::<String, Vec<String>>::new();
    for bead in beads {
        if !valid_id(&bead.id) || index.contains_key(&bead.id) {
            bail!("tracker did not return unique full bead IDs");
        }
        if bead.metadata.as_ref().is_some_and(|record| !record.valid()) {
            bail!("invalid metadata.qrclipWork for bead {}: expected a work object or one JSON encoding of a work object", bead.id);
        }
        let mut edges = bead
            .dependencies
            .iter()
            .filter(|e| e.kind == "parent-child")
            .map(|e| e.depends_on_id.as_str())
            .chain(bead.parent.as_deref().filter(|p| !p.is_empty()));
        if let Some(parent) = edges.next() {
            if !valid_id(parent) || edges.any(|edge| edge != parent) {
                bail!("ambiguous ownership edge for {}", bead.id);
            }
            parents.insert(bead.id.clone(), parent.to_owned());
            children
                .entry(parent.to_owned())
                .or_default()
                .push(bead.id.clone());
        }
        index.insert(bead.id.clone(), bead);
    }
    let include_dependencies = matches!(requested, Scope::AllIssues(_));
    let scope: BTreeSet<_> = match requested {
        Scope::Tree(root) => {
            index
                .get(&root.id)
                .context("root full ID absent from the selected tracker or export")?;
            let mut pending = vec![root.id.as_str()];
            let mut scope = BTreeSet::new();
            while let Some(id) = pending.pop() {
                if !scope.insert(id) {
                    bail!("cycle in the requested ownership tree at {id}");
                }
                if let Some(branch) = children.get(id) {
                    pending.extend(branch.iter().map(String::as_str));
                }
            }
            scope
        }
        Scope::AllIssues(_) => index.keys().map(String::as_str).collect(),
    };
    let cycle = cycle_blocked(&index);
    scope
        .into_iter()
        .map(|id| {
            let bead = index
                .get(id)
                .context("ownership tree contains a missing bead")?;
            let blockers: BTreeMap<_, _> = bead
                .dependencies
                .iter()
                .filter(|e| e.kind == "blocks")
                .map(|edge| {
                    (
                        edge.depends_on_id.clone(),
                        match index.get(&edge.depends_on_id) {
                            None => Blocker::Missing,
                            Some(blocker) if blocker.status != "closed" => Blocker::Open,
                            Some(blocker) if blocker.issue_type == "gate" => Blocker::ClosedGate,
                            Some(blocker) if blocker.recorded_acceptance() => {
                                Blocker::RecordedAccepted
                            }
                            Some(_) => Blocker::ClosedWithoutAcceptance,
                        },
                    )
                })
                .collect();
            let unsupported_edges: BTreeSet<_> = bead
                .dependencies
                .iter()
                .filter(|edge| !matches!(edge.kind.as_str(), "parent-child" | "blocks" | "related"))
                .map(|edge| edge.kind.clone())
                .collect();
            let assigned = bead
                .assignee
                .as_deref()
                .is_some_and(|name| !name.is_empty());
            let inherited_readiness = ready
                .is_none()
                .then(|| inherited_readiness(id, &parents, &index));
            let disposition = if !bead.work_leaf() {
                Disposition::NonWork
            } else if children.contains_key(id) {
                Disposition::OwnershipParent
            } else if !unsupported_edges.is_empty() {
                Disposition::UnsupportedDependency
            } else if cycle.contains(id) {
                Disposition::DependencyCycle
            } else if bead.recorded_acceptance() {
                Disposition::RecordedAccepted
            } else if bead.status == "closed" {
                Disposition::ClosedWithoutAcceptance
            } else if bead.status != "open" || assigned {
                Disposition::NotOpenUnassigned
            } else if !blockers.values().all(Blocker::satisfied)
                || matches!(
                    inherited_readiness,
                    Some(InheritedReadiness::WaitingForBlocker { .. })
                )
            {
                Disposition::WaitingForBlocker
            } else if matches!(
                inherited_readiness,
                Some(
                    InheritedReadiness::Unavailable { .. }
                        | InheritedReadiness::OwnershipCycle { .. }
                )
            ) || ready.is_some_and(|set| !set.contains(id))
            {
                Disposition::NotReady
            } else {
                Disposition::Ready
            };
            Ok(Node {
                id: id.to_owned(),
                parent: parents.get(id).cloned(),
                blockers,
                disposition,
                inherited_readiness,
                priority: bead.priority,
                kind: bead.issue_type.clone(),
                status: bead.status.clone(),
                assigned,
                eligible_type: bead.work_leaf(),
                ownership_parent: children.contains_key(id),
                unsupported_edges,
                governance: Governance {
                    labels: bead.labels.clone(),
                    assignee: bead.assignee.clone().filter(|name| !name.is_empty()),
                    managed: bead.metadata.as_ref().is_some_and(proof::Metadata::managed),
                    submitted_check: bead
                        .metadata
                        .as_ref()
                        .is_some_and(proof::Metadata::passing_check),
                    ordinary: matches!(
                        bead.issue_type.as_str(),
                        "task" | "epic" | "bug" | "chore" | "feature"
                    ) && !bead.is_template
                        && !bead.pinned
                        && !bead.ephemeral,
                    recorded_accepted: bead.recorded_acceptance(),
                    relations_supported: !cycle.contains(id)
                        && bead.dependencies.iter().all(|edge| {
                            matches!(edge.kind.as_str(), "parent-child" | "blocks" | "related")
                        }),
                },
                related: bead
                    .dependencies
                    .iter()
                    .filter(|edge| edge.kind == "related")
                    .map(|edge| edge.depends_on_id.clone())
                    .collect(),
                dependencies: include_dependencies.then(|| {
                    let mut edges = bead.dependencies.clone();
                    edges.sort();
                    edges
                }),
            })
        })
        .collect()
}

/// Beads 1.3.4 propagates blockedness down nonterminal parent-child edges.
/// Closed/pinned ancestors stop propagation; an open parent alone does not block.
/// Unsupported relations and absent ancestry cannot establish export readiness.
fn inherited_readiness(
    id: &str,
    parents: &BTreeMap<String, String>,
    index: &BTreeMap<String, Bead>,
) -> InheritedReadiness {
    let mut seen = BTreeSet::from([id]);
    let mut current = id;
    let mut unavailable = None;
    while let Some(parent) = parents.get(current) {
        if !seen.insert(parent.as_str()) {
            return InheritedReadiness::OwnershipCycle {
                ancestor: parent.clone(),
            };
        }
        let Some(ancestor) = index.get(parent) else {
            return InheritedReadiness::Unavailable {
                ancestor: parent.clone(),
            };
        };
        if matches!(ancestor.status.as_str(), "closed" | "pinned") {
            break;
        }
        for edge in &ancestor.dependencies {
            match edge.kind.as_str() {
                "blocks" => match index.get(&edge.depends_on_id) {
                    Some(target) if !matches!(target.status.as_str(), "closed" | "pinned") => {
                        return InheritedReadiness::WaitingForBlocker {
                            ancestor: parent.clone(),
                            blocker: edge.depends_on_id.clone(),
                        };
                    }
                    None => unavailable = Some(parent.clone()),
                    Some(_) => {}
                },
                "parent-child" | "related" => {}
                _ => unavailable = Some(parent.clone()),
            }
        }
        current = parent;
    }
    match unavailable {
        Some(ancestor) => InheritedReadiness::Unavailable { ancestor },
        None => InheritedReadiness::Clear,
    }
}

/// Remove everything whose local prerequisites can be ordered. What remains
/// is a cycle or transitively waits on one; either case must not dispatch.
fn cycle_blocked(index: &BTreeMap<String, Bead>) -> BTreeSet<&str> {
    let mut incoming = BTreeMap::new();
    let mut waiting = BTreeMap::<&str, Vec<&str>>::new();
    let mut ready = Vec::new();
    for (id, bead) in index {
        let edges = bead
            .dependencies
            .iter()
            .filter(|edge| edge.kind == "blocks" && index.contains_key(&edge.depends_on_id));
        let mut degree = 0_usize;
        for edge in edges {
            degree += 1;
            waiting.entry(&edge.depends_on_id).or_default().push(id);
        }
        if degree == 0 {
            ready.push(id.as_str());
        } else {
            incoming.insert(id.as_str(), degree);
        }
    }
    while let Some(done) = ready.pop() {
        if let Some(dependents) = waiting.remove(done) {
            for dependent in dependents {
                if let Some(degree) = incoming.get_mut(dependent) {
                    *degree -= 1;
                    if *degree == 0 {
                        incoming.remove(dependent);
                        ready.push(dependent);
                    }
                }
            }
        }
    }
    incoming.into_keys().collect()
}

pub(super) fn shape(nodes: &[Node]) -> Result<String> {
    digest(
        &nodes
            .iter()
            .map(|node| {
                (
                    &node.id,
                    &node.parent,
                    &node.kind,
                    node.priority,
                    node.eligible_type,
                    node.blockers.keys().collect::<Vec<_>>(),
                    &node.unsupported_edges,
                )
            })
            .collect::<Vec<_>>(),
    )
}

#[cfg(test)]
mod tests;
