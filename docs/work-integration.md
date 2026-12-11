# Beads work integration contract, version 1

The portable work package owns the evaluator and Beads transitions. Its CLI
and the OmO work adapter use the evaluator before acting. The observer and
bdi use a read decision from the same evaluator for projects using this
integration. A viewer process is optional.

## Ordinary cancellation and supersession

With `ordinaryRetirementVersion: 1` in `limits`, use `recover` with
`operation: "cancel-ordinary"` or `"supersede"`, the exact bead ID, its observed
`status` and `assignee` (`null` for an unassigned open bead), a `reason`, and
`confirmedStopped: true`. This confirmation is not a stop command. A prepared
or stopped active attempt must belong to the invoking coordinator. Both
operations refuse gates, fixtures, governed work, and checked or accepted
proof; blockers and children must already be closed.

Supersession can name a distinct local bead as `replacement`; this does not
rewrite dependencies. Both dispositions store `closed` in Beads and archive
the prior work, dispatch and admission in the recovery history. Neither
produces acceptance, releases a prerequisite that requires accepted proof,
nor changes archive seals. Viewer filtering can distinguish superseded work
without changing evidence liveness or scheduler semantics.

## Ordinary accepted-proof revalidation

The public CLI advertises `ordinaryRevalidationVersion: 1` in `limits` and
accepts `revalidate` with `id`, `candidate`, `expectedReceipt` (path and SHA-256
of the current proof), and bounded nonempty `review`. Management permission is
required; no viewer action or installed configuration enables it automatically.

First create a separate ordinary work item with the original description,
acceptance criteria, exact ordered source paths, type, parent, labels and blocking
dependencies. Use the existing prepare/check/accept operations: the reviewing
session prepares and accepts it, and a distinct actual session performs its
functional check. Checks now record `checkedBy`; historical proof without this
field cannot supply the new authority. Session names are provenance from the
existing actor binding, not a new authentication or delegation capability.
Existing worker admission and project authority requirements still apply.

Revalidation requires stale sources, intact original accepted and checked proof,
a fresh candidate, unchanged prerequisite acceptance and this candidate's actual
reviewer. It refuses gates, fixture and governed contracts, and specialized
first-case, trusted-fixture or dedicated-process proof. It reserves a unique
transition owner, checks the contract and evidence again, exclusively writes and
fsyncs a generation under `.beads/ordinary-revalidation-*/generation.json`, and
appends it to `qrclipWork.revalidations`. It preserves the original attempt,
checked/accepted records and their receipts. The original assignee is restored;
it is not adopted as the new reviewing actor. At most 16 generations are retained.

A dependent uses the newest generation's proof and binds its generation receipt.
The writer verifies the retained chain, sources and prerequisites; older writers
continue to see stale original proof and refuse admission. Exact closed tracker
readback and fresh proof are required for a successful response. Interrupted
publication retains the generation file; only an unchanged reservation can be
released. A changed reservation remains blocked for explicit inspection. A
publication whose response or subsequent freshness is uncertain must be inspected,
not replayed. This is an opt-in fork capability, not upstream default behavior.

## Policy source and precedence

The user supplies `work-policy.json` under `~/.config/beady-eye/`.
Use the user's installed configuration path, with explicit trusted overrides
for disposable profiles. A repository setting, session prompt, tool input,
current directory or Beads record cannot select the policy file. Open the
policy as a bounded regular file in the trusted configuration directory.
Publish edits atomically. A missing, invalid, ambiguous or unsupported policy
disables the integration and reports an actionable reason.

```json
{
  "version": 1,
  "scope": "selected-directories",
  "defaultLevel": "observation",
  "directories": [
    { "root": "/srv/work" },
    { "root": "/srv/work/team", "level": "management" },
    { "root": "/srv/work/team/archive", "level": "disabled" }
  ],
  "projects": [
    { "root": "/srv/work/team/orchard", "level": "delegation" }
  ]
}
```

Scope is `all-local`, `selected-directories` or `explicit-projects`. The first
applies `defaultLevel` to eligible existing projects. The second applies it
within listed directory roots. A directory entry without `level` inherits the
default. An exact project entry requires a level.
Under `explicit-projects` only an exact project entry can grant permission.
An exact project entry takes precedence over eligible directory entries,
followed by the deepest component-wise directory match and then the applicable
default. Paths such as `/srv/workbench` fall outside `/srv/work`. Explicit
disable wins at its precedence level. Duplicate or invalid entries fail
closed. A project may request a lower capability through trusted adapter
preferences, within the user's grant. Project source has no grant authority.

