# Optional OmO work adapter

The adapter exposes `beads_work` in participating OmO sessions and guards
native Task admission for projects with delegation enabled. It uses the
actual session ID and the Beads store resolved from the current checkout.
It works with the bdi viewer closed.

The reviewed host target is OmO 5.1.77 and Beads 1.3.4 with an eligible
local Dolt store. Register the adapter directory once in the trusted OmO package
configuration. Keep the `packages/beads-work` library in the same pinned
tooling tree. Grant the required capability in the host user's
`~/.config/beady-eye/work-policy.json`. For a disposable profile, supply a
private inherited home. Follow the project template for QR-Clip and the
integration contract for store eligibility, policy and recovery.

## Direct launches: Stelae contract v1

Expose an explicit trusted operator option, **`--beads-guard`**, scoped to the
approved workspace for that launch. It is a launcher option, not an OmO flag.
Do not source it from a job request or prompt. Bind the opt-in and canonical
workspace to the same existing approval/handoff as the launch; check them
again at execution. This option neither grants approval nor changes OmO
permission flags, tool restrictions, or the existing completion extension.

For a fresh, single-session OmO process only:

- **Unflagged:** pass exactly the existing arguments and environment. Do not
  inject the following extension or workspace variable.
- **Flagged:** set `BDI_OMO_GUARD_WORKSPACE` to the absolute canonical Beads
  project root (not the Stelae inbox/profile path). Start in that root or an
  approved subdirectory resolving to the same project. Add
  `-e /absolute/verified-release/adapters/omo-work/direct.mjs` before `--`.
  Keep `--no-extensions` if already used: OmO still loads explicitly named
  extensions. Do not use attach, a shared host, or a route that ignores the
  explicit extension or disables the required tools.
- **Prerequisites:** verify the pinned distribution and explicit entry path
  before spawning. In the child process's inherited `HOME`, the trusted
  `~/.config/beady-eye/work-policy.json` must grant `delegation` for this
  project. The existing policy evaluator must bind a supported, already
  initialized local Beads store, with `bd` on the child's absolute `PATH`.
  The extension does not create a store or install policy.
- **Readiness/failure:** start without a prompt or other job input. Wait for
  the exact stderr line `BDI_BEADS_GUARD_READY v1` from that child before
  forwarding the approved prompt or making the session interactive. This
  confirms startup binding and adapter registration, not authorization for
  a particular call; the shared hooks revalidate on use. A scope, policy,
  store, or registration failure observed by the entry exits with status 1
  and a `BDI Beads guard:` diagnostic. Missing readiness (including a
  loader error before the entry runs), timeout, or child exit is a failed
  launch: stop/reap the child, do not deliver input, and never retry
  unflagged. An exec-only launch that passes the prompt at startup does not
  implement this handshake.

The entry registers the same `beads_work` tool and Task preflight/receipt
hooks as `index.mjs`, not the coordinator tools. It does not provide an OS
sandbox, guard standalone shell commands, or establish coverage in other
native child hosts. Do not use it instead of any mandatory execution guard.
The ordinary native Task hook is not blocked on WSL. It requires the work
adapter in each participating host, including children that run the tool or
delegate again. `native-guard-unavailable` is a refusal by the **separate
explicit coordinator bridge/native scheduler backend**, which requires a
qualified implementation execution boundary on that host. A routed Beads
hook or a protected-check filesystem view does not satisfy that boundary.

Credential-free native startup fixture (private home and embedded store):
`python3 adapters/omo-work/test/direct-native.py /absolute/omo /absolute/bd`.
It checks real extension startup, tool registration, session binding,
unflagged startup and missing-policy refusal without a model turn. Callback
tests exercise Task interception; startup is not native Task execution proof.

Pass the built viewer as a third argument to also exercise direct creation,
ownership, a real functional check, and acceptance through the production
work tool in a scripted native session:

