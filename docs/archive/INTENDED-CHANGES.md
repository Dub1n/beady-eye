# Intended changes: compact trees and passive agent activity

## Herdr viewer startup and tracker availability

- [x] Add a portable opt-in setup command for the exact-session startup hook
  and a private notification socket, without rewriting global viewer config.
- [x] Resolve Herdr and user-installed tools from a plugin pane with a cold,
  non-login environment.
- [x] Provide an explicit launcher for restoring an operator-selected local
  Beads server before starting Herdr or OmO; keep passive reads passive.
- [x] Let an explicitly configured Herdr session restore Beads and open the
  viewer at server startup without taking focus or replacing a pane.
- [x] Separate CLI startup and session-list errors from tracker connectivity
  errors, without exposing subprocess stderr.
- [x] Document and verify cold startup, failure diagnostics and recovery
  without restarting WSL.

Verified with Cargo tests, Clippy, shell fixtures, and a separate Herdr server
that started a stopped test tracker and rendered its invented work in BDI
under a PATH without user binaries. No WSL restart. Nix was unavailable.

## Consolidated contributor guidance

- [x] Guidance: fold every unique current working note into CONTRIBUTING.md,
  preserving the fork history policy, upstream boundaries and test rules.
- [x] References: remove tracked CLAUDE.md, update live fork references and
  relative links/anchors, and retain accurate historical and upstream references.
- [x] Verification: validate the isolated documentation scope, retained guidance,
  links/anchors and whitespace for normal fork-main fast-forward publication.
  All checks pass, including Cargo formatting; Rust changes are doc comments
  only. Nix and contribution commands are unavailable. Cargo tests and Clippy
  are not rerun for this documentation-only change; no CI verdict is claimed.

## Fork maintainer integration workflow

- [x] Investigation: read the fork instructions and shared upstream contribution
  gate; verify the fork destination and preserve unrelated checkout/index work.
- [x] Implementation: align AGENTS.md, CONTRIBUTING.md and CLAUDE.md on a safe
  single-maintainer main checkout, verified fast-forward publication, useful
  history, optional review and isolation, with upstream rules unchanged.
- [x] Verification: inspect the isolated documentation diff, check policy
  consistency and local links, and report unavailable contribution checks.
  Documentation scope, whitespace, links/anchors and policy consistency pass.
  Nix and contribution commands are unavailable; Cargo tests and Clippy are
  not rerun for this documentation-only change. Upstream readiness is unchanged.

## Executable work test proxy

- [x] Preserve the existing test proxy bytes and make its shebang executable
  when fixture callers invoke it through a symlink.
- [x] Validate direct symlink execution against an invented disposable store
  without contacting a real tracker.

## Herdr project startup

- [x] Start the Herdr viewer focused on the project covering the launching
  pane, without narrowing the collection or changing explicit CLI scopes.
- [x] Preserve going up one level from a bead root and let that same shortcut
  go up from the project view to all configured projects.

## Lifecycle archive and reconnect

- [x] Allow the verified embedded-store location probe enough bounded time
  for measured WSL startup, without bypassing identity checks or changing
  the isolated-execution gate.

- [x] Opt in once to a private lifecycle archive written without the viewer:
  record successful guarded changes with project, full bead ID, new status,
  actor/session and known child relationships.
- [x] Preserve the last known attribution across source loss, flag it both in
  the pane and per bead, and clear the warning on qualified fresh evidence.
- [x] Use observed per-bead changes to narrow uncertainty after reconnect;
  absence of an archive event is not proof that no external change happened.
- [x] Record comparable writer facts and viewer claims, including source
  freshness and coverage gaps, without recording prompts or raw tool output.
- [x] Record child-authored bead creation and updates under the actual child
  session identity; qualify archive inheritance for supported native routes.
- [x] Let exact trusted project diagnostics supply the same private archive path
  to every native writer even when the host filters environment variables.
- [x] Verify the pinned embedded Beads route without opening the database just
  to discover an issue prefix; keep strict local binding and server checks.
- [x] Qualify the independent viewer's native worker observation source during
  the live process-backed child and grandchild audit.
- [x] Notify the observer after the guard finishes publishing a native
  receipt, so the observer does not race the tracker write.
- [x] Account for measured embedded-store contention with a bounded command
  deadline and distinguish timeouts from other failures without retrying writes.
- [x] Reject observer sessions outside the configured canonical checkout before
  invoking the policy evaluator, even when globally registered.
- [x] Allow an explicit local RPC key directory for authenticated worker
  observations when a native host omits the agent directory environment.
- [x] Authenticate nested hosted worker activity when the RPC context omits
  its immediate parent but agrees on exact host, route, task, child and root.
- [x] In the audit archive, retain observed worker execution and presence
  separately from conflict-masked display claims.
- [x] Refresh the normal viewer on a cadence shorter than the lifetime of its
  configured native observer frames, without extra tracker polls or audit backfill.

## WSL delegation and review handoff

- [ ] Verify ordinary native Task delegation with the Beads guard on WSL
  independently of the explicit coordinator execution boundary.
- [x] Publish attempt-bound review readiness with a passing work check and
  align direct work, delegated handoff, and accepted history in `bdi`.
- [x] Display a recorded handoff without waiting for the child to exit;
  preserve the separately observed execution state.
- [x] Default `bdi_native_admission` to guarded Task dispatch after native
  WSL verification; make stronger isolation explicit and fail closed.
- [ ] Verify in-process and process-backed native Task guard coverage
  separately and document the tested routes in the guide and `AGENTS.md`.

## OmO ownership lifecycle regression

- [x] Exercise direct create, prepare, check and acceptance with a scripted
  native OmO session, an isolated real Beads store and independent `bdi` reads.
