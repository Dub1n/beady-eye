# Observer

- [x] Discover the default local OmO task store for configured workspaces,
  with a per-workspace opt-out and no automatic Observer installation.

The **Observer** is the observation limb, not a scheduler or proof writer.
Three similarly named surfaces have different sources and outputs:

| Surface | Observes | Produces |
| --- | --- | --- |
| Observer (including the optional [OmO observer adapter](../adapters/omo-observer/README.md)) | Qualified native task and session identity, presence and execution | Bounded, expiring frames and admission continuity for real `bdi` reads |
| Upstream Beads watcher (`bdi watch`) | Tracker rows, dependencies, readiness, freshness and optionally journal events | A shared read cache and Unix-socket notifications; no pane or native liveness |
| Independent trial watcher/recorder | Its own scoped pane and data samples | Private reference observations, missed/partial slots and comparison material; not Viewer evidence |

## Native observations

Publication is optional, prospective and bounded: install the adapter before
new guarded dispatches, use the same canonical project/task directories on
both sides, and verify the actual source mode. An admission joins dedicated
guard metadata with the actual native result. A fresh worker baseline, not the
admission, proves sampled presence or execution. A matching retained admission
can identify a settled worker only with the proper run-generation binding.
Unsupported capabilities, policy denial, ambiguous identities and expired
frames do not become live claims.

The Viewer can also read explicitly linked task and session records and,
on Linux, use an authenticated status-only child stream where supported.
Gaps, disconnects and stale identity invalidate the stream projection; a
valid independent source can still contribute. Native task IDs are store
scoped and a child can change without a new task ID or run epoch. Do not
infer the original child from a later lookup, age, nickname, pane or prose.
An explicit disagreement is a conflict, not an opportunity to pick a source.
No conversation, prompt or raw tool output is collected for attribution.

## Upstream Beads watcher

