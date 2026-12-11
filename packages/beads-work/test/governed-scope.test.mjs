import assert from "node:assert/strict";
import { test } from "node:test";
import { assertGovernedScope } from "../governed-scope.mjs";

const scope = { path: ["root"], parent: null, label: "governed" };

function fixture(overrides = {}) {
  const issues = new Map([
    ["root", { id: "root", status: "closed", labels: ["governed"], dependencies: [] }],
    ["child", {
      id: "child",
      status: "closed",
      labels: ["governed"],
      dependencies: [{ id: "root", dependency_type: "parent-child" }],
    }],
  ]);
  for (const [id, value] of Object.entries(overrides)) issues.set(id, value);
  const reads = [];
  const acceptedCalls = [];
  const input = {
    issue: async id => {
      reads.push(id);
      return issues.get(id);
    },
    children: async id => [...issues.values()]
      .filter(child => child.dependencies?.some(edge =>
        edge.dependency_type === "parent-child" && edge.id === id))
      .map(({ id: childId }) => ({ id: childId })),
    requireChildren: true,
    accepted: async child => {
      acceptedCalls.push(child.id);
      return true;
    },
    fail: () => { throw new Error("governed scope rejected"); },
  };
  return { issues, reads, acceptedCalls, input };
}

async function rejects(run) {
  await assert.rejects(run, /governed scope rejected/);
}

test("closed children require an acceptance callback", async () => {
  const state = fixture();
  delete state.input.accepted;
  await rejects(() => assertGovernedScope(scope, state.issues.get("root"), state.input));
});

test("closed child is accepted only when its callback accepts its full issue", async () => {
  const state = fixture();
  await assertGovernedScope(scope, state.issues.get("root"), state.input);
  assert.deepEqual(state.acceptedCalls, ["child"]);
});

test("a stale acceptance callback rejects a closed child", async () => {
  const state = fixture();
  state.input.accepted = async () => false;
  await rejects(() => assertGovernedScope(scope, state.issues.get("root"), state.input));
});

test("missing refreshed child metadata is rejected", async () => {
  const state = fixture();
  state.input.issue = async id => id === "child" ? undefined : state.issues.get(id);
  await rejects(() => assertGovernedScope(scope, state.issues.get("root"), state.input));
});

test("closed parent is rejected when a recursively owned grandchild reopened", async () => {
  const state = fixture({
    grandchild: {
      id: "grandchild",
      status: "open",
      dependencies: [{ id: "child", dependency_type: "parent-child" }],
    },
  });
  await rejects(() => assertGovernedScope(scope, state.issues.get("root"), state.input));
});

test("a grandchild appearing after the parent listing is still traversed", async () => {
  const state = fixture({
    grandchild: {
      id: "grandchild",
      status: "closed",
      dependencies: [{ id: "child", dependency_type: "parent-child" }],
    },
  });
  const originalChildren = state.input.children;
  state.input.children = async id => id === "child" ? [{ id: "grandchild" }] : originalChildren(id);
  await assertGovernedScope(scope, state.issues.get("root"), state.input);
  assert.deepEqual(state.acceptedCalls, ["child", "grandchild"]);
});

test("a child whose refreshed parent differs from the traversal is rejected", async () => {
  const state = fixture({
    child: {
      id: "child",
      status: "closed",
      dependencies: [{ id: "elsewhere", dependency_type: "parent-child" }],
    },
  });
  state.input.children = async id => id === "root" ? [{ id: "child" }] : [];
  await rejects(() => assertGovernedScope(scope, state.issues.get("root"), state.input));
});

test("duplicate child rows are rejected", async () => {
  const state = fixture();
  state.input.children = async id => id === "root" ? [{ id: "child" }, { id: "child" }] : [];
  await rejects(() => assertGovernedScope(scope, state.issues.get("root"), state.input));
});

test("a repeated descendant cycle is rejected", async () => {
  const state = fixture({
    grandchild: {
      id: "grandchild",
      status: "closed",
      dependencies: [{ id: "child", dependency_type: "parent-child" }],
    },
  });
  state.input.children = async id => id === "root" ? [{ id: "child" }]
    : id === "child" ? [{ id: "grandchild" }]
      : [{ id: "child" }];
  await rejects(() => assertGovernedScope(scope, state.issues.get("root"), state.input));
});