### Evidence protection for executable checks

The default mode is `archive`, including when no exact project entry names a
mode. An ordinary executable check with live accepted evidence requires an
administrator-provisioned, sealed external archive. The writer and the check
run without administrator privileges. For example, add this setting to the
exact project grant:

```json
"evidenceProtection": {
  "mode": "archive",
  "archiveRoot": "/var/lib/fictional-work-evidence",
  "manifest": "/var/lib/fictional-work-evidence/manifest.json"
}
```

Both paths must be canonical and the archive must be disjoint from the
checkout. Only required entries are verified against current accepted Beads
hashes, so a manifest may keep other historical entries. Missing or invalid
coverage refuses the check before command launch; it does not fall back to
isolation or silently run without protection. The seal protects the copies,
not the checkout or the host. It is not a sandbox.

`"evidenceProtection": { "mode": "isolation" }` explicitly selects the
read-only Linux sandbox instead. When live evidence needs that protection,
this mode refuses execution on WSL. Omit the setting to opt out of isolation.
Neither mode is selected by the checkout or command input.

The same Beads graph determines what needs protection in both modes. A
non-closed consumer keeps the evidence of its blocking work prerequisites
live, including through closed intermediate prerequisites. A gate's closure
is a tracker fact, not a file. Closing the last consumer retires the
protection requirement; it does not delete proof or clear an operator's seal.

### Read-only retained-evidence checks

An exact `projects` entry can opt into `"allowWslEvidenceChecks": true`.
It is off by default, is not inherited from directories or defaults, and
does not grant management or delegation. On WSL it enables only this form
of `check`, for the direct preparing coordinator of a non-fixture item
with a blocking dependency:

```json
{
  "id": "orchard-42",
  "attempt": "11111111-1111-4111-8111-111111111111",
  "kind": "functional",
  "retainedEvidence": [
    { "path": "build/manifest.json", "sha256": "<64 lowercase hex digits>", "completeManifest": true },
    { "path": "build/client.bin", "sha256": "<64 lowercase hex digits>" }
  ]
}
```

The writer reads one to eight unaliased regular files inside the project
(32 MiB total), and checks `status: "complete"` when requested for a JSON
manifest (64 KiB max). The receipt records that no check command ran.
Acceptance and downstream checks revalidate the files, receipt and
prerequisites. This verifies retained bytes, not a fresh application or
platform run. Commands, cleanup and writable outputs are not accepted in
this form. This independent permission does not select executable isolation.
The separate per-attempt nonvisual first-case exception is unchanged.

### Trusted fixtures versus protected checks

An administrator can additionally apply a permanent ext4 immutable
seal to accepted evidence and its hash manifest. This is a file-specific
requirement, not a general sandbox and not a grant to run arbitrary
commands. Without an external archive root the writer must validate the
actual project paths. Never give the fixture
or its cleanup the privilege used to apply the seal. The
[dummy archive procedure](evidence-seal-test.md) separates administrator
setup from unprivileged verification and records what the test does not
establish.

The operator requests this stricter mode in the **pinned fixture
descriptor**, not in the bead or the caller's `check` input:

```json
"evidenceSeal": {"manifest": "/var/lib/orchard-proof/manifest.json"}
```

The administrator-owned manifest identifies its canonical project and the
checkout-relative names and SHA-256 digests of its evidence. Calculate those
digests from the accepted originals. Applying `+i` to a manifest describing
different files is not a substitute for sealing the originals. Changing a
descriptor requires a fresh descriptor pin. No checkout contents,
permissions, operator accounts or seals are changed by inspecting a grant.

For a writable checkout, set `archiveRoot` alongside `manifest` in the
operator-pinned descriptor:

```json
"evidenceSeal": {
  "archiveRoot": "/var/lib/orchard-archive/snapshot",
  "manifest": "/var/lib/orchard-archive/manifest.json"
}
```

