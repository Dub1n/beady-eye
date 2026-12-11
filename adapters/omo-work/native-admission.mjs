import { constants } from "node:fs";
import { open, rename, unlink } from "node:fs/promises";
import { dirname, join } from "node:path";
import { isDeepStrictEqual } from "node:util";
import { release, version } from "node:os";
import { randomUUID } from "node:crypto";
import { WorkError, parseWorkMarker, workMarker } from "../../packages/beads-work/agent-work.mjs";
import { requireWorkCapability } from "../../packages/beads-work/policy.mjs";
import { admissionIdentity } from "./ownership.mjs";

const registered = new WeakSet();
const statuses = new Set(["pending", "running", "completed"]);
const fail = (code, text) => { throw new WorkError(code, text); };
const prompt = members => members.map(({ id, attempt }) => workMarker(id, attempt)).join("\n") + "\n" +
  "Perform only these invented ordinary dummy tasks under their individual work contracts. " +
  "Report each bead's assigned paths and bounded implementation result separately. Do not delegate, create other work, " +
  "change configuration, access another project, or accept/close work. " +
  "Stop when the dummy results are ready. Completion is not acceptance.";

function isWsl() {
  return process.platform === "linux" && /microsoft|wsl/i.test(`${release()} ${version()}`);
}

function qualifyGuardedTask(pi, ctx) {
  if (typeof ctx.executeTool !== "function")
    fail("nested-api-unavailable", "The executing tool context must expose the supported ctx.executeTool API.");
  const task = pi.getAllTools?.().find(tool => tool.name === "task");
  const properties = task?.parameters?.properties;
  const supplied = new Set(["prompt", "description", "subagent_type", "run_in_background"]);
  if (!pi.getActiveTools?.().includes("task") ||
      ![...supplied].every(key => properties?.[key]) ||
      (task.parameters.required || []).some(key => !supplied.has(key)))
    fail("native-schema-unavailable", "An active native task tool with the reviewed single-task foreground schema is required.");
}

// Passing this function does not provide isolation or prove that a stopped
// owner has exited. WSL remains eligible for the ordinary guarded Task route.
export function qualifyNativeAdmission(pi, ctx, decision) {
  if (process.platform !== "linux")
    fail("native-guard-unavailable", "The native scheduler execution boundary is unavailable on non-Linux hosts. No task was launched.");
  if (isWsl() && decision?.evidenceProtection?.mode === "isolation")
    fail("native-guard-unavailable", "The native scheduler refuses WSL when evidence protection requires isolation. No task was launched.");
  qualifyGuardedTask(pi, ctx);
}

function qualifyGuardedBridge(pi, ctx) {
  qualifyGuardedTask(pi, ctx);
  // WSL has a verified host-backed Task route. This is only Beads
  // admission, not the scheduler's execution boundary.
  if (process.platform !== "linux")
    fail("native-route-unverified", "The guarded bridge needs successful qualification on this host route. No task was launched.");
}

// Shared durability contract for admission and scheduling. An exclusive intent
// is never removed after an ambiguous write, admission or process interruption.
export async function readJournal(file, limit = 16_384) {
  let handle;
  try {
    handle = await open(file, constants.O_RDONLY | constants.O_NOFOLLOW | constants.O_NONBLOCK);
    const stat = await handle.stat();
    if (!stat.isFile() || stat.size > limit) fail("bridge-state", "Invalid bounded journal; inspect without replay.");
    const text = await handle.readFile("utf8");
    if (Buffer.byteLength(text) > limit) fail("bridge-state", "Journal grew beyond its bound.");
    return JSON.parse(text);
  } catch (error) {
    if (error.code === "ENOENT") return null;
    throw error;
  } finally {
    await handle?.close();
  }
}

