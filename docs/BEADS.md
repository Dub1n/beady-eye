# Beads

Beads is authoritative for stored work, hierarchy, dependencies, status and
assignee. The optional work writer stores attempt, dispatch, check and acceptance
records there. OmO owns task results and session ancestry; Herdr owns panes.
Neither source replaces a tracker fact. Identity everywhere is project plus
full bead ID; exact guarded calls also bind the canonical checkout and store.

## Read, join, and write boundaries

`parent-child` is the ownership hierarchy; `blocks` points from the waiting bead
to its prerequisite. The waiting tracker owns a cross-project edge. Prefixes
are routing hints, not unique identifiers; missing or ambiguous targets stay
visible. Mentions in a description are not dependency edges. Distinguish
stored `blocked`, computed not-ready, and a blocked Herdr pane waiting on a
prompt. A parent, a prerequisite and a native parent session are different
links. A regular `bdi` read uses the configured project's environment and
shows failures without falling back to an unrelated tracker.

“Read-only” describes intended tracker operations, not a promise of zero
filesystem or subprocess activity: even the engine's open or older CLI
versions may cause incidental effects. Prefer an offline export when no
tracker open is acceptable. See [historical measurements](archive/docs/design.md#reading-a-tracker-is-not-leaving-it-alone)
and [configuration](configuration.md). The [coordinator export](COORDINATOR.md#planning-and-inspection)
and the guarded writer use different, narrower contracts than normal viewing.

Upstream `bdi bd` passes through specific user answers, deferrals and
comments; `bdi gates` settles configured waits on GitHub, time or other beads.
Those explicit writers are not the optional work writer and do not create
accepted ordinary-work proof. See [writing back](../README.md#writing-back).

## Guarded work records

| Fact | Meaning |
| --- | --- |
| Prepared attempt (`qrclipWork.attempt`) | Exact scope/coordinator and prerequisite evidence; not execution |
| Native dispatch (`qrclipDispatch`) | Observed routed admission/result for that attempt; not a heartbeat or child guard proof |
| Check and review-ready (`qrclipWork.checked`) | Recorded result/handoff for the current attempt; not acceptance |
| Accepted proof and closure | Writer-verified evidence and reviewer decision; closure alone is not that proof |

`beads_work` is the optional public entry for `create`, `edit`, `note`,
`prepare`, `check`, `accept` and explicit `recover`, within operator policy.
Read `show`, `packet` and `limits` for the exact work and contract versions.
Direct work can have no Task receipt. Delegated work needs its own prepared
marker, current attempt and actual preparing session. Check and acceptance
revalidate scope, evidence and prerequisites at the guarded transition. A
stopped-owner attestation is not a stop command. A stale pane, deferral expiry,
native completion or passing check alone does not release a dependency.
A closed gate contributes its bound terminal fact, distinct from accepted
ordinary work. See [work integration](work-integration.md) and [Enforcer](ENFORCER.md).

Guarded preparation records the claiming session in the same update as the
attempt's assignee. The Viewer can identify that owner from a matching current
attempt as soon as the project is configured, without an `[omo.<project>]`
section or Observer. Creation is not a claim. A worker or pane is linked only
with separate matching evidence; neither ownership nor a busy pane proves
execution. Configure the [optional OmO sources](OMO.md) if you also need live
worker evidence that Herdr cannot report on its own.

The read-only work-record diagnostic (`tools/work-record-diagnostic.py`) takes
exported rows on stdin, explicit project scope and optional referenced task
files. It bounds input and reports stale, missing, duplicate and mismatched
records per worker; an unpinned native child is not an assignment. Its
identifier-bearing output is private. An audit does not repair or reclaim work.

## Open work

- [x] Show the recorded owner of a current guarded claim independently of
  Observer configuration, worker execution, and pane availability.

- [x] Add explicit guarded ordinary cancellation and supersession. Preserve
  attempt history and use normal Beads closure without acceptance proof.

- [ ] Decide whether newly created children must reopen a completed parent and
  how its owner would be handled. Do not infer authority or auto-reopen.
- [ ] Validate real-store concurrency/transition guarantees and audit missing
  records by operation and mode before adding stricter guard requirements.
- [ ] Apply an exact prerequisite revalidation and dependent acceptance only
  when there is a genuine separately checked and accepted candidate, fresh
  proof and the authorized actors. Do not substitute identities.
