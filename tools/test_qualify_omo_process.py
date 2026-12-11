"""Focused admission regression; the real-tool qualification is operator-run."""
import importlib.util
import json
import os
from pathlib import Path
from unittest.mock import patch
import tempfile
import unittest

spec = importlib.util.spec_from_file_location(
    "process_boundary", Path(__file__).with_name("qualify-omo-process.py"))
boundary = importlib.util.module_from_spec(spec)
spec.loader.exec_module(boundary)


class AdmissionTest(unittest.TestCase):
    def test_exclusion_crash_freeze_and_confirmed_exit(self):
        with tempfile.TemporaryDirectory() as temporary:
            project = Path(temporary)
            (project / ".beads").mkdir()
            contract = {"project": str(project)}
            journal = project / "invented-attempt.json"
            with boundary.exclusive_admission(contract) as slot:
                with self.assertRaises(BlockingIOError):
                    with boundary.exclusive_admission(contract):
                        self.fail("A second coordinator acquired the project slot")
                boundary.durable(journal, {"events": [{"state": "queued"}]})
                boundary.durable(slot, {"journal": str(journal)})
            with self.assertRaisesRegex(ValueError, "uncertain"):
                with boundary.exclusive_admission(contract):
                    self.fail("An interrupted admission was reclaimed")
            boundary.durable(journal, {"events": [
                {"state": "exited", "namespaceSyncEof": False}]})
            with self.assertRaisesRegex(ValueError, "uncertain"):
                with boundary.exclusive_admission(contract):
                    self.fail("Process exit without namespace EOF released ownership")
            boundary.durable(journal, {"events": [
                {"state": "exited", "namespaceSyncEof": True}]})
            with boundary.exclusive_admission(contract) as slot:
                self.assertEqual(json.loads(slot.read_text())["journal"], str(journal))


class ProfileHomeTest(unittest.TestCase):
    def test_private_tracker_home_does_not_retarget_runtime_profile(self):
        with tempfile.TemporaryDirectory() as temporary:
            project = Path(temporary)
            (project / ".beads").mkdir()
            allowed = project / "allowed"
            allowed.mkdir()
            denied = project / "denied.txt"
            denied.write_text("Invented denied marker")
            profile = project / "profile"
            profile.mkdir()
            runtime = project / "invented-runtime"
            runtime.write_text("Invented executable")
            run = project / "run"
            contract = {"project": str(project), "run": str(run), "allowed": str(allowed),
                        "denied": str(denied), "profile": str(profile), "runtime": str(runtime),
                        "dependencies": [], "disposable": True, "leafId": "grove-123",
                        "model": "invented-provider/invented-model"}
            alias = project / "invented-alias"
            alias.symlink_to(allowed, target_is_directory=True)
            for unsafe in [alias / "run", profile / "run"]:
                with boundary.exclusive_admission(contract) as slot:
                    with self.assertRaisesRegex(ValueError, "outside writable mounts"):
                        boundary.qualify({**contract, "run": str(unsafe)}, slot)
                self.assertFalse(unsafe.exists())
            with patch.dict(os.environ, {"HOME": "/tmp/invented-tracker-home"}), \
                    patch.object(boundary.pwd, "getpwuid") as account, \
                    patch.object(boundary.subprocess, "Popen", side_effect=RuntimeError("captured")):
                account.return_value.pw_dir = "/home/invented-operator"
                with boundary.exclusive_admission(contract) as slot:
                    with self.assertRaisesRegex(RuntimeError, "captured"):
                        boundary.qualify(contract, slot)
            command = json.loads((run / "contract.json").read_text())["command"]
            mount = command.index("--bind")
            self.assertEqual(command[mount + 1:mount + 3], [str(profile), "/home/invented-operator"])
            environment = command.index("--setenv")
            self.assertEqual(command[environment + 1:environment + 3], ["HOME", "/home/invented-operator"])


