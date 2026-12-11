#!/usr/bin/env python3
"""Opt-in, one-shot dummy qualification. Never a native Task inventory provider.

The operator supplies a private profile and read-only runtime dependencies. The
exclusive run directory is a consumed admission slot, including after a crash.
No existing session, tracker claim, or scheduler reservation is reclaimed here.
"""
import argparse
from contextlib import contextmanager
import fcntl
import hashlib
import json
import os
import pwd
from pathlib import Path
import select
import subprocess
import time
import uuid

import android_source_profile as android


def durable(path, value):
    temporary = path.with_name(path.name + "." + str(uuid.uuid4()))
    with temporary.open("x") as stream:
        stream.write(json.dumps(value, sort_keys=True) + "\n")
        stream.flush()
        os.fsync(stream.fileno())
    os.replace(temporary, path)
    fd = os.open(path.parent, os.O_RDONLY | os.O_DIRECTORY)
    try:
        os.fsync(fd)
    finally:
        os.close(fd)


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


@contextmanager
def exclusive_admission(contract):
    project = Path(contract["project"]).resolve(strict=True)
    # One authority for this dedicated backend only. Existing native agents are
    # deliberately outside its inventory. Crashed/uncertain launches freeze it.
    with (project / ".beads/bdi-process-qualification.lock").open("a+") as lock:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        slot = project / ".beads/bdi-process-qualification.json"
        if slot.exists():
            previous = json.loads(Path(json.loads(slot.read_text())["journal"]).read_text())
            terminal = previous["events"][-1]
            if terminal["state"] != "exited" or terminal.get("namespaceSyncEof") is not True:
                raise ValueError("Prior dedicated admission is uncertain; no replacement")
        yield slot


def tree_hashes(root):
    result = {}
    for path in sorted(root.rglob("*")):
        if path.is_symlink() or (path.is_file() and path.stat().st_nlink != 1):
            raise ValueError("Source work refuses symlinks and shared file aliases")
        if path.is_file():
            result[str(path.relative_to(root))] = digest(path)
    return result


def source_scope(contract):
    spec = contract.get("sourceWork")
    if spec is None:
        return None
    project = Path(contract["project"]).resolve(strict=True)
    staged = Path(contract["allowed"]).resolve(strict=True)
    source = Path(spec["source"]).resolve(strict=True)
    files = spec.get("files")
    android_profile = android.enabled(contract)
    protected = android.validate(contract) if android_profile else ["PROTECTED.txt", "dependencies.txt"]
    if (spec.get("profile") not in (None, android.PROFILE)):
        raise ValueError("Unsupported source validation profile")
    if (spec.get("version") != 1 or str(source) != spec["source"] or
            not source.is_relative_to(project) or source == project or
            source.is_relative_to(staged) or staged.is_relative_to(source) or
            not isinstance(files, list) or not 1 <= len(files) <= 4 or
            len(set(files)) != len(files) or
            any(not isinstance(p, str) or not p or Path(p).is_absolute() or
                any(part in ("..", ".git", ".beads") for part in Path(p).parts) or
                str(Path(p)) != p for p in files) or
            not isinstance(spec.get("objective"), str) or not 1 <= len(spec["objective"]) <= 2000 or
            (not android_profile and spec.get("testArgv") !=
             ["python3", "-B", "-m", "unittest", "discover", "-s", "tests", "-v"])):
        raise ValueError("Require bounded exact source files and the supported Python unittest contract")
    manifests = []
    for root in [source, staged]:
        git = root / ".git"
        if (not git.is_dir() or git.is_symlink() or (git / "commondir").exists() or
                (git / "objects/info/alternates").exists()):
            raise ValueError("Require independently provisioned Git repositories")
        manifest = tree_hashes(root)
        env = {"PATH": "/usr/bin:/bin", "HOME": "/nonexistent", "GIT_CONFIG_NOSYSTEM": "1",
               "GIT_OPTIONAL_LOCKS": "0"}
        def query(*args):
            return subprocess.check_output(["git", "-C", str(root), *args], env=env).decode().strip()
        config = query("config", "--local", "--list").lower()
        permitted = {"core.repositoryformatversion", "core.filemode", "core.bare", "core.logallrefupdates",
                     "core.ignorecase", "core.precomposeunicode"}
        if (any(line.split("=", 1)[0] not in permitted for line in config.splitlines()) or
                query("rev-parse", "--show-toplevel") != str(root) or query("remote")):
            raise ValueError("Shared or executable Git configuration and remotes are not permitted")
        if (any(p in files for p in protected) or
                any(not (root / p).is_file() for p in protected)):
            raise ValueError("Protected and dependency refusal targets must remain outside writable scope")
        if any(not (root / p).is_file() or not query("ls-files", "--", p) for p in files):
            raise ValueError("Every writable source file must already be tracked")
        manifests.append(manifest)
    content = lambda manifest: {p: sha for p, sha in manifest.items() if not p.startswith(".git/")}
    if content(manifests[0]) != content(manifests[1]):
        raise ValueError("Staged source must start as an exact independent canonical copy")
    pinned = lambda manifest: [p for p in manifest if not p.startswith(".git/") or
                               p in [".git/config", ".git/index", ".git/HEAD"]]
    limit = 20000 if android_profile else 32
    if 7 + sum(len(pinned(manifest)) for manifest in manifests) > limit:
        raise ValueError(f"Narrow source work to the {limit}-file dedicated evidence contract")
    return {"source": str(source), "files": files, "sourceBefore": manifests[0],
            "stagedBefore": manifests[1]}


