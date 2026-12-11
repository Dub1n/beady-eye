import assert from "node:assert/strict";
import { execFile } from "node:child_process";
import { createHash, randomBytes } from "node:crypto";
import { chmod, mkdir, mkdtemp, readFile, realpath, rm, writeFile } from "node:fs/promises";
import os from "node:os";
import path from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { promisify } from "node:util";

const exec = promisify(execFile);
const bdiBinary = process.env.BDI_TEST_BINARY;
const writerCli = fileURLToPath(new URL("../cli.mjs", import.meta.url));
const hash = bytes => createHash("sha256").update(bytes).digest("hex");
const shellQuote = value => `'${value.replaceAll("'", "'\\''")}'`;

test("governed coordination preserves current ownership, protected work, and reviewer acceptance",
  { skip: !bdiBinary, timeout: 540_000 }, async t => {
    const binary = await realpath(bdiBinary);
    const configuredBdBinary = process.env.BDI_TEST_BD_BINARY;
    const bdBinary = configuredBdBinary ? await realpath(configuredBdBinary) : "bd";
    const root = await mkdtemp(path.join(await realpath(os.tmpdir()), "bdi-governed-"));
    let completed = false;
    const timings = [];
    t.after(async () => {
      await writeFile(path.join(root, "command-timings.json"), JSON.stringify(timings, null, 2) + "\n");
      if (completed && process.env.BDI_TEST_KEEP_ARTIFACTS !== "1")
        await rm(root, { recursive: true, force: true });
      else t.diagnostic(`Governed fixture artifacts retained at ${root}`);
    });

    const project = path.join(root, "grove");
    const operatorFiles = path.join(root, "operator");
    const home = path.join(root, "home");
    const policyPath = path.join(operatorFiles, "coordinator-policy.json");
    const workPolicyPath = path.join(operatorFiles, "work-policy.json");
    const writer = path.join(operatorFiles, "beads-work");
    const taskDirectory = path.join(operatorFiles, "native-tasks");
    const observationDirectory = path.join(operatorFiles, "observations");
    const runDir = path.join(root, "run");
    const planPath = path.join(root, "plan.json");
    await mkdir(operatorFiles);
    await Promise.all([
      mkdir(path.join(project, "src"), { recursive: true }),
      mkdir(home),
      mkdir(taskDirectory, { mode: 0o700 }),
      mkdir(observationDirectory, { mode: 0o700 }),
    ]);
    await Promise.all([chmod(taskDirectory, 0o700), chmod(observationDirectory, 0o700)]);

    const env = {
      ...process.env,
      PATH: [
        configuredBdBinary ? path.dirname(bdBinary) : "",
        process.env.PATH || "",
      ].filter(Boolean).join(path.delimiter),
      HOME: home,
      XDG_CONFIG_HOME: home,
      BD_NO_HOOKS: "true",
      BD_DISABLE_METRICS: "1",
      GIT_MASTER: "1",
      BEADS_DOLT_SHARED_SERVER: "false",
      BD_DOLT_SHARED_SERVER: "false",
    };
    const execWithDiagnostics = async (file, args, options, label) => {
      const started = performance.now();
      let passed = false;
      try {
        const result = await exec(file, args, options);
        passed = true;
        return result;
      } catch (error) {
        if (!(error instanceof Error)) throw error;
        const stderr = "stderr" in error ? String(error.stderr).trim() : "";
        const details = [
          "code" in error && error.code !== undefined ? `code=${String(error.code)}` : "",
          "signal" in error && error.signal ? `signal=${String(error.signal)}` : "",
          "killed" in error ? `killed=${String(error.killed)}` : "",
        ].filter(Boolean).join(", ");
        throw new Error(`${label} failed${details ? ` (${details})` : ""}: ${error.message}` +
          `${stderr ? `\n${label} stderr:\n${stderr}` : ""}`,
          { cause: error });
      } finally {
        timings.push({ label, passed, milliseconds: Math.round(performance.now() - started) });
      }
    };
    await execWithDiagnostics(bdBinary, [
      "--sandbox", "init", "--non-interactive", "--skip-agents", "--skip-hooks", "--prefix", "grove",
    ], { cwd: project, env, timeout: 60_000, killSignal: "SIGKILL" }, "bd init");

    const descriptorPath = path.join(operatorFiles, "trusted-fixture.json");
    const executable = "/usr/bin/true";
    const executableHash = hash(await readFile(executable));
    const descriptor = {
      version: 1,
      executable,
      sha256: executableHash,
      args: [],
      cleanup: { executable, sha256: executableHash, args: [] },
      verifyCleanup: { executable, sha256: executableHash, args: [] },
      env: { PATH: "/usr/bin:/bin" },
      projectInputs: [],
    };
    const descriptorBytes = Buffer.from(JSON.stringify(descriptor));
    await writeFile(descriptorPath, descriptorBytes, { mode: 0o600 });
    await writeFile(workPolicyPath, JSON.stringify({
      version: 1,
      scope: "explicit-projects",
      defaultLevel: "disabled",
      projects: [{
        root: project,
        level: "delegation",
        trustedFixtures: {
          "governed-check": { descriptor: descriptorPath, sha256: hash(descriptorBytes) },
        },
      }],
    }), { mode: 0o600 });
    await writeFile(writer, [
      "#!/bin/sh",
      `BDI_WORK_POLICY=${shellQuote(workPolicyPath)}; export BDI_WORK_POLICY`,
      `exec ${shellQuote(process.execPath)} ${shellQuote(writerCli)} "$@"`,
      "",
    ].join("\n"), { mode: 0o700 });
    await chmod(writer, 0o700);

    const credentials = {};
    const tokenBytes = {};
    for (const role of ["operator", "worker", "lead", "reviewer"]) {
      const bytes = Buffer.from(randomBytes(32).toString("hex"));
      assert.ok(bytes.length >= 24);
      const credential = path.join(operatorFiles, `${role}.credential`);
      tokenBytes[role] = bytes;
      credentials[role] = credential;
      await writeFile(credential, bytes, { mode: 0o600 });
    }
    await Promise.all(Object.values(credentials).map(credential => chmod(credential, 0o600)));

    const bd = async args => {
      const { stdout } = await execWithDiagnostics(bdBinary, ["--sandbox", ...args, "--json"], {
        cwd: project, env, timeout: 15_000, killSignal: "SIGKILL",
      }, `bd ${args[0]}`);
      return JSON.parse(stdout);
    };
    const create = async (title, { type = "task", parent, labels = [], blockedBy = [] } = {}) => {
      return bd([
        "create", title,
        "--description", `Complete the invented ${title.toLowerCase()} work item.`,
        "--labels", [...new Set(["omo-work", ...labels])].join(","),
        "--acceptance", "",
        "--type", type,
        ...(parent ? ["--parent", parent] : []),
        "--metadata", JSON.stringify({ qrclipWork: { version: 1, paths: ["src"] } }),
        ...(blockedBy.length ? ["--deps", blockedBy.join(",")] : []),
      ]);
    };
    const writerAction = async (operation, input, actor) => {
      const { stdout } = await execWithDiagnostics(writer, [operation, JSON.stringify(input)], {
        cwd: project,
        env: { ...env, BDI_WORK_POLICY: workPolicyPath, QRCLIP_AGENT_SESSION: actor },
        timeout: 60_000,
        killSignal: "SIGKILL",
      }, `beads-work ${operation} ${input.id || ""}`);
      return JSON.parse(stdout);
    };
    const issue = async id => {
      const result = await bd(["show", id]);
      return Array.isArray(result) ? result[0] : result;
    };
    const assertAccepted = async id => {
      const accepted = await issue(id);
      assert.equal(accepted.status, "closed");
      assert.equal(accepted.metadata.qrclipWork.checked.passed, true);
      assert.ok(accepted.metadata.qrclipWork.accepted);
    };
    const bdi = async args => {
      const { stdout } = await execWithDiagnostics(binary, args, {
        cwd: project, env, timeout: 150_000, killSignal: "SIGKILL", maxBuffer: 2 * 1024 * 1024,
      }, `bdi ${args.slice(0, 3).join(" ")} ${args.includes("--bead") ? args[args.indexOf("--bead") + 1] : ""}`);
      assert.ok(Object.values(tokenBytes).every(token => !stdout.includes(token.toString("utf8"))),
        "CLI output must not disclose credential bytes");
      return JSON.parse(stdout);
    };
    const rejectsBdi = async (args, expectedError) => {
      await assert.rejects(
        exec(binary, args, {
          cwd: project, env, timeout: 60_000, killSignal: "SIGKILL", maxBuffer: 2 * 1024 * 1024,
        }),
        error => {
          assert.ok(error instanceof Error);
          assert.equal(error.code, 1, `expected a CLI refusal, not a failed invocation: ${error.message}`);
          const stdout = "stdout" in error ? String(error.stdout) : "";
          assert.ok(Object.values(tokenBytes).every(token => !stdout.includes(token.toString("utf8"))),
            "failed CLI output must not disclose credential bytes");
          if (expectedError) assert.match(String(error.stderr), expectedError);
          return true;
        },
      );
    };
    const credentialArgs = role => ["--credential", credentials[role]];
    const governed = async (action, role, bead, extra = []) => bdi([
      "coord", "governed", action, "--run-dir", runDir, ...credentialArgs(role),
      ...(bead ? ["--bead", bead] : []), ...extra,
    ]);
    const selectedBeads = reconciliation => reconciliation.selected.map(item => item.bead);

    const tree = await create("Governed root", { type: "epic", labels: ["governed"] });
    const rootId = tree.id;
    const outside = await create("Outside ownership", { type: "epic" });
    const prerequisite = await create("Required child", {
      parent: rootId, labels: ["governed"],
    });
    const activeProtected = await create("Protected selected work", {
      parent: rootId, labels: ["governed"],
    });
    const ambiguous = await create("Ambiguous selected work", {
      parent: rootId, labels: ["governed"],
    });
    const ambiguousAttempt = "22222222-2222-4222-8222-222222222222";
    await bd(["update", ambiguous.id, "--assignee", `omo:${ambiguousAttempt}`, "--status", "in_progress"]);

    const orphan = await create("Recoverable abandoned work", {
      parent: rootId, labels: ["governed"],
    });
    const orphanPrepared = await writerAction("prepare", { id: orphan.id, mode: "direct" }, "prior-abandoned");
    const blockedOrphan = await create("Recoverable blocked work", {
      parent: rootId, labels: ["governed"],
    });
    const blockedPrepared = await writerAction("prepare", {
      id: blockedOrphan.id, mode: "direct",
    }, "prior-blocked");
    await bd([
      "update", blockedOrphan.id, "--assignee", `omo:${blockedPrepared.attempt}`, "--status", "blocked",
    ]);
    const orphanEvidence = "Operator confirmed the prior owner stopped.";
    const blockedEvidence = "Operator confirmed the blocked prior owner stopped.";
    const delegatedOrphan = await create("Observed delegated orphan", {
      parent: rootId, labels: ["governed"],
    });
    const delegatedPrepared = await writerAction("prepare", {
      id: delegatedOrphan.id, mode: "delegate",
    }, "prior-delegated");
    const delegatedTask = "st_governed_orphan";
    const delegatedCall = "call_governed_orphan";
    const delegatedChild = "child_governed_orphan";
    const delegatedAttempt = delegatedPrepared.attempt;
    const delegatedParent = delegatedPrepared.packet.attempt.coordinator;
    const delegatedCreated = new Date().toISOString();
    const delegatedIssue = await issue(delegatedOrphan.id);
    await bd([
      "update", delegatedOrphan.id,
      "--assignee", `omo:${delegatedAttempt}`,
      "--status", "in_progress",
      "--metadata", JSON.stringify({
        ...delegatedIssue.metadata,
        qrclipDispatch: {
          attemptId: delegatedAttempt,
          taskId: delegatedTask,
          toolCallId: delegatedCall,
          childSession: delegatedChild,
          outcome: "native-admitted",
        },
      }),
    ]);

    const rootKey = `grove:${rootId}`;
    const policy = {
      version: 1,
      project,
      root: rootKey,
      writer,
      work_policy: workPolicyPath,
      selection_label: "governed",
      fixture: "governed-check",
      operator: "operator",
      worker: "worker",
      root_approver: "lead",
      parent_owners: { [rootId]: "reviewer" },
      credentials: Object.fromEntries(Object.entries(tokenBytes).map(([role, bytes]) => [role, hash(bytes)])),
      activity: {
        task_directory: taskDirectory,
        observation_directory: observationDirectory,
      },
      stopped: {
        [orphanPrepared.attempt]: {
          bead: orphan.id,
          assignee: `omo:${orphanPrepared.attempt}`,
          status: "in_progress",
          coordinator: "prior-abandoned",
          evidence: orphanEvidence,
        },
        [blockedPrepared.attempt]: {
          bead: blockedOrphan.id,
          assignee: `omo:${blockedPrepared.attempt}`,
          status: "blocked",
          coordinator: "prior-blocked",
          evidence: blockedEvidence,
        },
      },
    };
    await writeFile(policyPath, JSON.stringify(policy), { mode: 0o600 });

    const { stdout: planOutput } = await execWithDiagnostics(binary, [
      "coord", "plan", "--project-dir", project, "--root", rootKey,
    ], { cwd: project, env, timeout: 25_000, killSignal: "SIGKILL" }, "bdi coord plan");
    await writeFile(planPath, planOutput, { mode: 0o600 });
    await bdi([
      "coord", "governed", "start", "--plan", planPath, "--policy", policyPath,
      "--run-dir", runDir, ...credentialArgs("operator"), "--disposable",
    ]);
    await governed("prepare", "reviewer", activeProtected.id);
    const activeAttempt = (await issue(activeProtected.id)).metadata.qrclipWork.attempt.id;
    await bd([
      "update", activeProtected.id,
      "--assignee", `omo:${activeAttempt}`,
      "--status", "in_progress",
    ]);
    assert.equal((await issue(delegatedOrphan.id)).metadata.qrclipWork.attempt.mode, "delegate");

    await governed("recover", "operator", orphan.id, [
      "--attempt", orphanPrepared.attempt,
      "--assignee", `omo:${orphanPrepared.attempt}`,
      "--status", "in_progress",
      "--evidence", orphanEvidence,
    ]);
    await governed("recover", "operator", blockedOrphan.id, [
      "--attempt", blockedPrepared.attempt,
      "--assignee", `omo:${blockedPrepared.attempt}`,
      "--status", "blocked",
      "--evidence", blockedEvidence,
    ]);
    assert.equal((await issue(orphan.id)).status, "open");
    assert.equal((await issue(orphan.id)).assignee ?? "", "");
    assert.equal((await issue(blockedOrphan.id)).status, "open");
    assert.equal((await issue(blockedOrphan.id)).assignee ?? "", "");
    await bd(["update", orphan.id, "--parent", outside.id]);
    await bd(["update", blockedOrphan.id, "--parent", outside.id]);
    await rejectsBdi([
      "coord", "governed", "recover", "--run-dir", runDir, ...credentialArgs("operator"),
      "--bead", activeProtected.id,
      "--attempt", activeAttempt,
      "--assignee", `omo:${activeAttempt}`,
      "--status", "in_progress",
      "--evidence", "No stopped attestation exists for active work.",
    ]);
    await rejectsBdi([
      "coord", "governed", "recover", "--run-dir", runDir, ...credentialArgs("operator"),
      "--bead", ambiguous.id,
      "--attempt", ambiguousAttempt,
      "--assignee", `omo:${ambiguousAttempt}`,
      "--status", "in_progress",
      "--evidence", "No matching receipt exists for ambiguous work.",
    ]);
    const observedRecovery = [
      "coord", "governed", "recover", "--run-dir", runDir, ...credentialArgs("operator"),
      "--bead", delegatedOrphan.id,
      "--attempt", delegatedAttempt,
      "--assignee", `omo:${delegatedAttempt}`,
      "--status", "in_progress",
      "--observed",
    ];
    await rejectsBdi(observedRecovery);
    assert.equal((await issue(delegatedOrphan.id)).assignee, `omo:${delegatedAttempt}`);

    const writeDelegatedObservation = async (status, sequence) => {
      const now = new Date();
      const observedAt = now.toISOString();
      const taskRecord = {
        task_id: delegatedTask,
        project: "grove",
        bead_id: delegatedOrphan.id,
        attempt_id: delegatedAttempt,
        created_at: delegatedCreated,
        updated_at: observedAt,
        status,
        parent_session_id: delegatedParent,
        child_session_id: delegatedChild,
        notification: { run_epoch: 1 },
      };
      await writeFile(path.join(taskDirectory, `${delegatedTask}.json`),
        JSON.stringify(taskRecord), { mode: 0o600 });
      await writeFile(path.join(observationDirectory, "frame-governed.json"), JSON.stringify({
        version: 1,
        scope: { project: "grove", taskDirectory },
        epoch: "epoch_governed_orphan",
        sequence,
        observedAt,
        expiresAt: new Date(now.getTime() + 4_000).toISOString(),
        admissions: [{
          bead: delegatedOrphan.id,
          attempt: delegatedAttempt,
          toolCall: delegatedCall,
          task: delegatedTask,
          parent: delegatedParent,
          created: delegatedCreated,
          initialChild: delegatedChild,
          runEpoch: 1,
          invalid: false,
        }],
        workers: [],
      }), { mode: 0o600 });
    };
    await writeDelegatedObservation("running", 1);
    await rejectsBdi(observedRecovery);
    assert.equal((await issue(delegatedOrphan.id)).assignee, `omo:${delegatedAttempt}`);
    await writeDelegatedObservation("cancelled", 2);
    await governed("recover", "operator", delegatedOrphan.id, [
      "--attempt", delegatedAttempt,
      "--assignee", `omo:${delegatedAttempt}`,
      "--status", "in_progress",
      "--observed",
    ]);
    assert.equal((await issue(delegatedOrphan.id)).status, "open");
    assert.equal((await issue(delegatedOrphan.id)).assignee ?? "", "");
    await governed("prepare", "reviewer", delegatedOrphan.id);
    await governed("submit", "worker", delegatedOrphan.id);
    await governed("accept", "reviewer", delegatedOrphan.id);
    await assertAccepted(delegatedOrphan.id);

    let state = await governed("reconcile", "operator");
    assert.ok(selectedBeads(state).includes(rootId), "the selected root is present");
    assert.ok(selectedBeads(state).includes(activeProtected.id),
      "active protected work remains visible in the current selection");
    assert.equal((await issue(activeProtected.id)).assignee, `omo:${activeAttempt}`,
      "reconciliation does not reclaim an active writer attempt");
    assert.equal(state.selected.find(item => item.bead === ambiguous.id)?.stage, "owner_unresolved");
    assert.equal((await issue(ambiguous.id)).assignee, `omo:${ambiguousAttempt}`);
    await bd(["update", ambiguous.id, "--parent", outside.id]);
    await rejectsBdi([
      "coord", "governed", "prepare", "--run-dir", runDir, ...credentialArgs("reviewer"),
      "--bead", activeProtected.id,
    ]);
    await bd(["update", activeProtected.id, "--parent", outside.id]);
    state = await governed("reconcile", "operator");
    assert.ok(!selectedBeads(state).includes(activeProtected.id),
      "the active protected item leaves the selected ownership tree only after an external move");

    const candidate = await create("Dynamic dependent child", {
      parent: rootId, labels: ["governed"], blockedBy: [prerequisite.id],
    });
    state = await governed("reconcile", "operator");
    assert.ok(selectedBeads(state).includes(candidate.id), "newly created current children join the active run");

    await bd(["update", candidate.id, "--parent", outside.id]);
    state = await governed("reconcile", "operator");
    assert.ok(!selectedBeads(state).includes(candidate.id), "reparented work leaves current selection");
    await rejectsBdi([
      "coord", "governed", "prepare", "--run-dir", runDir, ...credentialArgs("reviewer"),
      "--bead", candidate.id,
    ]);

    await bd(["update", candidate.id, "--parent", rootId]);
    state = await governed("reconcile", "operator");
    assert.ok(selectedBeads(state).includes(candidate.id), "re-entered work is selected from current membership");
    await rejectsBdi([
      "coord", "governed", "prepare", "--run-dir", runDir, ...credentialArgs("reviewer"),
      "--bead", candidate.id,
    ]);

    const earlyRootPreparation = [
      "coord", "governed", "prepare", "--run-dir", runDir, ...credentialArgs("lead"),
      "--bead", rootId,
    ];
    await rejectsBdi(earlyRootPreparation);
    const earlyRoot = await issue(rootId);
    assert.equal(earlyRoot.status, "open", "a selected parent remains open while current children are unfinished");

    await governed("prepare", "reviewer", prerequisite.id);
    await governed("submit", "worker", prerequisite.id);
    const prerequisiteAfterSubmit = await issue(prerequisite.id);
    assert.notEqual(prerequisiteAfterSubmit.status, "closed", "submit records work without closing the bead");
    await governed("accept", "reviewer", prerequisite.id);
    await assertAccepted(prerequisite.id);

    await governed("prepare", "reviewer", candidate.id);
    const submitted = await governed("submit", "worker", candidate.id);
    assert.equal(submitted.selected.find(item => item.bead === candidate.id)?.stage, "waiting_for_acceptance");
    await rejectsBdi([
      "coord", "governed", "accept", "--run-dir", runDir, ...credentialArgs("worker"),
      "--bead", candidate.id,
    ]);
    await governed("reject", "reviewer", candidate.id);
    assert.ok(["open", "in_progress"].includes((await issue(candidate.id)).status),
      "review rejection preserves an open or active retry state");
    await governed("submit", "worker", candidate.id);
    await governed("accept", "reviewer", candidate.id);
    await assertAccepted(candidate.id);

    const transferable = await create("Nontransferable submitted child", {
      parent: rootId, labels: ["governed"],
    });
    state = await governed("reconcile", "operator");
    assert.ok(selectedBeads(state).includes(transferable.id));
    await governed("prepare", "reviewer", transferable.id);
    await governed("submit", "worker", transferable.id);
    await bd(["update", transferable.id, "--parent", outside.id]);
    await governed("reconcile", "operator");
    await rejectsBdi([
      "coord", "governed", "accept", "--run-dir", runDir, ...credentialArgs("reviewer"),
      "--bead", transferable.id,
    ]);
    await bd(["update", transferable.id, "--parent", rootId]);
    state = await governed("reconcile", "operator");
    assert.ok(selectedBeads(state).includes(transferable.id));
    await rejectsBdi([
      "coord", "governed", "accept", "--run-dir", runDir, ...credentialArgs("reviewer"),
      "--bead", transferable.id,
    ]);
    await bd(["update", transferable.id, "--parent", outside.id]);

    state = await governed("reconcile", "operator");
    assert.ok(!selectedBeads(state).includes(transferable.id));
    assert.ok(state.selected.some(item => item.bead === candidate.id && item.stage),
      "reconciliation reports a stage for each selected bead");
    await rejectsBdi([
      "coord", "governed", "prepare", "--run-dir", runDir, ...credentialArgs("reviewer"),
      "--bead", rootId,
    ]);

    const unverifiedChild = await create("Closed without acceptance", {
      parent: rootId, labels: ["governed"],
    });
    await bd(["close", unverifiedChild.id]);
    state = await governed("reconcile", "operator");
    assert.equal(state.selected.find(item => item.bead === unverifiedChild.id)?.stage,
      "closed_without_acceptance");
    await rejectsBdi(earlyRootPreparation, /unaccepted ownership descendants/);
    assert.equal((await issue(rootId)).status, "open",
      "an administrative child closure cannot authorize parent preparation");
    await bd(["update", unverifiedChild.id, "--parent", outside.id]);

    const reopenedDescendant = await create("Unfinished nested descendant", {
      parent: prerequisite.id, labels: ["governed"],
    });
    await rejectsBdi(earlyRootPreparation, /unaccepted ownership descendants/);
    assert.equal((await issue(rootId)).status, "open",
      "a historically accepted child cannot hide newly unfinished descendants");
    await bd(["update", reopenedDescendant.id, "--parent", outside.id]);

    await governed("prepare", "lead", rootId);
    await governed("submit", "worker", rootId);
    await rejectsBdi([
      "coord", "governed", "accept", "--run-dir", runDir, ...credentialArgs("reviewer"),
      "--bead", rootId,
    ]);
    const lateChild = await create("Child added during root review", {
      parent: rootId, labels: ["governed"],
    });
    state = await governed("reconcile", "operator");
    assert.ok(selectedBeads(state).includes(lateChild.id),
      "membership changes remain visible until root acceptance");
    await rejectsBdi([
      "coord", "governed", "accept", "--run-dir", runDir, ...credentialArgs("lead"),
      "--bead", rootId,
    ]);
    assert.notEqual((await issue(rootId)).status, "closed",
      "the root cannot close while a current ownership child remains open");
    await governed("prepare", "reviewer", lateChild.id);
    await governed("submit", "worker", lateChild.id);
    await governed("accept", "reviewer", lateChild.id);
    await governed("accept", "lead", rootId);
    await assertAccepted(lateChild.id);
    await assertAccepted(rootId);
    const finalSelection = await governed("reconcile", "operator");
    assert.equal(finalSelection.all_selected_accepted, true);
    for (const selected of finalSelection.selected)
      assert.equal((await issue(selected.bead)).status, "closed");
    assert.equal((await issue(activeProtected.id)).status, "in_progress",
      "external protected work remains under its prior authority after root acceptance");
    assert.equal((await issue(ambiguous.id)).status, "in_progress",
      "ambiguous work is not reclaimed without its matching stopped receipt");
    completed = true;
  });
