# OmO

OmO owns native session/task execution. There are two optional adapters; load
and qualify them separately. Plain Beads and Herdr viewing need neither.

| Adapter | Role | Does not prove |
| --- | --- | --- |
| [Observer adapter](../adapters/omo-observer/README.md) | Publishes expiring, project-scoped native observations; no agent tool, Beads polling or tracker writes | Work authority, acceptance, universal source coverage |
| [Work adapter](../adapters/omo-work/README.md) | Registers `beads_work`, applies project policy through the work package, guards routed Task admission and publishes receipts | Child hook loading, OS isolation, task termination or acceptance |

The Viewer also has native readers of its own; the observer package augments
them, not the upstream `bdi watch` socket. Policy evaluation, when configured,
must resolve the same trusted executable/project/store. A change to an
immutable package pin affects newly loaded sessions, not already loaded
extensions. Qualify the exact runtime and route against a disposable project.

For a configured local workspace, the Viewer automatically reads an exact
registered OmO task store when it recognizes the workspace and store layout.
Set `observe_omo = false` in the workspace's `[[projects]]` entry to turn
off both discovered and explicitly configured OmO sources. Stored Beads
claim ownership and ordinary Herdr pane reads are unaffected.

An explicit `[omo.<project>]` section replaces discovery for that workspace.
Use it for nonstandard sources or an installed Observer producer. Discovery
does not install an extension or authenticate to a live host. A task record
can corroborate a worker identity but is not a live execution baseline.

Example Viewer settings for an invented project already configured as `arkham`:

```toml
[omo.arkham]
task_directory = "/srv/agents/arkham/tasks"
session_directory = "/srv/agents/arkham/sessions"
observation_directory = "/srv/agents/arkham/observations"
attempt_path = "metadata.qrclipWork.attempt"
dispatch_path = "metadata.qrclipDispatch"
check_path = "metadata.qrclipWork.checked"
freshness_seconds = 120
max_record_bytes = 262144
```

Only configure directories for sources you intend to read. An optional Linux
`runtime_directory`, with the linked session directory, enables qualified
session-switch and supported status-only RPC reads. A configured
`work_policy_executable` must be trusted, outside the viewed checkout and
available in the launch environment. A launch/evaluation failure withholds
integration evidence; it does not imply the operator selected `disabled`.
The metadata paths describe the fork's existing convention, not a requirement
on plain Beads. An explicit `acceptance_ready_path` selects a legacy external
attempt-bound handoff; it is unnecessary for the writer's nested `reviewReady`.

The ordinary work adapter loads as a package; `direct.mjs` is an optional,
approved-workspace Stelae launch contract with readiness before job input.
Unflagged launches stay unchanged. The separately installed coordinator entry
does not replace either adapter. See [Coordinator](COORDINATOR.md) for
the boundaries of its scheduler and dedicated process paths.

On WSL, ordinary guarded Task dispatch is distinct from the protected check
and implementation scheduler boundaries. A host-session process-backed probe
loaded the child's guard and refused unmarked nested Task. In-process probes
had no equivalent child-local tool/hook to exercise; the independent
`child-process` runner is also unqualified. Evidence from a parent receipt,
a startup-only fixture, or a different execution mode cannot fill those gaps.
The actual resolved backend matters more than the requested role or mode.

## Open work

- [ ] Finish the end-to-end ordinary WSL native Task qualification and report
  in-process, host-session and independent process-runner guard coverage
  separately; check both actual child identity and refusal of unprepared work.
- [ ] Obtain a versioned native provider result that binds task, parent,
  child and replacement-sensitive generation (including queued/unavailable
  child). Compare automatic prospective publication with safe derivation
  from independent exact current-attempt evidence. Never blindly restore
  a missing receipt link from a task ID, run epoch or conversation.
- [ ] Explore optional session-to-bead assignment policy (including projects
  without trackers) without imposing reporting commands, one bead per agent
  or policy-driven writes on the Viewer.
