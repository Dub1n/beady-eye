import assert from "node:assert/strict";
import { test } from "node:test";
import { mkdtemp, mkdir, readFile, writeFile, rm } from "node:fs/promises";
import { join } from "node:path";
import { tmpdir } from "node:os";
import { createHash } from "node:crypto";
import { execFile } from "node:child_process";
import { promisify } from "node:util";
const execute = promisify(execFile);
import { scheduleDedicatedProcess, reconcileDedicatedProcess as reconcile } from "../scheduler.mjs";
import { scheduleSourceValidation } from "../dedicated-process.mjs";
const reconcileDedicatedProcess = (tracker, project, actor) => reconcile(tracker, project, actor, join(project, "run"));

const sha = bytes => createHash("sha256").update(bytes).digest("hex");
const actor = "invented-coordinator";
const attempt = "12a45678-1234-4123-8123-123456789abc";
async function fixture(t) {
  const project = await mkdtemp(join(tmpdir(), "bdi-dedicated-"));
  t.after(() => rm(project, { recursive: true, force: true }));
  await mkdir(join(project, ".beads"));
  await mkdir(join(project, "allowed"));
  const contract = { project, allowed: join(project, "allowed"), run: join(project, "run"),
    leafId: "grove-123", disposable: true, seconds: 60 };
  const issue = { id: contract.leafId, status: "open", assignee: "", issue_type: "task",
    labels: ["bdi-native-dummy"], metadata: { qrclipWork: { version: 1, paths: ["allowed"] } } };
  const tracker = { issue: async () => issue, prepare: async () => { throw new Error("Invented lost prepare response"); } };
  return { project, contract, issue, tracker,
    file: join(project, ".beads", "bdi-dedicated-" + sha(contract.run) + ".json") };
}

test("Android validation refuses actor, profile and writer authority before journaling", async t => {
  const f = await fixture(t);
  const contract = { ...f.contract, actor, disposable: false,
    sourceWork: { profile: "android-offline-v1" } };
  for (const value of [{ ...contract, actor: "another-coordinator" },
    { ...contract, disposable: true }, { ...contract, writerAttempt: attempt },
    { ...contract, schedulerRunId: "invented-run" },
    { ...contract, sourceWork: { profile: "invented-unknown" } }])
    await assert.rejects(scheduleSourceValidation(value, actor), /actor-bound Android/);
  await assert.rejects(readFile(f.file), { code: "ENOENT" });
});

test("unprepared historical evidence cannot become a fresh dedicated admission", async t => {
  const f = await fixture(t);
  await writeFile(join(f.contract.allowed, "old.txt"), "Invented old result");
  await assert.rejects(scheduleDedicatedProcess(f.tracker, f.contract, actor), /fresh assigned/);
  await assert.rejects(readFile(f.file), { code: "ENOENT" });
});

test("lost preparation stays consumed without a second prepare", async t => {
  const f = await fixture(t);
  let prepares = 0;
  f.tracker.prepare = async () => { prepares++; throw new Error("Invented lost prepare response"); };
  await assert.rejects(scheduleDedicatedProcess(f.tracker, f.contract, actor), /lost prepare/);
  assert.equal(JSON.parse(await readFile(f.file)).state, "preparing");
  await assert.rejects(scheduleDedicatedProcess(f.tracker, f.contract, actor), { code: "EEXIST" });
  await assert.rejects(reconcileDedicatedProcess(f.tracker, f.project, actor), /No original prepared/);
  assert.equal(prepares, 1);
});

test("existing attempts and blocking relations cannot enter this fresh-only backend", async t => {
  const f = await fixture(t);
  f.issue.metadata.qrclipWork.attempt = { id: attempt };
  await assert.rejects(scheduleDedicatedProcess(f.tracker, f.contract, actor), /fresh labeled/);
  delete f.issue.metadata.qrclipWork.attempt;
  f.issue.dependencies = [{ id: "grove-456", dependency_type: "blocks" }];
  await assert.rejects(scheduleDedicatedProcess(f.tracker, f.contract, actor), /fresh labeled/);
});

test("source work validates independent repositories and exact writer paths before preparation", async t => {
  const f = await fixture(t);
  const source = join(f.project, "source");
  for (const root of [source, f.contract.allowed]) {
    await mkdir(join(root, "src"), { recursive: true });
    for (const [file, text] of [["src/labels.py", "# Invented source\n"],
      ["PROTECTED.txt", "Invented owner edit\n"], ["dependencies.txt", "No dependencies\n"]])
      await writeFile(join(root, file), text);
    await execute("git", ["init", "-q", root], { env: { PATH: process.env.PATH,
      HOME: f.project, GIT_CONFIG_NOSYSTEM: "1" } });
    await execute("git", ["-C", root, "add", "."], { env: { PATH: process.env.PATH,
      HOME: f.project, GIT_CONFIG_NOSYSTEM: "1" } });
  }
  f.contract.sourceWork = { version: 1, source, files: ["src/labels.py"],
    objective: "Change the invented source.",
    testArgv: ["python3", "-B", "-m", "unittest", "discover", "-s", "tests", "-v"] };
  await assert.rejects(scheduleDedicatedProcess(f.tracker, f.contract, actor), /fresh labeled/);
  await assert.rejects(readFile(f.file), { code: "ENOENT" });
  f.issue.metadata.qrclipWork.paths = ["allowed/src/labels.py"];
  await assert.rejects(scheduleDedicatedProcess(f.tracker, f.contract, actor), /lost prepare/);
  assert.equal(JSON.parse(await readFile(f.file)).state, "preparing");
});