`bdi watch` normally holds all configured projects as last read. A client
sends `watch`, `watch PROJECT`, `watch PROJECT FULL-ID [AGENT-SESSION]`, or
`watch-all PROJECT` (includes closed beads for that project). It receives
an initial view and change lines as newline-delimited JSON; `alive` is sent
every 20 seconds, and `freshness` tells whether tracker data is current.
Read-through `bdi` clients fall back to their own collection if the watcher
is unavailable. Producer socket hints trigger rereads; they are not stored
facts or instructions. Snapshot sampling can coalesce intermediate tracker
states. See [watcher setup](configuration.md#running-the-watcher) and the
[historical detailed wire contract](archive/docs/design.md#watching).

The native **Beads events journal must actually be enabled and readable** in
the tracker for journal-backed transition coverage. `events_journal = true`
in bdi configuration requests reading; it does not enable journaling in Beads.
Journal enablement changes the source and requires separate approval. Journal
availability is not currently guaranteed: without a verified journal, retain
the limitation and do not assume every mutation, its actor or its sequence was
seen. A healthy watcher header is not evidence that a writer kept the journal.
Use the [staged trial preflight](coordination-trial.md#gate-a-journal-backed-trial)
to prove one exact writer event on the active store replica and branch, then
verify the Viewer is reading that watcher before scoring. The watcher does
not replay pre-subscription history; retention, gaps and its initial tail
position limit coverage. The journal is not an OmO execution log.

To verify Viewer retention, send two journal updates to the same full bead ID
before one freshness line, using an isolated tracker. Inspect the pinned
Viewer: the current row must show the newer state and the selected bead's
tracker history must show both received post-images in order. Seeing both
frames on a second socket proves watcher delivery to that socket, not Viewer
receipt. Seeing only the final snapshot in the archive proves neither loss
nor retention in the Viewer.

On a disposable Beads 1.3.4 store, the installed Viewer showed both
post-images in order in **Received Tracker History**, while the tree showed
the final title. The hosted `beads_work edit` canary separately proved
writer-to-watcher delivery. Its journal actor was the guarded edit
reservation, not the session that invoked the tool. Neither result proves
nested worker liveness or the latency of native activity fields.

## Product archive versus trial reference

The optional [lifecycle archive](work-integration.md#archive-and-reconnect-contract)
can contain two distinct records: the writer's confirmed guarded tracker
mutations and real `bdi` Viewer observations from its actual collected/projected
snapshots. The latter record initial/material claims and coverage changes, not
every repaint or necessarily every row visible in the viewport. Keep current
native worker evidence separate from effective display claims (for example, an
active worker on closed work may produce a conflict). A Viewer archive is not a
screen recording, sealed acceptance evidence or a complete tracker journal.

Compare tracker facts only at the same revision; compare worker facts against
independently qualified task/session evidence. `node tools/audit-replay.mjs`
compares the retained mixed JSONL; missing or ambiguous pairs are coverage
gaps, not agreement or disagreement. On reconnect, past attribution may be
marked as last known. A newer guarded revision can flag a stale bead, but
absence from the archive cannot prove no external writer changed it.

Use the [independent trial recorder](coordination-trial.md) to sample or
corroborate evidence without controlling the pane. The visible and queried
targets and their capture times can differ. Keep its files separate and private.
Start with a private output directory and an independently pinned Viewer
binary. Bind the project and full bead ID, the actual native Task route and
the Viewer generation. Capture the running terminal and retain bdi's own
projection records separately. A later scoped read must bind the same
generation; it does not change the target displayed in the pane.
**No backfill:** never reconstruct `bdi` observations from trial, writer or
journal data, or infer what happened between retained samples. Adjust trial
timing only when the trial missed an actual `bdi` observation. If normal `bdi`
failed to read a valid frame or project it correctly, diagnose the product path;
changing the trial schedule is not a product fix. If neither source observed the
interval, report it as unknown. A scheduled slot is not a successful read and
a reported gate blocker is not progression to the next gate.

## Open work

The December 9, 2026 disposable run with the corrected native task-record
directory completed both process-backed `host-session` tasks and independently
verified both tracker closures. Five exact tracker revisions paired with
Viewer archive rows; their stored status and assignee agreed. The first
authenticated active child sample preceded the first active Viewer projection
by about 26 seconds. The actual child terminal showed working and finished.
The grandchild's qualified samples showed idle/inactive, but its Viewer row
never progressed beyond the stored open snapshot during capture. Neither
bead's ready-for-review or closed state was observed in the Viewer in that run.
This establishes missing projection coverage, not a wrong value on a matched
revision. The independent samples do not qualify a grandchild active claim,
and the structured Viewer archive does not record the Evidence detail text.

The follow-up kept the same trial cadence and enabled the optional guarded
writer hint documented in [Work integration](work-integration.md). Both closed
states reached the real details panels before the ordinary fallback poll. The
Observer's immediate post-admission read retained an authenticated active
sample for the grandchild, but the Viewer did not show grandchild execution as
active. Neither bead showed review readiness. The terminal captures corroborated
both coordinator identities, instances and models and rendered Evidence about
missing dispatch metadata before a link was available. That does not qualify the
active worker's Evidence line. Closure, completion, readiness and live presence
are separate claims.

A same-cadence repeat recorded the continuous project subscription and each
terminal's Viewer archive separately. All 27 journal events for the two beads
matched their source post-images. This time the Watcher emitted distinct
checked current rows, and both details panels showed `[A]` and then closed.
Neither selected terminal regressed from closed. The child detail showed its
closure even though the terminal's tree-based audit omitted the final closed
revision. The real terminal is the evidence for that observation; do not add
the revision to the archive after the fact. The repeat again had an
authenticated active grandchild sample without an active Viewer projection,
so the readiness and closure results do not resolve the activity latency gap.

A taller details capture, without a timing change, exposed the rendered
guarded-admission match, authenticated worker baseline, and native completion
limit for both generations. In that run the first confirmed receipt-bearing
tracker revision for the grandchild was only observed after native completion.
The timestamp embedded in receipt metadata precedes the commit and is not a
visibility bound. That run cannot establish current grandchild execution after
the receipt became available.

In the December 11, 2026 repeat, the exact receipt route delivered the
first-generation binding about 355 ms after the writer archived the
successful update, before the first retained authenticated active sample.
The selected Viewer rendered working and later closed. The grandchild's
authenticated active sample was 428 ms before native completion, but no fast
binding for it appeared on the project wire and its first receipt-bearing
ordinary row arrived after completion. Its selected Viewer rendered awaiting
acceptance and closed, but not working. All 27 scoped journal events matched
their source post-images. The parent's checked revision reached the journal,
but not as a distinct current row on that wire; no live readiness claim is
made for it in this run.

The same repeat exposed a brief first-generation conflict: a later admission
for the same dispatch rewrote its initially absent child identity after the
child session appeared. Frame and cache comparisons treat the original child
as part of dispatch identity. The Observer now preserves that original value
on duplicate wakes without relaxing the Viewer's conflict checks. In the next
native run, all 38 retained frame and cache entries across both generations
preserved their original value, and neither focused Viewer reported a conflict.
The depth-two fast binding was still absent even though the Observer again
sampled both workers active.

The instrumented trial traced the missing nested binding to the exact read:
the Watcher received and queued the hint, but the list decoder rejected the
expanded dependency rows returned by `bd show`. A dedicated receipt decoder
fixed that mismatch. Two subsequent native runs delivered fast bindings for
both generations. In the second, both details panels rendered awaiting
acceptance, authenticated worker Evidence, and closure; all 27 scoped
journal events matched Beads. In that run (`0medpkl6`, December 11, 2026),
the ordinary wire carried the exact grandchild receipt revision at
12:29:49.247Z, about 305 ms before native completion. The writer archive
recorded the update later, at 12:29:49.797Z. The fast binding reached the
wire about 342 ms after the archive and 587 ms after completion. The
archive timestamp does not establish first visibility. No authenticated
active grandchild sample was retained, so delivery is verified but live
rendering is not.

A further repeat (`c05qvrcj`) retained an authenticated active grandchild
sample at 12:33:54.934Z, after the writer archived the successful receipt
update at 12:33:54.886Z. Native completion was at 12:33:55.374Z; the fast
binding reached the wire at 12:33:55.941Z, 567 ms later. The selected
Viewer did not render the grandchild working. All 23 Viewer worker samples
that carried a source timestamp paired with independently retained Observer
samples and agreed on presence and execution; this verifies the matched
claims, not coverage of the missed active interval. The fast binding beat
ordinary delivery in `164b57zx`, but ordinary delivery came first in
`0medpkl6` and `c05qvrcj`. Measure writer and Watcher delays separately
against both wire routes and the independent native evidence.

The timed release run verified live rendering at both depths. The nested
lookup spent about 295 ms on the configured read, including 185 ms on
`bd show`; queue residence was under 1 ms. Its selected terminal had
rendered `Working` and `Execution: Active` at least 593 ms before native
completion. Both terminals subsequently rendered closure and authenticated
worker Evidence. All 27 scoped journal events matched the source, as did
the stored status, assignee and type on 30 paired Viewer rows. All 22
independently paired worker claims agreed on presence and execution; one
other Viewer claim lacked an independent sample and was not scored.
Readiness was verified separately in the same-cadence repeat above: the
timed run did not deliver distinct checked current rows. These runs verify
the displayed fields across the two generations, not a latency guarantee
or observation of every transition in every run.

- Journal-backed trial readiness:
  - [x] Provide a read-only preflight for the source baseline and exact
    post-baseline canary against the live `bdi watch` socket. Fail closed on
    missing, disabled, or mismatched evidence.
  - [x] Document how to stage the real writer and how to verify the separate
    Viewer read path before scoring.
  - [x] Run the canary through the hosted writer and corroborate the exact
    edit on the source journal and live watcher socket.
  - [x] Qualify the actual trial Viewer across a complete native child and
    grandchild lifecycle on the verified route. The canary does not qualify
    worker activity or gate outcomes.
- [x] Pair independent field records with genuine bdi observations
  and the rendered Viewer, recording latency and gaps for each field rather
  than counting missing pairs as passes.
- [x] Implement a bounded, authoritative dispatch receipt read outside the
  full tracker collection. Preserve ordinary snapshots and fallback reads,
  and let the native record and Observer qualify current execution.
- [x] Diagnose missing depth-two fast bindings and verify repaired delivery
  on the real native route.
- [x] Measure remaining receipt publication and exact lookup delays
  separately, and verify rendering when the binding overlaps authenticated
  activity.
- Private receipt-stage timing:
  - [x] Time writer owned read, reservation, exact reread and publish CAS,
    distinguishing the binding hook from CLI execution.
  - [x] Time Watcher intake, queue residence, exact read and binding enqueue
    without changing delivery, budgets or fixture cadence.
  - [x] Verify the default-off, allowlisted timing records in local tests
    and preserve the existing emission bounds.
  - [x] Rerun the native trial with the instrumented release build.
- Depth-two fast receipt decoding:
  - [x] Read expanded `bd show --json` rows through a narrow receipt projection
    without changing ordinary list decoding or receipt delivery guards.
  - [x] Reproduce the refusal in a PTY fixture and verify that a dotted full ID
    binds while wrong identity, wrong attempt and malformed receipt fields do not.
- [x] Preserve the original Observer admission across duplicate wakes and
  verify that it stays stable through the native child startup.
- [ ] Qualify synthetic fixtures, real read-only records, authenticated live
  streams and the interactive Viewer separately. Recheck credential discovery,
  public status/lifecycle subscriptions, source-mode scope and reconnect;
  distinguish disposable-host qualification from deployed-host coverage.
- [ ] Evaluate structured lifecycle/task and DAG sources only with a verified,
  activity-neutral API and allowlisted fields. Check lineage, replacement,
  sequence, replay and content exposure before ingesting any new source.
- [ ] Compare bounded refresh with filesystem notifications only if latency or
  overhead warrants it; handle replacement, overflow and rescan. Investigate
  journal branch, replica, retention and resync semantics independently.
- [ ] Assess optional persistent observation history and measured usage without
  turning gaps into events. Separate source time, sample time, waiting, overlap
  and unknown time; no token, cost or savings estimates from assignment or
  unjoined parent/child records. Preserve a no-persistent-cache mode.
- [ ] Add work-record diagnostic fixtures to Nix contribution checks.
