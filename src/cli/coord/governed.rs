//! Explicit, operator-bound reconciliation and review for a disposable tree.

use super::{
    graph::Node,
    parse,
    plan::{Preview, Source},
    read_file, MAX_INPUT,
};
use anyhow::{bail, ensure, Context, Result};
use clap::{Args, Subcommand};
use serde::Serialize;
use std::{
    fs::DirBuilder,
    os::unix::fs::DirBuilderExt,
    path::{Path, PathBuf},
    process::ExitCode,
    sync::atomic::AtomicBool,
};

mod actions;
mod journal;
mod policy;
mod writer;

use journal::{Journal, Location, Stage};
use policy::Policy;

#[derive(Debug, Args)]
pub(super) struct Governed {
    #[command(subcommand)]
    command: Action,
}

#[derive(Debug, Args)]
struct RunArgs {
    #[arg(long)]
    run_dir: PathBuf,
    #[arg(long)]
    credential: PathBuf,
}

#[derive(Debug, Args)]
struct Target {
    #[command(flatten)]
    run: RunArgs,
    #[arg(long)]
    bead: String,
}

#[derive(Debug, Args)]
struct StoppedClaim {
    #[command(flatten)]
    target: Target,
    #[arg(long)]
    attempt: String,
    #[arg(long)]
    assignee: String,
    #[arg(long)]
    status: String,
    #[arg(
        long,
        required_unless_present = "observed",
        conflicts_with = "observed"
    )]
    evidence: Option<String>,
    #[arg(long)]
    observed: bool,
}

#[derive(Debug, Subcommand)]
enum Action {
    Start {
        #[arg(long)]
        plan: PathBuf,
        #[arg(long)]
        policy: PathBuf,
        #[command(flatten)]
        run: RunArgs,
        #[arg(long)]
        disposable: bool,
    },
    Reconcile(RunArgs),
    Prepare(Target),
    Submit(Target),
    Reject(Target),
    Accept(Target),
    Recover(StoppedClaim),
}

impl Governed {
    pub(super) fn run(&self) -> Result<ExitCode> {
        use Action::*;
        let action = &self.command;
        let stop = AtomicBool::new(false);
        match action {
            Start {
                plan,
                policy,
                run,
                disposable,
            } => start(plan, policy, run, *disposable, &stop)?,
            _ => {
                let args = match action {
                    Reconcile(args) => args,
                    Prepare(target) | Submit(target) | Reject(target) | Accept(target) => {
                        &target.run
                    }
                    Recover(claim) => &claim.target.run,
                    Start { .. } => bail!("unexpected start action"),
                };
                let at = Location::new(&args.run_dir)?;
                let unlocked = at.read()?;
                let _project = super::run::reserve_project_path(&unlocked.input.project)?;
                let mut state = at.read()?;
                ensure!(
                    state.input.project == unlocked.input.project,
                    "run binding changed"
                );
                let (policy, pin) = Policy::load(&state.policy.path, &state.input.project)?;
                ensure!(
                    pin == state.policy,
                    "governed operator policy or writer changed; require a fresh plan"
                );
                let actor = policy.actor(&args.credential)?;
                let (fresh, _) = Preview::observe(state.input.clone(), &stop)?;
                ensure!(
                    fresh.source == state.store,
                    "project tracker binding changed"
                );
                let tree = Tree::load(&fresh, &policy)?;
                if matches!(action, Reconcile(_)) {
                    ensure!(actor == policy.operator, "only the operator may reconcile");
                }
                if state.pending.is_none() && tree.detach_moved(&mut state) {
                    at.save(&state)?;
                }
                if let Reconcile(_) = action {
                    report(&state, &tree)?;
                } else {
                    let writer = writer::Writer {
                        policy: &policy,
                        actor,
                        stop: &stop,
                    };
                    actions::transition(action, &mut state, &at, &tree, &writer)?;
                    // Always publish the post-transition projection, not a
                    // stale assertion based on what the operation requested.
                    let (updated, _) = Preview::observe(state.input.clone(), &stop)?;
                    ensure!(
                        updated.source == state.store,
                        "project tracker binding changed"
                    );
                    report(&state, &Tree::load(&updated, &policy)?)?;
                }
            }
        }
        Ok(ExitCode::SUCCESS)
    }
}