- [x] Follow a delegated bead from coordinator reservation through child
  ownership and review handoff to coordinator acceptance, checking that the
  viewer does not confuse the two identities.
- [x] Report native and fixture coverage separately, including any admission
  boundary that prevents a model-free native child qualification.

## OmO session startup compatibility

- [x] Load the full session branch on both synchronous and asynchronous hosts,
  preserving recorded guard state and ignoring superseded startup reads.
- [x] Verify the adapter on a native offline host and qualify a new immutable
  pin without bundling unrelated work or altering prior pins.
- [x] Keep the real stopped-owner replacement test within its existing
  deadlines by using disposable tmpfs storage where available. Respect an
  explicitly configured temporary directory and retain the same receipt and
  acceptance assertions.

## Direct OmO Beads guard

- [x] Provide a workspace-bound explicit OmO extension entry using the existing
  work tool, delegation policy and Task guard, without changing normal launches.
- [x] Document the approval-safe Stelae handoff and verify native WSL startup,
  refusal and unflagged behavior separately from callback coverage.

## Local viewer executable discovery

- [x] Investigation: reproduce the installed viewer's start failure with its
  inherited launcher PATH and distinguish spawn errors from tracker failures.
- [x] Implementation: correct only the affected local project's environment
  configuration, preserving unrelated source, installation and pane state.
- [x] Verification: configured discovery passes with minimal and inherited
  launcher PATHs; the installed viewer reads the real project with no failures
  under a read-only filesystem. No source build or installation is needed.
- [x] Final report: preserve exact failure, correction, rollback and verification
  evidence in the requested private report without publishing deployment data.

## Export preview inherited readiness

- [x] Investigation: trace inherited blocking semantics against supported Beads
  source; isolate the dirty baseline without reading a live tracker.
- [x] Implementation: include ancestor blocking evidence in export previews,
  retain the whole graph and project/full-ID scope, and distinguish unavailable
  semantics without changing native readiness or dispatch guards.
- [x] Verification: nine graph tests and 29 coordinator CLI tests pass, covering
  invented ancestor chains, terminal/related edges, missing/unsupported ancestry
  and cycles; Cargo fmt and all-target Clippy pass. Nix is unavailable.
- [x] Final report: record exact changed files, baseline preservation, checks
  and parity limits in the requested private report; no tracker migration.

## Read-only ordinary seal proposal

- [x] Investigation: read the exact preflight, source review and seal input
  contract; preserve the existing dirty source and index before local edits.
- [x] Implementation: add explicit pre-prepare proposal mode for exact open,
  unassigned ordinary work, using existing observation policy and proof resolver;
  bind type, target revision, store, dependencies and effective proof closure.
- [x] Verification: invented CLI and registered-tool cases cover eligible work,
  ambiguity, mismatches, unauthorized reads and invalidation after scope/proof
  changes; preserve active-attempt, execution and acceptance gates. All 58 seal
  tests pass; native initialization timeouts and unavailable Nix are reported.
- [x] Final report: record exact results and a later contained read-only recipe in
  the requested private seal-proposal.md without invoking a live connector.

## Read-only ordinary seal preflight

- [x] Investigation: preserve the dirty baseline and use the seal retrieval contract
  with the production writer's exact accepted-proof and direct blocker scope.
- [x] Implementation: expose an observation-only, exact-attempt projection of
  canonical proof objects, expected hashes, identities and roles; exclude secrets
  and descriptions and report unknown runner coverage as unavailable.
- [x] Verification: exercise the scoped entry with invented fresh, historical,
  retired, duplicate, changed and missing evidence; prove no mutating calls and
  incomplete closure refusal without relaxing any execution guard.
- [x] Final report: integrate only the reviewed local diff after baseline checks
  and document the exact next-run entry point and remaining closure requirements.

## Explicit coordinator

### Native WSL parallel readiness control

- [x] Prove two independent invented leaves are ready in `bdi coord plan`,
  then verify the registered coordinator refuses activation without preparing
  either leaf or writing admission state. Keep the native guard unchanged.

### Identity-bound stopped-owner settlement

- [x] Investigation: preserve the dirty baseline in an isolated source copy and
  inspect the existing dispatch, ownership and native capability boundary.
- [x] Implementation: bind trusted stopped-owner settlement to exact admission,
  runtime worker, call/result and all member attempts; require a final durable
  admission fence and descendant stop, with no caller JSON authority.
- [x] Verification: test identity changes, queued/unknown outcomes, unavailable
  providers, deadlines, replay and durable reload; prove entry refusal and
  injected settlement over invented projects, preserving capacity/reservations.
  All 41 scheduler and six settlement tests pass. The full adapter run has 95
  passes, one archive-dependent skip and one unchanged native initialization
  timeout before writer execution. Cargo formatting, all-target Clippy and
  2,660 library tests pass (one existing ignored). Nix is unavailable.
- [x] Final report: integrate only the reviewed scoped diff after byte-exact
  baseline/index gates; record receipts and the remaining dispatch adapter gap.

### Official export shape compatibility

- [x] Investigation: preserve a private copy of the current local baseline and
  diagnose tagged issue RawValue decoding and public context compatibility.
- [x] Implementation: decode validated tagged issues directly from their original
  bytes; preserve proof metadata, strict tags, memories and known route checks.
- [x] Verification: use small invented wire fixtures, run current Cargo tests,
  formatting and Clippy, including inspection activation/writer refusals; check
  baseline hashes, index and exact scope before applying the local diff.
- [x] Final report: record validation, unavailable gates and retained artifacts in
  the local compatibility report; preserve unrelated edits without installing,
  staging, committing or contacting a tracker.