Stage accepted files under `archiveRoot` using their recorded relative
paths. For example, an accepted `.beads/checks/run-1/manifest.json`
maps to `/var/lib/orchard-archive/snapshot/.beads/checks/run-1/manifest.json`.
The seal manifest's v1 `project` field is the canonical **sealed file
root** (here, `/var/lib/orchard-archive/snapshot`). The actual checkout
is still selected by its exact operator policy grant. These are different
roles: the grant selects the archive, Beads supplies the expected hashes,
and the verifier reads the sealed files. An unrecorded or mismatched
digest is not authorized by being present in the archive manifest.

The archive must be disjoint from the checkout and meet the same ext4,
root-ownership, immutable-file and protected-path requirements as before.
Only archived copies are OS-protected; the checkout and `.beads` remain
writable, and existing checkout freshness checks still apply. Nothing
copies or restores evidence automatically. With no `archiveRoot`, the
original in-place seal contract is unchanged.

For an explicitly trusted fixture, the author is responsible for writing
only the run's fresh outputs and cleaning up only the resources it created.
The writer detects changes to the accepted evidence covered by the check
and fails the result if evidence is missing or changed after cleanup.
Detection neither prevents deletion nor restores lost bytes. It is not
protection against a malicious fixture running with the user's authority.

This contract applies only when the operator has approved a named fixture
for the exact project and the coordinator selects it explicitly. A protected
check never falls back to trusted execution when isolation is unavailable.
The retained-evidence form above is different again: it reads existing
files and does not execute a fixture. None of these modes accepts a bead
on the coordinator's behalf.

The grant names an operator-controlled descriptor outside the checkout
and pins its bytes, not just its filename. The descriptor separately pins
the bytes of the primary executable, the cleanup executable and the cleanup
verifier, along with relevant project inputs. The request supplies a fixture
ID, not executable paths, arguments, environment or a replacement cleanup.
A pinned launcher is not by itself a pin on a script or Windows helper
that launcher interprets; the descriptor must cover the actual inputs
used by the run.

Example exact project entry (illustrative paths and hashes):

```json
{
  "root": "/srv/work/orchard",
  "level": "management",
  "trustedFixtures": {
    "notification-cleanup": {
      "descriptor": "/srv/operator/fixtures/orchard-notification.json",
      "sha256": "<SHA-256 of that descriptor file>"
    }
  }
}
```

Keep the policy under operator control. Removing the fixture ID from
the grant denies subsequent selections; it does not cancel an already
running check. Remove new policy keys before switching back to a writer
that predates them, since older writers reject unrecognized policy fields.

The descriptor's primary action is at the top level (`executable`,
`sha256`, `args`); `cleanup` and `verifyCleanup` each have those same
three fields. `version: 1`, `env` and `projectInputs` complete the
descriptor. An input pin has a checkout-relative `path` and a `sha256`.
Keep the cleanup verifier independent of the cleanup command: it must
inspect the resulting state, not just repeat the command or accept its
exit code. Seeing an approved ID in `policy` means it can be selected;
it is not proof that its pinned files still match or that the fixture ran.

The evaluator returns the canonical project identity, effective level and
decision source, with a bounded reason on unavailable or denied decisions.
Expose this through the work CLI's versioned JSON policy inspection, including
with the viewer closed. Let bdi invoke the same optional, user-installed
evaluator by an explicit trusted executable path for opted-in projects, and
show its decision and source. Never run an evaluator from a viewed checkout.
If configured evaluation fails, withhold that project's integration
observations. Existing bdi reads configured without the integrated work
package are outside this policy and remain read-only with respect to work
authority. An editor can persist the policy atomically using the same format.

## Project identity

Resolve the live session cwd and configured roots through filesystem realpath.
A symlink alias resolves to its target and cannot inherit permission from an
unrelated lexical parent. Find the nearest project boundary, stopping at a
nearer Git checkout or worktree even when it has no Beads store. For a non-Git
directory, use the nearest existing Beads root. Accept only the supported local
store at that root. With Beads 1.3.4, `bd --sandbox where --json` describes
the active workspace and database separately. Start it only after finding a
real local `.beads` directory. Use the same root and controlled locator
environment for this probe and subsequent calls. Reject redirected, symlinked,
external or ancestor-fallback tracker locations. Storage and Git routing
overrides from the process environment do not select a tracker for this
integration. A linked worktree is a
different project only when it has its own independent eligible store. Shared
Beads state between worktrees is unsupported in initial integration. Discovery
may inspect local markers but cannot initialize or repair a store or start a
tracker service. Surface unavailable stores without falling back.