```sh
sh herdr/build.sh
python3 adapters/omo-work/test/direct-native.py "$(command -v omo)" "$(command -v bd)" "$PWD/bin/bdi"
```

Use `TMPDIR=/dev/shm` if your Linux or WSL temporary filesystem is too slow
for the embedded tracker. The fixture has no model turn or Herdr pane; each
checkpoint independently reads real Beads and the viewer's JSON snapshot.
The lifecycle variant uses Node on the invoking PATH and a disposable
installed policy executable. It reproduces exit 126 with a non-executable
`node` on the viewer's PATH, then verifies activity returns with the native
tools available.

The delegated lifecycle is a separate test with real Beads and the built
viewer, but invented Task callbacks and observer frames:

```sh
node --test adapters/omo-work/test/delegated-lifecycle.test.mjs
```

It needs `bd` on `PATH` and uses `bin/bdi` by default (`BDI_TEST_BIN` can
override it). It checks reservation, mismatched-attempt rejection,
child execution, the checked-but-open handoff and coordinator-only closure.
It neither spawns a native child nor proves that a live observer or Herdr
delivers the expected identities.

An additional explicit extension entry, `coordinator.mjs`, registers
`bdi_native_admission` and `bdi_scheduler` alongside the same work tool and dispatch guard. The
ordinary `index.mjs` entry does not register it. Loading both entries shares
one adapter registration. The pinned local distribution includes both files;
this does not activate the bridge or change any configuration.

The bridge consumes one already prepared delegate attempt from its actual
preparing session. Use `operation: "admit"` and JSON `input` containing the
full `id`, `attempt`, an installed `subagent_type`, `budgetMs` from 1000 to
60000, and optionally `mode`. `guarded` is the default: this is the ordinary
native Task hook and it does not isolate execution. `isolated` is explicit
and refuses if no qualified isolated child executor is installed for the
bridge. It never falls back to guarded mode. This bridge does not yet ship
an isolated child executor; the separate operator-only dedicated process
qualification has its own contract. On WSL the guarded bridge uses the
verified host-backed Task route with the active native Task tool and
nested invocation API. Ordinary Task calls outside the bridge retain
their existing policy.

The item must be an ordinary task labeled `bdi-native-dummy`, with at
most four paths and no dependencies, fixtures or historical proof. The
bounded prompt is fixed by the bridge. This is one admission, not a scheduler.

Before its only `ctx.executeTool("task", ...)` call, it exclusively creates
and fsyncs `.beads/bdi-native-admission.json`, then syncs the directory. That
single project slot binds project, full bead ID, attempt, preparing actor and
original calling tool ID. Receipt updates use fsynced temporary files and an
atomic rename. `operation: "status"` with `{id,attempt}` reconciles only the
existing guard's exact native admission receipt. Compact output includes
state, identity, native task/call IDs, native status and result digest.
Repeats never invoke Task again. Missing ACKs, cancellation, deadlines and
unmatched receipts freeze the slot; a late matching original guard receipt
can settle it. A changed positive receipt is refused. There is no automatic
reset or second task, including after reload or an uncertain prelaunch crash.
The journal records the bridge mode. Before upgrading, finish existing work
and reconcile its slot via `status`; legacy receipts are not isolation
attestations and cannot be upgraded by replaying `admit`.

The supported host contract is the executing tool context's
`ctx.executeTool(name, args, {signal})`, with native `tool_call` and
`tool_result` hooks and child call IDs under the calling tool ID. The bridge
checks the active task schema before creating intent. Its deadline bounds
the bridge's wait and signals cancellation; it does not prove a native child
stopped. The admission guard is not filesystem isolation. Guarded dummy
scheduling qualifies the Task route on Linux, including WSL by default; the
trusted project isolation mode explicitly refuses the scheduler on WSL.
Non-Linux hosts remain unqualified. The writer's subprocess isolation does
not protect native tasks. The deterministic tests inject a runtime and exercise the existing
production guard and receipt writer over invented tracker data; they are not
a live native implementation qualification.

