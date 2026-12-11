"""Native WSL Task guard proof using an isolated loopback OpenAI-compatible model."""

import json
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
from tempfile import TemporaryDirectory
from threading import Thread
from typing import Any

FAKE_KEY = "synthetic-loopback-only-key"
MODEL = "bdi-deterministic"


def text_of(value: Any) -> str:
    if isinstance(value, str):
        return value
    if isinstance(value, list):
        return "\n".join(text_of(item) for item in value)
    if isinstance(value, dict):
        return text_of(value.get("text", ""))
    return ""


def parsed_arguments(call: dict[str, Any]) -> dict[str, Any]:
    return json.loads(call["function"]["arguments"])


def work_operation(call: dict[str, Any]) -> tuple[str, dict[str, Any]]:
    arguments = parsed_arguments(call)
    return arguments["operation"], json.loads(arguments["input"])


def result_for(call: dict[str, Any], messages: list[dict[str, Any]]) -> str:
    call_id = call["id"]
    return "\n".join(text_of(message.get("content", "")) for message in messages
                     if message.get("role") == "tool" and message.get("tool_call_id") == call_id)


def completed_calls(messages: list[dict[str, Any]]) -> list[tuple[dict[str, Any], str]]:
    calls = [call for message in messages if message.get("role") == "assistant"
             for call in message.get("tool_calls", [])]
    return [(call, result_for(call, messages)) for call in calls
            if any(message.get("role") == "tool" and message.get("tool_call_id") == call["id"]
                   for message in messages)]


def extract_id(text: str) -> str:
    match = re.search(r'"id"\s*:\s*"(grv-[A-Za-z0-9.]+)"', text)
    if match is None:
        raise RuntimeError(f"Beads create result did not contain its full synthetic ID: {text[:1200]}")
    return match.group(1)


def extract_attempt(text: str) -> str:
    match = re.search(r'"attempt"\s*:\s*\{[^}]*"id"\s*:\s*"([0-9a-f-]{36})"', text)
    if match is None:
        match = re.search(r'"attempt"\s*:\s*"([0-9a-f-]{36})"', text)
    if match is None:
        raise RuntimeError(f"Beads prepare result did not contain its attempt: {text[:1200]}")
    return match.group(1)


def tool_call(call_id: str, name: str, arguments: dict[str, Any]) -> dict[str, Any]:
    return {"id": call_id, "type": "function",
            "function": {"name": name, "arguments": json.dumps(arguments, separators=(",", ":"))}}


