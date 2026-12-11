# Observing coordinated work

The optional recorder captures what a selected viewer pane displays alongside
separately collected, project-scoped work data. It is intended to help an
operator compare responsibility, worker identity and recorded execution at a
particular point in time. It does not dispatch work, transfer ownership, run
checks, or establish acceptance.

The recorder is opt-in. It reads the selected pane and makes bounded reads
from the configured viewer; it does not navigate the pane, send input, or
control workers. A pane sample and a data read happen separately, so they may
straddle a change. Treat missing, stale, partial and conflicting observations
as unknown rather than filling gaps by inference.

## Gate a journal-backed trial

Use a disposable checkout and Beads store that the trial is authorized to
write. Never enable journaling in an existing user tracker as part of this
check. On the disposable writer checkout, persist the setting with
`bd config set events-journal true`; an environment override in the invoking
shell may not reach a hosted writer. Give `bdi watch` and the trial Viewer the
same explicit config with the canonical checkout path, `events_journal = true`
for the project, and private, run-specific `[watcher].socket` and
`[changes].socket` paths. The bdi key enables the reader side only. Do not
change poll or refresh timing for this gate.

1. Arrange a dedicated, existing disposable canary bead on the intended
   branch. Bind the native writer to this store and branch, and identify its
   expected Beads journal actor independently of the canary result. Start the
   independently pinned `"$BDI" watch --config "$TRIAL_CONFIG"` and wait for
   its configured socket. Run the following preflight from the source checkout
   using the actual checkout-based Beads reader and its effective route, with
   no `BD_EVENTS_JOURNAL` override. All paths must be absolute.

   ```sh
   python3 tools/work_journal_preflight.py \
     --bdi "$BDI" --bd "$BD" --socket "$WATCH_SOCK" --tracker "$TRACKER" \
     --project "$PROJECT" --bead "$CANARY_ID" --actor "$WRITER_ACTOR"
   ```

2. Keep that process running. Wait for its JSON `stage: "ready"` line, which
   records the healthy watch header, watch PID, full bead ID, source sequence
   baseline, and a new exact title. Then use **the writer under trial** to
   change that one bead's title to the printed value. For the hosted route,
   invoke native `beads_work edit` with `id` set to the exact canary ID and `title` set to
   the printed title. Retain its result separately. Do not substitute a shell
   `bd update` for that call; a direct-CLI canary qualifies only that CLI
   route. For hosted qualification, start the preflight with
   `--hosted-receipt "$HOSTED_RECEIPT"` in place of `--actor`, where the
   absolute receipt path is writable by the native host-side harness. After
   the edit returns, that harness writes JSON containing `operation: "edit"`,
   the exact `id` and `title` from `ready`, `tool: "beads_work"`,
   `writer: "root"` from the independently observed invoking host/session
   identity, and `journalActor` copied from the resulting source journal
   update. Do not infer `writer` from the event or tool arguments. The
   preflight checks the receipt after receiving and corroborating the event.
   Hosted edits use a generated `omo:edit:<UUID>` journal actor; direct
   `--actor` mode continues to require its exact actor.
3. Require exit zero **and** `stage: "passed"` from the same preflight process.
   The subscribed socket must belong to the selected bdi executable and report
   a healthy journal-enabled freshness frame for the named checkout. The probe
   must reach that same connection as an `update` with the requested project,
   full ID, actor and exact title, followed by the updated bead row and healthy
   freshness. The direct source tail since the baseline must contain one
   identical event, including its higher sequence. Hosted mode additionally
   requires the receipt's exact tool, operation, full ID and title, root
   writer attribution, and generated journal actor to match that event. A row
   change alone, another project's event, retention gap, or journal command that exits zero
   but reports a disabled journal cannot pass. A timeout is a failed
   qualification, not a reason to retry a completed write or retime the trial.
4. Before scoring, independently verify the **actual trial Viewer**. Use its
   pinned binary, the same config and the trial-owned terminal; show the
   canary and capture its exact displayed title. On Linux, use `ss -xnp` to
   bind the live Viewer PID's established Unix connection to the configured
   `"$WATCH_SOCK"` and the preflight's watch PID (match the reciprocal socket
   inode numbers). Check that the project is not reported as being read by
   bdi itself. Where practical, verify the disposable Viewer can render the
   canary without access to `bd` on its effective path, while the watcher
   still has access. A `--json` read can corroborate the route but does not
   prove the interactive process is connected; an empty fallback list by
   itself does not prove a watcher answered either.

The preflight runs only `bd --readonly` queries, starts no writer or watcher,
sends only the subscription to bdi, and neither takes nor injects reference
observations. Save its short result separately in the private trial directory.
The gate is for a small, unpruned Linux checkout journal and one exact, observed
write on its active replica and branch. It does not prove coverage of any other
writer or branch, replay history, or qualify worker activity. Changes to the
trial route, watcher generation, branch, or journal settings invalidate the result.

## Record a short observation

Use the launcher help to see the supported arguments:

```sh
python3 tools/observe-work-pane.py --help
```

Provide the verified viewer binary and its independently obtained SHA-256,
the project name, the full bead ID, and a private output directory. Set the
explicit viewer configuration when one is in use. Keep recorded output outside
the checkout, restrict access to it, and inspect it locally before sharing any
derived finding.

Each observation pairs visible terminal text with a separate structured
snapshot. The report records the stop reason and whether requested reads
completed. A successful process exit without a paired observation is not
evidence that the work was visible. Visible text can include sensitive content
shown in the viewer, so disable previews that should not be recorded.

## Capture a later point or summarize a run

For a later, one-shot read from the same verified viewer generation, consult:

```sh
python3 tools/work_sweep_capture.py --help
```

The command requires the original run manifest and its expected digest, plus a
project-qualified target and a new output file. It does not switch the viewer
to that target. Keep the visible pane target and the queried target distinct
when interpreting a capture.

To summarize an already completed recorder run without contacting a viewer or
tracker:

```sh
python3 tools/work_trial_summary.py PRIVATE_RUN_DIRECTORY
```

The summary reads the retained manifest, observations and report. Compare
changes in structured work data with changes in visible text; a freshness
indicator can change even when assignment does not. Partial reads and
unchanged references to earlier retained text must remain explicit.

## Schedule a bounded sweep

The sweep driver has offline setup and replay operations as well as a live
sampling mode. Check its command help before use:

```sh
python3 tools/work_sweep.py --help
python3 tools/work_sweep.py dry-run --help
python3 tools/work_sweep.py run --help
```

Use a new private state directory and an owner-maintained mapping that binds
the project, viewer session, task data and requested checkpoints. Live
sampling may read the viewer and scoped work data. Do not add tracker polls
solely to populate a mapping. A slot allocation is not a successful
observation: review persisted results for missed, partial and interrupted
reads.

These independent samples do not fill holes in the Viewer archive. Adjust
trial timing only when it misses an actual `bdi` observation; if the Viewer
never collected or projected qualified evidence, investigate the Viewer instead.
Verify that the source journal is enabled and readable before relying on
journal-backed coverage. If it is unavailable, report that limit; sampling
cannot recreate missing transitions.

Run the recorder and sweep commands from the source checkout or the root of a
[verified local distribution](local-work-distribution.md). The bundle
contains the tools, not a recording, configuration, or existing run.

Keep raw observations private. Share concise findings that identify the
relevant source and uncertainty without publishing captured terminal content,
private filesystem locations, or operational identifiers. The viewer and
recorder are observational aids; authoritative work status, check results and
acceptance remain with their respective source records.
