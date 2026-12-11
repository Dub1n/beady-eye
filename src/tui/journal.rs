//! Selected-bead detail for the tracker post-images this Viewer received.

use crate::collect::watched::Journal;

/// `history` belongs to the selected project. Loss is project-wide even if
/// the retained suffix no longer contains a post-image for the selected ID.
pub(crate) fn detail(history: &Journal, id: &str) -> Vec<String> {
    let mut facts = Vec::new();
    if history.discontinuous {
        facts.push("Coverage incomplete; the number of missed transitions is unknown.".into());
    }
    if history.lost != 0 {
        facts.push(format!(
            "Incomplete project history: {} frames rejected or evicted.",
            history.lost
        ));
    }
    for entry in history.entries.iter().filter(|entry| entry.issue_id == id) {
        let mut fact = format!(
            "#{} {} {}: {} — {} (tracker assignee: {})",
            entry.seq,
            entry.ts.to_rfc3339(),
            entry.op,
            entry.issue.status,
            entry.issue.title,
            entry.issue.assignee.as_deref().unwrap_or("none"),
        );
        if let Some(kind) = &entry.issue.issue_type {
            fact.push_str(&format!("; type: {kind}"));
        }
        if let Some(revision) = entry.issue.updated_at {
            fact.push_str(&format!("; tracker revision: {}", revision.to_rfc3339()));
        }
        facts.push(fact);
    }
    facts
}