Supported Beads 1.3.4 stores are local embedded Dolt and an already running,
project-owned classic Dolt server on Linux. The server route requires
numeric loopback, the default project data directory, a matching stored
project identity, and readable process ownership evidence. The policy checks
the listening socket, process generation and the database lock under that
directory. It rejects external, shared, proxied and redirected routes.
Serialize server lifecycle changes with work. The adapter checks identity
before each call, and `bd` opens its own connection afterward.

Use the canonical root as the stable local identifier. Bind an admitted
operation to the resolved root and local store instance and verify the
binding at privileged asynchronous boundaries. A path or store replacement
invalidates an in-flight binding, even when path text or issue prefix matches.
Moving a project requires review of root-based overrides and a fresh runtime
binding. Under `all-local`, a moved eligible project can receive the default
for a new session. Never transfer an old session's authority to it by name.

Every lookup, marker use, tracker call and recovery uses this project identity
and the full issue ID. Treat a resolved partial Beads ID as invalid when the
returned full ID differs. Determine the project from a trusted caller context
and store, never from marker text, a nickname or the adapter module's path.
When registering both the observer and bdi, bind the user-configured bdi
project key to the same canonical root and canonical native task directory.
`[omo.<project>]` names an existing configured project. Its `task_directory`
is an explicit native store path scoped to that project. Its
`observation_directory` is a private output path, disjoint across projects.
Avoid deriving either from a short ID or reporting a match with unresolved
scope.

For a non-login viewer launch, make native `node` and `bd` available on the
viewer's explicit PATH when using the shipped `work_policy_executable`.
The viewer does not source interactive shell profiles for this evaluator.
An evaluator launch failure is a fail-closed decision for the entire
project's activity, not proof that the project's configured grant is
disabled. First verify the installed executable from the same launch
environment; then diagnose missing task records or observer admissions
separately.

## Operations and reload

| Required level | Operations |
| --- | --- |
| `disabled` | Diagnose policy and project binding locally. No tracker or native work reads, tool writes or telemetry. |
| `observation` | Read `show`, `packet`, `limits`, and independently permitted native observations. |
| `management` | Additionally `create`, `edit`, `note`, direct `prepare`, `check`, `accept` and explicit `recover`, subject to actor, state and proof checks. |
| `delegation` | Additionally delegate `prepare`, prepared dispatch reservation and its matching result publication on the supported native route. |

Read current policy before each public work operation and guarded admission.
A known guarded session whose permission is reduced blocks new guarded
dispatches even when previously prepared. A revoked operation can only finish
already admitted result bookkeeping or mandatory cleanup using its captured
project, session, attempt and exact reservation. Never grant a new operation
through that captured decision. If the store or session binding changes,
retain the incomplete operation for explicit recovery. No policy edit
implicitly cancels workers or closes work. A later recorder callback cannot
adopt a newly prepared owner. New checks and acceptance always require a fresh
decision. Stop observation on a denied read, remove only the owned published
frame where possible and let existing telemetry expire on other readers.

Use one work tool registration per participating OmO session. Confirm the
project at session start and at dispatch, including in actual children. The
initial supported route is native Tasks on the host-backed runtime verified
with OmO 5.1.77. The guard covers routed task calls, including eval task calls
where the native runtime delivers the same hook. Coverage depends on the
actual participating hosts. The policy applies to calls routed through this
package. Other tools, direct user shell use and untested backends have their
own authority boundaries. The viewer never grants authority.

The ordinary Task guard has no WSL exclusion. On WSL, use the host-backed
Task route with the work adapter loaded in the coordinator **and** each
participating child. The coordinator's receipt alone does not prove that
the child loaded its hooks. This guards Beads admission, not filesystem
access or child termination. Qualify the resolved execution mode, not just
the requested role: a runtime fallback can select a different backend.

