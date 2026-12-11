# BDI coordinator: architecture intent

This is a direction for maintainers, not a description of shipped behavior.
See the [architecture and delivery plan](coordinator-architecture.md) for
the detailed design and the implemented boundary.

## What BDI should own

BDI should run the programmatic, multi-layer work loop over a scoped Beads
graph. It should be able to use an existing graph or generate one from a
preset, including a QA graph. Users or agents choose the run parameters and
explicitly activate the coordinator within their existing permissions. Selecting
a preset, opening the viewer, or observing a graph does not start a run.

The coordinator should use dependencies and recorded outcomes to decide what can
start, what must wait, and when to advance from work to checks or review. It owns
scheduling and the run lifecycle, including stop and cleanup. Agents do the
assigned work; the loop should not depend on an agent remembering to schedule
the next layer. **One worker per bead is one preset**, not a required mapping
between graph nodes and runtime tasks.

Per-project configuration should support custom presets and strict or relaxed
workflow defaults. For example, a project could default to requiring fresh
executable checks, or allow retained-evidence verification on WSL where the
operator has explicitly granted that existing route. Relaxed does not mean
unprotected fallback. Project settings and agent choices can narrow behavior,
not expand operator grants or change their source, scope, or precedence. The
[existing work integration policy](work-integration.md#policy-source-and-precedence)
remains the authority boundary.

## Component boundaries

| Component | Responsibility |
| --- | --- |
| BDI coordinator | Schedule eligible work across layers, invoke the runtime and enforcer, and manage the run lifecycle. |
| Enforcer | Apply and verify the requested guards and release protections at the coordinator's request. It does not decide what work runs next. |
| Beads and the work writer | Beads records work, dependencies, outcomes, and evidence references; the existing writer governs work transitions and evidence checks. Worker completion is not acceptance. |
| OmO | Execute tasks and manage native sessions. Use OmO rather than rebuilding it inside BDI; other runtimes can come later. |
| Watcher and viewer | The [watcher](design.md#watching) reports tracker changes. The [viewer](passive-activity.md) remains independent and flow-agnostic: it presents work and observed activity without driving the loop or granting authority. |

## What was tested, and what should change

Gabe confirmed that the file guard prevented deletion and overwrite in the
cases tested. Setup was manual: a separate terminal step was needed for each
file or folder. That demonstrates protection in those cases, not automatic
guard management or general containment. See the
[dummy evidence-seal procedure](evidence-seal-test.md) for the existing guard
setup and its evidence limits, and the [coordination trial](coordination-trial.md)
for what passive observation can and cannot establish.

The coordinator should acquire the correct guards and have the enforcer verify
them before starting the activity they cover. If any requested guard cannot be
applied or verified, refuse to start that activity, report why, and unwind only
protections acquired by that failed setup. Keep protections in place until the
covered activity has ended, including on failure or cancellation. Release only
protections the coordinator owns; leave pre-existing and operator-managed
protections intact.

## Next milestones

1. Agree on the first presets and lifecycle boundaries in the separate detailed
   architecture document.
2. Exercise a bounded multi-layer run, including QA, with OmO and the existing
   enforcer and viewer reused unchanged.
3. Add repository tests in disposable projects for automatic protection before
   activity, refusal without dispatch when guards are unavailable, and cleanup
   that preserves pre-existing protections.

General sandboxing, broader behavioral enforcement, outage resilience, and
additional runtimes are later work.
