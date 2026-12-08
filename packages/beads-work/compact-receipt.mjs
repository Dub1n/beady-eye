import { open, rename, rm } from "node:fs/promises";
import path from "node:path";

export const compactReceiptVersion = 1;

// The observation writer owns this fresh private directory. Ordinary checks
// suppress raw command output; keep only the terminal action and cleanup facts.
export async function compactObservation(directory, terminal, passed) {
  const summary = {
    compactReceiptVersion,
    ok: passed,
    status: passed ? "complete" : "failed",
    runId: terminal.runId,
    primary: terminal.primary,
    firstFailure: terminal.firstFailure,
    failures: terminal.failures,
    commands: terminal.commands.map(({ id, label, role, outcome, code, signal, exit,
      termination, eof, bytes, rawBytes, captureClass }) => ({
      id, label, role, outcome, code, signal, exit, termination, eof, bytes, rawBytes, captureClass,
    })),
  };
  const pending = path.join(directory, ".compact-receipt");
  const file = await open(pending, "wx", 0o600);
  try {
    await file.writeFile(JSON.stringify(summary) + "\n");
    await file.sync();
  } finally {
    await file.close();
  }
  await rename(pending, path.join(directory, "manifest.json"));
  await rm(path.join(directory, "events.jsonl"), { force: true });
}
