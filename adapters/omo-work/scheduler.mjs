import { lstat, realpath, unlink } from "node:fs/promises";
import { dirname, isAbsolute, join, relative, resolve, sep } from "node:path";
import { createHash, randomUUID } from "node:crypto";
import { isDeepStrictEqual } from "node:util";
import { WorkError } from "../../packages/beads-work/agent-work.mjs";
import { runWorkCommand } from "../../packages/beads-work/agent-work-cli.mjs";
import { requireWorkCapability } from "../../packages/beads-work/policy.mjs";
import { nativeAdmission, qualifyNativeAdmission, readJournal, writeJournal } from "./native-admission.mjs";
import { admissionIdentity, reconcileOwnership, runtimeInventory, runtimeSettlement,
  validAdmission, validStoppedSettlement } from "./ownership.mjs";

// Operator-only dedicated qualification shares the writer and scheduler entry;
// it does not register a native tool or an authoritative inventory provider.
export { scheduleDedicatedProcess, reconcileDedicatedProcess } from "./dedicated-process.mjs";

const registered = new WeakSet();
const active = new Map();
const fail = (text, code = "scheduler-state") => { throw new WorkError(code, text); };
const idPattern = /^[a-zA-Z0-9][a-zA-Z0-9._-]{0,127}$/;
const compare = (a, b) => a < b ? -1 : a > b ? 1 : 0;
const sha = text => createHash("sha256").update(text).digest("hex");
const bounded = (value, low, high) => Number.isInteger(value) && value >= low && value <= high;
const reserved = assignment => !["stopped", "reclaimed"].includes(assignment.state);
const sameContract = packet => ({ id: packet.id, title: packet.title, objective: packet.objective,
  acceptance: packet.acceptance, paths: packet.paths, dependencies: packet.dependencies, labels: packet.labels });

function configuration(input) {
  const allowed = ["root", "capacity", "grouping", "maxGroup", "maxAssignments", "maxRounds",
    "subagent_type", "budgetMs", "resources", "check", "singleAuthority"];
  if (!input || Array.isArray(input) || Object.keys(input).some(key => !allowed.includes(key)))
    fail("Unknown scheduler configuration.", "input");
  const config = { capacity: 2, grouping: "related", maxGroup: 4, maxAssignments: 8,
    maxRounds: 8, budgetMs: 60000, resources: {}, singleAuthority: false, ...input };
  const key = typeof config.root === "string" ? config.root.split(":") : null;
  if (key?.length !== 2 || !key.every(part => idPattern.test(part)) ||
      !bounded(config.capacity, 1, 4) || !bounded(config.maxGroup, 1, 4) ||
      !bounded(config.maxAssignments, 1, 32) || !bounded(config.maxRounds, 1, 32) ||
      typeof config.singleAuthority !== "boolean" || !["related", "single"].includes(config.grouping) || !bounded(config.budgetMs, 1000, 60000) ||
      !/^[a-zA-Z0-9_-]{1,80}$/.test(config.subagent_type || ""))
    fail("Supply root PROJECT:FULL_ID, subagent_type and bounded scheduler limits.", "input");
  if (!config.resources || Array.isArray(config.resources) || typeof config.resources !== "object" ||
      Object.keys(config.resources).length > 64 || Object.entries(config.resources).some(([id, names]) =>
        !idPattern.test(id) || !Array.isArray(names) || names.length > 8 ||
        names.some(name => typeof name !== "string" || !/^[a-zA-Z0-9._:-]{1,128}$/.test(name))))
    fail("Supply at most eight exact shared resources per full bead ID.", "input");
  if (config.check && (Object.keys(config.check).some(k => !["command", "args", "budgetMs"].includes(k)) ||
      typeof config.check.command !== "string" || !config.check.command || config.check.command.length > 1024 ||
      !Array.isArray(config.check.args) || config.check.args.length > 32 ||
      config.check.args.some(a => typeof a !== "string" || a.length > 1024) ||
      !bounded(config.check.budgetMs, 1000, 60000)))
    fail("Supply one bounded functional check contract; each bead is checked separately.", "input");
  return config;
}