export async function writeJournal(file, value, exclusive = false) {
  const destination = exclusive ? file : file + "." + randomUUID();
  const handle = await open(destination, "wx", 0o600);
  try {
    await handle.writeFile(JSON.stringify(value) + "\n");
    await handle.sync();
  } finally {
    await handle.close();
  }
  if (!exclusive) await rename(destination, file);
  const directory = await open(dirname(file), "r");
  try { await directory.sync(); } finally { await directory.close(); }
}

const compact = value => ({ version: 1, state: value.state, project: value.project,
  id: value.id, attempt: value.attempt, coordinator: value.coordinator,
  ...(value.mode && { mode: value.mode }),
  taskId: value.receipt?.taskId || null, toolCallId: value.receipt?.toolCallId || null,
  admission: value.admission || null,
  workerIdentity: value.receipt?.workerIdentity || null,
  nativeStatus: value.receipt?.nativeStatus || null,
  resultSha256: value.receipt?.resultSha256 || null, reason: value.reason || null,
  ...(value.members && { members: value.members, receipts: value.receipts || [],
    nativeReport: value.nativeReport || null }) });

function matchingReceipt(value, member, issue) {
  const receipt = issue.metadata?.qrclipDispatch;
  return receipt?.attemptId === member.attempt && receipt.outcome === "native-admitted" &&
    (!value.admission || (isDeepStrictEqual(receipt.admission, value.admission) &&
      isDeepStrictEqual(issue.metadata?.qrclipAdmission, value.admission))) &&
    !receipt.error && typeof receipt.taskId === "string" && receipt.taskId.length > 0 &&
    statuses.has(receipt.nativeStatus) && /^[a-f0-9]{64}$/.test(receipt.resultSha256) &&
    typeof receipt.toolCallId === "string" && receipt.toolCallId.startsWith(value.callId + "/")
    ? { taskId: receipt.taskId, toolCallId: receipt.toolCallId,
      nativeStatus: receipt.nativeStatus, resultSha256: receipt.resultSha256,
      ...(receipt.workerIdentity && { workerIdentity: receipt.workerIdentity }) } : null;
}