| Native Task deployment | What must be verified |
| --- | --- |
| In-process child session | The child session loads its own work tool and guard hooks despite sharing a process with its parent. An unprepared nested Task is refused by that child's guard. |
| Process-backed child | The launched child loads the same pinned work adapter and resolves the same operator policy and canonical tracker. An unprepared nested Task is refused in that child. Guard registration in the parent does not establish this. |

On WSL, a live OmO Task probe verified the process route with
`runner_kind: host-session`: its child recorded guard activation, could
read `beads_work limits`, and refused an unmarked nested Task with the
Beads guard's missing-marker error. Two in-process probe roles had
neither tool exposed and no guard activation entry; there was no nested
Task to test. This does not qualify in-process Task admission or the
independent `child-process` runner.

This result is consistent with OmO's lightweight in-process runner, not
an in-process rejection in the Beads hook. The runner builds a child with
extension discovery disabled and selects shared tools separately. The
ordinary in-process tool surface omits native Task tools; curated roles
narrow it further. A shared parent tool is not evidence that the work
adapter started with the child's own session identity. Keep guarded
Beads coordinators on the verified host-backed process route unless the
runtime provides a child-local hook and that route has been qualified.

The fork's consumer template specifically requests process mode with the
`host` process runner. A host-backed process Task and an independent
`child-process` runner are distinct configurations. Record the runner as
well as the actual execution mode when qualifying process-backed work.

For each deployment, use a disposable project, confirm the actual mode, and
verify a guarded child can execute its prepared work without gaining
coordinator acceptance authority. A fixture callback, a startup-only probe,
or a pass on the other backend is not a substitute.

The separate `bdi_native_admission` bridge defaults to `mode: "guarded"`.
On WSL it admits through the native Task surface when that surface and its
nested invocation API are available. The supported deployment is the
host-backed process route verified above. The explicit
`mode: "isolated"` request refuses when no qualified isolated executor is
available, without falling back to Task. The scheduler's native execution
gate is separate and unchanged.

## Work and observation records

Preserve `metadata.qrclipWork` version 1, `metadata.qrclipDispatch`, the
`QRCLIP_WORK` marker and existing check environment variables in the initial
transfer. Install only one writer for a project. A marker identifies the
prepared full ID and attempt within the actual caller's project. Only the
preparing actor can reserve it. The work package owns guarded Beads updates
and their uniquely reserved transitions.

| Record | Writer and interpretation |
| --- | --- |
| `qrclipWork.attempt` | Work package. Attempt ID, coordinator session, mode, preparation time, source fingerprints and prerequisite receipts. Beads status and assignee retain ownership and transition reservations. |
| `qrclipDispatch` | Work package called by the work adapter. Attempt, tool call, result digest, outcome and native task ID where known. Optional child identity is historical receipt data. A dispatch receipt records admission or error. |
| `qrclip-beads-dispatch-start/result` | Work adapter. Ordered reservations for a tool call, with result failures. Pair them with the actual native tool result and parent session. Observer consumes these records and never edits them. |
| Task/session state | Native OmO. Qualify current task and child by project, native store, parent, creation and current identity or generation. A task ID and run epoch can survive a child replacement. |
| Version 1 observation frames | Observer. Bounded, scoped, expiring snapshots and admissions. A result may arrive before its receipt callback finishes, so use the existing bounded correlation window. Missing, conflicting, stale and unsupported evidence remains unknown. |
| `qrclipWork.checked`, acceptance and recovery | Work package. Bind executed receipt, paths, hashes, prerequisites and cleanup to the attempt. Passing checks publish `checked.reviewReady` with the same attempt ID; failed checks do not. This is an observed handoff, not acceptance. The preparing actor reviews and accepts unchanged passing evidence. Existing approved fixture recovery and immutable artifact rules still apply. |

The observer must load before prospective admission. A childless historic
receipt plus a plausible task record leaves child identity unknown. The host
route uses public hooks and read-only authenticated current-state reads.
Private `_emit` instrumentation is outside this route. A detached PID
fallback also requires Linux PID namespace and process start identity.
Replayed frames retain their original observation time.

Keep assignment, presence, execution, outcome, check and acceptance separate.
Parentage, dependency and native ancestry are independent relations. The
ownership tree projects the same complete dependency snapshot used by
details, dependencies and JSON. Unsupported versions provide no work or
worker inference.

### Guarded writer change hints

