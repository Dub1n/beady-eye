# Contributing to beady-eye

Thanks for looking. [README.md](README.md) says what `bdi` is for; this says how
to work on it.

## Working notes

`bdi` joins a beads tracker to a herdr session and draws one tree of work per
root, annotated with the live agent on each node. It writes in two ways. `bdi bd`
is the command that whatever showed a person a question calls to carry their
reply to the right tracker: it passes `bd human respond` through to carry an
answer, `bd defer --until` to put a bead off until a date the person chose,
and `bd comments add` to put their words on a bead. Gates is a writer fed by
GitHub, the clock and other trackers: `bdi gates` settles a gate once GitHub says its pull request
has merged, closed, or left draft, its issue has closed, its workflow run has
succeeded or been skipped, or its repository has published a release, closes a
timer gate at its deadline, and closes a bead gate once the bead it awaits has
closed. Every other bd
command line `bdi`
spells is a read, and `collect/` spells all of them.
[Reading a tracker is not leaving it alone](docs/design.md#reading-a-tracker-is-not-leaving-it-alone) has the
measurements.

## What beady-eye owns

- `bdi`, the terminal view that joins a beads tracker to a herdr session.
- The reading side: which `bd`, `herdr` and `gh` command lines it spells, and
  how it parses what they print.
- `bdi bd`, which carries a person's reply to the right tracker: their answer
  to the bead that asked, the date they chose to defer a bead until, or their
  comment on a bead.
- Gates, which settles a gate:
  it re-reads the pull request from GitHub, closes the gate on a merge, and
  on a close without one tells the beads the gate holds back. A gate on an
  issue, a release or a workflow run closes once the issue closes, a release
  is published, or the run succeeds or is skipped. A timer gate closes at its
  deadline, and a bead gate closes once the bead it awaits closes, in any
  tracker the config names.
- The model that joins the two sources, including the anomalies where they
  disagree, and the words and colours `bdi` draws.
- The `bdi` configuration format: `[[badges]]`, `join.pane_key` and the rest.
- The `herdr-plugin.toml` that installs it as a herdr plugin, and the releases
  published to crates.io and GitHub.

## What it does not own

- **Beads.** The tracker, its schema and its commands belong to the beads
  project. `bdi` reads from it, and a change to what `bd` prints is asked of
  beads.
- **herdr.** Panes, agent detection and agent status belong to the herdr
  project. `bdi` draws what herdr reports.
- **Every other write to a tracker.** `bdi` never creates a bead, and it
  writes only through `bdi bd` and by settling gates. `bdi bd`'s
  `human respond` records a person's answer and closes the bead that asked, its `defer` puts a bead
  off until a date, and its `comments add` puts a person's comment on a bead.
  Settling a gate closes it or
  comments on the beads it holds back. Whoever runs `bdi` does
  everything else with `bd`, creating the gate included.
- **How agents are organised.** `bdi` knows no roles, orchestration model or
  skill names. A convention a setup keeps in bead metadata is named in the
  user's config and drawn without interpretation.
- **A user's deployment.** Their tracker, its server, their config and their
  data live with whoever runs `bdi`.

## Reporting a bug, or proposing a change

Open a [GitHub issue](https://github.com/CodeForBreakfast/beady-eye/issues).

A security bug is the exception. Those go through [SECURITY.md](SECURITY.md),
because an issue publishes the flaw before there is a fix.

## Getting a toolchain

The flake supplies all of it:

```console
$ nix develop
```

That gives you `cargo`, `rustc`, `rustfmt`, `clippy` and `rust-analyzer`, plus
the `mutation-test-this-change`, `check-before-push` and `conventional-subject`
commands. If you prefer automatic activation with [direnv](https://direnv.net),
copy `.envrc.example` to `.envrc`, review it, and run `direnv allow`. The
active file is ignored; ordinary checkouts do not need direnv approval for
the Viewer. If you opt in, the Viewer treats the active hook like any other
project's hook.

Without Nix, use an installed Rust toolchain. `cargo build` and `cargo test`
work with either setup; the full Nix contribution checks require Nix.

`plugin/` is the Claude Code plugin's TypeScript workspace, and the dev shell
gives `bun`, `biome` and `tsc` for it. `nix flake check` runs its typecheck,
lint and tests. After changing `plugin/bun.lock`, the fixed-output hash of
`pluginModules` in `flake.nix` changes too: set it to `pkgs.lib.fakeHash` and
copy the hash the failed build reports.

## Tests

Unit tests live in `#[cfg(test)]` modules inside the file they cover; `tests/`
holds the integration tests, which either link the library or run the built
binary. Each top-level file there is a binary of its own and costs a link, so
a test that never starts `bdi` and sets no environment variable is a module of
`tests/never_start_bdi/` instead. A test that reaches a module no test has reached before needs that
module opening up in `src/lib.rs`, which says why. Fixtures under
`tests/fixtures/` are faithful captures of what `bd list`, `bd query` and
`herdr agent list` put on the wire.

**Only invented examples go in this repository.** Every example it carries — a
fixture, inline test data, a sample config, a worked example in the docs — is
made up. Never a real capture: no real pane id, working directory, session name,
host, bead description, client or project. A real value that looks harmless is
still a real value.

That needs saying because capturing is how this project tests, and a capture
brings whatever was on the wire that day along with it. So invent the ground
first and capture against that. `tests/fixtures/` and the docs' worked examples
share one invented vocabulary; extend it rather than starting a second.

### Terminal tests

A pty test drives `bdi` through `tests/terminal/driver.rs`, which drains the
terminal on a thread of its own from the moment `bdi` starts. So never read the
master yourself, and never take a test's silence as a licence to stop draining.

Stopping is a deadlock rather than a delay. A `bdi` blocked in `write` cannot
finish exiting, and a process that cannot finish exiting is never reaped — so a
wait for it that stops reading in order to wait is each side waiting for the
other, and it does not end.

An absence assertion has to name the thing whose absence it means, and on this
screen that is rarely a bead's id. The bead window is drawn from the
*selection* rather than from the bead it was opened on, so a screen that
wrongly kept a window up after a collection draws it over whatever the
selection landed on and under that bead's name — and a test looking for the
opened bead's title to be gone finds it gone. It executes the line it is about,
cannot observe it, and passes. What says a window is up is `window_over`
answering at all, and what says *which* bead it is over is the id it hands
back.

## Before you push

```console
$ check-before-push
```

`nix flake check` is every check CI makes against the tree: the build and the
tests, `clippy -D warnings`, `cargo fmt --check`, a `cargo package` verify, and
the repository's own tree scans. `check-before-push` runs it, and refuses a dirty
tree first. That refusal matters — the check reads the git index, so an
uncommitted file is not in the source it checks, and a green result would not
have compiled it.

A check in the flake's `checks` output is a check CI runs, and nothing runs that
is not there. Adding one there is how you add one.

**Green here is not all of CI.** One job never reads the tree: `conventional
subject` reads your pull request's title, and a title is nowhere in the source a
flake check can see. The next section is that job's rule.

Once it is pushed, `read-ci-verdict [<commit>]` says whether CI passed for it,
and `read-ci-verdict --help` says why an empty answer from `gh` is not one.

## Working on this fork

This single-maintainer fork uses the standard `main` checkout by default. Sync
it safely to `origin/main` with a fast-forward only when existing work is
unaffected. Publish verified commits directly with a fast-forward push and keep
useful history. The validation requirements above still apply.

Use branches/worktrees for overlapping work, isolation, QA/CI/builds or review.
Integrate with a fast-forward or regular merge to preserve meaningful commits.
A pull request is optional when useful for review, CI or audit, or required by
hosting rules. Squash noisy fixups or a coherent change whose intermediate
history has no value; combining branches does not itself call for a squash.
Rebase unpublished work only when useful. Never force-push, rewrite shared
history, discard others' work or auto-stash it.

Use the conventional subject rules below for retained fork commits and PR
titles. For a regular merge, describe the integration in its commit message;
for a squash, the PR title and body become the commit subject and body.

## Opening an upstream pull request

Upstream contributions still reach `main` through a pull request, squash-merged.
Follow the [shared readiness gate](PROPOSED-PRS.md#contribution-requirements-and-shared-readiness-gate)
and obtain explicit authorization before submitting or messaging upstream.

**The title becomes the commit subject.** It is the only line of your branch that
upstream `main` keeps. The branch commits are squashed away but remain
reachable on GitHub after the merge, so they are read as well. CI refuses a
title that is not a conventional commit:

    type(scope): description

- **type** is one of `build`, `chore`, `ci`, `docs`, `feat`, `fix`, `perf`,
  `refactor`, `revert`, `style`, `test`. A `!` before the colon marks a breaking
  change, and [README.md](README.md#status) says what that does to the version.
- **scope** is optional, and closed: `collect`, `app`, `model`, `view`, `tui` —
  the five layers under `src/` — plus `ci`, `flake`, `docs`, `tests`, `deps`.
  Leave it out rather than coin one; a new scope is a change to the check.
- **description** is lower case, in the imperative, and has no full stop. It has
  to finish the sentence *"If applied, this commit will …"*, so `draw a bead id
  in its status colour` rather than `draws`, `drew` or `drawing`. An acronym or a
  name keeps its capitals: `GitHub`, `CI`, `NO_COLOR`.
- **72 characters**, counting the whole title.

Get the same verdict CI will give, before you open anything:

```console
$ conventional-subject 'fix(view): draw a bead id in its status colour'
```

**The body becomes the commit body.** Say what changed in the subject and why
in the body, in a sentence or two; the diff already says how the code does it.
A subject carrying the reason wraps in `git log --oneline`, blame and bisect,
where readers need the change rather than its argument.

## Where things are

`src/` is five layers:

- `collect/` runs `bd` and `herdr` and parses what they say.
- `app/` decides what each tracker is asked for and keeps what came back
  between asks — `tracker.rs` is one project's read, `collection.rs` the
  standing set of them.
- `model/` joins the two into a snapshot: the tree, its badges, and the anomalies
  where the two sources disagree.
- `view/` turns a snapshot into rows and draws them — `forest/` is the
  scrollable tree, `draw/` the widgets, `phrase.rs` every word `bdi` shows.
- `tui/` runs the loop and owns the terminal.

`docs/design.md` is the spec — a starting point rather than gospel, deviated from
as the project learns. `docs/plans/` holds the implementation plans written
against it.

Four rules the project was designed under, and a change should keep:

- **Terminology comes from beads or herdr.** Don't invent a word where either
  project has the concept. Where both are silent, coin one and add it to the
  terminology table in `docs/design.md` marked *coined*.
- **No coupling to any agent workflow.** `bdi` knows nothing about how agents are
  organised — no roles, orchestration model or skill names. A convention a
  setup encodes in bead metadata is named in config (`[[badges]]`,
  `join.pane_key`) and drawn without interpretation; anything that needs to
  know what a metadata key *means* belongs in config rather than in the model.
- **The key is `(project, id)`.** Bead prefixes are per-tracker and uncoordinated.
- **Degrade, never disappear.** An unreachable tracker, a filtered tree, an
  orphaned dependency — each is reported rather than silently dropped.

## Licence

`beady-eye` is [Apache 2.0](LICENSE), and under section 5 of that licence a
contribution you submit is under the same terms unless you say otherwise.
