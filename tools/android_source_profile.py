"""Explicit offline Android validation for the dedicated source supervisor.

No tracker writer or dependency provisioning lives here. Assets and private cache
copies must already exist. Build and review use separate networkless processes.
"""
import json
import os
from pathlib import Path
import re
import subprocess
import time
import uuid
import zipfile

PROFILE = "android-offline-v1"
FLAGS = ["--offline", "--no-daemon", "--max-workers=2",
         "-Dorg.gradle.java.installations.auto-download=false",
         "-Pandroid.builder.sdkDownload=false",
         "-PqrClipDeviceChecks=true", "-PqrClipNotificationCollisionFixture=true",
         ":app:compileDebugAndroidTestKotlin", ":app:assembleDebug", ":app:assembleDebugAndroidTest"]
OUTPUTS = ["android/.gradle", "android/.kotlin", "android/build",
           "android/device-checks/notification-collision/build"]


def enabled(contract):
    return contract.get("sourceWork", {}).get("profile") == PROFILE


def validate(contract):
    spec = contract["sourceWork"]
    project = Path(contract["project"]).resolve(strict=True)
    writable = [Path(contract["allowed"]).resolve(strict=True),
                Path(contract["profile"]).resolve(strict=True)]
    auth = spec.get("authorization", {})
    if (contract.get("disposable") is not False or not contract.get("actor") or
            auth != {"actor": contract["actor"], "leafId": contract.get("leafId"),
                     "files": spec.get("files"), "source": spec.get("source"),
                     "trackerReadOnly": spec.get("trackerReadOnly")} or
            contract.get("writerAttempt") or contract.get("schedulerRunId") or
            not isinstance(contract.get("seconds"), int) or not 1 <= contract["seconds"] <= 600):
        raise ValueError("Android work requires exact operator authorization without tracker writer authority")
    assets = spec.get("assets", {})
    if set(assets) != {"jdk", "sdk", "gradle"}:
        raise ValueError("Require explicit installed JDK, SDK and Gradle assets")
    for key, suffix in [("jdk", "bin/java"), ("sdk", "platforms/android-35/android.jar"),
                        ("gradle", "bin/gradle")]:
        path = Path(assets[key]).resolve(strict=True)
        if str(path) != assets[key] or not (path / suffix).is_file() or any(
                path.is_relative_to(p) or p.is_relative_to(path) for p in [project, *writable]):
            raise ValueError("Android assets must be existing read-only roots outside writable resources")
    if spec.get("testArgv") != [assets["gradle"] + "/bin/gradle", *FLAGS]:
        raise ValueError("Require the exact offline Android compile/package batch")
    if not isinstance(spec.get("testClass"), str) or not re.fullmatch(
            r"[A-Za-z_][A-Za-z0-9_]*(\.[A-Za-z_][A-Za-z0-9_]*)+", spec["testClass"]):
        raise ValueError("Require the exact instrumentation class to verify inside the test APK")
    protected = spec.get("protectedFiles")
    if (not isinstance(protected, list) or not 1 <= len(protected) <= 8 or
            len(set(protected)) != len(protected) or any(not isinstance(p, str) or
            str(Path(p)) != p or Path(p).is_absolute() or
            any(part in ("..", ".git", ".beads") for part in Path(p).parts) or
            p in spec["files"] for p in protected)):
        raise ValueError("Require exact unchanged protected build/dependency inputs")
    tracker = Path(spec["trackerReadOnly"]).resolve(strict=True)
    if str(tracker) != spec["trackerReadOnly"] or not tracker.is_dir() or any(
            tracker.is_relative_to(p) or p.is_relative_to(tracker) for p in writable):
        raise ValueError("Tracker must be canonical and disjoint from writable resources")
    runtimes = spec.get("validationRoots", {})
    if set(runtimes) != {"worker", "reviewer"}:
        raise ValueError("Require distinct private worker and reviewer build runtimes")
    build_path = spec.get("buildPath", "/workspace/output")
    if (not isinstance(build_path, str) or not Path(build_path).is_absolute() or
            str(Path(build_path)) != build_path or any(
                Path(build_path).is_relative_to(p) or p.is_relative_to(Path(build_path))
                for p in [project, *writable])):
        raise ValueError("Build source mount must be an explicit disjoint absolute path")
    file_assets = spec.get("fileAssets", [])
    if not isinstance(file_assets, list) or len(file_assets) > 8:
        raise ValueError("Require bounded exact existing read-only file assets")
    for name in file_assets:
        path = Path(name).resolve(strict=True)
        if str(path) != name or not path.is_file() or any(
                path.is_relative_to(p) or p.is_relative_to(path) for p in [project, *writable]):
            raise ValueError("File assets must be exact existing read-only files")
    roots = []
    for role in ["worker", "reviewer"]:
        root = Path(runtimes[role]).resolve(strict=True)
        if (str(root) != runtimes[role] or not root.is_relative_to(project) or
                any(root.is_relative_to(p) or p.is_relative_to(root) for p in
                    [*writable, *roots, Path(spec["source"]), tracker]) or
                not (root / "gradle").is_dir()):
            raise ValueError("Build runtimes must be independent private preprovisioned cache copies")
        reservation = root / ".bdi-source-reservation.json"
        if reservation.exists() and json.loads(reservation.read_text()) != {
                "run": contract["run"], "actor": contract["actor"], "leafId": contract["leafId"]}:
            raise ValueError("Private Android resources are already reserved by another consumed run")
        for path in root.rglob("*"):
            if path.is_symlink() or (path.is_file() and path.stat().st_nlink != 1):
                raise ValueError("Private Android runtime refuses shared file aliases")
        roots.append(root)
    run = Path(contract["run"])
    if any(run.is_relative_to(p) or p.is_relative_to(run) for p in roots):
        raise ValueError("Build runtime must not overlap durable evidence")
    return protected