- [x] On a successful dispatch receipt update, also identify the canonical
  checkout, project key, full bead ID and attempt to look up. Keep the bare
  project notification for older watchers.
- [x] Deliver an independently read binding without replacing the standing
  tracker rows or vouching for their readiness or freshness. Only current
  native status and authenticated Observer evidence can establish activity.
- [x] Exercise late and superseded reads with the normal collection held.
  Measure native latency from confirmed commit, not the receipt's pre-commit
  `recordedAt`; this regression is not a native latency measurement.

- [x] Opt in with a trusted exact checkout-to-project/socket binding; keep
  checkout configuration, archive settings and work grants independent.
- [x] Send only a bounded post-commit change hint, including metadata writes
  from the coordinator or a guarded child; keep the write result and polling
  unchanged when the watcher cannot be reached.
- [x] Verify exact routing, absent or refused sockets, and metadata-only and
  other same-status writes in disposable checks.
- [ ] Qualify delivery in the held native Task deployment before relying on
  it for a trial. A disposable adapter-host test is not that qualification.
- [x] Trace a guarded receipt's sender, Watcher intake, exact lookup, and
  consumer enqueue by project, full ID, and attempt using a private opt-in.

This fork's optional writer can wake `bdi watch` after a successful Beads
create, update (including metadata and same-status updates), or comment
append. Root and child hosts each load the binding from operator configuration;
no lifecycle archive or inherited hint environment variable is needed.

In the protected directory that holds `work-policy.json`, publish
`work-watcher-hints.json` atomically:

```json
{
  "version": 1,
  "projects": {
    "/srv/work/orchard": {
      "projectKey": "orchard-view",
      "socketPath": "/run/user/1000/beady-eye/watcher.sock"
    }
  }
}
```

The object key must be the exact canonical checkout, not its parent, a
symlink alias or a different worktree. The policy still admits the operation
separately. `projectKey` is the `name` of the corresponding `[[projects]]`
entry in the watcher's trusted viewer configuration, not the Beads prefix.
Use one token without whitespace or control characters; `watch`, `watch-all`
and `covered` are reserved. Without a matching valid trusted entry, no hint
is sent. A config file inside the checkout cannot opt in.

Use a canonical, absolute Unix socket path outside the checkout, in an
operator-controlled directory. The writer checks for an owner-only socket
owned by its effective user. For a disposable watcher, point the mapping
at the same path passed to `bdi watch --config "$VIEWER_CONFIG" --socket
"$WATCHER_SOCKET"`; with the default watcher socket, put its full absolute
path in the mapping. Keep the same trusted policy directory available in
every participating process-backed host. The work CLI uses the same
mapping beside its explicitly selected trusted policy.

The writer queues the bare project key and a newline for one connection
with a 100 ms deadline per notification. Guarded work does not wait for the
notification, and the sender does not wait for a reply, retry, or send
`covered`. A hint is not proof that the watcher refreshed. Direct `bd` or
unguarded writes do not produce it. Keep polling as the fallback; a
missing or failed socket does not change the write result.

The successful guarded receipt update alone also sends a bounded `receipt-v1`
line identifying the configured project key, canonical checkout, full bead
ID and attempt on a separate connection. A pre-extension watcher still acts on the bare key. No
receipt, task status or archive content is trusted from this hint.
For local embedded Beads 1.3.4, the watcher checks the configured route and
performs a read-only `show` on an independent thread. It coalesces duplicate
pending identities, with one executing read and at most 16 queued. Environment
capture, route checks and the read share a two-second deadline; each command's
output is capped at 256 KiB. Other routes, ambiguous identity, overload or a
failed read leave the ordinary project refresh in effect.

The exact `bd show --json` answer must contain one issue object with the
requested full ID (including any dotted suffix), a valid `updated_at`, and
work and dispatch metadata matching the requested attempt. This lookup decodes
only the fields needed for the binding. Beads can return expanded dependency
issue objects in `show`; those are not list edges and do not enter the standing
snapshot.

On the existing socket, `receipt-binding` is independent of `bead` and
`freshness`. Version-1 Viewer clients that do not recognize this line ignore
it. A participating Viewer keeps at most 64 unmerged bindings and requests a
redraw from standing rows. A conflicting attempt, equally new or newer row,
existing dispatch, or unavailable scope prevents the overlay. Only the
activity join sees it: it does not update tracker readiness or advance a
project timestamp. Native task status and authenticated Observer evidence
still decide execution. A receipt committed after native completion can
establish historical attribution but cannot create a live interval.