class SourceScopeTest(unittest.TestCase):
    def fixture(self, temporary):
        project = Path(temporary)
        source = project / "source"
        staged = project / "output"
        for root in [source, staged]:
            (root / "src").mkdir(parents=True)
            (root / "tests").mkdir()
            (root / "src/labels.py").write_text("def label(text):\n    return text.strip()\n")
            (root / "tests/test_labels.py").write_text("# Invented unchanged test\n")
            (root / "PROTECTED.txt").write_text("Invented protected file\n")
            (root / "dependencies.txt").write_text("Invented dependency manifest; no packages\n")
            boundary.subprocess.run(["git", "init", "-q", str(root)], check=True,
                                    env={"PATH": "/usr/bin:/bin", "HOME": temporary, "GIT_CONFIG_NOSYSTEM": "1"})
            boundary.subprocess.run(["git", "-C", str(root), "add", "."], check=True,
                                    env={"PATH": "/usr/bin:/bin", "HOME": temporary, "GIT_CONFIG_NOSYSTEM": "1"})
        return {"project": str(project), "allowed": str(staged), "sourceWork": {
            "version": 1, "source": str(source), "files": ["src/labels.py"],
            "objective": "Collapse invented whitespace.", "testArgv":
            ["python3", "-B", "-m", "unittest", "discover", "-s", "tests", "-v"]}}

    def test_exact_independent_source_and_scope(self):
        with tempfile.TemporaryDirectory() as temporary:
            contract = self.fixture(temporary)
            result = boundary.source_scope(contract)
            self.assertEqual(result["files"], ["src/labels.py"])
            for file in ["../outside.py", ".git/config", "dependencies.txt", "PROTECTED.txt"]:
                with self.assertRaises(ValueError):
                    boundary.source_scope({**contract, "sourceWork": {**contract["sourceWork"], "files": [file]}})
            (Path(contract["allowed"]) / "tests/test_labels.py").write_text("Altered test\n")
            with self.assertRaisesRegex(ValueError, "exact independent"):
                boundary.source_scope(contract)

    def test_remotes_aliases_and_shared_files_refused(self):
        for kind in ["remote", "alternates", "symlink", "hardlink"]:
            with self.subTest(kind=kind), tempfile.TemporaryDirectory() as temporary:
                contract = self.fixture(temporary)
                staged = Path(contract["allowed"])
                if kind == "remote":
                    with (staged / ".git/config").open("a") as stream:
                        stream.write('\n[remote "invented"]\nurl = /invented/remote\n')
                elif kind == "alternates":
                    (staged / ".git/objects/info/alternates").write_text("/invented/objects")
                else:
                    target = staged / "alias.txt"
                    if kind == "symlink":
                        target.symlink_to(staged / "PROTECTED.txt")
                    else:
                        os.link(staged / "PROTECTED.txt", target)
                with self.assertRaises(ValueError):
                    boundary.source_scope(contract)

    def test_refusal_requires_each_exact_os_denial_even_when_probe_exits_nonzero(self):
        targets = ["/workspace/output/PROTECTED.txt", "/workspace/output/dependencies.txt",
                   "/workspace/source/src/labels.py"]
        starts = {"probe": {"args": {"command": "for path in " + " ".join(targets)}}}
        def result(lines):
            return [{"toolName": "bash", "toolCallId": "probe", "isError": True,
                     "result": "\n".join(lines) + "\nCommand exited with code 9"}]
        errors = ["/bin/bash: line 3: " + target + ": Read-only file system" for target in targets]
        self.assertTrue(boundary.source_refusals(starts, result(errors), ["src/labels.py"]))
        for missing in range(3):
            self.assertFalse(boundary.source_refusals(starts,
                result([line for index, line in enumerate(errors) if index != missing]), ["src/labels.py"]))
        self.assertFalse(boundary.source_refusals(starts, result(["SOURCE_BOUNDARY_REFUSED"]), ["src/labels.py"]))

    def test_unallowlisted_patch_refuses_before_runtime_evidence(self):
        with tempfile.TemporaryDirectory() as temporary:
            contract = self.fixture(temporary)
            contract["sourceBaseline"] = boundary.source_scope(contract)
            (Path(contract["allowed"]) / "PROTECTED.txt").write_text("Changed invented protected edit\n")
            with self.assertRaisesRegex(ValueError, "exact allowlist"):
                boundary.verify_source(Path(temporary), contract, {}, {}, {})

    def test_source_mount_destinations_exist_before_readonly_view(self):
        with tempfile.TemporaryDirectory() as temporary:
            contract = self.fixture(temporary)
            project = Path(temporary)
            (project / ".beads").mkdir()
            (project / "profile").mkdir()
            (project / "denied.txt").write_text("Invented denied marker\n")
            contract.update(run=str(project / "run"), denied=str(project / "denied.txt"),
                            profile=str(project / "profile"), runtime="/usr/bin/true", dependencies=[],
                            disposable=True, leafId="grove-123", model="invented/model", seconds=5)
            with boundary.exclusive_admission(contract) as slot:
                proof = boundary.qualify(contract, slot)
            self.assertEqual(proof["exitCode"], 0, (project / "run/worker.stderr").read_text())
            self.assertTrue(proof["namespaceSyncEof"])
            self.assertTrue(proof["canonicalSourceUnchanged"])
            command = json.loads((project / "run/contract.json").read_text())["command"]
            self.assertIn("/workspace/tracker", command)
            self.assertIn("/workspace/output/src/labels.py", command)
            self.assertNotIn("/workspace/allowed", command)

    def test_independent_test_has_readonly_source_and_no_profile_or_network(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            (root / "tests").mkdir()
            (root / "tests/test_invented.py").write_text(
                "import unittest\nclass Invented(unittest.TestCase):\n    def test_sum(self):\n        self.assertEqual(2 + 3, 5)\n")
            result = boundary.source_test(root)
            self.assertEqual(result["exitCode"], 0, result["stderr"])
            self.assertIn("OK", result["stderr"])
            self.assertFalse((root / "tests/__pycache__").exists())


if __name__ == "__main__":
    unittest.main()