// Existing bdi collector owns dependency, acceptance, ready-list and graph rules.
// It returns the complete ownership projection; this adapter only selects it.
export async function collectSchedulerGraph(pi, project, root, signal) {
  const output = await pi.exec("bdi", ["coord", "plan", "--project-dir", project, "--root", root],
    { signal, timeout: 60000 });
  if (output.code !== 0 || output.killed || Buffer.byteLength(output.stdout) > 32 * 1024 * 1024)
    fail("Fresh CLI graph collection failed; no new admission.");
  const graph = JSON.parse(output.stdout);
  if (graph.schema !== 3 || graph.input?.project !== project || graph.input?.scope?.tree !== root ||
      graph.source?.kind !== "local_embedded" || !graph.source.tracker?.identity ||
      !Array.isArray(graph.nodes) || graph.nodes.length > 10000 ||
      !/^[a-f0-9]{64}$/.test(graph.digest) ||
      graph.nodes.some(n => !idPattern.test(n.id)) || new Set(graph.nodes.map(n => n.id)).size !== graph.nodes.length)
    fail("Collector did not confirm the exact project, ownership root and local tracker.");
  return graph;
}

async function canonicalPaths(project, paths) {
  if (!Array.isArray(paths) || paths.length > 4) fail("Dummy work needs at most four exact paths.");
  const result = [];
  for (const path of paths) {
    if (typeof path !== "string" || !path || isAbsolute(path) || /[*?\[\]\0]/.test(path))
      fail("Reservations require exact relative paths.");
    const full = resolve(project, path);
    let ancestor = full;
    for (;;) {
      try {
        const stat = await lstat(ancestor);
        if (stat.isFile() && stat.nlink !== 1) fail("Hard-linked work paths are not qualified.");
        const canonical = resolve(await realpath(ancestor), relative(ancestor, full));
        const local = relative(project, canonical);
        if (!local || local === ".." || local.startsWith(".." + sep) || isAbsolute(local) ||
            local.split(sep).some(part => [".git", ".beads"].includes(part)))
          fail("Reservations must stay inside the checkout and outside tracker/Git data.");
        result.push(canonical);
        break;
      } catch (error) {
        if (error.code !== "ENOENT") throw error;
        if (ancestor === dirname(ancestor)) throw error;
        ancestor = dirname(ancestor);
      }
    }
  }
  return [...new Set(result)].sort(compare);
}

const overlaps = (a, b) => a === b || a.startsWith(b + sep) || b.startsWith(a + sep);
function conflict(a, b) {
  return a.paths.some(p => b.paths.some(q => overlaps(p, q))) || a.resources.some(r => b.resources.includes(r));
}
function ancestry(node, graph, root) {
  const map = new Map(graph.nodes.map(n => [n.id, n]));
  const path = [node.id];
  while (path.at(-1) !== root) {
    const parent = map.get(path.at(-1))?.parent;
    if (!parent || path.includes(parent) || path.length >= 16) fail("Ownership path is missing, cyclic or too deep.");
    path.push(parent);
  }
  return { path, parent: node.parent, label: "bdi-native-dummy" };
}
function eligible(graph, consumed) {
  return graph.nodes.filter(n => !consumed.has(n.id) && n.disposition === "ready" && n.kind === "task" &&
    n.governance?.managed && n.governance.ordinary && n.governance.relations_supported &&
    n.governance.labels.includes("bdi-native-dummy"))
    .sort((a, b) => a.priority - b.priority || compare(a.id, b.id));
}
function related(a, b) {
  return (a.parent && a.parent === b.parent) || a.related?.includes(b.id) || b.related?.includes(a.id);
}
function summary(state) {
  return { version: 1, project: state.project, root: state.config.root, state: state.state,
    stopRequested: state.stopRequested, rounds: state.rounds.length, metrics: state.metrics,
    runId: state.runId, inventoryIssue: state.inventoryIssue || null,
    inventory: state.inventory || null, reclaims: state.reclaims || [],
    assignments: state.assignments.map(a => ({ id: a.id, state: a.state,
      beads: a.members.map(m => ({ id: m.id, attempt: m.attempt || null,
        checkPassed: m.check?.passed ?? null, checkReceipt: m.check?.receipt || null })),
      admission: a.admission || null, ownership: a.ownership || null,
      briefSha256: a.briefSha256 || null,
      paths: a.paths, resources: a.resources, result: a.result || null, reason: a.reason || null })) };
}

