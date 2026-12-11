# Beady-eye: one graph, separate responsibilities

The goal is to keep the work and its evidence in view while an explicitly
activated coordinator runs a bounded, multi-layer workflow. That could mean
implementation, a first platform case, independent review, then expansion.
Beads remains the durable record; OmO runs the workers; neither a live pane
nor a successful worker exit is acceptance. Plain Beads viewing still works
without OmO, a coordinator, or a writer.

| Limb | Owns | Entry point today |
| --- | --- | --- |
| [Observer](OBSERVER.md) | Qualified evidence about what was actually observed | Optional native source adapter, Viewer diagnostics, and separate trial tooling |
| [Viewer](VIEWER.md) | Read-only tree, dependencies, activity and usable evidence explanations | `bdi`, `bdi --json`, `bdi --beads` |
| [Coordinator](COORDINATOR.md) | Scoped planning, scheduling and lifecycle; not acceptance authority | `bdi coord` and separately opted-in, bounded adapter surfaces |
| [Enforcer](ENFORCER.md) | Policy, protected operations and evidence checks; not work selection | Existing guarded work writer and explicit check modes |
| [Beads](BEADS.md) | Durable project-qualified work, dependencies and guarded outcomes | `bd` and the optional work writer |
| [OmO](OMO.md) | Native sessions, task execution and runtime results | Two independently installed adapters |

The Viewer reads Beads, optionally via upstream `bdi watch`, and joins
qualified Herdr and OmO evidence. The Coordinator reads the scoped graph,
requests authorized transitions from the work writer, and may request
execution through the appropriate OmO route. The Enforcer checks the
particular requested protection; a failed or unavailable guard is not
permission to fall back. Worker results go to checking and review; only a
qualifying recorded outcome releases governed dependents. Today these pieces
exist at different levels of qualification; there is no generally available,
autonomous implementation loop.

Opening or refreshing the Viewer starts none of the writers or workers.
`bdi gates` and `bdi bd` are separate upstream write surfaces, as is the
optional guarded writer. Trial samples compare observations; they authorize
nothing and cannot complete a gap in the product’s record.

## References

- [Install and use bdi](../README.md) · [Configuration](configuration.md)
- [Work integration contract](work-integration.md) ·
  [Verified local distribution](local-work-distribution.md)
- [Independent trial recorder](coordination-trial.md) ·
  [Historical passive activity validation](validation-passive-activity.md)
- [Optional upstream pane registration](agents.md) ·
  [Dummy immutable-seal procedure](evidence-seal-test.md)
- [Archive and migration index](archive/README.md) ·
  [Upstream extraction proposals](../PROPOSED-PRS.md)

Put new intent, qualification criteria and unresolved decisions in the guide
that owns them. The archive records how the design arrived here; it is not an
active roadmap.
