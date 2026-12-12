# Proposed upstream pull requests

This is an extraction plan for changes in this fork, not a claim that the patches
are ready to submit or that the maintainer has agreed to them. Each proposal must
stand on its own against upstream, with its own rationale, tests and CI evidence.
The fork can continue evolving while individual proposals are prepared.

## Optional checkout shell

The developer hook is an opt-in `.envrc.example`. It keeps local settings
without Nix and retains `nix develop` and the selected shell when Nix is
available. This does not change the Viewer's treatment of active hooks.
Extract independently of Viewer changes; run the contribution checks and
verify opt-in activation on both toolchains before proposing upstream.

## Viewer workspace controls

The follow-up keeps counted diagnostics and quiet-tree eligibility in the
Viewer's presentation, without changing the underlying snapshot. Click
selection and double-click rollback share the same row identity; keep the
real event-loop and deterministic timing tests when extracting. The
optional settings drawer is separable: it depends on the typed Viewer
config, the existing live reload path, and a format-preserving TOML writer.
Preserve unrelated config sections and sparse defaults, and check
compatibility with upstream shortcuts, config discovery and themes before
an upstream contribution.

The workspace-details observation toggle depends on the Observer's
`[[projects]].observe_omo` contract. It changes one existing project
entry after confirmation, without configuring a producer or changing
stored claim ownership. Retain the cancel/off/on PTY regression and agree
on the default before extracting either side independently.

Treat workspace focus, counted diagnostics and workspace details as
presentation over the acquired snapshot. Keep project-qualified identity,
leave global diagnostics at all-workspaces scope, and do not duplicate an
error already represented by a workspace header. Session-local hidden rows
and non-pane previews can be extracted separately. Retain focused launch
and widening, narrow and wide PTY interactions, and coverage for read errors.
Check upstream shortcuts and the shared contribution gate before extracting.
Carry the corresponding Viewer guide explanations for restored ancestry,
status-plus-title queries and workspace diagnostics with the features they
describe. These clarifications do not change runtime behavior.

## Startup recovery and honest source diagnostics

For the fork's installed Herdr launcher, keep a `bd` already on PATH and
use the local executable directory only when it contains an executable
`bd` and the inherited PATH has none. Preserve standalone arguments and the
opt-in changes socket. Any extraction should keep the
launcher behavior and its startup tests together.

The pane entry point preserves the Viewer's exit status after Enter or EOF.
Its default project focus does not require a plugin config directory.
Keep the entry point, installed wrapper, and shell fixtures together; leave
explicit arguments and standalone installs unchanged. The shared readiness
gate still applies to an upstream extraction.

Extract the passive diagnostics and Herdr executable selection independently:
report CLI startup, invalid session lists, Dolt connection failures and
missing login runtime directories without copying tool stderr into the view.
Keep working `agents.state` values and add a reason only for failed discovery.
The Dolt tracker failure is a new wire reason; review compatibility with
strict `--json` and `bdi watch` consumers before extracting it upstream.
Coverage belongs in the runner classifier, snapshot JSON and draining PTY
tests. Repeat the shared contribution checks on an upstream extraction.

Keep the source-build launcher and opt-in Herdr startup hook fork-side unless
upstream requests them. The hook depends on Herdr startup and pane APIs,
`jq`, and a Beads CLI that identifies a project-managed local Dolt server.
The optional setup command scopes its changes to the installed plugin and
does not rewrite the global BDI config. It does not change the default passive
launch. Verify any extraction in a
separate real Herdr session with a disposable stopped tracker, not with a
machine restart or the maintainer's live panes.

## Fork-only integration: guarded checks and opt-in recording

Ordinary check receipts can use compact JSON without changing the observation
schema or removing evidence. Keep this with the fork's writer and distribution
allowlist; do not extract it as an exemption from prerequisite protection.
Retain the regression that a dependent check cannot launch without the archive
required for its accepted prerequisite receipt.

The work test proxy must retain executable mode when fixtures invoke it through
a symlink; its source bytes and production defaults are unchanged. This repair
depends only on the existing optional work test helper and can be extracted
with that helper, independently of coordinator or writer changes. A disposable
invented-store check reproduced EACCES before the mode repair and passed the
same exact show invocation afterward, with unchanged store and source bytes.
This is local fixture evidence. Full contribution CI and upstream scope review
remain required before merge; no live runtime qualification is implied.

Keep the optional [writer](docs/work-integration.md), project policy and
OmO work adapter independent from the passive viewer. A sealed archive
protects the archived copies; it does not freeze the checkout. Qualify
the specific consumer fixture and cleanup separately. Any proposal for
this work needs the operator-pinned distribution, real CLI/OmO tests,
and compatibility with existing work records. Keep the capture scheduler
fork-side; reports consume observations, not a reconstructed activity log.
No upstream submission is implied by publishing these sources in the fork.

Reviewed on 2026-11-14 against upstream
`6cebfddd045ee6468ed06b6deb77b4748d536a3d` and fork
`a4098292bd9b61e9557b1b5f89400c4fc30e1f7a` (0.42.2). Upstream's current head matched
that upstream commit when checked. Recheck upstream history, issues, PRs and these
instructions before starting an extraction; this document will become dated.

The completed tree/search follow-up is included as 0.43.0 notes and proposals
11–13 below; it does not constitute a fresh upstream-head review.

The source pointers below refer to this fork. They are starting points, not
cherry-pick instructions. Our large initial implementation and later corrections
combine unrelated features, changed defaults and test-fixture adaptations.

## Contribution requirements and shared readiness gate

