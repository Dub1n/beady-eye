import assert from "node:assert/strict";
import { mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import path from "node:path";
import test from "node:test";
import { createWorkTracker } from "../agent-work.mjs";

test("a compact accepted receipt still requires archive protection for a dependent check", async t => {
  const cwd = await mkdtemp(path.join(tmpdir(), "beads-compact-"));
  t.after(() => rm(cwd, { recursive: true }));
  const binary = path.join(cwd, "bd-fixture");
  const state = path.join(cwd, "state.json");
  await writeFile(binary, `#!/usr/bin/env node
if (process.argv.includes("comments")) process.stdout.write("[]");
else import(${JSON.stringify(new URL("./agent-work-test-bd.mjs", import.meta.url).href)});
`, { mode: 0o700 });
  await writeFile(binary + ".json", JSON.stringify({ mode: "disposable-store", state }));
  const item = (id, dependencies = []) => ({
    id, issue_type: "task", status: "open", assignee: "", dependencies,
    metadata: { qrclipWork: { version: 1, paths: [`${id}.txt`] } },
  });
  await writeFile(state, JSON.stringify({ seed: item("seed") }));
  await writeFile(path.join(cwd, "seed.txt"), "source");
  await writeFile(path.join(cwd, "next.txt"), "dependent source");
  const tracker = createWorkTracker({ cwd, binary, actor: "fixture" });
  const seed = await tracker.prepare("seed", { mode: "direct" });
  const proof = await tracker.check("seed", seed.attempt, {
    command: process.execPath, args: ["-e", "process.exit(0)"], kind: "functional",
  });
  assert.equal(proof.passed, true);
  const bytes = await readFile(path.join(cwd, proof.receipt.path), "utf8");
  const manifest = JSON.parse(bytes);
  assert.ok(Buffer.byteLength(bytes) < Buffer.byteLength(`${JSON.stringify(manifest, null, 2)}\n`));
  assert.equal(manifest.status, "complete");
  assert.ok(manifest.events.some(event => event.type === "run-terminal"));
  await tracker.accept("seed", seed.attempt);

  const accepted = JSON.parse(await readFile(state, "utf8"));
  accepted.next = item("next", [{ id: "seed", dependency_type: "blocks" }]);
  await writeFile(state, JSON.stringify(accepted));
  const next = await tracker.prepare("next", { mode: "direct" });
  const mark = name => ({ command: process.execPath, args: [
    "-e", `require("node:fs").writeFileSync(${JSON.stringify(name)}, "ran")`,
  ] });
  await assert.rejects(tracker.check("next", next.attempt, {
    ...mark("check-ran"), cleanup: mark("cleanup-ran"), kind: "functional",
  }), { code: "evidence-archive-unavailable" });
  for (const name of ["check-ran", "cleanup-ran"])
    await assert.rejects(readFile(path.join(cwd, name)), { code: "ENOENT" });
});
