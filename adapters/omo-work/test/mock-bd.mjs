import { appendFile, readFile, readdir, rename, writeFile } from "node:fs/promises";
import { join } from "node:path";

const cwd = process.cwd();
const workspace = join(cwd, ".beads");
const args = process.argv.slice(2);
const [sandbox, flag, actor, operation, id, ...options] = args;
if (sandbox !== "--sandbox" || process.env.BEADS_DIR !== workspace)
  throw new Error("The fixture requires a bound local store.");
const valueFor = name => options.includes(name) ? options[options.indexOf(name) + 1] : undefined;
const out = value => process.stdout.write(JSON.stringify(value));
await appendFile(join(workspace, "commands.jsonl"), JSON.stringify(args) + "\n");

async function inventory() {
  const issues = [];
  for (const file of await readdir(workspace)) {
    if (!file.endsWith(".json")) continue;
    const value = JSON.parse(await readFile(join(workspace, file), "utf8"));
    if (value.id && value.status && !value.version) issues.push(value);
  }
  return issues.map(issue => ({ issue_type: "task", ...issue,
    dependencies: (issue.dependencies || []).map(d => ({
      depends_on_id: d.id, type: d.dependency_type })) }));
}

if (args.includes("--readonly")) {
  const read = args.filter(arg => !["--sandbox", "--readonly", "--json"].includes(arg))[0];
  if (read === "where") out({ schema_version: 1, path: workspace, database_path: join(workspace, "embeddeddolt") });
  else if (read === "context") out({ schema_version: 1, bd_version: "1.3.4", backend: "dolt",
    beads_dir: workspace, repo_root: cwd, is_redirected: false, dolt_mode: "embedded", database: "grove" });
  else if (["list", "ready"].includes(read)) {
    // Deliberately generous ready list: the real graph collector must still
    // reject deferred, blocked, assigned and unaccepted prerequisite work.
    out(await inventory());
  } else throw new Error("Unsupported fixture read.");
} else if (flag === "--actor" && operation === "list" && id === "--all" &&
    options.includes("--include-gates") && valueFor("--limit") === "0") {
  out(await inventory());
} else if (flag === "--actor" && operation === "create") {
  const next = (await readdir(workspace)).filter(file => file.startsWith("smt-discovered-")).length + 1;
  const created = { id: `smt-discovered-${next}`, title: id, status: "open", assignee: "",
    issue_type: valueFor("--type"), description: valueFor("--description"),
    acceptance_criteria: valueFor("--acceptance"), labels: valueFor("--labels").split(","),
    metadata: JSON.parse(valueFor("--metadata")), dependencies: [
      ...(valueFor("--parent") ? [{ id: valueFor("--parent"), dependency_type: "parent-child" }] : []),
      ...(valueFor("--deps") || "").split(",").filter(Boolean).map(id => ({ id, dependency_type: "blocks" })),
    ] };
  await writeFile(join(workspace, created.id + ".json"), JSON.stringify(created), { flag: "wx" });
  out(created);
} else if (flag === "--actor" && operation === "comments" && id === "add") {
  const target = options[0];
  if (!/^[a-z0-9.-]+$/.test(target || "")) throw new Error("Invalid fixture comment target.");
  await readFile(join(workspace, target + ".json"), "utf8");
  await appendFile(join(workspace, "comments-" + target + ".jsonl"),
    JSON.stringify({ text: options[1], author: actor, created_at: new Date().toISOString() }) + "\n");
  out({});
} else if (flag === "--actor" && /^[a-z0-9.-]+$/.test(id ?? "")) {
  const file = join(workspace, id + ".json");
  const issue = JSON.parse(await readFile(file, "utf8"));
  switch (operation) {
    case "show":
      if (options.includes("--children")) {
        const children = [];
        for (const entry of await readdir(workspace)) {
          if (!entry.endsWith(".json")) continue;
          const child = JSON.parse(await readFile(join(workspace, entry), "utf8"));
          if (child.dependencies?.some(d => d.id === id && d.dependency_type === "parent-child")) children.push(child);
        }
        out({ [id]: children });
      } else out([issue]);
      break;
    case "comments": {
      let comments = "";
      try { comments = await readFile(join(workspace, "comments-" + id + ".jsonl"), "utf8"); }
      catch (error) { if (error.code !== "ENOENT") throw error; }
      out(comments.trim().split("\n").filter(Boolean).map(line => JSON.parse(line)));
      break;
    }
    case "update": {
      if (valueFor("--if-assignee") !== issue.assignee || valueFor("--if-status") !== issue.status)
        throw new Error("Fixture state or owner changed before update.");
      const preparing = !issue.assignee && issue.status === "open" &&
        /^omo:[a-f0-9-]{36}:prepare:[a-f0-9-]{36}$/.test(actor) && actor === valueFor("--assignee");
      // Public recovery first CAS-reserves a fresh recovery owner as the
      // authorized coordinator; subsequent writes use that exclusive owner.
      const recovering = /^omo:recovery:[a-f0-9-]{36}$/.test(valueFor("--assignee") || "") &&
        valueFor("--status") === "blocked" && actor === "fixture-session-coordinator";
      if (actor !== issue.assignee && !preparing && !recovering)
        throw new Error("The update did not use the reserved actor.");
      if (options.includes("--assignee")) issue.assignee = valueFor("--assignee");
      if (options.includes("--status")) issue.status = valueFor("--status");
      if (options.includes("--metadata")) Object.assign(issue.metadata, JSON.parse(valueFor("--metadata")));
      const partial = file + "." + process.pid;
      await writeFile(partial, JSON.stringify(issue));
      await rename(partial, file);
      out([issue]);
      break;
    }
    default:
      throw new Error(`Unsupported fixture operation: ${operation}`);
  }
} else {
  throw new Error("Invalid fixture invocation.");
}