An operator-only dedicated process path is available through
`node tools/qualify-dedicated-tracker.mjs schedule ABSOLUTE_CONTRACT` with an
explicit private `BDI_WORK_POLICY` delegation grant and the actual `PI_SESSION_ID`.
It shares the scheduler entry and production writer, prepares exactly one new
ordinary labeled leaf, persists a consumed scheduler slot, begins dispatch, and
runs the existing whole-process supervisor. The marker content binds the writer
attempt before spawn. `reconcile ABSOLUTE_CONTRACT` verifies only the original
contract, real tool output, allowed/denied bytes and process/namespace exit; it
publishes a truthful `dedicated-process-exited` receipt once, never a native Task
receipt. Reconciliation returns `proof.processEvidence`; pass that exact object
as `processEvidence` to a separate functional writer check. The writer fingerprints
those original evidence files alongside the assigned work and binds the dispatch
receipt into its proof. Changed evidence or dispatch invalidates acceptance.
Missing or changed evidence freezes the attempt without relaunch.
The same operator contract optionally accepts `sourceWork: {version:1, source,
files, objective, testArgv}` for an independently provisioned invented Python
source repository. `source` and `allowed` must be separate Git repositories with
identical starting files, no remotes, shared Git stores, includes, symlinks or
hard links. `files` lists one to four existing tracked relative paths; writer
paths must match those exact staged files. `testArgv` is currently exactly
`["python3","-B","-m","unittest","discover","-s","tests","-v"]`.
`PROTECTED.txt` and `dependencies.txt` are required refusal targets outside the
allowlist. The worker sees canonical source/tracker read-only and only those
staged files writable; its private runtime remains auxiliary writable scope.
The supervisor records all file hashes, an allowlisted patch and protected-byte
checks. Reconciliation requires actual edit/test events and each exact OS refusal;
a shell probe's own reporting error remains recorded and cannot substitute for a
missing denial. It runs the test again in a separate read-only, network-isolated
reviewer subprocess. The dedicated writer evidence is bounded to 32 exact files,
including canonical/staged content, Git config/index/HEAD and original process
records; protected source/test/dependency changes invalidate acceptance. The
patch is evidence only: no command applies it to canonical source. This does not
admit existing claims, actual project work or native Task queues. Marker mode
keeps its empty-directory contract.

Preparation/admission uncertainty has no automatic recovery or second dispatch.
The supervisor's project flock excludes other dedicated launches; its inventory
covers only the process it creates. It does not supply legacy or native queue
authority or native Task isolation. Functional checks and
coordinator acceptance are separate public writer calls after independent review.
Each run has a permanent `.beads/bdi-dedicated-<run-path-sha256>.json` slot and
bound contract; repeating that run cannot prepare or launch again. A failed
attempt requires independent stopped evidence and explicit public-writer recovery
before a separately admitted attempt on the same leaf. Old journals remain intact.
Host networking remains shared; no network isolation is claimed. This opt-in
qualification command does not register a tool or alter user settings.

The scheduler is a bounded dummy implementation slice. It calls the existing
`bdi coord plan` executable for fresh graph decisions, the public work writer
for packets/preparation/checks, and the same admission bridge for each durable
assignment slot. It does not start a second orchestration service. The CLI's
schema 3 projection includes governance and related edges; its historical
acceptance projection is still only a candidate filter. The writer revalidates
current source/receipt bytes and bound gates at preparation and dispatch.
Prepared governed attempts retain their ownership scope for dispatch, check
and acceptance rechecks; callers cannot omit or replace it to transfer work.

Call `bdi_scheduler` with `operation: "activate"` and JSON input, for example:

```json
{"root":"grove:grv-root","subagent_type":"worker","capacity":2,"grouping":"related","maxGroup":4,"maxAssignments":8,"maxRounds":8,"budgetMs":60000,"resources":{"grv-leaf":["invented-device"]},"check":{"command":"/bin/true","args":[],"budgetMs":5000}}
```

