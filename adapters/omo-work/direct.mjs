import { realpath } from "node:fs/promises";
import { writeSync } from "node:fs";
import { isAbsolute } from "node:path";

// Only the explicit launch entry is fatal. The ordinary package and coordinator
// keep their existing optional startup behavior.
export default async function (pi) {
  function refuse(error) {
    writeSync(2, `BDI Beads guard: ${error.message}\n`);
    process.exit(1);
  }
  try {
    const project = process.env.BDI_OMO_GUARD_WORKSPACE;
    if (!project || !isAbsolute(project) || await realpath(project) !== project)
      throw new Error("BDI_OMO_GUARD_WORKSPACE must name the canonical approved workspace.");
    const { registerAdapter } = await import("./index.mjs");
    registerAdapter(pi).requireProject(project, refuse, () => writeSync(2, "BDI_BEADS_GUARD_READY v1\n"));
  } catch (error) {
    refuse(error);
  }
}