#### Private receipt handoff diagnostics

For a disposable run only, add `"traceReceipt": true` to the exact entry in
`work-watcher-hints.json`. Create an empty owner-only regular file named
`work-receipt-trace.jsonl` beside that file in the protected policy
directory before starting the hosts. For example, in a **fresh** directory:

```sh
(umask 077; set -C; : > "$POLICY_DIR/work-receipt-trace.jsonl")
bdi watch --trace-receipts --config "$VIEWER_CONFIG" --socket "$WATCHER_SOCKET" \
  2>"$PRIVATE_RUN_DIR/watcher.stderr"
```

Keep the trace directory private. Use this mapping and sink in the trusted
policy directory actually loaded by each native host, including nested
hosts (provision each directory if they differ); no trace environment
variable has to survive launch. The writer makes best-effort appends for
`owned-read`, `reservation-cas`, `exact-reread` and `publish-cas` as their
Beads invocations finish. `beforeCallMs` measures the binding hook when
present; `cliMs` measures the existing CLI invocation and is absent if it
did not start. These stage names identify the operation, not its success:
response decoding, ownership decisions and lifecycle archiving are
separate. The send outcome is recorded when the receipt hint settles, or
as `line-too-long` if it could not be sent.
`kernel-write` means the local write callback succeeded, **not** that the
Watcher saw the line. Absent, unsafe, or unusable sinks do not affect the
hint. A host without a valid mapping has no project key to trace.

Join the writer file(s) and the Watcher's stderr JSON lines on `project`,
`id`, and `attempt`; `side` and `reason` describe the observation. `at`
is the UTC event time, not the append or flush time. `elapsedMs` is a
local monotonic duration in milliseconds where applicable. Separate
processes' monotonic clocks cannot be joined. Only
short ASCII project tokens and full bead IDs with a UUID-shaped attempt
are traceable. The records contain no checkout or socket path, payload,
token, or raw error. Ordinary Watcher stderr is not part of the trace.
`intake` means the Watcher parsed the hint; the queue outcome measures
time since intake. The lookup result's `dequeue.at` is the dequeue time,
and `dequeue.elapsedMs` measures time from queue offer to receipt by the
worker. The first refused check or `exact-read` measures
the exact lookup, with `stages.routeMs`, `stages.showMs` and
`stages.revalidationMs` where their respective timing boundaries were
reached. The stage values need not sum to the total: parsing and final
identity checks remain part of the exact lookup. `binding-enqueued` means
at least one matching consumer's queue accepted the binding; its timer
starts at lookup completion and includes waiting to reacquire the hold.
It does not prove socket delivery. Compare the exact revision on the
ordinary and fast `watch-all` lines against independent Observer samples
and native completion. A writer archive event is not first visibility.

Both sides cap trace output at 256 records per process. The writer stops
appending when it observes a 128 KiB sink (concurrent appends can overrun
that threshold); the Watcher drops diagnostics when its trace queue is
full. Missing records are not proof of a failed stage. No new Beads reads,
retries or waits are introduced on the fast path. Remove the opt-ins and
dispose of the logs with the run.

### Archive and reconnect contract

The work writer, not a viewer pane, is responsible for recording guarded
lifecycle events when archiving is enabled. Archive rows record the full
bead identity and the actor observed by the writer, not an author inferred
from a prompt or from the coordinator's name. A parent bead relationship
and a child execution session are different links. Do not infer a child
session from a task name or record one before the writer receives its
identity. Direct `bd` use and unsupported adapters are outside guarded
writer coverage.

Set `BDI_BEADS_LIFECYCLE_ARCHIVE` to an absolute local JSONL path in
the writer's launch environment. Use a private directory outside the
checkout. The file is created with owner-only permissions; an unsafe
target is not used. Give the viewer the same setting if you also want
viewer observations. The loaded writer's `beads_work limits` reports
`lifecycleArchiveVersion` and `lifecycleArchiveConfigured`; a configured
path is not proof that an archive append succeeded. This is optional diagnostics, not a transactional
audit log: archive I/O failure never rolls back an already committed
Beads change. Keep or rotate the archive according to your retention
needs; no automatic deletion is performed.