class ScriptedModel:
    """Return fixed tool calls based on real parent/child request transcripts."""

    def __init__(self) -> None:
        self.calls = 0
        self.requests: list[dict[str, Any]] = []
        self.answers: list[dict[str, Any]] = []

    def response(self, body: dict[str, Any]) -> dict[str, Any]:
        self.calls += 1
        messages = body.get("messages", [])
        available = {tool.get("function", {}).get("name") for tool in body.get("tools", [])}
        self.requests.append({"tools": sorted(name for name in available if name),
                              "messages": messages})
        completed = completed_calls(messages)
        call_id = f"fixture-call-{self.calls}"
        marker = re.search(r"\[QRCLIP_WORK (grv-[A-Za-z0-9.]+) ([0-9a-f-]{36})\]",
                           text_of(messages))

        if marker is not None:
            if "beads_work" not in available:
                answer = {"content": "CHILD_WORK_TOOL_MISSING"}
                self.answers.append(answer)
                return answer
            prior_work = [(call, result) for call, result in completed
                          if call["function"]["name"] == "beads_work"]
            if prior_work:
                answer = {"content": "CHILD_BEADS_GUARD_PROBE_COMPLETED"}
                self.answers.append(answer)
                return answer
            bead_id, attempt_id = marker.groups()
            answer = {"tool_calls": [tool_call(call_id, "beads_work", {
                "operation": "note",
                "input": json.dumps({"id": bead_id, "kind": "finding",
                                     "text": "Native child guard reached the isolated work tool.",
                                     "source": f"attempt {attempt_id}"}, separators=(",", ":")),
            })]}
            self.answers.append(answer)
            return answer

        work_calls = [(call, result) for call, result in completed
                      if call["function"]["name"] == "beads_work"]
        operations = [(call, result, *work_operation(call)) for call, result in work_calls]
        creates = [(call, result) for call, result, operation, options in operations
                   if operation == "create" and
                   options.get("title") == "Verify isolated native parent guard"]
        bead_id = extract_id(creates[0][1]) if creates else None
        prepares = [(call, result) for call, result, operation, options in operations
                    if operation == "prepare" and options.get("id") == bead_id and
                    options.get("mode") == "direct"]
        attempt_id = extract_attempt(prepares[0][1]) if prepares else None
        checks = [(call, result) for call, result, operation, options in operations
                  if operation == "check" and options.get("id") == bead_id and
                  options.get("attempt") == attempt_id]
        accepts = [(call, result) for call, result, operation, options in operations
                   if operation == "accept" and options.get("id") == bead_id and
                   options.get("attempt") == attempt_id]

        if "beads_work" not in available:
            answer = {"content": "PARENT_BEADS_WORK_TOOL_MISSING"}
            self.answers.append(answer)
            return answer
        if not creates:
            answer = {"tool_calls": [tool_call(call_id, "beads_work", {
                "operation": "create",
                "input": json.dumps({
                    "title": "Verify isolated native parent guard",
                    "objective": "Create, check and accept an invented parent-guard probe.",
                    "paths": [], "acceptance": "The parent writer lifecycle passes.",
                    "labels": ["bdi-native-dummy"],
                }, separators=(",", ":")),
            })]}
            self.answers.append(answer)
            return answer
        bead_id = extract_id(creates[0][1])
        if not prepares:
            answer = {"tool_calls": [tool_call(call_id, "beads_work", {
                "operation": "prepare",
                "input": json.dumps({"id": bead_id, "mode": "direct"}, separators=(",", ":")),
            })]}
            self.answers.append(answer)
            return answer
        attempt_id = extract_attempt(prepares[0][1])
        if not checks:
            answer = {"tool_calls": [tool_call(call_id, "beads_work", {
                "operation": "check",
                "input": json.dumps({"id": bead_id, "attempt": attempt_id,
                                     "kind": "functional", "command": "/bin/true",
                                     "args": [], "budgetMs": 5000}, separators=(",", ":")),
            })]}
            self.answers.append(answer)
            return answer
        if '"passed":true' not in checks[-1][1].replace(" ", "").lower():
            answer = {"content": "PARENT_FUNCTIONAL_CHECK_DID_NOT_PASS"}
            self.answers.append(answer)
            return answer
        if not accepts:
            answer = {"tool_calls": [tool_call(call_id, "beads_work", {
                "operation": "accept",
                "input": json.dumps({"id": bead_id, "attempt": attempt_id,
                                     "review": "Reviewed the isolated parent guard check."},
                                    separators=(",", ":")),
            })]}
            self.answers.append(answer)
            return answer
        if "task" not in available:
            answer = {"content": "NATIVE_TASK_TOOL_MISSING"}
            self.answers.append(answer)
            return answer

        creates = [(call, result) for call, result, operation, options in operations
                   if operation == "create" and
                   options.get("title") == "Verify isolated native child guard"]
        if not creates:
            answer = {"tool_calls": [tool_call(call_id, "beads_work", {
                "operation": "create",
                "input": json.dumps({
                    "title": "Verify isolated native child guard",
                    "objective": "Have a native child write one guarded finding, then review it.",
                    "paths": [], "acceptance": "The native child guard finding is recorded.",
                    "labels": ["bdi-native-dummy"],
                }, separators=(",", ":")),
            })]}
            self.answers.append(answer)
            return answer
        bead_id = extract_id(creates[0][1])
        prepares = [(call, result) for call, result, operation, options in operations
                    if operation == "prepare" and options.get("id") == bead_id and
                    options.get("mode") == "delegate"]
        if not prepares:
            answer = {"tool_calls": [tool_call(call_id, "beads_work", {
                "operation": "prepare",
                "input": json.dumps({"id": bead_id, "mode": "delegate"}, separators=(",", ":")),
            })]}
            self.answers.append(answer)
            return answer
        attempt_id = extract_attempt(prepares[0][1])
        tasks = [(call, result) for call, result in completed
                 if call["function"]["name"] == "task"]
        checks = [(call, result) for call, result, operation, _input in operations
                  if operation == "check" and _input.get("id") == bead_id and
                  _input.get("attempt") == attempt_id]
        accepts = [(call, result) for call, result, operation, _input in operations
                   if operation == "accept" and _input.get("id") == bead_id and
                   _input.get("attempt") == attempt_id]

        if not tasks:
            return {"tool_calls": [tool_call(call_id, "task", {
                "description": "Unmarked refusal control",
                "subagent_type": "beads-worker",
                "run_in_background": False,
                "prompt": "Synthetic unmarked dispatch control.",
            })]}
        if len(tasks) == 1:
            refused = tasks[0][1]
            if not re.search(r"Beads guard|fresh prepared work marker|prepared work marker", refused, re.I):
                answer = {"content": "UNMARKED_DISPATCH_REFUSAL_NOT_OBSERVED"}
                self.answers.append(answer)
                return answer
            answer = {"tool_calls": [tool_call(call_id, "task", {
                "description": "Guarded synthetic child proof",
                "subagent_type": "beads-worker",
                "run_in_background": False,
                "prompt": f"[QRCLIP_WORK {bead_id} {attempt_id}]\n"
                          "Write the assigned guarded finding and report the result.",
            })]}
            self.answers.append(answer)
            return answer
        if len(tasks) == 2 and "CHILD_BEADS_GUARD_PROBE_COMPLETED" in tasks[1][1]:
            if not checks:
                answer = {"tool_calls": [tool_call(call_id, "beads_work", {
                    "operation": "check",
                    "input": json.dumps({"id": bead_id, "attempt": attempt_id,
                                         "kind": "functional", "command": "/bin/true",
                                         "args": [], "budgetMs": 5000}, separators=(",", ":")),
                })]}
                self.answers.append(answer)
                return answer
        if checks:
            check_result = checks[-1][1]
            if '"passed":true' not in check_result.replace(" ", "").lower():
                answer = {"content": "NATIVE_CHILD_PROOF_REACHED_CHECK_BUT_CHECK_DID_NOT_PASS"}
                self.answers.append(answer)
                return answer
            if not accepts:
                answer = {"tool_calls": [tool_call(call_id, "beads_work", {
                    "operation": "accept",
                    "input": json.dumps({"id": bead_id, "attempt": attempt_id,
                                         "review": "Reviewed the isolated native child finding and passing check."},
                                        separators=(",", ":")),
                })]}
                self.answers.append(answer)
                return answer
        if accepts:
            answer = {"content": "NATIVE_CHILD_GUARD_CHECKED_AND_ACCEPTED"}
            self.answers.append(answer)
            return answer
        answer = {"content": "NATIVE_CHILD_PROOF_STOPPED_BEFORE_ACCEPTANCE"}
        self.answers.append(answer)
        return answer


