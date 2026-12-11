import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import os from "node:os";
import path from "node:path";
import { test } from "node:test";
import { createWorkTracker } from "../agent-work.mjs";

// Only the tracker transport is invented. The production writer produces and
// verifies real source fingerprints and executed check receipts in this directory.
async function fixture(t) {
  const root = await mkdtemp(path.join(os.tmpdir(), "bdi-descendants-"));
  t.after(() => rm(root, { recursive: true, force: true }));
  const stateFile = path.join(root, "state.json");
  const binary = path.join(root, "bd");
  await writeFile(binary, `#!${process.execPath}
import { readFileSync, writeFileSync } from "node:fs";
const file = ${JSON.stringify(stateFile)};
const state = JSON.parse(readFileSync(file, "utf8"));
const args = process.argv.slice(2);
const start = args.indexOf("--actor") + 2;
const [verb, id] = args.slice(start);
const row = state[id];
if (verb === "show") {
  process.stdout.write(JSON.stringify(args.includes("--children")
    ? { [id]: Object.values(state).filter(child => child.dependencies?.some(edge =>
      edge.dependency_type === "parent-child" && edge.id === id)) }
    : row ? [row] : []));
} else if (verb === "comments") {
  process.stdout.write("[]");
} else if (verb === "update" && row) {
  for (const [flag, field] of [["--if-assignee", "assignee"], ["--if-status", "status"]])
    if (args.includes(flag) && row[field] !== args[args.indexOf(flag) + 1])
      throw new Error("fixture owner changed");
  for (const [flag, field] of [["--assignee", "assignee"], ["--status", "status"]])
    if (args.includes(flag)) row[field] = args[args.indexOf(flag) + 1];
  if (args.includes("--metadata"))
    Object.assign(row.metadata, JSON.parse(args[args.indexOf("--metadata") + 1]));
  writeFileSync(file, JSON.stringify(state));
  process.stdout.write(JSON.stringify([row]));
} else throw new Error("unsupported fixture operation");
`, { mode: 0o700 });
  const issue = (id, parent) => ({
    id, status: "open", assignee: "", issue_type: "task", labels: ["governed"],
    dependencies: parent ? [{ id: parent, dependency_type: "parent-child" }] : [],
    metadata: { qrclipWork: { version: 1, paths: [`${id}.txt`] } },
  });
  await writeFile(path.join(root, "root.txt"), "invented root input\n");
  await writeFile(path.join(root, "child.txt"), "invented child input\n");
  await writeFile(stateFile, JSON.stringify({ root: issue("root"), child: issue("child", "root") }));
  const tracker = createWorkTracker({ cwd: root, actor: "reviewer", binary });
  const prepared = await tracker.prepare("child", { mode: "direct" });
  const checked = await tracker.check("child", prepared.attempt, {
    command: process.execPath, args: ["-e", ""], budgetMs: 5000,
  });
  assert.equal(checked.passed, true);
  assert.equal((await tracker.accept("child", prepared.attempt)).accepted, true);
  const state = () => readFile(stateFile, "utf8").then(JSON.parse);
  const mutate = async change => {
    const rows = await state();
    change(rows);
    await writeFile(stateFile, JSON.stringify(rows));
  };
  const prepare = (mode = "direct") => tracker.prepare("root", {
    mode, governedScope: { path: ["root"], parent: null, label: "governed" },
  });
  return { root, stateFile, state, mutate, prepare, issue, tracker };
}

for (const status of ["open", "closed"]) {
  test(`governed writer gate prerequisite: ${status}`, { timeout: 15000 }, async t => {
    const f = await fixture(t);
    await f.mutate(rows => {
      rows.gate = { id: "gate", issue_type: "gate", status,
        await_type: "bead", await_id: "grv-9", closed_at: "2000-01-01T00:00:00Z" };
      rows.root.dependencies.push({ id: "gate", dependency_type: "blocks" });
    });
    const before = await readFile(f.stateFile);
    if (status === "open") {
      await assert.rejects(() => f.prepare(), { code: "blocked" });
      assert.deepEqual(await readFile(f.stateFile), before);
    } else {
      assert.equal((await f.prepare()).id, "root");
      assert.match((await f.state()).root.metadata.qrclipWork.attempt.prerequisites.gate,
        /^[a-f0-9]{64}$/);
      assert.equal((await f.state()).gate.metadata, undefined,
        "a terminal gate does not need a fabricated ordinary acceptance record");
    }
  });
}

for (const mutation of ["none", "reopened", "changed-target", "reclosed"]) {
  test(`delegated gate binding: ${mutation}`, { timeout: 15000 }, async t => {
    const f = await fixture(t);
    await f.mutate(rows => {
      rows.gate = { id: "gate", issue_type: "gate", status: "closed",
        await_type: "bead", await_id: "grv-9", closed_at: "2000-01-01T00:00:00Z" };
      rows.root.dependencies.push({ id: "gate", dependency_type: "blocks" });
    });
    const prepared = await f.prepare("delegate");
    await f.mutate(rows => {
      if (mutation === "reopened") rows.gate.status = "open";
      if (mutation === "changed-target") rows.gate.await_id = "grv-8";
      if (mutation === "reclosed") rows.gate.closed_at = "2000-01-02T00:00:00Z";
    });
    const before = await readFile(f.stateFile);
    if (mutation === "none") {
      assert.equal((await f.tracker.beginDispatch("root", prepared.attempt)).id, "root");
    } else {
      await assert.rejects(() => f.tracker.beginDispatch("root", prepared.attempt), {
        code: mutation === "reopened" ? "blocked" : "stale-input",
      });
      assert.deepEqual(await readFile(f.stateFile), before,
        "a gate change must refuse before reserving native admission");
    }
  });
}

