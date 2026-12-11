import { constants } from "node:fs";
import { lstat, open, realpath } from "node:fs/promises";
import path from "node:path";

const maxRecordBytes = 4096;
const identity = value => typeof value === "string" && /^[a-zA-Z0-9.-]{1,256}$/.test(value)
  ? value : undefined;
const token = value => typeof value === "string" && /^[^\s\x00-\x1f\x7f]{1,256}$/u.test(value)
  ? value : undefined;
const digest = value => typeof value === "string" && /^[a-f0-9]{64}$/.test(value)
  ? value : undefined;
const time = value => typeof value === "string" && value.length <= 48 &&
  /^\d{4}-\d{2}-\d{2}T/.test(value) && Number.isFinite(Date.parse(value)) ? value : undefined;

function parentFrom(issue) {
  if (!Array.isArray(issue.dependencies)) return undefined;
  const parents = issue.dependencies.filter(edge => edge?.dependency_type === "parent-child");
  return parents.length === 1 ? parents[0].id : undefined;
}

export function lifecycleArchive(root, actor, file = process.env.BDI_BEADS_LIFECYCLE_ARCHIVE) {
  const uid = process.geteuid?.();
  if (!file || !path.isAbsolute(file) || path.resolve(file) !== file ||
      Buffer.byteLength(file) >= 4096 || uid === undefined ||
      !constants.O_NOFOLLOW || !constants.O_NONBLOCK) return undefined;

  return async (operation, issue, parent = parentFrom(issue ?? {})) => {
    const beadId = identity(issue?.id);
    const status = token(issue?.status);
    if (!beadId || !status) return;
    const at = new Date().toISOString();
    const work = issue.metadata?.qrclipWork;
    const attemptId = token(work?.attempt?.id);
    const dispatch = issue.metadata?.qrclipDispatch;
    const receipt = attemptId && dispatch?.attemptId === attemptId ? dispatch : undefined;
    const checked = attemptId && work?.checked?.attemptId === attemptId ? work.checked : undefined;
    const accepted = attemptId && work?.accepted?.attemptId === attemptId ? work.accepted : undefined;
    const parentId = identity(parent);

    try {
      const project = await realpath(root);
      const line = Buffer.from(`${JSON.stringify({
        version: 1, project, beadId, status, actor, operation, at,
        attemptId, taskId: token(receipt?.taskId), childSession: token(receipt?.childSession), parentId,
        trackerUpdatedAt: time(issue.updated_at),
        trackerRevisionId: token(issue.metadata?.bdiLifecycleRevision),
        assignee: token(issue.assignee),
        issueType: token(issue.issue_type),
        coordinator: token(work?.attempt?.coordinator),
        attemptMode: token(work?.attempt?.mode),
        dispatchOutcome: token(receipt?.outcome),
        nativeStatus: token(receipt?.nativeStatus),
        toolCallId: token(receipt?.toolCallId),
        dispatchDigest: digest(receipt?.resultSha256),
        ...(checked && { check: {
          actor: token(checked.checkedBy), at: time(checked.checkedAt),
          passed: checked.passed === true,
          ready: checked.passed === true && checked.reviewReady?.attemptId === attemptId &&
            checked.reviewReady.ready === true,
          receiptDigest: digest(checked.receipt?.sha256),
        } }),
        ...(accepted && { acceptedReceiptDigest: digest(accepted.receipt?.sha256) }),
      })}\n`);
      if (line.length > maxRecordBytes) return;

      // Walk top down: no untrusted user may swap a verified path component.
      // A trusted sticky directory (e.g. /tmp) protects its trusted entries.
      const dirs = [];
      for (let dir = path.dirname(file); ; dir = path.dirname(dir)) {
        dirs.push(dir);
        if (dir === path.dirname(dir)) break;
      }
      for (const dir of dirs.reverse()) {
        const st = await lstat(dir);
        if (!st.isDirectory() || (st.uid !== uid && st.uid !== 0) ||
            ((st.mode & 0o022) !== 0 && (st.mode & 0o1000) === 0)) return;
      }
      const handle = await open(file, constants.O_WRONLY | constants.O_CREAT |
        constants.O_APPEND | constants.O_NOFOLLOW | constants.O_NONBLOCK, 0o600);
      try {
        const st = await handle.stat();
        if (!st.isFile() || st.uid !== uid || st.nlink !== 1 || (st.mode & 0o077) !== 0) return;
        // One bounded append. Never retry a partial write into another writer's line.
        await handle.write(line);
      } finally {
        await handle.close();
      }
    } catch (error) {
      if (!(error instanceof Error)) throw error;
      // The tracker write has already succeeded. Archive loss must not trigger
      // guard rollback or make a caller retry that write.
    }
  };
}