// The scheduler supplies a durable assignment UUID, exact members and a brief.
// Scheduler admission keeps its existing backend; public bridge mode is
// independent of that backend and cannot replace a durable earlier mode.
export async function nativeAdmission(pi, session, ctx, callId, operation, request, signal,
  { qualify, assignment, beforeLaunch, onLaunch } = {}) {
  const mode = assignment ? undefined : request.mode ?? "guarded";
  const members = assignment ? assignment.members.map(({ id, attempt }) => ({ id, attempt })) :
    [{ id: request.id, attempt: request.attempt }];
  if (!members.length || members.length > 4 || new Set(members.map(m => m.id)).size !== members.length ||
      members.some(m => typeof m.id !== "string" || m.id.length > 128 || !parseWorkMarker(workMarker(m.id, m.attempt))) ||
      (assignment && (!/^[a-f0-9-]{36}$/.test(assignment.id) ||
        typeof assignment.brief !== "string" || Buffer.byteLength(assignment.brief) > 16_000)))
    fail("input", "Supply exact bounded assignment members and brief.");
  const scope = await session.decide(ctx);
  requireWorkCapability(scope.decision, "begin");
  await session.verify(scope, ctx);
  const tracker = session.tracker(scope, ctx);
  const file = join(scope.decision.project, ".beads", assignment ?
    `bdi-native-admission-${assignment.id}.json` : "bdi-native-admission.json");
  let value = await readJournal(file, assignment ? 65536 : 16384);
  if (value && (value.version !== 1 || !["intent", "admitted", "frozen"].includes(value.state) ||
      (value.mode !== undefined && value.mode !== "guarded") ||
      (value.state === "admitted" && !value.receipt)))
    fail("bridge-state", "Unknown admission journal; inspect without replay.");
  if (value && (value.project !== scope.decision.project || value.id !== members[0].id ||
      value.attempt !== members[0].attempt || value.coordinator !== scope.state.actor ||
      (assignment && (!isDeepStrictEqual(value.members, members) || value.brief !== assignment.brief ||
        (assignment.admission && !isDeepStrictEqual(value.admission, assignment.admission))))))
    fail("bridge-slot", "The durable project slot belongs to another admission. Inspect it; do not launch another task.");
  const issues = [];
  for (const member of members) {
    const issue = await tracker.issue(member.id);
    const work = issue.metadata?.qrclipWork;
    if (work?.attempt?.id !== member.attempt || work.attempt.coordinator !== scope.state.actor ||
        work.attempt.mode !== "delegate")
      fail("ownership", "Only the actual preparing session can bridge its delegate attempt.");
    issues.push(issue);
  }
  async function reconcile() {
    const receipts = [];
    for (const member of members) receipts.push(matchingReceipt(value, member, await tracker.issue(member.id)));
    const positive = receipts.every(Boolean) && receipts.every(r => isDeepStrictEqual(r, receipts[0]));
    if ((value.receipt && (!positive || !isDeepStrictEqual(value.receipt, receipts[0]))) ||
        (value.receipts && !isDeepStrictEqual(value.receipts, receipts)))
      fail("bridge-receipt", "The recorded native receipt changed. Inspect without replay.");
    value = positive ? { ...value, state: "admitted", receipt: receipts[0],
      ...(assignment && { receipts }), reason: null } :
      { ...value, state: "frozen", reason: "Native acknowledgement is ambiguous; no redispatch." };
    await session.verify(scope, ctx);
    await writeJournal(file, value);
    return compact(value);
  }
  if (value) {
    if (operation === "admit" && !assignment &&
        (mode === "isolated" || (request.mode !== undefined && value.mode !== mode)))
      fail("bridge-mode", "This durable admission does not attest to the requested mode; inspect it without replay.");
    return reconcile();
  }
  if (operation === "status") return { version: 1, state: "absent", project: scope.decision.project,
    id: members[0].id, attempt: members[0].attempt };
  for (const issue of issues) {
    const work = issue.metadata.qrclipWork;
    if (issue.issue_type !== "task" || !issue.labels?.includes("bdi-native-dummy") ||
        issue.status !== "hooked" || issue.metadata?.qrclipDispatch || work.fixture || work.accepted ||
        work.refresh || work.retiredArtifacts?.length || work.artifactArchives?.length ||
        !Array.isArray(work.paths) || work.paths.length > 4 ||
        (assignment ? (issue.dependencies || []).some(d => !["parent-child", "blocks", "related"].includes(d.dependency_type)) : issue.dependencies?.length))
      fail("dummy-scope", "Require prepared ordinary dummy tasks, at most four paths each, supported dependencies, no fixtures or historical proof.");
  }
  if (typeof request.subagent_type !== "string" || !/^[a-zA-Z0-9_-]{1,80}$/.test(request.subagent_type) ||
      !Number.isInteger(request.budgetMs) || request.budgetMs < 1000 || request.budgetMs > 60000 ||
      typeof callId !== "string" || !callId || callId.length > 256)
    fail("input", "Supply a native subagent type and a 1000..60000 ms foreground budget.");
  if (mode === "isolated")
    fail("native-guard-unavailable", "No qualified isolated child executor is installed for this bridge. Ordinary Task dispatch does not supply isolation. No task was launched.");
  (qualify ?? (assignment ? qualifyNativeAdmission : qualifyGuardedBridge))(pi, ctx, scope.decision);
  signal?.throwIfAborted();
  await session.verify(scope, ctx);
  const lock = join(scope.decision.project, ".beads", "bdi-scheduler-lock.json");
  if (!assignment) await writeJournal(lock, { project: scope.decision.project,
    coordinator: scope.state.actor, callId }, true);
  try {
    if (!assignment && await readJournal(join(scope.decision.project, ".beads", "bdi-scheduler.json"), 2 * 1024 * 1024))
      fail("bridge-slot", "A durable scheduler owns project admission; use its reservations.");
    value = { version: 1, state: "intent", project: scope.decision.project,
      id: members[0].id, attempt: members[0].attempt, coordinator: scope.state.actor, callId,
      ...(mode && { mode }),
      subagent_type: request.subagent_type, budgetMs: request.budgetMs,
      admission: await admissionIdentity(scope.decision.project,
        assignment?.runId || randomUUID(), assignment?.id || randomUUID(), members),
      ...(assignment && { members, brief: assignment.brief }) };
    if (assignment?.admission && !isDeepStrictEqual(assignment.admission, value.admission))
      fail("bridge-slot", "The trusted scheduler admission identity changed.");
    await writeJournal(file, value, true);
    try {
      await beforeLaunch?.();
      await session.verify(scope, ctx);
      const deadline = AbortSignal.timeout(request.budgetMs);
      const bounded = signal ? AbortSignal.any([signal, deadline]) : deadline;
      bounded.throwIfAborted();
      let onAbort;
      const aborted = new Promise((_, reject) => {
        onAbort = () => reject(bounded.reason);
        bounded.addEventListener("abort", onAbort, { once: true });
      });
      try {
        for (const member of members) session.admissions.set(member.attempt,
          { callId, members, admission: value.admission });
        const execution = ctx.executeTool("task", {
          description: "BDI ordinary dummy", subagent_type: request.subagent_type,
          prompt: prompt(members) + (assignment ? "\n<assignment>\n" + assignment.brief + "\n</assignment>" : ""),
          run_in_background: false,
        }, { signal: bounded });
        onLaunch?.();
        const returned = await Promise.race([aborted, execution]);
        if (assignment) {
          const text = (returned?.content || []).filter(c => c.type === "text").map(c => c.text).join("\n");
          value.nativeReport = { text: text.slice(0, 2000), truncated: text.length > 2000,
            observed: true, acceptance: false };
        }
      } finally {
        for (const member of members) session.admissions.delete(member.attempt);
        bounded.removeEventListener("abort", onAbort);
      }
    } catch {
      // Throws, cancellation and deadlines prove neither admission nor stopping.
    }
    return await reconcile();
  } finally {
    if (!assignment) await unlink(lock);
  }
}

