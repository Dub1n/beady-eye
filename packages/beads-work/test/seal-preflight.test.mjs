import test from "node:test";
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { execFile } from "node:child_process";
import { promisify } from "node:util";
import { chmod, link, mkdir, mkdtemp, readFile, realpath, rename, rm, symlink, writeFile } from "node:fs/promises";
import os from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { createWorkTracker } from "../agent-work.mjs";
import { assertWorkBinding, evaluateWorkPolicy, requireWorkCapability } from "../policy.mjs";
import { registerWorkTool } from "../../../adapters/omo-work/tool.mjs";

const exec = promisify(execFile);
const sha = bytes => createHash("sha256").update(bytes).digest("hex");
const attempt = "fcb7ca7e-46bb-4c62-85d9-64ea14c12743";
const id = "grove-check";
const cli = fileURLToPath(new URL("../cli.mjs", import.meta.url));
const Type = { Object: properties => ({ properties }), Union: anyOf => ({ anyOf }),
  Literal: value => ({ const: value }), String: options => ({ type: "string", ...options }) };

async function fixture(t) {
  const root = await mkdtemp(path.join(await realpath(os.tmpdir()), "seal-projection-"));
  t.after(() => rm(root, { recursive: true, force: true }));
  const put = async (file, bytes) => {
    await mkdir(path.dirname(path.join(root, file)), { recursive: true });
    await writeFile(path.join(root, file), bytes);
    return { path: file, sha256: sha(bytes) };
  };
  await mkdir(path.join(root, ".git"));
  await put(".beads/metadata.json", JSON.stringify({ backend: "dolt", database: "dolt",
    dolt_mode: "embedded", dolt_database: "grove" }));
  await put(".beads/embeddeddolt/grove/.dolt/noms/manifest", "invented store identity");
  await put("check.txt", "check source");
  await put("source.txt", "current source");
  const oldEvidence = await put("old-evidence.txt", "historical retained bytes");
  const original = await put("receipts/original.json", "PRIVATE-RECEIPT-BYTES");
  const middle = await put("receipts/middle.json", "middle receipt");
  const retained = await put("retained.txt", "effective retained bytes");
  const inherited = { ...await put("inherited.json", JSON.stringify({ status: "complete" })), completeManifest: true };
  const observation = { status: "complete", primary: { kind: "retained-evidence" }, commands: [],
    events: [{ type: "phase", name: "retained-evidence", details: { evidenceSha256: sha(JSON.stringify([retained])) } }] };
  const effective = await put("receipts/effective.json", JSON.stringify(observation));
  const other = await put("receipts/other.json", JSON.stringify({ ...observation, fixture: "other" }));
  const old = { passed: true, paths: ["source.txt"], sources: { "source.txt": sha("old source") },
    receipt: original, retainedEvidence: [oldEvidence] };
  const interim = { passed: true, paths: ["source.txt"], sources: { "source.txt": sha("intermediate source") }, receipt: middle };
  const firstCase = await put("first-case.json", "invented first case artifact");
  const proof = { passed: true, paths: ["source.txt", retained.path, inherited.path],
    sources: { "source.txt": sha("current source"), [retained.path]: retained.sha256, [inherited.path]: inherited.sha256 },
    receipt: effective, retainedEvidence: [retained], inheritedRetainedEvidence: [inherited],
    firstCase: { artifacts: { [firstCase.path]: firstCase.sha256 } } };
  const generations = [];
  for (const [index, previousReceipt, next] of [[1, original, interim], [2, middle, proof]]) {
    const record = { originalReceipt: original, previousReceipt, proof: next };
    const receipt = await put(`receipts/generation-${index}.json`, JSON.stringify(record));
    generations.push({ ...record, receipt });
  }
  const retired = await put("retired.json", "retired receipt bytes");
  const saved = await put(`.beads/retired-artifacts/invented/${retired.sha256}`, "retired receipt bytes");
  await chmod(path.join(root, saved.path), 0o444);
  const data = {
    [id]: { id, status: "in_progress", assignee: `omo:${attempt}`, issue_type: "task",
      description: "PRIVATE-DESCRIPTION", acceptance_criteria: "PRIVATE-ACCEPTANCE",
      dependencies: ["grove-a", "grove-b", "grove-gate", "grove-a"].map(id => ({ id, dependency_type: "blocks" })),
      metadata: { secret: "PRIVATE-METADATA", qrclipWork: { version: 1, paths: ["check.txt"],
        attempt: { id: attempt, coordinator: "grove-reviewer", mode: "direct" } } } },
    "grove-a": { id: "grove-a", status: "closed", issue_type: "task",
      // This second-level edge is deliberately not traversed: the writer does not resolve it here.
      dependencies: [{ id: "grove-not-in-scope", dependency_type: "blocks" }],
      metadata: { qrclipWork: { version: 1, paths: ["source.txt"], accepted: old,
        revalidations: generations, retiredArtifacts: [retired.path],
        artifactArchives: [{ receipt: retired, artifacts: { [retired.path]: saved } }] } } },
    "grove-b": { id: "grove-b", status: "closed", issue_type: "task", metadata: { qrclipWork: {
      version: 1, paths: ["source.txt"], accepted: { ...proof, receipt: other } } } },
    "grove-gate": { id: "grove-gate", issue_type: "gate", status: "closed",
      await_type: "timer", await_id: "invented", closed_at: "2026-01-01T00:00:00Z",
      metadata: { secret: "PRIVATE-GATE" } },
  };
  await put("state.json", JSON.stringify(data));
  await put("calls.jsonl", "");
  const binary = (await put("bin/bd", `#!${process.execPath}
import { appendFileSync, readFileSync } from 'node:fs';
import path from 'node:path';
const args = process.argv.slice(2);
appendFileSync('calls.jsonl', JSON.stringify(args) + '\\n');
if (!args.includes('--sandbox') || !args.includes('--readonly') || !args.includes('--json')) process.exit(9);
if (args.includes('context')) console.log(JSON.stringify({schema_version:1,bd_version:"1.3.4",beads_dir:path.join(process.cwd(),'.beads'),repo_root:process.cwd(),is_redirected:false,backend:"dolt",dolt_mode:"embedded",database:"grove"}));
else if (args.includes('show')) {
 const id = args[args.indexOf('show')+1];
 const value = JSON.parse(readFileSync('state.json'))[id];
 if (!value) process.exit(10);
 console.log(JSON.stringify(Array.isArray(value) ? value : [value]));
} else process.exit(11);
`)).path;
  await chmod(path.join(root, binary), 0o700);
  const policyPath = path.join(root, "policy.json");
  await put("policy.json", JSON.stringify({ version: 1, scope: "explicit-projects", defaultLevel: "disabled",
    projects: [{ root, level: "observation" }] }));
  const env = { ...process.env, PATH: path.join(root, "bin") + path.delimiter + process.env.PATH,
    BDI_WORK_POLICY: policyPath, QRCLIP_AGENT_SESSION: "grove-reader" };
  const run = async (input = { id, attempt }) => JSON.parse((await exec(process.execPath,
    [cli, "seal-preflight", JSON.stringify(input)], { cwd: root, env, maxBuffer: 2 * 1024 * 1024 })).stdout);
  const mutate = async fn => { const state = JSON.parse(await readFile(path.join(root, "state.json"))); fn(state); await put("state.json", JSON.stringify(state)); };
  const calls = async () => (await readFile(path.join(root, "calls.jsonl"), "utf8")).trim().split("\n").filter(Boolean).map(JSON.parse);
  const open = () => mutate(state => {
    state[id].status = "open";
    delete state[id].assignee;
    delete state[id].metadata.qrclipWork.attempt;
  });
  const propose = () => run({ id, type: "pre-prepare-proposal" });
  return { root, put, data, generations, proof, run, mutate, calls, open, propose,
    binary: path.join(root, binary), policyPath };
}