The executable and role must already be installed and qualified by the host.
Only ordinary managed tasks labeled `bdi-native-dummy` are selected. The root
is an explicit ownership scope, including newly discovered eligible descendants
on the next round of the same activation. Beads readiness, accepted ordinary
prerequisites, closed gates, deferral and cycle rules come from the collector;
no scheduler-specific acceptance shortcut exists. Priority then full ID orders
selection and native call initiation. `grouping: "related"` groups eligible
siblings or explicitly related beads, up to `maxGroup`; `"single"` keeps one
bead per worker. Each member still has its own attempt, governed ownership
scope, dispatch preflight, receipt, optional functional check and acceptance.
The worker receives exact per-bead contracts. The scheduler never accepts work;
use the separate public writer after reviewing each result.

Defaults are capacity 2 (range 1..4), related grouping with at most 4 members,
8 assignments and 8 graph rounds (each range 1..32), and a 60000 ms admission
budget (range 1000..60000). These bounds apply to a durable run, including repeat
activations. Explicit shared-resource names are configured per full bead ID;
none are inferred. Canonical assigned paths, including directory-prefix conflicts
and aliases, and those resource names are reserved before preparation. All
members of a group reserve their union in one capacity slot. Capacity counts
assignments whose stop is unconfirmed, even if native return status is completed.

`.beads/bdi-scheduler.json` persists decisions, exact member contracts, brief
hashes, compact results, per-bead checks and reservation/stop state, with a 2 MiB
read/write bound. A digest of the existing policy evaluator's store identities,
route and server generation prevents a replacement tracker across reload from
reconciling or releasing the original assignments; environment contents are not
persisted. Assignment admission journals are separate immutable slots
named `bdi-native-admission-<assignment UUID>.json`; they use the original bridge
intent/receipt protocol. Native report text is bounded to 2000 characters and
marked as an observation, never acceptance. An exclusive project activation
journal serializes writers. A crash leaves that lock frozen for explicit
inspection; it is never reclaimed by age or inferred liveness. The legacy
one-slot admission and scheduler share the lock and cannot create independent
admissions in the same project. Neither deletes a consumed admission journal.

`operation: "status", input: "{}"` reads persisted state without dispatch.
`operation: "stop", input: "{}"` persists a stop request and signals cancellation
of a running activation. It does not claim that a native child stopped. A
lost prepare/check response is never retried automatically. By default an ambiguous
admission can reconcile only its original exact guarded receipt. In that mode,
reservations are released only after a runtime acknowledgement binds the original
admission, runtime generation/worker/task, native call/result digest and every
member's exact attempt. **The installed production route does not yet supply
that stopped-owner acknowledgement.** It
therefore retains reservations after admission, including on native completion
or cancellation. Positive stopped-owner release and subsequent scheduling rounds
are currently proved only with an injected runtime; no user JSON option enables
that capability. This is not a qualified live implementation scheduler.

`ownership.mjs` also defines the stopped-owner settlement primitive used by the
existing trusted `confirmStopped` hook. The hook receives `(receipt, ctx,
{request, signal})`; request version 1 contains a fresh nonce, exact admission,
ordered `{id,attempt}` members, original `{runtimeId,workerId,taskId}` worker,
`taskId`, `toolCallId` and `resultSha256`. The original worker must already be
bound by the guarded ACK or authoritative adoption. Missing identity or provider
retains reservations without querying another owner. A positive response echoes
those fields and supplies `state:'stopped'`, `stopped:true`, `durable:true`,
`final:true`, `admissionSettled:true`, `descendantsStopped:true`, a nonempty
`receiptId`, bounded `evidence`, numeric millisecond `observedAt` and nonnegative
safe integer `revision`. The authority must fence future original admission,
including queued starts and descendants; a cancellation request or child exit
alone cannot assert these facts. In single-authority mode, runtime generation
and revision must agree with the latest inventory. Responses are bounded to
16 KiB, five seconds freshness and a 1500 ms deadline even if the provider ignores
cancellation. Provider argument copies prevent mutation of expected identities.