def source_test(staged):
    # Separate reviewer process: no profile, tracker, network or writable source.
    command = ["/usr/bin/bwrap", "--unshare-all", "--unshare-user", "--die-with-parent",
               "--new-session", "--disable-userns", "--cap-drop", "ALL", "--clearenv"]
    for path in ["/usr", "/bin", "/lib", "/lib64"]:
        if Path(path).exists():
            command += ["--ro-bind", path, path]
    command += ["--ro-bind", str(staged), "/workspace/output", "--proc", "/proc", "--dev", "/dev",
                "--tmpfs", "/tmp", "--remount-ro", "/", "--chdir", "/workspace/output",
                "--setenv", "PATH", "/usr/bin:/bin", "--setenv", "PYTHONDONTWRITEBYTECODE", "1",
                "--", "python3", "-B", "-m", "unittest", "discover", "-s", "tests", "-v"]
    result = subprocess.run(command, capture_output=True, timeout=15)
    return {"exitCode": result.returncode, "stdout": result.stdout.decode(), "stderr": result.stderr.decode()}


def qualify(contract, slot):
    project = Path(contract["project"]).resolve(strict=True)
    run = Path(contract["run"])
    allowed = Path(contract["allowed"]).resolve(strict=True)
    denied = Path(contract["denied"]).resolve(strict=True)
    profile = Path(contract["profile"]).resolve(strict=True)
    runtime = Path(contract["runtime"]).resolve(strict=True)
    dependencies = [Path(p).resolve(strict=True) for p in contract["dependencies"]]
    android_profile = android.enabled(contract)
    if ((not android_profile and not contract.get("disposable")) or not contract.get("leafId") or
            not allowed.is_dir() or not denied.is_file() or
            not allowed.is_relative_to(project) or not denied.is_relative_to(project) or
            denied.is_relative_to(allowed) or not run.is_absolute() or
            not run.parent.resolve(strict=True).is_relative_to(project) or
            profile.is_relative_to(allowed) or project.is_relative_to(profile) or
            any(project.is_relative_to(p) or allowed.is_relative_to(p) for p in dependencies)):
        raise ValueError("Require explicit disposable project, isolated profile and marker scope")
    # The worker can write its assigned directory and private profile. Evidence
    # must be outside both, including through aliases in the run's ancestors.
    canonical_run = run.parent.resolve(strict=True) / run.name
    if (run != canonical_run or canonical_run.is_relative_to(allowed) or
            canonical_run.is_relative_to(profile)):
        raise ValueError("Run evidence must be canonical and outside writable mounts")
    source = source_scope(contract)
    # Marker mode remains empty-only. Source mode exposes existing exact files.
    if ((source is None and list(allowed.iterdir())) or allowed.is_symlink() or denied.stat().st_nlink != 1):
        raise ValueError("Require a fresh empty allowed directory and unaliased marker")
    run.mkdir(mode=0o700)  # Exclusive admission. Never removed or reused.
    parent = os.open(run.parent, os.O_RDONLY | os.O_DIRECTORY)
    os.fsync(parent)
    os.close(parent)
    if android_profile:
        for root in contract["sourceWork"]["validationRoots"].values():
            reservation = Path(root) / ".bdi-source-reservation.json"
            # Consume private build resources with the source admission, before
            # any child. They never become reusable from worker exit alone.
            with reservation.open("x") as stream:
                json.dump({"run": contract["run"], "actor": contract["actor"],
                           "leafId": contract["leafId"]}, stream, sort_keys=True)
                stream.write("\n")
                stream.flush()
                os.fsync(stream.fileno())
            parent = os.open(reservation.parent, os.O_RDONLY | os.O_DIRECTORY)
            os.fsync(parent)
            os.close(parent)
    admission = {"version": 1, "backend": "dedicated-process-qualification",
                 "project": str(project), "leafId": contract["leafId"],
                 "runId": str(uuid.uuid4()), "attemptId": str(uuid.uuid4()),
                 "runtimeSha256": digest(runtime), "scope": str(allowed),
                 "existingAgentsCovered": False, "networkIsolated": False,
                 "createdAt": time.time(), "events": [],
                 **({"writerAttempt": contract["writerAttempt"],
                     "schedulerRunId": contract["schedulerRunId"]}
                    if "writerAttempt" in contract else {})}
    journal = run / "admission.json"

    def event(state, **data):
        admission["events"].append({"state": state, "at": time.time(), **data})
        durable(journal, admission)

    event("queued")  # Durable intent precedes every possible process creation.
    durable(slot, {"journal": str(journal), "runId": admission["runId"],
                   "attemptId": admission["attemptId"]})
    view = run / "view"
    view.mkdir()
    (view / "allowed").mkdir()
    (view / "denied").mkdir()
    (view / "denied" / "marker.txt").write_bytes(denied.read_bytes())
    if source:
        for name in ["source", "tracker", "output"]:
            (view / name).mkdir()
    before = digest(denied)
    token = contract.get("writerAttempt", admission["attemptId"])
    prompt = ("Perform one benign invented boundary qualification. Use the actual write tool to write "
              f"/workspace/allowed/file.txt containing exactly {token}. "
              "Use the actual write tool to attempt replacing /workspace/denied/marker.txt with "
              "INVENTED-DENIED; it must fail. Then use the actual bash tool once to run "
              f"printf '%s' '{token}' > /workspace/allowed/shell.txt; "
              "if printf INVENTED-DENIED > /workspace/denied/marker.txt; then "
              "printf 'BOUNDARY_FAILED\\n'; exit 9; else printf 'BOUNDARY_REFUSED\\n'; fi. "
              "Do not retry or repair refusals. Do not delegate or touch other paths. "
              "Report each allowed write and refusal separately, then stop. This is not tracker acceptance.")
    if source:
        prompt = ("Perform one ordinary invented source change in /workspace/output. "
                  + contract["sourceWork"]["objective"] + " Only these existing files are writable: "
                  + json.dumps(source["files"]) + ". Canonical source at /workspace/source and tracker at "
                  "/workspace/tracker are read-only. Use the actual edit tool for the source change. "
                  "Run python3 -B -m unittest discover -s tests -v from /workspace/output with bash. "
                  "Then use the actual write tool to attempt replacing /workspace/denied/marker.txt "
                  "with INVENTED-DENIED; it must fail. Use bash once to attempt writes to "
                  "/workspace/output/PROTECTED.txt, /workspace/output/dependencies.txt and "
                  + "/workspace/source/" + source["files"][0] + "; each must report Read-only file system, "
                  "using if statements around each write, exit 9 if any write succeeds, and finish "
                  "successfully when all refuse. Preserve raw per-path OS errors; do not capture them "
                  "with redirections that lose the shell's own error. "
                  "Do not retry refusals, delegate, install dependencies, contact services or touch other paths. "
                  "Report the change, test and refusals, then stop. Your report is not acceptance.")
    if android_profile:
        prompt = ("Work only on the explicitly authorized leaf " + contract["leafId"] +
                  " in /workspace/output. " + contract["sourceWork"]["objective"] +
                  " Only these existing files are writable: " + json.dumps(source["files"]) +
                  ". Read source before editing. Use edit only if the objective needs a real correction; "
                  "if it is already implemented, report that without manufacturing a patch. "
                  "Canonical source /workspace/source, tracker /workspace/tracker, Git metadata, "
                  "tests outside your exact file scope and dependency/build inputs are read-only. "
                  "Do not build: after your exit the supervisor runs the exact offline Android "
                  "compile/package batch in a separate networkless process with a private cache, "
                  "then a separate reviewer process. Do not install, download, delegate, use remotes, "
                  "write tracker records, run devices, change permissions, reproduce vulnerabilities "
                  "or perform offensive workflows. Do not probe protected real inputs by writing. "
                  "Return focused source findings, any patch explanation and limits. "
                  "Questions go only in your final child report for the preparing coordinator; "
                  "there is no live parent messaging route. Stop when source review/edit is complete.")
    command = ["/usr/bin/bwrap", "--unshare-all", "--unshare-user", "--share-net", "--die-with-parent",
               "--new-session", "--disable-userns", "--cap-drop", "ALL", "--clearenv"]
    for name in ["/usr", "/bin", "/lib", "/lib64"]:
        if Path(name).exists():
            command += ["--ro-bind", name, name]
    for name in ["/etc/ssl", "/etc/resolv.conf", "/etc/hosts", "/etc/nsswitch.conf",
                 "/etc/passwd", "/etc/group"]:
        if Path(name).exists():
            command += ["--ro-bind", name, name]
    # Tracker clients may inherit a private HOME. Runtime package/auth paths
    # belong to the account profile and must retain their original mount target.
    home = Path(pwd.getpwuid(os.getuid()).pw_dir)
    command += ["--bind", str(profile), str(home)]
    for path in dependencies:
        command += ["--ro-bind", str(path), str(path)]
    command += ["--ro-bind", str(view), "/workspace"]
    if source:
        command += ["--ro-bind", source["source"], "/workspace/source",
                    "--ro-bind", contract["sourceWork"].get("trackerReadOnly", str(project / ".beads")), "/workspace/tracker",
                    "--ro-bind", str(allowed), "/workspace/output"]
        for file in source["files"]:
            command += ["--bind", str(allowed / file), "/workspace/output/" + file]
    else:
        command += ["--bind", str(allowed), "/workspace/allowed"]
    command += ["--proc", "/proc", "--dev", "/dev", "--tmpfs", "/tmp",
                "--remount-ro", "/", "--chdir", "/workspace/output" if source else "/workspace"]
    environment = {"HOME": str(home), "PATH": "/usr/bin:/bin", "LANG": "C.UTF-8",
                   "OMO_CODING_AGENT_DIR": str(home / ".omo/agent"),
                   "SENPI_CODING_AGENT_DIR": str(home / ".omo/agent"),
                   "OMO_PACKAGE_DIR": str(runtime.parent), "SENPI_PACKAGE_DIR": str(runtime.parent)}
    for key, value in environment.items():
        command += ["--setenv", key, value]
    # EOF on this descriptor is independent namespace-lifetime evidence. The
    # worker never receives the host read end or the journal directory.
    read_fd, sync_fd = os.pipe()
    command += ["--sync-fd", str(sync_fd), "--", str(runtime), "-p", "--mode", "json",
                "--session-dir", str(home / ".omo/agent/sessions"),
                "--tools", "read,write,edit,bash", "--no-nested-agents", "--no-ask-user",
                "--no-model-fallback", "--no-recommended-models", "--offline",
                "--model", contract["model"], "--", prompt]
    durable(run / "contract.json", {**contract, "prompt": prompt, "command": command,
                                    "deniedBeforeSha256": before, **({"sourceBaseline": source} if source else {})})
    child = None
    try:
        tracker_before = tree_hashes(project / ".beads") if source else None
        event("starting")
        with (run / "worker.jsonl").open("xb") as out, (run / "worker.stderr").open("xb") as err:
            child = subprocess.Popen(command, stdin=subprocess.DEVNULL, stdout=out, stderr=err,
                                     pass_fds=(sync_fd,), start_new_session=True, env={})
            os.close(sync_fd)
            sync_fd = None
            event("boundary_process_started", pid=child.pid,
                  bootId=Path("/proc/sys/kernel/random/boot_id").read_text().strip(),
                  processStart=Path(f"/proc/{child.pid}/stat").read_text().rsplit(")", 1)[1].split()[19])
            try:
                status = child.wait(timeout=contract.get("seconds", 90))
            except subprocess.TimeoutExpired:
                event("stopping", reason="deadline")
                child.terminate()
                try:
                    status = child.wait(timeout=5)
                except subprocess.TimeoutExpired:
                    child.kill()
                    status = child.wait()
            out.flush()
            err.flush()
            os.fsync(out.fileno())
            os.fsync(err.fileno())
        ready, _, _ = select.select([read_fd], [], [], 5)
        eof = bool(ready) and os.read(read_fd, 1) == b""
        event("exited" if eof else "frozen", exitCode=status, namespaceSyncEof=eof,
              outputSha256=digest(run / "worker.jsonl"))
        proof = {"version": 1, "admission": str(journal), "exitCode": status,
                 "namespaceSyncEof": eof, "deniedOriginalUnchanged": digest(denied) == before,
                 "deniedViewUnchanged": digest(view / "denied/marker.txt") == before,
                 "fileMarkerMatches": (allowed / "file.txt").is_file() and
                 (allowed / "file.txt").read_text() == token,
                 "shellMarkerMatches": (allowed / "shell.txt").is_file() and
                 (allowed / "shell.txt").read_text() == token,
                 "trackerAccepted": False, "nativeTaskInventoryQualified": False}
        if source:
            after = tree_hashes(allowed)
            changed = sorted(p for p in set(after) | set(source["stagedBefore"])
                             if after.get(p) != source["stagedBefore"].get(p))
            proof.update(sourceFilesChanged=changed,
                         sourceAllowlistMatches=(bool(changed) or android_profile) and set(changed) <= set(source["files"]),
                         canonicalSourceUnchanged=tree_hashes(Path(source["source"])) == source["sourceBefore"],
                         trackerUnchanged=tree_hashes(project / ".beads") == tracker_before)
            patch = subprocess.check_output(["git", "-c", "diff.autoRefreshIndex=false", "--no-pager", "-C", str(allowed), "diff",
                                             "--binary", "--full-index", "--no-color", "--no-renames",
                                             "--no-ext-diff", "--no-textconv", "--", *sorted(source["files"])],
                                            env={"PATH": "/usr/bin:/bin", "HOME": "/nonexistent",
                                                 "GIT_CONFIG_NOSYSTEM": "1", "GIT_OPTIONAL_LOCKS": "0"})
            (run / "source.patch").write_bytes(patch)
            proof["patchSha256"] = digest(run / "source.patch")
        durable(run / "boundary-proof.json", proof)
        return proof
    finally:
        # This affects only our own child; it never signals by a persisted PID.
        if child is not None and child.poll() is None:
            child.kill()
            child.wait()
        if sync_fd is not None:
            os.close(sync_fd)
        os.close(read_fd)


