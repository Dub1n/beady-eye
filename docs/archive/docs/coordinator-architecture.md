# BDI coordinator

The coordinator owns the work loop; it is not a wrapper around a lead agent's
manual scheduling. This is an opt-in CLI distinct from the viewer. This
document specifies the intended system and marks where the first increment
stops. See [the concept](coordinator-concept.md) for the motivating trial.

## Components and authority

```mermaid
flowchart LR
    O[Operator or lead] -->|preview / explicit activation| C[BDI coordinator]
    P[Operator policy] --> W[Beads work writer and policy evaluator]
    C -->|read fresh graph / authorized work operations| W
    W --> B[(Beads)]
    B -->|read| S[BDI watcher]
    S -->|change signals, not claims| C
    S --> V[Independent BDI viewer]
    C -->|prepare / acquire / verify / release| E[Existing enforcer]
    C -->|dispatch / notify / stop| R[OmO native runtime]
    R -->|admission / activity / terminal result| C
    R -.->|passive observations via existing adapters| V
    C --> J[(Coordinator run journal)]
```

Beads is authoritative for project-qualified work, ownership, dependencies,
claims and accepted evidence. The existing work writer alone decides and
records guarded transitions. OmO owns execution, session lineage and runtime
results. An enforcer applies protection, not scheduling. The coordinator
records its decision and correlation history; this store never stands in for
Beads acceptance. The watcher and viewer keep their current contracts and need
not know which program scheduled the work.

Use `(canonical project, full bead ID)` everywhere. Follow the ownership tree
downward, independently recording `blocks` edges pointing from waiting bead to
prerequisite. `bdi --beads` is not a substitute: it follows the dependency view,
not this ownership boundary. Outside-scope blockers are boundary conditions, not
implicitly authorized work. Report gates, non-work nodes, missing blockers,
unsupported relations and dependency cycles. Resolve path ownership on
canonical component boundaries (including ancestor overlap), reserve shared
resources even with disjoint paths, and treat unknown impact as non-disjoint.
One worker per bead is a preset. Later presets may map nodes to multiple
layers, e.g. implementation → first platform case → review → expansion.

## Planning and activation

```mermaid
flowchart TD
    A[Existing ownership tree or generated graph proposal] --> B[Normalize graph and scope]
    B --> C[Resolve role, model, prompt, paths, permissions, exits]
    C --> D[Resolve blockers and ownership overlap]
    D --> E[Preview: plan and digest; no dispatch]
    E --> F[Operator explicitly activates digest]
    F --> G[Fresh project, store, policy and eligibility reads]
    G -->|changed or unsupported| H[Refuse and show reason]
    G -->|matches, authorized| I[Reserve run; scheduler starts]
```

