# Compact trees and passive OmO activity

This fork keeps beady-eye's tree interaction and adds compact rows, explicit
scope navigation and optional read-only native task correlation. The upstream
watcher and explicit write subcommands remain separate capabilities. Opening the
viewer does not start gates, mutate a tracker or require agents to register.
The optional [`bdi coord` command](coordinator-architecture.md) has its own
explicit activation and does not change what the viewer observes. Whole-tracker
inventories are preview-only. `--orchestrate` requires an explicit list of
reviewed software leaves and uses tool-free workers.

For an explicitly authorized read of an existing Beads 1.3.4 Dolt project,
`bdi coord plan --project-dir /path/to/grove --all-issues grove --read-export
--preset inspect --compact` opts into official `bd --sandbox --readonly export
--all` after checking `bd --sandbox --readonly --json config show`. This
fork-only inspection option supports embedded and configured server mode
without opening an activation route. It invokes only `bd context`,
`bd config show` and `bd export`, resolves `bd` from absolute PATH entries, scopes
BEADS_DIR to the canonical project, disables hooks/automatic server startup and
uses the coordinator's isolated environment. BDI reads no credential files and
accepts no command templates or connection overrides. The operator must already
have read access through bd's supported configuration; environment-only routing
and password variables are not forwarded. Authentication failure is a refusal.

The adapter compares two complete export byte streams bracketed by matching
public contexts (project paths, database, mode, version and server address).
Additional public context fields such as worktree, role and sync settings are
accepted but discarded; the preview serializes only the known public route.
Server mode requires a host that is nonblank after trimming and an explicit
nonzero port before any config or export read; embedded mode retains its optional
server fields. Missing or blank server identity refuses at the initial context.
Changed bytes/routes, unsupported contexts, output limits, failed reads and a
capture window over 30 seconds fail closed without a preview. Effective config
is checked before and after sampling; configured `export.exclude_owners` values
filter `created_by`, not the issue's `owner`. Any nonempty value, indeterminate
configuration or changed configuration refuses inspection. The empty CLI flag
does not bypass configured exclusions and is not used. An unset or empty setting
is accepted only in the supported complete effective-config response. One export
supplies every graph row and dependency; no separate ready query is mixed in.
`source.kind = bd_export` records the exact byte SHA-256, observation interval,
resolved executable and project/route binding, covered by the plan digest.
`--compact` removes JSON whitespace while retaining all inventory edges.

This is a stable observed issue export, not a transactional database backup or
proof that a server stayed unchanged between samples. Store data beyond the
exported issue/dependency and tagged memory records, Dolt history and external
trackers are outside this capture; missing dependency targets remain explicit. BDI retains the graph projection and byte digest, not the raw
export payload. Official tagged records of exactly the shape
`{"_type":"memory","key":"invented-key","value":"invented value"}` are
validated as non-graph data. Keys must be nonempty and unique, and values must be
strings. Keys and values are discarded rather than included in the preview;
the digest covers all raw bytes, including memories. Unknown tags, malformed or
ambiguous tagged records refuse the entire export. Both untagged issues and
official `_type: issue` records must parse as documented issues; a memory export
can tag issue rows too. Tagged issues decode directly from the original bytes,
preserving object or once-encoded historical proof metadata without a JSON
conversion. Duplicate issue tags still refuse. This does not preserve memory
content for restoration.
Every invocation captures again; saved previews have no freshness
authority and cannot activate or start a governed run, even for a tree root.
Readiness is an unguarded graph projection and proves no current guard, owner,
reservation, accepted-proof freshness or admission. Export nodes include
`inherited_readiness`: an ancestor's open `blocks` target yields
`waiting_for_blocker`, with the full ancestor and blocker IDs. The walk uses the
whole captured project graph, including ancestors outside a selected tree;
closed/pinned ancestors stop propagation, closed/pinned targets satisfy inherited
blocking, and `related` edges do not block. An open parent alone does not block.
This matches Beads 1.3.4 inherited `blocks` semantics without reading or repairing
its blockedness cache or running tracker migrations.

`inherited_readiness.status = clear` describes ancestry only. Missing ancestors
or blocking targets and unsupported ancestor edge kinds (including `waits-for`
and `conditional-blocks`) report `unavailable`; ownership loops report
`ownership_cycle`. These uncertain leaves have disposition `not_ready`, never
`ready`. Tree traversal still refuses a cycle inside the selected ownership tree.
This is deliberately not an exact replacement for `bd ready`: direct ordinary
blockers still require the coordinator's historical acceptance record, and other
Beads readiness/configuration semantics are not fully reproduced. Full inventory
rows and original dependencies remain intact; inherited evidence is separate
from direct proof blockers. Native embedded reads continue to use official
`bd ready` with the existing proof and admission checks. Export previews remain
inspection-only, including offline exports; no dispatch guard changes are implied.
Optional upstream extraction requires separate review; this changes no installed
viewer default.

The separate governed command can opt into an exact terminal-evidence gate for
recovery. It reuses the passive task-file and observer readers; the viewer
does not issue recovery, change its behavior, or grant any authority.
Governed parent transitions require accepted ownership descendants, with fresh
proof verified by the writer. These checks are separate from the viewer's
historical status display. The standalone coordinator still lacks native
implementation dispatch and restart reconciliation; a successful tool-free
inspection is not the full orchestration proof. Expired deferral does not
replace acceptance of ordinary prerequisites. Closed gates keep their separate
terminal-fact semantics; the optional writer binds their target and closure
before admitting dependent work. None of these controls starts native workers
from the viewer.