test("more than 64 descendants is rejected", async () => {
  const issues = { root: { id: "root", status: "closed", labels: ["governed"], dependencies: [] } };
  for (let index = 0; index < 65; index++) {
    const id = `sibling-${index}`;
    issues[id] = {
      id,
      status: "closed",
      dependencies: [{ id: "root", dependency_type: "parent-child" }],
    };
  }
  const state = fixture(issues);
  state.input.children = async id => Object.values(issues)
    .filter(child => child.dependencies.some(edge => edge.id === id))
    .map(({ id: childId }) => ({ id: childId }));
  await rejects(() => assertGovernedScope(scope, issues.root, state.input));
});

test("64 direct descendants remain within the ownership bound", async () => {
  const issues = { root: { id: "root", status: "closed", labels: ["governed"], dependencies: [] } };
  for (let index = 0; index < 64; index++) {
    const id = `sibling-${index}`;
    issues[id] = {
      id,
      status: "closed",
      dependencies: [{ id: "root", dependency_type: "parent-child" }],
    };
  }
  const state = fixture(issues);
  state.input.children = async id => Object.values(issues)
    .filter(child => child.dependencies.some(edge => edge.id === id))
    .map(({ id: childId }) => ({ id: childId }));
  await assertGovernedScope(scope, issues.root, state.input);
});

test("ownership with 17 nodes including the root is rejected", async () => {
  const issues = { root: { id: "root", status: "closed", labels: ["governed"], dependencies: [] } };
  for (let index = 0; index < 16; index++) {
    const id = `node-${index}`;
    const parent = index === 0 ? "root" : `node-${index - 1}`;
    issues[id] = {
      id,
      status: "closed",
      dependencies: [{ id: parent, dependency_type: "parent-child" }],
    };
  }
  const state = fixture(issues);
  state.input.children = async id => Object.values(issues)
    .filter(child => child.dependencies.some(edge => edge.id === id))
    .map(({ id: childId }) => ({ id: childId }));
  await rejects(() => assertGovernedScope(scope, issues.root, state.input));
});

test("ownership with 16 nodes including the root remains within the depth bound", async () => {
  const issues = { root: { id: "root", status: "closed", labels: ["governed"], dependencies: [] } };
  for (let index = 0; index < 15; index++) {
    const id = `node-${index}`;
    const parent = index === 0 ? "root" : `node-${index - 1}`;
    issues[id] = {
      id,
      status: "closed",
      dependencies: [{ id: parent, dependency_type: "parent-child" }],
    };
  }
  const state = fixture(issues);
  state.input.children = async id => Object.values(issues)
    .filter(child => child.dependencies.some(edge => edge.id === id))
    .map(({ id: childId }) => ({ id: childId }));
  await assertGovernedScope(scope, issues.root, state.input);
});

test("a refreshed issue with a different ID is rejected", async () => {
  const state = fixture();
  state.input.issue = async id => id === "child"
    ? { ...state.issues.get("child"), id: "different-child" }
    : state.issues.get(id);
  await rejects(() => assertGovernedScope(scope, state.issues.get("root"), state.input));
});

test("scope path, parent, and required label must agree with the current issue", async () => {
  const state = fixture();
  await assertGovernedScope(scope, state.issues.get("root"), state.input);
  await rejects(() => assertGovernedScope(
    { ...scope, path: ["other"] }, state.issues.get("root"), state.input,
  ));
  await rejects(() => assertGovernedScope(
    { ...scope, label: "missing" }, state.issues.get("root"), state.input,
  ));
});

test("requireChildren false does not list or traverse descendants", async () => {
  const state = fixture({
    child: {
      id: "child",
      status: "open",
      dependencies: [{ id: "root", dependency_type: "parent-child" }],
    },
  });
  state.input.requireChildren = false;
  state.input.children = async () => {
    assert.fail("children must not be listed when child requirements are disabled");
  };
  await assertGovernedScope(scope, state.issues.get("root"), state.input);
  assert.deepEqual(state.acceptedCalls, []);
  assert.deepEqual(state.reads, []);
});
