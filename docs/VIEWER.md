# Viewer

## Terminal dispositions

- [x] Expose guarded supersession separately in Viewer presentation and
  filters without changing the stored closed status.

`bdi` is a terminal tree, not a scheduler. It reads Beads and optionally
annotates rows with Herdr and OmO evidence. Short rows omit IDs by default;
details, search and copy use the full ID. Identity is `(project, full bead
ID)` even when titles or tracker prefixes coincide.

## Trees and controls

- **Current work** keeps ancestry for unfinished descendants, including
  under closed parents. **Activity** includes execution and work needing
  attention (prepared, blocked or awaiting disposition); it is not a list
  of busy panes. **History** exposes old closed roots. Use `v` to cycle.
- The ownership tree shows each bead once under its parent. `b` switches to
  the dependency graph, where multiple paths can reference the same bead.
  Display filters do not change the acquired dependency snapshot used in
  details, the ready list and JSON. Progress counts distinct rendered
  subtree members, including the parent; closed/pinned records count as
  finished, not as accepted. Configured disposable records do not contribute.
- Arrows expand/select child and collapse/select parent. Use Ctrl+Space or
  Alt+click to set a root in that bead's workspace, `F` to focus/restore,
  Backspace to reveal its parent (or leave workspace focus), and Home to
  restore Current work. The first click selects a row; clicking an already
  selected workspace or group header folds or unfolds it. A double-click
  that opens details leaves its fold as it was before the pair.
  The Herdr launcher can start focused on its pane's project without limiting the
  collection. Explicit command-line scopes are unchanged.
- `a` temporarily shows all trees; `z` toggles completed work within scope.
  `x` overrides configured exclusions independently of `z`. Exact, configured
  fixture provenance and optional title rules are reversible display filters.
  Refresh preserves selection, focus and explicit folds where possible.
- `h` hides the selected row and its subtree for this Viewer session.
  Shift+H reveals manually hidden rows, marked `hidden`; press `h` on one
  to restore it.
  Restoring a descendant reveals its ancestor path, not its hidden siblings.
  This does not change tracker records or override other filters or folds.
- Enter/Space or double-click opens bead or workspace details. If no pane is
  linked, the preview shows contextual details. A represented workspace's
  tracker error appears on its header and in its preview and details, not
  twice. Global diagnostics appear in the all-workspaces view.
  `/` or Ctrl+F searches titles and IDs; optional live filtering keeps
  ancestor context and keeps the accepted query. For example, `?~ gateway`
  matches either status marker and requires the title text `gateway`.
  `y` copies the full ID, `t` toggles preview, `f` focuses a linked pane,
  `r` shows ready work and `?` shows scrollable help.