// A native result/cancellation is not stopped-owner proof. There is currently
// no qualified production stop API. An injected runtime may supply a positively
// bound acknowledgement; user JSON cannot supply or enable that capability.
export function registerScheduler(pi, Type, session, {
  qualify = qualifyNativeAdmission, collect = collectSchedulerGraph, confirmStopped, inventory,
} = {}) {
  if (registered.has(pi)) return;
  registered.add(pi);
  pi.registerTool({
    name: "bdi_scheduler", label: "BDI bounded scheduler",
    description: "Opt-in invented dummy scheduler using bdi coord plan, beads_work and guarded native admission. activate {root:'PROJECT:FULL_ID',subagent_type,capacity?:1..4,grouping?:'related'|'single',maxGroup?:1..4,maxAssignments?:1..32,maxRounds?:1..32,budgetMs?:1000..60000,resources?:{id:[name]},check?:{command,args,budgetMs},singleAuthority?:boolean}. Authoritative mode requires a qualified complete native inventory provider; caller JSON cannot supply one. status {} reads durable decisions. stop {} requests cancellation; never releases resources without qualified stopped-owner proof. No automatic acceptance or admission replay. Linux including WSL uses guarded Task, not isolation; WSL refuses before launch when trusted evidenceProtection.mode is isolation.",
    parameters: Type.Object({ operation: Type.Union(["activate", "status", "stop"].map(value => Type.Literal(value))),
      input: Type.String({ maxLength: 32000 }) }),
    async execute(callId, { operation, input }, signal, _update, ctx) {
      if (!["activate", "status", "stop"].includes(operation) || typeof input !== "string" || Buffer.byteLength(input) > 32000)
        fail("Supply a bounded scheduler operation.", "input");
      const request = JSON.parse(input);
      if (!request || typeof request !== "object" || Array.isArray(request)) fail("Supply an object.", "input");
      const config = operation === "activate" ? configuration(request) : null;
      if (!config && Object.keys(request).length) fail("status/stop take an empty object.", "input");
      const scope = await session.decide(ctx);
      requireWorkCapability(scope.decision, "begin");
      await session.verify(scope, ctx);
      const project = scope.decision.project;
      const bindingSha256 = sha(JSON.stringify({ identities: scope.decision.binding.identities,
        route: scope.decision.binding.route, generation: scope.decision.binding.generation }));
      const file = join(project, ".beads", "bdi-scheduler.json");
      const lock = join(project, ".beads", "bdi-scheduler-lock.json");
      if (operation === "stop" && active.has(project)) {
        await active.get(project).stop();
        return output({ state: "stop_requested", resourcesRetained: true });
      }
      if (operation === "status") {
        const value = await readJournal(file, 2 * 1024 * 1024);
        if (!value) return output({ state: "absent" });
        validate(value);
        return output(summary(value));
      }
      if (active.has(project)) fail("An activation is still running; status/stop remain available.");
      if (config) qualify(pi, ctx, scope.decision); // Fail before scheduler intent or writer preparation.
      await writeJournal(lock, { project, coordinator: scope.state.actor, callId }, true);
      const controller = new AbortController();
      const boundedSignal = signal ? AbortSignal.any([signal, controller.signal]) : controller.signal;
      const control = { stop: async () => {
        if (state) {
          state.stopRequested = true;
          await session.verify(scope, ctx);
          await writeJournal(file, state);
        }
        controller.abort();
      } };
      active.set(project, control);
      let state;
      try {
        if (config && await readJournal(join(project, ".beads", "bdi-native-admission.json")))
          fail("The original admission slot remains consumed; inspect its stopped-owner evidence before scheduling.");
        state = await readJournal(file, 2 * 1024 * 1024);
        if (state) {
          validate(state);
          state.config = configuration(state.config);
          state.runId ??= randomUUID();
          if (config && !isDeepStrictEqual(state.config, config)) fail("Scheduler configuration changed; inspect the durable run.");
        } else {
          if (!config) return output({ state: "absent" });
          state = { version: 1, project, coordinator: scope.state.actor, bindingSha256, config, source: null,
            runId: randomUUID(), reclaims: [],
            state: "running", stopRequested: false, assignments: [], rounds: [],
            metrics: { collectorCalls: 0, writerCalls: 0, nativeCalls: 0, briefBytes: 0 } };
          await writeJournal(file, state, true);
        }
        if (operation === "stop") state.stopRequested = true;
        const tracker = session.tracker(scope, ctx);
        const save = async () => {
          if (Buffer.byteLength(JSON.stringify(state)) > 2 * 1024 * 1024)
            fail("Scheduler journal exceeds its bound; retain the existing intents.");
          await session.verify(scope, ctx);
          await writeJournal(file, state);
        };
        const work = async (verb, args) => {
          requireWorkCapability((await session.decide(ctx)).decision, verb, { mode: args.mode });
          await session.verify(scope, ctx);
          state.metrics.writerCalls++;
          return runWorkCommand(tracker, verb, args);
        };
        async function freshInventory() {
          try {
            const snapshot = await runtimeInventory(inventory, project, state.runId, state.inventory);
            if (snapshot.workers.some(w => !state.assignments.some(a => reserved(a) &&
                isDeepStrictEqual(a.admission, w.admission))))
              fail("Inventory has a worker outside durable reservations; freeze until mapped.");
            for (const assignment of state.assignments.filter(a => reserved(a) && a.result)) {
              const owner = reconcileOwnership(snapshot, assignment.admission, assignment.ownership?.worker);
              if (owner.state === "owned" && assignment.result.state === "admitted" &&
                  (owner.worker.taskId !== assignment.result.taskId || (assignment.result.workerIdentity &&
                    !isDeepStrictEqual(owner.worker, assignment.result.workerIdentity))))
                fail("Native ACK and inventory worker identities conflict; retain reservations.");
            }
            state.inventory = { runtimeId: snapshot.runtimeId, revision: snapshot.revision };
            state.inventoryIssue = null;
            return snapshot;
          } catch (error) {
            state.inventoryIssue = error.message;
            return null;
          }
        }
        async function recoverUnowned(member, proof) {
          const issue = await tracker.issue(member.id);
          const old = issue.metadata?.qrclipWork;
          if (Math.abs(Date.now() - proof.observedAt) > 5000 ||
              issue.status !== "in_progress" || old?.attempt?.id !== member.attempt ||
              old.attempt.mode !== "delegate" || old.checked || old.accepted || old.refresh || old.fixture ||
              (proof.admission && !isDeepStrictEqual(issue.metadata?.qrclipAdmission, proof.admission)))
            fail("Unowned work is not an eligible ordinary in-progress attempt; retain reservations.");
          return work("recover", { id: member.id, status: issue.status, assignee: issue.assignee,
            confirmedStopped: true, reason: "Authoritative single-OmO inventory fenced admission and found no owner: " +
              JSON.stringify(proof), governedScope: member.scope, expectedOwner: old.attempt,
            expectedDispatch: issue.metadata?.qrclipDispatch || null,
            expectedAdmission: issue.metadata?.qrclipAdmission || null });
        }
        async function reconcile(assignment) {
          if (!reserved(assignment)) return;
          if (assignment.reclaimIntent) {
            assignment.state = "frozen";
            assignment.reason = "Recovery outcome is ambiguous; inspect without replay.";
            return;
          }
          if (assignment.members.some(m => !m.attempt)) {
            assignment.state = "frozen";
            assignment.reason = "Preparation outcome is ambiguous; no preparation replay.";
            return;
          }
          assignment.result = await nativeAdmission(pi, session, ctx, callId, "status", state.config,
            boundedSignal, { qualify, assignment });
          if (state.config.singleAuthority) {
            const snapshot = await freshInventory();
            if (!snapshot || !validAdmission(assignment.admission)) {
              assignment.state = "frozen";
              assignment.reason = state.inventoryIssue || "Legacy admission has no trusted inventory identity.";
              return;
            }
            assignment.ownership = reconcileOwnership(snapshot, assignment.admission, assignment.ownership?.worker);
            if (assignment.ownership.state === "unowned") {
              assignment.reclaimIntent = assignment.ownership.proof;
              await save();
              for (const member of assignment.members) await recoverUnowned(member, assignment.ownership.proof);
              assignment.reclaimIntent = null;
              assignment.state = "reclaimed";
              assignment.reason = "Fenced unowned attempt recovered; fresh graph and reservations required.";
              return;
            }
            for (const member of assignment.members) {
              const current = await tracker.issue(member.id);
              if (current.status !== "in_progress" ||
                  !isDeepStrictEqual(current.metadata?.qrclipAdmission, assignment.admission))
                fail("Inventory owner lacks the exact guarded tracker admission; retain reservations.");
            }
            if (assignment.result.state !== "admitted") {
              assignment.state = state.stopRequested ? "stop_unconfirmed" : "awaiting_stop";
              assignment.reason = "Adopted exact native owner after lost ACK; no redispatch or stop proof.";
              return;
            }
          }
          if (assignment.result.state !== "admitted") {
            assignment.state = "frozen";
            assignment.reason = "Admission is absent or ambiguous; retain all reservations.";
            return;
          }
          const proof = await runtimeSettlement(confirmStopped, assignment.result, assignment.admission,
            assignment.members, ctx, assignment.ownership, state.config.singleAuthority ? state.inventory : null);
          if (!proof) {
            assignment.state = state.stopRequested ? "stop_unconfirmed" : "awaiting_stop";
            assignment.reason = "No qualified stopped-owner acknowledgement; retain reservations.";
            return;
          }
          assignment.stopProof = proof;
          // Check each exact attempt after stopping; checks do not accept work.
          for (const member of assignment.members) {
            if (member.checkIntent && !member.check) {
              assignment.state = "frozen";
              assignment.reason = "Check outcome is ambiguous; inspect without rerunning.";
              return;
            }
            if (state.config.check && !member.check) {
              member.checkIntent = true;
              await save();
              member.check = await work("check", { id: member.id, attempt: member.attempt,
                ...state.config.check, kind: "functional", governedScope: member.scope });
              await save();
            }
          }
          assignment.state = "stopped";
          assignment.reason = state.config.check ? "Per-bead checks recorded; separate acceptance required." :
            "Stopped; per-bead checks and separate acceptance remain required.";
        }
        if (state.config.singleAuthority) state.inventoryIssue = null;
        for (const assignment of state.assignments) {
          try { await reconcile(assignment); }
          catch (error) {
            assignment.state = "frozen";
            assignment.reason = error.code || "Unconfirmed reconciliation.";
            if (state.config.singleAuthority) state.inventoryIssue = error.message;
          }
        }
        await save();
        while (!state.stopRequested && !state.inventoryIssue && !boundedSignal.aborted && state.rounds.length < state.config.maxRounds &&
            state.assignments.length < state.config.maxAssignments) {
          const slots = state.config.capacity - state.assignments.filter(reserved).length;
          if (slots <= 0) break;
          state.metrics.collectorCalls++;
          const graph = await collect(pi, project, state.config.root, boundedSignal);
          if (state.source && !isDeepStrictEqual(state.source, graph.source)) fail("Tracker binding changed; retain reservations.");
          state.source ??= graph.source;
          if (state.config.singleAuthority) {
            const snapshot = await freshInventory();
            if (!snapshot) break;
            // Reclaim only ordinary old leaves outside this run, with satisfied
            // blockers. A project-wide admission fence is required for legacy
            // claims lacking trusted admission metadata. Time alone is no proof.
            let recovered = false;
            for (const node of graph.nodes) {
              if (state.assignments.some(a => a.members.some(m => m.id === node.id)) ||
                  node.status !== "in_progress" || node.disposition !== "not_open_unassigned" ||
                  node.kind !== "task" || !node.eligible_type || node.ownership_parent ||
                  !node.governance?.managed || !node.governance.ordinary ||
                  !node.governance.relations_supported || !node.governance.labels.includes("bdi-native-dummy") ||
                  Object.values(node.blockers).some(b => !["recorded_accepted", "closed_gate"].includes(b))) continue;
              const issue = await tracker.issue(node.id);
              const old = issue.metadata?.qrclipWork;
              if (!old?.attempt?.id || old.attempt.mode !== "delegate" || old.checked || old.accepted ||
                  old.refresh || old.fixture || typeof issue.assignee !== "string") continue;
              const admission = issue.metadata?.qrclipAdmission;
              const proof = admission ? reconcileOwnership(snapshot, admission) :
                snapshot.admissionsSettled === true ? { state: "unowned", proof: {
                  runtimeId: snapshot.runtimeId, revision: snapshot.revision, observedAt: snapshot.observedAt,
                  admissionsSettled: true, legacyAttempt: old.attempt.id } } : null;
              if (proof?.state !== "unowned") continue;
              const reservation = { paths: await canonicalPaths(project, old.paths),
                resources: state.config.resources[node.id] || [] };
              if (state.assignments.filter(reserved).some(a => conflict(a, reservation))) continue;
              state.reclaims ??= [];
              if (state.reclaims.some(r => r.id === node.id && r.attempt === old.attempt.id && r.state !== "recovered"))
                fail("Old recovery outcome is ambiguous; inspect without replay.");
              if (state.reclaims.length >= 32) fail("Old recovery bound reached.");
              const member = { id: node.id, attempt: old.attempt.id,
                scope: ancestry(node, graph, state.config.root.split(":")[1]) };
              const reclaim = { ...member, ...reservation, proof: proof.proof, state: "intent" };
              state.reclaims.push(reclaim);
              await save();
              await recoverUnowned(member, proof.proof);
              reclaim.state = "recovered";
              await save();
              recovered = true;
            }
            if (recovered) continue; // Recollect readiness after public writer recovery.
          }
          const consumed = new Set(state.assignments.filter(a => a.state !== "reclaimed").flatMap(a => a.members.map(m => m.id)));
          const candidates = eligible(graph, consumed);
          const round = { digest: graph.digest, eligible: candidates.map(n => n.id), selected: [], conflicts: [] };
          state.rounds.push(round);
          const wave = [];
          const chosen = new Set();
          for (const node of candidates) {
            if (chosen.has(node.id)) continue;
            if (state.assignments.filter(reserved).length >= state.config.capacity ||
                state.assignments.length >= state.config.maxAssignments) break;
            const group = [node];
            if (state.config.grouping === "related") {
              for (const other of candidates) {
                if (group.length >= state.config.maxGroup) break;
                if (other.id !== node.id && !chosen.has(other.id) && group.some(n => related(n, other))) group.push(other);
              }
            }
            const members = [];
            for (const n of group) {
              const packet = await work("packet", { id: n.id });
              if (packet.id !== n.id || packet.status !== "open" || packet.attempt || packet.fixture)
                fail("Selected packet changed; collect again before new admission.");
              const paths = await canonicalPaths(project, packet.paths);
              members.push({ id: n.id, scope: ancestry(n, graph, state.config.root.split(":")[1]),
                contract: sameContract(packet), paths });
            }
            const assignment = { id: randomUUID(), runId: state.runId, state: "preparing", members,
              paths: [...new Set(members.flatMap(m => m.paths))].sort(compare),
              resources: [...new Set(members.flatMap(m => state.config.resources[m.id] || []))].sort(compare) };
            assignment.admission = await admissionIdentity(project, state.runId, assignment.id, members);
            if (state.assignments.filter(reserved).some(a => conflict(a, assignment))) {
              round.conflicts.push(group.map(n => n.id));
              continue;
            }
            group.forEach(n => chosen.add(n.id));
            state.assignments.push(assignment);
            round.selected.push(group.map(n => n.id));
            await save(); // Reservations precede every writer or native side effect.
            try {
              for (const member of members) {
                if (boundedSignal.aborted) fail("Cancelled before preparation.");
                const prepared = await work("prepare", { id: member.id, mode: "delegate", governedScope: member.scope });
                if (prepared.id !== member.id || !/^[a-f0-9-]{36}$/.test(prepared.attempt) ||
                    !isDeepStrictEqual(sameContract(prepared.packet), member.contract))
                  fail("Preparation did not confirm the exact selected contract.");
                member.attempt = prepared.attempt;
                await save();
              }
              assignment.brief = JSON.stringify({ project, beads: members.map(m => ({
                id: m.id, attempt: m.attempt, ...m.contract })), resources: assignment.resources,
                result: "Return each bead ID with commands, failures, artifacts and limits; no acceptance." });
              if (Buffer.byteLength(assignment.brief) > 16000) fail("Exact assignment brief exceeds its bound.");
              assignment.briefSha256 = sha(assignment.brief);
              state.metrics.briefBytes += Buffer.byteLength(assignment.brief);
              assignment.state = "admitting";
              await save();
              wave.push(assignment);
            } catch (error) {
              assignment.state = "frozen";
              assignment.reason = error.code || "Unconfirmed preparation; no replay.";
              await save();
            }
          }
          await save();
          let launchTurn = Promise.resolve();
          await Promise.all(wave.map(async assignment => {
            const previousLaunch = launchTurn;
            let launched;
            launchTurn = new Promise(resolve => { launched = resolve; });
            try {
              state.metrics.nativeCalls++;
              assignment.result = await nativeAdmission(pi, session, ctx, callId, "admit", state.config,
                boundedSignal, { qualify, assignment, beforeLaunch: async () => {
                  await previousLaunch;
                  if (state.config.singleAuthority && !await freshInventory())
                    fail(state.inventoryIssue);
                }, onLaunch: launched });
            } catch (error) {
              assignment.state = "frozen";
              assignment.reason = error.code || "Unconfirmed admission; no replay.";
            } finally {
              launched();
            }
          }));
          // Shared state is published serially after all independent admissions.
          await save();
          state.stopRequested ||= boundedSignal.aborted;
          for (const assignment of wave) {
            try { await reconcile(assignment); }
            catch (error) {
              assignment.state = "frozen";
              assignment.reason = error.code || "Unconfirmed result/check.";
              if (state.config.singleAuthority) state.inventoryIssue = error.message;
            }
            await save();
          }
          if (!round.selected.length) break;
        }
        state.stopRequested ||= boundedSignal.aborted;
        state.state = state.inventoryIssue || state.assignments.some(reserved) ? "blocked" : state.stopRequested ? "stopped" : "idle";
        await save();
        return output(summary(state));
      } finally {
        active.delete(project);
        await unlink(lock);
      }
      function validate(value) {
        if (value.version !== 1 || value.project !== project || value.coordinator !== scope.state.actor ||
            value.bindingSha256 !== bindingSha256 ||
            !Array.isArray(value.assignments) || value.assignments.length > 32 ||
            !Array.isArray(value.rounds) || value.rounds.length > 32 ||
            value.assignments.some(a => !/^[a-f0-9-]{36}$/.test(a.id) ||
              !["preparing", "admitting", "frozen", "awaiting_stop", "stop_unconfirmed", "stopped", "reclaimed"].includes(a.state) ||
              !Array.isArray(a.members) || !bounded(a.members.length, 1, 4) ||
              a.members.some(m => !idPattern.test(m.id)) || !Array.isArray(a.paths) || !Array.isArray(a.resources) ||
              (a.admission && (!validAdmission(a.admission) || a.admission.project !== project ||
                a.admission.runId !== value.runId || a.admission.attemptId !== a.id ||
                !isDeepStrictEqual(a.admission.beadIds, a.members.map(m => m.id).sort()))) ||
              (a.state === "reclaimed" && (a.ownership?.state !== "unowned" || a.reclaimIntent ||
                !isDeepStrictEqual(a.ownership.proof?.admission, a.admission))) ||
              (a.state === "stopped" && !validStoppedSettlement(a.stopProof, a.result, a.admission,
                a.members, a.ownership))))
          fail("Scheduler journal binding, identity, stopped-owner evidence or bounds changed; inspect without replay.");
        configuration(value.config);
      }
    },
  });
}

function output(value) {
  return { content: [{ type: "text", text: JSON.stringify(value) }], details: value };
}
