# Enforcer

The Enforcer applies and verifies protections for a requested operation. It
does not pick work, interpret pane activity as authority or review the result.
The current policy and check implementation lives in the optional Beads work
package, reused by the CLI and the [OmO work adapter](OMO.md). The
[work integration contract](work-integration.md) is the detailed operator
reference shipped in the local bundle.

## Authority and checks

Trusted user configuration selects capability for the canonical project and
supported local store. Exact project grants take precedence over the deepest
applicable directory and defaults. Missing, invalid, revoked or mismatched
policy fails closed; a checkout, bead, plan, prompt or task result cannot grant
access. Reads, management and delegation have separate capability levels.
Already admitted bookkeeping/mandatory cleanup is not new authorization.

| Mode | What it establishes | What it does not establish |
| --- | --- | --- |
| Sealed archive (default) | Ordinary commands and cleanup run unprivileged after the writer verifies required immutable external copies against accepted Beads digests | Checkout or host isolation; automatic restoration of damaged working copies |
| Executable isolation (opt-in) | On qualified Linux, commands and cleanup see a read-only host view, dropped capabilities, private `/tmp`, and only explicitly fresh writable output trees | WSL execution when protection is required; native Task isolation |
| Trusted named fixture | Operator-pinned descriptor and actions run, followed by cleanup and verification including detection of damage to covered accepted evidence | Prevention or repair of damage; no fallback from missing protected execution |
| WSL retained evidence | With exact project opt-in, the qualifying direct non-fixture check verifies specified pre-existing bytes and optionally a complete manifest | No command, device run, fresh platform test, or general WSL exception |
| Immutable seal | Independently provisioned, verified root-owned sealed accepted files or external archive copies match Beads pins | Automatic copying/restoration, protection of the writable checkout, or containment beyond the exact sealed paths |

See [dummy seal qualification](evidence-seal-test.md) and
[local distribution and probes](local-work-distribution.md). A passing
functional check still requires coordinator review and guarded acceptance.
First-case refresh preserves original proof and archive mappings. Expansion
needs accepted first-case proof; cancel eligible unstarted expansion before
reopening the first case. Generic recovery never discards accepted proof.

## Observation-only proof inputs

`seal-preflight {id,attempt}` observes an exact active ordinary attempt;
`seal-preflight {id,type:"pre-prepare-proposal"}` observes exact open,
unassigned ordinary work without an attempt. Both bind project/store, target
revision, direct prerequisites and canonical proved objects to expected
hashes, using production proof resolution. Neither returns descriptions,
credentials or file contents. Changed or missing evidence invalidates the
binding; unknown runner coverage stays unavailable and `sealReady` is false.
Neither reading nor a digest gives permission to execute, seal or accept.

Ordinary accepted-proof `revalidate` is a separate guarded CLI operation,
requiring a matching separately checked and accepted candidate and distinct
actual checking and reviewing sessions. It retains the original and appends
a digest-bound generation; it is not a generic fixture or governed recovery.
See [revalidation contract](work-integration.md#ordinary-accepted-proof-revalidation).
The diagnostic lifecycle JSONL in [Observer](OBSERVER.md) is not the immutable
accepted-evidence archive verified by these contracts.

## Diagnose and resolve blockers

1. **Capture the exact refusal.** Record the operation, project, bead and
   attempt, reason, and whether anything launched or changed. Read current
   Beads state and the effective policy. Trace the chain from the input or
   its producer, through the guard's predicate, to the refusal. A Viewer
   label, worker exit, or missing observation is not proof of that chain.
2. **Test whether the rule applies.** Name what it protects, who or what
   still needs that protection, and whether the input really meets the
   rule. Check both this case and a case where the refusal should hold.
3. **Fix the layer that owns the cause.** Narrow a rule that rejects valid
   work; correct irrelevant or mistaken manual data through the guarded
   writer; fix the producer when it generated the wrong data. Do not
   remove real dependencies, discard receipts, or change the input merely
   to avoid a valid guard. If the refusal is correct, meet its prerequisite
   or escalate to the authority that can grant permission. Never reroute
   a denied operation to evade the decision.
4. **Verify and repeat.** Check both the formerly blocked case and the
   case that must still be refused. Re-read the authoritative state before
   preparing or retrying. Record the cause, fix, results, and any remaining
   blocker in Beads; repeat from the first step when a new blocker appears.

If the cause belongs to another limb, delegate a bounded, prepared Beads
assignment to that limb with authority to subdelegate within scope. Use Luna
for clear, straightforward fixes and Sol otherwise. The coordinator retains
integration and acceptance and checks that the original work can resume.

## Open work

### Evidence protection lifecycle

- [x] Reduce ordinary check receipt size without removing observation fields,
  changing receipt verification, or exempting accepted proof from protection.

- [x] Default to independently sealed archive copies for evidence still
  required by open work; keep WSL-blocking isolation an explicit opt-in.
- [x] Use one consumer-based protection decision for archive protection and
  executable isolation. Retire the protection requirement after the last open
  consumer closes, without deleting historical proof or clearing an
  operator-owned seal.
- [x] Verify shared and last-consumer cases, and distinguish an unavailable
  archive from an explicit WSL block.

On WSL the executable archive regression used a real administrator-sealed
dummy archive and ran the check as an ordinary user. A separate regression
exercised both protection modes with two, one, and zero open consumers.
This does not qualify bubblewrap isolation on WSL or provision an archive
for the operator.

### Guard coordination

- [ ] Before coordinating automatic file-guard management, inventory
  pre-existing protection, acquire and verify only authorized guards, and
  journal ownership. Refuse before covered activity if any acquisition fails.
  Unwind only acquired guards in reverse order; keep necessary protection
  on uncertainty or until stopped. Do not automate the operator’s seal setup.
- [ ] Qualify guard refusal, partial acquisition, cleanup and preservation of
  operator-owned files in disposable projects. Keep OS isolation, trusted
  fixture detection, native Task admission and dedicated process evidence
  separate in results. If an older fixture failure lacks a retained receipt,
  preserve that uncertainty rather than weakening assertions or deadlines.
