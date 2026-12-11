import { Type } from "typebox";
import { registerAdapter } from "./index.mjs";
import { registerAdmissionBridge } from "./native-admission.mjs";
import { registerScheduler } from "./scheduler.mjs";

// Explicit alternative extension entry; loading index.mjs alone changes nothing.
export default function (pi) {
  const session = registerAdapter(pi);
  registerAdmissionBridge(pi, Type, session);
  registerScheduler(pi, Type, session);
}