fn start(
    plan: &Path,
    policy_file: &Path,
    args: &RunArgs,
    is_disposable: bool,
    stop: &AtomicBool,
) -> Result<()> {
    ensure!(is_disposable, "governed start requires --disposable");
    let expected: Preview = parse(
        &read_file(plan, MAX_INPUT)?,
        "invalid governed start preview",
    )?;
    ensure!(
        expected.fingerprint()? == expected.digest
            && matches!(expected.source, Source::LocalEmbedded { .. }),
        "governed start requires an intact preview of a local embedded tracker"
    );
    expected.tree_root()?;
    let _project = super::run::reserve_project_path(&expected.input.project)?;
    let (policy, pin) = Policy::load(policy_file, &expected.input.project)?;
    let actor = policy.actor(&args.credential)?;
    ensure!(
        actor == policy.operator,
        "only the operator may start a governed run"
    );
    let (fresh, _) = Preview::observe(expected.input, stop)?;
    ensure!(
        fresh.digest == expected.digest,
        "start preview is stale; replan before granting the dynamic scope"
    );
    let tree = Tree::load(&fresh, &policy)?;
    writer::Writer {
        policy: &policy,
        actor,
        stop,
    }
    .authorize()?;
    let dir = args
        .run_dir
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."))
        .canonicalize()?
        .join(
            args.run_dir
                .file_name()
                .context("name a fresh private run directory")?,
        );
    ensure!(
        !dir.starts_with(&fresh.input.project),
        "run directory must be outside the checkout"
    );
    DirBuilder::new().mode(0o700).create(&dir)?;
    let state = Journal {
        input: fresh.input.clone(),
        store: fresh.source.clone(),
        policy: pin,
        plan_digest: fresh.digest.clone(),
        leases: Default::default(),
        recovered: Default::default(),
        actions: 0,
        pending: None,
    };
    Location::new(&dir)?.save(&state)?;
    report(&state, &tree)
}

struct Tree<'a> {
    nodes: &'a [Node],
    root: &'a str,
    policy: &'a Policy,
}

impl<'a> Tree<'a> {
    fn load(fresh: &'a Preview, policy: &'a Policy) -> Result<Self> {
        let key = fresh.tree_root()?;
        ensure!(
            policy.root == String::from(key.clone()),
            "operator policy does not bind this root"
        );
        let tree = Self {
            nodes: &fresh.nodes,
            root: &key.id,
            policy,
        };
        ensure!(
            tree.selected().count() <= 64,
            "governed selection exceeds 64 current beads"
        );
        Ok(tree)
    }

    fn selected(&self) -> impl Iterator<Item = &Node> {
        self.nodes.iter().filter(|node| {
            node.governance.ordinary
                && node.governance.managed
                && node
                    .governance
                    .labels
                    .contains(&self.policy.selection_label)
                && self.reviewer(node).is_some()
        })
    }

    fn reviewer(&self, node: &Node) -> Option<&str> {
        if node.id == self.root {
            Some(&self.policy.root_approver)
        } else {
            self.policy
                .parent_owners
                .get(node.parent.as_deref()?)
                .map(String::as_str)
        }
    }

    fn approved(&self, id: &str) -> Result<&Node> {
        self.selected()
            .find(|node| node.id == id)
            .context("bead is not in the current authorized selection")
    }

