use super::{
    journal::{Journal, Lease, Location, Recovery, Stage},
    writer::{Accepted, Current, Prepared, Writer},
    Action, Node, StoppedClaim, Tree,
};
use anyhow::{bail, ensure, Context, Result};
use serde_json::{json, Value};

// The writer's budget includes the fixture, guarded Beads reads and proof
// publication. Leave headroom below its separate 60-second process deadline.
const ACCEPTANCE_CHECK_BUDGET_MS: u32 = 40_000;

pub(super) fn transition(
    action: &Action,
    state: &mut Journal,
    at: &Location,
    tree: &Tree<'_>,
    writer: &Writer<'_>,
) -> Result<()> {
    ensure!(
        state.pending.is_none(),
        "a prior transition has no confirmed outcome; inspect before continuing"
    );
    let target = match action {
        Action::Prepare(target)
        | Action::Submit(target)
        | Action::Reject(target)
        | Action::Accept(target) => target,
        Action::Recover(claim) => &claim.target,
        Action::Start { .. } | Action::Reconcile(_) => bail!("unexpected transition"),
    };
    let node = tree.approved(&target.bead)?;
    let reviewer = tree.reviewer(node).context("parent owner not configured")?;
    let actor = writer.actor;
    match action {
        Action::Recover(_) => ensure!(
            actor == writer.policy.operator,
            "only the operator may recover"
        ),
        Action::Submit(_) => ensure!(
            actor == writer.policy.worker,
            "only the designated worker may submit"
        ),
        Action::Prepare(_) | Action::Reject(_) | Action::Accept(_) => ensure!(
            actor == reviewer,
            "only the authorized parent owner or root approver may review this bead"
        ),
        Action::Start { .. } | Action::Reconcile(_) => bail!("unexpected transition"),
    }
    writer.authorize()?;
    let current = writer.show(&node.id)?;
    consistent(node, &current)?;
    let scope = tree.scope(node)?;
    match action {
        Action::Prepare(_) => {
            ensure!(
                state.leases.len() < 64 && !state.leases.contains_key(&node.id),
                "bead already prepared in this run or attempt limit reached"
            );
            ensure!(
                current.status == "open" && node.governance.assignee.is_none(),
                "work is not open and unassigned"
            );
            ensure!(
                tree.descendants_accepted(node) && tree.dependencies_closed(node),
                "unresolved dependencies or unaccepted ownership descendants"
            );
            state.begin("prepare", &node.id, at)?;
            let prepared: Prepared = writer.call(
                "prepare",
                Some(json!({
                    "id":node.id,"mode":"direct","name":writer.policy.worker,"governedScope":scope
                })),
            )?;
            ensure!(
                prepared.id == node.id && is_attempt(&prepared.attempt),
                "writer did not confirm a fresh attempt"
            );
            state.leases.insert(
                node.id.clone(),
                Lease {
                    attempt: prepared.attempt,
                    parent: node.parent.clone(),
                    ancestry: tree.ancestry(node)?,
                    reviewer: reviewer.into(),
                    stage: Stage::Working,
                    detached: false,
                },
            );
        }
        Action::Recover(claim) => {
            recover(claim, state, at, writer, &current, scope)?;
        }
        Action::Submit(_) | Action::Reject(_) | Action::Accept(_) => {
            let lease = state
                .leases
                .get(&node.id)
                .context("no governed attempt for this bead")?;
            ensure!(
                !lease.detached
                    && lease.parent == node.parent
                    && lease.ancestry == tree.ancestry(node)?
                    && lease.reviewer == reviewer
                    && current.status == "in_progress"
                    && owns(&current, &lease.attempt, reviewer, "direct"),
                "current parent or work owner changed; attempt cannot transfer"
            );
            ensure!(
                tree.dependencies_closed(node) && tree.descendants_accepted(node),
                "unresolved dependencies or unaccepted ownership descendants"
            );
            let (operation, stage) = match action {
                Action::Submit(_) if matches!(lease.stage, Stage::Working | Stage::Rejected) => {
                    ("submit", Stage::Submitted)
                }
                Action::Reject(_) if lease.stage == Stage::Submitted => ("reject", Stage::Rejected),
                Action::Accept(_) if lease.stage == Stage::Submitted => ("accept", Stage::Accepted),
                _ => bail!("requested transition is not valid in this submission stage"),
            };
            let attempt = lease.attempt.clone();
            state.begin(operation, &node.id, at)?;
            if stage == Stage::Accepted {
                let checked: super::writer::Checked = writer.call("check", Some(json!({
                    "id":node.id,"attempt":attempt,"kind":"functional","trustedFixture":writer.policy.fixture,
                    "budgetMs":ACCEPTANCE_CHECK_BUDGET_MS,"governedScope":scope
                })))?;
                if !checked.passed {
                    // A completed negative check is a definite outcome. Keep
                    // uncertain writer calls frozen, but return this owned
                    // submission to reviewable rework instead of stranding it
                    // behind an unfinished acceptance intent.
                    state
                        .leases
                        .get_mut(&node.id)
                        .context("missing governed attempt")?
                        .stage = Stage::Rejected;
                    state.finish(at)?;
                    bail!("project acceptance check did not pass; attempt rejected for rework; inspect the work writer's check receipt");
                }
                let accepted: Accepted = writer.call("accept", Some(json!({
                    "id":node.id,"attempt":attempt,"review":"Authorized parent review of the submitted attempt.",
                    "governedScope":scope
                })))?;
                ensure!(
                    accepted.id == node.id && accepted.accepted,
                    "writer did not confirm acceptance"
                );
            }
            state
                .leases
                .get_mut(&node.id)
                .context("missing governed attempt")?
                .stage = stage;
        }
        Action::Start { .. } | Action::Reconcile(_) => bail!("unexpected transition"),
    }
    state.finish(at)
}