test("actual observation CLI resolves fresh, old, retired and duplicate objects with exact scope and no writes", async t => {
  const f = await fixture(t);
  const before = await readFile(path.join(f.root, "state.json"));
  const result = await f.run();
  assert.equal(result.status, "available");
  assert.equal(result.proofValidation.status, "complete");
  assert.equal(result.binding.attempt, attempt);
  assert.equal(result.binding.type, "active-attempt");
  assert.match(result.binding.sha256, /^[a-f0-9]{64}$/);
  assert.equal(result.binding.store.beadsDir, path.join(f.root, ".beads"));
  assert.equal(result.sealReady, false);
  assert.equal(result.runnerInputs.status, "unavailable");
  const rows = result.proofValidation.objects;
  assert.equal(new Set(rows.map(row => row.path)).size, rows.length);
  assert.equal(rows.length, 14);
  const source = rows.find(row => row.path === "source.txt");
  assert.equal(source.sha256, sha("current source"));
  assert.ok(source.authorities.some(item => item.id === "grove-a"));
  assert.ok(source.authorities.some(item => item.id === "grove-b"));
  assert.ok(source.roles.includes("runner-input-candidate"));
  for (const file of ["receipts/original.json", "receipts/middle.json", "receipts/generation-1.json", "old-evidence.txt", "retained.txt", "inherited.json", "first-case.json"])
    assert.ok(!rows.find(row => row.path === file).roles.includes("runner-input-candidate"));
  for (const row of rows) {
    assert.equal(row.canonicalPath, path.join(f.root, row.path));
    assert.equal(row.identity.links, "1");
    assert.ok(row.ancestry.length);
    assert.equal(row.runnerDestination, null);
  }
  assert.equal(result.generations.length, 4, "duplicate dependency reads preserve resolver order");
  assert.equal(result.archives[0].artifacts[0].original, "retired.json");
  assert.ok(result.archives[0].artifacts[0].saved.path.startsWith(".beads/retired-artifacts/"));
  assert.equal(JSON.stringify(result).includes("PRIVATE-"), false);
  assert.deepEqual(await readFile(path.join(f.root, "state.json")), before);
  for (const args of await f.calls()) {
    assert.ok(args.includes("--readonly"));
    assert.ok(args.includes("context") || args.includes("show"));
    assert.equal(args.includes("grove-not-in-scope"), false);
  }
});

