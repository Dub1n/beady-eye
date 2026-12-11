import assert from "node:assert/strict";
import { mkdtemp, rm, writeFile } from "node:fs/promises";
import os from "node:os";
import path from "node:path";
import { spawnSync } from "node:child_process";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

const cli = fileURLToPath(new URL("./audit-replay.mjs", import.meta.url));
const project = "/invented/projects/harbor";
const revision = "2026-06-15T12:30:00.123Z";
const observedAt = "2026-06-15T12:31:00.000Z";

function archive(beadId, fields = {}) {
  return {
    version: 1, project, beadId, status: "in_progress", operation: "update",
    trackerUpdatedAt: revision, at: observedAt, ...fields,
  };
}

function viewer(beadId, fields = {}) {
  return {
    version: 1, kind: "viewer-observation", project, beadId, status: "in_progress",
    trackerUpdatedAt: revision, at: observedAt, ...fields,
  };
}

async function runReplay(t, rows) {
  const directory = await mkdtemp(path.join(os.tmpdir(), "invented-audit-replay-"));
  t.after(() => rm(directory, { recursive: true, force: true }));
  const input = path.join(directory, "mixed.jsonl");
  await writeFile(input, `${rows.join("\n")}\n`);
  const result = spawnSync(process.execPath, [cli, input], { encoding: "utf8" });
  assert.equal(result.status, 0, result.stderr);
  return JSON.parse(result.stdout);
}

test("CLI distinguishes matching shared claims from mismatches at a unique revision", async t => {
  const report = await runReplay(t, [
    JSON.stringify(archive("hbr-a.1", {
      assignee: "omo:worker-a", coordinator: "session-a", taskId: "st_invented",
    })),
    JSON.stringify(viewer("hbr-a.1", {
      assignee: "omo:worker-a", coordinator: "session-a", taskId: null,
      trackerUpdatedAt: "2026-06-15T14:30:00.123000+02:00", displayReady: true,
      execution: "idle", presence: "present", marker: "invented-marker",
    })),
    JSON.stringify(archive("hbr-b.2", { assignee: "omo:worker-b" })),
    JSON.stringify(viewer("hbr-b.2", { assignee: "omo:worker-other", execution: "running" })),
    JSON.stringify(archive("hbr-c.3", { trackerUpdatedAt: "2026-06-15T12:30:00.1231Z" })),
    JSON.stringify(viewer("hbr-c.3", { trackerUpdatedAt: "2026-06-15T12:30:00.1239Z" })),
  ]);

  assert.deepEqual(report.matches.map(row => row.beadId), ["hbr-a.1"]);
  assert.deepEqual(report.matches[0].unavailableFields, ["taskId"]);
  assert.equal(report.matches[0].writerLine, 1);
  assert.equal(report.matches[0].viewerLine, 2);
  assert.equal(report.matches[0].trackerUpdatedAt, revision);
  assert.equal(report.matches[0].viewerTrackerUpdatedAt, "2026-06-15T14:30:00.123000+02:00");
  assert.deepEqual(report.mismatches.map(row => ({
    beadId: row.beadId, differences: row.differences,
  })), [{
    beadId: "hbr-b.2",
    differences: [{ field: "assignee", writer: "omo:worker-b", viewer: "omo:worker-other" }],
  }]);
  assert.equal(report.matches[0].writerOperation, "update");
  assert.deepEqual(report.coverageGaps.filter(row => row.reason === "no-writer-projection")
    .map(row => row.fields), [["displayReady", "execution", "presence", "marker"], ["execution"]]);
  assert.deepEqual(report.coverageGaps.filter(row => row.reason === "shared-fields-unavailable")
    .map(row => row.fields), [["taskId"]]);
  assert.deepEqual(report.unpaired.filter(row => row.beadId === "hbr-c.3")
    .map(row => row.source), ["writer", "viewer"]);
});

test("CLI leaves ambiguous, missing-revision, and malformed evidence as gaps", async t => {
  const report = await runReplay(t, [
    JSON.stringify(archive("hbr-a.1")),
    JSON.stringify(archive("hbr-a.1", { operation: "close" })),
    JSON.stringify(archive("hbr-b.2", { trackerUpdatedAt: undefined })),
    JSON.stringify(viewer("hbr-a.1", { execution: "running" })),
    JSON.stringify(viewer("hbr-b.2", { trackerUpdatedAt: null })),
    "{invalid json",
  ]);

  assert.deepEqual(report.matches, []);
  assert.deepEqual(report.mismatches, []);
  assert.deepEqual(report.unpaired.map(row => row.reason), [
    "ambiguous-writer-revision", "ambiguous-writer-revision", "missing-tracker-revision",
    "ambiguous-writer-revision", "missing-tracker-revision",
  ]);
  assert.deepEqual(report.coverageGaps.filter(row => row.reason === "invalid-json")
    .map(row => row.source), ["unknown"]);
  assert.deepEqual(report.coverageGaps.filter(row => row.reason === "no-writer-projection")
    .map(row => row.fields), [["execution"]]);
});

test("CLI reports writer and viewer rows without a counterpart separately", async t => {
  const report = await runReplay(t, [
    JSON.stringify(archive("hbr-a.1")),
    JSON.stringify(viewer("hbr-b.2")),
  ]);

  assert.deepEqual(report.unpaired.map(({ source, reason }) => [source, reason]), [
    ["writer", "writer-without-viewer"], ["viewer", "viewer-without-writer"],
  ]);
});

test("CLI treats outdated activity attribution as historical coverage", async t => {
  const report = await runReplay(t, [
    JSON.stringify(archive("hbr-a.1", {
      attemptId: "attempt-current", coordinator: "session-current", childSession: "child-current",
    })),
    JSON.stringify(viewer("hbr-a.1", {
      attemptId: "attempt-old", coordinator: "session-old", childSession: "child-old",
      outdated: true, execution: "unknown",
    })),
  ]);

  assert.equal(report.matches.length, 1);
  assert.deepEqual(report.matches[0].comparedFields, ["status"]);
  assert.deepEqual(report.matches[0].historicalFields, ["attemptId", "coordinator", "childSession"]);
  assert.deepEqual(report.mismatches, []);
  assert.deepEqual(report.coverageGaps.filter(row => row.reason === "historical-non-tracker-claims")
    .map(row => row.fields), [["attemptId", "coordinator", "childSession"]]);
});
