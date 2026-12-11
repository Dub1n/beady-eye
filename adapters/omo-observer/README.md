# Optional current-worker observer

This optional OmO package publishes bounded metadata snapshots for beady-eye's
native activity reader. It registers no agent tools, reads no conversation text,
does not query or write Beads, and does not attach to or keep sessions alive.
Install it separately from any work adapter or writer. Beady-eye remains usable
without it; absent or unsupported observations stay unknown.

## Configure

Install a separate copy for each project in OmO's existing package directory.
Copy `settings.example.json` to `settings.json` and set invented project paths:

```json
{
  "project": "orchard",
  "projectDirectory": "/work/examples/orchard",
  "taskDirectory": "/work/examples/orchard/tasks",
  "directory": "/home/example/.local/state/beady-eye/observations/orchard",
  "workPolicyExecutable": "/opt/beady-eye/bin/bdi-beads-work"
}
```

Omit `workPolicyExecutable` to keep the observer independent of work-policy
evaluation. If configured, install the evaluator outside viewed checkouts and
set the same executable path in beady-eye:

```toml
[omo.orchard]
task_directory = "/work/examples/orchard/tasks"
observation_directory = "/home/example/.local/state/beady-eye/observations/orchard"
work_policy_executable = "/opt/beady-eye/bin/bdi-beads-work"
```

The project name, canonical task directory, observation directory and policy
executable must identify the same integration on both sides. Policy denial or
an unavailable evaluator stops observer publication; beady-eye retains Beads
rows and dependency relationships and reports activity as unavailable. OmO host
launches may filter arbitrary environment variables, so use the installed
settings file rather than relying on environment-only setup.

The package can also be configured directly through
`BDI_PROJECT`, `BDI_TASK_DIRECTORY` and `BDI_OBSERVER_DIRECTORY` in hosts
that preserve those variables. `BDI_OMO_PRIVATE_VERSION=5.1.69` opts into an
OmO private `AgentSession._emit` compatibility path; leave it unset unless the
host version and ABI have been independently verified. The configured work
policy path disables this private path. New sessions must load the package
before future guarded dispatches; earlier ambiguous receipts are not inferred
from task history or conversation content.

For authenticated hosted worker sampling, set `rpcKeyDirectory` in the installed
settings to the absolute local `rpc/keys` directory of the OmO agent. Without
that setting the observer uses `OMO_AGENT_DIR` or `OMO_CODING_AGENT_DIR` if
available. It still verifies the native endpoint and key ownership and permissions.

## Evidence and limits

Admissions are accepted only when the dedicated guarded-dispatch metadata and
the actual tool result agree. Each admission is scoped by project, bead, attempt,
task, parent session, tool call and native task creation. Current worker presence
and execution come from a separate bounded baseline. The observer stores atomic
short-lived frames and bounded per-parent admission continuity files; a retained
admission can preserve a settled worker session association only when the native task's run
generation still matches. It cannot establish live presence, execution,
acceptance or successful validation by itself.

A compatible guard also sends a wakeup after the native receipt is persisted
and journaled. This avoids depending only on a short retry window after the
native result. The wakeup does not replace either the guard journal or the
native-task record.

Guarded-admission sampling:

- [x] Keep the original dispatch identity across matching repeat wakes and
  observer reloads; continue sampling the current native worker separately.
- [x] Start verification on the dedicated post-commit wake without waiting
  250 ms. Use the same scope, journal and native-task checks, with bounded
  delayed retries if metadata is not yet visible. Ordinary `tool_result`
  still waits before its first verification attempt.
- [x] Attempt a bounded sample immediately after verified admission is saved,
  coalescing requests into one follow-up when sampling is already in progress.
- [x] Verify that the hosted sample remains authenticated and task-qualified;
  keep periodic sampling and never turn admission alone into activity.

After verification, the fast path skips the post-save wakeup debounce.
It runs the ordinary bounded sample,
using the same admission selection and source checks; it does not guarantee
that every newly admitted task fits in the next scan. A worker can finish
before its qualified baseline is read, or its source may be unavailable. An
idle sample does not establish what happened before it, and the Observer does
not replay or fill a gap from the independent trial record.

A matching repeat wake re-verifies the receipt, journal and native task but
preserves the first admitted `initialChild`, even when it was null and the
child is now running. This holds after observer reload when the bounded cache
retains the admission. A verified repeat for the same bead, attempt and task
with a different tool call or native creation time revokes the admission
rather than replacing it. Replays do not revive a retained revoked admission.
The sampler still follows the current authenticated child and run generation;
neither a matching receipt nor the historical child establishes live activity.

Snapshots expire quickly and beady-eye checks their freshness again. Task reads,
frame counts, cache counts, callback queues and concurrency are bounded. Host
RPC requests are read-only. Missing credentials, unsupported sources, ambiguous
identities and stale frames do not become active work. A changed or removed task
revokes continuity when that removal is observed. Public coordinator presence
remains distinct from delegated execution.

The package supports public extension context, an optional version-gated
in-process identity tap, authenticated read-only host observations, and a
PID/start-time/namespace-qualified detached-process path. These source modes
have different runtime prerequisites; package tests use invented local fixtures
and do not establish compatibility with every OmO host release. Unsupported
modes remain unavailable rather than falling back to conversational
attribution.

### What has been exercised

In disposable OmO 5.1.69 and Beads 1.3.4 runs, authenticated hosted workers
were observed across abort/resume, same-task child replacement, host loss
and reconstruction, a fresh guarded attempt, and native completion. Separate
earlier observer revisions exercised in-process and detached-process workers
in the same versions. Those earlier runs do not qualify the current revision
in those modes. Late delivery and identifier reuse have fixture coverage;
these runs do not establish universal support for nested, DAG, workpool or
cross-namespace sources.

Adapter fixtures cover immediate receipt verification, the post-save wake
and coalescing with a local authenticated RPC host, and stable frame/cache
identity across duplicate wakes and reload. They are not a native rerun or
evidence that a short-lived nested worker will be observed active in a real host.

Dispatch and events help identify or schedule a read; they do not decide
whether a worker is active. Current native identity and a fresh worker
baseline establish sampled activity. A source gap expires rather than
renewing an old observation. Qualify the observer and viewer together before
enabling a changed runtime or source mode. This is not event replay or a
guarantee that an interactive preview can still attach to the sampled worker.

Run the package tests from the repository root:

```sh
node --test adapters/omo-observer/test/*.test.mjs
```

The package uses only Node built-ins and adds no OmO dependency.