for (const boundary of ["changed-source", "missing-source", "missing-generation", "changed-generation", "broken-link",
  "missing-old-receipt", "changed-old-retained", "missing-inherited", "changed-first-case", "changed-archive", "writable-archive", "uncovered-retired", "conflicting-digest",
  "wrong-attempt", "unknown-input", "fixture", "governed", "directory", "symlink", "generation-symlink", "hardlink", "open-blocker", "gate-open"]) {
  test(`actual scoped CLI refuses incomplete closure: ${boundary}`, async t => {
    const f = await fixture(t);
    if (boundary === "changed-source") await f.put("source.txt", "changed source");
    if (boundary === "missing-source") await rm(path.join(f.root, "source.txt"));
    if (boundary === "missing-generation") await rm(path.join(f.root, "receipts/generation-1.json"));
    if (boundary === "changed-generation") await f.put("receipts/generation-1.json", "changed");
    if (boundary === "missing-old-receipt") await rm(path.join(f.root, "receipts/original.json"));
    if (boundary === "changed-old-retained") await f.put("old-evidence.txt", "changed old retained evidence");
    if (boundary === "missing-inherited") await rm(path.join(f.root, "inherited.json"));
    if (boundary === "changed-first-case") await f.put("first-case.json", "changed artifact");
    const archive = f.data["grove-a"].metadata.qrclipWork.artifactArchives[0].artifacts["retired.json"];
    if (boundary === "changed-archive") await f.put("retired.json", "changed retired original");
    if (boundary === "writable-archive") await chmod(path.join(f.root, archive.path), 0o644);
    if (boundary === "directory") await mkdir(path.join(f.root, "directory"));
    if (boundary === "symlink") { await rm(path.join(f.root, "check.txt")); await symlink("source.txt", path.join(f.root, "check.txt")); }
    if (boundary === "generation-symlink") {
      await rm(path.join(f.root, "receipts/generation-1.json"));
      await symlink("generation-2.json", path.join(f.root, "receipts/generation-1.json"));
    }
    if (boundary === "hardlink") { await rm(path.join(f.root, "check.txt")); await link(path.join(f.root, "source.txt"), path.join(f.root, "check.txt")); }
    await f.mutate(state => {
      const work = state["grove-a"].metadata.qrclipWork;
      if (boundary === "broken-link") work.revalidations[1].previousReceipt = work.accepted.receipt;
      if (boundary === "uncovered-retired") state[id].metadata.qrclipWork.retiredArtifacts = ["check.txt"];
      if (boundary === "fixture") state[id].metadata.qrclipWork.fixture = { stage: "first-case" };
      if (boundary === "governed") state[id].metadata.qrclipWork.attempt.governedScope = {};
      if (boundary === "directory") state[id].metadata.qrclipWork.paths = ["directory"];
      if (boundary === "conflicting-digest") {
        // Both prerequisite proofs are individually fresh over their own scopes,
        // but a protected artifact pin conflicts with the effective source pin.
        state["grove-b"].metadata.qrclipWork.accepted.firstCase = { artifacts: { "source.txt": sha("other version") } };
      }
      if (boundary === "open-blocker") state["grove-b"].status = "open";
      if (boundary === "gate-open") state["grove-gate"].status = "open";
    });
    const before = await readFile(path.join(f.root, "state.json"));
    const result = await f.run({ id, attempt: boundary === "wrong-attempt" ? "00000000-0000-0000-0000-000000000000" : attempt,
      ...(boundary === "unknown-input" && { command: "must-not-run" }) });
    assert.equal(result.status, "unavailable");
    assert.equal(result.sealReady, false);
    assert.equal(result.proofValidation.objects, undefined);
    assert.equal(JSON.stringify(result).includes("PRIVATE-"), false);
    assert.deepEqual(await readFile(path.join(f.root, "state.json")), before);
    for (const args of await f.calls()) {
      assert.ok(args.includes("--readonly"));
      assert.ok(args.includes("context") || args.includes("show"));
    }
  });
}

