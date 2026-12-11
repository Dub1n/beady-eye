import assert from "node:assert/strict";
import { test } from "node:test";
import { runtimeSettlement, validStoppedSettlement } from "../ownership.mjs";

const admission = { version: 1, project: "/invented/grove", worktree: "/invented/grove",
  runId: "invented-run", attemptId: "invented-assignment", beadIds: ["grove-1", "grove-2"] };
const members = ["grove-1", "grove-2"].map((id, i) => ({ id,
  attempt: "ccec4a9e-bca0-4ed5-9d9d-ea161aa8207" + (i + 1) }));
const receipt = { state: "admitted", admission, taskId: "invented-task", toolCallId: "invented-call/1",
  resultSha256: "a".repeat(64), workerIdentity: { runtimeId: "invented-generation",
    workerId: "invented-worker", taskId: "invented-task" } };
const proof = request => ({ ...request, state: "stopped", stopped: true, durable: true, final: true,
  admissionSettled: true, descendantsStopped: true, revision: 4, observedAt: Date.now(),
  receiptId: "invented-final-receipt", evidence: "Invented trusted authority fenced admission and all descendants." });
const read = (change = {}, extra = {}) => runtimeSettlement(async (_receipt, _ctx, { request, signal }) => {
  assert.ok(signal instanceof AbortSignal);
  return { ...proof(request), ...change };
}, extra.receipt || receipt, admission, members, {}, extra.ownership, extra.previous);

test("settlement binds the exact admission, worker, call, digest and all member attempts", async () => {
  const value = await read();
  assert.ok(validStoppedSettlement(value, receipt, admission, members));
  // A durable fence remains valid on reload; age alone cannot undo settlement.
  assert.ok(validStoppedSettlement({ ...value, observedAt: 0 }, receipt, admission, members));
  for (const [key, value] of Object.entries({ project: "/invented/other", worktree: "/invented/other",
    runId: "other-run", attemptId: "other-assignment", beadIds: ["grove-1"] }))
    await assert.rejects(read({ admission: { ...admission, [key]: value } }), /identity-conflicting/);
  for (const key of ["runtimeId", "workerId", "taskId"])
    await assert.rejects(read({ worker: { ...receipt.workerIdentity, [key]: "invented-other" } }), /identity-conflicting/);
  for (const change of [{ taskId: "other-task" }, { toolCallId: "other-call" }, { resultSha256: "b".repeat(64) },
    { members: members.slice(0, 1) }, { members: [...members].reverse() },
    { members: [{ ...members[0], attempt: members[1].attempt }, members[1]] }])
    await assert.rejects(read(change), /identity-conflicting/);
});

test("queued, starting, active, stopping, unknown and incomplete results cannot settle", async () => {
  for (const state of ["queued", "starting", "active", "stopping", "unknown", "completed", "absent"])
    await assert.rejects(read({ state }), /incomplete/);
  for (const field of ["stopped", "durable", "final", "admissionSettled", "descendantsStopped"])
    for (const value of [false, null, undefined, "true"])
      await assert.rejects(read({ [field]: value }), /incomplete/);
  for (const change of [{ nonce: "old-query" }, { receiptId: "" }, { evidence: "" },
    { evidence: "x".repeat(2001) }, { observedAt: Date.now() - 6000 },
    { observedAt: Date.now() + 6000 }, { revision: -1 }, { revision: 1.5 },
    { padding: "x".repeat(16384) }, { version: 2 }])
    await assert.rejects(read(change), /incomplete/);
});

test("missing capability, unknown worker and negative response retain ownership", async () => {
  assert.equal(await runtimeSettlement(undefined, receipt, admission, members), null);
  assert.equal(await runtimeSettlement(() => assert.fail("Unknown worker cannot query settlement"),
    { ...receipt, workerIdentity: null }, admission, members), null);
  assert.equal(await runtimeSettlement(async () => null, receipt, admission, members), null);
  await assert.rejects(runtimeSettlement(async () => { throw new Error("Invented disconnect"); },
    receipt, admission, members), /disconnect/);
});

test("adopted original identity may settle but conflicts and runtime revision rollback cannot", async () => {
  const ownership = { worker: receipt.workerIdentity };
  const value = await read({}, { receipt: { ...receipt, workerIdentity: null }, ownership });
  assert.ok(validStoppedSettlement(value, { ...receipt, workerIdentity: null }, admission, members, ownership));
  await assert.rejects(read({}, { ownership: { worker: { ...receipt.workerIdentity, workerId: "other" } } }), /identity-conflicting/);
  await assert.rejects(read({}, { previous: { runtimeId: "other-generation", revision: 1 } }), /identity-conflicting/);
  await assert.rejects(read({}, { previous: { runtimeId: receipt.workerIdentity.runtimeId, revision: 5 } }), /identity-conflicting/);
  assert.ok(await read({}, { previous: { runtimeId: receipt.workerIdentity.runtimeId, revision: 4 } }));
});

test("provider mutations cannot change expected identities or replay a previous query", async () => {
  const original = structuredClone(receipt);
  await assert.rejects(runtimeSettlement(async (copy, _ctx, { request }) => {
    copy.taskId = "invented-other";
    request.admission.runId = "invented-other-run";
    return proof(request);
  }, receipt, admission, members), /identity-conflicting/);
  assert.deepEqual(receipt, original);
  const old = await read();
  await assert.rejects(runtimeSettlement(async () => old, receipt, admission, members), /identity-conflicting/);
});

test("a provider that ignores cancellation cannot block settlement indefinitely", async () => {
  await assert.rejects(runtimeSettlement(() => new Promise(() => {}), receipt, admission, members), /deadline/);
});