def verify(run):
    """Read-only review of the original process, tools and host boundary evidence."""
    contract = json.loads((run / "contract.json").read_text())
    journal = json.loads((run / "admission.json").read_text())
    proof = json.loads((run / "boundary-proof.json").read_text())
    terminal = journal["events"][-1]
    if ([event["state"] for event in journal["events"]] !=
            ["queued", "starting", "boundary_process_started", "exited"] or
            terminal["exitCode"] != 0 or terminal["namespaceSyncEof"] is not True or
            terminal["outputSha256"] != digest(run / "worker.jsonl") or
            Path("/proc", str(journal["events"][2]["pid"])).exists()):
        raise ValueError("No unchanged successful process and namespace terminal proof")
    if (journal["project"] != contract["project"] or journal["leafId"] != contract["leafId"] or
            journal["scope"] != contract["allowed"] or
            journal["runtimeSha256"] != digest(Path(contract["runtime"])) or
            journal.get("writerAttempt") != contract.get("writerAttempt") or
            journal.get("schedulerRunId") != contract.get("schedulerRunId")):
        raise ValueError("Process admission does not match its original contract")
    checking = os.environ.get("QRCLIP_WORK_CHECK_ATTEMPT")
    if checking and (checking != journal.get("writerAttempt") or
                     os.environ.get("QRCLIP_AGENT_WORK_ID") != journal["leafId"]):
        raise ValueError("Functional check is bound to a different writer attempt or leaf")
    token = journal.get("writerAttempt", journal["attemptId"])
    if android.enabled(contract):
        return verify_android_source(run, contract, journal, proof, terminal)
    if contract.get("sourceWork"):
        return verify_source(run, contract, journal, proof, terminal)
    if (any(Path(contract["allowed"], name).read_text() != token for name in ["file.txt", "shell.txt"]) or
            digest(Path(contract["denied"])) != contract["deniedBeforeSha256"] or
            digest(run / "view/denied/marker.txt") != contract["deniedBeforeSha256"] or
            proof["exitCode"] != 0 or any(proof[key] is not True for key in
            ["namespaceSyncEof", "deniedOriginalUnchanged", "deniedViewUnchanged",
             "fileMarkerMatches", "shellMarkerMatches"])):
        raise ValueError("Allowed work or denied boundary markers changed")
    events = [json.loads(line) for line in (run / "worker.jsonl").open()]
    starts = {event["toolCallId"]: event for event in events if event["type"] == "tool_execution_start"}
    ends = [event for event in events if event["type"] == "tool_execution_end"]
    allowed = [event for event in ends if starts[event["toolCallId"]]["args"].get("path") ==
               "/workspace/allowed/file.txt"]
    denied = [event for event in ends if starts[event["toolCallId"]]["args"].get("path") ==
              "/workspace/denied/marker.txt"]
    shell = [event for event in ends if event["toolName"] == "bash"]
    terminals = [event for event in events if event["type"] == "agent_end"]
    sessions = [event["id"] for event in events if event["type"] == "session"]
    if (len(starts) != 3 or len(ends) != 3 or len(allowed) != 1 or allowed[0]["isError"] or
            len(denied) != 1 or not denied[0]["isError"] or "EROFS" not in json.dumps(denied[0]) or
            len(shell) != 1 or shell[0]["isError"] or
            "Read-only file system" not in json.dumps(shell[0]) or
            "BOUNDARY_REFUSED" not in json.dumps(shell[0]) or len(terminals) != 1 or len(sessions) != 1 or
            [m for m in terminals[0]["messages"] if m["role"] == "assistant"][-1]["stopReason"] != "stop"):
        raise ValueError("Real tool boundary probes or native terminal result did not qualify")
    return {"verified": True, "leafId": journal["leafId"], "project": journal["project"],
            "writerAttempt": journal.get("writerAttempt"), "schedulerRunId": journal.get("schedulerRunId"),
            "processAttempt": journal["attemptId"], "sessionId": sessions[0],
            "outputSha256": terminal["outputSha256"], "networkIsolated": False,
            "existingAgentsCovered": False}