The optional public writer also supports ordinary-proof `revalidate` through
its CLI with management permission. It appends a durable generation from an
exact-contract item checked and accepted by distinct actual sessions, preserving
original proof and rechecking dependencies under a unique transition owner.
It refuses fixture and governed contracts. This fork-only capability changes no
viewer setting or upstream default; see [the writer contract](work-integration.md#ordinary-accepted-proof-revalidation).

The optional writer's `seal-preflight {id,attempt}` is available at observation
level through `beads_work` and the existing `packages/beads-work/cli.mjs` entry.
`limits` advertises `ordinarySealPreflightVersion: 1` and
`ordinarySealProposalVersion: 1`. The alternate request
`seal-preflight {id,type:"pre-prepare-proposal"}` observes exact open/unassigned
ordinary work without an attempt, dispatch, admission or checked/accepted result.
It uses the same observation authorization and creates no attempt or approval.
The original `{id,attempt}` request still requires an active ordinary attempt;
combining proposal type and attempt is refused. Each read must return exactly one
matching full ID. Both forms call exact `bd --sandbox --readonly show` reads through
the existing project/store binding, and reuses the production prerequisite and
ordered revalidation resolvers. It projects effective source pins, original and
generation receipts, retained/inherited evidence, first-case artifact pins and
both sides of retired archive mappings with canonical identities and roles.
Descriptions, comments, file contents and environment values are excluded.
Direct blocking prerequisites are the writer's scope; it does not recursively
read their dependencies or discover additional files from directory scopes.

A complete supported projection reports `proofValidation.status: complete`;
missing, changed, conflicting, aliased or unsupported objects instead return
`status: unavailable` without a partial inventory. Current check source hashes
are observations, separately labeled from accepted proof authority. Historical
source versions no longer read by the resolver are not treated as current pins.
Runner candidates come only from the writer's current source fingerprint scope;
receipts and retained evidence do not become runner inputs by inference.
The full runtime/toolchain/build manifest, copy destinations and public store
revision remain unavailable. `sealReady` is always false: this fork-only read
adds no sealing privilege, runner mapping, WSL exception or execution authority.
It changes no viewer or upstream default. Bindings carry explicit
`pre-prepare-proposal` or `active-attempt` type, the complete observed target
revision digest, canonical store identities, direct dependency revisions and
resolved proof objects. Changed contracts, source scope, bytes or effective
proofs invalidate prior digests. A proposal digest cannot substitute for an
active attempt, reservation or acceptance; it is an observation without an
atomic public store revision. A later real read requires review of the exact
loaded source and existing approved project, target and named-file scope.

The optional OmO work adapter restores its session guard from the full
session branch on both synchronous and asynchronous hosts. After changing a
verified package pin, reopen or reload OmO at a safe boundary; already-running
sessions still have their loaded extension. OmO's source-build gateway
migration warning is separate from adapter startup: use a separate
`OMO_CODING_AGENT_DIR` to run a source build without upgrading the shared
profile's gateway. The isolated profile has its own settings and session
history. No viewer setting or default changes.

The work adapter's separate `coordinator.mjs` extension entry opts into a
bounded dummy scheduler and the original single-slot admission through the
existing same-session guard. `bdi_scheduler` uses the CLI graph collector,
public writer and admission bridge for deterministic group/single selection,
capacity and canonical path/shared-resource reservations. It persists exact
per-bead attempts/checks and discovers new eligible descendants in the same
bounded activation. `status` reads durable decisions; `stop` persists a request
and signals cancellation. Ambiguous preparation, admission, check or stop
retains ownership/resources without replay. Release requires positive original
stopped-owner proof; the production native route does not yet supply that proof.
The trusted hook now requires exact admission, runtime worker, call/result and
per-bead attempt binding, plus durable final admission and descendant settlement.
Queued/unknown states, missing identity and incomplete or replayed responses
retain all reservations. Durable proof is revalidated on reload; older injected
stop proofs lacking this binding refuse for inspection. No caller setting enables
a provider or a local dispatch backend. This is a fork-only primitive; the fixed
offline job adapter and its disposable-project enclosure remain unimplemented.
Injected-runtime tests qualify the scheduling behavior, not live execution.
WSL native implementation remains refused before intent or launch. See the
[adapter contract](../adapters/omo-work/README.md) for inputs, defaults, bounds,
measurements and the remaining execution/stop qualification. Acceptance remains
a separate public-writer review. No viewer setting or installed configuration
activates these tools. This is a fork-only integration, not an optional upstream
default change.

The optional scheduler also accepts `singleAuthority:true` (fork default false).
It requires a trusted authoritative runtime inventory provider, currently
unqualified in production. Exact queued/starting/active/stopping ownership can
adopt a lost-ACK assignment; incomplete, unmapped or conflicting inventory
freezes it. Absence requires an admission fence or exact durable final receipt,
then writer recovery, fresh eligibility and fresh reservations before replacement.
Eligible old ordinary dummy claims additionally need complete project ownership
coverage and, for legacy admissions, a project-wide settled-admission fence.
The viewer and passive observer supply none of these authority proofs. See the
adapter contract for metadata, bounds and the concrete host/container and native
queue inventory qualification path. WSL refusal and all viewer defaults remain.

The fork also contains an operator-run dummy qualification tool,
`python3 tools/qualify-omo-process.py <absolute-contract-file>`. Its JSON contract
requires `disposable:true`, canonical `project`, a fresh absolute `run` directory,
`leafId`, an empty assigned `allowed` directory, an invented existing `denied`
marker, private `profile`, pinned `runtime`, read-only `dependencies`, and an
explicit `model`; `seconds` defaults to 90. Provision the profile independently
with unchanged settings/guards and private authentication. This is explicit fresh
work only: it never attaches to or resumes an existing agent. The read-only
`/workspace` view contains invented markers; only its assigned directory and
private runtime state write through. Host networking remains shared for inference.
Durable queue/attempt records, native tool output, host marker checks and namespace
exit are separate evidence; a crash or missing namespace EOF freezes its project
slot. Repeating a consumed run cannot dispatch again. Normal exit has a real
one-leaf qualification; forced-stop behavior remains unqualified. Its profile
mount target uses the account home independently of a private tracker HOME.

An optional `sourceWork` contract extends that same dedicated supervisor for
invented Python source work: independent canonical/staged Git repositories,
exact existing writable files, unchanged protected files/dependency manifest,
read-only canonical source/tracker, patch allowlist and separate read-only
unittest execution. Its scope and supported command are specified in the adapter
README. The output patch is reviewed separately and never automatically applied.
This is a fork-only opt-in qualification path; it grants no authority over actual
project owners, native queues or viewer defaults.

An explicit `sourceWork.profile:"android-offline-v1"` uses the same supervisor
through `node tools/qualify-dedicated-tracker.mjs source ABSOLUTE_CONTRACT`.
This fork-only operator path requires `disposable:false`, the actual coordinator
identity and an exact authorization binding the leaf, independent read-only source
snapshot, writable existing files and read-only tracker. Its private control
project holds consumed journals; it has no tracker client, writer preparation,
acceptance or closure authority. It creates no project path policy grant.

Provision independent source/Git copies without remotes or aliases, an unchanged
private guarded inference profile, and distinct `validationRoots.worker` and
`validationRoots.reviewer` with private copies of existing Gradle caches. Declare
installed `assets` for JDK, SDK and Gradle, exact `protectedFiles` and `testClass`.
The supported argv is the profile's fixed offline collision opt-in Android
compile/test-compile/package batch; wrapper downloads, dependency provisioning
and arbitrary commands are excluded. Optional `buildPath` preserves absolute
native-artifact bindings inside the namespace, and at most eight `fileAssets`
expose exact existing read-only native inputs. Supply empty mount destinations
for the four fixed Android build/cache output directories.

Only the assigned source files write through in the source worker process. After its
normal exit, two separate network-isolated build children use read-only staged
source, separate private caches/outputs and no inference profile or tracker.
Each retains its own durable child identity, PID, transitions, exit, logs and
APK hashes; the intended instrumentation class must appear in the test APK's
DEX. Compile/package validation does not run JUnit on a device or establish
runtime acceptance. Deterministic scoped Git patches and whole-source manifests
protect evidence without enlarging the existing Python writer's 32-file bound.
An already implemented objective may produce an empty patch. Missing assets,
failed builds and partial receipts stay failures; consumed runs never replay.
Private build resources are also consumed by their source admission; a later run
must provision new roots, even after normal worker exit.
The coordinator separately reviews source, patch and original receipts before
any later integration. Inference networking remains shared as on the existing
supervisor; this is not a universal egress or native Task inventory claim.

For an explicitly admitted fresh leaf, the scheduler also exports an operator-only
path through `node tools/qualify-dedicated-tracker.mjs schedule ABSOLUTE_CONTRACT`,
with an explicit private delegation policy and actual `PI_SESSION_ID`. It prepares
through the existing writer before creating the dedicated process, preserves a
per-run consumed scheduler journal and contract, and binds the writer attempt into
the process admission and marker bytes. `reconcile ABSOLUTE_CONTRACT` reads only
that original run and returns its original evidence hashes. A separate functional
writer check takes those hashes as `processEvidence`, fingerprints the evidence
and work, and binds the original dispatch receipt; changed evidence/receipt refuses
acceptance. Independent coordinator review and public-writer acceptance have a
real isolated one-leaf qualification with durable Beads closure. The coordinator
reviewer is separate from the worker and retains the preparing identity required
by the writer. Missing/ambiguous evidence never permits replay or automatic
recovery. This adds no native Task inventory, legacy authority, network isolation,
installed scheduler provider or WSL guard exception. These are fork-only
qualification surfaces, not upstream proposals or viewer controls.

## Installation

Register the [optional observer](../adapters/omo-observer/README.md) separately
from the [work writer](work-integration.md). Build and verify one local
release as described in [local work distribution](local-work-distribution.md).
Starting `bdi` does not activate the writer or change its project policy.

## Interpreting a focused tree

A focus limits which tree is drawn, not which project owns the work. When
a qualified delegated worker is active on another bead in the same project,
the footer counts the affected beads and shows how to reach Activity. The
focused tree stays in place. Focused JSON exposes the same qualified rows
as `off_focus_workers`; it is not a process count.

A current worker observation is needed to report live execution. A matching
retained admission can identify a **settled** worker after its frame expires,
but it does not establish presence, acceptance, or activity at an earlier
sample. An active coordinator does not make all its assigned beads active.
See [recording a short observation](coordination-trial.md) for what the
recorder captures and what a missed interval cannot establish.

The Herdr plugin builds this fork's source using Rust 1.88 or newer:

```sh
herdr plugin install Dub1n/beady-eye
```

Bind `dub1n.beady-eye.open` to a free command key in Herdr's config. To use a
local checkout, run `sh herdr/build.sh` and `herdr plugin link .`; a linked plugin
skips build steps, so rebuild after source changes. The plugin uses `bin/bdi`,
not a potentially different `bdi` on PATH. Standalone installation:

```sh
cargo install --git https://github.com/Dub1n/beady-eye --locked
```

This installation needs no additional agent instructions. Existing upstream
Homebrew/crates.io/releases are upstream builds and do not contain these changes.

The viewer inherits its launcher's PATH when starting `bd`; a terminal shell's
PATH may differ. If that launcher cannot discover the installed `bd`, the
existing per-project `environment_command` can name `/usr/bin/env` followed by
an explicit `PATH=...` argument containing its installation directory and the
system tools. Use the command's array form for literal arguments. This is an
optional local configuration, not a fork default; it needs no viewer rebuild
and does not load shell startup files. Confirm the actual spawn error before
changing configuration: a program that never starts cannot diagnose its
tracker's server or metadata.

## Rows and keys

Rows show a three-character marker and title. IDs and child suffixes are hidden;
Enter shows the full ID, and `y` copies it. Search accepts IDs as well as titles.
Each project has its own header; foreign-project rows remain qualified.

| Key | Action |
| --- | --- |
| Up/down, j/k | Select a visible row |
| Right/l | Expand a collapsed branch; otherwise select its first child |
| Left/h | Collapse an expanded branch; otherwise select its parent |
| Ctrl+Space | Set the selected bead as root, including within an existing scope |
| F | Existing focus/restore shortcut |
| Home or H | Restore Current work across all unfinished roots |
| Backspace | Reveal the displayed root’s parent level, keeping the selected bead |
| Space or Enter | Open details; in details, follow the selected relation or focus its pane |
| o | Toggle the selected branch fold |
| b | Switch ownership tree / dependency graph |
| r | Existing ready list and what its work unblocks |
| z | Toggle completed records within scope |
| a | Temporarily show all trees; press again to restore the previous scope |
| v | Cycle Current work, Activity and History |
| V | Cycle configured custom views |
| x | Toggle records excluded by configured rules |
| / or Ctrl+F, n, N | Search, next match, previous match |
| y | Copy the complete bead ID |
| t | Toggle pane preview |
| Ctrl-R | Refresh sources |
| ? | Show current bindings; Up/Down scroll the list |

The default tree is an ownership hierarchy: each project-qualified bead appears
once beneath its actual parent. Blocking dependencies do not become additional
parents or inflate ownership progress. Missing parents leave children as roots;
parent cycles are broken deterministically for display and remain qualified.
Dependency evidence, the existing ready/unblocking list, configured views and
relation navigation in details remain available. `b` opens the full dependency
graph, where the same bead can appear through several relationships. These are
references to the same record, not additional work. The footer prefixes ownership
mode with `Tree`; graph mode retains the existing scope label. `dependencies = true` under `[row]`
can select the graph at startup. `--json` retains the complete acquired
graph rather than changing its contract to a UI projection.

Ctrl+Space accepts the conventional terminal NUL / Ctrl+@ encodings. Use `F` if
your terminal intercepts that combination. Rooting from a ready/configured list
opens the selected bead's tree; Home always restores the default ownership view.
The separate Current/Activity/History scope filter remains available in both
presentations.

Current work includes roots with open, in-progress, blocked, hooked or other
unfinished descendants, retaining ancestry. Activity retains work in execution,
prepared or blocked states and finished work awaiting disposition. History makes
old closed roots reachable. Turning completed work off hides already-completed
leaves within the current scope; selecting one does not pin it in the tree.
Explicit focus and folds survive source refreshes; a selected bead that closes
during a refresh can stay visible until Home or until you hide completed work.
Home recomputes the default scope.

Pane titles refresh even when an external producer has stood down tracker
polling. If no other collection refreshes them, the viewer requests pane
metadata after 30 seconds without asking for another tracker read or changing
focus. Preview content starts at the left edge, preserving indentation from
the source pane itself.

The row at the bottom of the bead list explains the selected marker (for example,
`[~]: in progress`), above the preview divider or shortcuts. Project and summary
selections have no bead status. Tiny terminals prioritize content and shortcuts.
Centered `...` marks overflow; bottom dots share the status row. Sticky project
headings can share the upper overflow row; see the viewport controls below.

Compact fold arrows retain their branch connectors. Indentation is clipped only
when needed for title space and only in complete configured steps, so expanded
and collapsed rows keep the same columns. A one-cell indent retains the branch
connector and leaves folding to the arrows or `o` rather than dropping the branch for an arrow.

## Markers are not database statuses

| Marker | Meaning |
| --- | --- |
| `[ ]` | Open |
| `[~]` | In progress; working only when current execution evidence confirms it |
| `[<]` | Hooked/prepared |
| `[?]` | Blocked |
| `[T]` | Worker finished; outcome/review/validation may still be pending |
| `[A]` | Explicit evidence says awaiting acceptance |
| `[F]` | Current execution failed |
| `[-]` | Current execution cancelled |
| `[x]` | Recorded closed |
| `[!]` | Conflicting state or evidence; inspect details |
| `[S]` / `[P]` | Stored deferred / pinned status |

Activity refines the in-progress marker. Open, hooked, blocked and closed keep
their stored meaning; incompatible runtime evidence is an additional warning.
Missing or stale execution evidence is qualified as activity unknown. A task
ending does not establish success, acceptance or real-backend validation. A
closed bead stays closed even if its claimed execution contradicts it. `[D]`
for documentation is not inferred. Priority is independent of the warning marker.

A parent's activity and descendant completion fraction are independent: claiming
a parent does not claim its children. Progress counts unique beads across the
rendered subtree, including the parent, with recorded closed/pinned states counted
as finished; configured disposable records are excluded from progress counts
even when inspected with the fixture override. It is not a product-validation metric. Effective model labels
replace repetitive task labels where available. Details retain worker identity,
task, attempt, coordinator, child session and the reasoning behind the state.

## Configuration

In `~/.config/beady-eye/config.toml` (all examples here are invented):

```toml
[[projects]]
name = "arkham"
path = "/srv/work/arkham"

[omo.arkham]
task_directory = "/srv/agents/arkham/tasks"
# Existing metadata convention; paths are configurable.
attempt_path = "metadata.qrclipWork.attempt"
dispatch_path = "metadata.qrclipDispatch"
check_path = "metadata.qrclipWork.checked"
freshness_seconds = 120
max_record_bytes = 262144
# Optional: existing attempt-bound readiness object, not a newly required step.
# acceptance_ready_path = "metadata.reviewReady"

[row]
indent = 2
ascii = false
show_ids = false
compact = true
colour_brackets = true # false: normal text colour for [ and ], status colour inside
hide_root_indent = "never" # "single-tree" or "always" removes the project-to-bead step
search_mode = "jump" # "filter" keeps matches and their ancestor context
sticky_headers = "active" # "all" pins hidden project headings at both ends; "off" uses dots
preview_min_height = 6 # content rows, excluding the divider; clamped to leave a bead row

[tui]
refresh_seconds = 2

[fixture_filters.arkham]
title = "Invented disposable scratch check"
created_by = "invented-test-runner"
close_reason = "Invented scratch cleanup"
```

All configured fixture fields must match exactly and the record must be closed.
`title` and `created_by` are required, plus `description` or `close_reason` (or
both). Description provenance can cover tests that close through acceptance as
well as cleanup, without guessing from their close reason. Nothing
is inferred from a loose title substring. Alternatively, opt into a general title
regex rule, independent of stored status:

```toml
[hide_titles]
arkham = '^Disposable'
```

Patterns use Rust regex-lite syntax, are case-sensitive unless `(?i)` is used,
and are rejected at load/reload if invalid or empty. A missing project is also
an error. An unanchored pattern matches anywhere; `^` anchors the start of the
title. Either a regex rule or an exact provenance rule can exclude a record.
These are explicit user rules, not automatic classifications. Exclusion is view-only,
counted and reversible using `x`. Do not confuse these disposable records with
legitimate fixture-development work. No historical tracker cleanup is performed.
`z` only changes completed visibility; it never overrides exclusions. Pure
excluded roots/branches disappear rather than leaving `[fixture hidden]` rows;
an excluded ancestor needed to reach visible work remains as masked context.
The `x` override and footer count remain available. Completed work in the
no-live-agent group follows the same `z` rule as ordinary tree rows.

`colour_brackets = true` (the default) colours the entire three-character status
marker. With `false`, `[` and `]` inherit normal row text colour while the centre
character keeps its status colour. This applies to bracket markers in tree,
graph and ready rows. Selection highlighting is preserved in both modes.
Compact branch connectors touch the marker directly, for example `├─[~]`, without
changing the configured indentation step or open/collapsed alignment.

`indent` controls connector width. Compact nested levels add one alignment cell
so branches descend from the centre of the parent's `[x]` marker; the first
project trunk keeps its existing column. For example, at `indent = 2`:

```text
├─[x] Parent
│  ├─[x] Child
│  │  └─[x] Grandchild
```

`H` also returns to Home from details or the bindings screen. Backspace moves
only one containing root level and preserves the current scope/filter and bead
selection. At the highest root it restores the surrounding forest; with no
focused root it does nothing. If a focused refresh omitted the parent, the viewer
requests it through the ordinary collector, without modifying any tracker data.
Backspace still edits the search query while the search prompt is active.

`ascii` provides font-independent connectors and
`show_ids` can restore IDs when wanted. Width fitting reduces optional fields
and truncates rows. Details use available width and can scroll. Plain Beads works
with no `[omo]` configuration; absent activity data remains explicitly unknown.

### Existing workflow metadata and acceptance

The default mapping reads the following shape (invented values):

```json
{
  "metadata": {
    "qrclipWork": {
      "attempt": {
        "id": "invented-attempt",
        "coordinator": "invented-owner",
        "mode": "delegate",
        "preparedAt": "2026-08-01T09:00:00Z"
      },
      "checked": {
        "attemptId": "invented-attempt",
        "passed": true,
        "checkedAt": "2026-08-01T09:05:00Z"
      }
    },
    "qrclipDispatch": {
      "attemptId": "invented-attempt",
      "taskId": "st_invented",
      "childSession": "invented-child"
    },
    "reviewReady": { "attemptId": "invented-attempt", "ready": true }
  }
}
```

With the default `check_path`, a successful guarded `beads_work check`
publishes `metadata.qrclipWork.checked.reviewReady` in the same attempt-bound
proof. No additional reporting or configuration is needed. The passing
current check puts an in-progress bead in `[A]` as soon as the handoff is
recorded. A delegated worker can still be active (or its execution unknown);
that is separate evidence and does not delay the review marker.
Acceptance closes the bead (`[x]`) and ends live review readiness.
`[A]` reports that a handoff was recorded; the writer still revalidates the
receipt, files and prerequisites when the coordinator accepts.

An explicit `acceptance_ready_path` continues to select an external marker
instead of the nested one and retains its existing completed-task correlation.
Bare booleans, failed or previous attempts'
checks, and missing evidence cannot establish readiness. `[T]` identifies
finished native work without qualified review readiness. Legacy external
marker workflows with check records that omit `attemptId` still require a
check timestamp within the current attempt window.

For a workflow with several current worker receipts, `dispatch_path` may name an
array of receipt objects or an object containing `tasks = [receipts...]`. Nested
arrays are rejected. Details retain each worker's execution record; failures,
conflicts and unfinished workers prevent the aggregate claiming all work is done.
Models are labelled `mixed` when they differ. The viewer never writes this schema
or creates extra worker receipts itself.

## Data flow and limits

The viewer reads persistent Beads rows through read-only CLI calls. On each
snapshot it collects each configured project's referenced native task files,
validating the dispatch against the current attempt rather than choosing a
recent task by title or model. It does not enumerate the task directory.
Duplicate rendered copies share that snapshot's collection. Session IDs are verified from explicitly linked native session headers;
models come from task fields or structured model-change events in linked sessions.

The OmO adapter understands native snake_case task records, including task ID,
parent/child sessions, name, agent type, effective model, status and timestamps.
It is an optional adapter for the existing convention, not a generic requirement
that all Beads trackers store those fields. Native on-disk formats may change;
unsupported or partial records degrade explicitly rather than inventing a state.

Dispatch receipts describe admission time. A receipt saying running does not
outweigh a matching native task that has ended. A configured readiness object must name the current attempt and explicitly
record readiness; a bare old boolean cannot establish `[A]`. Multiple receipts
for one bead retain their worker identities and aggregate their states.
Current-attempt validation, an explicitly pinned child, source freshness and
identity conflict checks qualify task evidence. They cannot guarantee that an
upstream provider never reuses identities. Completed records remain historical
terminal evidence rather than becoming executing work merely because a file is
touched.

Activity follows snapshot refresh cadence (Ctrl-R refreshes now). The configured
poll interval is a gap after a collection completes, not a latency guarantee.
A stopped poll or unreachable tracker limits automatic updates; details expose
source observations and qualifications. Runtime reads are bounded, errors remain
local, and viewing cannot block or authorize an agent's work.

An agent need not own a separate pane. In a configured native integration, a
missing pane alone is not an orphan-claim warning; concrete join conflicts and
stale-claim findings remain visible. Never join a worker to a coordinator's
pane just because they share a project. Existing exact Herdr joins and optional
previews remain available; they are separate from native task outcomes. A known
pane can be focused, while a task without a proven pane still has useful details.

## Validation

Use `cargo test --locked`, `cargo clippy --locked --all-targets -- -D warnings`
and `cargo fmt --check`. The upstream full Nix check additionally covers its
packaging and plugin workspaces. Test inputs must be invented; local task/session
captures and private project data must not be committed.

See [the validation report](validation-passive-activity.md) for the completed checks
and their evidence boundaries. `INTENDED-CHANGES.md` is the agreed design and acceptance checklist. Tests cover
source-to-snapshot correlation alongside renderer and navigation cases; live
installation checks must be reported separately from mocked/PTY coverage.

The [direct ownership fixture](../adapters/omo-work/README.md#direct-launches-stelae-contract-v1)
checks real Beads and `bdi --json --all` during an offline, scripted OmO
session. A coordinator on a direct attempt identifies who owns the bead,
not proof of execution between samples. A successful check alone leaves the
bead open. The viewer can retain historical attribution after acceptance
without reporting an active worker.

The delegated fixture in the same instructions uses real Beads and
`bdi --json --all` with invented host callbacks and observer frames. It
separates coordinator assignment, exact child execution, and coordinator
closure, and rejects an observation for a different attempt. It does not
qualify the native child or live observer transport.

During a transient source outage, the running viewer can retain the
last-known attribution for the same bead and attempt. The footer warns about
outdated attribution, and the bead’s **EXECUTION** details qualify it. The
retained identifiers do not count as current execution, presence, or review
readiness. Fresh evidence clears the warning for that bead; a configured
policy denial is not treated as an outage.

The optional [lifecycle archive](work-integration.md#archive-and-reconnect-contract)
also records material viewer claims. A newer guarded tracker revision in the
archive is a reason to flag the affected bead until its tracker row catches
up. This does not make the archive a source of current execution. The archive
records current worker observations separately from the effective display
state: for a closed bead with an authenticated active worker, it retains the
worker evidence while the bead still displays a conflict.

In this fork, an interactive view with a configured `observation_directory`
for a project it reads refreshes activity from its standing tracker rows on
a one-second background cadence. It does not add tracker polls. A slow
collection can delay a refresh, and an observation that expired before the
viewer could read it is not reconstructed. Without an observer directory,
the ordinary 30-second pane redraw cadence is unchanged. A one-shot view
still records only the snapshot it collected.

## Search, pointer and viewport controls

The Herdr **beady-eye: open** action starts on the configured project that
contains the focused pane's working directory. Other configured projects
remain available in the same viewer. Backspace (including Shift+Backspace)
goes up one level: from a bead to its parent, then from project focus to all
projects. If the launching directory matches no project, the viewer starts
with all configured projects. Explicit CLI scopes are unchanged.

`/` and Ctrl+F open the same editable prompt. Jump mode remains the default.
With `[row] search_mode = "filter"`, edits narrow the displayed rows while
retaining ancestors for context. Up/Down moves the selection without ending
editing in either mode. Enter keeps the result/filter; Esc cancels the current
prompt and restores its previous accepted filter. A nonblank accepted filter stays
visible; reopening search restores its query and exact edit cursor. Clear the query
(Ctrl+A, Ctrl+K) and press Enter to remove it, or press Home/H. Whitespace alone
does not apply a filter.
Full IDs, titles and ordinary case-insensitive text searches remain available.

A leading run of status characters selects **any** of those displayed statuses:
`?~` means blocked **or** in progress. After whitespace, text is matched against
the title: `?~ gateway` means one of those states **and** a title containing
`gateway`. Uppercase derived markers (`T`, `A`, `F`) retain their case and mean
exactly what the row's current evidence displays, including freshness handling.
Use `[ ]` (optionally followed by title text) for to-do work, and `x` for stored closed work; search respects the current scope and completed
visibility. A search does not reveal excluded records; use the explicit `x`
override first. Unknown activity is `?` on the right of a row, separate from the
blocked state marker `[?]` at its left.

A click selects a bead. A click on an already selected parent toggles its fold;
a second click on the same bead within 400 ms opens its details. Alt+click sets
the clicked bead as root (Ctrl+Space remains the keyboard alternative). Ctrl+click
reveals one parent root level and selects the clicked bead, as Backspace does.
The terminal must forward mouse events and the relevant modifier. Sticky project headings are clickable; overflow dots and
the status legend are not bead rows.

`hide_root_indent` names the act of hiding: `"always"` always removes the
project-level indentation, `"never"` keeps it, and `"single-tree"` removes it only
with one displayed project. The former `root_indent` key remains an alias with
its original meaning; existing configurations are not inverted. Use one spelling,
not both. The same rule applies to bead rows, project groups (including trees
with no live agent and unclaimed panes), their children, unread roots, notes and
completed runs. Project groups retain their own expand/collapse marker; global
groups retain their own hierarchy.

`hide_root_indent = "single-tree"` removes the project-to-bead indent when exactly one
project tree is displayed; `"always"` does so for every project. `"never"` keeps
it. Root bead markers then align with the project dropdown column; deeper
trunks still descend from the centre of their parent's marker. This affects
presentation only and does not promote any bead or change ownership.

`sticky_headers = "active"` keeps the current project's name and counts in the
top overflow row. `"all"` pins hidden project headers above and below the visible
content; they join the ordinary list when reached. At tiny heights headers yield
to at least one content row. `"off"` retains a plain top overflow indicator.
The concise selected-status description stays at the bottom of the bead band,
above the preview divider (or above the shortcuts when the preview is hidden).
Bottom overflow dots share that row, and disappear when the end is visible.

Compact right-hand labels use single spaces, place the completion fraction last,
and show unknown activity as `?` or `model · ?`. Details retain the full evidence.
`preview_min_height` sets the minimum preview content rows; a short tree can
leave it more room, and a tiny terminal clamps it to preserve the tree. Delimiter
dragging is not implemented; resizing is controlled through configuration.

## Linked session identity and detail markers

The optional `[omo.<project>] session_directory` is an absolute path to that
project's coordinator session directory. There is no automatic home-wide search.
For example, an invented deployment can configure:

```toml
[omo.arkham]
task_directory = "/srv/arkham/tasks"
session_directory = "/srv/arkham/sessions"
```

A current explicit attempt establishes ownership. A verified, explicitly pinned
worker session can supply its model from the native task or its own sibling
`children/<task-id>/sessions/<task-id>` session directory. The adapter does not
discover an unpinned child from that directory and attribute it to the bead.
Direct work can use its coordinator session identity. Models come from structured
native task records or model-change events in linked sessions; when unavailable,
the viewer shows an unknown model or session ID. One agent may own multiple beads. Explicit native bead, project or
attempt mismatches remain conflicts; archived attempts do not become current.

Session identity verification reads the header only. Model lookup scans linked
session files incrementally for structured model-change events, discarding message
fields; it does not infer ownership or execution from conversation content. Large
or changing files may take several refreshes to resolve. Identity alone does not
establish current activity, success or acceptance.

Compact bead details use the same bracket markers and bracket-colour setting in
the heading and related-bead lists (including PARENT and MENTIONS). References to
loaded beads use their current snapshot state; missing references remain explicit.
Legacy detail rendering remains available with the legacy row layout.

Group disclosure arrows and project headings align with the compact tree
verticals. Nested collapsed beads keep their arrow in the horizontal branch.
Only beads without a horizontal branch use `[ ]▸ Title` (`[ ]> Title` in ASCII).
The arrow occupies an existing separator cell, keeping titles in the same column
as expanded beads; opening the bead removes the hint. Selecting hidden completed work does
not promote its tree into the main section on refresh. Explicit rooting remains
available. Preview rows ignore trailing blank capture padding when deciding
whether content was truncated; genuine clipped text still carries an ellipsis.

Explicitly collapsing a completed parent takes precedence over automatic
expansion used to retain a completed selection. The fold stays collapsed across
refreshes until the user changes it; completed-child visibility still follows `z`.

## Bead-first live agent associations

Current native ownership now participates in the pane join before the snapshot
is built. When Herdr omits an OmO session ID, the collector can recover it from
`herdr --session <name> pane process-info --pane <id>`. This is a read, not an
agent reporting command. It is attempted only for detected OmO applications
without a reported ID, at most 32 panes per Herdr session per collection. The
response must name the exact pane, contain one foreground OmO executable in the
same directory, and carry one safe explicit `--session` ID in argv. Captions,
process names alone, free-text command lines and directory proximity never
establish identity. Existing reported IDs keep priority. Unsupported/malformed
responses leave the pane unlinked rather than inventing a match.

The join matches current-attempt worker/direct and coordinator IDs to unique live
agent sessions in the same configured project. One owner may be linked to many
beads. Native conflicts, closed work, missing attempt context, ambiguous live
sessions, other projects and legacy explicit join refusals are not silently
awarded an agent. Explicit Beads joins retain priority; exact native worker identity supersedes
free-text caption inference. A native worker pane
that disagrees with one requires attention. A coordinator is an additional role,
not a claim that the delegated worker occupies that terminal.

Compact examples use invented identities:

```text
[~] Gateway                 @ model-a · working
[T] Search                  @ coord model-a · working
```

Unicode uses the existing live-agent glyph in place of `@`. The indicator and
role lead the label so they survive narrow-pane truncation. A live coordinator
may own a bead whose worker has finished or whose activity remains unknown;
its terminal state does not change `[T]`, `[A]`, failure, stored status or
acceptance. Fresh native worker activity can still be shown without a dedicated
pane. Idle, waiting or done terminal states remain visible as such.

Details show the linked pane, full agent session, role and identity provenance.
All exact native pane associations are recorded in execution evidence. Preview
and pane-focus actions work directly from the bead: prefer a linked worker,
otherwise the coordinator; with several workers, the first explicitly ordered
current worker supplies the primary preview and the others remain in details.
Changing a selection among beads on one pane reuses the same preview. Shared
primary panes count once in project/tree live-agent summaries. Matched panes no
longer appear in the unclaimed section; that section remains a diagnostic for
sources that cannot be associated safely. Unlinked native work remains visible.

These links require no metadata writes, changes to AGENTS.md, hooks, agents'
reporting duties or pane lifecycle control. Every collection rechecks the live
pane set, so an ended/missing terminal does not stay live through an old link.

## Assignment and execution

Direct OmO launches are unchanged by default. Trusted launchers can explicitly
opt an approved project's fresh session into the same Beads work tool and
Task admission hooks; see the [direct launch contract](../adapters/omo-work/README.md#direct-launches-stelae-contract-v1).
This does not qualify or replace a native execution guard.

`assigned`, `agent_live`, `execution`, and `active` are separate fields in both
JSON outputs. `execution` is `active`, `inactive`, or `unknown`; `active` is
true, false, or null respectively. A fresh running native task for the current
attempt provides active evidence. A terminal task result provides inactive
evidence; stale, missing or conflicting evidence remains unknown. A hooked
`[<]` bead can therefore be active. The Activity scope also includes attention
work; select `active == true` in JSON for the strict execution set.

Compact labels show `active` for proven execution, `idle` for an idle pane,
`coord live` for a busy coordinator, and `owner live · ?` when a busy direct
owner has no bead-specific execution evidence. The role, execution state and
pane state remain independent. A coordinator can be idle while a delegated
worker is active; both facts are shown. Details retain the underlying evidence.

Optionally configure an absolute `runtime_directory` under `[omo.<project>]`,
with `session_directory` also configured, to resolve an OmO session switch in
an existing process. On Linux, the reader checks a bounded registry against the
foreground PID and its lifetime, project task store, a bound native socket and
the session file header. Ambiguous or unavailable evidence leaves the live
session unknown. Canonical provider-reported IDs retain priority. No chat text, agent instructions or tracker writes are used.

### Native status stream

On Linux, configuring `runtime_directory` also enables an authenticated,
status-only OmO `subscribe_sessions` connection where the host supports it.
The subscription selects the coordinator's children, includes workers, does
not attach, and requests no message mirrors, dialogs or effects. A matched
current attempt, task receipt, native task record, child session and parent
identity are required before status can strengthen worker execution evidence.
The host and registry are rechecked, sequence gaps and disconnects discard the
stream projection, and a short expiry forces a fresh snapshot. Where the
connection or credential is unavailable, the existing task evidence remains;
unknown never means inactive. The transport is not supported on other platforms.

The attempt must independently name the same coordinator as the native task's
parent. Stream eligibility is scoped to the project and full bead ID. If the
receipt has no child session, the task file's child alone is not enough to
establish which child the dispatch originally named: a task can be replaced or
continued. Its task status, model and child cannot establish execution,
completion or readiness for that bead. Details say when this link is missing. A disagreement with an
explicit child is a conflict. Connection diagnostics distinguish what the
transport can establish about discovery, credentials, authentication, identity,
protocol and disconnection without displaying credentials or peer messages.

OmO's session lineage and task identity do not independently name a Beads
bead. Direct-owner work therefore remains unknown without an explicit current
attempt-to-task link and matching execution evidence. The native DAG history
and task projections may contain prompt or progress content and are not used
to infer bead assignments.

### Read-only work-record diagnostic

The fork includes a separate Python diagnostic for exported Beads rows. For an
invented project, run `bd --sandbox list --json | python3
tools/work-record-diagnostic.py --project orchard`; add `--task-dir` with that
project's configured native task directory to inspect referenced task records.
It reads standard input and optional task files only; it never calls Beads or
writes tracker data. Raw Beads rows need the explicit project because IDs alone
do not identify a project. Input is limited to 4 MiB and 1,000 rows, each task
record to 128 KiB. The task-file reader requires POSIX no-follow directory and
file operations.

The JSON distinguishes direct attempts, missing or historical receipts,
transitional states, partial records and explicit identity conflicts. A child
seen in a task record is labelled an **unverified observation**, not a bead
assignment or current execution. Flat receipt arrays and `tasks` collections
are examined per worker, with duplicate or malformed identities reported as
ambiguous. Missing records stay unavailable. It neither
reads prompt text for attribution nor claims liveness, execution or acceptance.
Output contains identifiers and should be treated as private local data.

### Worker identity and observed history

If an already-linked OmO Native task record has a valid top-level string
`nickname`, compact rows show it for a live worker, ahead of the optional
model label. Details show the nickname and steering handle separately. A
nickname is a display label, not an identifier: workers can share it, and a
model change does not rename a worker. A multi-worker row keeps its aggregate
label; individual nicknames are available in details.

The field is optional. Stock OmO/Senpi records that omit it and records with an
invalid or blank value keep their existing labels. No OmO patch, observer
change, or new configuration is required.

Delegated rows name the worker model separately from the coordinator model.
The details explain why execution is unknown, and distinguish a finished worker
from acceptance of the bead. The viewer keeps a bounded, in-memory history of
verified worker states it actually observed during this run. It labels earlier
attempts and gives the time each transition was first seen; it cannot reconstruct
unobserved events, and history is lost on restart or eviction. Source timestamps
and observation times are different. History never establishes acceptance.
