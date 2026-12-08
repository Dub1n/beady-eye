import assert from "node:assert/strict";
import { mkdtemp, readFile, readdir, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import path from "node:path";
import test from "node:test";
import { createWorkTracker } from "../agent-work.mjs";

test("ordinary checks need only their compact receipt, including for a dependent check", async t => {
  const cwd = await mkdtemp(path.join(tmpdir(), "beads-compact-"));
  t.after(() => rm(cwd, { recursive: true }));
  const binary = path.join(cwd, "bd-fixture");
  const state = path.join(cwd, "state.json");
  await writeFile(binary, '#!/usr/bin/env node\n' +
    'if (process.argv.includes("comments")) process.stdout.write("[]");\n' +
    `else import(${JSON.stringify(new URL("./agent-work-test-bd.mjs", import.meta.url).href)});\n`,
  { mode: 0o700 });
  await writeFile(binary + ".json", JSON.stringify({ mode: "disposable-store", state }));
  const item = (id, dependencies = []) => ({
    id, status: "open", assignee: "", dependencies,
    metadata: { qrclipWork: { version: 1, paths: [`${id}.txt`] } },
  });
  await writeFile(state, JSON.stringify({
    seed: item("seed"), next: item("next", [{ id: "seed", dependency_type: "blocks" }]),
  }));
  await writeFile(path.join(cwd, "seed.txt"), "source");
  await writeFile(path.join(cwd, "next.txt"), "dependent source");
  const tracker = createWorkTracker({ cwd, binary, actor: "fixture" });
  const run = { command: process.execPath, args: ["-e", "process.exit(0)"], kind: "functional" };
  const seed = await tracker.prepare("seed", { mode: "direct" });
  const proof = await tracker.check("seed", seed.attempt, run);
  assert.equal(proof.passed, true);
  assert.equal(proof.compactReceiptVersion, 1);
  assert.deepEqual(await readdir(path.dirname(path.join(cwd, proof.receipt.path))), ["manifest.json"]);
  const receipt = JSON.parse(await readFile(path.join(cwd, proof.receipt.path)));
  assert.equal(receipt.commands[0].code, 0);
  assert.equal(receipt.events, undefined);
  await tracker.accept("seed", seed.attempt);
  const next = await tracker.prepare("next", { mode: "direct" });
  assert.equal((await tracker.check("next", next.attempt, run)).passed, true);
  await writeFile(path.join(cwd, "seed.txt"), "changed source");
  await assert.rejects(tracker.accept("next", next.attempt), { code: "blocked" });
});
