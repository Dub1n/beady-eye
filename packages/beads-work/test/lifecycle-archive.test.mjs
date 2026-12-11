import assert from "node:assert/strict";
import { chmod, copyFile, link, mkdir, mkdtemp, readFile, realpath, rm, stat, symlink, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import path from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { createWorkTracker } from "../agent-work.mjs";

const variable = "BDI_BEADS_LIFECYCLE_ARCHIVE";
const actor = "session-harbor";
const beadId = "hbr-archive.12";
const parentId = "hbr-archive";
const taskId = "st_harbor";
const childSession = "session-harbor-worker";
const createInput = { title: "Invented private title", objective: "Invented private objective",
  acceptance: "Invented private criteria", parent: parentId };

async function fixture(t) {
  const dir = await realpath(await mkdtemp(path.join(tmpdir(), "beads-lifecycle-")));
  t.after(() => rm(dir, { recursive: true, force: true }));
  const project = path.join(dir, "checkout");
  const alias = path.join(dir, "checkout-alias");
  const file = path.join(dir, "lifecycle.jsonl");
  const binary = path.join(dir, "fake-bd");
  const state = path.join(dir, "state.json");
  await mkdir(project);
  await symlink(project, alias);
  await copyFile(fileURLToPath(new URL("./agent-work-test-bd.mjs", import.meta.url)), `${binary}.mjs`);
  await chmod(`${binary}.mjs`, 0o700);
  await writeFile(`${binary}.mjs.json`, JSON.stringify({ mode: "disposable-store", state, createId: beadId }));
  await writeFile(state, JSON.stringify({ [parentId]: { id: parentId, status: "open" } }));
  const previous = process.env[variable];
  t.after(() => {
    if (previous === undefined) delete process.env[variable];
    else process.env[variable] = previous;
  });
  return { dir, project, file, tracker(archivePath, options = {}) {
    if (archivePath === undefined) delete process.env[variable];
    else process.env[variable] = archivePath;
    return createWorkTracker({ cwd: alias, actor, binary: `${binary}.mjs`, ...options });
  } };
}

test("trusted configuration reaches child writers without a process environment setting", async t => {
  const { file, tracker } = await fixture(t);
  const child = tracker(undefined, { lifecycleArchivePath: file, actor: childSession });
  assert.equal(child.limits().lifecycleArchiveConfigured, true);
  await child.create(createInput);
  assert.equal(JSON.parse(await readFile(file, "utf8")).actor, childSession);
});

test("writer appends only successful status transitions with canonical, allowlisted attribution", async t => {
  const { file, project, tracker } = await fixture(t);
  const writer = tracker(file);
  await assert.rejects(stat(file), { code: "ENOENT" });

  await writer.create(createInput);
  const first = await readFile(file, "utf8");
  await writer.edit(beadId, { labels: ["harbor"] });
  const { attempt } = await writer.prepare(beadId, { mode: "delegate" });
  await assert.rejects(writer.dispatched(beadId, attempt, { taskId, childSession }), { code: "state" });
  await writer.beginDispatch(beadId, attempt);
  await writer.dispatched(beadId, attempt, { taskId, childSession });
  await assert.rejects(writer.create(createInput));

  const contents = await readFile(file, "utf8");
  assert.ok(contents.startsWith(first));
  assert.match(contents, /\n$/);
  assert.equal((await stat(file)).mode & 0o777, 0o600);
  const rows = contents.trimEnd().split("\n").map(line => JSON.parse(line));
  const base = { version: 1, project, beadId, actor, parentId };
  const expected = (operation, status, extra) => ({ ...base, operation, status, ...extra });
  assert.equal(new Set(rows.map(row => row.trackerRevisionId)).size, rows.length);
  assert.deepEqual(rows.map(({ at, coordinator, assignee, attemptMode, trackerRevisionId, ...row }) => {
    assert.equal(new Date(at).toISOString(), at);
    assert.match(trackerRevisionId, /^[a-f0-9-]{36}$/);
    if (row.attemptId) {
      assert.equal(coordinator, actor);
      assert.equal(attemptMode, "delegate");
      assert.match(assignee, /^omo:/);
    }
    return row;
  }), [
    expected("create", "open"),
    expected("update", "blocked"),
    expected("update", "hooked", { attemptId: attempt }),
    expected("update", "blocked", { attemptId: attempt }),
    expected("update", "in_progress", { attemptId: attempt }),
    expected("update", "blocked", { attemptId: attempt }),
    expected("update", "in_progress", { attemptId: attempt, taskId, childSession, dispatchOutcome: "returned" }),
  ]);
});

test("failed receipt never writes a same-status update to the archive", async t => {
  const { file, tracker } = await fixture(t);
  const writer = tracker(file);
  await writer.create(createInput);
  const { attempt } = await writer.prepare(beadId, { mode: "delegate" });
  await writer.beginDispatch(beadId, attempt);
  const previous = await readFile(file, "utf8");

  await writer.dispatched(beadId, attempt, { error: "Invented refusal" });

  const appended = (await readFile(file, "utf8")).slice(previous.length);
  assert.equal(appended.split("\n").length, 2);
  assert.equal(JSON.parse(appended).status, "blocked");
  assert.equal((await writer.issue(beadId)).metadata.qrclipDispatch.error, "Invented refusal");
});

test("archive opt-out, relative paths, symlinks, hardlinks and public targets do not change writer success", async t => {
  for (const kind of ["unset", "relative", "symlink", "parent-symlink", "hardlink", "public"]) {
    await t.test(kind, async sub => {
      const { dir, project, file, tracker } = await fixture(sub);
      const target = path.join(dir, "existing.jsonl");
      const existing = "existing bytes\n";
      await writeFile(target, existing, { mode: 0o600 });
      let configured = file;
      if (kind === "unset") configured = undefined;
      if (kind === "relative") configured = path.relative(process.cwd(), file);
      if (kind === "symlink") await symlink(target, file);
      if (kind === "parent-symlink") {
        await symlink(project, file);
        configured = path.join(file, "lifecycle.jsonl");
      }
      if (kind === "hardlink") await link(target, file);
      if (kind === "public") {
        configured = target;
        await chmod(target, 0o644);
      }

      assert.equal((await tracker(configured).create(createInput)).id, beadId);

      assert.equal(await readFile(target, "utf8"), existing);
      if (["unset", "relative", "parent-symlink"].includes(kind))
        await assert.rejects(stat(configured ?? file), { code: "ENOENT" });
    });
  }
});