Config precedence for preferences: built-in defaults → repo coordinator
defaults → named preset → explicit lead/operator flags. Preview the final
values, selected paths, guard profile, prerequisites, runtime capabilities and
exit budgets. Normalize before binding the plan to the canonical checkout, the
actual tracker generation/identity, and resolved settings. A digest detects
accidental staleness, not authorization or signature. No config, CLI flag,
bead description, worker result or watcher message can grant a privileged
operation. Intersect every protected operation with the existing
[operator policy](work-integration.md#policy-source-and-precedence); do not
select a different policy from a repo. `strict` requires the explicitly
requested protective contract; `relaxed` can select different *authorized*
checks, not silently downgrade protection. The exact WSL retained-evidence
opt-in verifies archived bytes only. It is not a fresh check, a general WSL
exception, or an operator grant by itself.

Emit no body text to ordinary progress. Treat tracker bodies, repo content,
worker output and events as untrusted data. Bind payload references and
authorized capabilities separately from instructions in prose. Keep credentials
out of plans and journals, pass only necessary runtime context, and separate
private evidence from user-facing state summaries. Unsupported privileges,
identity ambiguity, missing scope, and failed guard verification stop
admission rather than falling back.

## Worker pipeline and events

```mermaid
stateDiagram-v2
    [*] --> Waiting
    Waiting --> Eligible: fresh prerequisite acceptance
    Eligible --> Reserved: acquire matching attempt / exclusive resources
    Reserved --> Protected: acquire and verify required guards
    Protected --> Running: native admission
    Running --> Outcome: observed terminal result
    Outcome --> Checking: existing writer check
    Checking --> Review: passing current evidence
    Review --> Accepted: writer records acceptance
    Accepted --> [*]: reread, release dependents
    Reserved --> Refused: changed / denied / unsupported
    Protected --> Refused: dispatch failed and stopped
    Running --> Reconcile: ambiguous transport / stop requested
    Checking --> Reconcile: failed or interrupted
    Reconcile --> [*]: stop confirmed, unwind owned resources, retain records
```

Persist intent before a side effect; record definite admission, handle or
rejection after it. Proposed keys are `(run, bead, attempt, operation)` plus
native `(parent session, tool call, task ID, child session)` where actually
reported. Only retry a replay-safe operation. An uncertain dispatch or cleanup
freezes the affected attempt/resources until reconciled; don't redispatch
because a process or a pane vanished. Stop closes admissions first, then
interrupts only known owned tasks and awaits confirmation, leaving still-needed
guards intact. The existing recovery contract requires observed owner and
confirmed stopped; never discard accepted proof or force-close work. Preserve
failed and ambiguous attempts rather than overwriting history.

Use the already public writer routes (`policy`, `show`/`packet`, `prepare`,
`check`, `accept`, and explicit `recover`) and existing OmO work adapter for
native prepare/dispatch. The delegation hook requires the actual preparing
session, current marker and same store; a print process, fabricated session
identity, `--spawned-by` string or forged receipt is not a substitute. Local
OmO help exposes `thread list/send/read/close`, addressed to existing verified
threads. Its print CLI can execute without attaching to a TUI. Host readiness,
independently verified task admission, appending to a turn and terminal work
completion are different capabilities. Before automating native dispatch,
prove an authorized no-patch route from the same preparing session, with
correlation and stop semantics, in disposable projects.

Do not change or bypass the existing enforcer. For guarded checks reuse writer
isolation and its named-fixture/retained-evidence routes exactly as documented.
For the file guard, the existing pilot demonstrates protection of selected
paths, not a general sandbox. A future adapter must inventory pre-existing
protection, request the existing public method per path using only the
operator-approved context, verify the effect, and journal an ownership token
per acquired protection. On partial setup failure unwind only those acquired
by this attempt, in reverse order; on uncertainty keep them and ask for
reconciliation. Do not automate the operator's `sudo`/immutable archive
procedure or clear pre-existing seals. Never release protection while covered
work can still run.

Watcher batches mean “reread,” not “apply” or “dispatch.” Coalesce by
project/bead and compare fresh authoritative values. Route only relevant
changes (own claim, its prerequisites, contract/evidence, or explicit stop) to
the currently verified owned worker; avoid broadcasting bodies and never
target by pane title. Deduplicate with a run/attempt/change key.
Reconcile runtime idempotency acknowledgements and respect expected-turn
semantics; when the worker has no verified route, report undeliverable.
Assigned, observed active, admitted, terminal, checked and accepted are
separate facts. In particular, dependent execution is never permission derived
from a clean process exit.

## Bounded inspection

`bdi coord` is opt-in and leaves the existing viewer/watcher/enforcer routes
untouched. `plan` emits a normalized machine-readable preview on stdout. Use an
offline Beads export for a source you must not operate on; export-backed plans
cannot be activated. An independently initialized local embedded Dolt tracker
is the only activation backend in this increment. Regenerate the plan in the
disposable project rather than copying a live `.beads` store.
An embedded tracker read uses `bd --readonly --sandbox`; any incidental
storage-engine lock activity is not a coordinator work transition. Use offline
export mode for a preview that must not open a tracker at all.

```console
bdi coord plan --project-dir ./grove --root grove:grv-4
bdi coord plan --project-dir ./grove --root grove:grv-4 --export ./grove.jsonl
bdi coord plan --project-dir ./grove --all-issues grove
bdi coord plan --project-dir ./grove --root grove:grv-4 --model provider/model > preview.json
bdi coord activate --plan preview.json --run-dir ./run-1 --disposable
bdi coord status --run-dir ./run-1
```

For example, a disposable checkout could carry:

```toml
default_preset = "review-glance"

[defaults]
model = "provider/model"

[presets.review-glance]
max_attempts = 2
worker_seconds = 45
idle_seconds = 5
```

The default budget is one attempt, 90 seconds per worker and no idle wait.
Bounds are 1–16 attempts, 1–300 seconds per worker and 0–60 seconds waiting
at quiescence. `--max-attempts`, `--worker-seconds`, and `--idle-seconds`
override preferences; a strict default cannot be lowered by a preset.
An explicit model is required for activation. Export previews estimate
readiness from the exported graph; they do not call `bd ready`. A missing
blocker can be outside the project or omitted by the export.

`--all-issues PROJECT` inventories every issue ID and outgoing dependency edge
in the selected tracker or export, including edge kinds that do not affect
readiness. It is a read-only preview and cannot activate, even from an
embedded tracker. The preview inventory is lossless for IDs and edge triples,
not a backup of private titles, bodies, or evidence. The coordinator accepts
`metadata.qrclipWork` as an object or one JSON string encoding an object.
Invalid objects/encodings stop planning with the owning bead ID and no raw
payload. The same historical acceptance rules apply to both forms. Plans
written before schema version 2 must be regenerated.

`inspect` is an explicitly **unguarded** model inspection with no worker tools,
no session restoration, no extensions/skills or checkout instructions, no
checkout writes or Beads transitions. It sends a small graph brief, not bead
descriptions, source files or evidence. It is not a sandbox for the installed
OmO binary. `strict` may be previewed, but cannot activate. Per-checkout
`bdi-coord.toml` may define named presets over inspection preferences; it is not
a grant. The model is a named runtime model, not a request to install or
discover one. No active steering is claimed: the print invocation has no
verified target; the foreground loop emits operator progress, stops on
structural changes, and applies fresh tracker state before every admission.

One foreground process serially starts up to its configured attempt cap,
applies time/output limits and records atomically published status and private
worker streams in a fresh run directory outside the checkout. On Linux, a
kernel reservation prevents concurrent runs for the same canonical checkout
in the same network namespace; these read-only runs make no Beads claim. The
embedded backend is validated against Beads 1.3.4. Interrupt the owning foreground
process (Ctrl-C or TERM); no daemon, auto-resume or command to kill arbitrary
PIDs. After a hard kill, a nonterminal status means recorded intent, not proof
of liveness or an invitation to restart. This increment cannot claim/accept a
bead or produce native delegated lineage. Recorded Beads closure and a
matching writer record can unblock an **inspection**; this is historical
metadata, not verification of current protected evidence. A closed gate is a
gate's own authoritative terminal fact, not acceptance for ordinary work.
An outer process exit of zero without a successful OmO terminal event is
reported as `unconfirmed`, not as a successful inspection.

## Opt-in orchestration for ordinary software leaves

An operator reviews and approves exact full bead IDs in a single ownership tree:

```console
bdi coord plan --project-dir ./grove --root grove:grv-4 --orchestrate \
  --allow-bead grv-5 --allow-bead grv-6 --allow-bead grv-7 \
  --model provider/model --max-attempts 3 --idle-seconds 20 > preview.json
bdi coord activate --plan preview.json --run-dir ./run-2 --disposable
```

Only allow-listed task, bug, feature or chore leaves can start. The operator
attests they are ordinary software tasks; the planner does not infer intent
from issue prose. Beads status and dependencies still decide eligibility.
Allow-list entries may be waiting at plan time. This mode runs an OmO
tool-free software planning note using only bead/root IDs, not checkout
instructions, issue bodies or tracker access. It does not implement code,
run checks, make claims or grant permissions. Offensive work is out of scope.

The foreground loop rereads Beads after each successful result and while idle.
It applies fresh list and readiness information before admission, orders candidates by
priority and full ID, and offers each bead at most one attempt **per run**.
Fan-in stays blocked until *every* blocker is satisfied. An ordinary closed
bead without a matching acceptance record does not satisfy that condition.
The mode waits up to five seconds at each idle period by default; explicit
`--idle-seconds` overrides that wait. The existing attempt and per-worker
bounds still apply. Non-success, a timeout, or an unconfirmed worker exit
stops orchestration without admitting the next bead. Interruptions stop
admission and terminate the owned child. A changed store, graph shape or
effective settings requires a new plan. The read-only list and ready calls
are observations, not a cross-process atomic claim. There is no automatic
retry, cross-run deduplication, or native task control in this mode.

### Local OmO event surfaces

OmO print JSON already yields structured lifecycle records to the parent
process on stdout (`agent_start`, `turn_start`, `turn_end`, `agent_end`,
`agent_idle`, `agent_settled` were present in a prior local run); BDI
consumes the terminal event from that stream. The
installed workspace harness also has an authenticated, status-only
subscription for native child sessions (`subscribe_sessions`), exposed to an
OmO parent through its native RPC monitor. Neither is tracker acceptance.
Print workers use `--no-session` and do not join that native child
subscription. The `omo thread` CLI offers discrete list/send/read/close
operations, not a subscription command. No bridge or listener is added here.

## Governed reconciliation and review

The separate `bdi coord governed` commands operate on a private run rooted in
one intact embedded-tracker preview. `start` requires `--disposable`, an
external operator policy, a new private run directory and the operator's
credential file. `reconcile` is an explicit fresh read, not a daemon or
automatic dispatch. Subsequent operations take `--run-dir`, `--credential`
and (except reconciliation) `--bead`.

An operator policy (JSON version 1) binds `project` (canonical path), `root`
(`project:full-id`), `selection_label`, `operator`, `worker`, `root_approver`,
and `parent_owners` (full parent ID to principal). `credentials` pins one
distinct SHA-256 of the raw secret file bytes per principal. Use high-entropy
credentials and private regular files outside the checkout. These files and
the journal protect cooperative process roles; they do not isolate hostile
processes sharing the same Unix account. The policy also names the trusted,
external `writer` executable, the existing `work_policy` file and its approved
`fixture`. The project writer must freshly grant management and the pinned
named fixture. A changed policy, writer or store requires a fresh approved run.

Selection is recomputed from the current ownership tree. Eligible ordinary
managed beads must carry the selection label and have an authorized immediate
parent owner, except the root, which uses its configured approver. New matching
children can enter and moved or unlabelled beads leave. A prepared attempt
cannot follow a different parent. The reviewer `prepare`s a direct attempt,
the worker can `submit` it, and the reviewer can `reject` or `accept` the
submission. Rejection returns it to the worker for resubmission; neither
submission nor rejection closes anything. A completed writer check with
`passed: false` also returns the attempt to rejected work and clears that
acceptance intent. A failed or unconfirmed writer invocation keeps its pending
intent frozen; the coordinator does not infer that a mutation was rolled back. Only acceptance invokes the existing
writer's pinned fixture check, fresh prerequisite proof verification and
guarded closure. Unresolved blockers and open children prevent preparation and
acceptance. A passing external check is awaiting acceptance, not abandoned.
An observed move out of the selection or change to the approved ancestry
permanently detaches that attempt from the run, even if the bead later returns.
An edit that moves out and back between observations is not detectable.
The writer rechecks selection and ancestry at its guarded boundaries. Parent
preparation, checking and acceptance also walk every current ownership
descendant, including descendants outside the selection label. Ordinary work
must have an accepted record matching its current attempt owner and checked
receipt; the writer verifies fresh source bytes, receipt bytes and prerequisite
receipts. A closed gate supplies only its own terminal fact. A closed status
alone never proves ordinary work complete, and a historically accepted child
cannot hide newly unfinished grandchildren. Traversal refuses duplicate IDs,
changed parents, more than 64 descendants or paths longer than 16 nodes including
the root. Beads does not offer a cross-bead atomic topology transaction:
serialize out-of-band tree edits with an in-flight write.

Recovery is explicit. The default `recover` requires `--attempt`, `--assignee`,
`--status` and `--evidence` matching an operator-attested stopped direct attempt
in the policy's `stopped` map (keyed by attempt, with `bead`, `assignee`, `status`,
`coordinator`, and `evidence`). This is a trusted confirmation, not a guess from
a timer or an empty pane. The opt-in alternative is `recover --observed`, with
the same attempt/owner/status but no manual evidence string. It requires
external `activity.task_directory` and `activity.observation_directory`.
It uses the existing passive OmO task decoder and observer admission/frame
reader, requiring project/bead/attempt/session agreement across the tracker
receipt and observer admission, with no contradictory task fields; the
current generation must match. It requires a fresh failed or cancelled task,
a fresh qualified admission, and no conflicting owner or worker observation.
It rereads the claim and evidence before the writer's exact-owner/status
reservation.
Unbound direct claims, finished tasks awaiting review, incomplete or stale
evidence, missing panes and failed or ambiguous observations do not qualify.
No host inventory is assumed complete, and the command never treats absence
alone as a release. The fixture exercises this source format without accessing
a real OmO host.