Read the current upstream versions of
[CONTRIBUTING.md](https://github.com/CodeForBreakfast/beady-eye/blob/main/CONTRIBUTING.md),
[CLAUDE.md](https://github.com/CodeForBreakfast/beady-eye/blob/main/CLAUDE.md) and
[docs/design.md](https://github.com/CodeForBreakfast/beady-eye/blob/main/docs/design.md)
in the clean upstream worktree. The fork-specific overrides at the top of our
design/configuration docs are not upstream policy. This fork consolidates its
working notes in [CONTRIBUTING.md](CONTRIBUTING.md); that does not change which
upstream instructions an extraction must follow.

Apply the following to **every** proposal:

1. **Start with an issue.** CONTRIBUTING's reporting/proposal section asks for a
   [GitHub issue](https://github.com/CodeForBreakfast/beady-eye/issues). Search
   existing issues and PRs first, then describe the concrete problem and proposed
   scope. Security reports follow SECURITY.md instead of public issues. These
   notes are local preparation, not instructions to automatically publish issues.
2. **Keep the design discussion distinct from a rule.** Seeking agreement before
Direct OmO Beads guard v1 is a fork-only explicit launch entry. Any extraction
depends on the existing OmO work adapter, Beads policy and pinned local
distribution; it does not change unflagged launches or the coordinator's
native execution qualifier. See the adapter contract and its callback and
credential-free native startup fixtures. Consumer approval/readiness wiring
and native Task execution qualification remain separate; upstream extraction
and the shared contribution gate have not been completed.

   substantial UI or model changes is this plan's recommendation. The contribution
   guide requests an issue; it does not promise acceptance or explicitly require
   approval for every implementation detail. Record the maintainer's actual
   response and agreed boundaries rather than inferring consent.
3. **Preserve the project's boundaries.** CONTRIBUTING and CLAUDE require workflow
   independence, project-qualified bead identity and visible degradation. Use
   `(project, id)`, retain evidence of failed/unreachable sources and missing
   relations, and keep metadata semantics out of generic model code. Do not add
   tracker writes, agent reporting duties or orchestration merely to draw a view.
### Guarded writer notification (fork-side)

An opt-in, exact checkout binding lets the guarded writer send the existing
bare project change hint after a committed mutation, including metadata-only
updates made by a nested worker. This depends on the optional work policy and
writer, the native adapter in each writing host, and the existing watcher
socket. The hint is separate from the archive and does not confer permission
or stand down polling. An absent, refused or invalid socket does not change
the write result. No upstream defaults or wire format change.

Focused tests cover the canonical binding, nested writes, and failure to
deliver a hint. A disposable Beads/Watcher smoke test qualified writes with
fallback polling disabled. In the held native repeat, all 27 scoped journal
events matched their source post-images and both actual details panels showed
review readiness and closure. Brief native activity can still precede delivery
of the dispatch-bearing tracker row; this is not a live-activity guarantee.
The broader work suites were not clean: installed `bd init` failed before
hint use in the nested-store case, and a broad adapter run timed out. Nix
checks were unavailable. Independent review and the shared readiness gate
remain required before any extraction.

### OmO asynchronous session startup (fork-side)

Await the host's full session branch before restoring the existing guard
marker. This accepts both the synchronous and Promise-returning host APIs.
A newer session or shutdown invalidates a pending startup read. The fix
depends only on the optional work adapter; it changes no viewer defaults,
work records, or host settings contract.

The dispatch regressions cover a persisted guard after permission revocation
and a session replaced while its branch is still loading. Credential-free
native startup verified the fixed adapter on an async host and a legacy
synchronous host. Each local replacement pin differed from its predecessor
only in the adapter session module. The real-tracker replacement fixture now
uses Linux tmpfs by default when available: Dolt schema initialization was
timing out while flushing to disk. The existing timeouts and stale-write,
callback, and acceptance assertions are unchanged. Both platform-default
selection and an explicit temporary-directory override passed against real
embedded Dolt. The serial adapter suite passed 98 tests with one
environment-gated archive test skipped; the parallel run passed the
replacement case but failed a separate scheduler assertion. Nix checks and
upstream extraction have not run.

### Read-only ordinary seal preflight (fork-side)

The explicit alternate request `{id,type:"pre-prepare-proposal"}` now observes
exact eligible open/unassigned ordinary work without creating an attempt or
approval. It shares the existing observation permission, canonical store route,
strict read-only commands and production closure resolver. Bindings distinguish
proposal and active attempt, hash the full observed target revision, and include
store identities, dependency revisions, generations and effective proof objects.
Ambiguous or mismatched exact reads refuse. Proposal scope or effective proof
changes invalidate prior bindings; neither binding is an execution capability.
Existing `{id,attempt}` callers retain their active ownership requirement; the
additional binding type and revision fields deliberately change observation
digests. No stored proof migration or upstream default change is needed.

The expanded invented CLI/registered suite passes all 58 tests, including 28
new proposal cases. Seventeen existing isolated guard, identifier, fixture policy
and simulated adapter tests, 12 CLI/policy cases and the default WSL refusal pass.
Two native CLI/policy cases time out during disposable installed `bd init`, before
writer execution. The strict closure suite initially refused during a concurrent
temporary-fixture run and passes when run alone; ancestry checks remain unchanged.
Cargo formatting, 2,660 library tests (one existing ignored) and all-target Clippy
pass offline. Nix is unavailable. Suites that launch checks were not run in this
proposal pass. Extraction retains the dependencies below; independent review,
contained real read qualification, native-store checks and the shared contribution
gate remain required before merge. No live connector call or installation ran.

Add observation-level `seal-preflight {id,attempt}` to the existing writer CLI
and registered tool, reusing production prerequisite/generation/archive resolution
without changing check admission. The projection includes canonical expected
objects, role-specific authority, original/generation links, archive mappings,
file/ancestor identities and an exact attempt/store digest. It refuses incomplete
coverage without returning partial objects; unknown runner closure and mapping
stay unavailable and `sealReady` remains false. Descriptions and contents are
excluded. Extraction depends on ordinary revalidation, existing policy/store
binding and the optional registered adapter, and preserves old proof records,
default WSL refusal, privilege boundaries and upstream defaults.

Thirty invented tests exercise the actual CLI and registered surface; 20 existing
ordinary resolver tests, ten fixture policy tests, three guard/refusal tests and
12 simulated adapter authorization/dispatch tests pass. One existing policy test
times out in installed `bd init` on a disposable store before writer execution;
this is not a native-store qualification. Cargo formatting, 2,660 library tests
(one existing ignored) and all-target Clippy pass offline. Nix is unavailable.
Independent review, approved real read scope, native-store verification and the
shared contribution gate remain merge-readiness work. No upstream submission or
installed distribution change is implied.

### Ordinary retirement (fork-side)

The guarded writer can cancel or supersede ordinary unverified work using
normal Beads closure and an exact stopped-owner reservation. Supersession is
presentation metadata, not a new backend status or accepted proof. Keep
dependency checks, recovery history and refusal tests with the writer if
extracting this feature. Extract the Viewer filter independently only with
the documented metadata contract; no upstream schema change is needed.

### Ordinary accepted-proof revalidation (fork-side)

The public management CLI can append a durable ordinary proof generation from a
separately prepared, checked and accepted exact-contract item. It records the
actual checking actor and requires a distinct actual reviewer, preserves the
original closed proof, and binds dependent preparation to the generation receipt.
Extraction depends on existing policy binding, source fingerprints, guarded Beads
transitions and check receipts. Older writers retain their original stale-proof
refusal. Fixture, governed and specialized proof routes keep their gates. Twenty
isolated regressions cover success, replay, exact scope/contract, authority,
prerequisites, publication races, interrupted publication and durable readback;
26 existing isolated guard/governance/policy tests and the focused capability test
also pass. Cargo formatting, 2,660 library tests and clippy pass (one existing
ignored test). Three native CLI/server-policy cases time out in disposable
`bd init` before writer execution; a standalone initialization also timed out.
Nix is unavailable. Real publication and native worker admission remain unqualified
in this session. This stays fork-side until independent review, native-store
checks and the shared contribution gate are complete; no upstream action is
implied.

### Opt-in coordinator (fork-side)

The WSL refusal regression first confirms two independent managed leaves are
ready using the real `bdi coord plan` CLI on an invented tracker transport,
then invokes the registered coordinator with two single-worker slots. It checks
that refusal leaves both records unchanged and creates no scheduler or admission
state. The injected parallel-capacity control also passes; neither test launches
a native OmO worker. This test-only change depends on the optional coordinator
and the CLI fixture harness, with no runtime, format or default changes. A
qualified native execution boundary and production stopped-owner acknowledgement
remain prerequisites for a positive native scheduling proof.

Export preview ancestry now follows supported Beads 1.3.4 `blocks` propagation
through nonterminal ownership ancestors, retaining full graph and project/full-ID
scope. Additive export-only `inherited_readiness` identifies the ancestor and
blocker, or distinguishes missing/unsupported ancestry and ownership cycles.
Uncertain leaves are not graph-ready. Direct historical proof blockers and native
`bd ready` admission retain their contracts; this is partial semantic parity,
not an official-ready replacement. No tracker migration, cache repair, writer,
or execution guard changes are required. Extraction depends on the existing
coordinator graph/export parser, not the optional writer. Existing native node
serialization is unchanged; old export previews omit the optional field, and
fresh export preview digests include the new evidence. Invented graph and CLI
regressions cover ancestor chains, closed/pinned cutoffs and targets, related
edges, missing/unsupported ancestry, cycles, whole-graph retention and activation
refusal. All nine graph unit tests and 29 coordinator CLI tests pass, along with
Cargo formatting and all-target Clippy with warnings denied. Nix is unavailable;
the full repository runtime suite was not run. Independent review and the shared
contribution gate remain required for upstream extraction.

Official export compatibility keeps tag validation separate from direct Bead
JSON decoding so RawValue proof metadata survives tagged issue records. The
existing typed public Route projection accepts additional worktree/role/sync
context fields without retaining unknown data or weakening known project,
store, identity and endpoint checks. Small invented CLI fixtures cover object
and once-encoded proofs, original-byte digests, offline/native agreement,
strict tags/memories, route drift and private unknown fields; existing inspection
activation and governed-writer refusals remain required. Extraction depends on
the coordinator export/graph parser and its historical proof decoder. Untagged
inputs, memory handling and activation authority retain their contracts. Local
validation passes the full Cargo suite (2,930 passed, three existing ignored;
28 coordinator tests), formatting and both Clippy surfaces. Nix, independent
review and the shared contribution gate remain upstream merge-readiness work.

The explicit `coord plan --read-export` route uses official Beads 1.3.4 readonly
exports for fresh server or embedded inspection, separate from local embedded
activation. It binds matching context and export samples to canonical project,
route, time and full export byte digest. Server context requires a trimmed
nonblank host and explicit nonzero port before config/export; embedded context
retains optional server fields. Invented regressions cover missing, null, blank
and zero server fields with only the initial context call and zero stdout, plus
valid server/embedded controls. The adapter refuses configured creator exclusions
or indeterminate effective configuration, preserves all issue inventory edges
and offers compact JSON. Official tagged memories are validated as non-graph
data and discarded without exposing their contents; their bytes remain covered
by the digest. The previously claimed empty-flag bypass was disproven. No
credentials parser, command template, writer or activation backend is added. Extraction depends on the
coordinator plan/graph and bounded process runner; existing offline/native input
serialization and default behavior remain compatible. Invented CLI cases
cover effective-config exclusions/uncertainty, tagged-memory validation and
privacy, completeness, no dispatch or governed start, stale/changed capture,
project/context mismatch, malformed/duplicate/failed exports and conflicting
inputs. The original staging run qualified native embedded planning; subsequent
independent server review rejected creator filtering and memory parsing. The
earlier corrected private build passed 23 coordinator tests (10 export cases)
and 2,660 library tests with one existing ignored test. The route-binding rebuild
passes all 25 coordinator tests (12 export cases), formatting and all-target
Clippy; 12 independent offline CLI probes also pass. A fresh private fixture copy
reruns the genuine server checks with that rebuilt binary; Nix remains unavailable.
A genuine private Dolt server preserves all 26 issues/wisps, 17 issue types,
10 statuses, four dependency triples and one tagged memory's byte binding.
Configured creator exclusion refuses; exact rows across all 32 returned
tables/views remain unchanged around capture and activation refusals. The
retained correction report records setup failures, exact outcomes and limits.
Private loopback tests do not qualify deployment authentication. Independent
review, deployment authentication and concurrent transactional snapshot
qualification remain merge-readiness work; equal samples establish observation
consistency, not a transaction or live
guard/admission proof. Nix and the shared contribution gate remain required
before any upstream extraction. This is fork-side and changes no viewer default.

The explicit Android source-validation profile extends the existing supervisor
and dedicated operator entry without a tracker writer or a project path grant.
It preserves marker/Python defaults and their bounded writer evidence contract.
Exact operator scope, independent source/Git copies, protected inputs, installed
assets and separate private offline build/reviewer runtimes are mandatory. Source
patches/manifests, normal worker exit and distinct build child receipts remain
separate from source integration, device acceptance and tracker closure. Focused
Python and Node regressions cover authorization, unsupported commands, aliases,
protected scope, setup failure retention and consumed admissions. Extraction
depends on the dedicated supervisor and its unchanged guarded runtime/profile;
normal exit and Android compile/package evidence do not qualify native queues,
forced-stop/crash recovery, inference egress isolation or device behavior. This
remains fork-side; any upstream proposal needs independent platform qualification,
the shared contribution gate and explicit submission authorization. Five Android
boundary tests, eight prior Python regressions and 25 focused Node tests pass;
2,660 library tests pass with one existing ignored, and Cargo formatting/clippy
pass. Invented and separately authorized private-source Android compile/package
results are retained only in local evidence. Nix is unavailable. Device/runtime
acceptance, source integration and tracker closure remain separate readiness work.

The dedicated supervisor also supports an invented source-work contract, building
on the existing dedicated writer/scheduler path rather than a second launcher.
It requires independent canonical/staged Git repositories, exact existing staged
files, protected/dependency refusal targets and the bounded Python unittest
command. Canonical source/tracker remain read-only; process proof binds the patch
allowlist and separate reviewer test. Marker mode and native guard defaults stay
compatible. Extraction depends on the dedicated process/writer evidence contract;
source scope, alias/remotes refusal, mount and writer-path regressions accompany
it. Eight Python and 27 focused Node cases pass; one real invented source edit
passed three unittest cases and independent review, followed by public writer
acceptance and tracker readback. The writer pins 23 process/source entries under
its expanded 32-file dedicated-evidence bound, including protected files/tests.
Actual project ownership, mandatory extension qualification, network controls,
forced-stop recovery and the shared contribution gate remain separate readiness
work. No upstream contribution or actual-project integration is authorized.

The separate `tools/qualify-omo-process.py` is an operator-run qualification
supervisor for explicitly orchestrated fresh dummy work. It stages a dedicated
OmO print process inside bubblewrap, retains an exclusive durable admission and
attempt identity, and releases its own project slot only after process exit
and namespace lifetime EOF. A private unchanged profile preserves configured
packages; only the fresh assigned directory and private runtime state are
writable, with a read-only invented project view. Actual file and shell tools
have a retained one-leaf native qualification, independently reviewed apart
from the model report. The focused regression covers exclusion and ambiguous
exit freezing. This depends on Linux user/PID/mount namespaces, bubblewrap,
Python and operator-provisioned runtime/profile dependencies; it adds no default
or installed service. The scheduler now exports a separate operator-only dedicated
path through `tools/qualify-dedicated-tracker.mjs`: explicit private delegation
policy, exact fresh leaf, writer preparation before launch, per-run consumed
journals, original receipt reconciliation and independent coordinator acceptance.
The writer's functional `processEvidence` check pins original evidence files and
the dedicated dispatch receipt through acceptance. Existing native and ordinary
checks retain their contracts; no native ownership provider or legacy authority
is added. One real invented leaf reached durable Beads closure. The failed
pre-model process and its explicit stopped-owner recovery remain separately
retained; no attempt was replayed. Focused coverage passes 23 Node tests and two
Python tests, including stale evidence/dispatch refusal and tracker-HOME/profile
separation. Host network access remains shared for model inference, forced
stopping/crash recovery is unqualified, mandatory extension activation is not
independently instrumented, and the original WSL native Task refusal remains.
Before any extraction, qualify those missing contracts and complete the shared
contribution gate, including Nix (unavailable locally). No existing native agent
inventory or upstream submission is implied.

The separate native admission bridge is also fork-side. Its explicit
`adapters/omo-work/coordinator.mjs` entry depends on the existing work policy,
session binding, dispatch guard and writer receipt contract, plus the host's
supported nested-tool API. It consumes one same-preparing-session ordinary
dummy attempt and persists one exclusive project intent and compact receipt.
Uncertain ACKs freeze without another dispatch; exact original receipts can
reconcile after reload. Existing adapter, viewer and CLI defaults remain
unchanged. The local distribution includes the optional entry without
activating it. Invented injected-runtime tests cover durable replay,
concurrency, receipt identity, cancellation/deadlines, policy/ownership and
unsupported guards. Local WSL production qualification refuses before launch;
no live native implementation result is claimed. Extraction still requires a
qualified native host/schema trial, scheduler/resource and stopped-owner
contracts if scope grows, and the shared contribution gate on an independently
reviewed revision. No upstream submission is authorized.

The bounded scheduler slice stays in that same optional extension. It depends
on the existing CLI collector (schema 3 governance/related projection), public
writer, grouped dispatch markers and per-assignment bridge journals; there is no
new orchestration service. Governed preparations persist their scope so native
dispatch, checks and acceptance recheck moved ownership and newly unfinished
descendants; a caller cannot omit or replace that prepared scope. Existing
ungoverned attempts and scalar admission retain their contracts. Configurable
capacity, canonical assigned paths, explicit shared resources, group/single
selection and same-activation discovery are tested using the actual dummy CLI
with injected native execution. Exact per-bead preparation/checks and separate
acceptance remain mandatory. Crash locks and uncertain preparation, admission,
checks or stops freeze without automatic replay/release. No production native
stopped-owner provider exists yet, so positive release is injected-runtime
qualification only. Before extraction, qualify a supported native execution
boundary, real task schema/child guard loading and stopped-owner acknowledgements,
then run the retained native dummy gate and shared contribution checks. WSL
refusal and all viewer/adapter defaults remain unchanged. Fixture overhead
counts are measurements of this integration, not model token savings.

Stopped-owner settlement now reuses that scheduler's durable capacity and path/
resource reservations with a bounded trusted-hook protocol. Extraction depends
on admission identities, guarded worker receipts or authoritative adoption and
scheduler journals. It binds exact admission, runtime generation/worker/task,
call/result and every member attempt; final durable admission fencing and
stopped descendants are required before release. Defaults still supply no
provider. Legacy injected stopped proofs lacking this binding refuse inspection
rather than silently migrating; ordinary dispatch/writer formats are unchanged.
Invented regressions cover identity conflicts, queued/unknown states, missing
capability, stale/replayed responses, timeout, reservation retention and reload,
with actual coordinator entry refusal distinguished from injected transport.
Native stopping, an explicitly enabled fixed offline job adapter with OS
isolation, independent review, Nix and the shared contribution gate remain
merge-readiness work. No native guard exception or upstream action is implied.

Authoritative ownership reconciliation remains part of that fork-only scope.
It depends on trusted admission metadata through the existing guard/writer,
durable run/assignment identities and a host-supplied complete runtime inventory
contract. `singleAuthority` defaults false; ordinary scalar dispatch and prior
journals keep their contracts. Exact queued/starting/active/stopping adoption,
causal absence fencing, fresh recovery/reselection and conservative legacy
in-progress reclaim have invented deterministic coverage, alongside guard,
writer and scheduler regressions. The new inventory module is in the local
payload. Extraction requires an immutable native queue admission metadata API,
complete ordered inventory or durable final receipts, and qualification of a
whole-runtime execution boundary and stop/quarantine behavior. Authenticated
session listings and mutable session context alone do not meet that contract.
No production provider, installed boundary, live implementation proof or upstream
submission is claimed. The shared contribution gate still applies.

Keep `bdi coord` out of viewer extractions. The independently callable
inspection loop lives under `src/cli/coord/` and uses Linux run reservation,
project-local embedded Beads 1.3.4 or offline JSONL for planning, and the
native OmO print CLI for the tool-free worker. It does not need Herdr or
modify the work writer. Existing viewer and enforcer interfaces stay
unchanged. See the [architecture and staged tests](docs/archive/docs/coordinator-architecture.md)
and the invented `tests/coordinator.rs` CLI cases.

Any upstream proposal needs agreement on a separate, workflow-specific
command, a portability decision for other trackers/platforms/runtimes, and
the shared readiness gate below on the extracted revision. Guarded native
admission, live notification and QA/acceptance automation are separate
follow-ups, not capabilities of this bounded inspection route.

The fork's invented CLI cases distinguish ordinary closure and successful
process exit from a matching acceptance record, exercise stale preferences,
and confirm strict-mode refusal before dispatch. The stable Rust test,
formatting and Clippy gates pass locally. Nix was unavailable; no upstream
CI or extracted-revision verification is claimed.
One real OmO print worker exited successfully with a native terminal event and
no tool calls on a private disconnected clone with an independently initialized
tracker and invented issue. The source tracker refused the read-only export,
so that run did not verify the current source graph.

The next coordinator increment adds preview-only full-tracker inventory,
compatibility for a single JSON encoding of historical work records, and an
explicit per-bead allow-list for bounded orchestration. Its independent
read-only inventory check compares issue IDs and dependency triples against
source rows on an isolated copy. Synthetic CLI checks cover fan-in and fresh
admission, no duplicate dispatch, stop, and timeout without running work on
the copied project. The tool-free route remains separate from guarded work.

Governed reconciliation is a separate opt-in surface. It layers one bounded
ownership scope and operator-bound principals over the existing work writer.
It reuses the passive OmO readers for a narrower, positively matched terminal
case, never the viewer's labels or inferred inactivity. Any extraction would
need the writer's policy and scope checks, the shared readiness gate below,
and a real-runtime release qualification trial. The current integration
uses the public CLI and project writer with an independent embedded tracker,
invented principals and synthetic activity records, not a live host or user
tracker. Existing caller behavior is preserved when no governed scope is
supplied. Before extraction, rerun the protected writer fixtures on native
Linux; their WSL refusals are intentional and also occur on the unchanged
writer.

The descendant acceptance correction depends on the governed scope writer and
coordinator graph projection. It checks every current ownership descendant,
requires ordinary accepted proof instead of administrative closure, and verifies
fresh evidence at writer boundaries. Existing ungoverned callers retain their
contract. Invented scope and writer cases cover traversal bounds, changed
ownership, missing acceptance, changed receipts and changed sources; the CLI
fixture adds administrative closure and unfinished grandchildren. A separate CLI regression exercises a definite failed check, worker resubmission
and parent acceptance without repeating preparation across command restarts;
an unconfirmed writer call still freezes the submission. Native task admission
and restart qualification remain independent merge-readiness work.

The next gate correction also depends on that writer. Gate prerequisites use
bound closed tracker facts, including their target, metadata and closure time,
while ordinary prerequisites keep their accepted evidence requirement. This
adds no grant and changes no viewer default or existing ordinary proof format.
Invented writer regressions cover open/closed gates and changes before dispatch;
a CLI regression covers expired deferral with unaccepted prerequisites even
when a tracker ready response suggests admission. Failure artifacts and command
timings are retained for the real tracker fixtures. A successful fixture with
synthetic native records does not qualify native scheduling, stop/resume or
admission replay. Those remain extraction and merge-readiness dependencies;
Nix and a separately provisioned sealed archive still require their own checks.
The existing tracker proxy must retain executable mode for symlinked race tests
to reach the backend; its content and transition assertions stay unchanged.
The fork now defaults to sealed external evidence archives for executable
checks; WSL refusal is an explicit isolation mode. Extract policy parsing,
the complete Beads inventory and live-consumer calculation, and the sealed
archive verifier together. The verifier protects digest-pinned archive
copies, not the checkout or a native worker. Preserve the separate
retained-evidence, trusted-fixture, and explicit isolation contracts. The
WSL tests exercise shared and last-consumer transitions and a check using
a real administrator-provisioned seal. A deployment still needs to provision
its own archive and independently qualify any native execution backend.

For an extraction, carry the operator-facing blocker diagnosis alongside the
guard. Report the exact policy, live evidence, or tracker prerequisite that
prevented execution, not a generic WSL failure. Test that a closed last
consumer releases the requirement and that shared live evidence, unavailable
archives, and stale prerequisite proofs still refuse the appropriate
operation. Keep the fork's agent delegation rules in `AGENTS.md`, not in the
portable writer.

4. **Use upstream terminology and layers.** Reuse Beads/Herdr concepts. If a new
   term is necessary, add it to the terminology table in design.md as coined.
   Keep collection, orchestration/cache, model, rendering and terminal-loop work
   in their existing layers. Follow the working notes' conventions for user-facing
   wording and palette selection.
5. **Invent all examples.** CONTRIBUTING's Tests section forbids real captures,
   including seemingly harmless IDs, paths, sessions, hosts and descriptions.
   Extend the existing invented fixture vocabulary. Never copy private project
   logs, native task files, pane captures or local configuration into a PR, issue
   reproducer or documentation example.
6. **Extract onto fresh upstream.** Reproduce the problem first where applicable.
   Implement only the proposal and any explicitly declared prerequisite. Preserve
   upstream defaults unless a default change was agreed. Exclude fork branding,
### Retain received Beads journal updates in Viewer details

Extract the watched-client event projection, bounded retention, and selected
bead detail together. The existing watcher socket protocol is sufficient;
this requires an enabled journal and matching project route, but no OmO
adapter, extra tracker reads, or change to the latest snapshot. Keep
coalesced tracker post-images distinct from current state and native worker
evidence. Qualify disconnect, duplicate, and loss behavior without relying on
continuous history before subscription.

Fork verification covered a two-update watcher/PTY regression, both Viewer
integration suites, and an installed Viewer driven against real disposable
Beads. Before upstream submission, reproduce the loss in a fresh upstream
worktree, extract only the generic tracker view behavior with upstream
defaults intact, and run the shared contribution checks below.

   repository URLs, version bumps, source-build plugin packaging, local deployment
   configuration and unrelated formatter/lint churn. Follow upstream's release
   procedure rather than copying the fork's version numbers.
7. **Use the existing test machinery.** CLAUDE's testing notes require the draining
   PTY driver in `tests/terminal/driver.rs`; never read its master independently or
   stop draining while waiting. For window absence, use `window_over(...).is_none()`;
   absence of a former title does not prove the window closed. Put non-process,
   non-environment-mutating integration cases in `tests/never_start_bdi/`; each new
   top-level integration file adds a binary/link. Use the bounded keyboard-walk
   helper in `src/view/walk.rs` where relevant, and satisfy the source scans in
   flake.nix. Do not weaken tests or change production defaults under `cfg(test)`.
8. **Validate the extracted tree, not this fork's aggregate.** Enter `nix develop`,
   run focused checks while working, then commit the intended files and leave a
   clean worktree before running `check-before-push`. The guide explains that its
   dirty-tree refusal prevents checking a different source from the intended
   change. The full flake covers build/tests, both relevant Clippy surfaces,
   formatting, package verification, plugin workspaces and repository scans.
   Add any new CI check to the flake's `checks` output. Use
   `mutation-test-this-change` when useful for a subtle behavioral change or
   requested by review; its availability is not a blanket requirement to run it
   on every documentation or styling change.
9. **Prepare the upstream PR correctly.** Changes reach main through a PR and a
   squash merge. Validate the title with `conventional-subject '<title>'`: allowed
   type and scope, imperative description, no final full stop, maximum 72
   characters. The examples below use permitted scopes and are tentative titles,
   not reservations. Explain the problem, resulting behavior and relevant
   validation in the body; the squash retains that body too.
10. **Require an actual CI verdict.** CLAUDE points to `read-ci-verdict [<commit>]`.
    Run it for the submitted commit and inspect any failures. An empty list of
    GitHub checks is not success. Local Cargo checks or extracted shell scans are
    useful evidence but are not equivalent to the full Nix checks or PR-title job.
    Update or rerun checks after code changes as appropriate.

A proposal is merge-ready only after its independent behavior and compatibility
are demonstrated, required checks have passed for its actual submitted revision,
and upstream review requirements are met. None is certified merge-ready by this
planning document. The fork's existing test totals and
[validation report](docs/validation-passive-activity.md) provide extraction leads,
not transferable upstream approval. Nix/macOS gaps recorded there must not be
silently promoted into upstream coverage claims.

## 1. Preserve selection when a focused snapshot changes paths

**Priority:** first candidate to investigate; potentially a small independent fix.

**Tentative title:**
`fix(view): retain selection when a focused snapshot changes paths`

**Problem and scope:** A focused collection can rebuild a selected bead as a tree
root rather than beneath its previous root. Preserve the selected bead's identity
when its old rendered path is no longer present. Do not bundle new views, status
markers, root-up navigation or changes to collection policy.

**Starting points:** `Forest::refresh` and `rerooted` in
`src/view/forest/mod.rs`; the focused-partial-snapshot case in
`tests/never_start_bdi/hierarchy.rs`.

**To become independent and merge-ready:**

- Reproduce this exact loss of selection against untouched upstream using its
  existing focus action and collection behavior. A fork-only failure is not an
  upstream bug; withdraw or reclassify the proposal if it does not reproduce.
- Reduce the fixture to the original graph representation. The reproducer must
  not need the ownership projection, OmO fields, the parent-root pending-selection
  field or this fork's changed defaults.
- Keep an existing rendered copy when its path is still valid. Only resolve by
  project-qualified identity when that path changes; retain the existing fallback
  to a surviving ancestor when the bead actually disappears.
- Test partial focused collections, reparenting, duplicate graph references,
  tracker refusal/recovery, same IDs in different projects and genuine deletion.
- Demonstrate the regression fails before the fix and passes after it, then
  complete the shared readiness gate.

**Boundary:** Do not automatically include the details-resize change. That was
needed alongside our new viewport-fitting behavior and may repair a fork-induced
regression. It needs a separate upstream reproducer before being called a bug fix.

## 2. Indicate hidden rows above and below the viewport

**Priority:** strong standalone UI proposal; moderate shared-code maintenance value.

**Tentative title:**
`feat(view): show hidden rows above and below the viewport`

**Problem and scope:** Make off-screen tree content discoverable using top/bottom
indicators. Indicator allocation, visible content capacity, selection reveal,
scroll limits and inverse click mapping form one change; extracting only the
painted `...` rows would be incomplete.

**Starting points:** `src/view/draw/bands.rs`, the forest drawing loop in
`src/view/draw/mod.rs`, viewport methods in `src/view/forest/mod.rs` and tests in
`src/view/forest/tests/viewport.rs`.

**To become independent and merge-ready:**

- Discuss whether indicators are always shown, optional or styled differently.
  Avoid reserving the fork's selected-status row as an undeclared prerequisite.
- Port the geometry to upstream's existing graph, tail and key-bar layout.
- Test beginning, middle and end; one or both indicators; first/last selection;
  keyboard motion, wheel scrolling, resizing and pointer selection. Indicators
  must never identify a bead or obscure the selected row.
- Define tiny-height and tiny-width behavior. The fork omits indicators below
  three tree rows and clips the literal text at very small widths.
- Test details-window resize/return behavior with the extracted fitting changes.
  Include any necessary preservation fix here, without mislabelling its origin.
- Keep lazy counting and materialized rows consistent; use invented graph diamonds
  and cycles, not only flat lists. Complete the shared readiness gate.

**Maintenance benefit:** This can remove recurring fork edits to shared viewport,
selection and click geometry, rather than merely removing a cosmetic diff.

**Fork follow-up (2026-11-14):** Added `sticky_headers = "active" | "all" | "off"`.
Active pins the current project; all pins hidden project headings at both ends.
A shared bounded viewport plan drives painting and pointer mapping without
materializing hidden lazy subtrees. Selection reveal and scroll limits account
for pinned headings. The selected-status legend now shares the bottom overflow
row above the preview. For extraction, keep sticky headers optional, resolve
header/dots collisions at narrow widths, and either omit the legend or explicitly
stack proposal 5. Cover multi-project transitions, tiny heights, last-row reveal,
mouse inverses and both modes. The fork's `compact_controls` tests exercise these
cases; rebase them onto upstream's original layout rather than its fork defaults.


**0.44.0 follow-up to proposal 2:** Hidden-tree inspection no longer promotes a
completed tree into the main section on refresh. Extract the selection-pin fix
independently, reproduce repeated refreshes first, and preserve explicit rooting
and selected-completion retention. Include the invented hidden-root regression.

## 3. Configurable indentation and ASCII connectors

**Priority:** strong general-purpose presentation proposal; a useful renderer base.

**Tentative title:**
`feat(view): configure indentation and ASCII tree connectors`

**Problem and scope:** Accommodate narrower panes and terminals/fonts that cannot
render the existing connector vocabulary reliably. Keep upstream's current
Unicode appearance and indentation as the default.

**Starting points:** `src/view/lines.rs`, `src/view/row.rs`,
`src/view/forest/layout.rs`, `src/view/forest/ready.rs` and config parsing/tests.

**To become independent and merge-ready:**

- Agree on configuration names, valid ranges and whether spacing means connector
  width or total depth increment. Do not copy our latest meaning without review:
  compact bracket rows add a centre-alignment cell at each nested level.
- Separate adjustable connectors from the three-character marker choice. A
  single-glyph upstream row must not inherit bracket-specific alignment offsets.
- Apply the policy consistently to roots, folded/open branches, ready-list
  expansions, foreign dependencies, missing-dependency notes and grouped runs.
- Preserve branch connectors when fitting fold arrows at small indentation values;
  explicitly define when an arrow must be omitted rather than dropping the branch.
- Test widths/alignment across several depths, open/closed folds and both connector
  sets. Keep upstream's original default snapshots valid.
- Specify the ASCII option's limits honestly: tree connectors/markers are not the
  same as an entirely ASCII TUI, which also has borders and other symbols.
- Complete the shared readiness gate and document the configuration upstream.

**Fork follow-up (2026-11-14):** `root_indent = "never" | "single-tree" | "always"`
can suppress the project-to-bead step while retaining nested marker-centre
alignment. Never is the fork default. Single-tree counts displayed project
headings, not configured-but-absent projects. Extract this independently of
ownership, activity and search; test zero/one/multiple projects, focused roots,
Unicode/ASCII, ready/dependency rows and changing visibility on refresh. Preserve
canonical paths and clickable row identity when cropping prefixes.


**Root-group correction (0.43.1):** Root indentation suppression now uses the same
presentation prefix for bead rows, project groups, unclaimed panes, notes, unread
roots and completed runs. Project group fold controls are preserved; global
sections keep their independent hierarchy. The canonical config key is
`hide_root_indent`, with `root_indent` retained as an alias without reversing
old values. For proposal 3, extract the shared prefix rule and config migration
together; test always/single-tree/never across project counts, ASCII/Unicode,
connector widths and expanded/collapsed groups, including global-group children.
Keep model paths, source snapshots and click row geometry unchanged.

**0.44.0 follow-up to proposal 3:** Compact group/project disclosures move onto
the vertical column. As refined in 0.44.1, nested collapsed beads retain their
branch arrows; only branchless beads put an arrow directly after the status,
using an existing separator cell so title and link geometry remain unchanged. Keep this separate from indentation
configuration if upstream prefers its existing elbows. Preserve default geometry
upstream and test ASCII, hidden roots, expanded/collapsed alignment and click rows.

## 4. Preserve useful titles in narrow tree panes

**Priority:** strong practical benefit; likely more extraction work than its name suggests.

**Tentative title:** `feat(view): preserve titles in narrow tree panes`

**Problem and scope:** Prevent long identity prefixes and optional state fields
from consuming the usable title area. Fit in display cells, keep a bead on one
row, and preserve accessible details for omitted information.

**Starting points:** `src/view/fitted.rs`, the compact fitting call in
`src/view/draw/bead.rs`, and `tests/a_compact_passive_view.rs`.

**To become independent and merge-ready:**

- Express this as an optional fitting/density policy, or agree on a universal
  improvement. Do not silently adopt ID-free rows or the fork's compact defaults.
- Build an ordinary Beads-only PTY fixture: remove native task configuration and
  derived execution markers from this proposal's tests.
- Retain upstream's canonical search/copy/detail identity. Upstream already allows
  layout cells to be configured; determine whether that is sufficient to omit IDs
  before proposing a redundant `show_ids` switch.
- Crop connector prefixes only at complete effective depth steps. Agree on the
  trade-off between preserving ancestry and reserving title space; do not restore
  the arbitrary fixed prefix cap that caused an earlier fork alignment defect.
- Verify 30/40/60/80 columns, deep trees, Unicode wide/combining characters, styles,
  hyperlinks, badges, selection and readable status/title retention. All omitted
  data should remain reachable through existing details.
- Complete the shared readiness gate. Coordinate with proposal 3 if it supplies
  the configurable depth step; otherwise declare and test a fixed upstream step.

**Not a new feature to claim:** Upstream already supports narrow details windows
and standard arrow traversal. Our tests exercise these existing capabilities;
there is no independent narrow-details implementation to contribute here.

**Fork follow-up (2026-11-14):** Compact state labels now use single spaces and
put completion after other state cells. Unknown activity is `?`, with `model · ?`
only when a model label exists. Upstream can take generic spacing/order fixes
without the native activity provider. Keep configurable legacy cell order and
original snapshots intact; any evidence-specific label needs proposal 9 or an
accepted configurable source. Add long/absent/shortened-label and narrow-row tests
before extracting, including the remaining trailing notes and warning policy.


## 5. Optional bracket markers, colours and a status description

**Priority:** useful optional presentation work; relatively modest maintenance savings.

**Tentative base title:** `feat(view): add optional bracket status markers`

**Problem and scope:** Offer readable three-character markers such as `[ ]`,
`[~]`, `[?]` and `[x]` without requiring an icon font. Offer normal-colour brackets
versus brackets matching the status character, and optionally explain the selected
status near the shortcuts.

**Starting points:** `src/view/appearance.rs` (included by row.rs),
`src/view/draw/bead.rs`, `src/view/row.rs`, and the selected-status reservation in
`src/view/draw/mod.rs` and `src/tui/screen.rs`.

**To become independent and merge-ready:**

- Discuss marker vocabulary and opt-in configuration first; upstream treats glyphs
  as terminology. Preserve its default glyphs and status meaning.
- Initially support stored Beads statuses only. `[T]`, `[A]`, `[F]` and execution
  conflicts need an independent, accepted evidence source; they must not pull in
  proposal 9 or imply acceptance/verification from a closed record.
- Prefer small reviewable stages: base bracket rendering, then its colour option,
  then the optional selected-status description if wanted. The colour change
  depends on bracket support; the legend could instead explain existing glyphs.
- Keep palette decisions in palette.rs and user-facing descriptions consistent
  with phrase.rs/design terminology. Inherit normal row colour for neutral
  brackets; preserve the centre's status colour and selection treatment.
- Define child-connector alignment for one-cell versus three-cell markers. The
  fork's marker-centred geometry is a choice to discuss, not an upstream bug fix.
- Test all supported statuses, unknown-status fallback, both colour modes, selected
  and inactive rows, no-activity operation and narrow widths. Test the legend with
  the tail shown/hidden, project/group selection and tiny terminal heights.
- Complete the shared readiness gate for each independently submitted stage.

**Fork follow-up (2026-11-14):** The concise selected-status description is now
fixed at the bottom of the bead band, above the preview divider, sharing its row
with bottom overflow dots. Labels include `hooked`, `blocked` and `validation
pending`. An independent version can show stored-status descriptions only; do
not require OmO, sticky headers or the fork's marker vocabulary. Coordinate the
single reserved row with proposal 2, test preview on/off and tiny/narrow screens,
and retain semantic distinctions between finished execution and stored closure.


**0.44.0 follow-up to proposal 5:** Detail headings and every related-bead section
use the configured marker and bracket colours. Loaded related beads use current
snapshot status. Shared rendering/click geometry and narrow/wide PTY coverage
prevent three-column markers breaking related navigation. Extract stored-status
support without the optional native adapter; run legacy detail tests unchanged.

## 6. Optional parent-child tree alongside the dependency graph

**Priority:** high potential maintenance benefit; design discussion before major extraction.

**Tentative title:** `feat(view): add an optional parent-child tree view`

**Problem and scope:** Some readers want one occurrence per bead beneath its actual
parent, while the existing graph intentionally repeats beads through different
relationships. Offer both presentations without presenting graph references as
extra records or changing the meaning of upstream's existing graph.

**Starting points:** `src/model/snapshot/hierarchy.rs`, the retained dependency
source and projection switching in `src/view/forest/mod.rs`, and invented
collection tests in `tests/never_start_bdi/hierarchy.rs`.

**To become independent and merge-ready:**

- Explain why the existing spine rules are not equivalent: they choose which copy
  opens but do not remove other references. Preserve the graph as upstream's
  default unless a default change is explicitly agreed.
- Agree on terminology, configuration, shortcut and layer ownership. The fork puts
  its startup preference in row layout; upstream may prefer a distinct view policy.
- Keep every available bead once by `(project, id)`, including beads reached only
  through dependencies. Preserve disconnected components, missing parents,
  cross-project relationships and visible qualification of malformed cycles.
- Retain complete dependency evidence for details, ready/unblocking lists and
  configured views. Do not change the existing JSON contract just because the UI
  is projected differently.
- Define counts explicitly: ownership-subtree progress versus dependency-reachable
  progress. Neither establishes functional acceptance.
- Prove focus, search, copying, selection, folds, refresh and source failures work
  in both presentations. Account for focused collections that omit ancestors,
  reparenting, filtered/closed selected beads and foreign-project headers.
- Check large/deep/shared graphs for bounded traversal, memory and refresh cost.
  Avoid retaining duplicate full data unnecessarily; do not defeat lazy rendering.
- Extract without native execution, new default scope filters or keyboard
  remapping. Complete the shared readiness gate after the design is settled.

## 7. Optional unfinished/history scope filters

**Counted diagnostics follow-up:** Warning groups use a neutral `(n)` marker
with the count in the title colour and the fold arrow after the right bracket.
Extract independently of native evidence and agree on default alignment before
changing upstream. Retain the invented colour and geometry regressions.

**Priority:** useful independent feature, subject to explicit status and scope policy.

**Tentative title:** `feat(view): add unfinished and history scope filters`

**Problem and scope:** Make unfinished roots and older closed work independently
reachable, with a separate completed-within-scope toggle. Preserve upstream's
current filtering default unless a different default is agreed.

**Starting points:** `src/app/tracker.rs`, `src/model/snapshot/filter.rs`, scope
switching and selected-closure retention in `src/view/forest/mod.rs`.

**To become independent and merge-ready:**

- Separate root discovery/retention from presentation filtering. Historical-only
  roots must be available without an unrelated recollection, but bounded/focused
  collection and watcher behavior must remain correct.
- Define every supported stored status: blocked and hooked work, deferred/pinned
  records, unknown future statuses and closed parents with unfinished descendants.
  Reuse Beads/upstream semantics instead of treating status names as proof of work.
- Keep toggling completed descendants within the inspected scope. Make access to
  unrelated historical roots explicit; do not unexpectedly replace a focused tree
  with the entire archive or drop selected work when it closes.
- Leave execution-based Activity filtering out of the first proposal. It depends
  on proposal 9 or another accepted evidence source, unlike stored-status scopes.
- Treat disposable-fixture exclusion as a separate optional filter discussion,
  not a default upstream title blacklist. Any generic mechanism needs explicit
  predicates, a visible count and an override. Private test litter is not a reason
  for upstream to encode a project's fixture conventions or mutate old records.
- Test root scope, ancestry, all status categories, watcher/refresh changes,
  tracker failures, completed toggles and inspection retention. Complete the
  shared readiness gate without requiring proposal 6 unless intentionally stacked.

**Fork follow-up (2026-11-14):** Completed visibility now also filters roots
inside the no-live-agent group. Explicit `[hide_titles] project = '^Invented'`
regex rules generalize exclusions to any stored status. Invalid/empty patterns
and unknown projects fail config loading; prior exact provenance rules remain
supported. Exclusions are independent of `z`, counted and reversible through `x`;
pure hidden branches leave no placeholder, while necessary ancestry remains
masked context. Treat regex exclusions as a separate upstream proposal or
clearly declared optional stage, without the fork's private fixture conventions.
Tests must cover anchored/case-insensitive patterns, config reload failure,
open/closed records, ancestry, override, source preservation and no-agent groups.


## 8. Parent-root navigation and optional shortcut aliases

**Priority:** small-to-medium optional navigation proposal; keep key choices separate.

**Tentative title:** `feat(tui): reveal the parent of a focused root`

**Problem and scope:** Reveal one containing level after focusing a lower bead,
while keeping that bead selected and retaining the current filter. Existing
upstream Left/Right traversal and F focus/restore remain available.

**Starting points:** `RootUp`, deferred selection restoration and root selection
in `src/view/forest/mod.rs`; `src/tui/keys.rs`, `src/tui/drive.rs`, the collection
ancestry tests and real terminal case.

**To become independent and merge-ready:**

- Start from upstream's existing focus action and graph. Do not require the
  ownership projection or replace standard arrow behavior.
- Discuss Backspace versus another binding and document collisions. Backspace
  must remain a query edit while searching. Define behavior at a highest root,
  with no focused root, multiple focused roots and unavailable/malformed parents.
- Preserve the selected bead through immediate and asynchronously collected
  ancestry. Separate the proposal-1 identity fix if it is a genuine prerequisite;
  use project-qualified parent metadata only with an explicit fallback policy.
- Test collection narrowing, parent failure/deletion/reparenting, normal graph
  copies, refresh during navigation and pending navigation cancelled by Home or
  another scope choice.
- Discuss H/Home aliases and idempotent root selection as separate additions if
  desired. Ctrl+Space requires NUL/Ctrl+@ handling and a fallback when intercepted
  by a terminal. Update the key table, help and descriptions together.
- Do not include the fork's Space-to-details rebinding as a prerequisite. It is a
  preference that changes an existing binding and needs explicit discussion.
- Complete the shared readiness gate. Any claimed existing upstream navigation
  defect still needs its own untouched-upstream reproducer.

**Fork follow-up (2026-11-14, revised in 0.44.2):** Double-clicking a bead opens
details; Alt+click invokes the existing set-root action, with Ctrl+Space as a
keyboard fallback. Ctrl+click invokes parent-root navigation and selects the clicked
bead. Record the clicked identity before parent lookup so a deferred ancestry
collection restores that target rather than the former selection. The fork has
an invented partial-snapshot mouse regression for this case.
Clicking an already selected parent toggles expansion. Keep gesture
recognition, identity, viewport hit-testing and modifier forwarding together;
exclude tracker/provider code. Test repeated titles across projects, the 400 ms
boundary, changing rows between clicks, sticky headings, blank/legend clicks,
focused ancestry after refresh and terminals lacking modifier+mouse support. Cover the full event-to-window
transition for double-clicks, not just selection or a queued detail request. Mouse
support is separable from rebinding keys. Always redraw a changed root scope
even if its visible rows happen to remain identical.


## 9. Passive native execution information through an optional adapter

**Priority:** deferred architectural proposal, not a direct upstream-ready patch.

**Tentative eventual title:** `feat(collect): read optional native task activity`

**Problem and scope:** Show execution information already produced by a tool
without adding agent reporting commands or requiring each worker to own a pane.
This is distinct from the Herdr pane/liveness information upstream already owns.

**Starting points:** `src/collect/omo.rs`, its config mapping, the cached readers
in `src/app/collection.rs`, snapshot activity fields and execution details.

**To become independent and merge-ready:**

- First ask whether upstream wants another execution source at all. If not, keep
  this in the fork or a separately maintained adapter. Do not put unused generic
  provider scaffolding upstream on the assumption a later adapter will be accepted.
- If wanted, agree on a minimal provider contract and extension boundary. Keep
  native record parsing in collect, cache/refresh in app and display in view.
  Generic snapshots must not understand private metadata keys or gate semantics.
- Remove project-specific default paths/metadata meanings and hardcoded model
  aliases from generic logic. Mere renaming is insufficient: attempt matching,
  receipt interpretation, readiness and check semantics must be explicitly owned
  by adapter configuration or an agreed source protocol.
- Preserve current-attempt correlation, `(project, id)` identity, multiple workers,
  source provenance and last-known evidence. Dispatch is not liveness; worker
  completion is not success, functional validation or acceptance. Persisted Beads
  status remains authoritative and is not rewritten by the viewer.
- Revisit warning suppression. The fork relaxes missing-pane warnings for native
  integrations; an upstream proposal must not hide a genuine orphan/stale claim
  merely because a provider is configured. Specify when matching evidence is
  sufficient and retain concrete conflicts and source failures.
- Bound reads and caches, handle partial/missing/unsupported records and source
  schema changes, and test refresh without Beads mutations. Define how failures
  are surfaced instead of silently dropping project or worker information.
- Use invented fixtures and neutral worked examples. Do not copy local task data,
  model policy, acceptance workflow or project configuration. Finish the shared
  readiness gate only after agreement on the architectural boundary.

**Maintenance implication:** An accepted small extension point plus a separately
maintained adapter could reduce core conflicts, but adds a contract to maintain.
Assess that trade-off before building a framework around one integration.

The fork's [observer evidence limits](adapters/omo-observer/README.md#evidence-and-limits)
summarize the finite hosted, in-process and detached-process checks. Extract
the adapter contract before selecting any provider for upstream. Keep
prospective admissions, expiring current observations and retained settled
identity separate; none confers an acceptance or preview-routing guarantee.

**Fork regression coverage:** A current headless worker can count toward the
project total without the optional observer, but an execution state alone is
not observed presence for a collapsed branch. Retain both cases and keep
coordinator panes distinct from a worker's identity when extracting this work.

**Independent pane-refresh follow-up:** A bounded 30-second refresh of pane
metadata keeps captions current when an external producer stands down tracker
polling. It neither polls trackers nor answers a pending focus change. Extract
it independently of the native provider. Review the interval and provider call
cost before changing upstream defaults; retain the covered-project, bounded
queue and focus-ordering tests.

**Optional native worker nicknames:** This is a fork-side display follow-up,
not a dependency on a patched OmO/Senpi. Keep it with the optional collector
and compact renderer if extracting this proposal. The native label is
advisory; it cannot change admission, linkage, freshness, or acceptance.
Carry the invented stock-record, invalid-label and multi-worker PTY cases
with any extraction. Confirm the upstream provider/UI contract and run the
shared contribution gate before proposing it upstream.

**0.44.0 follow-up to proposal 9:** Missing models can be recovered passively from
exact native worker sessions or an explicitly configured coordinator directory.
Reads verify IDs, bound directory/body/cache sizes and preserve incremental scan
progress across shared-owner lookups. Multiple beads may share a current owner;
only explicit mismatches conflict. Distinguish worker from coordinator labels and
identity from liveness/acceptance. Extraction must agree on the source protocol,
keep paths/metadata/model aliases adapter-owned, and retain invented missing,
ambiguous, partial, stale, budget, shared-owner and file-replacement tests. No
agent reporting steps or tracker writes are introduced.

**0.45.0 follow-up to proposal 9:** Current native session associations are joined
before snapshot construction from validated project rows, independently of
across-project dependency assembly, supporting many beads per owner and separate
worker/direct versus coordinator roles. Linked beads expose preview/focus and
full pane/session provenance; matched panes leave unclaimed diagnostics. Compact
live indicators survive model-label precedence and primary pane counts deduplicate.
Source pointers: `src/model/join/activity.rs`, collection ordering and row/details
rendering. Keep this fork-specific until an upstream provider/association contract
is agreed. Extract normalized roles and ambiguity/conflict handling without
hardcoding workflow metadata or direct/delegate strings into upstream core.
Test missing/old/cross-project/ambiguous sessions, completed native records with a
live coordinator, explicit join disagreement, shared ownership, terminal removal,
counts, primary preview selection and narrow-width live indicators. Do not infer
per-bead execution from a coordinator's terminal status. Complete the shared gate.

**Prompt post-admission sample:** A verified guarded admission now triggers
an immediate authenticated sample, or one coalesced follow-up if the sampler
is occupied. Extraction depends on the optional adapter's existing admission
and native identity checks; debounce for ordinary events, periodic cadence,
freshness and the public frame format are unchanged. All 16 adapter tests
passed, and a native grandchild produced a qualified active sample in two
held runs. The Viewer did not display that sample before native completion;
one later run did not make a committed receipt visible until after completion.
Any extraction must keep this distinction and pass the shared readiness gate.

**Fork-only exact receipt lookup:** The guarded writer's opt-in `receipt-v1`
hint and the Watcher's embedded Beads 1.3.4 route are prerequisites, as is the
Viewer's separate activity-only binding path. Decode `bd show --json` as an
exact identity, revision and receipt projection: nested issues can carry
expanded dependency rows that are not `bd list` edges. Ordinary collection,
fallback, and older socket clients are unchanged. Carry the invented dotted-ID
PTY test with held collection, expanded dependencies, and refused identity,
attempt and shape cases. Before extraction, agree on the optional receipt
contract, verify native depth-two delivery and rendering, and pass the shared
contribution gate. The PTY test does not qualify native timing.

**Fork-only receipt timing:** The existing private writer and Watcher
trace opt-ins now report UTC event times and monotonic durations for the
guarded writer CLI stages, the binding hook, and the Watcher's queue,
exact lookup and enqueue. Extract only with the receipt hint, exact
reader and trace privacy boundaries; no wire-format, default, command
or deadline changes are needed. The writer fixture and Watcher trace
test cover the allowlisted timing records and existing delivery behavior.
Compare both wire paths with independent native and Observer evidence
before claiming a latency or rendering improvement. The coordinator's
native timing rerun and the shared contribution gate remain separate.

## 10. Portable missing-program test environments

**Priority:** optional small test-only proposal; low product-diff reduction.

**Tentative title:**
`test: make missing-program fixtures portable across PATH layouts`

**Problem and scope:** Missing-command tests can accidentally remove required shell
utilities when omitting a directory that also holds the intentionally absent
program. Inaccessible inherited PATH entries can also turn an expected ENOENT into
EACCES. These are test-ground problems, not reasons to weaken production errors.

**Starting points:** `tests/terminal/shims.rs` and the isolated absent-wrapper case
in `src/collect/environment.rs`.

**To become independent and merge-ready:**

- Reproduce against unmodified upstream. Split the two problems if they warrant
  separate fixes; prefer the smallest deterministic test environment.
- Preserve the distinction between a missing and a non-executable program. Supply
  only necessary invented/test utilities and do not accidentally reintroduce the
  intentionally absent executable through another PATH directory or alias.
- Test both ordinary and permission-restricted PATH layouts, same-directory utility
  dependencies and supported Unix platforms. Avoid global environment mutation
  in parallel tests; use isolated child environments or explicit paths.
- Never commit real inherited PATH values, host directories or usernames. Explain
  platform constraints honestly and do not claim untested macOS behavior.
- Keep this free of viewer, workflow and packaging changes, then complete the
  shared readiness gate.

## 11. Optional live search filtering and status queries

**Tentative title:** `feat(view): add optional live search filtering`

**Fork implementation:** `[row] search_mode = "filter"` retains matching rows and
ancestor context; jump remains the default. Ctrl+F aliases `/`. Up/Down navigates
without ending prompt editing. A leading status run ORs its markers; title text
after whitespace is ANDed (`?~ gateway`). Source relations and JSON stay intact.
Tree projection uses bounded reverse reachability, including shared dependencies
and cycles. Ready/configured lists filter matching entries directly.

**To become independent and merge-ready:** Start with text filtering against
upstream jump search. Agree on Enter/Esc/clear semantics, context-row styling,
focused ancestry, automatic ancestor expansion and whether status syntax is a
second PR. Keep stored-status matching independent of execution adapters; derived
markers need an accepted presentation/evidence source. Preserve case in marker
prefixes while retaining ordinary case-insensitive text search. Test repeated
queries, no matches, filtering after acceptance, clearing, prompt arrow editing,
refresh/fold interactions, projects sharing IDs, lists and large graphs. Ensure
upstream match counts and next/previous-match traversal respect exactly the same
scope, exclusions and visibility as rendering. Profile per-edit projection before
making scalability claims. Reuse the invented PTY filter/arrow regression and
source-preservation tests; complete the shared contribution gate.

**0.44.0 follow-up to proposal 11:** Accepted nonblank filters remain visible and
reopen at their saved query cursor; Esc restores the previous accepted filter,
Home clears it, and whitespace does not filter. Extract as optional filter-mode
behaviour, preserving upstream jump mode. Include retained-cursor, cancellation,
clear and whitespace regressions, plus PTY navigation coverage.

## 12. Scroll the keybinding overlay

**Tentative title:** `feat(tui): scroll keybinding help with arrow keys`

**Fork implementation:** Up/Down scroll the overlay without dismissing it. Other
keys retain dismissal behavior. Offset is owned by the screen, row drawing is
bounded and the final page includes the last binding.

**To become independent and merge-ready:** Extract only bindings drawing, screen
scroll state and event dispatch; no ownership, activity or search prerequisites.
Agree on reset-on-open versus retained offset, wheel behavior and PgUp/PgDn if
wanted. Test reaching both ends, one-row windows, resize/clamped offsets, a table
shorter than the screen and dismissal. Update the title and upstream tests that
previously promised *any* key dismisses. Retain draining PTY tests and avoid
adding a process integration binary for a pure rendering test. Complete the
shared gate; this is a small candidate to extract early.

## 13. Configurable minimum preview height

**Tentative title:** `feat(view): configure the minimum pane preview height`

**Fork implementation:** `[row] preview_min_height` sets preview content rows,
excluding its delimiter. Available height clamps the minimum to retain a tree
row; short trees may leave additional room. Drawing, pointer mapping and pane
read sizing use the same band calculation. Delimiter dragging is intentionally
outside this increment because it requires a drag-event path.

**To become independent and merge-ready:** Put the setting in the appropriate
upstream preview configuration section and preserve upstream's current default
band geometry. Remove the fork legend/sticky-row dependency or explicitly stack
proposal 2/5. Test smaller/larger/zero minimum, preview hidden/shown, resize, short
and tall trees, content read sizes and tiny screens. Do not introduce mouse drag
handling just to extract the setting. Complete the shared contribution gate.

**0.44.0 follow-up to proposal 13:** Preview capture padding no longer produces
false truncation marks. This can be a separate `fix(view)` patch without preview
height configuration: trim only trailing plain spaces from styled capture spans,
preserve meaningful content/styles and mark real clipping. Reproduce with invented
padded SGR/plain rows, widths and genuine overflow; run existing preview tests and
the shared contribution gate. No source terminal or Herdr controls are changed.

## 14. Respect explicit completed-parent fold choices

**Tentative title:** `fix(view): preserve explicit completed-parent folds`

The fork's completed-selection retention could force a parent open after an
explicit collapse. In 0.44.2 explicit fold choices take precedence over automatic
inspection expansion in `src/view/forest/layout.rs` (including cached/lazy row
counts); regressions in `src/view/forest/tests/focus.rs` cover nested
and focused completed parents, both graph projections and refresh persistence.

**To become independent and merge-ready:** This is currently a fork-specific fix,
not a demonstrated upstream defect. Reproduce it on untouched upstream first;
otherwise include it only with the optional completed-selection retention feature
that introduces the condition. Keep retention, visibility and fold choice distinct;
do not bundle mouse changes or provider logic. Test open and closed descendants,
completed visibility toggles, reopening, focused roots, cached/lazy row counts and
refresh. Complete the shared contribution gate before proposing it upstream.


## 15. Recover missing OmO pane session IDs from exact foreground argv

**Tentative title:** `feat(collect): recover missing native agent session ids`

Herdr can report a live OmO agent without an `agent_session` field even while its
foreground process argv explicitly names the session. The fork uses a bounded,
session-scoped, read-only process query as a fallback. Existing reported IDs win.
Only an identified application, matching pane/directory, one foreground executable
and one safe explicit ID qualify; captions and free-text command lines do not.

**To become independent and merge-ready:** Ask upstream whether identity belongs
in Herdr's native report first; that could avoid maintaining a second collector.
If a bdi fallback is wanted, isolate `src/collect/herdr.rs` plus the provider app
token field, preserve failure degradation and quantify per-collection subprocess
cost. This fallback can stand apart from proposal 9 because it also supplies
existing session-key joins; it does not itself remove their exclusive-claim
rules. Test canonical identity precedence, app/session/pane/CWD mismatch, duplicate
arguments, session-file paths, malformed/unsupported answers and the 32-lookup
bound. Do not introduce writeback hooks or change a running agent's session.
Use invented examples, update terminology/source provenance as agreed and finish
the shared contribution gate against fresh upstream.

## Recommended extraction order and maintenance strategy

1. Investigate proposal 1 on untouched upstream, and optionally proposal 10.
   A compact reproducer is more valuable than submitting a presumed bug.
2. Discuss optional connector/density work (3 and 4) and overflow indicators (2).
   These are broadly useful and overlap files we otherwise keep merging by hand.
3. Offer bracket/legend stages (5) as optional presentation, after the agreed
   renderer boundary is clear.
4. Discuss ownership mode (6) and scope filters (7) independently. They offer more
   substantial conflict reduction but also change how work is organised on screen.
5. Offer parent-root navigation (8) without bundling preferred key remappings.
6. Keep native execution (9) deferred until its workflow-independent contract is
   something the maintainer actually wants.

Create one clean branch/worktree per independent proposal from current upstream.
If proposals are stacked, state the exact dependency and rebase later branches
after the prerequisite merges. Do not send a fork-wide PR or carry our cumulative
fork implementation document as an upstream design mandate.

For each proposal, record the issue link, agreed scope/defaults, upstream base,
extraction branch, prerequisite PRs, focused regression commands, full check/CI
verdict and remaining coverage gaps in a short plan under `docs/plans/` if useful.
Use the contribution and working-note links above when assigning future work,
not just this summary; refresh them first. This file is the proposal catalogue,
not a replacement for those instructions or a licence to bypass their checks.

Once a change merges upstream, integrate the upstream implementation into the
fork and remove the corresponding private implementation. Avoid leaving both
paths active. Confirm that our defaults and remaining custom behavior still work;
upstream may accept the feature with a different API or implementation.

Measure progress by the remaining semantic diff in shared hot spots such as
`src/view/forest/mod.rs`, `src/view/fitted.rs` and snapshot construction, not by
PR count. Bracket colours alone remove little maintenance work; accepted viewport,
renderer and view-boundary changes can remove much more. No proposal's acceptance
or maintenance saving is guaranteed.


Follow-up maintenance: [AGENTS.md](AGENTS.md) requires every completed change to
update an existing proposal or add an independent candidate here. This catalogue
now includes the tree/search increment tracked in [INTENDED-CHANGES.md](docs/archive/INTENDED-CHANGES.md#tree-interaction-and-search-follow-up).
Implementation completion does not waive any upstream reproduction, maintainer
discussion, extraction, validation or actual CI requirements above.

## 16. Separate execution evidence from agent presence

The fork now exposes independent `assigned`, `agent_live`, `execution` and
nullable `active` snapshot/listing fields and labels idle, live, active and
unknown states separately. Current-attempt fresh native running evidence drives
execution; terminal records are inactive and missing or stale records unknown.
Hooked status remains independent. Before upstream extraction, agree on a generic
provider contract and JSON compatibility; extract display/serialization from the
optional native adapter and preserve upstream defaults. Test mixed workers,
stale and conflicting records, idle panes, headless workers and narrow rows.

The optional switched-session resolver belongs with proposal 15 or its native
adapter: it checks a bounded, explicitly configured registry against PID lifetime,
project store, bound socket and session header. Establish a supported native
protocol or ask the provider to report current IDs before upstreaming. Preserve
canonical ID priority, reject ambiguity and unsupported platforms, and cover PID
reuse, stale sockets, malformed headers and multiple current sessions. Complete
the shared contribution gate with invented fixtures.

### Worker role and observation detail (proposal 16 follow-up)

The fork distinguishes a delegated worker's model from the coordinator's,
explains unknown execution and shows a bounded history of verified worker
### Herdr startup project focus

The fork's Herdr launcher opens a project-focused presentation over the
existing multi-project collection. Backspace (also Shift+Backspace) goes up
through bead ancestry, out of project focus, and back to all configured
projects without rereading a different scope. Keep the opt-in launch flag,
launch-directory discovery, and viewport filter together when extracting
this proposal. Explicit CLI scopes and the dependency snapshot retain their
existing contracts. Verify launch and navigation through the draining PTY
driver before extracting the launcher change.

observations across snapshots. History is process-local and does not reconstruct
missed events or prove acceptance. Before upstream extraction, agree on a generic
provider and presentation contract, retain upstream defaults, and isolate the
history cache and role labels from the OmO-specific adapter. Test different
worker/coordinator identities, attempt changes, stale and conflicting evidence,
source versus observation times, eviction, restart and narrow rows. Complete the
shared contribution gate and independent upstream issue/design discussion.

### Status-only native worker subscription (proposal 16 follow-up)

The fork's optional Linux adapter subscribes to structured native child-session
status without attaching to sessions or mirroring message content. It uses
explicit current-attempt/task/child/coordinator links, authenticated host
identity, bounded inputs, sequence checking and expiring snapshots; it does not
infer a direct owner's current bead from conversation. Session identity is checked from its header; structured model-change metadata
can supply model identity without using conversation content for attribution.

**To become independent and merge-ready:** Discuss provider ownership and an
upstream-neutral status interface first; the OmO-specific adapter depends on
proposal 16's execution/assignment separation and configured identity sources.
Extract it with defaults and privacy guarantees agreed, and test authentication,
peer/registry replacement, malformed frames, sequence gaps, expiry, reconnect,
multiple workers, attempt changes and missing credentials with invented data.
Verify against supported real native versions, measure polling and connection
cost, add cross-platform degradation tests, review privacy and endpoint identity,
and complete the shared contribution gate. A passing synthetic protocol test
does not establish live host compatibility or upstream CI acceptance.

### Correlation safety and source diagnostics (proposal 16 follow-up)

The fork scopes stream eligibility to `(project, full bead ID, attempt, task,
child)` and requires the native parent to agree with the independently recorded
attempt coordinator. An explicit child conflict remains a conflict; a childless
receipt does not acquire stream liveness from a mutable task record. Fixed
transport failure categories explain unavailable evidence without returning
credentials or peer payloads. A separate, POSIX-only Python diagnostic consumes
exported work records without writing the tracker and labels native children as
unverified observations.

Extraction depends on the provider and execution contracts in proposals 9 and
16. The QR-Clip-shaped diagnostic is fork-specific, not an upstream default;
discuss a generic adapter boundary before considering it upstream. Preserve
upstream defaults, unsupported-platform degradation and existing JSON contracts.
Invented tests cover cross-project collisions, replacement, missing and
contradictory identities, transport failures, bounded reads and direct work.
Before upstream contribution, independently verify supported native versions,
authenticated live operation, provider identity semantics and a safe future
dispatch-time child binding; complete the shared contribution gate. Existing
childless receipts and an unavailable host remain explicit limitations.
The fork's opt-in direct lifecycle test adds a credential-free checkpoint
through an isolated native OmO session, the production `beads_work` tool,
an embedded Beads store, and the built viewer. This test is fork-specific
qualification, not an upstream OmO dependency or a change to provider
defaults. Preserve assignment, execution, and acceptance as separate
observations when extracting the viewer contract; qualify the actual native
child host separately from synthetic callback coverage.

The delegated regression drives the production writer and built viewer against
real Beads using invented Task callbacks and observer inputs. It checks that a
wrong-attempt frame cannot supply a worker, that the correct child is active
without replacing the coordinator, and that a finished child with a passing
check cannot close the bead; the coordinator must accept. A qualified native
child run with real observer delivery is still needed before claiming
end-to-end native compatibility.

The fork additionally recognizes an attempt-bound `reviewReady` object in the
configured check record. The guarded writer publishes it with the passing
proof, not as a separate write. The viewer shows review readiness for
in-progress work without treating it as evidence of worker inactivity.
Explicit external readiness configuration still overrides the nested
convention and retains its earlier correlation contract. Keep the
guarded writer schema fork-local when extracting the generic viewer contract;
direct and delegated lifecycle tests cover handoff, failure, and closure.

The one-slot `bdi_native_admission` bridge now distinguishes its default
`guarded` Task dispatch from an explicit `isolated` request. The recorded
mode follows the durable admission; an old or guarded receipt cannot attest
to isolation. This is fork-local OmO orchestration, not a viewer capability.
The live host-backed process probe qualifies the ordinary WSL Task guard;
the bridge regression exercises the real qualifier and simulated native
callbacks. This does not qualify an in-process child or isolated execution.
Scheduler execution qualification remains independent of the one-slot bridge.

Last-known attribution is a display concern and can be extracted separately
from the fork's optional lifecycle archive. Retention is scoped to the
project and current attempt and must not restore liveness or acceptance
readiness. The fork archive compares writer facts and viewer claims without
treating absent records as affirmative evidence. Keep archive paths opt-in
and private, and qualify actual consumer child hosts before claiming that
they use the same archive destination. Hosted Tasks need not preserve the
root session's environment; fork-local, project-scoped archive settings
therefore live beside, not inside, the authorization policy. The embedded
policy pairs the pinned Beads context report with local store identities
without opening the data store for prefix discovery. Keep both writer
changes separate from an upstream viewer extraction; the live nested
observation and archive comparison remain qualification gates. Preserve the
distinction between the viewer's effective execution claim and an authenticated
worker observation: a closed bead can display a conflict without discarding the
underlying worker evidence from the archive.

The fork refreshes its interactive native activity projection against standing
tracker rows on an observer-specific cadence. Extraction depends on the
observer's expiring frame contract and the existing no-tracker-read redraw
path; it does not require the audit archive or change the ordinary pane timer.
The terminal regression updates an observer frame while tracker rows stay
unchanged. Agree the cadence and collection cost before upstreaming.


### Tracker-stored assignment clarity (proposal 16 follow-up)

The Viewer now counts a nonempty Beads assignee as assignment on unfinished
work even when no runtime join exists. JSON and detail output keep that stored
assignment separate from live-agent and execution evidence; assignment does
not imply acceptance. The regression uses invented tracker data and checks
both `--json` and the production detail renderer. This is additive in behavior
with no schema or migration change; preserve finished-work semantics and
upstream defaults when extracting. Extraction depends on the existing Beads
assignee field and proposal 16's separation of assignment, execution and
acceptance. Real Beads reproduction is reported by the coordinator; local Rust
checks and Nix contribution checks remain pending, as do upstream reproduction,
independent review and the shared contribution gate.

Guarded ownership can also be read without optional OmO runtime sources.
The fork checks the current assignee against the guarded attempt before
showing its recorded coordinator. It does not infer ownership from the
creator, nor execution from ownership. The regression covers an ordinary
workspace configuration with and without an exact pane identity and rejects
stale or mismatched attempts. No writer or tracker schema migration is needed.
Any extraction needs an agreed metadata contract; upstream validation and
the shared contribution gate still apply.

The fork discovers the registered native OmO task store for local workspaces
by default. An explicit source takes precedence; `observe_omo = false`
disables both, while preserving tracker-stored ownership. Extraction depends
on the versioned native registry and workspace-key layout. Terminal tests
cover default discovery, opt-out, explicit override and stale or unrelated
records. Discovering a task does not establish live execution or install an
Observer producer; qualify native layouts independently before broadening
support upstream.