    fn descendants_accepted(&self, node: &Node) -> bool {
        let Ok(ancestry) = self.ancestry(node) else {
            return false;
        };
        let mut pending = vec![(node.id.as_str(), ancestry.len())];
        let mut seen = std::collections::BTreeSet::new();
        while let Some((parent, depth)) = pending.pop() {
            for child in self
                .nodes
                .iter()
                .filter(|child| child.parent.as_deref() == Some(parent))
            {
                if depth >= 16
                    || !seen.insert(child.id.as_str())
                    || seen.len() > 64
                    || child.status != "closed"
                    || !(child.kind == "gate" || child.governance.recorded_accepted)
                {
                    return false;
                }
                pending.push((&child.id, depth + 1));
            }
        }
        true
    }

    fn dependencies_closed(&self, node: &Node) -> bool {
        node.blockers.values().all(super::graph::Blocker::satisfied)
            && node.governance.relations_supported
    }

    fn scope(&self, node: &Node) -> Result<serde_json::Value> {
        Ok(
            serde_json::json!({"path":self.ancestry(node)?,"label":self.policy.selection_label,"parent":node.parent}),
        )
    }

    fn ancestry(&self, node: &Node) -> Result<Vec<String>> {
        let mut path = vec![node.id.clone()];
        let mut current = node;
        while current.id != self.root {
            let parent = current
                .parent
                .as_deref()
                .context("ownership path is missing its parent")?;
            current = self
                .nodes
                .iter()
                .find(|next| next.id == parent)
                .context("ownership path escaped the root")?;
            path.push(parent.to_owned());
            ensure!(path.len() <= 16, "governed ownership depth exceeds 16");
        }
        Ok(path)
    }

    fn detach_moved(&self, state: &mut Journal) -> bool {
        let mut changed = false;
        for (id, lease) in &mut state.leases {
            if lease.stage != Stage::Accepted
                && !lease.detached
                && !self.approved(id).is_ok_and(|node| {
                    node.parent == lease.parent
                        && self.reviewer(node) == Some(lease.reviewer.as_str())
                        && self.ancestry(node).is_ok_and(|path| path == lease.ancestry)
                })
            {
                lease.detached = true;
                changed = true;
            }
        }
        changed
    }
}

#[derive(Serialize)]
struct Selected<'a> {
    bead: &'a str,
    status: &'a str,
    stage: &'static str,
}

fn report(state: &Journal, tree: &Tree<'_>) -> Result<()> {
    let selected: Vec<_> = tree
        .selected()
        .map(|node| {
            let detached = state
                .leases
                .get(&node.id)
                .is_some_and(|lease| lease.detached);
            let lease = state.leases.get(&node.id).filter(|lease| {
                lease.parent == node.parent
                    && tree.reviewer(node) == Some(&lease.reviewer)
                    && node.governance.assignee.as_deref()
                        == Some(&format!("omo:{}", lease.attempt))
            });
            let stage = if node.status == "closed" {
                if matches!(
                    node.disposition,
                    super::graph::Disposition::RecordedAccepted
                ) || node.governance.recorded_accepted
                {
                    "accepted"
                } else {
                    "closed_without_acceptance"
                }
            } else if detached {
                "changed_elsewhere"
            } else if let Some(lease) = lease {
                match lease.stage {
                    Stage::Working => "working",
                    Stage::Submitted => "waiting_for_acceptance",
                    Stage::Rejected => "rejected",
                    Stage::Accepted => "changed_elsewhere",
                }
            } else if node.governance.submitted_check {
                "waiting_for_acceptance"
            } else if node.status == "open" && node.governance.assignee.is_none() {
                if tree.dependencies_closed(node) && tree.descendants_accepted(node) {
                    "ready"
                } else {
                    "waiting_for_dependencies"
                }
            } else {
                "owner_unresolved"
            };
            Selected {
                bead: &node.id,
                status: &node.status,
                stage,
            }
        })
        .collect();
    super::document(&serde_json::json!({
        "plan_digest": state.plan_digest, "selected": selected,
        "all_selected_accepted": !selected.is_empty() && selected.iter().all(|row| row.stage == "accepted"),
        "out_of_scope": state.leases.keys().filter(|id| !tree.selected().any(|node| &node.id == *id)).collect::<Vec<_>>(),
        "pending": state.pending,
    }))
}
