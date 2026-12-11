import assert from "node:assert/strict";
import { execFile } from "node:child_process";
import { on, once } from "node:events";
import { chmod, mkdir, readFile, rename, symlink, unlink, writeFile } from "node:fs/promises";
import { createServer } from "node:net";
import { join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { setTimeout as delay } from "node:timers/promises";
import { promisify } from "node:util";
import { execute, host, launch, result, sandbox, task } from "../../../adapters/omo-work/test/host.mjs";
import { evaluateWorkPolicy } from "../policy.mjs";

const exec = promisify(execFile);
const cli = fileURLToPath(new URL("../cli.mjs", import.meta.url));
const projectKey = "orchard-view";
const input = { title: "Inspect crates", objective: "Review the pear shipment" };
const tracePath = () => join(process.env.HOME, ".config", "beady-eye", "work-receipt-trace.jsonl");
async function traceRecords(path) {
  const text = (await readFile(path, "utf8")).trim();
  return text ? text.split("\n").map(line => JSON.parse(line)) : [];
}
function checkTiming(at, elapsedMs) {
  assert.equal(new Date(at).toISOString(), at);
  assert.ok(Number.isFinite(elapsedMs) && elapsedMs >= 0);
}

async function fixture(t) {
  const archive = process.env.BDI_BEADS_LIFECYCLE_ARCHIVE;
  delete process.env.BDI_BEADS_LIFECYCLE_ARCHIVE;
  t.after(() => {
    if (archive !== undefined) process.env.BDI_BEADS_LIFECYCLE_ARCHIVE = archive;
  });
  const box = await sandbox(t);
  const project = await box.project("orchard");
  // A nearer independent checkout must not inherit the outer checkout's hint.
  const other = await box.project("orchard/worktree");
  const root = process.env.HOME;
  const config = join(root, ".config", "beady-eye");
  const policyPath = join(config, "work-policy.json");
  const hintsPath = join(config, "work-watcher-hints.json");
  const socketPath = join(root, "watcher.sock");
  const hint = { projectKey, socketPath };
  await box.policy([project, other].map(({ cwd }) => ({ root: cwd, level: "delegation" })));
  const settings = (entry = hint, key = project.cwd) => JSON.stringify({
    version: 1, projects: { [key]: entry },
  });
  return { project, other, policyPath, hintsPath, settings, hint,
    configure: (entry, key) => writeFile(hintsPath, settings(entry, key), { mode: 0o600 }),
    run: async (operation, args) => {
      const { stdout } = await exec(process.execPath, [cli, operation, JSON.stringify(args)], {
        env: { ...process.env, BDI_WORK_POLICY: policyPath }, cwd: project.cwd, timeout: 8000,
      });
      return JSON.parse(stdout);
    } };
}

async function receiver(t, at) {
  const connections = new Set();
  const server = createServer({ allowHalfOpen: true }, socket => {
    connections.add(socket);
    socket.on("close", () => connections.delete(socket));
    let message = "";
    socket.setEncoding("utf8");
    socket.on("data", chunk => { message += chunk; });
    socket.on("end", () => server.emit("hint", message));
  });
  server.listen(at);
  await once(server, "listening");
  t.after(async () => {
    for (const socket of connections) socket.destroy();
    await new Promise(resolve => server.close(resolve));
  });
  await chmod(at, 0o600);
  const all = [];
  server.on("hint", line => all.push(line));
  const wait = async count => {
    const lines = [];
    for await (const [message] of on(server, "hint", { signal: AbortSignal.timeout(5000) })) {
      lines.push(message);
      if (lines.length === count) return lines;
    }
    throw new Error("The receiver stopped before observing the expected writes.");
  };
  return { wait, all };
}

test("watcher hint configuration uses an exact canonical checkout and never checkout files", async t => {
  const f = await fixture(t);
  const decision = (cwd = f.project.cwd, policyPath = f.policyPath) => evaluateWorkPolicy({ cwd, policyPath });
  const localPolicy = join(f.project.cwd, "work-policy.json");
  await writeFile(localPolicy, await readFile(f.policyPath));
  await writeFile(join(f.project.cwd, "work-watcher-hints.json"), f.settings());
  assert.equal((await decision()).watcherHint, undefined, "checkout settings must not opt in");
  assert.equal((await decision(f.project.cwd, localPolicy)).watcherHint, undefined, "checkout policy directory");

  const subdir = join(f.project.cwd, "src");
  const alias = join(process.env.HOME, "checkout-alias");
  await mkdir(subdir);
  await symlink(f.project.cwd, alias);
  await f.configure();
  assert.deepEqual((await decision(subdir)).watcherHint, { checkout: f.project.cwd, ...f.hint });
  assert.equal((await decision(f.other.cwd)).watcherHint, undefined, "independent nested checkout");

  for (const [entry, key] of [
    [f.hint, alias],
    [{ ...f.hint, projectKey: "covered orchard" }, f.project.cwd],
    [{ ...f.hint, projectKey: "orchard\ncovered" }, f.project.cwd],
    [{ ...f.hint, projectKey: "watch" }, f.project.cwd],
    [{ ...f.hint, socketPath: "relative.sock" }, f.project.cwd],
    [{ ...f.hint, socketPath: join(f.project.cwd, "watcher.sock") }, f.project.cwd],
  ]) {
    await f.configure(entry, key);
    const current = await decision();
    assert.equal(current.level, "delegation");
    assert.equal(current.watcherHint, undefined, JSON.stringify({ entry, key }));
  }
  const renamed = join(process.env.HOME, "otherwise-valid.json");
  await f.configure();
  await rename(f.hintsPath, renamed);
  await symlink(renamed, f.hintsPath);
  assert.equal((await decision()).watcherHint, undefined, "symlinked optional settings");
});

test("the root and child adapters send committed write hints without archive or watcher replies", async t => {
  const f = await fixture(t);
  const trace = tracePath();
  await writeFile(trace, "", { mode: 0o600 });
  await f.configure({ ...f.hint, traceReceipt: true });
  const received = await receiver(t, f.hint.socketPath);
  const parent = host(), child = host();
  const parentCtx = parent.ctx(f.project.cwd), childCtx = child.ctx(f.project.cwd, "invented-child");
  await launch(parent, parentCtx);
  await launch(child, childCtx);
  const observed = received.wait(12);
  const { details: { id } } = await execute(parent, parentCtx, "create", input);
  const { details: { attempt, marker } } = await execute(parent, parentCtx, "prepare", { id, mode: "delegate" });
  const call = task({ prompt: `${marker}\nInspect the crates.` });
  assert.equal(await parent.emit(call, parentCtx), undefined);
  // A tracker error, unlike a committed child comment, must not publish a hint.
  await assert.rejects(execute(child, childCtx, "edit", { id, labels: ["invented-label"] }),
    /Fixture state or owner changed before update/);
  await execute(child, childCtx, "show", { id });
  await execute(child, childCtx, "note", { id, kind: "finding", text: "Crate count verified." });
  // Reservation, metadata-only checked proof publication, and release each
  // commit separately, even though the work's final status does not change.
  const { details: checked } = await execute(child, childCtx, "check", {
    id, attempt, kind: "functional", command: process.execPath, args: ["-e", "process.exitCode = 0"], budgetMs: 8000,
  });
  assert.equal(checked.passed, true);
  await parent.emit(result(call, { task_id: "st_invented_child", status: "completed" }), parentCtx);
  await observed;
  const { details: packet } = await execute(parent, parentCtx, "packet", { id });
  assert.equal(packet.notes[0].author, "invented-child");
  assert.equal(packet.dispatch.taskId, "st_invented_child");
  const stored = await f.project.issue(id);
  assert.equal(stored.metadata.qrclipWork.checked.checkedBy, "invented-child");
  assert.equal(stored.metadata.bdiLifecycleRevision, undefined);
  const bare = `${projectKey}\n`;
  assert.deepEqual(received.all.filter(line => line === bare), Array(11).fill(bare));
  assert.deepEqual(received.all.filter(line => line !== bare), [
    `receipt-v1 ${JSON.stringify([projectKey, f.project.cwd, id, attempt])}\n`,
  ]);
  const cutoff = performance.now() + 3000;
  let records = await traceRecords(trace);
  while (records.length < 5 && performance.now() < cutoff) {
    await delay(10);
    records = await traceRecords(trace);
  }
  assert.deepEqual(records.map(row => row.reason).sort(), [
    "exact-reread", "kernel-write", "owned-read", "publish-cas", "reservation-cas",
  ]);
  for (const { at, elapsedMs, beforeCallMs, cliMs, reason, ...identity } of records) {
    assert.deepEqual(identity, { side: "writer", project: projectKey, id, attempt });
    checkTiming(at, elapsedMs);
    if (reason !== "kernel-write") {
      assert.ok(Number.isFinite(beforeCallMs) && beforeCallMs >= 0);
      assert.ok(Number.isFinite(cliMs) && cliMs >= 0);
      assert.ok(elapsedMs >= beforeCallMs + cliMs - 0.001);
    }
  }
});

test("the CLI never retries a committed write when the trusted socket is absent or refused", async t => {
  const f = await fixture(t);
  await f.configure();
  const { id } = await f.run("create", input);
  assert.equal((await f.project.issue(id)).title, input.title);
  assert.equal((await f.project.calls()).filter(args => args[3] === "create").length, 1);

  await exec(process.execPath, ["-e", `
    require("node:net").createServer().listen(process.argv[1], () => process.exit(0));
  `, f.hint.socketPath], { timeout: 2000 });
  await chmod(f.hint.socketPath, 0o600);
  const refused = await f.run("note", { id, kind: "finding", text: "One shipment." });
  assert.equal(refused.text, "One shipment.");
  await unlink(f.hint.socketPath);

  const received = await receiver(t, f.hint.socketPath);
  const observed = received.wait(1);
  await f.run("note", { id, kind: "finding", text: "Two crates." });
  assert.deepEqual(await observed, [`${projectKey}\n`]);
  const packet = await f.run("packet", { id });
  assert.deepEqual(packet.notes.map(note => note.text), ["One shipment.", "Two crates."]);
});

test("the trusted receipt trace records only join keys and a terminal send reason", async t => {
  const f = await fixture(t);
  const trace = tracePath();
  await writeFile(trace, "", { mode: 0o600 });
  const sender = new URL("../watcher-change.mjs", import.meta.url).href;
  const policy = new URL("../policy.mjs", import.meta.url).href;
  const id = "orchard-12.4";
  const attempt = "12345678-1234-4321-abcd-123456789abc";
  const send = () => exec(process.execPath, ["--input-type=module", "-e", `
    import { sendWatcherChange } from ${JSON.stringify(sender)};
    import { evaluateWorkPolicy } from ${JSON.stringify(policy)};
    const [policyPath, id, attempt] = process.argv.slice(1);
    const { watcherHint } = await evaluateWorkPolicy({ cwd: process.cwd(), policyPath });
    await sendWatcherChange(watcherHint, { id, attempt });
  `, f.policyPath, id, attempt], { cwd: f.project.cwd, timeout: 5000 });
  await f.configure();
  await send();
  assert.equal(await readFile(trace, "utf8"), "", "a preexisting sink does not opt in");

  await f.configure({ ...f.hint, traceReceipt: true });
  await send();
  const received = await receiver(t, f.hint.socketPath);
  const observed = received.wait(2);
  await send();
  assert.deepEqual((await observed).sort(), [
    `${projectKey}\n`,
    `receipt-v1 ${JSON.stringify([projectKey, f.project.cwd, id, attempt])}\n`,
  ]);
  const key = { side: "writer", project: projectKey, id, attempt };
  assert.deepEqual((await traceRecords(trace)).map(({ at, elapsedMs, ...record }) => {
    checkTiming(at, elapsedMs);
    return record;
  }), [
    { ...key, reason: "socket-unavailable" },
    { ...key, reason: "kernel-write" },
  ]);
});
