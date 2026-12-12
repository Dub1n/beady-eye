# Working on this fork

Read CONTRIBUTING.md and docs/README.md before changing code. This
file supplements their layering, terminology, test and contribution rules.

- Record requested behaviour as grouped checkboxes in the owning limb guide
  linked from `docs/README.md` before implementation; tick only after
  implementation and relevant validation. Do not revive archived roadmaps.
- When a change is complete, update the appropriate proposal in PROPOSED-PRS.md,
  or add a proposal if it has an independent upstream scope. Include extraction
  dependencies, compatibility, tests and remaining merge-readiness work. Read
  its shared contribution gate before preparing any upstream contribution.
- Keep the Viewer, Observer and configuration references current. Clearly
  distinguish fork defaults from optional upstream proposals.
- Preserve the full dependency snapshot for details, JSON and dependency views;
  the default ownership tree is a presentation projection. Identity is always
  (project, full bead ID). Filtering must not mutate tracker data.
- Native task activity is passive evidence, never an instruction to agents or
  acceptance proof. Keep missing, stale and conflicting evidence honest.
- Qualify the Beads Task guard separately for in-process and process-backed
  children. A parent receipt does not prove child guard loading, and guarded
  dispatch is not isolated execution. See `docs/OMO.md` and `docs/ENFORCER.md`.
- When work is blocked, follow [Enforcer blocker triage](docs/ENFORCER.md#diagnose-and-resolve-blockers):
  trace the refusal to its rule and the source of its inputs. Fix the rule if
  it rejects valid work, correct wrong manual data through Beads, or fix
  the producer of wrong automatic data. Preserve legitimate guards and
  verify both the now-allowed case and the case that must still be refused.
  Repeat if the next attempt exposes a different cause.
- If a blocker belongs to another limb, dispatch a prepared Beads assignment
  to that limb with authority to subdelegate within its scope. Use Luna for
  clear, straightforward fixes and Sol otherwise. The original coordinator
  owns integration, verification, and acceptance.
- Use invented data in committed tests and examples. Never commit local tracker
  records, logs, paths, model aliases or screenshots from the user's deployment.
- Use the existing draining PTY driver for terminal tests, window_over for popup
  absence, and bounded traversal helpers. Keep no-process tests in
  tests/never_start_bdi. Never change production defaults under cfg(test).
- Validate changed behaviours, Cargo formatting, tests and clippy. Run the Nix
  contribution checks when available; report unavailable checks explicitly.
  Empty GitHub check results are not a green CI verdict.
- Use the standard `main` checkout by default. Prefer committing straightforward
  one-off changes directly on `main` when they belong there and existing work
  is unaffected. Sync with `origin/main` by fast-forward when safe.
- After committing verified work that belongs on `main`, normally fast-forward
  it into `main` if it was committed on a branch, then publish with a
  fast-forward push. Keep work off `main` if it belongs elsewhere or if there
  is a reason to hold `main` steady, such as conflicts, overlapping work, or
  pending review, CI, or release coordination. Use a regular merge when
  integration needs one and a PR when review, audit, CI, or hosting rules call
  for it.
- Use a branch or separate checkout only for a concrete need, such as isolating
  overlapping edits, running QA or builds separately, or satisfying an
  isolation requirement. Neither is required for routine work. Preserve
  meaningful commits.
  Squash only noisy fixups or a coherent change whose intermediate history has
  no value, never automatically because branches are combined. Rebase unpublished
  work only when useful. Never force-push, rewrite shared history, discard others'
  work or auto-stash it. See CONTRIBUTING.md for fork and upstream policies.
- Do not submit or message upstream without explicit authorization. Upstream PR,
  squash-merge and validation rules remain intact. Keep upstream proposals
  independently reviewable, with upstream defaults preserved unless agreed.
- Build/install the viewer through sh herdr/build.sh. Do not restart or control
  the user's Herdr panes. Reopening the viewer loads the newly installed binary.
- The optional observer lives in adapters/omo-observer. Run
  `node --test adapters/omo-observer/test/*.test.mjs` for changes there; its
  CI declaration is `checks.omo-observer`. Use its README's evidence limits
  before widening source-mode claims. Keep research controls and extra tracker
  polling out of the observer, and distinguish native runs from fixture tests.