for (const mutation of ["none", "missing-acceptance", "wrong-owner", "wrong-receipt",
  "changed-receipt", "changed-source", "new-grandchild"]) {
  test(`governed writer parent admission: ${mutation}`, { timeout: 15000 }, async t => {
    const f = await fixture(t);
    switch (mutation) {
      case "none": break;
      case "missing-acceptance":
        await f.mutate(rows => { delete rows.child.metadata.qrclipWork.accepted; });
        break;
      case "wrong-owner":
        await f.mutate(rows => { rows.child.assignee = "another-owner"; });
        break;
      case "wrong-receipt":
        await f.mutate(rows => { rows.child.metadata.qrclipWork.accepted.receipt.sha256 = "0".repeat(64); });
        break;
      case "changed-receipt": {
        const receipt = (await f.state()).child.metadata.qrclipWork.accepted.receipt.path;
        await writeFile(path.join(f.root, receipt), "changed receipt\n");
        break;
      }
      case "changed-source":
        await writeFile(path.join(f.root, "child.txt"), "changed input\n");
        break;
      case "new-grandchild":
        await f.mutate(rows => { rows.grandchild = f.issue("grandchild", "child"); });
        break;
      default: assert.fail("unknown mutation");
    }
    const before = await readFile(f.stateFile);
    if (mutation === "none") {
      assert.equal((await f.prepare()).id, "root");
      assert.equal((await f.state()).root.status, "in_progress");
    } else {
      await assert.rejects(f.prepare, { code: "ownership" });
      assert.deepEqual(await readFile(f.stateFile), before,
        "unaccepted or stale descendants refuse before any parent reservation");
      assert.equal((await f.state()).root.status, "open");
    }
  });
}

for (const mutation of ["none", "missing-evidence", "wrong-attempt", "changed-evidence", "changed-dispatch",
  "source-evidence", "changed-protected-source", "too-many-evidence"]) {
  test(`dedicated process writer acceptance: ${mutation}`, { timeout: 20000 }, async t => {
    const f = await fixture(t);
    const prepared = await f.prepare();
    const bytes = "Invented original durable process evidence\n";
    await writeFile(path.join(f.root, "process.json"), bytes);
    const processEvidence = { writerAttempt: prepared.attempt,
      files: { "process.json": createHash("sha256").update(bytes).digest("hex") } };
    if (["source-evidence", "changed-protected-source", "too-many-evidence"].includes(mutation)) {
      for (let index = 0; index < (mutation === "too-many-evidence" ? 32 : 12); index++) {
        const file = `invented-source-${index}.txt`;
        await writeFile(path.join(f.root, file), bytes);
        processEvidence.files[file] = createHash("sha256").update(bytes).digest("hex");
      }
    }
    await f.tracker.dispatched("root", prepared.attempt, {
      outcome: "dedicated-process-exited", childSession: "invented-worker-session",
      resultSha256: createHash("sha256").update(bytes).digest("hex"),
    });
    const check = () => f.tracker.check("root", prepared.attempt, {
      command: process.execPath, args: ["-e", ""], kind: "functional", budgetMs: 5000,
      ...(mutation !== "missing-evidence" && { processEvidence }),
    });
    if (mutation === "wrong-attempt") processEvidence.writerAttempt = "invented-wrong-attempt";
    if (["missing-evidence", "wrong-attempt", "too-many-evidence"].includes(mutation)) {
      await assert.rejects(check, { code: "dedicated-process" });
      assert.equal((await f.state()).root.metadata.qrclipWork.checked, undefined);
      return;
    }
    const checked = await check();
    assert.equal(checked.passed, true);
    assert.equal(checked.sources["process.json"], processEvidence.files["process.json"]);
    if (mutation === "changed-evidence")
      await writeFile(path.join(f.root, "process.json"), "Invented changed evidence\n");
    if (mutation === "changed-dispatch")
      await f.mutate(rows => { rows.root.metadata.qrclipDispatch.childSession = "invented-other-worker"; });
    if (mutation === "changed-protected-source")
      await writeFile(path.join(f.root, "invented-source-0.txt"), "Invented altered protected source\n");
    if (["none", "source-evidence"].includes(mutation)) {
      assert.equal((await f.tracker.accept("root", prepared.attempt)).accepted, true);
      const value = (await f.state()).root;
      assert.equal(value.status, "closed");
      assert.deepEqual(value.metadata.qrclipWork.accepted.processEvidence, processEvidence);
    } else {
      await assert.rejects(f.tracker.accept("root", prepared.attempt), { code: "unverified" });
      assert.equal((await f.state()).root.status, "in_progress");
    }
  });
}
