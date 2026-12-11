import assert from "node:assert/strict";
import test from "node:test";
import { execute, host, launch, registerAdapter, sandbox, task } from "./host.mjs";

test("direct launch pins the policy and workspace without replacing guard hooks", async t => {
  const fixture = await sandbox(t);
  const project = await fixture.project("grove");
  const other = await fixture.project("orchard");
  await fixture.policy([{ root: project.cwd, level: "delegation" },
    { root: other.cwd, level: "delegation" }]);
  const h = host();
  const startupErrors = [];
  registerAdapter(h.pi).requireProject(project.cwd, error => startupErrors.push(error.message));
  const ctx = h.ctx(project.cwd);
  await launch(h, ctx);
  assert.deepEqual(startupErrors, []);
  assert.deepEqual(h.tools.map(tool => tool.name), ["beads_work"]);
  await execute(h, ctx, "limits");
  assert.match((await h.emit(task({ prompt: "No marker" }), ctx)).reason, /prepared work marker/);
  const calls = await project.calls();
  assert.ok(calls.length > 0, "startup verifies the embedded route");
  assert.ok(calls.every(args => args.includes("--readonly") && args.includes("context")),
    "startup uses only the read-only embedded route probe");

  await launch(h, h.ctx(other.cwd));
  assert.match(startupErrors.pop(), /outside the approved workspace/);
  await fixture.policy([{ root: project.cwd, level: "management" }]);
  await launch(h, ctx);
  assert.equal(startupErrors.length, 1);
  assert.equal((await h.emit(task({ prompt: "No marker" }), ctx)).block, true);
  assert.deepEqual(await other.calls(), []);
});