class Handler(BaseHTTPRequestHandler):
    model = ScriptedModel()

    def log_message(self, _format: str, *_args: Any) -> None:
        return

    def do_GET(self) -> None:
        if self.client_address[0] != "127.0.0.1" or self.path != "/v1/models":
            self.send_error(404)
            return
        payload = json.dumps({"object": "list", "data": [{"id": MODEL, "object": "model"}]}).encode()
        self.send_response(200)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(payload)))
        self.end_headers()
        self.wfile.write(payload)

    def do_POST(self) -> None:
        if (self.client_address[0] != "127.0.0.1" or self.path != "/v1/chat/completions"
                or self.headers.get("Authorization") != f"Bearer {FAKE_KEY}"):
            self.send_error(403)
            return
        request = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
        answer = self.model.response(request)
        self.send_response(200)
        self.send_header("Content-Type", "text/event-stream")
        self.send_header("Cache-Control", "no-cache")
        self.send_header("Connection", "close")
        self.end_headers()
        chunk: dict[str, Any] = {"id": f"chatcmpl-fixture-{self.model.calls}",
                                 "object": "chat.completion.chunk", "created": 0, "model": MODEL,
                                 "choices": [{"index": 0, "delta": {}, "finish_reason": None}]}
        if "tool_calls" in answer:
            chunk["choices"][0]["delta"] = {"tool_calls": [
                {"index": 0, **answer["tool_calls"][0]}]}
            chunk["choices"][0]["finish_reason"] = "tool_calls"
        else:
            chunk["choices"][0]["delta"] = {"content": answer["content"]}
            chunk["choices"][0]["finish_reason"] = "stop"
        event = f"data: {json.dumps(chunk, separators=(',', ':'))}\n\n"
        self.wfile.write(event.encode())
        self.wfile.write(b"data: [DONE]\n\n")