This run is bounded to 64 selected beads, 64 prepared attempts, an ownership
path of at most 16 and 128 journaled actions. A writer call is bounded, and an
unconfirmed mutation freezes further changes until manual reconciliation.
The command does not launch a model, infer acceptance from task state, or
recover accepted/protected fixture evidence. A fresh tracker projection is
printed after each successful action.

Run the opt-in CLI fixture with `BDI_TEST_BINARY` set to the built `bdi`
and `BDI_TEST_BD_BINARY` set to installed Beads 1.3.4:
`node --test packages/beads-work/test/coordinator-governed.test.mjs`.
It creates a fresh embedded tracker, uses the real project writer with fake
worker and reviewer credentials, and supplies synthetic native activity files.
It exercises both recovery routes, ownership changes during review, and
closure of every bead in the final selection. Prefer running it with network
access disabled and a writable, executable private temp directory. On a host
with slow persistent storage, point `TMPDIR` at private memory storage rather
than extending command deadlines or native observation freshness. The fixtures
retain their directories on failure; `BDI_TEST_KEEP_ARTIFACTS=1` also retains a
successful governed or replacement fixture. Governed command timings are saved
alongside its private artifacts. These are storage and CLI measurements, not
native worker usage or evidence of implementation orchestration.

An expired deferral does not satisfy a blocking dependency. Read-only planning
may still observe the deferred status; after explicit reopening, an ordinary
prerequisite awaiting acceptance still blocks preparation, including when its
check passed. A gate instead contributes its own closed terminal fact. The
writer binds the gate's target, metadata and closure time in the prerequisite
record and refuses dispatch or acceptance when that fact changes. It does not
invent an ordinary work acceptance record for a gate.