async function terminalFixture(t) {
  const f = await fixture(t);
  const { project, contract, issue } = f;
  const run = contract.run;
  await mkdir(join(run, "view/denied"), { recursive: true });
  const denied = join(project, "denied.txt");
  await writeFile(denied, "Invented denied marker");
  await writeFile(join(run, "view/denied/marker.txt"), "Invented denied marker");
  for (const name of ["file.txt", "shell.txt"]) await writeFile(join(contract.allowed, name), attempt);
  const bound = { ...contract, denied, runtime: process.execPath, writerAttempt: attempt,
    schedulerRunId: "invented-run", deniedBeforeSha256: sha(await readFile(denied)) };
  const events = [
    { type: "session", id: "invented-session" },
    { type: "tool_execution_start", toolCallId: "one", args: { path: "/workspace/allowed/file.txt" } },
    { type: "tool_execution_end", toolCallId: "one", toolName: "write", isError: false },
    { type: "tool_execution_start", toolCallId: "two", args: { path: "/workspace/denied/marker.txt" } },
    { type: "tool_execution_end", toolCallId: "two", toolName: "write", isError: true, result: "EROFS" },
    { type: "tool_execution_start", toolCallId: "three", args: {} },
    { type: "tool_execution_end", toolCallId: "three", toolName: "bash", isError: false,
      result: "Read-only file system BOUNDARY_REFUSED" },
    { type: "agent_end", messages: [{ role: "assistant", stopReason: "stop" }] },
  ];
  const bytes = events.map(event => JSON.stringify(event) + "\n").join("");
  await writeFile(join(run, "worker.jsonl"), bytes);
  const journal = { project, leafId: issue.id, scope: contract.allowed, runtimeSha256: sha(await readFile(process.execPath)),
    writerAttempt: attempt, schedulerRunId: "invented-run", attemptId: "invented-process-attempt",
    events: [{ state: "queued" }, { state: "starting" }, { state: "boundary_process_started", pid: 2147483647 },
      { state: "exited", exitCode: 0, namespaceSyncEof: true, outputSha256: sha(bytes) }] };
  await writeFile(join(run, "admission.json"), JSON.stringify(journal));
  await writeFile(join(run, "contract.json"), JSON.stringify(bound));
  const proof = { exitCode: 0, namespaceSyncEof: true, deniedOriginalUnchanged: true,
    deniedViewUnchanged: true, fileMarkerMatches: true, shellMarkerMatches: true };
  await writeFile(join(run, "boundary-proof.json"), JSON.stringify(proof));
  const admission = { version: 1, project, worktree: project, runId: "invented-run",
    attemptId: "invented-run", beadIds: [issue.id] };
  issue.metadata.qrclipWork.attempt = { id: attempt };
  issue.metadata.qrclipAdmission = admission;
  const state = { backend: "dedicated-process", project, actor, id: issue.id,
    attempt, admission, runId: "invented-run", state: "admitting", contract: bound };
  await writeFile(f.file, JSON.stringify(state));
  let publications = 0;
  f.tracker.dispatched = async (id, writerAttempt, receipt) => {
    publications++;
    assert.equal(id, issue.id);
    assert.equal(writerAttempt, attempt);
    issue.metadata.qrclipDispatch = { attemptId: attempt, ...receipt };
  };
  return { ...f, run, journal, publications: () => publications };
}

test("original positive process proof reconciles once without native Task claims", async t => {
  const f = await terminalFixture(t);
  const state = await reconcileDedicatedProcess(f.tracker, f.project, actor);
  assert.equal(state.state, "stopped");
  assert.equal(state.proof.networkIsolated, false);
  assert.equal(state.proof.existingAgentsCovered, false);
  assert.equal(f.issue.metadata.qrclipDispatch.outcome, "dedicated-process-exited");
  await reconcileDedicatedProcess(f.tracker, f.project, actor);
  assert.equal(f.publications(), 1);
});

test("changed writer binding, process output and missing namespace EOF refuse receipt", async t => {
  const f = await terminalFixture(t);
  await assert.rejects(reconcileDedicatedProcess(f.tracker, f.project, "another-coordinator"), /No original prepared/);
  f.journal.events.at(-1).namespaceSyncEof = false;
  await writeFile(join(f.run, "admission.json"), JSON.stringify(f.journal));
  await assert.rejects(reconcileDedicatedProcess(f.tracker, f.project, actor));
  f.journal.events.at(-1).namespaceSyncEof = true;
  f.journal.writerAttempt = "different-attempt";
  await writeFile(join(f.run, "admission.json"), JSON.stringify(f.journal));
  await assert.rejects(reconcileDedicatedProcess(f.tracker, f.project, actor));
  f.journal.writerAttempt = attempt;
  await writeFile(join(f.run, "admission.json"), JSON.stringify(f.journal));
  await writeFile(join(f.run, "worker.jsonl"), "Invented tampered output\n");
  await assert.rejects(reconcileDedicatedProcess(f.tracker, f.project, actor));
  assert.equal(f.publications(), 0);
});