### Server route binding correction

- [x] Require a trimmed nonblank host and explicit nonzero port in supported
  server context before any config/export call; preserve embedded context support.
- [x] Verify missing host, missing port, blank host and zero port refuse with zero
  stdout and only initial context; retain valid server and embedded controls.
- [x] Rebuild and run focused tests, formatting and Clippy, plus independent offline
  CLI probes and the private genuine dummy server fixture.

### Server read completeness correction

- [x] Investigation: reproduce creator exclusions and official tagged memories in
  a private genuine Dolt fixture; preserve the staged dirty baseline and evidence.
- [x] Implementation: refuse creator exclusions or indeterminate effective config;
  validate tagged memories as non-graph records without disclosing their contents,
  retaining the digest of the complete export and correcting the documented scope.
- [x] Verification: rebuild, run focused and regression checks, compare exact full
  logical store snapshots and prove activation refusals on private loopback only.
- [x] Final report: retain the correction diff and exact outcomes/limitations;
  do not deploy, install, change live configuration or replace retained evidence.

### Fresh read-only export planning

- [x] Investigation: validate official bd export/context behavior on invented data.
- [x] Implementation: add an opt-in bounded official read adapter, binding a stable
  fresh capture to canonical project, route, digest and observation time; retain
  every issue/dependency and provide compact JSON without activation authority.
- [x] Verification: cover graph completeness, readonly commands, changed/stale and
  mismatched evidence refusal, plus native embedded planning regression offline.
- [x] Final report: document extraction, compatibility, checks and limitations in
  the disposable source copy and retain the local artifact outside deployment.

### Ordinary accepted-proof revalidation

- [x] Preserve original closed ordinary proof and append a durable superseding
  generation through a public guarded operation using a separately accepted
  exact-contract work item, with distinct checking and reviewing sessions.
- [x] Revalidate exact scope, current fingerprints, original receipts and blocking
  dependencies under a unique transition owner; verify exact tracker readback.
- [x] Qualify on invented isolated tracker/checkout data without relaxing fixture,
  policy, first-case or historical approval gates. Revalidate the requested local
  source contract and report actual authority/evidence blockers privately.
- [ ] Apply the exact authorized local prerequisite refresh and leaf acceptance.
  Blocked on an actual separately checked/accepted candidate and available native
  worker authority; no actual tracker mutation or actor substitution performed.

### Explicit Android source validation

- [x] Add an opt-in Android profile to the guarded source supervisor with exact
  file scope, deterministic patch evidence and a separate offline reviewer path.
- [x] Keep source/tracker and protected inputs read-only; isolate writable runtime,
  Gradle caches and build outputs using existing operator-provisioned assets.
- [x] Qualify on invented data with focused refusal/lifetime tests, then attempt
  only the authorized real leaf in an independent copy; record setup blockers,
  compile/package results and distinct child receipts without tracker writes.

### Disposable source-work release qualification

- [x] Extend the existing dedicated process contract for an independently
  provisioned invented source repo, read-only canonical source/tracker and exact
  staged writable files, preserving marker-only and native guard contracts.
- [x] Prove one real ordinary source edit and test, protected/dependency refusals,
  patch allowlist, separate durable admission/exit, independent coordinator review
  and public writer acceptance/readback without touching actual QR-Clip.
- [x] Record focused checks and the read-only ownership collection path; missing
  queue inventory must retain unknown owners and require separate scope agreement.
  One real worker passed three source tests; 23 original process/source files
  bind acceptance. Eight Python and 27 Node regressions pass. Normal exit is
  qualified; shared networking, native queues and crash/reboot recovery are not.
  Original memory-backed journals are retained byte-for-byte in a synced disk
  archive; no power-loss-before-archive guarantee is claimed.

### Dedicated dummy tracker acceptance

- [x] Refuse retroactive writer authority for the unprepared run-3 leaf; preserve
  its original boundary evidence and admit exactly one fresh invented leaf.
- [x] Connect the opt-in scheduler to the dedicated supervisor and existing writer,
  binding preparation, admission, process evidence and stopped reconciliation.
- [x] Run a real functional writer check, independently review the evidence, accept
  through the coordinator writer and read back durable Beads closure.
- [x] Retain focused checks, release barriers and an appended private handoff.
  One real model worker passed after a separately retained pre-model failure and
  explicit stopped-owner recovery on the same leaf; no attempt was replayed.
  Native queues, legacy authority, forced stopping and network isolation remain
  unqualified; no user/runtime defaults or configuration changed.

### Dedicated process boundary qualification

- [x] Recheck the integrated native route and qualify one fresh explicitly
  orchestrated dummy leaf, or retain its exact hard blocker.
- [x] Stage an opt-in BDI-owned process supervisor with exclusive durable
  admission, kernel file/shell isolation and independent lifetime evidence.
- [x] Record real marker writes/refusals, worker result and namespace exit
  separately; preserve mandatory guards and make no existing-agent claims.
  One real dedicated worker passed file/shell marker checks and normal exit.
  Integrated native Task admission, shared queue inventory, network isolation,
  forced stopping and writer acceptance remain unqualified.

### Authoritative single-OmO ownership reconciliation

- [x] Bind guarded admission to canonical project/worktree, durable run and
  assignment attempt, sorted full bead IDs and runtime worker identity.
- [x] Adopt exactly one matching queued/starting/active/stopping worker after
  a lost ACK; freeze incomplete, unavailable, conflicting or unmapped inventory.
- [x] Require causal admission ordering or durable final/idempotent evidence,
  fresh eligibility and reservations before replacement; reclaim eligible old
  in-progress work only in explicit single-authority mode.
