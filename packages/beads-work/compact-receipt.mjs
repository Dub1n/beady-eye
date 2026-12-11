import { randomUUID } from "node:crypto";
import { open, readFile, rename, rm } from "node:fs/promises";

// Compact the serialized receipt, not its evidence. Consumers still read
// the same manifest schema and verify the exact bytes that were published.
export async function compactReceipt(filename) {
  const original = await readFile(filename, "utf8");
  const compact = `${JSON.stringify(JSON.parse(original))}\n`;
  if (Buffer.byteLength(compact) >= Buffer.byteLength(original)) return;
  const temporary = `${filename}.${randomUUID()}.tmp`;
  const file = await open(temporary, "wx", 0o600);
  try {
    try {
      await file.writeFile(compact);
      await file.sync();
    } finally {
      await file.close();
    }
    await rename(temporary, filename);
  } finally {
    await rm(temporary, { force: true });
  }
}