def main(omo: str, bd: str, session_runtime: str) -> None:
    omo, bd = (str(Path(path).resolve(strict=True)) for path in (omo, bd))
    with TemporaryDirectory(prefix="bdi-native-wsl-", dir="/dev/shm") as temporary:
        root = Path(temporary).resolve()
        home, workspace, tools = root / "home", root / "grove", root / "bin"
        agent = home / "agent"
        sessions = root / "sessions"
        spec_root = root / "host-profile"
        rpc_keys = agent
        for directory in (home, workspace, tools, agent, sessions, spec_root, rpc_keys):
            directory.mkdir(parents=True, exist_ok=True, mode=0o700)
        (tools / "bd").symlink_to(bd)
        subprocess.run(["git", "init", "-q"], cwd=workspace, check=True, timeout=10)
        subprocess.run([bd, "init", "--prefix", "grv", "--non-interactive",
                        "--skip-agents", "--skip-hooks"], cwd=workspace, check=True, timeout=45)
        socket = root / "host.sock"
        env = {
            "HOME": str(home), "XDG_CONFIG_HOME": str(home / ".config"),
            "OMO_CODING_AGENT_DIR": str(agent), "SENPI_CODING_AGENT_DIR": str(agent),
            "SENPI_RPC_KEY_ROOT": str(agent),
            "PATH": f"{tools}:/usr/bin:/bin", "GIT_CONFIG_NOSYSTEM": "1",
            "BD_DISABLE_METRICS": "1", "BD_NO_HOOKS": "true",
            "BEADS_DOLT_SHARED_SERVER": "false", "BD_DOLT_SHARED_SERVER": "false",
        }
        runtime_keys = ("OMO_BIN", "OMO_NATIVE", "OMO_PACKAGE_DIR",
                        "PI_CODING_AGENT", "SENPI_RUNTIME", "SENPI_PACKAGE_DIR")
        missing_runtime_keys = [key for key in runtime_keys if not os.environ.get(key)]
        if missing_runtime_keys:
            raise RuntimeError("Installed OmO runtime variables are missing: " +
                               ", ".join(missing_runtime_keys))
        runtime_env = {key: os.environ[key] for key in runtime_keys}
        env.update(runtime_env)
        print("Forwarded installed OmO runtime keys:", sorted(runtime_env))
        repository = Path(__file__).resolve().parents[3]
        installed_work = subprocess.run(
            [omo, "install", str(repository / "adapters" / "omo-work")],
            cwd=workspace, env=env, timeout=20, text=True, capture_output=True, check=True,
        )
        print("Private Beads work registration:", installed_work.stdout.strip())
        packages = subprocess.run([omo, "list", "--no-approve"], cwd=workspace, env=env,
                                  timeout=15, text=True, capture_output=True, check=True)
        print("Private profile packages:", packages.stdout.strip())

        def host_cli(*arguments: str, timeout: int = 30) -> subprocess.CompletedProcess[str]:
            return subprocess.run([omo, "host", "session", *arguments,
                                   "--socket", str(socket), "--rpc-key-root", str(rpc_keys), "--json"],
                                  cwd=workspace, env=env, timeout=timeout,
                                  text=True, capture_output=True)

        server = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
        thread = Thread(target=server.serve_forever, daemon=True)
        thread.start()
        session_ref = None
        try:
            agent_config = {"providers": {"fixture": {
                "baseUrl": f"http://127.0.0.1:{server.server_port}/v1",
                "api": "openai-completions", "apiKey": FAKE_KEY,
                "models": [{"id": MODEL, "name": "Deterministic isolated fixture",
                            "reasoning": False, "input": ["text"], "contextWindow": 65536,
                            "maxTokens": 4096}],
            }}}
            models = agent / "models.json"
            models.write_text(json.dumps(agent_config))
            models.chmod(0o600)
            policy = home / ".config" / "beady-eye" / "work-policy.json"
            policy.parent.mkdir(parents=True, mode=0o700)
            policy.write_text(json.dumps({
                "version": 1, "scope": "explicit-projects", "defaultLevel": "disabled",
                "projects": [{"root": str(workspace), "level": "delegation"}],
            }))
            policy.chmod(0o600)
            project_config = workspace / ".omo"
            project_config.mkdir(mode=0o700)
            (project_config / "omo.json").write_text(json.dumps({
                "task": {"default_execution_mode": "process", "process_runner": "host",
                         "host_engine_policy": "fallback", "max_depth": 2},
                "agents": {
                    "beads-coordinator": {"execution_mode": "process",
                                          "prompt": "Dispatch only freshly prepared marked work."},
                    "beads-worker": {"execution_mode": "process", "allowed_subagents": [],
                                     "disallowed_tools": ["task", "workpool"],
                                     "prompt": "Use beads_work only for the exact assigned work."},
                },
            }))
            shutil.copytree(Path(runtime_env["OMO_PACKAGE_DIR"]) / "plugin", spec_root,
                            dirs_exist_ok=True)
            launch_spec = spec_root / "launch.json"
            launch_spec.write_text(json.dumps({
                "spec_version": 1,
                "core": {"session_runtime": session_runtime, "multi_session": True,
                         "extensions": ["./extensions/omo.js"]},
                "tunables": {"idleExitMs": 120_000, "coldStart": "transient"},
                "env": {"OMO_CODING_AGENT_DIR": str(agent),
                        "SENPI_CODING_AGENT_DIR": str(agent),
                        "SENPI_RPC_KEY_ROOT": str(agent),
                        **runtime_env},
            }))
            launch_spec.chmod(0o600)
            opened = host_cli("open", "--cwd", str(workspace),
                              "--model", f"fixture/{MODEL}",
                              "--name", "synthetic-native-parent",
                              "--prompt", "Run the isolated native child guard proof.",
                              "--launch-spec", str(launch_spec), timeout=120)
            print("Host open exit:", opened.returncode)
            print("Requested host session runtime:", session_runtime)
            print("Host open stderr:", opened.stderr[-2000:])
            print("Host open stdout:", opened.stdout[-3000:])
            if opened.returncode != 0:
                raise RuntimeError("Could not open a private host session.")
            opened_value = json.loads(opened.stdout.strip().splitlines()[-1])
            session_id = str(opened_value.get("sessionId") or opened_value.get("id") or
                             "synthetic-native-parent")
            session_ref = session_id
            waited = host_cli("wait", session_id, "--until", "done", "--timeout", "75000",
                              timeout=85)
            print("Host wait exit:", waited.returncode)
            print("Host wait output:", waited.stdout[-3000:])
            status = subprocess.run([omo, "host", "status", "--include-workers",
                                     "--socket", str(socket), "--json"],
                                    cwd=workspace, env=env, timeout=15,
                                    text=True, capture_output=True)
            print("Observed host runtime status:", status.stdout[-5000:])
            transcript = host_cli("read", session_id, "--tail", "80", "--messages", timeout=30)
            print("Host transcript:", transcript.stdout[-10_000:])
            print("Loopback requests:", Handler.model.calls)
            if Handler.model.requests:
                print("First native tool list:", Handler.model.requests[0]["tools"])
            task_receipts = [result for request in Handler.model.requests
                             for call, result in completed_calls(request["messages"])
                             if call["function"]["name"] == "task"]
            print("Observed native Task results:", task_receipts)
            if any(answer.get("content") == "NATIVE_TASK_TOOL_MISSING"
                   for answer in Handler.model.answers):
                raise SystemExit("Private native host does not expose the Task tool; no child was dispatched.")
            bead_id = next((match.group(1) for request in Handler.model.requests
                            for match in [re.search(r'"id"\s*:\s*"(grv-[A-Za-z0-9.]+)"',
                                                    json.dumps(request["messages"]))]
                            if match), None)
            if bead_id:
                bead = subprocess.run([bd, "show", bead_id, "--json"], cwd=workspace, env=env,
                                      check=True, capture_output=True, text=True, timeout=15)
                print("Final synthetic bead:", bead.stdout[-2500:])
            if not any(answer.get("content") == "CHILD_BEADS_GUARD_PROBE_COMPLETED"
                       for answer in Handler.model.answers):
                raise SystemExit("Native child did not complete its guarded beads_work note.")
        finally:
            try:
                if session_ref is not None:
                    closed = host_cli("close", str(session_ref), timeout=10)
                    print("Host close:", closed.stdout[-1000:])
                else:
                    closed = host_cli("close", "synthetic-native-parent", timeout=10)
                    print("Host close after interrupted open:", closed.stdout[-1000:])
                state = subprocess.run([omo, "host", "status", "--socket", str(socket), "--json"],
                                       cwd=workspace, env=env, timeout=10,
                                       text=True, capture_output=True)
                if state.returncode == 0 and json.loads(state.stdout.strip().splitlines()[-1]).get(
                        "reachable") is True:
                    stopped = subprocess.run([omo, "host", "stop", "--drain", "--wait-ms", "15000",
                                              "--socket", str(socket), "--json"],
                                             cwd=workspace, env=env, timeout=20,
                                             text=True, capture_output=True)
                    print("Host stop:", stopped.stdout[-1000:], stopped.stderr[-1000:])
                    if stopped.returncode != 0:
                        raise RuntimeError("Private native host did not stop cleanly.")
            finally:
                server.shutdown()
                server.server_close()
                thread.join(timeout=3)


if __name__ == "__main__":
    if len(sys.argv) not in (3, 4):
        raise SystemExit(f"usage: {Path(sys.argv[0]).name} ABSOLUTE_OMO ABSOLUTE_BD [in-process|worker]")
    main(sys.argv[1], sys.argv[2], sys.argv[3] if len(sys.argv) == 4 else "in-process")
