import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { readFileSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import guard from "../direct.mjs";

// Drive the production tool with the real extension context; no model, fake
// session manager, pane or tracker writer supplies the asserted identities.
export default async function (pi) {
  let work;
  const fixtureHost = new Proxy(pi, {
    get(target, key) {
      if (key === "registerTool") return tool => {
        target.registerTool(tool);
        if (tool.name === "beads_work") work = tool;
      };
      return Reflect.get(target, key);
    },
  });
  await guard(fixtureHost);
  pi.on("session_start", async (_event, ctx) => {
    assert.ok(work, "guarded work tool registered before fixture startup");
    const session = ctx.sessionManager.getSessionId();
    const invoke = async (operation, input) => (await work.execute(
      `fixture-${operation}`, { operation, input: JSON.stringify(input) },
      undefined, undefined, ctx,
    )).details;
    const commandJson = (command, args, env = process.env) => JSON.parse(execFileSync(command, args, {
      cwd: ctx.cwd, encoding: "utf8", timeout: 15_000, env,
    }));
    const { id } = await invoke("create", {
      title: "Calibrate the grove rain gauge",
      objective: "Check the invented calibration command.",
      paths: [],
    });
    const viewerBead = env => {
      const snapshot = commandJson(process.env.BDI_NATIVE_FIXTURE_BDI, [
        "--config", process.env.BDI_NATIVE_FIXTURE_CONFIG, "--json", "--all",
      ], env);
      return snapshot.trees.flatMap(tree => tree.nodes)
        .find(node => node.project === "grove" && node.id === id);
    };
    const read = (phase, status) => {
      const [issue] = commandJson("bd", ["show", id, "--json"]);
      const bead = viewerBead();
      assert.equal(issue.status, status, `${phase}: tracker status`);
      assert.ok(bead, `${phase}: bdi lost ${id}`);
      assert.equal(bead.status, status, `${phase}: viewer status`);
      assert.equal(bead.agent, null, `${phase}: a headless session has no pane`);
      return { issue, bead };
    };

    const created = read("created", "open");
    assert.ok(!created.issue.assignee, "new bead is unassigned");
    assert.equal(created.bead.assigned, false);
    assert.equal(created.bead.activity, undefined, "new bead has no activity");

    const { attempt } = await invoke("prepare", { id, mode: "direct" });
    const denied = viewerBead({ ...process.env, PATH: process.env.BDI_NATIVE_FIXTURE_BLOCKED_PATH });
    assert.equal(denied?.assigned, false, "an unavailable interpreter fails closed");
    assert.match(denied.activity.evidence.join("\n"), /evaluator exited unsuccessfully \(exit status: 126\)/);
    const readOwned = phase => {
      const current = read(phase, "in_progress");
      assert.equal(current.issue.assignee, `omo:${attempt}`, phase);
      assert.equal(current.bead.activity?.attempt_id, attempt, phase);
      assert.equal(current.bead.activity?.coordinator, session, phase);
      assert.equal(current.bead.activity?.worker_type, "direct", phase);
      assert.equal(current.bead.activity?.child_session, null, phase);
      assert.equal(current.bead.assigned, true, phase);
      assert.ok(current.bead.activity.evidence.includes("Work policy: delegation (project)"), phase);
      return current;
    };
    assert.equal(readOwned("prepared").bead.activity.acceptance_ready, false);
    await assert.rejects(invoke("accept", { id, attempt }), /passing check/);

    const checked = await invoke("check", {
      id, attempt, kind: "functional", command: "/bin/true", args: [],
    });
    assert.deepEqual(checked.reviewReady, { attemptId: attempt, ready: true });
    const handoff = readOwned("checked");
    assert.equal(handoff.issue.metadata.qrclipWork.checked.passed, true);
    assert.equal(handoff.bead.activity.state, "AwaitingAcceptance");
    assert.equal(handoff.bead.activity.acceptance_ready, true);

    const failed = await invoke("check", {
      id, attempt, kind: "functional", command: "/bin/false", args: [],
    });
    assert.equal(failed.passed, false);
    assert.equal(readOwned("failed recheck").bead.activity.acceptance_ready, false);
    await invoke("check", {
      id, attempt, kind: "functional", command: "/bin/true", args: [],
    });

    await invoke("accept", { id, attempt });
    const accepted = read("accepted", "closed");
    assert.equal(accepted.issue.metadata.qrclipWork.accepted.passed, true);
    assert.equal(accepted.bead.assigned, false);
    assert.equal(accepted.bead.activity.acceptance_ready, false);
    assert.notEqual(accepted.bead.active, true, "closed work is not still executing");
    const archived = readFileSync(process.env.BDI_BEADS_LIFECYCLE_ARCHIVE, "utf8")
      .trimEnd().split("\n").map(JSON.parse).filter(row => row.beadId === id);
    const writerClose = archived.find(row => row.operation === "update" && row.status === "closed");
    const viewerClose = archived.find(row => row.kind === "viewer-observation" && row.status === "closed");
    assert.equal(writerClose?.actor, session);
    assert.equal(viewerClose?.attemptId, attempt);
    assert.equal(Date.parse(writerClose.trackerUpdatedAt), Date.parse(viewerClose.trackerUpdatedAt));
    assert.ok(archived.some(row => row.kind === "viewer-observation" && row.displayReady));
    const replay = commandJson("node", [
      fileURLToPath(new URL("../../../tools/audit-replay.mjs", import.meta.url)),
      process.env.BDI_BEADS_LIFECYCLE_ARCHIVE,
    ]);
    assert.ok(replay.matches.some(row => row.beadId === id &&
      Date.parse(row.trackerUpdatedAt) === Date.parse(writerClose.trackerUpdatedAt) &&
      row.comparedFields.includes("status") && row.comparedFields.includes("attemptId")),
    `independent reader pairs the emitted closure records: ${JSON.stringify({
      writerClose, viewerClose,
      matches: replay.matches.filter(row => row.beadId === id),
      mismatches: replay.mismatches.filter(row => row.beadId === id),
      unpaired: replay.unpaired.filter(row => row.beadId === id).slice(-8),
    })}`);
    writeFileSync(process.env.BDI_NATIVE_FIXTURE_OUTPUT, JSON.stringify("direct lifecycle passed"));
  });
}
