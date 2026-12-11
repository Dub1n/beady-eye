# Coordinator

The Coordinator's intended job is to run the work loop over an explicitly
approved Beads graph. Workers execute assignments; the loop decides what's
eligible next, when to request checks or review, and how to stop. One worker
per bead is a preset, not a universal rule. Nothing activates from viewing
a tree, receiving a watcher event, or previewing a preset.

## Planning and inspection

`bdi coord plan` previews a project-qualified ownership tree and its blocker
edges. Outside-scope blockers stay boundary conditions, never implicit work.
Whole-tracker `--all-issues` and offline `--export` inventories are read-only
and never activate. An opt-in `--read-export` performs a bounded fresh
official Beads 1.3.4 capture; it checks route and effective configuration,
refuses exclusions/indeterminate coverage, and compares two exports bracketed
by matching contexts. It binds the raw digest and observed interval, not a
transactional revision. Tagged memories are validated but their contents are
discarded. Inherited ancestry blocker evidence stays separate from direct
proof; unknown ancestry, unsupported relations and cycles do not become ready.
Export readiness is not native `bd ready` parity, authority, or current proof.

```console
bdi coord plan --project-dir ./grove --root grove:grv-4 --export ./grove.jsonl
bdi coord plan --project-dir ./grove --root grove:grv-4 --model provider/model > preview.json
bdi coord activate --plan preview.json --run-dir ./private-run --disposable
bdi coord status --run-dir ./private-run
```

The second preview and activation illustrate a separately initialized disposable
embedded store; do not copy a live tracker or start one to make the probe pass.
`inspect` and allow-listed ordinary-leaf `--orchestrate` use bounded foreground
tool-free model runs. `--orchestrate` rechecks blockers between admissions, but
produces planning notes, not source edits or guarded implementation. A clean
process exit without the expected OmO terminal event is unconfirmed. No claims,
check execution, acceptance, native Task stop or auto-restart on this path.

## Guarded lifecycle slices

| Surface | Current boundary |
| --- | --- |
| `bdi coord governed` | Explicit fresh reconciliation and role-scoped prepare, submit, reject, accept and recovery for a disposable embedded tree. Matching children may enter; ownership moves detach attempts. Acceptance checks current ownership descendants, prerequisite proofs and authorized fixture evidence through the writer. |
| OmO `bdi_native_admission` | Separate same-session bridge for exact prepared work; guarded Task mode is not an isolated executor. Requires the actual preparing session and supported native hooks. |
| OmO `bdi_scheduler` | Opt-in bounded selection and reservations, grouped/single assignments, durable decisions and conservative reconciliation. Positive native inventory/final-stop provider behavior has injected-runtime coverage; production native implementation is not qualified and refuses on WSL. |
| Operator-run dedicated process path | Separate opt-in single-leaf qualification: disposable marker/source work and guarded writer acceptance have bounded real coverage. The explicit Android profile is an offline source compile/package validation path, not device execution or acceptance. No existing-agent takeover, shared native queue authority, general network isolation, forced-stop or crash/reboot claim. |

See the [work adapter contract](../adapters/omo-work/README.md) for invocation,
tested routes, bounds and limitations. A stop request is not proof of stop.
Uncertain preparation, admission, check or stop retains the exact attempt and
resources; do not replay or infer vacancy from silence. Release requires
original positive identity-bound evidence, including durable final admission
and descendant settlement where applicable. Even exact native ownership
inventory cannot replace writer acceptance. Separate per-bead attempts,
receipts and proof remain exact even if one worker handles a group.

## Direction and delivery gates

Preview resolved scope/model/paths, prerequisites, budgets and guards before
explicit activation. Project preferences and presets may narrow choices,
never grant authority. Persist intent before side effects and bind durable
results to run, bead, attempt and actual native identity. Reserve canonical
overlapping paths **and** shared resources; unknown impact is not disjoint.
The [Enforcer](ENFORCER.md) verifies guards before admission and retains them
until stopped; the writer alone checks and accepts. A watcher signal means
“reread,” not “dispatch.” Any future steering must be targeted by exact current
claim/attempt and runtime route, deduplicated, and reported undeliverable when
there is no verified route. Don't broadcast tracker bodies or credentials.

- [ ] Verify real-tree read-only planning plus snapshot activation in a new
  disposable store when the authorized source can produce a default export.
- [ ] Qualify one real native implementation loop with group/single presets,
  dynamic work, capacity and path/resource conflicts, complete gate graph,
  stop/defer/resume, verified stopped-owner reconciliation, separate parent
  acceptance, rework and restart. Keep unknown inventory frozen; don't infer
  a historically missing negative receipt from passing fresh fixtures.
- [ ] Qualify native admission/inventory, lost-ACK and final-stop semantics
  before single-authority production recovery. Require an admission fence
  or exact durable settlement, fresh eligibility and a new reservation.
- [ ] Then exercise a generated multi-layer QA graph (pure preview, separately
  authorized creation, exact first-case check and independent acceptance
  before expansion). Test changed proof reblocking, deduplicated notifications
  and cleanup preserving pre-existing protections. Broad sandboxing, other
  runtimes, cross-project activation and outage/HA strategy are later work.

See the [historical staged plan](archive/docs/coordinator-architecture.md)
for wire examples, governed bounds and the private smoke recipe.
