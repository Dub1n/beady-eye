import assert from "node:assert/strict";
import { test } from "node:test";
import { reconcileOwnership, runtimeInventory, validAdmission } from "../ownership.mjs";

const admission = { version: 1, project: "/invented/grove", worktree: "/invented/grove",
  runId: "invented-run", attemptId: "invented-stable-attempt", beadIds: ["grove-1", "grove-2"] };
const worker = state => ({ admission, runtimeId: "invented-runtime-generation", workerId: "invented-worker",
  taskId: "invented-task", state });
const snapshot = (request, extra = {}) => ({ version: 1, nonce: request.nonce, project: request.project,
  worktree: request.worktree, runId: admission.runId, runtimeId: "invented-runtime-generation", revision: 3, observedAt: Date.now(),
  available: true, complete: true, unmapped: 0, workers: [], orderedAfter: [], admissionReceipts: [], ...extra });
const read = (extra, previous) => runtimeInventory(async request => snapshot(request, extra),
  admission.project, admission.runId, previous);

test("trusted admission requires sorted unique full bead IDs and canonical worktree binding", () => {
  assert.equal(validAdmission(admission), true);
  for (const change of [{ beadIds: ["grove-2", "grove-1"] }, { beadIds: ["grove-1", "grove-1"] },
    { worktree: "/invented/other" }, { attemptId: "" }, { runId: null }])
    assert.equal(validAdmission({ ...admission, ...change }), false);
});

for (const state of ["queued", "starting", "active", "stopping"]) {
  test(`lost ACK adopts exactly one ${state} worker without needing a return receipt`, async () => {
    const inventory = await read({ workers: [worker(state)] });
    const owned = reconcileOwnership(inventory, admission);
    assert.equal(owned.state, "owned");
    assert.equal(owned.nativeState, state);
    assert.equal(owned.worker.workerId, "invented-worker");
  });
}

test("fresh complete absence without a causal admission fence cannot authorize replacement", async () => {
  const inventory = await read({});
  assert.throws(() => reconcileOwnership(inventory, admission), /fence/);
});

test("ordered inventory or a durable final idempotent absent receipt proves unowned", async () => {
  const ordered = await read({ orderedAfter: [admission.attemptId] });
  assert.equal(reconcileOwnership(ordered, admission).state, "unowned");
  const receipt = { admission, durable: true, final: true, idempotent: true,
    outcome: "absent", receiptId: "invented-durable-final" };
  const final = await read({ admissionReceipts: [receipt] });
  assert.equal(reconcileOwnership(final, admission).proof.receipt.receiptId, receipt.receiptId);
  for (const flag of ["durable", "final", "idempotent"])
    await assert.rejects(read({ admissionReceipts: [{ ...receipt, [flag]: false }] }), /unqualified/);
});

test("inventory conflicts, unmapped rows, unknown statuses and incomplete metadata freeze", async () => {
  for (const workers of [
    [worker("active"), { ...worker("queued"), workerId: "other-worker" }],
    [{ ...worker("active"), state: "unknown" }],
    [{ ...worker("active"), admission: null }],
    [{ ...worker("active"), runtimeId: "other-runtime" }],
  ]) await assert.rejects(read({ workers }), /inventory/i);
  const changed = await read({ workers: [{ ...worker("active"), admission: { ...admission, runId: "other-run" } }] });
  assert.throws(() => reconcileOwnership(changed, admission), /Conflicting/);
  const inventory = await read({ workers: [worker("active")] });
  assert.throws(() => reconcileOwnership(inventory, admission,
    { runtimeId: "invented-runtime-generation", workerId: "replacement", taskId: "invented-task" }), /changed/);
});

test("unavailable, stale, truncated, unmapped, wrong-scope or replayed inventories freeze", async () => {
  for (const extra of [{ available: false }, { complete: false }, { unmapped: 1 },
    { observedAt: Date.now() - 6000 }, { observedAt: Date.now() + 6000 },
    { project: "/invented/other" }, { runId: "other-run" }, { nonce: "replayed" }, { revision: -1 }])
    await assert.rejects(read(extra), /inventory/i);
  await assert.rejects(runtimeInventory(undefined, admission.project, admission.runId), /No qualified/);
  await assert.rejects(read({}, { runtimeId: "another-generation", revision: 1 }), /generation/);
  await assert.rejects(read({}, { runtimeId: "invented-runtime-generation", revision: 4 }), /generation/);
});

test("unresponsive authoritative inventory has a bounded unavailable result", async () => {
  await assert.rejects(runtimeInventory(() => new Promise(() => {}), admission.project, admission.runId), /deadline/);
});