- [x] Test deterministic trusted inventory receipts, preserve native guards and
  document the concrete native guard/inventory qualification path and handoff.
  Production inventory and whole-runtime guard qualification remain unavailable;
  positive authority/fence evidence is injected-runtime coverage only.

### Bounded native scheduler slice

- [x] Reuse the CLI graph collector, public writer and opt-in admission bridge
  for deterministic fresh selection and discovery within one bounded activation.
- [x] Persist assignment decisions, compact exact per-bead briefs/results and
  canonical path/shared-resource reservations with configurable capacity.
- [x] Group related eligible beads or select one per worker; keep preparation,
  dispatch prerequisites and acceptance checks exact for every bead.
- [x] Reconcile original admission receipts without replay; freeze ambiguous
  preparation, admission and stop, retaining resources until confirmed stopped.
- [x] Prove the integrated dummy CLI and injected runtime, compare dependency
  and acceptance rules, measure available brief/tool overhead, and record the
  supported-host guard and stopped-owner qualification still needed.
  Positive release is injected-runtime proof only; production execution and
  stopped-owner qualification remain blocked, with WSL refusal unchanged.

### Native admission bridge slice

- [x] Add a separately opted-in same-preparing-session coordinator tool for one
  bounded ordinary dummy admission through the existing native work guard.
- [x] Persist admission intent and compact native receipts; reconcile exact
  receipts on repeat calls and freeze ambiguous acknowledgements without replay.
- [x] Reject unsupported guards and validate with an injected native runtime;
  attempt a live dummy only if the existing local prerequisites qualify.
  Local WSL qualification refuses before intent; no live worker was launched.
- [x] Record the local nested API contract, test evidence and precise remaining
  scheduler prerequisites in the handoff and fork documentation.

### Second disposable native gate

- [x] Recheck independent dummy checkout/store/policy isolation and preserve
  the starting changes and private failure artifacts.
- [ ] Diagnose and correct guarded fixture/adapter failures without weakening
  guards, check assertions or deadlines. Fresh memory-backed runs pass; the
  historical negative receipt was not retained and its exact cause is unproved.
- [x] Make the existing tracker proxy executable so its symlinked race fixtures
  can reach their intended transition boundaries.
- [x] Verify expired deferral cannot release work awaiting ordinary acceptance.
- [x] Keep closed gate prerequisites as bound terminal facts in the writer;
  require ordinary acceptance for work and refuse reopened or changed gates.
- [ ] Qualify one native implementation activation with group/single presets,
  dynamic beads, capacity/scope reservations, stop/defer/resume, stopped-owner
  evidence, separate parent acceptance, rework, restart and complete gate graph.
- [x] Record exact checks, scoped usage if available, and remaining native
  qualification blockers in the private handoff.

- [x] Require accepted, current ownership descendants before governed parent
  preparation, checking or acceptance; a closed status alone is insufficient.
- [x] Return a definite failed acceptance check to rejected work so the
  designated worker can resubmit; retain the freeze for uncertain calls.
- [ ] Prove a single activated native implementation loop on a disposable
  checkout, including dynamic work, capacity/conflicts, pause and restart.

- [x] Reconcile a governed ownership tree against fresh tracker reads,
  admitting newly labeled children only under authorized parents.
- [x] Require explicit, exact stopped-owner evidence before recovery and
  never recover an active, ambiguous, or submitted claim by inference.
- [x] Optionally verify a fresh terminal native task and its matching
  observer admission before reopening a verified abandoned delegated claim.
- [x] Keep submission and rejection separate from policy-checked acceptance
  by an authorized parent owner or root approver.

- [x] Read canonical and once-encoded work metadata, identifying malformed
  records by bead without exposing the payload.
- [x] Preview an entire isolated tracker without making the inventory
  activatable or silently dropping scheduling edges.
- [x] Orchestrate only explicitly reviewed ordinary software leaves in a
  bounded foreground run; reconcile fresh tracker state and keep worker
  outcomes separate from tracker acceptance.

- [x] Plan an ownership tree and its blocker edges without activating work.
- [x] Bind explicit activation to the preview and an independent local
  tracker. Run bounded OmO inspections without worker tools or tracker writes;
  refuse unsupported guards instead of substituting this route.
- [x] Distinguish launch, process outcome and recorded acceptance, including
  dependency release and conservative handling of stale plans.
- [x] Specify the full guarded lifecycle and the ordered acceptance tests.
- [ ] Verify current real-tree planning and snapshot activation when the
  source can provide a default read-only export.

## Optional OmO Native worker nicknames

- [x] Read a display-only nickname from an already linked native task record;
  keep task identity, steering handle and activity qualification independent.
- [x] Show the nickname in worker details and on live compact rows, preserving
  status and keeping model context where it fits.
- [x] Verify with invented data that absent or invalid nicknames keep the
  existing display and that repeated labels never collapse workers.

## Checkout cleanup and viewer follow-ups

- [x] Move the enduring worker-evidence design into maintained documentation;
  keep experiments, captures and local agent state out of Git.
- [x] Refresh pane titles without polling trackers or changing focus.
- [x] Restore the previous scope when leaving the temporary all-trees view,
  and hide leaves that were already complete when completed work was hidden.
- [x] Draw pane preview content flush with the left edge and distinguish
  confirmed worker execution from known live presence in project notices.

Open follow-ups (not part of this cleanup):

- [ ] Make related beads in details clickable and let details open even when
  the target does not meet the current tree filter.
- [ ] Investigate lost bead and pane association after abort; first establish
  the exact conditions and distinguish lost evidence from a lost binding.
- [ ] Decide in the optional work adapter whether new children require
  reopening a completed parent and how ownership should be handled.
