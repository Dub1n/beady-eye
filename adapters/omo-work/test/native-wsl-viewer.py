"""Disposable native Viewer diagnostic. Artifacts are private; exit zero is not acceptance."""

from contextlib import ExitStack
import argparse
import importlib.util
import json
import os
from pathlib import Path
import re
import shlex
import select
import shutil
import signal
import socket as sockets
import subprocess
import sys
import tempfile
from threading import Event, Thread
import time


def run() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--unscored-route", action="store_true", help="Exercise dispatch only; never qualifies a journal or Viewer score.")
    parser.add_argument("--held-details", action="store_true", help="Hold model decisions for the selected-bead terminal, separately from standard cadence.")
    parser.add_argument("--trace-receipts", action="store_true", help="Capture private writer and watcher receipt diagnostics without changing cadence.")
    options = parser.parse_args()
    unscored = options.unscored_route
    os.umask(0o077)
    here = Path(__file__).resolve()
    repo = here.parents[3]
    spec = importlib.util.spec_from_file_location("dispatch_fixture", here.with_name("native-wsl-dispatch.py"))
    if spec is None or spec.loader is None:
        raise RuntimeError("Cannot load the loopback model fixture")
    dispatch = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(dispatch)
    root = Path(tempfile.mkdtemp(prefix="viewer-unscored-route-" if unscored else "viewer-native-", dir="/dev/shm"))
    (root / "trial-mode.json").write_text(json.dumps({"mode": "unscored-route" if unscored else "scored",
        "cadence": "held-details" if options.held_details else "standard",
        "traceReceipts": options.trace_receipts, "startNs": time.time_ns()}))
    print(f"Private evidence: {root}", flush=True)
    home, project, agent, tools = (root / n for n in ("home", "grove", "agent", "bin"))
    for directory in (home, project, agent, tools, root / "run", root / "tmp", root / "shards"):
        directory.mkdir()
    (home / ".omo").mkdir()
    (home / ".omo/omo.jsonc").write_text(json.dumps({"telemetry": {"enabled": False}}))
    for name in ("bd", "dolt", "bun"):
        binary = shutil.which(name)
        if not binary:
            raise RuntimeError(f"Missing installed {name}")
        (tools / name).symlink_to(Path(binary).resolve())
    runtime = {key: os.environ[key] for key in (
        "OMO_BIN", "OMO_NATIVE", "OMO_PACKAGE_DIR", "PI_CODING_AGENT", "SENPI_RUNTIME", "SENPI_PACKAGE_DIR")}
    env = {**runtime, "HOME": str(home), "PATH": f"{tools}:/usr/bin:/bin",
           "TMPDIR": str(root / "tmp"), "XDG_CONFIG_HOME": str(home / ".config"),
           "XDG_RUNTIME_DIR": str(root / "run"), "TERM": "xterm-256color",
           "SENPI_RPC_KEY_ROOT": str(agent), "OMO_RPC_SHARD_ROOT": str(root / "shards"),
           "OMO_CODING_AGENT_DIR": str(agent),
           "SENPI_CODING_AGENT_DIR": str(agent), "GIT_CONFIG_NOSYSTEM": "1",
           "BEADS_DOLT_SHARED_SERVER": "false", "BD_DOLT_SHARED_SERVER": "false",
           "BD_DISABLE_METRICS": "1", "BD_NO_HOOKS": "true", "DO_NOT_TRACK": "1", "OMO_DISABLE_TELEMETRY": "1"}

    def command(label, *args, timeout=45):
        with (root / f"{label}.log").open("w") as log:
            print(time.time_ns(), *args, file=log, flush=True)
            try:
                subprocess.run(args, cwd=project, env=env, stdout=log, stderr=subprocess.STDOUT,
                               check=True, timeout=timeout)
            except subprocess.TimeoutExpired:
                print(f"{time.time_ns()} timed out after {timeout}s", file=log)
                raise

    command("init-git", "git", "init", "-q")
    command("init-bd", "bd", "init", "--prefix", "grv", "--non-interactive", "--skip-agents", "--skip-hooks")
    command("enable-journal", "bd", "config", "set", "events-journal", "true")
    # A setup-only row permits a terminal baseline before any host is available.
    # The independently checked canary is a different issue, created and edited by the hosted writer.
    command("terminal-baseline", "bd", "create", "Grove terminal baseline", "--type", "task", "--json")
    baseline = json.loads((root / "terminal-baseline.log").read_text().split("\n", 1)[1])["id"]
    omo = runtime["OMO_BIN"]
    command("install", omo, "install", repo / "adapters/omo-work")
    policy = home / ".config/beady-eye/work-policy.json"
    policy.parent.mkdir(parents=True, exist_ok=True)
    policy.write_text(json.dumps({"version": 1, "scope": "explicit-projects", "defaultLevel": "disabled",
                                  "projects": [{"root": str(project), "level": "delegation"}]}))
    policy.with_name("work-archives.json").write_text(json.dumps(
        {"version": 1, "projects": {str(project): str(root / "writer-archive.jsonl")}}))
    if options.trace_receipts:
        policy.with_name("work-receipt-trace.jsonl").touch(mode=0o600, exist_ok=False)
    policy.with_name("work-watcher-hints.json").write_text(json.dumps(
        {"version": 1, "projects": {str(project): {
            "projectKey": "grove", "socketPath": str(root / "watch.sock"),
            **({"traceReceipt": True} if options.trace_receipts else {}),
        }}}))
    (project / ".omo").mkdir()
    tasks, observations = root / "tasks", root / "observations"
    tasks.mkdir()
    observations.mkdir()
    (project / ".omo/omo.json").write_text(json.dumps({
        "task": {"state_dir": str(tasks), "default_execution_mode": "process", "process_runner": "host", "max_depth": 3},
        "agents": {"beads-worker": {"execution_mode": "process", "models": [f"fixture/{dispatch.MODEL}"], "allowed_subagents": ["grove-leaf"],
                                    "prompt": "Run the assigned fixture."},
                   "grove-leaf": {"execution_mode": "process", "models": [f"fixture/{dispatch.MODEL}"], "allowed_subagents": [],
                                  "disallowed_tools": ["task"], "prompt": "Write the assigned finding."}}}))
    profile = root / "profile"
    profile.mkdir()
    observer = profile / "grove-observer"
    shutil.copytree(repo / "adapters/omo-observer", observer)
    (observer / "settings.json").write_text(json.dumps({"project": "grove", "projectDirectory": str(project),
        "taskDirectory": str(tasks / "tasks"), "directory": str(observations), "rpcKeyDirectory": str(agent / "rpc/keys")}))
    command("install-observer", omo, "install", observer)
    model = dispatch.ScriptedModel()
    original = model.response
    gate = None
    gate_passed = Event()
    root_finished = Event()

    def post_admission(messages):
        history = dispatch.completed_calls(messages)
        admitted = [(call, result) for call, result in history if call["function"]["name"] == "task"
                    and dispatch.parsed_arguments(call)["prompt"].startswith("[QRCLIP_WORK grv-")]
        if not admitted:
            return None
        call, result = admitted[-1]
        marker = dispatch.parsed_arguments(call)["prompt"].split("]", 1)[0].split()
        bead, attempt = marker[1:3]
        checkpoint = root / f"admission-{bead}.json"
        if not checkpoint.exists():
            command(f"post-admission-{bead}", "bd", "--readonly", "show", bead, "--json")
            tracker, = json.loads((root / f"post-admission-{bead}.log").read_text().split("\n", 1)[1])
            ids = set(re.findall(r"\bst_[A-Za-z0-9_-]+", result))
            records = [json.loads(p.read_text()) for p in (tasks / "tasks").glob("*.json") if p.stem in ids]
            records = [row for row in records if row["spawn_spec"]["prompt"].startswith(f"[QRCLIP_WORK {bead} {attempt}]")]
            if len(records) != 1:
                return {"content": f"Unconfirmed native admission for {bead}: {result[:500]}"}
            task_id = records[0]["task_id"]
            receipt = tracker.get("metadata", {}).get("qrclipDispatch", {})
            if (receipt.get("attemptId"), receipt.get("taskId"), receipt.get("outcome")) != (attempt, task_id, "native-admitted"):
                return {"content": f"Native Task returned {task_id} but its exact guarded admission was not established for {bead}."}
            checkpoint.write_text(json.dumps({"atNs": time.time_ns(), "taskId": task_id, "bead": bead,
                "attempt": attempt, "toolCall": call["id"], "ack": result, "tracker": tracker, "native": records[0]}))
        task_id = json.loads(checkpoint.read_text())["taskId"]
        record = json.loads((tasks / "tasks" / f"{task_id}.json").read_text())
        if record.get("depth") == 2:
            # A background child returning a final message settles its own Task.
            # Keep its model turn open only AFTER the grandchild's real ACK.
            deadline = time.monotonic() + 30
            while record["status"] in ("pending", "running") and time.monotonic() < deadline:
                time.sleep(.1)
                record = json.loads((tasks / "tasks" / f"{task_id}.json").read_text())
        if record["status"] in ("pending", "running"):
            return {"content": f"Awaiting native completion of {task_id}."}
        (root / f"settled-{bead}.json").write_text(json.dumps({"atNs": time.time_ns(), "record": record}))
        if record["status"] != "completed":
            return {"content": f"Native task {task_id} settled as {record['status']}; no acceptance."}
        outputs = [(c, r) for c, r in history if c["function"]["name"] == "task_output"
                   and dispatch.parsed_arguments(c).get("task_id") == task_id]
        if not outputs:
            return {"tool_calls": [dispatch.tool_call(f"result-{task_id}", "task_output", {"task_id": task_id, "mode": "status"})]}
        if "CHILD_BEADS_GUARD_PROBE_COMPLETED" not in outputs[-1][1]:
            return {"content": f"Native settlement for {task_id} lacks the expected child result."}
        work = [(op, r) for c, r in history if c["function"]["name"] == "beads_work"
                for op, opts in [dispatch.work_operation(c)] if opts.get("id") == bead and opts.get("attempt") == attempt]
        def step(op, **kwargs):
            return {"tool_calls": [dispatch.tool_call(f"{op}-{task_id}", "beads_work",
                {"operation": op, "input": json.dumps({"id": bead, "attempt": attempt, **kwargs})})]}
        checks = [r for op, r in work if op == "check"]
        if not checks:
            return step("check", kind="functional", command="/bin/true", args=[], budgetMs=5000)
        if '"passed":true' not in checks[-1].replace(" ", "").lower():
            return {"content": f"Settled task {task_id} did not pass its real check."}
        accepts = [r for op, r in work if op == "accept"]
        if not accepts:
            return step("accept", review="Reviewed native child settlement, guarded result, and check.")
        try:
            accepted = json.loads(accepts[-1])
        except ValueError:
            accepted = {}
        if accepted.get("accepted") is not True or accepted.get("id") != bead:
            return {"content": f"Guarded acceptance not established for {task_id}."}
        return {"content": "CHILD_BEADS_GUARD_PROBE_COMPLETED" if record.get("depth") == 2
                else "NATIVE_CHILD_GUARD_CHECKED_AND_ACCEPTED"}

    def nested(body, marker):
        messages = body["messages"]
        history = dispatch.completed_calls(messages)
        works = [(op, arg, result) for call, result in history
                 if call["function"]["name"] == "beads_work"
                 for op, arg in [dispatch.work_operation(call)]]
        tasks = [result for call, result in history if call["function"]["name"] == "task"]
        def call(name, args):
            return {"tool_calls": [dispatch.tool_call(f"nested-{time.monotonic_ns()}", name, args)]}
        def work(op, **args):
            return call("beads_work", {"operation": op, "input": json.dumps(args)})
        if not works:
            return work("note", id=marker[1], kind="finding", text="Nested coordinator reached its assigned item.")
        if len(works) == 1:
            return work("create", title="Verify grove grandchild", parent=marker[1],
                        objective="Record the grandchild guarded note.", paths=[])
        child = dispatch.extract_id(works[1][2])
        if len(works) == 2:
            return work("prepare", id=child, mode="delegate")
        attempt = dispatch.extract_attempt(works[2][2])
        if len(tasks) < 2:
            if tasks and "marker" not in tasks[0].lower():
                return {"content": "Nested unmarked refusal not established"}
            prompt = (f"[QRCLIP_WORK {child} {attempt}]\nGrove leaf: write the guarded finding."
                      if tasks else "Synthetic unmarked nested refusal control.")
            return call("task", {"description": "Grove leaf", "subagent_type": "grove-leaf",
                                 "run_in_background": False, "prompt": prompt})
        if "CHILD_BEADS_GUARD_PROBE_COMPLETED" not in tasks[-1]:
            return {"content": "Grandchild completion not established"}
        if len(works) == 3:
            return work("check", id=child, attempt=attempt, kind="functional",
                        command="/bin/true", args=[], budgetMs=5000)
        if len(works) == 4 and '"passed":true' in works[-1][2].replace(" ", "").lower():
            return work("accept", id=child, attempt=attempt, review="Reviewed grove leaf result.")
        return {"content": ("CHILD_BEADS_GUARD_PROBE_COMPLETED" if len(works) == 5
                            and '"closed"' in works[-1][2] else "Grandchild acceptance not established")}

    def capture(body):
        nonlocal gate
        with (root / "model-requests.jsonl").open("a") as out:
            print(json.dumps({"atNs": time.time_ns(), "messages": body.get("messages", []),
                              "tools": [t["function"]["name"] for t in body.get("tools", [])]}), file=out)
        prompts = [dispatch.text_of(m.get("content", "")) for m in body["messages"] if m["role"] == "user"]
        marked = next((p[p.index("[QRCLIP_WORK grv-"):] for p in reversed(prompts) if "[QRCLIP_WORK grv-" in p), "")
        async_result = post_admission(body["messages"])
        if async_result is not None:
            answer = async_result
            model.calls += 1
            model.requests.append({"messages": body["messages"]})
            model.answers.append(answer)
        elif marked and "Grove leaf:" in marked:
            bead = marked.split("]", 1)[0].split()[1]
            notes = [(call, result) for call, result in dispatch.completed_calls(body["messages"])
                     if call["function"]["name"] == "beads_work" and dispatch.work_operation(call)[0] == "note"]
            if not notes:
                answer = {"tool_calls": [dispatch.tool_call("grove-leaf-note", "beads_work", {
                    "operation": "note", "input": json.dumps({"id": bead, "kind": "finding",
                        "text": "Native grove grandchild recorded its guarded finding."})})]}
            else:
                opts = dispatch.work_operation(notes[-1][0])[1]
                result = json.loads(notes[-1][1])
                answer = {"content": "CHILD_BEADS_GUARD_PROBE_COMPLETED" if opts["id"] == bead
                          and result.get("kind") == "finding" and result.get("text") == opts["text"]
                          and result.get("session")
                          else "Grandchild note not confirmed"}
            model.calls += 1
            model.requests.append({"messages": body["messages"]})
            model.answers.append(answer)
        elif marked:
            answer = nested(body, marked.split("]", 1)[0].split())
            model.calls += 1
            model.requests.append({"messages": body["messages"]})
            model.answers.append(answer)
        else:
            answer = original(body)
            calls = answer.get("tool_calls", [])
            if (not unscored and not marked and calls and calls[0]["function"]["name"] == "beads_work"
                    and dispatch.work_operation(calls[0])[0] == "prepare"
                    and dispatch.work_operation(calls[0])[1].get("mode") == "direct"):
                if gate is None:
                    bead = dispatch.work_operation(calls[0])[1]["id"]
                    open_details(bead, "hosted-canary", "Verify isolated native parent guard")
                    command("canary-source", "bd", "events", "export")
                    gate = subprocess.Popen([sys.executable, "-B", repo / "tools/work_journal_preflight.py",
                        "--bd", tools / "bd", "--bdi", bdi, "--socket", root / "watch.sock",
                        "--tracker", project, "--project", "grove", "--bead", bead,
                        "--hosted-receipt", root / "hosted-edit-receipt.json"],
                        env=env, cwd=project, text=True, stdout=subprocess.PIPE, stderr=watchlog)
                    cleanup.callback(gate.wait, 5)
                    cleanup.callback(gate.terminate)
                    ready = json.loads(gate.stdout.readline())
                    if ready["stage"] != "ready" or ready["bead"] != bead:
                        raise RuntimeError("Hosted canary watch baseline unavailable")
                    (root / "canary-ready.json").write_text(json.dumps(ready))
                    answer = {"tool_calls": [dispatch.tool_call("hosted-journal-edit", "beads_work",
                        {"operation": "edit", "input": json.dumps({"id": bead, "title": ready["title"]})})]}
                elif not (root / "canary-passed.json").exists():
                    ready = json.loads((root / "canary-ready.json").read_text())
                    bead, title = ready["bead"], ready["title"]
                    transcript, = (agent / "sessions").glob("*/*.jsonl")
                    entries = [json.loads(line) for line in transcript.read_text().splitlines()]
                    header = entries[0]
                    result, = [e["message"] for e in entries if e.get("message", {}).get("toolCallId") == "hosted-journal-edit"
                               and e["message"].get("toolName") == "beads_work" and e["message"].get("isError") is False]
                    returned = json.loads(dispatch.text_of(result["content"]))
                    if header.get("cwd") != str(project) or returned.get("id") != bead or returned.get("title") != title:
                        raise RuntimeError("Native root transcript does not bind the exact successful edit")
                    command("canary-edited-source", "bd", "--readonly", "events", "export")
                    updates = [e for e in map(json.loads, (root / "canary-edited-source.log").read_text().splitlines()[1:])
                               if e["seq"] > ready["baselineSeq"] and e["op"] == "update" and e["issue_id"] == bead]
                    reservation, edited = updates
                    if (reservation["actor"] != edited["actor"] or edited["issue"]["title"] != title
                            or reservation["issue"].get("assignee") != edited["actor"]
                            or reservation["issue"].get("status") != "blocked"):
                        raise RuntimeError("Edit reservation and resulting journal update do not agree")
                    receipt = {"operation": "edit", "tool": "beads_work", "writer": "root", "id": bead,
                               "title": title, "journalActor": edited["actor"], "session": header["id"],
                               "transcript": str(transcript), "toolCallId": result["toolCallId"]}
                    pending = root / "hosted-edit-receipt.tmp"
                    pending.write_text(json.dumps(receipt))
                    pending.replace(root / "hosted-edit-receipt.json")
                    line = gate.stdout.readline()
                    if not line:
                        command("canary-rejected-source", "bd", "events", "export")
                        answer = {"content": "Hosted edit not qualified: preflight rejected the live journal evidence."}
                        model.answers.append(answer)
                        with (root / "canary-rejected.json").open("w") as out:
                            json.dump({"atNs": time.time_ns(), "exit": gate.wait(5), "reason": answer["content"]}, out)
                        return answer
                    passed = json.loads(line)
                    if passed["stage"] != "passed" or gate.wait(5):
                        raise RuntimeError("Hosted journal edit not corroborated")
                    (root / "canary-passed.json").write_text(json.dumps(passed))
                    gate_passed.set()
                    if options.held_details:
                        open_details(bead, "passed-canary-held", title)
        if options.held_details:
            for call in answer.get("tool_calls", []):
                if call["function"]["name"] != "beads_work":
                    continue
                op, args = dispatch.work_operation(call)
                if op == "prepare" and args.get("mode") == "delegate":
                    command(f"held-source-{args['id']}", "bd", "--readonly", "show", args["id"], "--json")
                    row, = json.loads((root / f"held-source-{args['id']}.log").read_text().split("\n", 1)[1])
                    open_details(row["id"], f"delegate-{row['id']}", row["title"])
        if (not unscored and any(c["function"]["name"] == "task" for c in answer.get("tool_calls", []))
                and not gate_passed.is_set()):
            raise RuntimeError("Scored dispatch requires this trial's passed hosted gate")
        for call in answer.get("tool_calls", []):
            if call["function"]["name"] == "task":
                args = dispatch.parsed_arguments(call)
                if args["prompt"].startswith("[QRCLIP_WORK "):
                    args["run_in_background"] = True
                    call["function"]["arguments"] = json.dumps(args)
        if (not marked and answer.get("content") and not answer["content"].startswith("Awaiting native completion")
                and any(t["function"]["name"] == "beads_work" for t in body.get("tools", []))):
            root_finished.set()
        with (root / "reference.jsonl").open("a") as out:
            print(json.dumps({"timeNs": time.time_ns(), "request": {"messages": body["messages"],
                              "tools": [t["function"]["name"] for t in body.get("tools", [])]},
                              "answer": answer}), file=out)
        return answer

    model.response = capture
    class TrialHandler(dispatch.Handler):
        def log_request(self, code="-", size="-"):
            with (root / "loopback-http.jsonl").open("a") as out:
                print(json.dumps({"atNs": time.time_ns(), "method": self.command,
                                  "path": self.path, "code": str(code)}), file=out)

    TrialHandler.model = model
    with ExitStack() as cleanup:
        server = dispatch.ThreadingHTTPServer(("127.0.0.1", 0), TrialHandler)
        cleanup.callback(server.server_close)
        Thread(target=server.serve_forever, daemon=True).start()
        cleanup.callback(server.shutdown)
        (agent / "models.json").write_text(json.dumps({"providers": {"fixture": {
            "baseUrl": f"http://127.0.0.1:{server.server_port}/v1", "api": "openai-completions",
            "apiKey": dispatch.FAKE_KEY, "models": [{"id": dispatch.MODEL, "name": "Private fixture",
                "reasoning": False, "input": ["text"], "contextWindow": 65536, "maxTokens": 4096}]}}}))
        config = root / "viewer.toml"
        config.write_text(f'[[projects]]\nname="grove"\npath="{project}"\nevents_journal=true\n'
                          f'environment_command=["/usr/bin/env","PATH={env["PATH"]}"]\n'
                          f'[omo.grove]\ntask_directory="{tasks / "tasks"}"\nobservation_directory="{observations}"\n'
                          f'[watcher]\nsocket="{root}/watch.sock"\n')
        bdi = repo / "bin/bdi"
        watchlog = cleanup.enter_context((root / "watch.log").open("wb"))
        watch_args = [bdi, "watch", "--config", config]
        if options.trace_receipts:
            watch_args.append("--trace-receipts")
        watch = subprocess.Popen(watch_args, cwd=project, env=env,
                                 stdout=watchlog, stderr=subprocess.STDOUT)
        cleanup.callback(watch.wait, 10)
        cleanup.callback(watch.terminate)
        deadline = time.monotonic() + 15
        while not (root / "watch.sock").is_socket():
            if watch.poll() is not None or time.monotonic() >= deadline:
                raise RuntimeError("Private watch did not bind; see watch.log")
            time.sleep(.05)
        stream = sockets.socket(sockets.AF_UNIX, sockets.SOCK_STREAM)
        stream.connect(str(root / "watch.sock"))
        stream.sendall(b"watch-all grove\n")

        def read_watch():
            with stream.makefile("rb") as source, (root / "project-watch.jsonl").open("w") as target:
                for line in source:
                    print(json.dumps({"atNs": time.time_ns(), "frame": json.loads(line)}), file=target, flush=True)

        wire = Thread(target=read_watch, daemon=True)
        wire.start()
        def close_wire():
            stream.shutdown(sockets.SHUT_RDWR)
            wire.join(2)
            stream.close()
        cleanup.callback(close_wire)
        def open_details(bead, stem, title):
            # Starting focused before watch knows the bead can select a missing-row placeholder.
            # Wait for the actual watched row, not a separate direct tracker read.
            with sockets.socket(sockets.AF_UNIX, sockets.SOCK_STREAM) as selected:
                selected.connect(str(root / "watch.sock"))
                selected.sendall(f"watch grove {bead}\n".encode())
                deadline = time.monotonic() + 65
                found = False
                with selected.makefile("rb") as frames, (root / f"{stem}-watch.jsonl").open("w") as log:
                    while True:
                        selected.settimeout(max(.01, deadline - time.monotonic()))
                        frame = json.loads(frames.readline())
                        print(json.dumps({"atNs": time.time_ns(), "frame": frame}), file=log, flush=True)
                        if frame.get("line") == "bead" and frame.get("row", {}).get("id") == bead:
                            found = frame["row"].get("title") == title
                        if (found and frame.get("line") == "freshness" and frame.get("tracker") == "ok"
                                and frame.get("events") == "ok" and frame.get("lapsed") is False):
                            break
                        if time.monotonic() >= deadline:
                            raise RuntimeError(f"Private watcher did not resolve {bead} before details startup")
            raw = root / f"{stem}.raw"
            viewer_env = {**env, "BDI_BEADS_LIFECYCLE_ARCHIVE": str(root / f"{stem}-viewer.jsonl")}
            # Keep the execution Evidence visible below accumulated tracker history.
            tty = subprocess.Popen(["script", "-qef", "--log-timing", root / f"{stem}.timing",
                                    "--command", "stty rows 100 cols 140; exec " +
                                    shlex.join([str(bdi), "--config", str(config), f"grove:{bead}"]), raw],
                                   cwd=project, env=viewer_env, stdin=subprocess.PIPE,
                                   stdout=subprocess.DEVNULL, stderr=watchlog)

            def close_terminal():
                if tty.stdin:
                    if tty.poll() is None:
                        tty.stdin.write(b"\x1b")
                        tty.stdin.flush()
                        # Let the terminal parser distinguish Escape from an Alt+q chord.
                        time.sleep(.2)
                        tty.stdin.write(b"q")
                        tty.stdin.flush()
                    tty.stdin.close()
                try:
                    tty.wait(5)
                except subprocess.TimeoutExpired:
                    tty.terminate()
                    tty.wait(5)

            cleanup.callback(close_terminal)
            deadline = time.monotonic() + 45
            def title_drawn():
                if not raw.exists():
                    return False
                visible = re.sub(rb"\x1b\[[0-?]*[ -/]*[@-~]", b" ", raw.read_bytes())
                return b" ".join(title.encode().split()) in b" ".join(visible.split())
            while not title_drawn():
                if tty.poll() is not None or time.monotonic() >= deadline:
                    raise RuntimeError(f"Selected {bead} did not render; inspect {raw}")
                time.sleep(.1)
            tty.stdin.write(b"\r")
            tty.stdin.flush()
            rows = [line.split() for line in subprocess.check_output(["ss", "-xnp"], text=True).splitlines()]
            bindings = []
            for server_row in rows:
                if len(server_row) < 9 or server_row[4] != str(root / "watch.sock"):
                    continue
                for client_row in rows:
                    if len(client_row) < 9 or (client_row[5], client_row[7]) != (server_row[7], server_row[5]):
                        continue
                    client = re.search(r'"bdi",pid=(\d+)', client_row[8])
                    if client:
                        process = Path("/proc") / client[1]
                        if (process / "exe").samefile(bdi) and os.fsencode(f"grove:{bead}") in (process / "cmdline").read_bytes().split(b"\0"):
                            bindings.append({"atNs": time.time_ns(), "clientPid": int(client[1]), "watchPid": watch.pid,
                                             "clientInode": client_row[5], "watchInode": server_row[5]})
            (root / f"{stem}-socket-bindings.json").write_text(json.dumps(bindings))
            if not bindings:
                raise RuntimeError(f"No reciprocal private watch connection for the {stem} terminal")

        open_details(baseline, "terminal", "Grove terminal baseline")
        cleanup.callback(command, "journal", "bd", "events", "export")
        def stop_host():
            for endpoint in sorted((root / "shards").glob("*.sock")):
                if not endpoint.is_socket():
                    continue
                socket = str(endpoint)
                name = endpoint.stem
                command(f"{name}-status", omo, "host", "status", "--include-workers", "--socket", socket, "--json")
                state = json.loads((root / f"{name}-status.log").read_text().splitlines()[-1])
                if not state["reachable"]:
                    continue
                if not (Path("/proc") / str(state["pid"]) / "exe").resolve().is_relative_to(home):
                    raise RuntimeError("Refusing to drain a host outside the private trial")
                command(f"{name}-stop", omo, "host", "stop", "--socket", socket, "--drain", "--wait-ms", "15000", "--json")
                try:
                    command(f"{name}-after-drain", omo, "host", "status", "--socket", socket, "--json")
                except subprocess.CalledProcessError as error:
                    if error.returncode != 3:
                        raise
                status = json.loads((root / f"{name}-after-drain.log").read_text().splitlines()[-1])
                if not isinstance(status.get("reachable"), bool):
                    raise RuntimeError("Private host status did not establish reachability")
                if status["reachable"]:
                    pid = status["pid"]
                    fd = os.pidfd_open(pid)
                    try:
                        proc = Path("/proc") / str(pid)
                        argv = (proc / "cmdline").read_bytes().split(b"\0")
                        if (status["sessions"]["total"] or not (proc / "exe").resolve().is_relative_to(home)
                                or b"--internal-rpc-host-supervisor" not in argv or os.fsencode(socket) not in argv):
                            raise RuntimeError("Refusing to signal a supervisor not established as empty and trial-owned")
                        signal.pidfd_send_signal(fd, signal.SIGTERM)
                        poll = select.poll()
                        poll.register(fd, select.POLLIN)
                        if not poll.poll(5000):
                            raise RuntimeError("Empty trial-owned supervisor did not exit")
                    finally:
                        os.close(fd)

        cleanup.callback(stop_host)
        stop_samples = Event()
        def record_evidence():
            previous = {}
            next_host = 0
            with (root / "field-samples.jsonl").open("w") as out:
                while True:
                    if time.monotonic() >= next_host:
                        next_host = time.monotonic() + 5
                        for endpoint in (root / "shards").glob("*.sock"):
                            try:
                                query = subprocess.run([omo, "host", "status", "--include-workers", "--socket", endpoint, "--json"],
                                                       cwd=project, env=env, capture_output=True, text=True, timeout=3)
                                host = json.loads(query.stdout)
                                print(json.dumps({"atNs": time.time_ns(), "source": "native-host", "socket": str(endpoint),
                                                  "status": host}), file=out, flush=True)
                            except (subprocess.TimeoutExpired, OSError, ValueError) as exc:
                                print(json.dumps({"atNs": time.time_ns(), "source": "native-host", "error": str(exc)}), file=out, flush=True)
                    for kind, files in (("native-task", (tasks / "tasks").glob("*.json")),
                                        ("observer", observations.glob("*.json")),
                                        ("terminal", root.glob("*.raw"))):
                        for path in files:
                            if path.name == "root-tui.raw":
                                continue
                            try:
                                stat = path.stat()
                                if previous.get(path) == (stat.st_size, stat.st_mtime_ns):
                                    continue
                                row = {"atNs": time.time_ns(), "source": kind, "file": str(path.relative_to(root))}
                                if kind == "terminal":
                                    row["byteOffset"] = stat.st_size
                                else:
                                    row["record"] = json.loads(path.read_bytes())
                                print(json.dumps(row), file=out, flush=True)
                                previous[path] = stat.st_size, stat.st_mtime_ns
                            except (FileNotFoundError, json.JSONDecodeError):
                                continue
                    if stop_samples.wait(.25):
                        break
        sampler = Thread(target=record_evidence, daemon=True)
        sampler.start()
        cleanup.callback(sampler.join, 2)
        cleanup.callback(stop_samples.set)
        root_cmd = [omo, "--model", f"fixture/{dispatch.MODEL}", "Run the private guard proof."]
        root_tty = subprocess.Popen(["script", "-qef", "--log-timing", root / "root-tui.timing",
                                     "--command", "stty rows 40 cols 140; exec " + shlex.join(root_cmd),
                                     root / "root-tui.raw"], cwd=project, env=env, stdin=subprocess.PIPE,
                                    stdout=subprocess.DEVNULL, stderr=watchlog)
        try:
            deadline = time.monotonic() + 300
            while root_tty.poll() is None and not root_finished.is_set():
                if time.monotonic() >= deadline:
                    raise RuntimeError("Interactive root deadline; inspect root-tui.raw and model-requests.jsonl")
                time.sleep(.15)
        finally:
            if root_tty.poll() is None:
                root_tty.terminate()
            root_tty.wait(10)
            root_tty.stdin.close()
        if not any(a.get("content") == "NATIVE_CHILD_GUARD_CHECKED_AND_ACCEPTED" for a in model.answers):
            raise RuntimeError("Nested native task did not reach reviewed settlement; inspect admission and native records")
        checkpoints = [json.loads(path.read_text()) for path in root.glob("admission-*.json")]
        depths = set()
        for point in checkpoints:
            bead = point["bead"]
            settlement = json.loads((root / f"settled-{bead}.json").read_text())["record"]
            if (settlement["task_id"] != point["taskId"] or settlement["execution_mode"] != "process"
                    or settlement["status"] != "completed"):
                raise RuntimeError(f"Unverified process settlement for {bead}")
            depths.add(settlement["depth"])
            command(f"final-{bead}", "bd", "--readonly", "show", bead, "--json")
            final, = json.loads((root / f"final-{bead}.log").read_text().split("\n", 1)[1])
            if final["status"] != "closed":
                raise RuntimeError(f"Final tracker status for {bead} is not closed")
        if len(checkpoints) != 2 or depths != {1, 2}:
            raise RuntimeError("Missing child or grandchild admission and settlement")
        print("Both native process tasks settled and both scoped tracker items closed. Inspect host-session, guard and Viewer evidence separately.")


if __name__ == "__main__":
    sys.dont_write_bytecode = True
    run()