Persisted settlement is revalidated on reload without requiring a new timestamp
or querying stopped assignments again. Old injected stopped proofs lacking the
full binding now refuse journal validation for explicit inspection; they are
never silently upgraded or released. Admission, writer and ordinary adapter
formats remain unchanged. Queued, unknown, incomplete, stale, replayed or
conflicting responses keep capacity and path/resource reservations. Caller JSON
cannot supply a settlement provider. This primitive adds no executable, shell,
model, network, process-stop action or backend setting. A future trusted fixed
job adapter still needs an explicit disposable-project enablement, OS enclosure,
durable admission and queue/descendant lifetime authority before it can supply
these receipts. It must reuse scheduler reservations rather than create a
second project capacity pool. Deterministic tests use invented transport and
worker identities; they do not qualify native stopping.

`singleAuthority: true` explicitly selects authoritative single-OmO ownership
reconciliation. Its default is false. A qualified provider must be supplied by
the trusted host adapter; tool JSON cannot supply inventory, receipts or enable
a provider. There is no qualified production provider yet. Missing capability
blocks before preparation; the existing native host guard still applies.

Every new bridge intent now binds `admission` version 1: canonical `project`
and `worktree` (the same checkout for this embedded-store contract), durable
`runId`, stable assignment `attemptId`, and sorted unique full `beadIds`. Each
bead retains its separate prepared attempt. The guarded nested call receives
this identity through session-local trusted state, checked against its actual
parent call and markers, rather than prompt text. The writer persists
`qrclipAdmission` before native execution. Guard receipts also bind this
identity; `workerIdentity` contains runtime generation, worker and task IDs only
when native result details actually supply them. Missing identity stays null.
Adopted inventory identity is persisted as scheduler ownership evidence, never
as a fabricated native return receipt or acceptance.

`ownership.mjs` defines the bounded runtime inventory adapter contract. The
provider receives `{version,project,worktree,runId,nonce}` and a cancellation
signal. It must return those scope/correlation fields, `available:true`,
`complete:true`, `unmapped:0`, `runtimeId` identifying the authority generation,
a monotonic `revision`, numeric millisecond `observedAt`, `workers`,
`orderedAfter` and `admissionReceipts`. The deadline is 1500 ms, freshness five
seconds, payload 256 KiB, and at most 256 workers/receipts/fences. Workers bind
exact admission metadata plus `runtimeId`, `workerId`, `taskId` and one of
`queued`, `starting`, `active`, `stopping`. Inventory must include **all** these
owners, including workers without sessions yet and quarantined stopping workers.
A runtime generation change, stale/regressing inventory, incomplete mapping,
duplicate owners, unknown states or disagreement with native ACK/tracker metadata
freezes the run. Workers outside durable reservations freeze until mapped.

Exactly one matching worker adopts the existing assignment after a lost ACK,
including queued/starting/stopping owners. It keeps capacity and resources and
does not manufacture stopped-owner proof. Empty inventory alone cannot authorize
replacement. `orderedAfter` names stable admission attempts fenced by the runtime:
the original admission has been processed and cannot materialize later outside
this inventory, including its queue. Alternatively an exact admission receipt
must assert `durable:true,final:true,idempotent:true,outcome:'absent'` and carry a
`receiptId`; it must exclude future original admission, not merely acknowledge
an RPC request. A timestamp, request completion or session-list sequence is not
that fence.

Proved absence can recover an eligible ordinary in-progress delegate through the
existing writer CAS, binding its observed attempt, dispatch and admission
metadata. Recovery intent is durable; an uncertain result is never replayed.
New work then requires a fresh graph, fresh prepare/guard checks and new path,
resource and capacity reservations, with new attempt identities. Checks,
acceptance, refresh and fixture evidence are never discarded automatically.
Eligible old managed dummy leaves outside this run can also be reclaimed after
fenced absence. Legacy claims without admission metadata additionally require
`admissionsSettled:true`: the authority has fenced **all** project admissions,
including unfinished requests. An empty list without that project-wide fence
leaves legacy claims untouched. Blockers, cycles, ownership parents and ordinary
acceptance still constrain eligibility. This mode never scans transcripts or
turns passive task/observer files into authoritative inventory.