- [ ] Explore optional session-to-bead assignment policy in the agent
  integration, including projects without trackers.
- [ ] Design explicit operator actions for assigning panes, editing beads or
  starting a worker from a bead. Keep any such writes separate from viewing.
- [ ] Investigate interactive pane preview only with current-target and input
  routing guarantees.

## Guarded work and evidence

- [x] Keep the viewer passive. The separate work writer uses an exact
  project policy; a repository or a bead cannot grant that permission.
- [x] Let a project select a pinned, named fixture without accepting
  arbitrary commands. Detect changed evidence after cleanup and keep
  protected execution distinct from trusted execution.
- [x] Verify a separate root-owned immutable archive against accepted
  Beads digests while the checkout and tracker remain writable.
- [x] Record scoped pane observations without treating missed intervals
  as proof that a worker was active or idle.

## Orchestrator evidence follow-up

### Correlation and work records

- [ ] Resolve missing delegated child-session links only where current-attempt,
  native task and independently verified host identities establish the link;
  retain unknown and conflict states for incomplete or contradictory evidence.
- [x] Audit existing work-record operations and provide a read-only diagnostic
  and narrowly justified safeguards without changing acceptance semantics or
  imposing extra agent reporting.
- [x] Diagnose multiple worker receipts independently, with bounded traversal
  and explicit duplicate or malformed receipt ambiguity.
- [ ] Include diagnostic fixtures in the repository's Nix contribution checks.

### Passive evidence and delivery

- [x] Investigate native authentication and observer sources, optional change
  sources, history and usage; implement only evidence-backed improvements.
- [ ] Validate synthetic fixtures, real read-only records, authenticated live
  streams and interactive views separately; document unavailable coverage.
- [ ] Reconcile the fork guide and upstream extraction plan, review integration,
  and deliver through the fork's contribution and installation workflow.

Status: the earlier changes are implemented in this fork (including the 0.43.0
follow-up checklist); the orchestrator evidence follow-up above is in progress.
This document remains the agreed design and
acceptance checklist. See [the fork guide](docs/passive-activity.md) for actual
configuration and controls, and [the validation report](docs/validation-passive-activity.md)
for tested coverage and platform/source limits. Upstream screenshots and optional
write integrations do not describe this fork's default passive viewing path.

## Purpose and boundaries

Preserve beady-eye's recognisable tree layout, colours, selection, folding,
search, bead details and optional pane preview. Add targeted compact rendering
controls, scoped completed-work visibility and automatic execution correlation.
The default should remain a simple tree rather than a dashboard or Kanban board.

The viewer must acquire information without additional agent commands, prompt
instructions, AGENTS.md additions or reporting duties. It must not alter Beads
statuses, assignees, acceptance records or ownership to make its display work.
Existing workflow operations remain authoritative. Automatic acceptance, task
redispatch, recovery and gate settlement are outside this feature.

The new viewing path is read-only. Existing explicit write commands are a
separate upstream capability, not something opening this view starts. No watcher,
gate writer or agent integration requiring manual registration is enabled merely
by opening the viewer.

## Tree rows and identity

Use a three-character ASCII state marker, such as `[~]`, before the title.
Do not display bead IDs or child suffixes (such as `.1`) in normal tree rows.
Use that space for the marker and useful title text. Omit the repeated tracker
prefix entirely: the project header identifies the tracker, without a separate
prefix legend.

Full IDs remain canonical internally and appear in details. Search accepts full
IDs, shortened IDs and titles; the copy-ID command copies the complete ID.
Selection, folding and correlation use project plus full ID, never title text.
Repeated titles must not collapse distinct beads into one identity.

A dependency rendered outside its own project needs an explicit foreign-project
qualifier. A multi-project view retains project headers. Do not make otherwise
ambiguous IDs or rows indistinguishable by removing their project context.

Invented example (model labels illustrate placement, not actual assignments):

```text
arkham
  [~] Move payments to the new gateway          1/4  Sol
    [~] Implement the refund path                   Luna
    [?] Cut the live keys over
    [T] Review gateway boundaries                   Sol
    [x] Pin the client version
```

## Width, indentation and fonts

- Truncate tree rows; never wrap one bead across multiple list rows.
- Fit using terminal display-cell widths, respecting Unicode and styled text.
- Reduce optional fields and padding before sacrificing essential title space.
  At narrow widths, the state and title take precedence over model, priority,
  progress and badges; every omitted field remains accessible in details.
- Details must remain reachable at every usable width. Use the available pane
  width on narrow terminals instead of refusing details below a fixed threshold.
  Prose in details may wrap and scroll; the single-row rule applies to the tree.
- Make hierarchy indentation configurable, with a nominal two-cell compact
  default. Keep connectors, selection and fold markers coherent with the chosen
  spacing. Space can be recovered without changing the parent-child structure.
- Preserve the existing Unicode connector style by default, with a complete
  ASCII alternative that requires neither an icon font nor unusual glyphs.
  State markers are ASCII in both modes; colour is supplementary information.
- Do not add a new minimum-width barrier for viewing, navigation or details.
  Extremely small panes should degrade predictably without drawing out of bounds.
- Keep pane preview optional and toggleable so it need not consume list height.

## Views and completed work

Provide three views, with distinct scope and execution filtering:

1. **Current work (default):** all roots with at least one open, in-progress,
   blocked or hooked/prepared bead anywhere beneath them, including the root
   itself. Preserve ancestors needed to connect matching descendants. An active
   descendant beneath a closed parent must remain reachable. Other nonterminal
   statuses must receive an explicit policy and remain discoverable, rather than
   silently vanishing as the tracker gains statuses.
