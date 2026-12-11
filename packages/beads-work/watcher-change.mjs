import { constants } from "node:fs";
import { lstat, open, realpath } from "node:fs/promises";
import { Socket } from "node:net";
import { dirname, isAbsolute, join, relative, resolve, sep } from "node:path";

const hintDeadlineMs = 100;
const maxSocketBytes = process.platform === "darwin" ? 103 : 107;

const traceLimit = 256;
let traces = 0;

export function parseWatcherHint(checkout, entry, trustedDirectory) {
  if (!entry || typeof entry !== "object" || Array.isArray(entry) ||
      Object.keys(entry).some(key => !["projectKey", "socketPath", "traceReceipt"].includes(key))) return undefined;
  const { projectKey, socketPath, traceReceipt } = entry;
  if (typeof projectKey !== "string" || !projectKey || Buffer.byteLength(projectKey) > 511 ||
      /[\s\p{Cc}\p{Cs}]/u.test(projectKey) || ["watch", "watch-all", "covered"].includes(projectKey) ||
      typeof socketPath !== "string" || !isAbsolute(socketPath) || socketPath.includes("\0") ||
      Buffer.byteLength(socketPath) > maxSocketBytes || resolve(socketPath) !== socketPath ||
      !relative(checkout, socketPath).startsWith(".." + sep)) return undefined;
  const trace = traceReceipt === true && trustedDirectory
    ? { receiptTrace: join(trustedDirectory, "work-receipt-trace.jsonl") } : {};
  return Object.freeze({ checkout, projectKey, socketPath, ...trace });
}

export function sendWatcherChange({ checkout, projectKey, socketPath, receiptTrace }, receipt) {
  const bare = sendLine(socketPath, `${projectKey}\n`);
  if (!receipt) return bare;
  const lookup = `receipt-v1 ${JSON.stringify([projectKey, checkout, receipt.id, receipt.attempt])}\n`;
  // Separate connections: an old watcher can refuse the extension, and an
  // EPIPE replying to the bare key cannot cut off the independent lookup.
  const lengthAllowed = Buffer.byteLength(lookup) <= 512;
  const trace = receiptStageTrace({ projectKey, receiptTrace }, receipt);
  const started = trace && performance.now();
  const sent = lengthAllowed ? sendLine(socketPath, lookup) : null;
  if (trace) {
    void (sent ?? Promise.resolve("line-too-long")).then(reason =>
      trace(reason, started));
  }
  return sent ? Promise.all([bare, sent]) : bare;
}

export function receiptStageTrace({ projectKey, receiptTrace }, { id, attempt }) {
  if (!(receiptTrace && traces < traceLimit &&
      typeof projectKey === "string" && typeof id === "string" && typeof attempt === "string" &&
      /^[A-Za-z0-9][A-Za-z0-9._-]{0,95}$/.test(projectKey) &&
      /^[A-Za-z0-9][A-Za-z0-9.-]{0,127}$/.test(id) &&
      /^[a-fA-F0-9]{8}(?:-[a-fA-F0-9]{4}){3}-[a-fA-F0-9]{12}$/.test(attempt))) return undefined;
  return (reason, started, { beforeCallMs, cliMs } = {}) => {
    if (traces >= traceLimit) return;
    traces++;
    void appendTrace(receiptTrace, {
      side: "writer", project: projectKey, id, attempt, reason,
      at: new Date().toISOString(), elapsedMs: performance.now() - started, beforeCallMs, cliMs,
    });
  };
}

async function appendTrace(path, record) {
  try {
    const file = await open(path, constants.O_WRONLY | constants.O_APPEND |
      constants.O_NOFOLLOW | constants.O_NONBLOCK);
    try {
      const info = await file.stat();
      if (info.isFile() && info.nlink === 1 && info.uid === process.geteuid?.() &&
          (info.mode & 0o077) === 0 && info.size < 128 * 1024) {
        await file.write(JSON.stringify(record) + "\n");
      }
    } finally {
      await file.close();
    }
  } catch (error) {
    if (!(error instanceof Error)) throw error;
    // A diagnostics sink is never required for a hint or a guarded write.
  }
}

async function sendLine(socketPath, message) {
  let socket;
  let expired = false;
  let timer;
  const deadline = new Promise(done => {
    timer = setTimeout(() => {
      expired = true;
      done("deadline");
    }, hintDeadlineMs);
  });
  async function send() {
    const parent = dirname(socketPath);
    if (await realpath(parent) !== parent || expired) return "socket-parent-refused";
    const info = await lstat(socketPath);
    if (expired || !info.isSocket() || info.uid !== process.geteuid?.() ||
        (info.mode & 0o077) !== 0) return "socket-refused";
    return new Promise(done => {
      socket = new Socket();
      socket.once("error", () => done("socket-error"));
      socket.once("close", () => done("socket-closed"));
      // The write callback means the line reached the kernel, not that the
      // watcher read the tracker. Never hold the writer for an acknowledgement.
      socket.once("connect", () => socket.end(message, error =>
        done(error ? "socket-error" : "kernel-write")));
      socket.connect(socketPath);
    });
  }
  try {
    return await Promise.race([send(), deadline]);
  } catch (error) {
    if (!(error instanceof Error)) throw error;
    // Missing, stale or unreachable socket: the original write still stands.
    return "socket-unavailable";
  } finally {
    clearTimeout(timer);
    socket?.destroy();
  }
}
