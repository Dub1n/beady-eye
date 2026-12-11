import test from "node:test";
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdtemp, mkdir, writeFile, readFile, rm } from "node:fs/promises";
import os from "node:os";
import path from "node:path";
import { createWorkTracker } from "../agent-work.mjs";
import { runWorkCommand } from "../agent-work-cli.mjs";

const sha = bytes => createHash("sha256").update(bytes).digest("hex");
async function fixture(t, checker = "grove-worker") {
  const root = await mkdtemp(path.join(os.tmpdir(), "ordinary-revalidation-"));
  t.after(() => rm(root, { recursive: true }));
  const binary = path.join(root, "bd-fixture.mjs");
  const state = path.join(root, "state.json");
  await writeFile(binary, `#!/usr/bin/env node
if (process.argv.includes("comments")) process.stdout.write("[]");
else await import(${JSON.stringify(new URL("./agent-work-test-bd.mjs", import.meta.url).href)});
`, { mode: 0o700 });
  await writeFile(binary + ".json", JSON.stringify({ mode: "disposable-store", state }));
  await mkdir(path.join(root, ".beads"));
  await writeFile(path.join(root, "source.txt"), "current ordinary source");
  await writeFile(path.join(root, "original.json"), "original receipt");
  const proof = { passed: true, paths: ["source.txt"], sources: { "source.txt": sha("old source") },
    prerequisites: {}, receipt: { path: "original.json", sha256: sha("original receipt") } };
  const contract = { issue_type: "task", description: "Review ordinary source delivery.",
    acceptance_criteria: "Check source delivery without platform execution.", dependencies: [] };
  const dependent = { id: "grv-dependent", issue_type: "task", status: "open", assignee: "",
    dependencies: [{ id: "grv-original", dependency_type: "blocks" }],
    metadata: { qrclipWork: { version: 1, paths: [] } } };
  await writeFile(state, JSON.stringify({
    "grv-original": { ...contract, id: "grv-original", status: "closed", assignee: "omo:historical",
      metadata: { unrelated: { retained: true }, qrclipWork: { version: 1, paths: ["source.txt"],
        checked: proof, accepted: proof, attempt: { id: "historical", coordinator: "old-reviewer" } } } },
    "grv-candidate": { ...contract, id: "grv-candidate", status: "open", assignee: "",
      metadata: { qrclipWork: { version: 1, paths: ["source.txt"] } } },
  }));
  const trackerFor = (actor, beforeCall) => createWorkTracker({ cwd: root, actor, binary, beforeCall });
  const tracker = trackerFor("grove-reviewer");
  const prepared = await tracker.prepare("grv-candidate", { mode: "direct" });
  const checked = await trackerFor(checker).check("grv-candidate", prepared.attempt, {
    command: process.execPath, args: ["-e", "require('node:assert/strict').equal(require('node:fs').readFileSync('source.txt','utf8'),'current ordinary source')"],
    kind: "functional", budgetMs: 10000,
  });
  assert.equal(checked.passed, true);
  await tracker.accept("grv-candidate", prepared.attempt);
  // Introduce the consumer at the revalidation boundary, not while generating
  // the independent candidate proof. Its open edge makes the old receipt live.
  const acceptedState = JSON.parse(await readFile(state, "utf8"));
  await writeFile(state, JSON.stringify({ ...acceptedState, [dependent.id]: dependent }));
  const input = { id: "grv-original", candidate: "grv-candidate", expectedReceipt: proof.receipt,
    review: "Independently inspected the exact ordinary source requirement and executed local check." };
  return { root, state, tracker, trackerFor, input, proof,
    mutate: async fn => { const data = JSON.parse(await readFile(state)); fn(data); await writeFile(state, JSON.stringify(data)); } };
}

test("public revalidation preserves original proof, publishes durable generation and admits exact dependant", async t => {
  const f = await fixture(t);
  await assert.rejects(f.tracker.prepare("grv-dependent", { mode: "direct" }), { code: "blocked" });
  const before = await f.tracker.issue("grv-original");
  const result = await runWorkCommand(f.tracker, "revalidate", f.input);
  assert.equal(result.revalidated, true);
  const after = await f.tracker.issue("grv-original");
  assert.deepEqual(after.metadata.qrclipWork.accepted, before.metadata.qrclipWork.accepted);
  assert.deepEqual(after.metadata.qrclipWork.checked, before.metadata.qrclipWork.checked);
  assert.deepEqual(after.metadata.qrclipWork.attempt, before.metadata.qrclipWork.attempt);
  assert.deepEqual(after.metadata.unrelated, before.metadata.unrelated);
  assert.equal(after.assignee, before.assignee);
  assert.equal(after.status, "closed");
  const bytes = await readFile(path.join(f.root, result.generation.receipt.path));
  assert.equal(sha(bytes), result.generation.receipt.sha256);
  assert.equal(JSON.parse(bytes).proof.checkedBy, "grove-worker");
  const prepared = await f.tracker.prepare("grv-dependent", { mode: "direct" });
  assert.equal((await f.tracker.issue("grv-dependent")).metadata.qrclipWork.attempt.prerequisites["grv-original"],
    result.generation.receipt.sha256);
  assert.ok(prepared.attempt);
  const settled = await readFile(f.state);
  await assert.rejects(runWorkCommand(f.tracker, "revalidate", f.input), { code: "revalidation" });
  assert.deepEqual(await readFile(f.state), settled);
});