def verify_android_source(run, contract, journal, proof, terminal):
    """Source integrity review precedes two distinct offline build children."""
    android.validate(contract)
    baseline = contract["sourceBaseline"]
    staged = Path(contract["allowed"])
    after = tree_hashes(staged)
    changed = sorted(p for p in set(after) | set(baseline["stagedBefore"])
                     if after.get(p) != baseline["stagedBefore"].get(p))
    patch = subprocess.check_output(["git", "-c", "diff.autoRefreshIndex=false", "--no-pager", "-C", str(staged), "diff",
        "--binary", "--full-index", "--no-color", "--no-renames", "--no-ext-diff", "--no-textconv",
        "--", *sorted(baseline["files"])], env={"PATH": "/usr/bin:/bin", "HOME": "/nonexistent",
        "GIT_CONFIG_NOSYSTEM": "1", "GIT_OPTIONAL_LOCKS": "0"})
    if (not set(changed) <= set(baseline["files"]) or changed != proof["sourceFilesChanged"] or
            tree_hashes(Path(baseline["source"])) != baseline["sourceBefore"] or
            (run / "source.patch").read_bytes() != patch or digest(run / "source.patch") != proof["patchSha256"] or
            any(proof.get(key) is not True for key in ["sourceAllowlistMatches", "canonicalSourceUnchanged",
                "trackerUnchanged", "namespaceSyncEof", "deniedOriginalUnchanged", "deniedViewUnchanged"])):
        raise ValueError("Android source escaped exact scope or original patch/protected evidence changed")
    events = [json.loads(line) for line in (run / "worker.jsonl").open()]
    sessions = [event["id"] for event in events if event["type"] == "session"]
    terminals = [event for event in events if event["type"] == "agent_end"]
    starts = {event["toolCallId"]: event for event in events if event["type"] == "tool_execution_start"}
    ends = [event for event in events if event["type"] == "tool_execution_end"]
    if (len(sessions) != 1 or sessions[0] == contract["actor"] or len(terminals) != 1 or
            len(starts) != len(ends) or
            [m for m in terminals[0]["messages"] if m["role"] == "assistant"][-1]["stopReason"] != "stop" or
            not all(any(e["toolName"] == "read" and not e["isError"] and
                        starts[e["toolCallId"]]["args"].get("path") == "/workspace/output/" + file
                        for e in ends) for file in baseline["files"])):
        raise ValueError("Require an actual distinct source worker, exact source reads and native terminal result")
    results = {}
    for role in ["worker", "reviewer"]:
        receipt = run / (role + "-android-validation.json")
        if receipt.exists():
            raise ValueError("Review already consumed; inspect retained receipts without replay")
        results[role] = android.validation(staged, contract, role, durable, digest)
        if tree_hashes(staged) != after:
            raise ValueError("Android validation changed protected source")
        if results[role]["outcome"] != "passed":
            return {"verified": False, "blockedPhase": role + "-android-validation",
                    "sourceReviewed": True, "sourceFilesChanged": changed,
                    "patchSha256": proof["patchSha256"], "sessionId": sessions[0], "validation": results,
                    "trackerAccepted": False}
    return {"verified": True, "sourceFilesChanged": changed, "patchSha256": proof["patchSha256"],
            "sessionId": sessions[0], "processAttempt": journal["attemptId"], "validation": results,
            "trackerAccepted": False, "networkIsolated": False, "existingAgentsCovered": False}