test("registered read surface uses real observation policy and guarded binding", async t => {
  const f = await fixture(t);
  const decision = await evaluateWorkPolicy({ cwd: f.root, policyPath: f.policyPath, binary: f.binary });
  requireWorkCapability(decision, "seal-preflight");
  assert.throws(() => requireWorkCapability(decision, "check"), { code: "capability" });
  let tool;
  registerWorkTool({ registerTool: value => { tool = value; } }, Type, {
    decide: async () => ({ decision }),
    verify: () => assertWorkBinding(decision.binding),
    tracker: () => createWorkTracker({ cwd: f.root, actor: "grove-reader", binary: f.binary,
      readBinding: decision.binding, env: decision.binding.env,
      beforeCall: () => assertWorkBinding(decision.binding) }),
  });
  const result = await tool.execute("invented-call", { operation: "seal-preflight", input: JSON.stringify({ id, attempt }) }, null, null, {});
  assert.equal(result.details.status, "available");
  assert.equal(result.details.sealReady, false);
  assert.deepEqual(JSON.parse(result.content[0].text), result.details);
});

test("repeated guarded reads refuse target or dependency revision drift without publishing partial objects", async t => {
  for (const changedId of [id, "grove-a"]) {
    await t.test(changedId, async t => {
      const f = await fixture(t);
      const decision = await evaluateWorkPolicy({ cwd: f.root, policyPath: f.policyPath, binary: f.binary });
      let count = 0;
      const tracker = createWorkTracker({ cwd: f.root, actor: "grove-reader", binary: f.binary,
        readBinding: decision.binding, env: decision.binding.env,
        beforeCall: async ({ args }) => {
          await assertWorkBinding(decision.binding);
          if (args.includes("show") && args.includes(changedId) && ++count === 2)
            await f.mutate(state => { state[changedId].status = "blocked"; });
        } });
      const result = await tracker.sealPreflight(id, attempt);
      assert.equal(result.status, "unavailable");
      assert.equal(result.proofValidation.objects, undefined);
      for (const args of await f.calls()) assert.ok(args.includes("context") || args.includes("show"));
    });
  }
});

test("receipt metadata and unrelated fields are excluded from the public projection", async t => {
  const f = await fixture(t);
  await f.mutate(state => { state["grove-b"].metadata.qrclipWork.accepted.receipt.secret = "PRIVATE-RECEIPT-METADATA"; });
  const result = await f.run();
  assert.equal(result.status, "available");
  assert.equal(JSON.stringify(result).includes("PRIVATE-"), false);
});

test("proposal CLI observes open/unassigned work without preparing or approving anything", async t => {
  const f = await fixture(t);
  await f.open();
  const before = await readFile(path.join(f.root, "state.json"));
  const result = await f.propose();
  assert.equal(result.status, "available");
  assert.equal(result.proofValidation.status, "complete");
  assert.equal(result.binding.type, "pre-prepare-proposal");
  assert.equal(Object.hasOwn(result.binding, "attempt"), false);
  assert.equal(result.binding.targetRevisionSha256, result.binding.issues.find(row => row.id === id).revisionSha256);
  assert.deepEqual(Object.keys(result.binding.prerequisites).sort(), ["grove-a", "grove-b", "grove-gate"]);
  assert.equal(result.sealReady, false);
  assert.equal(result.runnerInputs.status, "unavailable");
  assert.ok(result.proofValidation.objects.every(row => row.runnerDestination === null));
  assert.equal(JSON.stringify(result).includes("PRIVATE-"), false);
  assert.deepEqual(await readFile(path.join(f.root, "state.json")), before);
  assert.equal((await f.propose()).binding.sha256, result.binding.sha256);
  assert.equal((await f.run()).status, "unavailable", "proposal cannot satisfy an attempt request");
  for (const args of await f.calls()) {
    assert.ok(args.includes("--readonly"));
    assert.ok(args.includes("context") || args.includes("show"));
  }
});

