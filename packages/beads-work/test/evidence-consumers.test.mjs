import test from "node:test";
import assert from "node:assert/strict";
import { liveEvidenceProviders } from "../evidence-consumers.mjs";

const row = (id, status = "open", issue_type = "task", dependencies = []) =>
  ({ id, status, issue_type, dependencies });
const blocks = (issue_id, depends_on_id) =>
  ({ issue_id, depends_on_id, type: "blocks" });

test("returns sorted live providers shared by open consumers", () => {
  const rows = [
    row("z-consumer", "open", "task", [blocks("z-consumer", "shared")]),
    row("a-consumer", "in_progress", "task", [blocks("a-consumer", "shared")]),
    row("shared", "closed"),
  ];
  assert.deepEqual([...liveEvidenceProviders(rows)], ["shared"]);
});

test("last closed consumer releases its provider", () => {
  assert.deepEqual([...liveEvidenceProviders([
    row("consumer", "closed", "task", [blocks("consumer", "provider")]),
    row("provider"),
  ])], []);
});

test("deferred consumers retain providers and traverse closed intermediates", () => {
  assert.deepEqual([...liveEvidenceProviders([
    row("consumer", "deferred", "task", [blocks("consumer", "closed-middle")]),
    row("closed-middle", "closed", "task", [blocks("closed-middle", "live-source")]),
    row("live-source"),
  ])], ["closed-middle", "live-source"]);
});

test("gate edges and gate rows are excluded", () => {
  assert.deepEqual([...liveEvidenceProviders([
    row("consumer", "open", "task", [
      blocks("consumer", "gate"), blocks("consumer", "source"),
    ]),
    row("gate", "open", "gate", [blocks("gate", "hidden")]),
    row("source"),
    row("hidden"),
  ])], ["source"]);
});

test("rejects incomplete rows, duplicate IDs, malformed edges, and missing endpoints", () => {
  assert.throws(() => liveEvidenceProviders([{ id: "missing-status", issue_type: "task" }]));
  assert.throws(() => liveEvidenceProviders([row("same"), row("same")]), /Duplicate/);
  assert.throws(() => liveEvidenceProviders([row("consumer", "open", "task", [{}])]), /Malformed/);
  assert.throws(() => liveEvidenceProviders([
    row("consumer", "open", "task", [blocks("consumer", "absent")]),
  ]), /endpoint is missing/);
});
