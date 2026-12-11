import assert from "node:assert/strict";
import { execFile } from "node:child_process";
import { promisify } from "node:util";
import { mkdir, readdir, readFile, rename, symlink, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { release, version } from "node:os";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { collectSchedulerGraph, registerScheduler } from "../scheduler.mjs";
import { assignmentMarkers } from "../dispatch.mjs";
import { actor, execute, host, launch, loadCoordinator, primary, registerAdapter, result, sandbox, secondary, task } from "./host.mjs";

const Type = { Object: properties => ({ properties }), Union: anyOf => ({ anyOf }),
  Literal: value => ({ const: value }), String: options => ({ type: "string", ...options }) };
const root = "smt-4kd3p";
const third = "smt-4kd3p.3";
const fourth = "smt-4kd3p.4";
const bdi = fileURLToPath(new URL("../../../bin/bdi", import.meta.url));
const run = promisify(execFile);
const config = extra => ({ root: "grove:" + root, subagent_type: "fixture-worker", budgetMs: 1000, ...extra });
const journal = project => join(project.workspace, "bdi-scheduler.json");
const exactCheck = { command: process.execPath, args: ["-e",
  "const fs = require('node:fs'), assert = require('node:assert/strict'); " +
  "const id = process.env.QRCLIP_AGENT_WORK_ID, attempt = process.env.QRCLIP_WORK_CHECK_ATTEMPT; " +
  "assert.equal(fs.readFileSync(id + '.txt', 'utf8'), 'Implemented ' + id + ' ' + attempt + '\\n');"], budgetMs: 5000 };
const implement = s => async markers => {
  for (const { id, attempt } of markers)
    await writeFile(join(s.project.cwd, id + ".txt"), `Implemented ${id} ${attempt}\n`);
};
const invoke = (s, operation = "activate", input = config(), call = "scheduler_fixture") =>
  s.h.tools.find(tool => tool.name === "bdi_scheduler").execute(call,
    { operation, input: JSON.stringify(input) }, undefined, undefined, s.ctx);
const stopped = (receipt, { request }) => ({ ...request, stopped: true, state: "stopped",
  durable: true, final: true, admissionSettled: true, descendantsStopped: true,
  revision: 2, observedAt: Date.now(), receiptId: "invented-settlement-" + receipt.taskId,
  evidence: "Invented runtime positively acknowledged original child and admission settlement." });

async function setup(t, { qualify = () => {}, confirmStopped = async (receipt, _ctx, options) => stopped(receipt, options),
  session: changeSession, inventory, entry = false, evidenceProtection } = {}) {
  const s = await sandbox(t);
  const project = await s.project("grove");
  await s.policy([{ root: project.cwd, level: "delegation", ...(evidenceProtection && { evidenceProtection }) }]);
  const h = host();
  const ctx = h.ctx(project.cwd);
  await launch(h, ctx);
  const session = registerAdapter(h.pi);
  changeSession?.(session);
  if (entry) loadCoordinator(h.pi);
  else registerScheduler(h.pi, Type, session, { qualify, confirmStopped, inventory });
  const state = { s, project, h, ctx, calls: [], events: [], promptBytes: 0, collectorCalls: 0 };
  h.pi.exec = async (command, args, options) => {
    assert.equal(command, "bdi");
    state.collectorCalls++;
    const output = await run(bdi, args, { env: process.env, signal: options.signal,
      timeout: options.timeout, maxBuffer: 32 * 1024 * 1024 });
    return { ...output, code: 0, killed: false };
  };
  state.add = async (id, { paths = [id + ".txt"], priority = 2, dependencies = [],
    status = "open", labels = ["bdi-native-dummy"], parent = root, ...other } = {}) => {
    for (const path of paths) {
      await mkdir(join(project.cwd, path, ".."), { recursive: true });
      await writeFile(join(project.cwd, path), "Invented input for " + id + "\n");
    }
    await project.save({ id, issue_type: "task", title: "Invented " + id,
      description: "Implement the invented bounded result.", acceptance_criteria: "Exact per-bead functional check.",
      priority, labels, assignee: "", status,
      dependencies: [...(parent ? [{ id: parent, dependency_type: "parent-child" }] : []), ...dependencies],
      metadata: { qrclipWork: { version: 1, paths } }, ...other });
  };
  await state.add(root, { paths: [], parent: null, issue_type: "epic" });
  ctx.executeTool = async (name, args, options) => {
    assert.equal(name, "task");
    assert.ok(options.signal instanceof AbortSignal);
    const durable = JSON.parse(await readFile(journal(project), "utf8"));
    const markers = assignmentMarkers(args.prompt);
    const assignment = durable.assignments.find(a => a.members.some(m =>
      m.id === markers[0].id && m.attempt === markers[0].attempt));
    assert.equal(assignment.state, "admitting");
    assert.ok(assignment.paths.every(path => path.startsWith(project.cwd + "/")));
    const event = { ...task(args, "scheduler_fixture/" + (state.calls.length + 1)),
      parentToolCallId: "scheduler_fixture" };
    state.calls.push(markers.map(m => m.id));
    state.events.push(event);
    await state.beforeGuard?.(markers);
    const denied = await h.emit(event, ctx);
    if (denied?.block && state.expectBlocked) return { content: [{ type: "text", text: denied.reason }], isError: true };
    assert.equal(denied?.block, undefined, denied?.reason);
    state.promptBytes += Buffer.byteLength(args.prompt);
    await state.onNative?.(markers, event);
    if (state.lost) throw new Error("Invented lost native ACK");
    const response = result(event, { task_id: "st_invented_" + state.calls.length, status: "completed",
      ...(!state.omitWorkerIdentity && { runtime_id: "invented-authority-generation",
        worker_id: "invented-worker-" + assignment.id }) });
    await h.emit(response, ctx);
    return response;
  };
  return state;
}

test("integrated dummy CLI groups siblings, retains exact per-bead checks and measures overhead", async t => {
  const s = await setup(t);
  await s.add(secondary);
  await s.add(primary);
  s.onNative = implement(s);
  // This case requires the Task return report after two tracker receipts.
  // Other cases exercise deadlines; this one exercises successful delivery.
  const input = config({ check: exactCheck, budgetMs: 5000 });
  const output = await invoke(s, "activate", input);
  assert.equal(output.details.state, "idle");
  assert.deepEqual(s.calls, [[primary, secondary]]);
  assert.equal(output.details.assignments[0].state, "stopped");
  assert.equal(output.details.assignments[0].result.nativeReport.acceptance, false);
  assert.deepEqual(output.details.assignments[0].beads.map(m => m.checkPassed), [true, true]);
  for (const id of [primary, secondary]) {
    const issue = await s.project.issue(id);
    assert.equal(issue.status, "in_progress");
    assert.equal(issue.metadata.qrclipWork.checked.passed, true);
    assert.equal(issue.metadata.qrclipWork.accepted, undefined);
    assert.equal(issue.metadata.qrclipDispatch.taskId, "st_invented_1");
  }
  const durable = JSON.parse(await readFile(journal(s.project), "utf8"));
  assert.deepEqual(durable.rounds[0].selected, [[primary, secondary]]);
  assert.equal(durable.assignments[0].members.length, 2);
  assert.match(durable.assignments[0].briefSha256, /^[a-f0-9]{64}$/);
  const metrics = { ...output.details.metrics, guardedPromptBytes: s.promptBytes,
    trackerCommands: (await s.project.calls()).length };
  t.diagnostic("grouped-overhead " + JSON.stringify(metrics));
  const repeat = await invoke(s, "activate", input);
  assert.equal(repeat.details.assignments.length, 1);
  assert.equal(s.calls.length, 1);
});

test("one bead per worker uses the same eligibility and independent checks", async t => {
  const s = await setup(t);
  await s.add(secondary);
  await s.add(primary);
  s.onNative = implement(s);
  const output = await invoke(s, "activate", config({ grouping: "single", check: exactCheck }));
  assert.deepEqual(s.calls, [[primary], [secondary]]);
  assert.deepEqual(output.details.assignments.map(a => a.beads[0].checkPassed), [true, true]);
  t.diagnostic("single-overhead " + JSON.stringify({ ...output.details.metrics,
    guardedPromptBytes: s.promptBytes, trackerCommands: (await s.project.calls()).length }));
});

test("fresh CLI discovery joins the same activation after the first positively stopped assignment", async t => {
  const s = await setup(t);
  await s.add(primary);
  let discovered;
  s.onNative = async markers => {
    if (markers[0].id === primary) discovered = (await execute(s.h, s.ctx, "create", {
      title: "Invented discovered follow-up", objective: "Inspect the invented follow-up.",
      paths: [], parent: root, labels: ["bdi-native-dummy"],
    })).details.id;
  };
  const output = await invoke(s, "activate", config({ capacity: 1 }));
  assert.deepEqual(s.calls, [[primary], [discovered]]);
  assert.equal(output.details.assignments.length, 2);
  const durable = JSON.parse(await readFile(journal(s.project), "utf8"));
  assert.deepEqual(durable.rounds.slice(0, 2).map(r => r.eligible), [[primary], [discovered]]);
  assert.equal(s.collectorCalls, 3);
});

test("capacity, canonical path and shared-resource reservations survive reload and unconfirmed stops", async t => {
  const s = await setup(t, { confirmStopped: async () => null });
  await s.add(primary, { paths: ["src/one.txt"], priority: 0 });
  await s.add(secondary, { paths: ["src/one.txt"], priority: 1 });
  await s.add(third, { paths: ["src/three.txt"], priority: 2 });
  await s.add(fourth, { paths: ["src/four.txt"], priority: 3 });
  const input = config({ capacity: 2, grouping: "single", resources: {
    [primary]: ["fixture-device"], [third]: ["fixture-device"] } });
  const output = await invoke(s, "activate", input);
  assert.deepEqual(s.calls, [[primary], [fourth]]);
  assert.equal(output.details.state, "blocked");
  assert.ok(output.details.assignments.every(a => a.state === "awaiting_stop"));
  const durable = JSON.parse(await readFile(journal(s.project), "utf8"));
  assert.deepEqual(durable.rounds[0].conflicts, [[secondary], [third]]);
  const reloaded = host();
  const reloadedContext = reloaded.ctx(s.project.cwd);
  await launch(reloaded, reloadedContext);
  registerScheduler(reloaded.pi, Type, registerAdapter(reloaded.pi), { qualify() {} });
  reloadedContext.executeTool = () => assert.fail("Reload cannot redispatch an existing assignment");
  reloaded.pi.exec = () => assert.fail("Full capacity cannot collect/admit more work");
  s.h = reloaded;
  s.ctx = reloadedContext;
  await invoke(s, "activate", input, "later_call");
  assert.equal(s.calls.length, 2);
  assert.equal((await invoke(s, "stop", {})).details.stopRequested, true);
  const persisted = (await invoke(s, "status", {})).details;
  assert.ok(persisted.assignments.every(a => a.state === "stop_unconfirmed"));
  assert.equal(persisted.assignments[0].paths.length, 1);
  assert.equal(persisted.assignments[0].resources[0], "fixture-device");
});

test("a lost original ACK freezes resources and only its late exact receipt reconciles without redispatch", async t => {
  const s = await setup(t);
  await s.add(primary);
  s.lost = true;
  const input = config({ capacity: 1 });
  assert.equal((await invoke(s, "activate", input)).details.assignments[0].state, "frozen");
  await s.add(secondary);
  await invoke(s, "activate", input, "later_call");
  assert.equal(s.calls.length, 1);
  await s.h.emit(result(s.events[0], { task_id: "st_original_late", status: "completed",
    runtime_id: "invented-authority-generation", worker_id: "invented-late-worker" }), s.ctx);
  s.lost = false;
  await invoke(s, "activate", input);
  assert.deepEqual(s.calls, [[primary], [secondary]]);
});

test("a stop request is durable before cancellation, and an ambiguous task cannot free capacity", async t => {
  const s = await setup(t);
  await s.add(primary);
  await s.add(secondary, { priority: 3 });
  s.lost = true;
  s.onNative = async () => {
    const stop = await invoke(s, "stop", {});
    assert.equal(stop.details.resourcesRetained, true);
    assert.equal(JSON.parse(await readFile(journal(s.project), "utf8")).stopRequested, true);
  };
  const output = await invoke(s, "activate", config({ capacity: 1, grouping: "single" }));
  assert.deepEqual(s.calls, [[primary]]);
  assert.equal(output.details.stopRequested, true);
  assert.equal(output.details.assignments[0].state, "frozen");
});

test("uncertain preparation is never replayed even when the writer actually prepared", async t => {
  let preparations = 0;
  const s = await setup(t, { session: session => {
    const tracker = session.tracker;
    session.tracker = (...args) => {
      const actual = tracker(...args);
      return { ...actual, prepare: async (...input) => {
        preparations++;
        await actual.prepare(...input);
        throw new Error("Invented preparation response loss");
      } };
    };
  } });
  await s.add(primary);
  await s.add(secondary);
  const input = config({ capacity: 1, grouping: "single" });
  assert.equal((await invoke(s, "activate", input)).details.assignments[0].state, "frozen");
  assert.equal((await s.project.issue()).status, "hooked");
  assert.equal((await s.project.issue(secondary)).status, "open");
  await invoke(s, "activate", input);
  assert.equal(preparations, 1);
  assert.deepEqual(s.calls, []);
});

test("bad stopped-owner identity retains reservations despite native completed status", async t => {
  const s = await setup(t, { confirmStopped: async (receipt, _ctx, options) =>
    ({ ...stopped(receipt, options), taskId: "st_other" }) });
  await s.add(primary);
  assert.equal((await invoke(s)).details.assignments[0].state, "frozen");
});

test("negative per-bead checks stay separate from acceptance", async t => {
  const s = await setup(t);
  await s.add(primary);
  await s.add(secondary);
  const output = await invoke(s, "activate", config({ check: { command: "/bin/false", args: [], budgetMs: 5000 } }));
  assert.deepEqual(output.details.assignments[0].beads.map(m => m.checkPassed), [false, false]);
  for (const id of [primary, secondary]) {
    assert.equal((await s.project.issue(id)).status, "in_progress");
    await assert.rejects(execute(s.h, s.ctx, "accept", { id,
      attempt: (await s.project.issue(id)).metadata.qrclipWork.attempt.id }), /passing check/);
  }
});

test("actual coordinator entry refuses ready parallel work before any intent or preparation", async t => {
  const s = await setup(t, { entry: true });
  await s.add(primary);
  await s.add(secondary);
  const input = config({ capacity: 2, grouping: "single" });
  const graph = await collectSchedulerGraph(s.h.pi, s.project.cwd, input.root);
  for (const id of [primary, secondary]) {
    const node = graph.nodes.find(n => n.id === id);
    assert.equal(node.disposition, "ready");
    assert.equal(node.kind, "task");
    assert.ok(node.governance.managed && node.governance.ordinary && node.governance.relations_supported);
    assert.ok(node.governance.labels.includes("bdi-native-dummy"));
  }
  const before = await Promise.all([primary, secondary].map(id => s.project.issue(id)));
  const unsupported = process.platform !== "linux";
  await assert.rejects(invoke(s, "activate", input), {
    code: unsupported ? "native-guard-unavailable" : "native-schema-unavailable",
  });
  assert.equal((await invoke(s, "status", {})).details.state, "absent");
  assert.equal(s.collectorCalls, 1);
  assert.deepEqual((await readdir(s.project.workspace)).filter(name =>
    /^bdi-(scheduler|native-admission)/.test(name)), []);
  assert.deepEqual(await Promise.all([primary, secondary].map(id => s.project.issue(id))), before);
  assert.deepEqual(s.calls, []);
});

test("WSL scheduler reaches ordinary Task qualification under default archive protection", async t => {
  if (process.platform !== "linux" || !/microsoft|wsl/i.test(`${release()} ${version()}`)) return;
  const s = await setup(t, { entry: true });
  await s.add(primary);
  await assert.rejects(invoke(s, "activate", config()), { code: "native-schema-unavailable" });
  assert.equal((await invoke(s, "status", {})).details.state, "absent");
  assert.deepEqual(s.calls, []);
});

test("WSL scheduler isolation policy refuses before scheduler intent or preparation", async t => {
  if (process.platform !== "linux" || !/microsoft|wsl/i.test(`${release()} ${version()}`)) return;
  const s = await setup(t, { entry: true, evidenceProtection: { mode: "isolation" } });
  await s.add(primary);
  await assert.rejects(invoke(s, "activate", config()), {
    code: "native-guard-unavailable",
    message: /refuses WSL when evidence protection requires isolation/,
  });
  assert.equal((await invoke(s, "status", {})).details.state, "absent");
  assert.deepEqual(s.calls, []);
});

test("existing graph rules exclude deferred expiry, ordinary administrative closure, gates and dependency cycles", async t => {
  const s = await setup(t);
  await s.add(primary, { status: "closed" });
  await s.add(secondary, { dependencies: [{ id: primary, dependency_type: "blocks" }] });
  await s.add(third, { status: "deferred", defer_until: "2000-01-01T00:00:00Z" });
  await s.add(fourth, { dependencies: [{ id: third, dependency_type: "blocks" }] });
  await s.add("smt-gate", { issue_type: "gate", status: "open" });
  await s.add("smt-gated", { dependencies: [{ id: "smt-gate", dependency_type: "blocks" }] });
  await s.add("smt-cycle1", { dependencies: [{ id: "smt-cycle2", dependency_type: "blocks" }] });
  await s.add("smt-cycle2", { dependencies: [{ id: "smt-cycle1", dependency_type: "blocks" }] });
  assert.deepEqual((await invoke(s)).details.assignments, []);
  assert.deepEqual(s.calls, []);
  // Writer independently refuses the same open dependent of an unaccepted closure.
  await assert.rejects(execute(s.h, s.ctx, "prepare", { id: secondary }), /open or its evidence is stale/);
  const gate = await s.project.issue("smt-gate");
  await s.project.save({ ...gate, status: "closed", closed_at: "2026-01-01T00:00:00Z" });
  const output = await invoke(s);
  assert.deepEqual(s.calls, [["smt-gated"]]);
  assert.equal(output.details.assignments[0].state, "stopped");
});

test("accepted ordinary dependency uses the writer's fresh evidence and a changed source cannot admit", async t => {
  const s = await setup(t);
  await s.add(primary);
  const prepared = await execute(s.h, s.ctx, "prepare", { id: primary, mode: "direct" });
  const attempt = prepared.details.attempt;
  await execute(s.h, s.ctx, "check", { id: primary, attempt, command: "/bin/true", args: [],
    kind: "functional", budgetMs: 5000 });
  await execute(s.h, s.ctx, "accept", { id: primary, attempt });
  await s.add(secondary, { dependencies: [{ id: primary, dependency_type: "blocks" }] });
  await writeFile(join(s.project.cwd, primary + ".txt"), "Changed accepted input.\n");
  const output = await invoke(s);
  assert.equal(output.details.assignments[0].state, "frozen");
  assert.equal(output.details.assignments[0].reason, "blocked");
  assert.deepEqual(s.calls, []);
  assert.equal((await s.project.issue(secondary)).status, "open");
});

test("path aliases cannot evade canonical reservations", async t => {
  const s = await setup(t, { confirmStopped: async () => null });
  await s.add(primary, { paths: ["src/one.txt"], priority: 0 });
  await s.add(secondary, { paths: ["other.txt"], priority: 1 });
  await symlink(join(s.project.cwd, "src"), join(s.project.cwd, "alias"));
  const issue = await s.project.issue(secondary);
  issue.metadata.qrclipWork.paths = ["alias/one.txt"];
  await s.project.save(issue);
  const output = await invoke(s, "activate", config({ grouping: "single" }));
  assert.deepEqual(s.calls, [[primary]]);
  assert.equal(output.details.assignments.length, 1);
  assert.deepEqual(JSON.parse(await readFile(journal(s.project), "utf8")).rounds[0].conflicts, [[secondary]]);
});

test("capacity permits two independent native calls concurrently after deterministic selection", async t => {
  const s = await setup(t);
  await s.add(primary);
  await s.add(secondary);
  let running = 0;
  let maximum = 0;
  let both;
  const gate = new Promise(resolve => { both = resolve; });
  s.onNative = async () => {
    maximum = Math.max(maximum, ++running);
    if (running === 2) both();
    await gate;
    running--;
  };
  const output = await invoke(s, "activate", config({ grouping: "single", capacity: 2 }));
  assert.equal(maximum, 2);
  assert.deepEqual(s.calls, [[primary], [secondary]]);
  assert.ok(output.details.assignments.every(a => a.state === "stopped"));
});

test("dispatch rechecks persisted ownership scope after preparation", async t => {
  const s = await setup(t);
  await s.add(primary);
  s.expectBlocked = true;
  s.beforeGuard = async () => {
    const issue = await s.project.issue();
    issue.dependencies = [{ id: "smt-other-root", dependency_type: "parent-child" }];
    await s.project.save(issue);
  };
  const output = await invoke(s);
  assert.equal(output.details.assignments[0].state, "frozen");
  const issue = await s.project.issue();
  assert.equal(issue.status, "hooked");
  assert.equal(issue.metadata.qrclipDispatch, undefined);
});

test("separate per-bead checks and acceptance cannot omit or replace the prepared ownership scope", async t => {
  const s = await setup(t);
  await s.add(primary);
  s.onNative = implement(s);
  const output = await invoke(s, "activate", config({ check: exactCheck }));
  assert.equal(output.details.assignments[0].beads[0].checkPassed, true);
  const issue = await s.project.issue();
  const attempt = issue.metadata.qrclipWork.attempt.id;
  issue.dependencies = [{ id: "smt-other-root", dependency_type: "parent-child" }];
  await s.project.save(issue);
  await assert.rejects(execute(s.h, s.ctx, "check", { id: primary, attempt, ...exactCheck,
    kind: "functional" }), /ownership path/);
  await assert.rejects(execute(s.h, s.ctx, "accept", { id: primary, attempt }), /ownership path/);
  await assert.rejects(execute(s.h, s.ctx, "accept", { id: primary, attempt, governedScope: {
    path: [primary, "smt-other-root"], parent: "smt-other-root", label: "bdi-native-dummy",
  } }), /cannot transfer/);
  assert.equal((await s.project.issue()).status, "in_progress");
  assert.equal((await s.project.issue()).metadata.qrclipWork.accepted, undefined);
});

test("a fresh accepted ordinary prerequisite admits, while a check alone still cannot release its dependent", async t => {
  const s = await setup(t);
  await s.add(primary);
  const prepared = (await execute(s.h, s.ctx, "prepare", { id: primary, mode: "direct" })).details;
  await execute(s.h, s.ctx, "check", { id: primary, attempt: prepared.attempt,
    command: "/bin/true", args: [], kind: "functional", budgetMs: 5000 });
  await s.add(secondary, { dependencies: [{ id: primary, dependency_type: "blocks" }] });
  assert.deepEqual((await invoke(s)).details.assignments, []);
  await execute(s.h, s.ctx, "accept", { id: primary, attempt: prepared.attempt });
  const output = await invoke(s);
  assert.deepEqual(s.calls, [[secondary]]);
  assert.equal(output.details.assignments[0].state, "stopped");
  assert.equal((await s.project.issue(secondary)).metadata.qrclipWork.accepted, undefined);
});

test("retargeted closed gates invalidate prepared dispatch through the existing writer", async t => {
  const s = await setup(t);
  await s.add("smt-gate", { issue_type: "gate", status: "closed", closed_at: "2026-01-01T00:00:00Z" });
  await s.add(primary, { dependencies: [{ id: "smt-gate", dependency_type: "blocks" }] });
  s.expectBlocked = true;
  s.beforeGuard = async () => {
    const gate = await s.project.issue("smt-gate");
    await s.project.save({ ...gate, await_id: "invented-replacement-target" });
  };
  const output = await invoke(s);
  assert.equal(output.details.assignments[0].state, "frozen");
  assert.equal((await s.project.issue()).metadata.qrclipDispatch, undefined);
});

test("escaping symlinks fail before preparation and configuration changes cannot transfer reservations", async t => {
  const s = await setup(t);
  await s.add(primary);
  await symlink(resolve(s.project.cwd, ".."), join(s.project.cwd, "escape"));
  const issue = await s.project.issue();
  issue.metadata.qrclipWork.paths = ["escape/outside.txt"];
  await s.project.save(issue);
  await assert.rejects(invoke(s), /inside the checkout/);
  assert.equal((await s.project.issue()).status, "open");
  assert.deepEqual(s.calls, []);
  await assert.rejects(invoke(s, "activate", config({ capacity: 1 })), /configuration changed/);
});

test("an ambiguous check cannot be replayed or mistaken for stopped/released work", async t => {
  let checks = 0;
  const s = await setup(t, { session: session => {
    const tracker = session.tracker;
    session.tracker = (...args) => {
      const actual = tracker(...args);
      return { ...actual, check: async (...input) => {
        checks++;
        await actual.check(...input);
        throw new Error("Invented lost check acknowledgement");
      } };
    };
  } });
  await s.add(primary);
  const input = config({ capacity: 1, check: { command: "/bin/true", args: [], budgetMs: 5000 } });
  assert.equal((await invoke(s, "activate", input)).details.assignments[0].state, "frozen");
  await invoke(s, "activate", input);
  assert.equal(checks, 1);
  assert.equal(s.calls.length, 1);
  assert.equal((await s.project.issue()).metadata.qrclipWork.accepted, undefined);
  const value = JSON.parse(await readFile(journal(s.project), "utf8"));
  value.assignments[0].state = "stopped";
  delete value.assignments[0].stopProof;
  await writeFile(journal(s.project), JSON.stringify(value));
  await assert.rejects(invoke(s), /stopped-owner evidence/);
});

test("a consumed legacy bridge slot cannot become an independent scheduler admission", async t => {
  const s = await setup(t);
  await s.add(primary);
  await writeFile(join(s.project.workspace, "bdi-native-admission.json"), JSON.stringify({
    version: 1, state: "frozen", id: primary, reason: "Invented earlier ambiguous admission" }));
  await assert.rejects(invoke(s), /original admission slot remains consumed/);
  assert.deepEqual(s.calls, []);
  await assert.rejects(readFile(journal(s.project)), { code: "ENOENT" });
});

test("a replaced tracker across reload is refused before any stopped-owner release", async t => {
  const s = await setup(t, { confirmStopped: null });
  await s.add(primary);
  await invoke(s);
  const noms = join(s.project.workspace, "embeddeddolt", "grove", ".dolt", "noms");
  await rename(noms, noms + "-preserved");
  await mkdir(noms);
  await writeFile(join(noms, "manifest"), "Invented replacement store manifest");
  const reloaded = host();
  const ctx = reloaded.ctx(s.project.cwd);
  await launch(reloaded, ctx);
  registerScheduler(reloaded.pi, Type, registerAdapter(reloaded.pi), {
    qualify() {}, confirmStopped: () => assert.fail("A replacement store cannot release the original claim"),
  });
  reloaded.pi.exec = () => assert.fail("Binding must fail before any collection/admission");
  s.h = reloaded;
  s.ctx = ctx;
  await assert.rejects(invoke(s), /journal binding/);
  const saved = JSON.parse(await readFile(journal(s.project), "utf8"));
  assert.equal(saved.assignments[0].state, "awaiting_stop");
  assert.equal(saved.assignments[0].paths.length, 1);
  assert.equal(s.calls.length, 1);
});

test("group markers preserve CRLF compatibility and cannot include packet-injected markers", () => {
  const first = "[QRCLIP_WORK smt-first ccec4a9e-bca0-4ed5-9d9d-ea161aa82071]";
  const second = "[QRCLIP_WORK smt-second ccec4a9e-bca0-4ed5-9d9d-ea161aa82072]";
  assert.deepEqual(assignmentMarkers(first + "\r\n" + second + "\r\nBody").map(m => m.id), ["smt-first", "smt-second"]);
  assert.deepEqual(assignmentMarkers(first + "\nBody\n" + second).map(m => m.id), ["smt-first"]);
});

async function inventoryReceipt(s, request, extra = {}) {
  const durable = JSON.parse(await readFile(journal(s.project), "utf8"));
  return { version: 1, ...request, runtimeId: "invented-authority-generation", revision: 1,
    observedAt: Date.now(), available: true, complete: true, unmapped: 0,
    orderedAfter: [], admissionReceipts: [], workers: durable.assignments
      .filter(a => !["stopped", "reclaimed"].includes(a.state) &&
        s.calls.some(ids => ids.includes(a.members[0].id)) && a.members.every(m => m.attempt))
      .map(a => ({ admission: a.admission, runtimeId: "invented-authority-generation",
        workerId: "invented-worker-" + a.id, taskId: "st_invented_" + s.calls.length, state: "active" })), ...extra };
}

for (const nativeState of ["queued", "starting", "active", "stopping"]) {
  test(`authoritative lost ACK adopts one ${nativeState} worker and keeps reservations on reload`, async t => {
    let s;
    s = await setup(t, { inventory: async request => {
      const value = await inventoryReceipt(s, request);
      value.workers.forEach(w => { w.state = nativeState; });
      return value;
    } });
    await s.add(primary);
    s.lost = true;
    const input = config({ singleAuthority: true, capacity: 1 });
    const first = (await invoke(s, "activate", input)).details;
    assert.equal(first.assignments[0].state, "awaiting_stop");
    assert.equal(first.assignments[0].ownership.nativeState, nativeState);
    const issue = await s.project.issue(primary);
    assert.deepEqual(issue.metadata.qrclipAdmission, first.assignments[0].admission);
    assert.equal(issue.metadata.qrclipDispatch, undefined);
    assert.equal(first.assignments[0].admission.runId, first.runId);
    const reloaded = host();
    const ctx = reloaded.ctx(s.project.cwd);
    await launch(reloaded, ctx);
    registerScheduler(reloaded.pi, Type, registerAdapter(reloaded.pi), { qualify() {},
      inventory: request => inventoryReceipt(s, request) });
    ctx.executeTool = () => assert.fail("Adopted worker must never be redispatched");
    s.h = reloaded;
    s.ctx = ctx;
    await invoke(s, "activate", input, "later_call");
    assert.equal(s.calls.length, 1);
    assert.equal((await invoke(s, "status", {})).details.assignments[0].ownership.state, "owned");
  });
}

test("authoritative unavailable inventory blocks before preparation; incomplete and unmapped snapshots freeze", async t => {
  let s, extra = {};
  s = await setup(t, { inventory: request => inventoryReceipt(s, request, extra) });
  await s.add(primary);
  const input = config({ singleAuthority: true, capacity: 2 });
  for (const invalid of [{ complete: false }, { available: false }, { unmapped: 1 }]) {
    extra = invalid;
    const output = (await invoke(s, "activate", input)).details;
    assert.equal(output.state, "blocked");
    assert.match(output.inventoryIssue, /inventory/i);
    assert.equal((await s.project.issue(primary)).status, "open");
    assert.equal(s.calls.length, 0);
  }
  extra = {};
  s.lost = true;
  await invoke(s, "activate", input);
  await s.add(secondary);
  extra = { complete: false };
  assert.equal((await invoke(s, "activate", input)).details.assignments[0].state, "frozen");
  assert.equal(s.calls.length, 1);
  assert.equal((await s.project.issue(secondary)).status, "open");
});

test("authoritative mode cannot be enabled by a caller-supplied inventory or missing provider", async t => {
  const s = await setup(t);
  await s.add(primary);
  await assert.rejects(invoke(s, "activate", config({ singleAuthority: true, inventory: {} })), { code: "input" });
  const output = (await invoke(s, "activate", config({ singleAuthority: true }))).details;
  assert.match(output.inventoryIssue, /No qualified/);
  assert.equal(output.state, "blocked");
  assert.equal(s.calls.length, 0);
  assert.equal((await s.project.issue(primary)).status, "open");
});

test("authoritative empty inventory cannot replay until ordered, then re-prepares a fresh attempt", async t => {
  let s, ordered = false;
  s = await setup(t, { inventory: async request => {
    const value = await inventoryReceipt(s, request);
    if (s.calls.length < 2) value.workers = [];
    if (ordered) {
      const durable = JSON.parse(await readFile(journal(s.project), "utf8"));
      value.orderedAfter = durable.assignments.map(a => a.id);
    }
    return value;
  } });
  await s.add(primary);
  s.lost = true;
  const input = config({ singleAuthority: true, capacity: 1, maxAssignments: 2 });
  const first = (await invoke(s, "activate", input)).details;
  assert.equal(first.assignments[0].state, "frozen");
  await invoke(s, "activate", input);
  assert.equal(s.calls.length, 1);
  ordered = true;
  s.lost = false;
  const replaced = (await invoke(s, "activate", input)).details;
  assert.equal(replaced.assignments[0].state, "reclaimed");
  assert.equal(replaced.assignments[1].state, "stopped");
  assert.notEqual(replaced.assignments[0].beads[0].attempt, replaced.assignments[1].beads[0].attempt);
  assert.notEqual(replaced.assignments[0].admission.attemptId, replaced.assignments[1].admission.attemptId);
  assert.equal(s.calls.length, 2);
  assert.ok(s.collectorCalls >= 2);
});

test("authoritative conflicting workers freeze the run even with spare capacity", async t => {
  let s, duplicate = false;
  s = await setup(t, { inventory: async request => {
    const value = await inventoryReceipt(s, request);
    if (duplicate && value.workers.length)
      value.workers.push({ ...value.workers[0], workerId: "invented-conflicting-worker" });
    return value;
  } });
  await s.add(primary);
  s.lost = true;
  const input = config({ singleAuthority: true, capacity: 2, grouping: "single" });
  await invoke(s, "activate", input);
  await s.add(secondary);
  duplicate = true;
  const output = (await invoke(s, "activate", input)).details;
  assert.equal(output.assignments[0].state, "frozen");
  assert.match(output.inventoryIssue, /conflicting/);
  assert.equal(s.calls.length, 1);
  assert.equal((await s.project.issue(secondary)).status, "open");
});

test("single authority reclaims only eligible old unowned in-progress leaves after a settled admission fence", async t => {
  let s;
  s = await setup(t, { inventory: request => inventoryReceipt(s, request, { admissionsSettled: true }) });
  const old = "ccec4a9e-bca0-4ed5-9d9d-ea161aa82079";
  const metadata = { qrclipWork: { version: 1, paths: [], attempt: {
    id: old, mode: "delegate", coordinator: "invented-old-coordinator", sources: {}, prerequisites: {} } } };
  await s.add(primary, { status: "in_progress", assignee: "omo:" + old, paths: [], metadata });
  await s.add(secondary, { status: "in_progress", assignee: "omo:" + old, paths: [], metadata,
    dependencies: [{ id: primary, dependency_type: "blocks" }] });
  const output = (await invoke(s, "activate", config({ singleAuthority: true, capacity: 1 }))).details;
  assert.deepEqual(s.calls, [[primary]]);
  assert.equal(output.reclaims[0].state, "recovered");
  assert.equal(output.reclaims[0].attempt, old);
  assert.notEqual(output.assignments[0].beads[0].attempt, old);
  assert.equal((await s.project.issue(secondary)).metadata.qrclipWork.attempt.id, old);
  assert.equal((await s.project.issue(primary)).metadata.qrclipWork.accepted, undefined);
});

test("fenced replacement recollects eligibility and cannot bypass a newly open prerequisite", async t => {
  let s, ordered = false;
  s = await setup(t, { inventory: async request => {
    const value = await inventoryReceipt(s, request, { workers: [] });
    if (ordered) value.orderedAfter = JSON.parse(await readFile(journal(s.project), "utf8")).assignments.map(a => a.id);
    return value;
  } });
  await s.add(primary);
  s.lost = true;
  const input = config({ singleAuthority: true, capacity: 1 });
  await invoke(s, "activate", input);
  await s.add(secondary, { labels: [] });
  const issue = await s.project.issue(primary);
  await s.project.save({ ...issue, dependencies: [...issue.dependencies,
    { id: secondary, dependency_type: "blocks" }] });
  ordered = true;
  const output = (await invoke(s, "activate", input)).details;
  assert.equal(output.assignments[0].state, "reclaimed");
  assert.equal((await s.project.issue(primary)).status, "open");
  assert.equal(s.calls.length, 1);
});

test("old claims without a project-wide settled admission fence stay untouched", async t => {
  let s;
  s = await setup(t, { inventory: request => inventoryReceipt(s, request) });
  const old = "ccec4a9e-bca0-4ed5-9d9d-ea161aa82079";
  await s.add(primary, { paths: [], status: "in_progress", assignee: "omo:" + old,
    metadata: { qrclipWork: { version: 1, paths: [], attempt: {
      id: old, mode: "delegate", coordinator: "invented-old", sources: {}, prerequisites: {} } } } });
  const output = (await invoke(s, "activate", config({ singleAuthority: true }))).details;
  assert.equal(output.reclaims.length, 0);
  assert.equal(s.calls.length, 0);
  assert.equal((await s.project.issue(primary)).metadata.qrclipWork.attempt.id, old);
});

test("a native ACK conflicting with inventory worker identity freezes with spare capacity", async t => {
  let s;
  s = await setup(t, { inventory: async request => {
    const value = await inventoryReceipt(s, request);
    value.workers.forEach(w => { w.taskId = "invented-conflicting-task"; });
    return value;
  } });
  await s.add(primary);
  const output = (await invoke(s, "activate", config({ singleAuthority: true, capacity: 2 }))).details;
  assert.equal(output.assignments[0].state, "frozen");
  assert.match(output.inventoryIssue, /identities conflict/);
  assert.equal(s.calls.length, 1);
});

test("inventory cannot override conflicting guarded tracker admission metadata", async t => {
  let s;
  s = await setup(t, { inventory: request => inventoryReceipt(s, request) });
  await s.add(primary);
  s.lost = true;
  const input = config({ singleAuthority: true, capacity: 2 });
  await invoke(s, "activate", input);
  const issue = await s.project.issue(primary);
  await s.project.save({ ...issue, metadata: { ...issue.metadata,
    qrclipAdmission: { ...issue.metadata.qrclipAdmission, runId: "invented-other-run" } } });
  await s.add(secondary);
  const output = (await invoke(s, "activate", input)).details;
  assert.equal(output.assignments[0].state, "frozen");
  assert.match(output.inventoryIssue, /guarded tracker admission/);
  assert.equal(s.calls.length, 1);
  assert.equal((await s.project.issue(secondary)).status, "open");
});

test("uncertain authoritative recovery is durable and never replayed", async t => {
  let s, ordered = false, recoveries = 0;
  s = await setup(t, { inventory: async request => {
    const value = await inventoryReceipt(s, request, { workers: [] });
    if (ordered) value.orderedAfter = JSON.parse(await readFile(journal(s.project), "utf8")).assignments.map(a => a.id);
    return value;
  }, session: session => {
    const tracker = session.tracker;
    session.tracker = (...args) => {
      const actual = tracker(...args);
      return { ...actual, recover: async (...input) => {
        recoveries++;
        await actual.recover(...input);
        throw new Error("Invented recovery response loss");
      } };
    };
  } });
  await s.add(primary);
  s.lost = true;
  const input = config({ singleAuthority: true, capacity: 1 });
  await invoke(s, "activate", input);
  ordered = true;
  assert.equal((await invoke(s, "activate", input)).details.assignments[0].state, "frozen");
  assert.equal((await s.project.issue(primary)).status, "open");
  await invoke(s, "activate", input);
  assert.equal(recoveries, 1);
  assert.equal(s.calls.length, 1);
});

test("settlement of queued or unknown work cannot release group capacity, paths or resources", async t => {
  let nativeState = "queued";
  const s = await setup(t, { confirmStopped: async (receipt, _ctx, options) =>
    ({ ...stopped(receipt, options), state: nativeState }) });
  await s.add(primary, { paths: ["out/shared.txt"] });
  await s.add(secondary, { paths: ["out/shared.txt"] });
  await s.add(third, { paths: ["out/third.txt"], priority: 3 });
  const input = config({ capacity: 1, maxGroup: 2, resources: { [primary]: ["invented-offline-resource"] } });
  for (const state of ["queued", "unknown"]) {
    nativeState = state;
    const output = (await invoke(s, "activate", input)).details;
    assert.equal(output.state, "blocked");
    assert.equal(output.assignments[0].state, "frozen");
    assert.deepEqual(output.assignments[0].beads.map(m => m.id), [primary, secondary]);
    assert.deepEqual(output.assignments[0].resources, ["invented-offline-resource"]);
    assert.deepEqual(output.assignments[0].paths, [join(s.project.cwd, "out/shared.txt")]);
    assert.deepEqual(s.calls, [[primary, secondary]]);
    assert.equal((await s.project.issue(third)).status, "open");
  }
});

test("completed receipt without original worker identity retains reservations", async t => {
  const s = await setup(t, { confirmStopped: () => assert.fail("Unknown identity must not query stop") });
  await s.add(primary);
  s.omitWorkerIdentity = true;
  const output = (await invoke(s)).details;
  assert.equal(output.assignments[0].state, "awaiting_stop");
  assert.equal(output.assignments[0].result.workerIdentity, null);
  assert.equal(output.assignments[0].paths.length, 1);
});

test("durable exact settlement reloads without another stop query and rejects altered evidence", async t => {
  const s = await setup(t);
  await s.add(primary);
  const input = config({ capacity: 1 });
  const first = (await invoke(s, "activate", input)).details;
  assert.equal(first.assignments[0].state, "stopped");
  assert.equal((await s.project.issue(primary)).status, "in_progress");
  assert.equal((await s.project.issue(primary)).metadata.qrclipWork.accepted, undefined);
  const durable = JSON.parse(await readFile(journal(s.project), "utf8"));
  const h = host();
  const ctx = h.ctx(s.project.cwd);
  await launch(h, ctx);
  registerScheduler(h.pi, Type, registerAdapter(h.pi), { qualify() {},
    confirmStopped: () => assert.fail("Settled assignment must not query stop again") });
  ctx.executeTool = () => assert.fail("Settled assignment cannot redispatch");
  h.pi.exec = s.h.pi.exec;
  s.h = h;
  s.ctx = ctx;
  assert.equal((await invoke(s, "activate", input)).details.assignments[0].state, "stopped");
  for (const mutate of [
    proof => { proof.admission.runId = "invented-other-run"; },
    proof => { proof.worker.workerId = "invented-other-worker"; },
    proof => { proof.members[0].attempt = "ccec4a9e-bca0-4ed5-9d9d-ea161aa82079"; },
    proof => { delete proof.admissionSettled; },
  ]) {
    const changed = structuredClone(durable);
    mutate(changed.assignments[0].stopProof);
    await writeFile(journal(s.project), JSON.stringify(changed));
    await assert.rejects(invoke(s, "status", {}), /stopped-owner evidence/);
  }
});

test("bounded configuration rejects invalid limits, and a crash lock is never automatically reclaimed", async t => {
  const s = await setup(t);
  for (const input of [config({ capacity: 0 }), config({ capacity: 5 }), config({ maxRounds: 33 }),
    config({ grouping: "guess" }), config({ resources: { [primary]: ["invalid resource"] } })])
    await assert.rejects(invoke(s, "activate", input), { code: "input" });
  await writeFile(join(s.project.workspace, "bdi-scheduler-lock.json"), "{\"coordinator\":\"invented-crashed-owner\"}");
  await assert.rejects(invoke(s), { code: "EEXIST" });
  assert.deepEqual(s.calls, []);
});
