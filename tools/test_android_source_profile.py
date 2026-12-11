"""Invented Android boundary data; these are not Android compiler results."""
import json
import os
from pathlib import Path
import tempfile
import unittest

import test_qualify_omo_process as process_tests
boundary = process_tests.boundary
import android_source_profile as android


class AndroidSourceTest(unittest.TestCase):
    def fixture(self, temporary):
        base = Path(temporary)
        project = base / "grove"
        project.mkdir()
        contract = process_tests.SourceScopeTest().fixture(str(project))
        (project / ".beads").mkdir()
        (project / "profile").mkdir()
        (project / "denied.txt").write_text("Invented protected marker\n")
        assets = {}
        for key, suffix in [("jdk", "bin/java"), ("sdk", "platforms/android-35/android.jar"),
                            ("gradle", "bin/gradle")]:
            root = base / key
            path = root / suffix
            path.parent.mkdir(parents=True)
            path.write_text("Invented installed asset\n")
            assets[key] = str(root)
        # A deliberately failing invented launcher proves setup failures are
        # retained separately. It cannot be counted as an Android compile.
        launcher = Path(assets["gradle"]) / "bin/gradle"
        launcher.write_text("#!/bin/sh\necho INVENTED_SETUP_BLOCKED >&2\nexit 23\n")
        launcher.chmod(0o700)
        roots = {}
        for role in ["worker", "reviewer"]:
            root = project / (role + "-runtime")
            (root / "gradle").mkdir(parents=True)
            roots[role] = str(root)
        for root in [project / "source", project / "output"]:
            for output in android.OUTPUTS:
                (root / output).mkdir(parents=True, exist_ok=True)
        contract.update(disposable=False, actor="invented-coordinator", leafId="grove-123",
                        profile=str(project / "profile"), runtime="/usr/bin/true", dependencies=[],
                        seconds=90, run=str(project / "run"), denied=str(project / "denied.txt"))
        spec = contract["sourceWork"]
        spec.update(profile=android.PROFILE, assets=assets, validationRoots=roots,
                    testClass="dev.invented.grove.LabelTest",
                    trackerReadOnly=str(project / ".beads"),
                    protectedFiles=["PROTECTED.txt", "dependencies.txt"],
                    testArgv=[assets["gradle"] + "/bin/gradle", *android.FLAGS])
        spec["authorization"] = {"actor": contract["actor"], "leafId": contract["leafId"],
                                 "files": spec["files"], "source": spec["source"],
                                 "trackerReadOnly": spec["trackerReadOnly"]}
        return contract

    def test_profile_exact_authorization_and_private_resources(self):
        with tempfile.TemporaryDirectory() as temporary:
            contract = self.fixture(temporary)
            self.assertEqual(boundary.source_scope(contract)["files"], ["src/labels.py"])
            for key, value in [("disposable", True), ("actor", "other"), ("writerAttempt", "invented")]:
                with self.subTest(key=key), self.assertRaisesRegex(ValueError, "authorization"):
                    boundary.source_scope({**contract, key: value})
            spec = contract["sourceWork"]
            for argv in [["gradle", "assembleDebug"], spec["testArgv"] + ["--refresh-dependencies"],
                         [p for p in spec["testArgv"] if p != "--offline"]]:
                with self.assertRaisesRegex(ValueError, "exact offline"):
                    boundary.source_scope({**contract, "sourceWork": {**spec, "testArgv": argv}})
            for protected in [["../outside"], spec["files"], []]:
                with self.assertRaises(ValueError):
                    boundary.source_scope({**contract, "sourceWork": {**spec, "protectedFiles": protected}})
            for root in [contract["allowed"], contract["profile"], spec["validationRoots"]["worker"]]:
                with self.assertRaisesRegex(ValueError, "independent private"):
                    boundary.source_scope({**contract, "sourceWork": {**spec, "validationRoots": {
                        **spec["validationRoots"], "reviewer": root}}})

    def test_actual_networkless_build_child_retains_setup_failure_without_replay(self):
        with tempfile.TemporaryDirectory() as temporary:
            contract = self.fixture(temporary)
            run = Path(contract["run"])
            run.mkdir()
            before = boundary.tree_hashes(Path(contract["allowed"]))
            results = [android.validation(Path(contract["allowed"]), contract, role,
                       boundary.durable, boundary.digest) for role in ["worker", "reviewer"]]
            self.assertNotEqual(results[0]["childId"], results[1]["childId"])
            for result in results:
                self.assertEqual(result["exitCode"], 23)
                self.assertEqual(result["outcome"], "failed")
                self.assertTrue(result["networkIsolated"])
                self.assertFalse(result["sourceWritable"])
                self.assertNotIn("--share-net", result["command"])
                self.assertNotIn(contract["profile"], result["command"])
                self.assertNotIn(contract["sourceWork"]["trackerReadOnly"], result["command"])
                self.assertIn("INVENTED_SETUP_BLOCKED", (run / (result["role"] + "-android.stderr")).read_text())
            self.assertEqual(boundary.tree_hashes(Path(contract["allowed"])), before)
            with self.assertRaisesRegex(ValueError, "consumed"):
                android.validation(Path(contract["allowed"]), contract, "worker", boundary.durable, boundary.digest)

    def test_private_cache_aliases_are_refused(self):
        for kind in ["symlink", "hardlink"]:
            with self.subTest(kind=kind), tempfile.TemporaryDirectory() as temporary:
                contract = self.fixture(temporary)
                spec = contract["sourceWork"]
                alias = Path(spec["validationRoots"]["worker"]) / "gradle/shared"
                target = Path(spec["assets"]["gradle"]) / "bin/gradle"
                if kind == "symlink":
                    alias.symlink_to(target)
                else:
                    os.link(target, alias)
                with self.assertRaisesRegex(ValueError, "shared file aliases"):
                    boundary.source_scope(contract)

    def test_empty_patch_does_not_refresh_protected_git_index(self):
        with tempfile.TemporaryDirectory() as temporary:
            contract = self.fixture(temporary)
            contract["model"] = "invented/model"
            staged = Path(contract["allowed"])
            # Different stat data with identical bytes reproduced Git's default
            # diff index refresh despite GIT_OPTIONAL_LOCKS=0 on this host.
            os.utime(staged / "src/labels.py", (1, 1))
            before = boundary.tree_hashes(staged)
            with boundary.exclusive_admission(contract) as slot:
                proof = boundary.qualify(contract, slot)
            self.assertEqual(proof["exitCode"], 0)
            self.assertTrue(proof["namespaceSyncEof"])
            self.assertEqual(proof["sourceFilesChanged"], [])
            self.assertTrue(proof["sourceAllowlistMatches"])
            self.assertEqual(boundary.tree_hashes(staged), before)
            self.assertEqual((Path(contract["run"]) / "source.patch").read_bytes(), b"")
            replacement = {**contract, "run": str(Path(contract["project"]) / "another-run")}
            with self.assertRaisesRegex(ValueError, "already reserved"):
                boundary.source_scope(replacement)

    def test_large_source_uses_manifest_without_enlarging_python_writer_contract(self):
        with tempfile.TemporaryDirectory() as temporary:
            contract = self.fixture(temporary)
            for root in [Path(contract["sourceWork"]["source"]), Path(contract["allowed"])]:
                for index in range(40):
                    (root / "tests" / ("invented-" + str(index))).write_text("Invented preserved input\n")
            self.assertGreater(len(boundary.source_scope(contract)["sourceBefore"]), 32)
            python = {**contract, "sourceWork": {k: v for k, v in contract["sourceWork"].items()
                      if k in ["version", "source", "files", "objective"]}}
            python["sourceWork"]["testArgv"] = ["python3", "-B", "-m", "unittest", "discover", "-s", "tests", "-v"]
            with self.assertRaisesRegex(ValueError, "32-file"):
                boundary.source_scope(python)


if __name__ == "__main__":
    unittest.main()