See [installation](../README.md#installing-this-fork) and [configuration](configuration.md).
Local plugin builds use `bin/bdi`; a shell's `PATH` is not necessarily the
launcher’s. Check executable discovery before interpreting a tracker or policy
failure. If the Herdr launcher cannot find `bd` on its PATH, the Viewer
plugin also checks `$HOME/.local/bin/bd`. This affects only the launched
Viewer and does not override a `bd` already on PATH. This checkout does not
ship an active `.envrc`; the optional developer template is described in
[Contributing](../CONTRIBUTING.md#getting-a-toolchain).
Opening the Viewer neither installs the writer nor runs a check.
Inside a Herdr session the Viewer can use Herdr's absolute `HERDR_BIN_PATH`
even when `herdr` is not on the pane's `PATH`.

### Optional Herdr startup

- [x] Default the plugin pane to its project without plugin configuration,
  and preserve the Viewer's failure status when the pane prompt closes.

Normal Viewer launches do not start a database. To opt in to restoration on
server startup, use `sh herdr/configure.sh startup /absolute/project [session]`.
This selects a Herdr session and a project-local Dolt server; embedded, proxied
and externally managed stores do not use this route. The hook does not close
or replace panes. `sh herdr/configure.sh private-socket` independently selects
a private change socket for new Viewer panes without redirecting producers.

### Fork settings

```toml
[row]
compact = true
show_ids = false
indent = 2
ascii = false
colour_brackets = true
hide_root_indent = "never"
search_mode = "jump"
sticky_headers = "active"
preview_min_height = 6

[fixture_filters.arkham]
title = "Invented disposable scratch check"
created_by = "invented-runner"
close_reason = "Invented scratch cleanup"

[hide_titles]
arkham = '^Disposable'
```

`hide_root_indent` also accepts `"always"` and `"single-tree"`; the older
`root_indent` spelling is an alias. Use one spelling, not both. To pin hidden
project headers at both ends, set `sticky_headers = "all"`; use `"off"` for
plain overflow dots. Preview minimum height excludes the divider and yields
space to the tree at tiny heights. `dependencies = true` selects the graph
at startup. `search_mode = "filter"` makes editing the query narrow the tree.

Fixture rules require a closed bead, exact title and creator, and an exact
description and/or close reason. All configured fields must match. General
title rules are opt-in regexes and can exclude any status. Neither rule is
a tracker mutation or automatic classification by a word in the title.

## Status, assignment and activity

| Marker | Display meaning |
| --- | --- |
| `[ ]`, `[<]`, `[?]`, `[x]`, `[U]`, `[S]`, `[P]` | Stored open, hooked, blocked, closed, superseded, deferred, pinned |
| `[~]` | In progress; unknown execution may be qualified by `?` at the right |
| `[T]`, `[A]` | Current worker finished; explicit current handoff is ready for acceptance, respectively |
| `[F]`, `[-]`, `[!]` | Observed failure, cancellation, conflict/attention, respectively |

Runtime evidence does not flip a stored open, hooked, blocked or closed
status; contradictions may add a warning. A passing current guarded check
publishes `checked.reviewReady` and can show `[A]` even while a delegated
worker is still active. `[A]` is not acceptance. A worker finishing is not
necessarily success; a failed check remains material. See [Beads](BEADS.md).

For a stored closed bead, a `metadata.qrclipWork.superseded` object takes
presentation precedence and draws `[U]` with the meaning “superseded.” The
Viewer requires the object recorded by the guarded transition, including its
reason, recording time, transition owner and attempt. Stored status remains
closed: the ordinary completed-work toggle (`z`) still controls its visibility,
and `x` searches continue to include it alongside other closed beads. Search
for `U` to select superseded rows.
Supersession does not change dependency, progress or acceptance semantics.

JSON separates `assigned`, `agent_live`, `execution` and `active` (true,
false or null). A busy owner or coordinator pane is not bead-specific
execution. Exact session joins are project-scoped and can link one owner to
several beads; a worker can execute without a pane. Details identify
coordinator versus worker, session, task, attempt and evidence. A nickname or
model is only a label, and sharing either does not merge workers. Preview
prefers a proven worker pane and may use a separately identified coordinator
pane. `off_focus_workers` counts affected beads, not processes.

- [x] Treat a nonempty stored Beads assignee as assignment for unfinished
  work, independently of runtime joins; explain stored assignee, live
  execution and acceptance as separate facts in details.

With a configured observation directory for a project in scope, the interactive
Viewer requests activity refresh on standing tracker rows on a one-second
cadence, without extra tracker polling. Collection can delay it; one-shot reads
record only what they collect. Last-known attribution is qualified, not current
presence, execution or readiness. In-memory history is bounded and only records
observed states; restart and missed samples are not reconstructable. See
[Observer](OBSERVER.md) for native evidence, product archive and trial limits.

## Visual language

Keep work text legible at narrow widths: fit by terminal cells, omit optional
fields first, truncate the tree row, and let details wrap and scroll. Use
indentation, connectors and fold hints for structure; ASCII alternatives,
bracket marks and explicit labels mean colour alone does not carry status or
activity. The marker keeps its own status channel; `colour_brackets` chooses
whether the brackets are coloured too. Do not use the conflict mark as priority.
Preserve selection even when emphasis, theme or `NO_COLOR` changes.

Treat the terminal foreground as a reference, not a guaranteed contrast step.
Use the existing palette roles rather than inventing new inline greys, keep
status distinct from row emphasis, and avoid depending on a theme's ANSI
slot for a semantic difference. [Historical visual-language analysis](archive/docs/visual-language.md)
contains alternative palettes and investigations, not a promise of current
contrast or an active redesign.

## Open work

Workspace interaction and settings:

- [x] Show status symbols in counted groups, with counts in the title.
- [x] Count only quiet trees eligible for display and omit empty groups.
- [x] Make completed rows respect the completed-work filter as soon as their
  new status reaches the Viewer, without losing open descendants.
- [x] Select before folding on click; undo provisional fold changes on a
  double-click and make its interval a global Viewer setting.
- [x] Edit and save global Viewer settings in a comma-opened drawer without
  expanding unset defaults into the file or editing other limbs' settings.
- [x] Confirm the per-workspace OmO observation toggle from workspace details.
- [x] Keep local `bd` discoverable when the plugin entry is a standalone Viewer binary.

Click a row to select it, then click it again to fold or unfold it. A
double-click opens bead or workspace details without leaving behind a fold
change. Change the click interval or other global Viewer preferences with
`,`; the [settings reference](configuration.md#editing-viewer-settings-in-the-terminal)
explains how to save or discard the draft.

On a workspace details page, `m` asks whether to enable or disable live OmO
observation for that workspace. Enter confirms; Esc cancels. This edits
`observe_omo` in its existing `[[projects]]` entry (on by default), without
installing an observer or changing stored Beads ownership. For a workspace
found by directory discovery alone, add an explicit project entry before
setting a workspace preference.

If a standalone install replaces the plugin's `bin/bdi` wrapper, Herdr
still applies the same project focus, optional changes socket, and local
`bd` lookup when opening the pane. It runs the selected binary, not an older
`bin/bdi-real` left beside it.

- [x] Sync Herdr cold-start setup and CLI discovery without changing the shared standalone build or starting services.

Workspace navigation and row presentation:

- [x] Document hidden-row restoration, combined status and title search,
  workspace diagnostics, and in-session Herdr CLI discovery.
- [x] Align counted warning groups with bead markers and make header clicks fold/unfold.
- [x] Scope rerooting to the selected workspace; keep global diagnostics at all-workspaces level.
- [x] Show a represented workspace's read failure on its header and in details, without a duplicate global row.
- [x] Use the preview for details on rows without panes; open workspace details with Enter or double-click.
- [x] Hide and reveal rows without changing tracker data or losing the ancestry of visible rows.
- [x] Diagnose the local project read failure and either repair the Viewer or hand off the external cause.
- [x] Read legacy direnv plain-text status without treating an unapproved hook as approved.
- [x] Let the checkout's approved direnv hook load local settings without Nix.
- [x] Make this checkout's developer hook opt-in and verify a default Viewer read without it.
- [x] Let the Herdr Viewer find a user-installed `bd` when its launcher PATH has none.
- [ ] Extend workspace details beyond read diagnostics when useful project facts are identified.

Observed tracker journal history:

The selected bead’s **Received Tracker History** section is separate from
its current tracker row and native activity. It lists supported state changes
received during this run, oldest retained first. The operation is the one
Beads reported: an `update` carrying an open issue is not relabeled `reopen`.
The tracker revision, when supplied, is the issue’s `updated_at`, not the
journal sequence number or event timestamp. Comments and dependency events
are not state-history entries. Sequence numbers need not be consecutive;
a gap is not a count of missed state changes.

- [x] Keep ordered post-images received from the watch socket, including two
  updates to one bead before a single freshness line closes the answer.
- [ ] Show selected-bead history and its retention limits separately from
  current state and native activity. Never reconstruct missed frames from an archive.

- [ ] Make related beads in details clickable and let details open when the
  target does not match current tree filters.
- [ ] Investigate a lost bead/pane association after abort; distinguish an
  unavailable source from a broken binding.
- [ ] Design explicit assign/edit/start actions only as separate authorized
  writes. Investigate interactive preview only with current-target and
  input-routing guarantees; neither belongs in passive viewing by default.
- [ ] Review source, PTY/narrow-width and installed Herdr coverage separately;
  reconcile the guide and upstream extraction plan before fork delivery. See
  [historical validation](validation-passive-activity.md) and [proposal index](../PROPOSED-PRS.md).
