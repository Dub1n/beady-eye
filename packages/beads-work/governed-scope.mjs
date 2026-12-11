// Optional coordinator precondition, not a policy grant. Retained work never
// transfers to a different ownership path while a guarded operation is running.
export async function assertGovernedScope(scope, current, { issue, children, requireChildren, accepted, fail }) {
  if (scope === undefined) return;
  const { path, parent, label } = scope ?? {};
  const id = value => typeof value === "string" && /^[a-zA-Z0-9.-]{1,128}$/.test(value);
  if (!Array.isArray(path) || path.length < 1 || path.length > 16 ||
      !path.every(id) || new Set(path).size !== path.length || path[0] !== current.id ||
      !(parent === null || id(parent)) || (path.length > 1 && parent !== path[1]) ||
      typeof label !== "string" || !/^[a-zA-Z0-9._-]{1,128}$/.test(label) ||
      !current.labels?.includes(label))
    return fail();
  const parentOf = bead => (bead.dependencies ?? [])
    .filter(edge => edge.dependency_type === "parent-child").map(edge => edge.id);
  const direct = parentOf(current);
  if (direct.length > 1 || (direct[0] ?? null) !== parent) return fail();
  for (let index = 1; index + 1 < path.length; index++) {
    const observed = parentOf(await issue(path[index]));
    if (observed.length !== 1 || observed[0] !== path[index + 1]) return fail();
  }
  if (requireChildren) {
    const seen = new Set(path);
    let descendants = 0;
    async function visit(owner, depth) {
      const rows = await children(owner);
      if (!Array.isArray(rows)) return false;
      for (const row of rows) {
        if (!id(row.id) || seen.has(row.id) || ++descendants > 64 || depth >= 16 ||
            typeof accepted !== "function") return false;
        seen.add(row.id);
        // Child summaries are not proof. Re-read the exact child before asking
        // the writer to verify its accepted evidence and current ownership.
        const child = await issue(row.id);
        if (!child || child.id !== row.id) return false;
        const parents = parentOf(child);
        if (child.status !== "closed" || parents.length !== 1 ||
            parents[0] !== owner || !(await accepted(child)) ||
            !(await visit(child.id, depth + 1))) return false;
      }
      return true;
    }
    if (!(await visit(current.id, path.length))) return fail();
  }
}