The concrete native qualification path is a whole-runtime execution boundary
on an isolated Linux host/container, enclosing child hosts, extension tools,
subprocesses and descendants. The installed containerization guide distinguishes
whole-process containers from built-in-tool routing, which leaves extension tools
on the host. Qualify denied outside-checkout writes, network/process escape,
child guard loading and stopped/quarantined ownership before changing the host
qualifier. No boundary was installed or qualified here; WSL refusal is unchanged.
For inventory, authenticated RPC `get_protocol_info` and
`list_sessions {include_workers:true}` expose host generation, durable session
identity, context, opening and closing/quarantined rows. These are useful positive
correlation inputs, not complete admission inventory: native queued tasks may
have no session, mutable context is not trusted admission metadata, and session
ordering does not fence a lost Task admission. The next runtime capability must
stamp immutable admission metadata at queue reservation and publish the entire
queue-to-stop inventory plus causal fences or durable final receipts. Qualify
lost ACK/crash points, delayed queue starts, duplicate/conflicting owners,
truncation/disconnect, runtime restart and quarantine before wiring that provider.
The deterministic tests exercise this contract; they do not claim native evidence.

The integrated test runs the actual BDI CLI collector and production writer and
dispatch callbacks against invented tracker transports. It covers grouping versus
single workers, bounded concurrent capacity, conflicts, same-activation discovery
through public writer creation, per-bead negative checks, dependency/acceptance
equivalence, exact late ACK reconciliation, reload and ambiguous preparation,
check and stop. Run it after building the CLI through `sh herdr/build.sh`:

```sh
node --test adapters/omo-work/test/scheduler.test.mjs
```

The test prints brief bytes, guarded prompt bytes, public writer/native call
counts and tracker command counts for both group modes. Those are fixture
measurements, not token usage or a live model-performance claim. Native WSL
refusal remains exact. A positive execution trial needs a separately qualified
native Linux execution boundary, the actual role/tool schema, guard loading in
every child and a supported child-stop acknowledgement. The protected-check
subprocess sandbox cannot supply a native-task guard or stop proof.

The current tests exercise the real work evaluator and tracker through
invented stores and mocked native callbacks. They cover exact project and
actor binding, ordered native receipts, session and store replacement, and
policy revocation. The disposable acceptance run exercised a root, a native
host coordinator and its native host leaf with OmO 5.1.77 and Beads 1.3.4.
Both children checked their work, and their preparing sessions accepted it.
The guard refused an unprepared dispatch and a prepared marker from a second
project. bdi read both assignments through the separately registered
observer. The observer has no work-tool registration.
For installation, capability checks and rollback, see
[local work distribution](../../docs/local-work-distribution.md). The
[fixture contract](../../docs/work-integration.md#trusted-fixtures-versus-protected-checks)
distinguishes trusted execution, sealed archives and retained-hash checks.

Run the callback tests from the fork root:

```sh
node --test adapters/omo-work/test/*.test.mjs
```

The stopped-owner replacement test also runs real Beads with an embedded
Dolt store. On Linux, it uses writable `/dev/shm` when mounted as tmpfs and
no temporary directory is configured, so disk flushes during schema setup
do not interfere with the recovery test. Set `TMPDIR` to choose a different
parent, including when retaining fixture artifacts for investigation.

The guarded hook and tool shape derive from QR-Clip's `tools/omo-beads.mjs`
and native package entry at `ad0bc9a`, rechecked against `efa80d1`. These
copies are licensed under [Apache-2.0](../../LICENSE); see the
[fork notices](../../FORK-NOTICES.md).