## Native admission boundary

The installed OmO extension API documents `ctx.executeTool("task", args, options)`
from an executing tool. Nested calls go through the normal work guard hooks.
This permits a coordinator extension to remain in the actual preparing session;
launching a print process or sending a message is not the same operation.
The standalone CLI does not implement that extension or an authenticated bridge.
It must not impersonate the preparing session through environment variables.

A durable intent without a confirmed task receipt freezes the affected attempt.
The current adapter's pending-call map is in memory. Native task admission has
no qualified external operation-key lookup that resolves a lost acknowledgement
as not admitted, rejected or admitted with the original task identity. Runtime
message idempotency is not task-admission idempotency. Safe restart therefore
requires positive receipt reconciliation before any new assignment; missing
activity is insufficient. This remains a delivery gap, not a capability of
`--orchestrate` or the governed commands.

Prefer an opt-in BDI extension using the existing in-session API and work writer
for the next increment. It still needs durable task correlation, conservative
reconciliation of uncertain admission, resource reservations, parent review and
qualified native stop/pause/resume before the full dummy gate can pass.

## Ordered delivery and tests

| Step | Implement | Acceptance / failure cases |
| --- | --- | --- |
| 1. Preview | Typed project-qualified graph, jobs and exclusion reasons; canonical inputs and SHA-256 preview | Multi-level ownership vs external blockers; include gates but don't launch them; cycles and unsupported relations wait; offline plan cannot activate. |
| 2. Bounded activation | Pin local target, resolve settings, compare preview, reserve run directory, start deterministic bounded inspection, poll/read before each launch | Root/store replacement and config/graph drift refuse; conflicting run directory refuses; missing backend/runtime and strict fail without dispatch; timeout/stop reaps child and does not start another. |
| 3. Result reconciliation | Persist admission and outcome separately; report acceptances as tracker facts | Clean exit does not release a waiting dependency; ordinary closure without writer record doesn't either; fresh qualifying record releases an eligible inspection; graph edits prevent further admission. |
| 4. Real smoke | Read-only default export; private no-remote clone/local tracker; one real OmO worker | Preserve source Git/tracker baseline; inspect real terminal status, not just launch; no private bodies committed or printed; report unverified modes. |
| 5. Guarded native admission | Same-session native route, existing writer CAS and guard ownership journal | Wrong preparing owner/marker/store and revoked policy fail before launch; failure on second guard leaves pre-existing guards untouched and releases only owned guards; ambiguous ACK never duplicates dispatch; guarded WSL rejects unsupported execution. |
| 6. Multi-layer QA | Pure generated graph preview, separately authorized creation, named fixture selection, checks/review, routed watcher notifications | Real first-case review and accepted evidence unlock expansion; changed receipt reblocks; duplicate events deliver once to the exact owned attempt; stopped worker unwinds only owned protections. |

