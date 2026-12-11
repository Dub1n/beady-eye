import { execFile } from "node:child_process";
import { promisify, isDeepStrictEqual } from "node:util";
import { realpath, readdir, lstat, readFile } from "node:fs/promises";
import { join, relative, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";
import { createHash, randomUUID } from "node:crypto";
import { WorkError } from "../../packages/beads-work/agent-work.mjs";
import { readJournal, writeJournal } from "./native-admission.mjs";
import { admissionIdentity } from "./ownership.mjs";

const execute = promisify(execFile);
const supervisor = fileURLToPath(new URL("../../tools/qualify-omo-process.py", import.meta.url));
const fail = text => { throw new WorkError("dedicated-process", text); };
const stateFile = (project, run) => join(project, ".beads", "bdi-dedicated-" +
  createHash("sha256").update(run).digest("hex") + ".json");
const python = async args => JSON.parse((await execute("python3", [supervisor, ...args],
  { timeout: 110000, maxBuffer: 1024 * 1024 })).stdout);

// Explicit source validation has no tracker client or acceptance authority. Its
// private project owns only journals and resources; the actual tracker is a
// read-only supervisor mount. Authorization is exact per leaf/file/actor.
export async function scheduleSourceValidation(contract, actor) {
  if (!actor || contract.actor !== actor || contract.disposable !== false ||
      contract.sourceWork?.profile !== "android-offline-v1" ||
      contract.writerAttempt || contract.schedulerRunId ||
      await realpath(contract.project) !== contract.project)
    fail("Require explicit actor-bound Android source validation without writer authority.");
  await python(["--validate-source", JSON.stringify(contract)]);
  const file = stateFile(contract.project, contract.run);
  const state = { version: 1, backend: "dedicated-source-validation", actor,
    id: contract.leafId, runId: randomUUID(), state: "admitting", contract };
  await writeJournal(file, state, true);
  const input = file + ".contract.json";
  await writeJournal(input, contract, true);
  const executeSupervisor = async args => JSON.parse((await execute("python3", [supervisor, ...args],
    { timeout: 1250000, maxBuffer: 8 * 1024 * 1024 })).stdout);
  state.boundary = await executeSupervisor([input]);
  state.state = "stopped";
  await writeJournal(file, state);
  state.review = await executeSupervisor(["--verify", contract.run]);
  state.state = state.review.verified ? "validated" : "validation-blocked";
  await writeJournal(file, state);
  return state;
}

// Explicit operator-only backend. This never supplies a native Task inventory,
// modifies the native qualifier, or reclaims an existing attempt. The caller
// must obtain a policy-bound writer with delegation permission before entry.
export async function scheduleDedicatedProcess(tracker, contract, actor) {
  const project = await realpath(contract.project);
  if (project !== contract.project || !contract.disposable || !actor ||
      contract.writerAttempt || contract.schedulerRunId ||
      !Number.isInteger(contract.seconds) || contract.seconds < 1 || contract.seconds > 90)
    fail("Require a canonical disposable project, actual coordinator and bounded fresh contract.");
  const allowed = await realpath(contract.allowed);
  const scope = relative(project, allowed);
  if (!scope || scope.startsWith(".." + sep) || scope === ".." ||
      scope.split(sep).some(part => [".beads", ".git"].includes(part)) ||
      (!contract.sourceWork && (await readdir(allowed)).length) || (await lstat(contract.allowed)).isSymbolicLink() ||
      !resolve(contract.run).startsWith(project + sep) ||
      resolve(contract.run).startsWith(allowed + sep) || resolve(contract.run) === allowed)
    fail("Require a fresh assigned directory disjoint from tracker and evidence.");
  if (contract.sourceWork) await python(["--validate-source", JSON.stringify(contract)]);
  const paths = contract.sourceWork ? contract.sourceWork.files.map(file => scope + "/" + file) : [scope];
  const issue = await tracker.issue(contract.leafId);
  const work = issue.metadata?.qrclipWork;
  if (issue.id !== contract.leafId || issue.status !== "open" || issue.assignee ||
      issue.issue_type !== "task" || !issue.labels?.includes("bdi-native-dummy") ||
      issue.dependencies?.length || work?.version !== 1 || work.fixture ||
      work.attempt || work.accepted || work.checked || issue.metadata?.qrclipDispatch ||
      !isDeepStrictEqual(work.paths, paths))
    fail("Only one fresh labeled ordinary leaf with the exact isolated marker scope is eligible.");
  const state = { version: 1, backend: "dedicated-process", project, actor,
    runId: randomUUID(), id: issue.id, state: "preparing", contract };
  // A lost preparation response or supervisor result freezes this consumed
  // scheduler slot. Never replay prepare or launch while reconciling it.
  const file = stateFile(project, contract.run);
  await writeJournal(file, state, true);
  const prepared = await tracker.prepare(issue.id, { mode: "delegate", name: "dedicated dummy process" });
  state.attempt = prepared.attempt;
  state.contract = { ...contract, writerAttempt: state.attempt, schedulerRunId: state.runId };
  state.admission = await admissionIdentity(project, state.runId, state.runId,
    [{ id: state.id, attempt: state.attempt }]);
  state.state = "prepared";
  await writeJournal(file, state);
  const input = file + ".contract.json";
  await writeJournal(input, state.contract, true);
  await tracker.beginDispatch(state.id, state.attempt, state.admission);
  state.state = "admitting";
  await writeJournal(file, state);
  await python([input]);
  return reconcileDedicatedProcess(tracker, project, actor, contract.run);
}

export async function reconcileDedicatedProcess(tracker, project, actor, run) {
  const file = stateFile(project, run);
  const state = await readJournal(file, 65536);
  if (!state || state.backend !== "dedicated-process" || state.project !== project ||
      state.actor !== actor || state.contract.run !== run || !state.attempt ||
      !["admitting", "stopped"].includes(state.state))
    fail("No original prepared dedicated admission is available for reconciliation.");
  const executed = await readJournal(join(state.contract.run, "contract.json"), 65536);
  if (!executed || Object.entries(state.contract).some(([key, value]) =>
    !isDeepStrictEqual(value, executed[key]))) fail("Original process contract changed.");
  const proof = await python(["--verify", state.contract.run]);
  if (!proof.verified || proof.project !== project || proof.leafId !== state.id ||
      proof.writerAttempt !== state.attempt || proof.schedulerRunId !== state.runId)
    fail("Original process evidence does not bind this exact writer attempt.");
  const value = await tracker.issue(state.id);
  if (value.metadata?.qrclipWork?.attempt?.id !== state.attempt ||
      !isDeepStrictEqual(value.metadata?.qrclipAdmission, state.admission))
    fail("Tracker attempt or original admission changed.");
  const files = {};
  for (const file of ["admission.json", "contract.json", "worker.jsonl", "boundary-proof.json",
    "view/denied/marker.txt", ...(state.contract.sourceWork ? ["source.patch"] : [])]
    .map(file => join(run, file)).concat(state.contract.denied).sort())
    files[relative(project, file)] = createHash("sha256").update(await readFile(file)).digest("hex");
  for (const [file, digest] of Object.entries(proof.sourceEvidence || {})) files[file] = digest;
  if (Object.keys(files).length > 32) fail("Source process evidence exceeds the writer's bounded file contract.");
  const receipt = { outcome: "dedicated-process-exited", childSession: proof.sessionId,
    resultSha256: proof.outputSha256, admission: state.admission };
  const prior = value.metadata?.qrclipDispatch;
  if (prior) {
    if (prior.attemptId !== state.attempt || Object.entries(receipt).some(([key, expected]) =>
      !isDeepStrictEqual(prior[key], expected))) fail("Conflicting original process receipt.");
  } else await tracker.dispatched(state.id, state.attempt, receipt);
  state.state = "stopped";
  state.proof = { ...proof, processEvidence: { writerAttempt: state.attempt, files } };
  await writeJournal(file, state);
  return state;
}
