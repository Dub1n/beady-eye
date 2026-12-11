import assert from "node:assert/strict";
import { execFile } from "node:child_process";
import { mkdir, readFile, symlink, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { test } from "node:test";
import { promisify } from "node:util";
import { actor, execute, host, launch, result, sandbox, task } from "./host.mjs";

const exec = promisify(execFile);
const inheritedPath = process.env.PATH;
const child = "fixture-delegated-worker";
const childTask = "st_fixture_worker";
const callId = "fixture-delegated-dispatch";
const bdi = resolve(process.env.BDI_TEST_BIN || "bin/bdi");

async function initializeTracker(project, root, bd) {
  const env = {
    HOME: root,
    XDG_CONFIG_HOME: join(root, ".config"),
    TMPDIR: root,
    PATH: `${join(root, "tracker-bin")}:/usr/bin:/bin`,
    USER: "fixture",
    GIT_MASTER: "1",
    BD_NO_HOOKS: "true",
    BD_DISABLE_METRICS: "1",
    BEADS_DOLT_AUTO_START: "false",
    BEADS_DOLT_SHARED_SERVER: "false",
  };
  await exec("git", ["init", "--quiet"], { cwd: project.cwd, env, timeout: 3000 });
  await exec(bd, ["--sandbox", "init", "--prefix", "smt", "--stealth",
    "--skip-agents", "--skip-hooks", "--non-interactive"], { cwd: project.cwd, env, timeout: 15_000 });
}

async function bdiSnapshot(project, root, taskDirectory, observations, id) {
  const config = join(root, ".config", "beady-eye", "config.toml");
  await writeFile(config, `[[projects]]\nname = "harbor"\npath = "${project.cwd}"\n\n` +
    `[omo.harbor]\ntask_directory = "${taskDirectory}"\nobservation_directory = "${observations}"\n`);
  const env = {
    HOME: root,
    XDG_CONFIG_HOME: join(root, ".config"),
    PATH: `${join(root, "tracker-bin")}:/usr/bin:/bin`,
    GIT_CONFIG_NOSYSTEM: "1",
    BD_DISABLE_METRICS: "1",
    BEADS_DOLT_SHARED_SERVER: "false",
  };
  const { stdout } = await exec(bdi, ["--config", config, id, "--all", "--json"],
    { cwd: project.cwd, env, timeout: 15_000 });
  return JSON.parse(stdout);
}

function projectNode(snapshot, id) {
  return snapshot.trees.flatMap(tree => tree.nodes)
    .find(node => node.project === "harbor" && node.id === id);
}

function assertNode(snapshot, id, { status, coordinator, childSession, activityState, assigned }) {
  const node = projectNode(snapshot, id);
  assert.ok(node, `bdi snapshot contains ${id}`);
  assert.equal(node.status, status);
  if (coordinator !== undefined) assert.equal(node.activity?.coordinator, coordinator);
  assert.equal(node.activity?.child_session ?? null, childSession);
  if (activityState !== undefined) assert.equal(node.activity?.state, activityState);
  assert.equal(node.assigned, assigned);
}

async function recordWorker(project, root, taskDirectory, observations, id, preparedAttempt, nativeStatus) {
  const now = new Date();
  const created = "2026-01-01T00:00:00.000Z";
  await writeFile(join(taskDirectory, childTask + ".json"), JSON.stringify({
    task_id: childTask,
    created_at: created,
    updated_at: now.toISOString(),
    status: nativeStatus,
    parent_session_id: actor,
    child_session_id: child,
    name: "Invented delegated worker",
    agent_type: "reviewer",
  }));
  await writeFile(join(observations, "frame-lifecycle.json"), JSON.stringify({
    version: 1,
    scope: { project: "harbor", taskDirectory },
    epoch: "fixture-epoch",
    sequence: 1,
    observedAt: now.toISOString(),
    expiresAt: new Date(now.getTime() + 5000).toISOString(),
    admissions: [{
      bead: id,
      attempt: preparedAttempt,
      toolCall: callId,
      task: childTask,
      parent: actor,
      created,
      initialChild: child,
      invalid: false,
    }],
    workers: [{
      session: child,
      identity: "fixture-host:worker:activity",
      model: "invented/reviewer",
      presence: "live_busy",
      execution: nativeStatus === "running" ? "active" : "inactive",
      source: "authenticated-host-baseline",
      observedAt: now.toISOString(),
      task: childTask,
      parent: actor,
      created,
      child,
    }],
  }));
  return bdiSnapshot(project, root, taskDirectory, observations, id);
}

test("delegated lifecycle distinguishes worker execution from coordinator acceptance", {
  timeout: 120_000,
}, async t => {
  const s = await sandbox(t);
  const project = await s.project("harbor", { store: false });
  const root = dirname(project.cwd);
  const archive = join(root, "lifecycle.jsonl");
  const archiveVariable = "BDI_BEADS_LIFECYCLE_ARCHIVE";
  const existingArchive = process.env[archiveVariable];
  process.env[archiveVariable] = archive;
  t.after(() => {
    if (existingArchive === undefined) delete process.env[archiveVariable];
    else process.env[archiveVariable] = existingArchive;
  });
  const { stdout: bdPath } = await exec("which", ["bd"], {
    env: { ...process.env, PATH: inheritedPath },
  });
  const bd = bdPath.trim();
  const trackerBin = join(root, "tracker-bin");
  await mkdir(trackerBin);
  await symlink(bd, join(trackerBin, "bd"));
  await initializeTracker(project, root, bd);
  process.env.PATH = `${trackerBin}:/usr/bin:/bin`;
  delete process.env.BEADS_DIR;
  const taskDirectory = join(root, "native-tasks");
  const observations = join(root, "observations");
  await mkdir(taskDirectory);
  await mkdir(observations);
  const source = "lifecycle-check.txt";
  await writeFile(join(project.cwd, source), "invented delegated check\n");
  await s.policy([{ root: project.cwd, level: "management" }]);
  const creator = host();
  const creatorContext = creator.ctx(project.cwd, actor);
  await launch(creator, creatorContext);
  const { details: created } = await execute(creator, creatorContext, "create", {
    title: "Verify the delegated lifecycle",
    objective: "Run a delegated check and close it from the coordinator.",
    paths: [source],
  });
  await s.policy([{ root: project.cwd, level: "delegation" }]);

  const parent = host();
  const parentContext = parent.ctx(project.cwd, actor);
  await launch(parent, parentContext);
  let snapshot = await bdiSnapshot(project, root, taskDirectory, observations, created.id);
  assertNode(snapshot, created.id, { status: "open", childSession: null, assigned: false });
  const { details: prepared } = await execute(parent, parentContext, "prepare", {
    id: created.id,
    mode: "delegate",
  });
  assert.equal(prepared.packet.attempt.coordinator, actor);
  snapshot = await bdiSnapshot(project, root, taskDirectory, observations, created.id);
  assertNode(snapshot, created.id, {
    status: "hooked", coordinator: actor, childSession: null, assigned: true,
  });

  const dispatch = task({ prompt: `${prepared.marker}\nRun the fixture check.` }, callId);
  assert.equal(await parent.emit(dispatch, parentContext), undefined);
  assert.equal(await parent.emit(result(dispatch, {
    task_id: childTask,
    status: "running",
    child_session: child,
  }), parentContext), undefined);
  const { details: issue } = await execute(parent, parentContext, "show", { id: created.id });
  assert.equal(issue.status, "in_progress");
  assert.equal(issue.metadata.qrclipDispatch.taskId, childTask);
  snapshot = await bdiSnapshot(project, root, taskDirectory, observations, created.id);
  assertNode(snapshot, created.id, {
    status: "in_progress", coordinator: actor, childSession: null, assigned: true,
  });
  assert.notEqual(projectNode(snapshot, created.id).active, true);

  snapshot = await recordWorker(project, root, taskDirectory, observations,
    created.id, "previous-attempt", "running");
  assertNode(snapshot, created.id, {
    status: "in_progress", coordinator: actor, childSession: null, assigned: true,
  });
  assert.notEqual(projectNode(snapshot, created.id).active, true);

  snapshot = await recordWorker(project, root, taskDirectory, observations, created.id, prepared.attempt, "running");
  assertNode(snapshot, created.id, {
    status: "in_progress", coordinator: actor, childSession: child, assigned: true,
  });
  assert.equal(projectNode(snapshot, created.id).active, true);

  const worker = host();
  const workerContext = worker.ctx(project.cwd, child);
  await launch(worker, workerContext);
  const childCreated = await execute(worker, workerContext, "create", {
    title: "Record a worker-created follow-up",
    objective: "Prove that creation is attributed to the session calling the tool.",
    paths: [],
  });
  await execute(worker, workerContext, "prepare", { id: childCreated.details.id, mode: "direct" });
  const checked = await execute(worker, workerContext, "check", {
    id: created.id,
    attempt: prepared.attempt,
    kind: "functional",
    budgetMs: 5000,
    command: process.execPath,
    args: ["-e", "require('node:assert/strict').equal(require('node:fs').readFileSync(process.argv[1], 'utf8'), process.argv[2])",
      source, "invented delegated check\n"],
  });
  assert.equal(checked.details.passed, true);
  const { details: afterCheck } = await execute(parent, parentContext, "show", { id: created.id });
  assert.equal(afterCheck.status, "in_progress");
  assert.equal(afterCheck.metadata.qrclipWork.checked.passed, true);
  assert.deepEqual(afterCheck.metadata.qrclipWork.checked.reviewReady, {
    attemptId: prepared.attempt, ready: true,
  });
  assert.equal(afterCheck.metadata.qrclipWork.checked.receipt.sha256, checked.details.receipt.sha256);
  snapshot = await recordWorker(project, root, taskDirectory, observations, created.id, prepared.attempt, "running");
  assert.equal(projectNode(snapshot, created.id).active, true);
  assert.equal(projectNode(snapshot, created.id).activity.acceptance_ready, true);
  assert.equal(projectNode(snapshot, created.id).activity.state, "Working");
  await assert.rejects(execute(worker, workerContext, "accept", {
    id: created.id,
    attempt: prepared.attempt,
  }), { code: "ownership" });
  assert.equal((await execute(parent, parentContext, "show", { id: created.id })).details.status, "in_progress");
  snapshot = await recordWorker(project, root, taskDirectory, observations, created.id, prepared.attempt, "completed");
  assertNode(snapshot, created.id, {
    status: "in_progress",
    coordinator: actor,
    childSession: child,
    activityState: "AwaitingAcceptance",
    assigned: true,
  });
  assert.notEqual(projectNode(snapshot, created.id).active, true);
  assert.equal(projectNode(snapshot, created.id).activity.acceptance_ready, true);

  const replay = await parent.emit(task({ prompt: prepared.marker }, "fixture-stale-replay"), parentContext);
  assert.equal(replay.block, true);
  assert.match(replay.reason, /marker is stale or already dispatched/);

  const { details: accepted } = await execute(parent, parentContext, "accept", {
    id: created.id, attempt: prepared.attempt,
  });
  assert.deepEqual(accepted, { id: created.id, accepted: true });
  const { details: closed } = await execute(parent, parentContext, "show", { id: created.id });
  assert.equal(closed.metadata.qrclipWork.accepted.receipt.sha256, checked.details.receipt.sha256);
  snapshot = await bdiSnapshot(project, root, taskDirectory, observations, created.id);
  const closedNode = projectNode(snapshot, created.id);
  assert.equal(closedNode?.status, "closed");
  assert.equal(closedNode.assigned, false);
  assert.equal(closedNode.activity.acceptance_ready, false);
  assert.notEqual(closedNode.active, true);
  const rows = (await readFile(archive, "utf8")).trimEnd().split("\n").map(JSON.parse);
  assert.deepEqual(rows.filter(row => row.beadId === childCreated.details.id)
    .map(({ actor, status }) => [actor, status]), [
      [child, "open"], [child, "blocked"], [child, "in_progress"],
    ]);
  const handoff = rows.find(row => row.beadId === created.id && row.actor === child && row.status === "in_progress");
  assert.equal(handoff?.coordinator, actor);
  assert.equal(handoff.check.actor, child);
  assert.equal(handoff.check.ready, true);
  assert.equal(handoff.check.receiptDigest, checked.details.receipt.sha256);
  const archivedClose = rows.find(row => row.beadId === created.id && row.actor === actor && row.status === "closed");
  assert.equal(archivedClose?.acceptedReceiptDigest, checked.details.receipt.sha256);
});