def validation(staged, contract, role, durable, digest):
    """Actual build child; no inference profile, tracker, network or writable source."""
    spec = contract["sourceWork"]
    root = Path(spec["validationRoots"][role])
    run = Path(contract["run"])
    receipt = run / (role + "-android-validation.json")
    if receipt.exists():
        raise ValueError("Android validation receipt is consumed; never replay a build")
    command = ["/usr/bin/bwrap", "--unshare-all", "--unshare-user", "--die-with-parent",
               "--new-session", "--disable-userns", "--cap-drop", "ALL", "--clearenv",
               "--proc", "/proc", "--dev", "/dev", "--tmpfs", "/tmp"]
    for path in ["/usr", "/bin", "/lib", "/lib64"]:
        if Path(path).exists():
            command += ["--ro-bind", path, path]
    build_path = spec.get("buildPath", "/workspace/output")
    command += ["--ro-bind", str(staged), build_path]
    for path in [*spec["assets"].values(), *spec.get("fileAssets", [])]:
        command += ["--ro-bind", path, path]
    command += ["--bind", str(root), "/validation"]
    for index, output in enumerate(OUTPUTS):
        target = root / ("output-" + str(index))
        target.mkdir(exist_ok=True)
        command += ["--bind", str(target), build_path + "/" + output]
    environment = {"PATH": spec["assets"]["jdk"] + "/bin:/usr/bin:/bin",
                   "HOME": "/validation/home", "GRADLE_USER_HOME": "/validation/gradle",
                   "JAVA_HOME": spec["assets"]["jdk"], "ANDROID_HOME": spec["assets"]["sdk"],
                   "ANDROID_SDK_ROOT": spec["assets"]["sdk"], "LANG": "C.UTF-8",
                   "ANDROID_USER_HOME": "/validation/home/.android",
                   "JAVA_TOOL_OPTIONS": "-Duser.home=/validation/home"}
    (root / "home/.android").mkdir(parents=True, exist_ok=True)
    for key, value in environment.items():
        command += ["--setenv", key, value]
    command += ["--remount-ro", "/", "--chdir", build_path + "/android", "--", *spec["testArgv"]]
    state = {"version": 1, "role": role, "childId": str(uuid.uuid4()), "state": "queued",
             "leafId": contract["leafId"], "command": command, "startedAt": time.time(),
             "networkIsolated": True, "sourceWritable": False,
             "events": [{"state": "queued", "at": time.time()}]}
    durable(receipt, state)
    stdout = run / (role + "-android.stdout")
    stderr = run / (role + "-android.stderr")
    with stdout.open("xb") as out, stderr.open("xb") as err:
        with subprocess.Popen(command, stdin=subprocess.DEVNULL, stdout=out, stderr=err, env={},
                              start_new_session=True) as child:
            state.update(state="running", pid=child.pid)
            state["events"].append({"state": "running", "pid": child.pid, "at": time.time()})
            durable(receipt, state)
            try:
                status = child.wait(timeout=600)
                outcome = "passed" if status == 0 else "failed"
            except subprocess.TimeoutExpired:
                child.kill()
                status = child.wait()
                outcome = "timed-out"
        for stream in [out, err]:
            stream.flush()
            os.fsync(stream.fileno())
    # Namespace PID 1 exits with bubblewrap; its descendants cannot survive it.
    packages = [root / "output-3/app/outputs/apk/debug/app-debug.apk",
                root / "output-3/app/outputs/apk/androidTest/debug/app-debug-androidTest.apk"]
    artifacts = {str(p.relative_to(root)): digest(p) for p in packages if p.is_file()}
    packaged = False
    if status == 0 and all(p.is_file() for p in packages):
        descriptor = ("L" + spec["testClass"].replace(".", "/") + ";").encode("ascii")
        with zipfile.ZipFile(packages[1]) as archive:
            packaged = any(descriptor in archive.read(name) for name in archive.namelist()
                           if re.fullmatch(r"classes[0-9]*\.dex", name))
    state.update(state="exited", exitCode=status, outcome=outcome, endedAt=time.time(),
                 stdoutSha256=digest(stdout), stderrSha256=digest(stderr), artifacts=artifacts,
                 testClass=spec["testClass"], testClassPackaged=packaged)
    if status == 0 and len(artifacts) < 2:
        state.update(outcome="missing-packages")
    elif status == 0 and not packaged:
        state.update(outcome="missing-test-class")
    state["events"].append({"state": "exited", "exitCode": status, "at": time.time()})
    durable(receipt, state)
    return state