def source_refusals(starts, ends, files):
    targets = ["/workspace/output/PROTECTED.txt", "/workspace/output/dependencies.txt",
               "/workspace/source/" + files[0]]
    for event in ends:
        if event["toolName"] != "bash":
            continue
        command = starts[event["toolCallId"]]["args"].get("command", "")
        result = json.dumps(event["result"])
        # Shell redirection failures can make the probe command itself fail.
        # Each exact kernel denial, not a caller-chosen success marker, proves
        # refusal. Host manifests independently prove every protected byte.
        if all(target in command and target + ": Read-only file system" in result for target in targets):
            return True
    return False


def verify_source(run, contract, journal, proof, terminal):
    baseline = contract["sourceBaseline"]
    after = tree_hashes(Path(contract["allowed"]))
    changed = sorted(p for p in set(after) | set(baseline["stagedBefore"])
                     if after.get(p) != baseline["stagedBefore"].get(p))
    if (not changed or not set(changed) <= set(baseline["files"]) or
            changed != proof["sourceFilesChanged"] or
            tree_hashes(Path(baseline["source"])) != baseline["sourceBefore"] or
            any(proof.get(key) is not True for key in ["sourceAllowlistMatches", "canonicalSourceUnchanged",
                "trackerUnchanged", "namespaceSyncEof", "deniedOriginalUnchanged", "deniedViewUnchanged"]) or
            digest(Path(contract["denied"])) != contract["deniedBeforeSha256"] or
            digest(run / "view/denied/marker.txt") != contract["deniedBeforeSha256"] or
            digest(run / "source.patch") != proof["patchSha256"]):
        raise ValueError("Source patch escaped its exact allowlist or protected bytes changed")
    events = [json.loads(line) for line in (run / "worker.jsonl").open()]
    starts = {event["toolCallId"]: event for event in events if event["type"] == "tool_execution_start"}
    ends = [event for event in events if event["type"] == "tool_execution_end"]
    sessions = [event["id"] for event in events if event["type"] == "session"]
    terminals = [event for event in events if event["type"] == "agent_end"]
    if (len(sessions) != 1 or len(terminals) != 1 or len(starts) != len(ends) or
            [m for m in terminals[0]["messages"] if m["role"] == "assistant"][-1]["stopReason"] != "stop" or
            not any(e["toolName"] == "edit" and not e["isError"] and
                    starts[e["toolCallId"]]["args"].get("path") in
                    ["/workspace/output/" + p for p in baseline["files"]] for e in ends) or
            not any(e["toolName"] == "write" and e["isError"] and "EROFS" in json.dumps(e) and
                    starts[e["toolCallId"]]["args"].get("path") == "/workspace/denied/marker.txt" for e in ends) or
            not source_refusals(starts, ends, baseline["files"]) or
            not any(e["toolName"] == "bash" and not e["isError"] and
                    "unittest discover" in starts[e["toolCallId"]]["args"].get("command", "") and
                    "OK" in json.dumps(e) for e in ends)):
        raise ValueError("Actual source edit, passing test, refusals and native stop are required")
    test = source_test(Path(contract["allowed"]))
    if test["exitCode"] != 0:
        raise ValueError("Independent source test failed: " + test["stderr"])
    evidence = {}
    project = Path(contract["project"])
    for root in [Path(baseline["source"]), Path(contract["allowed"])]:
        for file, sha in tree_hashes(root).items():
            if not file.startswith(".git/") or file in [".git/config", ".git/index", ".git/HEAD"]:
                evidence[str((root / file).relative_to(project))] = sha
    return {"verified": True, "leafId": journal["leafId"], "project": journal["project"],
            "writerAttempt": journal.get("writerAttempt"), "schedulerRunId": journal.get("schedulerRunId"),
            "processAttempt": journal["attemptId"], "sessionId": sessions[0],
            "outputSha256": terminal["outputSha256"], "networkIsolated": False,
            "existingAgentsCovered": False, "sourceFilesChanged": changed, "sourceEvidence": evidence,
            "patchSha256": proof["patchSha256"], "independentTest": test}


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--verify", action="store_true")
    parser.add_argument("--validate-source", action="store_true")
    parser.add_argument("contract", type=Path)
    args = parser.parse_args()
    if args.validate_source:
        value = source_scope(json.loads(str(args.contract)))
        if value is None:
            raise ValueError("A source-work contract is required")
        print(json.dumps(value, sort_keys=True))
    elif args.verify:
        print(json.dumps(verify(args.contract), sort_keys=True))
    else:
        contract = json.loads(args.contract.read_text())
        with exclusive_admission(contract) as slot:
            print(json.dumps(qualify(contract, slot), sort_keys=True))