2. **Activity:** executing work, prepared work, blocked items needing attention,
   and finished work awaiting review or acceptance, with ancestry for context.
   This is not simply a list of panes currently marked working. Unknown activity
   is distinguishable from confirmed inactivity.
3. **History:** searchable closed work across the project, including roots absent
   from the default view.

A hotkey toggles closed beads within the current scope. Relevant closed children
can be folded into counts, preserving beady-eye's compact completed-run behaviour.
History provides access to unrelated closed roots; toggling closed children does
not unexpectedly replace a focused scope with every historical root.

Hide narrowly identified disposable contract-test records by default, with a
visible hidden count and an override. Identify them using a configurable,
conservative combination of provenance/metadata and known fixture conventions;
never hide all titles containing “fixture”. Legitimate product validation work
can involve fixtures. Historical identification must not require mutating old
beads. Isolating future tests in a disposable tracker is separate maintenance.

## Navigation and refresh stability

- Up/down: highlight the preceding/next visible row.
- Right: expand a collapsed branch; on an expanded branch, select its first child.
- Left: collapse an expanded branch; otherwise select its parent.
- Ctrl+Space: set the selected root separately and idempotently. F retains the
  existing focus/restore action; Home restores the default ownership forest.
- Home or H: restore the default ownership forest containing unfinished work.
- Backspace: reveal the parent root level while retaining selected bead and filters.
- Space and Enter: open bead details, with the same follow/focus action in details.
- Keep the ready/unblocking view and dependency relations available. Use a
  separate dependency graph rather than duplicating shared blockers in the
  default ownership hierarchy. Each project-qualified bead appears once there.
- Provide discoverable keys for the completed toggle, view switching, search,
  full-ID copying, pane focus and optional preview. Resolve collisions with
  upstream bindings and update help together; unspecified key letters are not
  fixed by this document.

Arrows follow conventional tree navigation. Root selection is an independent
shortcut, and project headers and summaries keep defined fold/navigation actions.

Preserve selected bead, explicit root, fold state and scroll position across
refreshes where possible. A bead closing or its worker finishing must not remove
a tree the user is inspecting or automatically move focus. Retain such context
until explicit navigation/view reset; Home recomputes the default filter. If a
bead disappears or becomes unreadable, show that fact and offer a predictable
selection fallback rather than silently jumping elsewhere.

## Display states versus persistent statuses

These markers are derived viewer states, not new Beads database statuses.
Details always expose the stored status and the evidence behind the marker.

| Marker | Meaning | Required evidence |
| --- | --- | --- |
| `[ ]` | Open, not started | Stored open status |
| `[~]` | Working | In-progress bead and current execution evidence |
| `[<]` | Prepared/reserved | Stored hooked status; execution not yet confirmed |
| `[?]` | Blocked | Stored blocked status |
| `[T]` | Worker finished; review or validation pending | Matching current task ended; outcome qualifications remain visible |
| `[A]` | Awaiting acceptance | Explicit workflow evidence that the result is ready for acceptance |
| `[F]` | Execution failed | Matching current execution failed |
| `[-]` | Execution cancelled | Matching current execution was cancelled |
| `[x]` | Bead closed | Stored closed status |
| `[!]` | Conflicting state or evidence requiring attention | A concrete detected inconsistency, explained in details |

Priority is a separate field, never the meaning of `[!]`. `[D]` for documentation
is reserved for possible later work; do not infer it now. Forwarded and
implemented-broken are not initial states because current inputs do not reliably
establish them.

### Precedence and qualifications

Closed beads stay `[x]`. Closure alone does not establish functional validation
or real-backend proof. Show acceptance evidence separately; a suspicious closed
record can carry an additional conflict warning without losing its closed marker.

Open, hooked and blocked beads retain their persistent-state marker. Execution
facts appear beside them or in details. Contradictory evidence may add `[!]` as a
warning; it must not silently rewrite their stored meaning.

For in-progress beads, refine the marker using the matching current attempt.
Use `[~]` plus a compact `?` qualifier on the right (explained as activity unknown
in details) when liveness is not established. Do not equate a missing runtime file or stale observation with
working, failed or cancelled execution.

A completed task proves execution ended, not that it succeeded or is acceptable.
Use `[T]` with “outcome unverified” where necessary. Use `[A]` only when the
existing workflow establishes readiness, such as passing applicable checks and
an explicit review-ready transition. Define that predicate in the adapter;
absence of acceptance is not itself readiness. If present records cannot prove
it, retain `[T]`. A failed check remains visible even if the native task ended
normally. Cancellation describes execution, not necessarily a dropped task.

A detected conflict must explain the incompatible facts and their provenance.
An unavailable source is unknown, not automatically conflicting evidence.

## Parent beads, workers and progress

A parent can have its own coordinator/worker while children have separate
workers. Show parent activity independently of child completion progress; where
space permits, both the progress count and model appear on its row.

A parent worker does not own every child. Child execution does not establish
that the parent itself is executing. Parent status remains independent of child
status: a closed parent with unfinished descendants remains inspectable and can
carry a warning.

Define and document progress denominators consistently, retaining upstream
semantics where suitable. Explain in details what is counted, whether descendants
or direct children, and how shared/dependency nodes are deduplicated. Progress
counts describe recorded completion, not verified product acceptance.

Replace repetitive short activity labels with the model, preferably short labels
such as Luna or Sol when unambiguous. Other models retain intelligible names.
Model is not unique worker identity: details include worker name/type, task ID,
child session, coordinator and attempt. Several same-model workers must remain
distinguishable when expanded. Prefer the effective execution model over merely
requested configuration; unavailable model data stays unknown.

## Passive information acquisition

### Sources and authority

- **Beads:** persistent identity, hierarchy, dependencies, status, priority,
  assignee, attempt/dispatch metadata, check records and acceptance records.
