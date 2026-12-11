# Compact trees and passive OmO activity

This fork keeps beady-eye's tree interaction and adds compact rows, explicit
scope navigation and optional read-only native task correlation. The upstream
watcher and explicit write subcommands remain separate capabilities. Opening the
viewer does not start gates, mutate a tracker or require agents to register.

## Installation

Register the [optional observer](../adapters/omo-observer/README.md) separately
from the [work writer](work-integration.md). Build and verify one local
release as described in [local work distribution](local-work-distribution.md).
Starting `bdi` does not activate the writer or change its project policy.

## Workspace navigation

The Herdr entry starts focused on the pane's project while retaining the other
configured projects. Backspace moves out one root level or from a workspace
to all workspaces. Ctrl+Space or Alt+click roots the selected bead within
its workspace. Click a workspace or warning group heading to fold it;
Enter or double-click opens bead or workspace details.

Warnings show their count at the fold marker. A represented workspace's
tracker error is shown on its header and in its details rather than
duplicated in the global error group. The preview shows pane output when
available and contextual details otherwise. Press `h` to hide a row and
Shift+H to reveal hidden rows, then `h` on a revealed row to restore it.
Hiding changes only the current Viewer session, not tracker data.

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
not a potentially different `bdi` on PATH. Reopen an existing viewer pane
after rebuilding; the process already in the pane does not update in place.
Standalone installation:

```sh
cargo install --git https://github.com/Dub1n/beady-eye --locked
```

This installation needs no additional agent instructions. Existing upstream
Homebrew/crates.io/releases are upstream builds and do not contain these changes.

### Restore after WSL or Herdr restarts

If `bd` is missing from PATH and `$HOME/.local/bin/bd` is executable, the
Viewer launcher appends that directory without sourcing shell profiles.
Inside a Herdr session, BDI uses the absolute
`HERDR_BIN_PATH` supplied by Herdr for agent discovery, even if `herdr` is not
on PATH. Per-project Beads environments still take precedence for tracker reads.

To restore a project-local Beads SQL server before launching Herdr or OmO, use
the optional wrapper from the beady-eye checkout:

```sh
sh herdr/with-beads.sh /absolute/path/to/ferry herdr
sh herdr/with-beads.sh /absolute/path/to/ferry omo
```

Arguments after `herdr` or `omo` are forwarded unchanged. The wrapper checks
`bd dolt status` for the specified already initialized tracker and starts it
only if Beads reports a stopped project-local server. Embedded, proxied,
shared and externally managed stores do not use this wrapper. If startup fails,
the wrapper reports the failure rather than launching against a down tracker.
Opening BDI normally remains passive and never calls `bd dolt start`.

For automatic **Beads and BDI** startup with an enabled Herdr plugin, opt in
for one exact session. From a checkout of the fork (or the installed plugin
directory), run:

```sh
sh herdr/configure.sh startup /absolute/path/to/ferry default
sh herdr/configure.sh private-socket
```

The two commands are independent. Setup requires `jq` and an installed or linked
plugin. `startup` resolves the exact named Herdr session (`default` if omitted);
the session must already exist. `private-socket` uses
`${XDG_STATE_HOME:-$HOME/.local/state}/beady-eye/runtime/changes.sock` unless
given an absolute socket path. It creates or verifies an owner-only parent
directory and affects new plugin panes only. For a standalone viewer, use
`--socket` or `[changes].socket` as before. Point notification producers at the
same socket; opening a listener doesn't install a producer.

Setup stores one-line files under the directory printed by `herdr plugin
config-dir dub1n.beady-eye`: `startup-project` and `startup-socket` for the
startup hook, and `changes-socket` for new plugin panes. It never rewrites the
global BDI config, and refuses to replace a setting with different contents.
Remove `changes-socket` to return new plugin panes to their normal socket
selection.

On the next **server** start (not a client reattach), the hook starts that
project's Beads service if needed and opens BDI in a new unfocused tab.
It skips an already running linked viewer in that project. It does not type
into or close an old tab or shell restored by Herdr. Missing opt-in files
leave normal plugin behavior unchanged; to disable the hook, remove both.
Inspect hook failures with `herdr plugin log list --plugin dub1n.beady-eye`.
For an installer regression check without starting either service, run
`sh herdr/test-startup.sh`.

#### Read the warnings separately

- **Failed tracker read:** expand the group to see the project and the cause.
  “Dolt server unreachable” means `bd` ran and could not connect; it doesn't
  imply tracker corruption. Run `bd dolt status` in that project and use
  `bd dolt start` only for a Beads-managed local server. A PATH or execution
  warning instead means BDI could not start `bd` in the project's environment.
- **Herdr discovery failed:** a failed CLI launch, failed session-list command,
  and unreadable response are distinct from Herdr reporting no agents. Check
  the executable and `herdr session list --json` in the launch environment.
  Bead rows can still load without agent annotations.
- **Polling for changes:** this refers to BDI's notification socket, not
  Herdr or Dolt. If `XDG_RUNTIME_DIR` names a directory that disappeared
  after WSL stopped, restore the login runtime directory or point BDI and
  its notification producers at the same private socket path:

  ```toml
  [changes]
  socket = "/home/example/.local/state/beady-eye/changes.sock"
  ```

  Reopen BDI after changing the socket path. A startup error on the normal
  terminal screen names the path and reason; polling keeps tracker reads
  working without push notifications.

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

`reviewReady` is read only if `acceptance_ready_path` names it. `[A]` requires a
matching completed native task, an attempt-bound readiness object and a passing
current check. A bare boolean, a previous attempt's check, a failed execution or
a missing check cannot establish readiness. If an existing workflow has no such
readiness signal, the correct display is `[T]`; do not add agent reporting work
just to make `[A]` appear. Where the existing check format omits `attemptId`, its
check timestamp must be within the current attempt's preparation/observation
window. Explicit attempt IDs are preferred evidence.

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


## Search, pointer and viewport controls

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