For native OmO Tasks, prefer a `work-archives.json` file next to the trusted
work policy: `{"version":1,"projects":{"/work/example":"/var/private/example.jsonl"}}`.
Keys are exact canonical project paths. The archive is a canonical absolute
file path outside the checkout, and takes precedence over the writer's
environment variable. This file does not grant work permissions.
This lets process-backed children use the same destination even if their host
filters environment variables. The viewer still needs its own archive setting.
Confirm `beads_work limits` in each participating host and verify a
child-authored archive row; the parent's flag alone is not qualification.

For embedded stores, the policy pairs verified local storage paths and
identities with the config-only `bd --sandbox --readonly context --json`
report from Beads 1.3.4. It does not open the database merely to discover an
issue prefix. A deadline or mismatched route still fails closed; the
server-route checks and execution isolation requirements are unchanged.
Embedded tracker commands can wait up to 30 seconds under contention. A
timed-out mutation is not retried; inspect the exact tracker state before
recovery. In a live audit, finish receipt publication before allowing
workers to query the same embedded store.

An authorized child that calls `beads_work` directly uses the same archive
contract as its parent. Its own session must be the actor on creations and
updates. An enabled parent is not enough: qualify the child route's adapter
configuration and make the private archive setting available in that host.

After source loss, a last-known worker or coordinator is historical
evidence. It must not count as current execution, live presence, or
readiness. Reconnect is not itself evidence for every bead: qualify each
bead independently. An archive event can identify a bead whose previous
sample needs refreshing, but the absence of an archive event cannot prove
that an external writer made no change. An explicit policy denial is not
a transient network outage and must not be bypassed with cached native
evidence.

For an audit, keep tracker events and viewer observations distinguishable.
A tracker event records the confirmed mutation, its outcome, the actual
actor, the attempt and any established relationship or dispatch identity.
A viewer observation records the stored status it read and its derived
assignment, coordinator, worker, execution, presence, readiness and
freshness claims, including unavailable or conflicting sources. Correlate by
canonical project, full bead ID, attempt and task/session identity, with the
sample time separate from the source time. Record the initial view, material
claim changes and coverage transitions rather than repainting the same
observation into the archive. Missing samples (including when the viewer
was closed) are a coverage gap, not a mismatch or a confirmation. Keep
prompts, comments, credentials, raw command output and file contents out of
both record types.

The archive separates the viewer's effective execution and presence claims
from its current worker observations. For example, a closed bead can show a
conflict while an authenticated worker is active. The archive retains that
worker evidence without treating the bead as open or ready for review.

Compare stored fields only when the records identify the same tracker
revision. With archiving enabled, guarded status transitions carry a writer
revision identifier in the tracker update itself. The replay compares it
alongside the tracker timestamp. Older rows rely on a unique timestamp
candidate; a timestamp alone does not prove which revision was observed.
Uninstrumented writers need not advance the guarded revision identifier.
Compare native
execution claims against a qualified task/session observation independently:
a stored `in_progress` status neither establishes nor contradicts a live
child. A useful audit distinguishes agreement, disagreement, and missing or
unpaired evidence rather than turning the third outcome into either of the
first two.

Run `node tools/audit-replay.mjs /absolute/path/to/lifecycle.jsonl` on the
mixed stream. A match reports only the shared fields it compared; missing
or ambiguous revisions and historical attribution remain coverage gaps.
Viewer observations describe the projected snapshot, not a recording of
the terminal or proof that a particular row was in its viewport.

The viewer keeps its last-known attribution in memory while it is open.
An archive entry newer than the tracker row can mark that particular bead
outdated until refresh; neither an absent entry nor the archive tail's
bounded coverage establishes freshness. The archive is not used to
reconstruct active sessions after a viewer restart.

## What to verify when upgrading

Run the writer's policy and receipt tests, then verify the capability through
the loaded CLI and OmO tool. Use two disposable projects to check isolation,
including similar bead IDs, missing or wrong-project dispatch markers, and
revoked grants. Exercise the fixture's primary, cleanup and verification
actions on the intended runtime. A policy decision, a completed native
task, and a passing check are not interchangeable evidence of acceptance.