for (const boundary of ["active", "assigned", "blocked", "old-attempt", "checked", "accepted", "refresh",
  "fixture", "dispatch", "admission", "cancelled", "revalidations", "ambiguous-target", "mismatched-target",
  "ambiguous-blocker", "mismatched-blocker", "open-blocker", "stale-proof", "wrong-type", "mixed-attempt", "caller-scope"]) {
  test(`proposal refuses ineligible or ambiguous scope: ${boundary}`, async t => {
    const f = await fixture(t);
    if (boundary !== "active") await f.open();
    await f.mutate(state => {
      const work = state[id].metadata.qrclipWork;
      if (boundary === "assigned") state[id].assignee = "grove-owner";
      if (boundary === "blocked") state[id].status = "blocked";
      if (boundary === "old-attempt") work.attempt = null;
      if (["checked", "accepted", "refresh", "fixture", "cancelled"].includes(boundary)) work[boundary] = {};
      if (boundary === "revalidations") work.revalidations = [];
      if (boundary === "dispatch") state[id].metadata.qrclipDispatch = {};
      if (boundary === "admission") state[id].metadata.qrclipAdmission = {};
      if (boundary === "ambiguous-target") state[id] = [state[id], structuredClone(state[id])];
      if (boundary === "mismatched-target") state[id].id = "grove-other";
      if (boundary === "ambiguous-blocker") state["grove-b"] = [state["grove-b"], structuredClone(state["grove-b"])];
      if (boundary === "mismatched-blocker") state["grove-b"].id = "grove-other";
      if (boundary === "open-blocker") state["grove-b"].status = "open";
    });
    if (boundary === "stale-proof") await f.put("source.txt", "stale source");
    const before = await readFile(path.join(f.root, "state.json"));
    const result = await f.run({ id, type: boundary === "wrong-type" ? "proposal" : "pre-prepare-proposal",
      ...(boundary === "mixed-attempt" && { attempt }),
      ...(boundary === "caller-scope" && { paths: ["source.txt"] }) });
    assert.equal(result.status, "unavailable");
    assert.equal(result.proofValidation.objects, undefined);
    assert.equal(result.sealReady, false);
    assert.deepEqual(await readFile(path.join(f.root, "state.json")), before);
    for (const args of await f.calls()) {
      assert.ok(args.includes("--readonly"));
      assert.ok(args.includes("context") || args.includes("show"));
    }
  });
}

test("proposal bindings change with target contract, scope, dependencies, effective generation and store", async t => {
  const f = await fixture(t);
  await f.open();
  let prior = await f.propose();
  assert.equal(prior.status, "available");
  for (const change of ["contract", "scope", "dependencies", "generation", "source", "store"]) {
    if (change === "source") await f.put("check.txt", "new proposed source");
    if (change === "scope") await f.put("extra.txt", "extra proposed source");
    if (change === "store") {
      const noms = path.join(f.root, ".beads/embeddeddolt/grove/.dolt/noms");
      await rename(noms, noms + "-previous");
      await f.put(".beads/embeddeddolt/grove/.dolt/noms/manifest", "new invented store identity");
    }
    let generation;
    if (change === "generation") {
      const original = f.data["grove-b"].metadata.qrclipWork.accepted;
      const next = { ...structuredClone(original), firstCase: undefined };
      const record = { originalReceipt: original.receipt, previousReceipt: original.receipt, proof: next };
      generation = { ...record, receipt: await f.put("receipts/next-generation.json", JSON.stringify(record)) };
    }
    await f.mutate(state => {
      if (change === "contract") state[id].acceptance_criteria = "new invented acceptance scope";
      if (change === "scope") state[id].metadata.qrclipWork.paths.push("extra.txt");
      if (change === "dependencies") state[id].dependencies = state[id].dependencies.filter(row => row.id !== "grove-gate");
      if (generation) state["grove-b"].metadata.qrclipWork.revalidations = [generation];
    });
    const next = await f.propose();
    assert.equal(next.status, "available", change);
    assert.notEqual(next.binding.sha256, prior.binding.sha256, change);
    if (["contract", "scope", "dependencies"].includes(change))
      assert.notEqual(next.binding.targetRevisionSha256, prior.binding.targetRevisionSha256, change);
    if (change === "generation")
      assert.notEqual(next.binding.prerequisites["grove-b"], prior.binding.prerequisites["grove-b"]);
    if (change === "store") assert.notDeepEqual(next.binding.store, prior.binding.store);
    prior = next;
  }
});

