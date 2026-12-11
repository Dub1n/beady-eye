import { createHash } from "node:crypto";
import { constants } from "node:fs";
import { lstat, open, realpath } from "node:fs/promises";
import path from "node:path";

const sha = bytes => createHash("sha256").update(bytes).digest("hex");
const fail = () => { throw new Error("incomplete-seal-closure"); };
const reference = receipt => ({ path: receipt?.path, sha256: receipt?.sha256 });
const identity = stat => ({ device: String(stat.dev), inode: String(stat.ino),
  uid: String(stat.uid), gid: String(stat.gid), mode: String(stat.mode),
  links: String(stat.nlink), size: String(stat.size),
  mtimeNs: String(stat.mtimeNs), ctimeNs: String(stat.ctimeNs) });

// This is a projection of the writer's reads, not an execution or seal authority.
// Only the supplied production resolvers select prerequisites and generations.
export async function projectOrdinarySealInputs({ root, id, attempt, options, readBinding,
  issue, prerequisites, verifyArtifactArchives, fingerprint }) {
  const unavailable = reason => ({ version: 1, status: "unavailable", reason,
    sealReady: false, proofValidation: { status: "unavailable" },
    runnerInputs: { status: "unavailable", reason: "no-authoritative-runner-manifest" } });
  const proposal = options.type === "pre-prepare-proposal";
  if (proposal ? Object.keys(options).length !== 1 || attempt !== undefined
    : Object.keys(options).length || typeof attempt !== "string" || !/^[a-f0-9-]{36}$/.test(attempt))
    return unavailable("exact-attempt-or-explicit-proposal-required");
  if (readBinding?.project !== root || !readBinding.beadsDir || !readBinding.databasePath || !readBinding.identities)
    return unavailable("admitted-store-binding-required");
  try {
    if (await realpath(root) !== root) fail();
    const value = await issue(id);
    const work = value.metadata?.qrclipWork;
    if (value.id !== id || value.issue_type === "gate" || work?.version !== 1 ||
        !Array.isArray(work.paths) || work.fixture || work.refresh || work.accepted)
      return unavailable("unsupported-ordinary-work");
    if (proposal) {
      if (!["task", "epic"].includes(value.issue_type) || value.status !== "open" || value.assignee ||
          Object.hasOwn(work, "attempt") || work.checked || work.revalidations || work.cancelled ||
          value.metadata?.qrclipDispatch || value.metadata?.qrclipAdmission)
        return unavailable("unsupported-or-ineligible-proposal");
    } else if (work.attempt?.id !== attempt || value.assignee !== `omo:${attempt}` ||
        value.status !== "in_progress" || work.attempt.governedScope ||
        value.metadata?.qrclipDispatch?.outcome === "dedicated-process-exited")
      return unavailable("unsupported-or-inactive-attempt");
    const objects = new Map();
    const reads = new Map();
    const generations = [];
    const archives = [];
    const canonical = file => {
      if (typeof file !== "string" || !file || file.length > 512 || file.includes("\0") ||
          path.isAbsolute(file) || path.relative(root, path.resolve(root, file)) !== file ||
          file === ".." || file.startsWith(".." + path.sep)) fail();
      return path.join(root, file);
    };
    const add = (file, digest, role, authority) => {
      canonical(file);
      if (typeof digest !== "string" || !/^[a-f0-9]{64}$/.test(digest)) fail();
      let entry = objects.get(file);
      if (entry && entry.sha256 !== digest) fail();
      if (!entry) {
        entry = { path: file, canonicalPath: canonical(file), sha256: digest, roles: [], authorities: [],
          runnerDestination: null };
        objects.set(file, entry);
      }
      if (!entry.roles.includes(role)) entry.roles.push(role);
      if (!entry.authorities.some(item => JSON.stringify(item) === JSON.stringify(authority)))
        entry.authorities.push(authority);
      if (objects.size > 256) fail();
    };
    const receipt = (item, role, authority) => {
      if (!item) fail();
      add(item.path, item.sha256, role, authority);
    };
    const retained = (proof, authority) => {
      for (const item of [...(proof.retainedEvidence || []), ...(proof.inheritedRetainedEvidence || [])]) {
        add(item.path, item.sha256, "proof-validation", authority);
        add(item.path, item.sha256, "protected-evidence", authority);
      }
    };
    const snapshot = item => {
      return { id: item.id, status: item.status, assignee: item.assignee ?? null,
        issueType: item.issue_type,
        blocks: (item.dependencies || []).filter(d => d.dependency_type === "blocks").map(d => d.id),
        // Bind the complete observed revision without disclosing its private fields.
        revisionSha256: sha(JSON.stringify(item)) };
    };
    reads.set(id, snapshot(value));
    const leafPaths = async paths => {
      if (!Array.isArray(paths)) fail();
      for (const file of paths) {
        const full = canonical(file);
        const stat = await lstat(full);
        if (!stat.isFile() || stat.nlink !== 1 || stat.size > 32 * 1024 * 1024 || await realpath(full) !== full) fail();
      }
    };
    // A directory is not permission to discover more files for this projection.
    await leafPaths(work.paths);
    const parents = [];
    const upstream = await prerequisites(value, { readOnly: true,
      onWork: async parent => {
        const observed = snapshot(parent);
        if (reads.has(parent.id) && JSON.stringify(reads.get(parent.id)) !== JSON.stringify(observed)) fail();
        reads.set(parent.id, observed);
        parents.push(parent);
      },
      onGeneration: async (parentId, generation, previous) => {
        await leafPaths([generation.receipt.path, previous.receipt.path,
          ...[...(previous.retainedEvidence || []), ...(previous.inheritedRetainedEvidence || [])].map(item => item.path)]);
        const authority = { id: parentId, kind: "generation", receipt: reference(generation.receipt) };
        receipt(generation.receipt, "proof-validation", authority);
        receipt(generation.receipt, "protected-evidence", authority);
        receipt(previous.receipt, "proof-validation", authority);
        receipt(previous.receipt, "protected-evidence", authority);
        retained(previous, authority);
        generations.push({ id: parentId, receipt: reference(generation.receipt),
          originalReceipt: reference(generation.originalReceipt), previousReceipt: reference(generation.previousReceipt) });
      },
      onProof: async (parentId, proof) => {
        await leafPaths([...proof.paths, proof.receipt.path,
          ...[...(proof.retainedEvidence || []), ...(proof.inheritedRetainedEvidence || [])].map(item => item.path)]);
        const authority = { id: parentId, kind: "effective-proof", receipt: reference(proof.receipt),
          proofSha256: sha(JSON.stringify(proof)) };
        receipt(proof.receipt, "proof-validation", authority);
        receipt(proof.receipt, "protected-evidence", authority);
        for (const [file, digest] of Object.entries(proof.sources || {})) {
          add(file, digest, "proof-validation", authority);
          add(file, digest, "protected-evidence", authority);
        }
        retained(proof, authority);
        for (const [file, artifact] of Object.entries(proof.firstCase?.artifacts || {}))
          add(file, typeof artifact === "string" ? artifact : artifact?.sha256, "protected-evidence", authority);
      },
    });
    const protectedPaths = [...upstream.protectedArtifacts];
    for (const item of [value, ...parents.filter(parent => parent.issue_type !== "gate")]) {
      const data = item.metadata.qrclipWork;
      protectedPaths.push(...await verifyArtifactArchives(data));
      for (const archive of data.artifactArchives || []) {
        const authority = { id: item.id, kind: "artifact-archive", receipt: reference(archive.receipt) };
        receipt(archive.receipt, "proof-validation", authority);
        archives.push({ id: item.id, receipt: reference(archive.receipt),
          artifacts: Object.entries(archive.artifacts).map(([original, saved]) => ({ original, saved: reference(saved) })) });
        for (const [original, saved] of Object.entries(archive.artifacts)) {
          for (const file of [original, saved.path]) {
            add(file, saved.sha256, "proof-validation", authority);
            add(file, saved.sha256, "protected-evidence", authority);
          }
        }
      }
    }
    for (const file of protectedPaths) if (!objects.has(file)) fail();
    const sourcePaths = [...new Set([...upstream.paths, ...work.paths])].sort();
    await leafPaths(sourcePaths);
    const sources = await fingerprint(sourcePaths);
    for (const [file, digest] of Object.entries(sources))
      add(file, digest, "runner-input-candidate", { id, kind: "current-check-source-observation" });
    const aliases = new Set();
    for (const entry of objects.values()) {
      const full = entry.canonicalPath;
      if (await realpath(full) !== full) fail();
      const file = await open(full, constants.O_RDONLY | constants.O_NOFOLLOW | constants.O_NONBLOCK);
      try {
        const stat = await file.stat({ bigint: true });
        if (await realpath(`/proc/self/fd/${file.fd}`) !== full) fail();
        if (!stat.isFile() || stat.nlink !== 1n || stat.size > 32n * 1024n * 1024n) fail();
        const alias = `${stat.dev}:${stat.ino}`;
        if (aliases.has(alias)) fail();
        aliases.add(alias);
        const digest = createHash("sha256");
        const buffer = Buffer.alloc(64 * 1024);
        let count = 0;
        for (;;) {
          const { bytesRead } = await file.read(buffer, 0, Math.min(buffer.length, Number(stat.size) - count + 1), count);
          if (!bytesRead) break;
          count += bytesRead;
          if (count > Number(stat.size)) fail();
          digest.update(buffer.subarray(0, bytesRead));
        }
        if (count !== Number(stat.size)) fail();
        if (digest.digest("hex") !== entry.sha256) fail();
        entry.identity = identity(stat);
        if (JSON.stringify(identity(await lstat(full, { bigint: true }))) !== JSON.stringify(entry.identity)) fail();
        entry.ancestry = [];
        for (let directory = path.dirname(full);; directory = path.dirname(directory)) {
          const info = await lstat(directory, { bigint: true });
          if (!info.isDirectory() || info.isSymbolicLink()) fail();
          entry.ancestry.push({ path: directory, ...identity(info) });
          if (directory === path.dirname(directory)) break;
        }
      } finally { await file.close(); }
    }
    for (const [key, observed] of reads) {
      if (JSON.stringify(snapshot(await issue(key))) !== JSON.stringify(observed)) fail();
    }
    for (const entry of objects.values()) {
      if (JSON.stringify(identity(await lstat(entry.canonicalPath, { bigint: true }))) !== JSON.stringify(entry.identity)) fail();
      for (const ancestor of entry.ancestry)
        if (JSON.stringify(identity(await lstat(ancestor.path, { bigint: true }))) !==
            JSON.stringify(Object.fromEntries(Object.entries(ancestor).filter(([key]) => key !== "path")))) fail();
    }
    const result = { version: 1, status: "available", sealReady: false,
      observedAt: new Date().toISOString(), project: root,
      binding: { type: proposal ? "pre-prepare-proposal" : "active-attempt", id,
        ...(proposal ? {} : { attempt }), targetRevisionSha256: reads.get(id).revisionSha256,
        store: { beadsDir: readBinding.beadsDir,
        databasePath: readBinding.databasePath, identities: readBinding.identities,
        generation: readBinding.generation },
        issues: [...reads.values()], prerequisites: upstream.receipts },
      scope: "ordinary-check-direct-blockers", generations, archives,
      proofValidation: { status: "complete", objects: [...objects.values()].sort((a, b) => a.path.localeCompare(b.path)) },
      runnerInputs: { status: "unavailable", reason: "no-authoritative-runner-manifest" },
      unavailable: ["store-public-revision", "runner-runtime-toolchain-and-build-closure", "archive-to-runner-mapping", "seal-and-execution-authority"] };
    result.binding.sha256 = sha(JSON.stringify({ project: root, binding: result.binding,
      generations, archives, objects: result.proofValidation.objects }));
    if (Buffer.byteLength(JSON.stringify(result)) > 1024 * 1024) fail();
    return result;
  } catch {
    // No partial inventory or underlying tracker/file error text crosses this boundary.
    return unavailable("incomplete-or-changed-proof-closure");
  }
}
