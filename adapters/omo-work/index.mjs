import { Type } from "typebox";
import { registerDispatch } from "./dispatch.mjs";
import { registerWorkTool } from "./tool.mjs";
import { registerSession } from "./session.mjs";

const registered = new WeakMap();

export function registerAdapter(pi) {
  if (registered.has(pi)) return registered.get(pi);
  const session = registerSession(pi);
  registerWorkTool(pi, Type, session);
  registerDispatch(pi, session);
  registered.set(pi, session);
  return session;
}

export default function (pi) {
  registerAdapter(pi);
}