fn recover(
    claim: &StoppedClaim,
    state: &mut Journal,
    at: &Location,
    writer: &Writer<'_>,
    current: &Current,
    scope: Value,
) -> Result<()> {
    ensure!(
        current.assignee.as_deref() == Some(&claim.assignee)
            && current.status == claim.status
            && matches!(claim.status.as_str(), "in_progress" | "blocked")
            && is_attempt(&claim.attempt)
            && current.metadata.work.checked.is_none()
            && current.metadata.work.accepted.is_none()
            && current.metadata.work.refresh.is_none()
            && !state.recovered.contains_key(&claim.attempt)
            && !state.leases.contains_key(&current.id),
        "stopped-owner evidence does not match current unsubmitted work"
    );
    let (reason, release) = if claim.observed {
        let release = observed_release(writer, claim, current)?;
        (
            format!(
                "Fresh qualified native terminal evidence for {}",
                release.task
            ),
            Some(release),
        )
    } else {
        let attestation = writer
            .policy
            .stopped
            .get(&claim.attempt)
            .context("no operator-attested terminal evidence for that attempt")?;
        ensure!(
            attestation.bead == current.id
                && attestation.assignee == claim.assignee
                && attestation.status == claim.status
                && Some(attestation.evidence.as_str()) == claim.evidence.as_deref()
                && !attestation.evidence.trim().is_empty()
                && attestation.evidence.len() <= 1000
                && current.metadata.dispatch.is_none()
                && owns(current, &claim.attempt, &attestation.coordinator, "direct"),
            "stopped-owner attestation does not match current direct work"
        );
        (attestation.evidence.clone(), None)
    };
    let fresh = writer.show(&current.id)?;
    ensure!(
        fresh.status == current.status
            && fresh.assignee == current.assignee
            && fresh.metadata.work.checked.is_none()
            && fresh.metadata.work.accepted.is_none()
            && fresh.metadata.work.refresh.is_none()
            && fresh.metadata.dispatch == current.metadata.dispatch
            && fresh.metadata.work.attempt == current.metadata.work.attempt,
        "claim changed before recovery"
    );
    if let Some(release) = &release {
        ensure!(
            &observed_release(writer, claim, &fresh)? == release,
            "native release evidence changed before recovery"
        );
    }
    state.begin("recover", &current.id, at)?;
    let _: Value = writer.call("recover", Some(json!({
        "id":current.id,"assignee":claim.assignee,"status":claim.status,"reason":reason,
        "confirmedStopped":true,"governedScope":scope,"expectedOwner":current.metadata.work.attempt,
        "expectedDispatch":current.metadata.dispatch
    })))?;
    let after = writer.show(&current.id)?;
    ensure!(
        after.status == "open"
            && after.assignee.as_deref().is_none_or(str::is_empty)
            && after.metadata.work.attempt.is_none(),
        "recovery did not reopen the exact abandoned claim"
    );
    state.recovered.insert(
        claim.attempt.clone(),
        Recovery {
            bead: current.id.clone(),
            prior_owner: claim.assignee.clone(),
        },
    );
    Ok(())
}

fn consistent(node: &Node, value: &Current) -> Result<()> {
    let mut parents = value
        .dependencies
        .iter()
        .filter(|edge| edge.dependency_type == "parent-child");
    ensure!(
        parents.next().map(|edge| edge.id.as_str()) == node.parent.as_deref()
            && parents.next().is_none()
            && value.status == node.status
            && value.assignee.as_deref().filter(|name| !name.is_empty())
                == node.governance.assignee.as_deref(),
        "writer and fresh scoped tracker disagree on parent, state, or owner"
    );
    Ok(())
}

fn observed_release(
    writer: &Writer<'_>,
    claim: &StoppedClaim,
    current: &Current,
) -> Result<crate::collect::omo::Release> {
    use crate::collect::omo::{confirmed_release, BeadInput, OmoConfig};
    let activity = writer
        .policy
        .activity
        .as_ref()
        .context("operator has not opted into native release evidence")?;
    let recorded = current
        .metadata
        .work
        .attempt
        .as_ref()
        .context("claim has no recorded attempt")?;
    ensure!(
        owns(current, &claim.attempt, &recorded.coordinator, "delegate"),
        "recovery requires a matching native delegated attempt"
    );
    let (project, _) = writer
        .policy
        .root
        .split_once(':')
        .context("bound root not qualified")?;
    let config = OmoConfig {
        task_directory: activity.task_directory.clone(),
        observation_directory: Some(activity.observation_directory.clone()),
        ..Default::default()
    };
    let fields = json!({"metadata":{"qrclipWork":{"attempt":recorded},"qrclipDispatch":current.metadata.dispatch}});
    confirmed_release(
        &config,
        &BeadInput {
            project: project.into(),
            bead_id: current.id.clone(),
            fields,
            bead_status: Some(current.status.clone()),
        },
    )
    .context("owner state is active, stale, conflicting, or unknown; not recovered")
}

fn owns(current: &Current, id: &str, coordinator: &str, mode: &str) -> bool {
    current
        .assignee
        .as_deref()
        .and_then(|a| a.strip_prefix("omo:"))
        == Some(id)
        && current
            .metadata
            .work
            .attempt
            .as_ref()
            .is_some_and(|attempt| {
                attempt.mode == mode && attempt.id == id && attempt.coordinator == coordinator
            })
}

fn is_attempt(value: &str) -> bool {
    value.len() == 36
        && value.bytes().enumerate().all(|(i, b)| {
            if matches!(i, 8 | 13 | 18 | 23) {
                b == b'-'
            } else {
                b.is_ascii_digit() || (b'a'..=b'f').contains(&b)
            }
        })
}
