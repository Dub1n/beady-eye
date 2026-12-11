import { randomUUID } from "node:crypto";
import { realpath } from "node:fs/promises";
import { isDeepStrictEqual } from "node:util";
import { WorkError } from "../../packages/beads-work/agent-work.mjs";

const fail = text => { throw new WorkError("ownership-inventory", text); };
const text = value => typeof value === "string" && value.length > 0 && value.length <= 512;
const live = new Set(["queued", "starting", "active", "stopping"]);
const same = (a, b) => isDeepStrictEqual(a, b);

export async function admissionIdentity(project, runId, attemptId, members) {
  const canonical = await realpath(project);
  return { version: 1, project: canonical, worktree: canonical, runId, attemptId,
    beadIds: members.map(m => m.id).sort() };
}

export function validAdmission(value) {
  return value?.version === 1 && text(value.project) && value.project.startsWith("/") &&
    value.worktree === value.project && text(value.runId) && text(value.attemptId) &&
    Array.isArray(value.beadIds) && value.beadIds.length > 0 && value.beadIds.length <= 4 &&
    value.beadIds.every(id => typeof id === "string" && /^[a-zA-Z0-9][a-zA-Z0-9._-]{0,127}$/.test(id)) &&
    same(value.beadIds, [...new Set(value.beadIds)].sort());
}

// Capability supplied by the host adapter, never by tool input. No installed
// native API currently qualifies complete, causally ordered admission inventory.
// Passive observer/session/task-file records cannot stand in for this provider.
export async function runtimeInventory(provider, project, runId, previous) {
  if (!provider) fail("No qualified authoritative native inventory provider; retain ownership.");
  const request = { version: 1, project, worktree: project, runId, nonce: randomUUID() };
  let timer;
  let value;
  try {
    value = await Promise.race([provider(request, { signal: AbortSignal.timeout(1500) }),
      new Promise((_, reject) => { timer = setTimeout(() =>
        reject(new WorkError("ownership-inventory", "Authoritative inventory deadline expired; retain ownership.")), 1500); })]);
  } finally { clearTimeout(timer); }
  if (!value || Buffer.byteLength(JSON.stringify(value)) > 262144 || value.version !== 1 ||
      value.nonce !== request.nonce || value.project !== project || value.worktree !== project ||
      value.runId !== runId ||
      value.available !== true || value.complete !== true || value.unmapped !== 0 ||
      !text(value.runtimeId) || !Number.isSafeInteger(value.revision) || value.revision < 0 ||
      !Number.isFinite(value.observedAt) || Math.abs(Date.now() - value.observedAt) > 5000 ||
      !Array.isArray(value.workers) || value.workers.length > 256 ||
      !Array.isArray(value.orderedAfter) || value.orderedAfter.length > 256 ||
      value.orderedAfter.some(id => !text(id)) ||
      !Array.isArray(value.admissionReceipts) || value.admissionReceipts.length > 256 ||
      (previous && (previous.runtimeId !== value.runtimeId || value.revision < previous.revision)))
    fail("Native inventory is unavailable, incomplete, stale, unmapped or from a changed runtime generation.");
  const seen = new Set();
  const attempts = new Set();
  const beads = new Set();
  for (const worker of value.workers) {
    if (!validAdmission(worker.admission) || worker.admission.project !== project ||
        !live.has(worker.state) || !text(worker.workerId) || !text(worker.taskId) ||
        worker.runtimeId !== value.runtimeId || seen.has(worker.workerId))
      fail("Native inventory contains an unmapped or conflicting worker identity.");
    if (attempts.has(worker.admission.attemptId) || worker.admission.beadIds.some(id => beads.has(id)))
      fail("Native inventory has conflicting owners for an attempt or bead.");
    seen.add(worker.workerId);
    attempts.add(worker.admission.attemptId);
    worker.admission.beadIds.forEach(id => beads.add(id));
  }
  const receipts = new Set();
  for (const receipt of value.admissionReceipts) {
    if (!validAdmission(receipt.admission) || receipt.admission.project !== project ||
        receipt.durable !== true || receipt.final !== true || receipt.idempotent !== true ||
        receipt.outcome !== "absent" || !text(receipt.receiptId) ||
        receipts.has(receipt.admission.attemptId) || attempts.has(receipt.admission.attemptId) ||
        receipt.admission.beadIds.some(id => beads.has(id)))
      fail("Native inventory contains an unqualified final admission receipt.");
    receipts.add(receipt.admission.attemptId);
  }
  return value;
}

