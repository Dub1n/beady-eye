const closed = status => status === "closed" || status === "tombstone";

export function liveEvidenceProviders(rows) {
  if (!Array.isArray(rows)) throw new TypeError("Beads inventory must be an array.");

  const byId = new Map();
  for (const row of rows) {
    if (!row || typeof row !== "object" || Array.isArray(row) ||
        typeof row.id !== "string" || !row.id.trim() ||
        typeof row.status !== "string" || !row.status.trim() ||
        typeof row.issue_type !== "string" || !row.issue_type.trim()) {
      throw new TypeError("Beads inventory rows require id, status, and issue_type.");
    }
    if (byId.has(row.id)) throw new TypeError(`Duplicate Beads issue ID: ${row.id}`);
    const dependencies = row.dependencies ?? [];
    if (!Array.isArray(dependencies)) {
      throw new TypeError(`Dependencies for ${row.id} must be an array.`);
    }
    byId.set(row.id, { ...row, dependencies });
  }

  const edges = row => row.dependencies.map(dependency => {
    if (!dependency || typeof dependency !== "object" || Array.isArray(dependency)) {
      throw new TypeError(`Malformed dependency on ${row.id}.`);
    }
    // `bd list --json` uses issue_id/depends_on_id; `bd show` uses id.
    const consumer = dependency.issue_id ?? row.id;
    const provider = dependency.depends_on_id ?? dependency.id;
    const type = dependency.type ?? dependency.dependency_type;
    if (consumer !== row.id || typeof provider !== "string" || !provider.trim() ||
        typeof type !== "string" || !type.trim()) {
      throw new TypeError(`Malformed dependency on ${row.id}.`);
    }
    return { provider, type };
  });

  const liveProviders = new Set();
  const visited = new Set();
  const visit = id => {
    if (visited.has(id)) return;
    visited.add(id);
    const row = byId.get(id);
    if (!row) throw new Error(`Beads dependency endpoint is missing: ${id}`);
    if (row.issue_type === "gate" || row.issue_type === "tombstone") return;
    liveProviders.add(row.id);

    for (const edge of edges(row)) {
      if (edge.type !== "blocks") continue;
      const provider = byId.get(edge.provider);
      if (!provider) throw new Error(`Beads dependency endpoint is missing: ${edge.provider}`);
      if (provider.issue_type === "gate" || provider.issue_type === "tombstone") continue;
      visit(provider.id);
    }
  };

  for (const row of byId.values()) {
    // Validate edge encoding even on rows outside the reachable graph.
    const parsed = edges(row);
    if (!closed(row.status) && row.issue_type !== "gate" && row.issue_type !== "tombstone") {
      for (const edge of parsed) {
        if (edge.type === "blocks") visit(edge.provider);
      }
    }
  }

  return new Set([...liveProviders].sort());
}