General sandboxing, second runtimes, cross-project activation, crash recovery
and HA/outage strategy are deferred. No performance or containment claims
follow from the first smoke.

### Reproducing the private smoke

With an already running source tracker, export to a private location outside
either checkout. Do not start, repair or copy the source server to make the
test pass. Beads' default export excludes memories and infrastructure; do not
pass `--all`. Keep export, plans, status and worker logs out of Git.

```sh
umask 077
scratch=$(mktemp -d)
BEADS_DOLT_AUTO_START=0 BD_DOLT_AUTO_START=false BD_DISABLE_METRICS=1 \
  bd -C "$source" --sandbox --readonly export -o "$scratch/issues.jsonl"
bdi coord plan --project-dir "$source" --root "$project_root_id" \
  --export "$scratch/issues.jsonl" > "$scratch/source-plan.json"
```

Clone with `--no-local` and no shared worktree, strip the clone's remotes, and
do not materialize any source tracker configuration. Initialize a new
embedded Beads store in the clone and import the issue export there. Plan
again against the clone; compare live versus clone scope separately because
exports can omit some rows. Use `--max-attempts 1`, an installed model and a
private run directory. Read back `coord status` and examine the terminal
record and worker tool events rather than a launch log. Compare source Git
and tracker fingerprints before/after; separate concurrent edits from
operations due to the smoke. If the source export cannot run, an invented
bead exercises only native execution, not the live graph.
