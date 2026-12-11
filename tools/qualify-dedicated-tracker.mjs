#!/usr/bin/env node
// Explicit operator qualification; no runtime or user configuration changes.
import { readFile, realpath } from "node:fs/promises";
import { isAbsolute } from "node:path";
import { createWorkTracker } from "../packages/beads-work/agent-work.mjs";
import { evaluateWorkPolicy, requireWorkCapability, assertWorkBinding } from "../packages/beads-work/policy.mjs";
import { scheduleDedicatedProcess, reconcileDedicatedProcess, scheduleSourceValidation } from "../adapters/omo-work/dedicated-process.mjs";

try {
  const [operation, file, ...extra] = process.argv.slice(2);
  if (!["schedule", "reconcile", "source"].includes(operation) || !file || !isAbsolute(file) || extra.length)
    throw new Error("Use schedule|reconcile|source ABSOLUTE_CONTRACT.");
  const contract = JSON.parse(await readFile(file, "utf8"));
  const project = await realpath(contract.project);
  if (operation === "source") {
    const state = await scheduleSourceValidation(contract, process.env.PI_SESSION_ID);
    console.log(JSON.stringify(state));
    process.exitCode = state.review.verified ? 0 : 2;
  } else {
    const policyPath = process.env.BDI_WORK_POLICY;
    if (!policyPath || !isAbsolute(policyPath)) throw new Error("An explicit private policy is required.");
    const actor = process.env.PI_SESSION_ID;
    const decision = await evaluateWorkPolicy({ cwd: project, policyPath, binary: "bd" });
    for (const capability of ["begin", "receipt", "prepare"])
      requireWorkCapability(decision, capability, { mode: "delegate" });
    const tracker = createWorkTracker({ cwd: project, actor, env: decision.binding.env,
      beforeCall: () => assertWorkBinding(decision.binding) });
    const state = operation === "schedule" ? await scheduleDedicatedProcess(tracker, contract, actor) :
      await reconcileDedicatedProcess(tracker, project, actor, contract.run);
    console.log(JSON.stringify({ state: state.state, id: state.id, attempt: state.attempt,
      runId: state.runId, proof: state.proof }));
  }
} catch (error) {
  console.error(JSON.stringify({ code: error.code || "failed", error: error.message }));
  process.exitCode = 1;
}