test("proposal rechecks complete target revision and effective proof after resolving", async t => {
  for (const changedId of [id, "grove-b"]) {
    await t.test(changedId, async t => {
      const f = await fixture(t);
      await f.open();
      const decision = await evaluateWorkPolicy({ cwd: f.root, policyPath: f.policyPath, binary: f.binary });
      let count = 0;
      const tracker = createWorkTracker({ cwd: f.root, actor: "grove-reader", binary: f.binary,
        readBinding: decision.binding, env: decision.binding.env,
        beforeCall: async ({ args }) => {
          await assertWorkBinding(decision.binding);
          if (args.includes("show") && args.includes(changedId) && ++count === 2)
            await f.mutate(state => {
              if (changedId === id) state[id].acceptance_criteria = "changed proposed scope";
              else delete state[changedId].metadata.qrclipWork.accepted.firstCase;
            });
        } });
      const result = await tracker.sealPreflight(id, undefined, { type: "pre-prepare-proposal" });
      assert.equal(result.status, "unavailable");
      assert.equal(result.proofValidation.objects, undefined);
    });
  }
});

test("registered proposal requires existing observation policy and canonical store binding", async t => {
  const f = await fixture(t);
  await f.open();
  const decision = await evaluateWorkPolicy({ cwd: f.root, policyPath: f.policyPath, binary: f.binary });
  let tool;
  registerWorkTool({ registerTool: value => { tool = value; } }, Type, {
    decide: async () => ({ decision }),
    verify: () => assertWorkBinding(decision.binding),
    tracker: () => createWorkTracker({ cwd: f.root, actor: "grove-reader", binary: f.binary,
      readBinding: decision.binding, env: decision.binding.env,
      beforeCall: () => assertWorkBinding(decision.binding) }),
  });
  const request = { operation: "seal-preflight", input: JSON.stringify({ id, type: "pre-prepare-proposal" }) };
  const result = await tool.execute("invented-call", request, null, null, {});
  assert.equal(result.details.status, "available");
  assert.equal(result.details.binding.type, "pre-prepare-proposal");
  const tracker = createWorkTracker({ cwd: f.root, actor: "grove-reader", binary: f.binary });
  assert.equal((await tracker.sealPreflight(id, undefined, { type: "pre-prepare-proposal" })).reason,
    "admitted-store-binding-required");
  await rm(path.join(f.root, ".beads/metadata.json"));
  await assert.rejects(tool.execute("invented-call", request, null, null, {}));
});

test("disabled policy refuses CLI and registered proposal before issue or file reads", async t => {
  const f = await fixture(t);
  await f.open();
  await f.put("policy.json", JSON.stringify({ version: 1, scope: "explicit-projects", defaultLevel: "disabled",
    projects: [{ root: f.root, level: "disabled" }] }));
  await assert.rejects(f.propose(), error => {
    assert.equal(JSON.parse(error.stderr).code, "capability");
    return true;
  });
  const decision = await evaluateWorkPolicy({ cwd: f.root, policyPath: f.policyPath, binary: f.binary });
  let tool;
  registerWorkTool({ registerTool: value => { tool = value; } }, Type, {
    decide: async () => ({ decision }),
    verify: () => assert.fail("unauthorized proposal must stop before verification"),
    tracker: () => assert.fail("unauthorized proposal must stop before tracker construction"),
  });
  await assert.rejects(tool.execute("invented-call", { operation: "seal-preflight",
    input: JSON.stringify({ id, type: "pre-prepare-proposal" }) }, null, null, {}), { code: "capability" });
  assert.ok((await f.calls()).every(args => args.includes("context")));
});

test("unbound constructor cannot claim an authoritative store projection", async t => {
  const f = await fixture(t);
  const tracker = createWorkTracker({ cwd: f.root, actor: "grove-reader", binary: f.binary });
  assert.equal((await tracker.sealPreflight(id, attempt)).reason, "admitted-store-binding-required");
  assert.equal((await f.calls()).length, 0);
});