- **OmO native task records:** task identity, parent/root and child sessions,
  worker name/type, effective model, runtime outcome and execution timestamps.
- **Herdr:** actual pane availability, agent/pane state, focus operations and
  optional preview. A worker need not have a separate pane.

Existing dispatch metadata can contain a dispatch-time `running` value long
after native execution has completed. Treat it as a receipt, not a heartbeat.
Native completion does not close the bead or grant acceptance.

### Correlation

Use project identity plus bead ID plus current attempt as the base. Resolve the
existing dispatch task ID to its native task record, then validate coordinator,
project and session consistency where available. A previous attempt's recent
completion must not supersede a current attempt. Validate dispatch attempt IDs
before using task outcomes.

Support one coordinator owning multiple beads and workers executing without
separate panes. Do not force these into upstream's one-bead-per-pane claim model.
Link a worker to a pane only with reliable session identity; sharing a working
directory, title, model or coordinator does not prove worker-pane identity.

For multiple current workers, retain individual execution records and aggregate
without hiding failures or pending work. Define deterministic precedence for
mixed outcomes; ambiguous ownership produces a qualified state or conflict,
never an arbitrary winner. Preserve provenance for each decision.

### Adapter boundary

Keep workflow-specific metadata interpretation in an optional OmO adapter,
configured for the owning project/runtime. Generic collection/model/rendering
consume normalised activity evidence and remain useful with plain Beads alone.
Do not hardcode a private deployment's paths, project names or metadata schema
into generic tree rendering.

The adapter can read existing fields such as `qrclipWork.attempt` and
`qrclipDispatch` when configured for that convention. These names describe an
existing integration contract, not a requirement imposed on every tracker.
Version adapter inputs, validate schemas and degrade explicitly on unsupported
runtime versions. Native files are implementation details unless backed by a
stable API; prefer a supported read interface when one exists.

### Refresh, optional hooks and failure handling

Use bounded reads and cache parsed results; read each tracker/task source once
per relevant refresh rather than spawning one process per displayed row. Observe
file updates or runtime events where practical, with bounded polling fallback.
Expose source freshness and last successful observation. Recover from partial
writes, removed task files, restarts and unreachable trackers while clearly
marking cached information as last known.

Existing native task and session records should provide the initial integration.
Only if a necessary correlation cannot be acquired passively may a small runtime
hook publish it automatically to a local viewer channel. Such a hook adds no
agent instructions, calls, acceptance decisions or tracker writes. If unavailable,
viewing still works with reduced activity information. Viewer failures must not
block dispatch, acceptance or ordinary work.

Any cache is derived, disposable data, not another authoritative task ledger.
Keep it outside the tracker. Read only the configured local sources, avoid
unbounded transcript scanning and do not send task/session content externally.
For preview, identify whether output belongs to the worker or its coordinator;
never present coordinator output as a worker's private execution stream.

## Packaging and implementation outline

Retain installation as a Herdr plugin. Fork builds must use their own repository,
release assets and matching manifest; do not accidentally install upstream's
unmodified binary. Preserve standalone use and plain-Beads operation.

Suggested implementation order:

1. Define normalised evidence, derived-state rules and configurable source mapping.
2. Add the passive OmO reader and validate current-attempt correlation.
3. Render bracket markers, model labels and parent activity plus progress.
4. Add ID-free rows, width handling, adjustable indentation and ASCII connectors.
5. Implement the three views, completed toggle and focus/fold navigation.
6. Reconcile help, configuration reference, design documentation and packaging.

## Acceptance criteria

- No extra agent commands, prompt additions or reporting steps are required.
- Opening, refreshing and navigating the view issue no tracker mutations.
- Plain Beads works without OmO or Herdr, with explicit activity limitations.
- An old dispatch receipt cannot make a completed worker appear to be executing.
- Worker completion, successful checks, acceptance and bead closure remain distinct.
- Parent and child workers can coexist; one coordinator can own multiple beads.
- Current-attempt matching rejects stale receipts, cross-project collisions and
  ambiguous worker/pane joins; multiple workers and missing files are covered.
- All specified markers, precedence rules, unknown cases and conflict explanations
  are exercised with invented inputs, including completed tasks with failed checks.
- At 30, 40, 60 and 80 columns, deep trees truncate predictably and navigation,
  selection and scrollable details remain usable; test smaller widths for bounds.
- ASCII rendering needs no special font. Full IDs remain searchable and copyable.
- Root focusing, parent reveal, folding, completed toggling and Home behave as
  specified, including live closure while a branch is selected.
- Current work includes blocked and hooked descendants; History exposes old closed
  roots. Disposable fixture filtering is narrow, reversible and visibly counted.
- Refresh preserves inspection context and shows stale/unavailable sources.
- Validate the built plugin in Herdr as well as renderer/model tests. A passing
  source test alone is not evidence that the installed plugin runs the fork.

All committed examples and test fixtures must be invented, in accordance with
[CONTRIBUTING.md](CONTRIBUTING.md). Do not publish local task captures, sessions,
paths, private project descriptions or logs as implementation fixtures.

## Tree interaction and search follow-up

The following checklist tracks the next increment; earlier implemented sections
remain the baseline. Configuration examples use invented projects.

- [x] Root indentation: `never`, `single-tree`, `always` modes for suppressing
  the project-to-bead indent while preserving nested connector alignment.
- [x] Scroll keybinding help with Up/Down without closing it.
- [x] General opt-in regex title exclusions; suppress excluded placeholders
  independently of completed visibility, retain explicit exclusion override.
