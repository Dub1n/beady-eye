"""Credential-free native startup and ownership test: direct-native.py OMO BD [BDI]."""

import json
from pathlib import Path
import shutil
import subprocess
import sys
from tempfile import TemporaryDirectory


def main(omo: str, bd: str, bdi: str | None = None) -> None:
    omo, bd = (Path(binary).resolve(strict=True) for binary in (omo, bd))
    entry = Path(__file__).resolve().parents[1] / "direct.mjs"
    # The tracker can use tmpfs for speed; the installed executable cannot
    # live on a noexec tracker mount such as /dev/shm.
    with (TemporaryDirectory(prefix="bdi-omo-native-") as temporary,
          TemporaryDirectory(prefix="bdi-policy-install-", dir="/tmp") as install_parent):
        root = Path(temporary).resolve()
        home = root / "home"
        workspace = root / "grove"
        policy = home / ".config/beady-eye/work-policy.json"
        probe = root / "probe.mjs"
        output = root / "probe.json"
        tools = root / "bin"
        workspace.mkdir()
        tools.mkdir()
        (tools / "bd").symlink_to(bd)
        policy.parent.mkdir(parents=True)
        env = {
            "HOME": str(home), "XDG_CONFIG_HOME": str(home / ".config"),
            "OMO_CODING_AGENT_DIR": str(home / "agent"),
            "SENPI_CODING_AGENT_DIR": str(home / "agent"),
            "PATH": f"{tools}:/usr/bin:/bin", "GIT_CONFIG_NOSYSTEM": "1",
            "BD_DISABLE_METRICS": "1", "BD_NO_HOOKS": "true",
            "BEADS_DOLT_SHARED_SERVER": "false", "BD_DOLT_SHARED_SERVER": "false",
            "BDI_NATIVE_FIXTURE_OUTPUT": str(output),
        }

        def run(argv, **kwargs):
            return subprocess.run(argv, cwd=workspace, env=env, timeout=45,
                                  text=True, capture_output=True, **kwargs)

        run(["git", "init", "-q"], check=True)
        run([bd, "init", "--prefix", "grv", "--non-interactive",
             "--skip-agents", "--skip-hooks"], check=True)
        policy.write_text(json.dumps({
            "version": 1, "scope": "explicit-projects", "defaultLevel": "disabled",
            "projects": [{"root": str(workspace), "level": "delegation"}],
        }))
        if bdi is not None:
            node = shutil.which("node")
            if node is None:
                raise RuntimeError("The installed-policy lifecycle requires native Node on PATH.")
            (tools / "node").symlink_to(Path(node).resolve(strict=True))
            blocked_tools = root / "blocked-bin"
            blocked_tools.mkdir()
            (blocked_tools / "bd").symlink_to(bd)
            (blocked_tools / "git").symlink_to(Path("/usr/bin/git"))
            (blocked_tools / "node").write_text("intentionally not executable\n")
            package = Path(__file__).resolve().parents[3] / "packages/beads-work"
            installed = Path(install_parent) / "beads-work"
            shutil.copytree(package, installed, ignore=shutil.ignore_patterns("test"))
            (installed / "cli.mjs").chmod(0o755)
            sessions = root / "sessions"
            tasks = root / "tasks"
            sessions.mkdir()
            tasks.mkdir()
            config = root / "bdi.toml"
            config.write_text(f"""[[projects]]
name = "grove"
path = {json.dumps(str(workspace))}

[omo.grove]
task_directory = {json.dumps(str(tasks))}
session_directory = {json.dumps(str(sessions))}
work_policy_executable = {json.dumps(str(installed / "cli.mjs"))}
""")
            env.update({
                "BDI_OMO_GUARD_WORKSPACE": str(workspace),
                "BDI_NATIVE_FIXTURE_BDI": str(Path(bdi).resolve(strict=True)),
                "BDI_NATIVE_FIXTURE_CONFIG": str(config),
                "BDI_NATIVE_FIXTURE_BLOCKED_PATH": str(blocked_tools),
                "BDI_BEADS_LIFECYCLE_ARCHIVE": str(root / "lifecycle.jsonl"),
            })
            fixture = Path(__file__).with_name("direct-lifecycle.mjs").resolve()
            result = run([omo, "--offline", "--no-extensions", "--mode", "rpc",
                          "--session-dir", sessions, "-e", fixture],
                         input='{"id":"fixture","type":"get_state"}\n')
            errors = [line for line in result.stdout.splitlines()
                      if '"type":"extension_error"' in line]
            assert (result.returncode == 0 and output.exists()
                    and json.loads(output.read_text()) == "direct lifecycle passed"), (
                        errors or result.stdout, result.stderr)
            del env["BDI_OMO_GUARD_WORKSPACE"]
            output.unlink()
            print("Native OmO, real Beads and bdi: direct ownership lifecycle passed")
        # Startup observer only; the production guard and tool are not mocked.
        probe.write_text("""
import { writeFileSync } from "node:fs";
export default pi => pi.on("session_start", async (_event, ctx) => {
  writeFileSync(process.env.BDI_NATIVE_FIXTURE_OUTPUT, JSON.stringify({
    workTool: pi.getAllTools().some(tool => tool.name === "beads_work"),
    active: (await ctx.sessionManager.getFullBranch()).some(entry =>
      entry.customType === "qrclip-beads-active" &&
      entry.data?.session === ctx.sessionManager.getSessionId()),
  }));
});
""")
        flags = [omo, "--offline", "--no-session", "--no-extensions", "--mode", "rpc"]
        opted = ["-e", entry]
        for guarded in (False, True):
            if guarded:
                env["BDI_OMO_GUARD_WORKSPACE"] = str(workspace)
            result = run([*flags, *(opted if guarded else []), "-e", probe],
                         input='{"id":"fixture","type":"get_state"}\n')
            assert result.returncode == 0 and output.exists(), (result.stdout, result.stderr)
            assert json.loads(output.read_text()) == {"workTool": guarded, "active": guarded}
            assert ("BDI_BEADS_GUARD_READY v1" in result.stderr.splitlines()) == guarded
            output.unlink()
        policy.unlink()
        result = run([*flags, *opted, "-e", probe], input="")
        assert result.returncode == 1 and "BDI Beads guard:" in result.stderr, result.stderr
        assert not output.exists(), "A refused startup reached the later session hook"
        print("Native OmO: unflagged unchanged, opt-in tool and session binding active, missing policy refused")


if __name__ == "__main__":
    main(*sys.argv[1:])