for (const boundary of ["same-session", "different-reviewer", "contract", "scope", "fixture", "gate", "governed", "candidate-open", "source", "original-receipt", "prerequisite"]) {
  test(`revalidation refuses ${boundary} without changing tracker`, async t => {
    const f = await fixture(t, boundary === "same-session" ? "grove-reviewer" : "grove-worker");
    let tracker = f.tracker;
    if (boundary === "different-reviewer") tracker = f.trackerFor("grove-other");
    if (boundary === "source") await writeFile(path.join(f.root, "source.txt"), "later source");
    if (boundary === "original-receipt") await writeFile(path.join(f.root, "original.json"), "changed");
    await f.mutate(data => {
      if (boundary === "contract") data["grv-candidate"].acceptance_criteria = "Different requirement.";
      if (boundary === "scope") data["grv-candidate"].metadata.qrclipWork.paths = [];
      if (boundary === "fixture") data["grv-original"].metadata.qrclipWork.fixture = { stage: "first-case", visual: false };
      if (boundary === "gate") data["grv-original"].issue_type = "gate";
      if (boundary === "governed") data["grv-original"].metadata.qrclipWork.attempt.governedScope = {};
      if (boundary === "candidate-open") data["grv-candidate"].status = "open";
      if (boundary === "prerequisite") {
        data["grv-original"].dependencies = [{ id: "grv-dependent", dependency_type: "blocks" }];
        data["grv-candidate"].dependencies = data["grv-original"].dependencies;
      }
    });
    const before = await readFile(f.state);
    await assert.rejects(runWorkCommand(tracker, "revalidate", f.input));
    assert.deepEqual(await readFile(f.state), before);
  });
}

for (const boundary of ["contract", "candidate", "replacement-owner", "late-source"]) {
  test(`publication rechecks ${boundary} under unique reservation`, async t => {
    const f = await fixture(t);
    const before = await f.tracker.issue("grv-original");
    let reserved = false;
    const tracker = f.trackerFor("grove-reviewer", async ({ args }) => {
      if (args.includes("update") && args.includes("grv-original") && args.includes("closed") && args.includes("blocked")) {
        reserved = true;
      } else if (reserved && args.includes("show") && args.includes("grv-original")) {
        reserved = false;
        if (boundary === "late-source") await writeFile(path.join(f.root, "source.txt"), "late change");
        else await f.mutate(data => {
          if (boundary === "contract") data["grv-original"].description = "Concurrent contract.";
          if (boundary === "candidate") data["grv-candidate"].metadata.qrclipWork.checked.passed = false;
          if (boundary === "replacement-owner") data["grv-original"].assignee = "omo:another-transition";
        });
      }
    });
    await assert.rejects(runWorkCommand(tracker, "revalidate", f.input));
    const after = await f.tracker.issue("grv-original");
    assert.deepEqual(after.metadata.qrclipWork.accepted, before.metadata.qrclipWork.accepted);
    assert.equal(after.metadata.qrclipWork.revalidations, undefined);
    if (boundary === "replacement-owner") assert.equal(after.assignee, "omo:another-transition");
    if (["candidate", "late-source"].includes(boundary)) assert.equal(after.status, "closed");
  });
}

test("fresh readback catches source changes at publication without erasing the durable generation", async t => {
  const f = await fixture(t);
  const tracker = f.trackerFor("grove-reviewer", async ({ args }) => {
    if (args.includes("update") && args.includes("--metadata") && args.includes("grv-original") &&
        JSON.parse(args[args.indexOf("--metadata") + 1]).qrclipWork?.revalidations?.length)
      await writeFile(path.join(f.root, "source.txt"), "changed at final publication");
  });
  await assert.rejects(runWorkCommand(tracker, "revalidate", f.input), { code: "revalidation-readback" });
  const row = await f.tracker.issue("grv-original");
  assert.deepEqual(row.metadata.qrclipWork.accepted, f.proof);
  assert.equal(row.metadata.qrclipWork.revalidations.length, 1);
  await assert.rejects(f.tracker.prepare("grv-dependent", { mode: "direct" }), { code: "blocked" });
});

test("interrupted publication retains durable evidence and restores only its unchanged reservation", async t => {
  const f = await fixture(t);
  let attempted;
  const tracker = f.trackerFor("grove-reviewer", async ({ args }) => {
    if (args.includes("update") && args.includes("--metadata") && args.includes("grv-original")) {
      const generation = JSON.parse(args[args.indexOf("--metadata") + 1]).qrclipWork?.revalidations?.at(-1);
      if (!generation) return;
      attempted = generation;
      throw new Error("Injected publication failure");
    }
  });
  await assert.rejects(runWorkCommand(tracker, "revalidate", f.input), /Injected publication failure/);
  const row = await f.tracker.issue("grv-original");
  assert.equal(row.status, "closed");
  assert.equal(row.assignee, "omo:historical");
  assert.equal(row.metadata.qrclipWork.revalidations, undefined);
  assert.equal(sha(await readFile(path.join(f.root, attempted.receipt.path))), attempted.receipt.sha256);
});

test("missing original retained artifacts cannot be replaced by fresh candidate proof", async t => {
  const f = await fixture(t);
  await f.mutate(data => {
    for (const field of ["checked", "accepted"]) {
      const proof = data["grv-original"].metadata.qrclipWork[field];
      proof.retainedEvidence = [{ path: "missing-original.bin", sha256: sha("original package") }];
      proof.paths.push("missing-original.bin");
      proof.sources["missing-original.bin"] = sha("original package");
    }
  });
  const before = await readFile(f.state);
  await assert.rejects(runWorkCommand(f.tracker, "revalidate", f.input), { code: "retained-evidence" });
  assert.deepEqual(await readFile(f.state), before);
});

test("a changed durable generation blocks dependent admission", async t => {
  const f = await fixture(t);
  const result = await runWorkCommand(f.tracker, "revalidate", f.input);
  await writeFile(path.join(f.root, result.generation.receipt.path), "changed generation");
  await assert.rejects(f.tracker.prepare("grv-dependent", { mode: "direct" }), { code: "revalidation" });
});