export function registerAdmissionBridge(pi, Type, session, options = {}) {
  if (registered.has(pi)) return;
  registered.add(pi);
  pi.registerTool({
    name: "bdi_native_admission", label: "BDI native admission",
    description: "One-slot ordinary dummy admission bridge. admit {id,attempt,subagent_type,budgetMs,mode?:'guarded'|'isolated'} after same-session prepare; guarded is the default and does not isolate execution. Isolated refuses unless a qualified isolation backend exists; it never falls back. status {id,attempt} reconciles without dispatch. Requires bdi-native-dummy, budget 1000..60000. Ambiguous ACKs freeze without replay. A deadline does not prove stopping.",
    parameters: Type.Object({ operation: Type.Union([Type.Literal("admit"), Type.Literal("status")]),
      input: Type.String({ maxLength: 2000 }) }),
    async execute(callId, { operation, input }, signal, _update, ctx) {
      if (!["admit", "status"].includes(operation) || typeof input !== "string" || Buffer.byteLength(input) > 2000)
        fail("input", "Supply a bounded bridge request.");
      const request = JSON.parse(input);
      if (!request || Array.isArray(request) || typeof request !== "object" ||
          Object.keys(request).some(key => !["id", "attempt", "subagent_type", "budgetMs", "mode"].includes(key)) ||
          (request.mode !== undefined && (operation !== "admit" || !["guarded", "isolated"].includes(request.mode))) ||
          typeof request.id !== "string" || request.id.length > 160 ||
          !parseWorkMarker(workMarker(request.id, request.attempt)))
        fail("input", "Supply an exact full work ID and prepared attempt.");
      const value = await nativeAdmission(pi, session, ctx, callId, operation, request, signal, options);
      return { content: [{ type: "text", text: JSON.stringify(value) }], details: value };
    },
  });
}
