import assert from "node:assert/strict";
import { readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { test } from "node:test";
import { release, version } from "node:os";
import { registerAdmissionBridge, qualifyNativeAdmission } from "../native-admission.mjs";
import { actor, attempt, attempt2, host, launch, loadCoordinator, primary,
  registerAdapter, result, sandbox, secondary, task } from "./host.mjs";

const Type = { Object: properties => ({ properties }), Union: anyOf => ({ anyOf }),
  Literal: value => ({ const: value }), String: options => ({ type: "string", ...options }) };
const request = (id = primary, prepared = attempt) => ({ id, attempt: prepared,
  subagent_type: "fixture-worker", budgetMs: 1000 });
const invoke = (h, ctx, operation = "admit", input = request(), callId = "bridge_fixture", signal) =>
  h.tools.find(tool => tool.name === "bdi_native_admission").execute(callId,
    { operation, input: JSON.stringify(input) }, signal, undefined, ctx);
const journal = project => join(project.workspace, "bdi-native-admission.json");

async function setup(t, { qualify = () => {}, native = "admitted", production = false } = {}) {
  const s = await sandbox(t);
  const project = await s.project("harbor");
  await project.prepare();
  const ordinary = await project.issue();
  await project.save({ ...ordinary, issue_type: "task", labels: ["bdi-native-dummy"] });
  await s.policy([{ root: project.cwd, level: "delegation" }]);
  const h = host();
  registerAdmissionBridge(h.pi, Type, registerAdapter(h.pi), production ? {} : { qualify });
  const ctx = h.ctx(project.cwd);
  await launch(h, ctx);
  let calls = 0;
  let admission;
  ctx.executeTool = async (name, args, options) => {
    calls++;
    assert.equal(name, "task");
    assert.equal(args.run_in_background, false);
    assert.equal(args.subagent_type, "fixture-worker");
    assert.ok(options.signal instanceof AbortSignal);
    assert.equal(JSON.parse(await readFile(journal(project), "utf8")).state, "intent");
    admission = { ...task(args, "bridge_fixture/1"), parentToolCallId: "bridge_fixture" };
    if (native === "no-hooks") return { details: { task_id: "st_forged", status: "running" } };
    const blocked = await h.emit(admission, ctx);
    if (blocked?.block) throw new Error(blocked.reason);
    if (native === "lost") throw new Error("Invented lost ACK");
    const response = result(admission, native === "rejected" ?
      { status: "error", error_message: "Invented native rejection" } :
      { task_id: "st_harbor_dummy", status: "completed" });
    const amended = await h.emit(response, ctx);
    if (native === "throw-after-receipt") throw new Error("Invented return transport failure");
    return amended || response;
  };
  return { s, project, h, ctx, calls: () => calls, admission: () => admission };
}

test("the ordinary adapter stays opt-in; the coordinator entry shares one guard and work tool", () => {
  const h = host();
  assert.deepEqual(h.tools.map(tool => tool.name), ["beads_work"]);
  loadCoordinator(h.pi);
  loadCoordinator(h.pi);
  h.reload();
  assert.deepEqual(h.tools.map(tool => tool.name), ["beads_work", "bdi_native_admission", "bdi_scheduler"]);
});

test("one guarded admission persists a compact native receipt and repeats across reload never launch", async t => {
  const s = await setup(t);
  const output = await invoke(s.h, s.ctx);
  assert.equal(output.details.state, "admitted");
  assert.equal(output.details.taskId, "st_harbor_dummy");
  assert.equal(output.details.nativeStatus, "completed");
  assert.equal(output.details.coordinator, actor);
  assert.equal(output.details.toolCallId, "bridge_fixture/1");
  const stored = JSON.parse(await readFile(journal(s.project), "utf8"));
  assert.equal(stored.state, "admitted");
  assert.match(stored.receipt.resultSha256, /^[a-f0-9]{64}$/);
  assert.equal((await s.project.issue()).metadata.qrclipWork.accepted, undefined);
  assert.equal((await s.project.issue()).status, "in_progress");
  assert.deepEqual((await invoke(s.h, s.ctx, "admit", request(), "later_call")).details, output.details);
  const reopened = host();
  loadCoordinator(reopened.pi);
  const ctx = reopened.ctx(s.project.cwd);
  await launch(reopened, ctx);
  ctx.executeTool = () => assert.fail("Replay must never call the native API");
  assert.deepEqual((await invoke(reopened, ctx)).details, output.details);
  assert.equal(s.calls(), 1);
});

test("lost ACK freezes across reload, blocks a different task, and accepts only the delayed original receipt", async t => {
  const s = await setup(t, { native: "lost" });
  assert.equal((await invoke(s.h, s.ctx)).details.state, "frozen");
  assert.equal((await invoke(s.h, s.ctx)).details.state, "frozen");
  await s.project.prepare(secondary, attempt2);
  await assert.rejects(invoke(s.h, s.ctx, "admit", request(secondary, attempt2)), /slot belongs/);
  const reopened = host();
  loadCoordinator(reopened.pi);
  const ctx = reopened.ctx(s.project.cwd);
  await launch(reopened, ctx);
  ctx.executeTool = () => assert.fail("Ambiguous admission must never replay");
  assert.equal((await invoke(reopened, ctx)).details.state, "frozen");
  await s.h.emit(result(s.admission(), { task_id: "st_delayed_original", status: "running" }), s.ctx);
  const reconciled = await invoke(reopened, ctx, "status");
  assert.equal(reconciled.details.state, "admitted");
  assert.equal(reconciled.details.taskId, "st_delayed_original");
  assert.equal(s.calls(), 1);
});

test("a native transport throw after the guard receipt reconciles positively without retry", async t => {
  const s = await setup(t, { native: "throw-after-receipt" });
  assert.equal((await invoke(s.h, s.ctx)).details.state, "admitted");
  assert.equal((await invoke(s.h, s.ctx, "status")).details.state, "admitted");
  assert.equal(s.calls(), 1);
});

for (const native of ["no-hooks", "rejected"]) {
  test(`${native} cannot substitute for the exact guarded native receipt`, async t => {
    const s = await setup(t, { native });
    assert.equal((await invoke(s.h, s.ctx)).details.state, "frozen");
    assert.equal((await invoke(s.h, s.ctx)).details.state, "frozen");
    assert.equal(s.calls(), 1);
  });
}

test("an unsupported guard rejects before intent or native launch", async t => {
  const s = await setup(t, { qualify() { throw new Error("Invented unsupported native execution guard"); } });
  await assert.rejects(invoke(s.h, s.ctx), /unsupported native execution guard/);
  await assert.rejects(readFile(journal(s.project)), { code: "ENOENT" });
  assert.equal(s.calls(), 0);
});

test("the locally installed host prerequisite is reported honestly", () => {
  if (process.platform !== "linux") {
    assert.throws(() => qualifyNativeAdmission({}, {}), { code: "native-guard-unavailable" });
  } else {
    assert.throws(() => qualifyNativeAdmission({}, {}), { code: "nested-api-unavailable" });
    assert.throws(() => qualifyNativeAdmission({}, { executeTool() {} }), { code: "native-schema-unavailable" });
  }
});

test("WSL default archive policy qualifies the ordinary guarded Task without an isolation claim", () => {
  if (process.platform !== "linux" || !/microsoft|wsl/i.test(`${release()} ${version()}`)) return;
  assert.throws(() => qualifyNativeAdmission({}, { executeTool() {} }, {
    evidenceProtection: { mode: "archive" },
  }), { code: "native-schema-unavailable" });
});

test("ownership, ordinary dummy scope and bounds reject before the native route", async t => {
  const s = await setup(t);
  const original = await s.project.issue();
  for (const change of [
    { metadata: { qrclipWork: { ...original.metadata.qrclipWork,
      attempt: { ...original.metadata.qrclipWork.attempt, coordinator: "another-session" } } } },
    { issue_type: "gate" }, { labels: [] },
    { dependencies: [{ dependency_type: "blocks", id: "smt-invented" }] },
    { metadata: { qrclipWork: { ...original.metadata.qrclipWork, fixture: { stage: "first-case" } } } },
  ]) {
    await s.project.save({ ...original, ...change });
    await assert.rejects(invoke(s.h, s.ctx), /preparing session|ordinary dummy/);
  }
  await s.project.save(original);
  for (const budgetMs of [0, 999, 60001, 1.5])
    await assert.rejects(invoke(s.h, s.ctx, "admit", { ...request(), budgetMs }), /foreground budget/);
  await assert.rejects(invoke(s.h, s.ctx, "admit", { ...request(), extra: true }), /exact full work ID/);
  assert.equal((await invoke(s.h, s.ctx, "status")).details.state, "absent");
  assert.equal(s.calls(), 0);
  await assert.rejects(readFile(journal(s.project)), { code: "ENOENT" });
});

test("exclusive durable intent serializes concurrent admissions before either can launch twice", async t => {
  const s = await setup(t);
  const outputs = await Promise.allSettled([invoke(s.h, s.ctx), invoke(s.h, s.ctx)]);
  assert.equal(outputs.filter(output => output.status === "fulfilled" && output.value.details.state === "admitted").length, 1);
  assert.equal(outputs.filter(output => output.status === "rejected" && output.reason.code === "EEXIST").length, 1);
  assert.equal(s.calls(), 1);
});

test("a corrupt intent fails closed and a receipt for another native call cannot unfreeze it", async t => {
  const s = await setup(t, { native: "lost" });
  await writeFile(journal(s.project), "{");
  await assert.rejects(invoke(s.h, s.ctx), SyntaxError);
  assert.equal(s.calls(), 0);
  await writeFile(journal(s.project), JSON.stringify({ version: 1, state: "intent", project: s.project.cwd,
    id: primary, attempt, coordinator: actor, callId: "original_bridge" }));
  const issue = await s.project.issue();
  await s.project.save({ ...issue, metadata: { ...issue.metadata, qrclipDispatch: {
    attemptId: attempt, outcome: "native-admitted", taskId: "st_unrelated", nativeStatus: "running",
    resultSha256: "a".repeat(64), toolCallId: "some_other_bridge/1",
  } } });
  assert.equal((await invoke(s.h, s.ctx)).details.state, "frozen");
  assert.equal(s.calls(), 0);
});

test("an unresponsive native API cannot hold the bridge open after cancellation or cause a replay", async t => {
  const s = await setup(t);
  const controller = new AbortController();
  let calls = 0;
  s.ctx.executeTool = () => {
    calls++;
    controller.abort(new Error("Invented cancellation with unknown native outcome"));
    return new Promise(() => {});
  };
  const output = await invoke(s.h, s.ctx, "admit", request(), "bridge_fixture", controller.signal);
  assert.equal(output.details.state, "frozen");
  assert.equal((await invoke(s.h, s.ctx)).details.state, "frozen");
  assert.equal(calls, 1);
});

test("the foreground deadline freezes even when the native API ignores its signal", { timeout: 6000 }, async t => {
  const s = await setup(t);
  let calls = 0;
  s.ctx.executeTool = () => { calls++; return new Promise(() => {}); };
  let timer;
  try {
    const output = await Promise.race([invoke(s.h, s.ctx), new Promise((_, reject) => {
      timer = setTimeout(() => reject(new Error("Bridge exceeded its admission deadline")), 4000);
    })]);
    assert.equal(output.details.state, "frozen");
    assert.equal((await invoke(s.h, s.ctx)).details.state, "frozen");
    assert.equal(calls, 1);
  } finally {
    clearTimeout(timer);
  }
});

test("default guarded mode requires the actual Task tool before persisting intent, also on WSL", async t => {
  const s = await setup(t, { production: true });
  await assert.rejects(invoke(s.h, s.ctx), { code: "native-schema-unavailable" });
  await assert.rejects(readFile(journal(s.project)), { code: "ENOENT" });
  assert.equal(s.calls(), 0);
});

test("guarded mode admits and an isolation request cannot reuse its durable slot", async t => {
  const s = await setup(t, { production: true });
  const fields = ["prompt", "description", "subagent_type", "run_in_background"];
  s.h.pi.getAllTools = () => [{ name: "task",
    parameters: { properties: Object.fromEntries(fields.map(field => [field, {}])) } }];
  s.h.pi.getActiveTools = () => ["task"];
  if (process.platform !== "linux") {
    await assert.rejects(invoke(s.h, s.ctx), { code: "native-route-unverified" });
    assert.equal(s.calls(), 0);
    return;
  }
  const { details } = await invoke(s.h, s.ctx);
  assert.equal(details.state, "admitted");
  assert.equal(details.mode, "guarded");
  await assert.rejects(invoke(s.h, s.ctx, "admit", { ...request(), mode: "isolated" }),
    { code: "bridge-mode" });
  assert.equal((await invoke(s.h, s.ctx, "status")).details.mode, "guarded");
  assert.equal(s.calls(), 1);
});

test("an isolation request without a qualified boundary refuses without an intent or launch", async t => {
  const s = await setup(t, { production: true });
  await assert.rejects(invoke(s.h, s.ctx, "admit", { ...request(), mode: "isolated" }),
    { code: "native-guard-unavailable" });
  await assert.rejects(readFile(journal(s.project)), { code: "ENOENT" });
  assert.equal(s.calls(), 0);
});

test("a changed positive native receipt cannot replace the persisted native identity", async t => {
  const s = await setup(t);
  await invoke(s.h, s.ctx);
  const issue = await s.project.issue();
  await s.project.save({ ...issue, metadata: { ...issue.metadata,
    qrclipDispatch: { ...issue.metadata.qrclipDispatch, taskId: "st_replacement" } } });
  await assert.rejects(invoke(s.h, s.ctx, "status"), /native receipt changed/);
  assert.equal(s.calls(), 1);
});

test("trusted admission metadata binds native worker identity without accepting work", async t => {
  const s = await setup(t);
  s.ctx.executeTool = async (_name, args) => {
    const event = { ...task(args, "bridge_fixture/1"), parentToolCallId: "bridge_fixture" };
    assert.equal((await s.h.emit(event, s.ctx))?.block, undefined);
    const response = result(event, { task_id: "invented-task", status: "running",
      runtime_id: "invented-runtime-generation", worker_id: "invented-worker" });
    await s.h.emit(response, s.ctx);
    return response;
  };
  const output = (await invoke(s.h, s.ctx)).details;
  assert.deepEqual(output.workerIdentity, { runtimeId: "invented-runtime-generation",
    workerId: "invented-worker", taskId: "invented-task" });
  const issue = await s.project.issue();
  assert.deepEqual(issue.metadata.qrclipDispatch.admission, output.admission);
  assert.deepEqual(issue.metadata.qrclipAdmission, output.admission);
  assert.equal(output.admission.project, s.project.cwd);
  assert.equal(output.admission.worktree, s.project.cwd);
  assert.deepEqual(output.admission.beadIds, [primary]);
  assert.equal(issue.metadata.qrclipWork.accepted, undefined);
});

test("a wrong nested parent cannot receive trusted admission metadata or begin work", async t => {
  const s = await setup(t);
  s.ctx.executeTool = async (_name, args) => {
    const blocked = await s.h.emit({ ...task(args, "bridge_fixture/1"), parentToolCallId: "wrong-parent" }, s.ctx);
    assert.equal(blocked.block, true);
    return { isError: true, content: [{ type: "text", text: blocked.reason }] };
  };
  assert.equal((await invoke(s.h, s.ctx)).details.state, "frozen");
  const issue = await s.project.issue();
  assert.equal(issue.status, "hooked");
  assert.equal(issue.metadata.qrclipAdmission, undefined);
});

test("policy revocation and a changed session refuse admission", async t => {
  const s = await setup(t);
  await s.s.policy([{ root: s.project.cwd, level: "disabled" }]);
  await assert.rejects(invoke(s.h, s.ctx), /requires delegation/);
  await s.s.policy([{ root: s.project.cwd, level: "delegation" }]);
  await launch(s.h, s.h.ctx(s.project.cwd, "replacement-session"));
  await assert.rejects(invoke(s.h, s.ctx), /Session changed/);
  assert.equal(s.calls(), 0);
});