- [x] Hide completed work consistently in trees without live agents.
- [x] Search: default jump mode plus optional live filter, Up/Down while editing,
  Ctrl+F alias, status-prefix OR matching combined with title text by AND.
- [x] Remove redundant directory-scope explanatory row from compact views.
- [x] Keep concise selected-status legend at the bottom of the bead band,
  sharing its row with bottom overflow dots.
- [x] Mouse (revised below): Alt+click sets root; double-click opens details;
  Ctrl+click goes up one root level and selects
  the clicked bead; click an already selected parent toggles its fold.
- [x] Sticky project headers with counts and overflow dots: configurable active
  header or all hidden headers at top/bottom, respecting tiny terminal capacity.
- [x] Compact right labels: unknown activity `?`, separator only after a model,
  single spaces and completion fraction last.
- [x] Configurable minimum preview height, bounded by available terminal space.
  Optional delimiter dragging only if it fits the existing event architecture.

## Root indentation consistency follow-up

- [x] Apply hidden project-root indentation consistently to project groups,
  unclaimed panes, unread roots, notes and completed runs, retaining group fold
  controls and nested structure. Cover always and single-tree modes.
- [x] Name the setting `hide_root_indent` so `always` clearly means always hide;
  accept the old `root_indent` spelling without changing its meaning.

## Session identity and detail markers

- [x] Verify explicitly linked session identity and recover model identity from
  structured model-change records, without using conversational content for
  attribution or execution. Missing or ambiguous identity remains unknown.
- [x] Use configured fork status markers and bracket colours in detail headers
  and all related-bead sections, including current correlated activity when the
  referenced bead is available, with identical drawing/click geometry.

Ownership is non-exclusive: a coordinator or worker may own multiple beads and
must appear on each current explicit association. Reusing a task/session across
beads is not itself conflicting evidence. Native explicit bead/attempt mismatch
still requires attention. A known coordinator may be displayed as `model (coord)`
when the delegated worker model is unavailable; it must not be called the worker.

## Stable grouping, fold hints and persistent filters

- [x] Keep completed trees in their existing section while inspecting hidden work;
  do not promote a hidden tree merely because its row was selected.
- [x] Avoid preview ellipses caused solely by captured trailing blank padding.
- [x] Centre group disclosure arrows on tree verticals, including the project
  heading; show a collapsed bead arrow after its status without a new left column.
- [x] Keep nonblank active filters visible after leaving search and restore the
  exact saved query cursor when search is reopened. Whitespace alone is no filter.

## Fold-hint placement refinement

- [x] Keep collapsed arrows in the branch for beads with a horizontal connector.
  Only branchless beads use `[ ]▸ Title`, consuming an existing separator cell so
  titles stay aligned with expanded rows. Preserve ASCII and legacy layouts.

## Completed folds and pointer actions

- [x] Explicit fold choices override automatic expansion of preserved completed
  selections, consistently in rendering and row counts, including refreshes.
- [x] Double-click opens the clicked bead's details; Alt+click sets it as root.
  Keep Ctrl+click for parent-root navigation and Ctrl+Space as a keyboard fallback.

## Bead-first live agent links

- [x] Recover an omitted OmO session ID from Herdr's exact foreground process
  argv, with bounded lookups and strict pane/application/identity validation.
- [x] Join current native worker/direct/coordinator associations to matching live
  panes within the same project. Ownership is non-exclusive; preserve conflicts
  and distinguish a live coordinator from an executing delegated worker.
- [x] Show a compact live-agent indicator and role/state beside the bead's model;
  expose pane/session/provenance in details and preview/focus from the bead.
  Linked panes should no longer appear as unclaimed. Count a shared live pane once.
- [x] Cover missing/ambiguous/stale/conflicting evidence, cross-project IDs,
  multiple-bead ownership, UI state and end-to-end passive collection in tests.

## Independent assignment, execution and pane state

- [x] Derive active/inactive/unknown execution only from fresh current-attempt
  native evidence, independently of the displayed stored-status marker.
- [x] Preserve owner/coordinator links for inactive work. Use active, live, idle
  and unknown labels with explicit owner/coordinator roles as agreed.
- [x] Resolve switched OmO sessions from a bounded native runtime registry tied
  to the exact live PID, current process lifetime, project store, bound socket
  and verified session header. Never infer assignment from conversational text.
- [x] Expose assignment, live-agent and execution flags separately in snapshots
  and details; retain unknown/unassigned states where source records provide none.
- [x] Cover session switching, stale/ambiguous registry evidence, idle/working
  panes, hooked-running tasks, completed workers, and incomplete assignments.

## Worker evidence refinement

- [x] Investigate and integrate passive native worker-session status, without conversation content or agent workflow changes. Live-host authentication remains unverified where the advertised credential is unavailable.
- [x] Distinguish delegated worker and coordinator identities and states in compact rows and details.
- [x] Explain unknown execution and show worker completion separately from acceptance.
- [x] Show verified recent worker transitions and distinguish earlier attempts.
- [x] Investigate explicit bead-linked direct execution events without reading conversations.

OmO 5.1.69 documents activity-neutral `session_status` subscriptions. The
optional Linux adapter requests child status without content mirroring, verifies
host identity and correlates only current task/child links. Gaps and disconnected
hosts cannot provide stream liveness; fresh task evidence remains independent.
Live authentication on the inspected host remains unverified because the host's
advertised credential was absent. Never infer bead work from conversation.

The installed OmO 5.1.69 task and session interfaces expose worker/task
identity and session lineage, but the inspected native task schema does not
include a bead identity. A current explicit Beads attempt/dispatch receipt is
the link; a busy direct owner or a related session alone cannot establish
execution on a particular bead. Native DAG history can contain guidance and
prompts, so it must not be scanned as a substitute for that link.