// This validates evidence from a trusted runtime adapter. It does not turn a
// task result, process exit, passive observation or caller JSON into authority.
// Durable journal validation deliberately does not require a fresh timestamp.
export function validStoppedSettlement(proof, receipt, admission, members, ownership, previous) {
  const worker = receipt?.workerIdentity || ownership?.worker;
  return Boolean(proof?.version === 1 && proof.state === "stopped" && proof.stopped === true &&
    proof.durable === true && proof.final === true && proof.admissionSettled === true &&
    proof.descendantsStopped === true && text(proof.nonce) && text(proof.receiptId) &&
    typeof proof.evidence === "string" && proof.evidence.length > 0 && proof.evidence.length <= 2000 &&
    Number.isFinite(proof.observedAt) && Number.isSafeInteger(proof.revision) && proof.revision >= 0 &&
    receipt?.state === "admitted" && text(receipt.taskId) && text(receipt.toolCallId) &&
    /^[a-f0-9]{64}$/.test(receipt.resultSha256) && validAdmission(admission) &&
    same(receipt.admission, admission) && same(proof.admission, admission) &&
    Array.isArray(members) && same(admission.beadIds, members.map(m => m.id).sort()) &&
    members.every(m => typeof m.attempt === "string" && /^[a-f0-9-]{36}$/.test(m.attempt)) &&
    same(proof.members, members.map(({ id, attempt }) => ({ id, attempt }))) &&
    text(worker?.runtimeId) && text(worker?.workerId) && worker.taskId === receipt.taskId &&
    (!ownership?.worker || same(ownership.worker, worker)) && same(proof.worker, worker) &&
    proof.taskId === receipt.taskId && proof.toolCallId === receipt.toolCallId &&
    proof.resultSha256 === receipt.resultSha256 &&
    (!previous || (previous.runtimeId === worker.runtimeId && proof.revision >= previous.revision)));
}

// The original worker must be known before querying settlement. A nonce binds
// the response to this observation; final/durable admission fencing excludes a
// delayed queue start or later descendant. Missing capability retains ownership.
export async function runtimeSettlement(provider, receipt, admission, members, ctx, ownership, previous) {
  const worker = receipt?.workerIdentity || ownership?.worker;
  if (!provider || !worker) return null;
  const request = structuredClone({ version: 1, nonce: randomUUID(), admission,
    members: members.map(({ id, attempt }) => ({ id, attempt })), worker,
    taskId: receipt.taskId, toolCallId: receipt.toolCallId, resultSha256: receipt.resultSha256 });
  let timer;
  let value;
  try {
    value = await Promise.race([
      provider(structuredClone(receipt), ctx, { request: structuredClone(request), signal: AbortSignal.timeout(1500) }),
      new Promise((_, reject) => { timer = setTimeout(() => reject(new WorkError(
        "ownership-settlement", "Runtime settlement deadline expired; retain ownership.")), 1500); }),
    ]);
  } finally { clearTimeout(timer); }
  if (value == null) return null;
  if (Buffer.byteLength(JSON.stringify(value)) > 16384 || value.nonce !== request.nonce ||
      Math.abs(Date.now() - value.observedAt) > 5000 ||
      !validStoppedSettlement(value, receipt, admission, members, ownership, previous))
    throw new WorkError("ownership-settlement", "Runtime settlement is incomplete, stale or identity-conflicting; retain ownership.");
  return structuredClone(value);
}

export function reconcileOwnership(inventory, admission, previousWorker) {
  if (!validAdmission(admission) || admission.project !== inventory.project)
    fail("Admission identity is incomplete or belongs to another project.");
  const overlapping = inventory.workers.filter(w =>
    w.admission.attemptId === admission.attemptId ||
    w.admission.beadIds.some(id => admission.beadIds.includes(id)));
  if (overlapping.length) {
    if (overlapping.length !== 1 || !same(overlapping[0].admission, admission))
      fail("Conflicting workers or admission metadata; retain all reservations.");
    const worker = overlapping[0];
    const identity = { runtimeId: worker.runtimeId, workerId: worker.workerId, taskId: worker.taskId };
    if (previousWorker && !same(previousWorker, identity))
      fail("The adopted native worker identity changed; retain all reservations.");
    return { state: "owned", worker: identity, nativeState: worker.state };
  }
  const receipt = inventory.admissionReceipts.find(r => same(r.admission, admission));
  if (!inventory.orderedAfter.includes(admission.attemptId) && !receipt)
    fail("Inventory does not fence the original admission; absence cannot authorize replacement.");
  return { state: "unowned", proof: { runtimeId: inventory.runtimeId, revision: inventory.revision,
    observedAt: inventory.observedAt, admission, orderedAfter: inventory.orderedAfter.includes(admission.attemptId),
    receipt: receipt || null } };
}
