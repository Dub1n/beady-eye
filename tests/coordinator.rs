//! The opt-in coordinator's inspection loop, driven through `bdi` and wire-level shims.

#![cfg(target_os = "linux")]

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

use serde_json::{json, Value};

static NEXT_FIXTURE: AtomicUsize = AtomicUsize::new(0);

struct Fixture {
    root: PathBuf,
    project: PathBuf,
    shims: PathBuf,
    launches: PathBuf,
    calls: PathBuf,
    snapshot_list: PathBuf,
    snapshot_ready: PathBuf,
    preview: PathBuf,
    run_dir: PathBuf,
}

impl Fixture {
    fn new(after_list: &str, after_ready: &str) -> Self {
        let root = std::env::temp_dir().join(format!(
            "bdi-coord-{}-{}",
            std::process::id(),
            NEXT_FIXTURE.fetch_add(1, Ordering::Relaxed)
        ));
        let project = root.join("grove");
        let beads = project.join(".beads");
        let shims = root.join("shims");
        std::fs::create_dir_all(beads.join("embeddeddolt/grove/.dolt/noms"))
            .expect("the fixture tracker directories are ours to make");
        std::fs::create_dir_all(&shims).expect("the shim directory is ours to make");

        std::fs::write(
            beads.join("metadata.json"),
            r#"{"backend":"dolt","database":"dolt","dolt_mode":"embedded","dolt_database":"grove"}"#,
        )
        .expect("the fixture metadata is ours to write");
        std::fs::write(beads.join("embeddeddolt/grove/.dolt/noms/manifest"), "")
            .expect("the fixture manifest is ours to write");

        let list = root.join("list.json");
        let ready = root.join("ready.json");
        let after_list_path = root.join("after-list.json");
        let after_ready_path = root.join("after-ready.json");
        let launches = root.join("launches");
        let calls = root.join("calls");
        let snapshot_list = root.join("snapshot-list.json");
        let snapshot_ready = root.join("snapshot-ready.json");
        std::fs::write(&list, graph("open", false)).expect("the graph is ours to write");
        std::fs::write(&ready, r#"[{"id":"grv-5"}]"#).expect("the ready list is ours to write");
        std::fs::write(&after_list_path, after_list).expect("the updated graph is ours to write");
        std::fs::write(&after_ready_path, after_ready)
            .expect("the updated ready list is ours to write");

        let beads_dir = beads.display();
        let project_dir = project.display();
        let list_file = list.display();
        let ready_file = ready.display();
        let after_list_file = after_list_path.display();
        let after_ready_file = after_ready_path.display();
        let launch_file = launches.display();
        let calls_file = calls.display();
        let snapshot_list_file = snapshot_list.display();
        let snapshot_ready_file = snapshot_ready.display();
        let root_dir = root.display();
        executable(
            &shims.join("bd"),
            &format!(
                r#"#!/bin/sh
while [ "$#" -gt 0 ]; do case "$1" in --sandbox|--readonly|--json) shift;; *) break;; esac; done
case "$1" in
  where) printf '%s\n' '{{"schema_version":1,"path":"{beads_dir}","database_path":"{beads_dir}/embeddeddolt"}}' ;;
  context) printf '%s\n' '{{"schema_version":1,"bd_version":"1.3.4","backend":"dolt","beads_dir":"{beads_dir}","repo_root":"{project_dir}","is_redirected":false,"dolt_mode":"embedded","database":"grove"}}' ;;
  list) printf 'list\n' >> '{calls_file}'; if [ -f '{snapshot_list_file}' ]; then cat '{snapshot_list_file}'; elif [ -f '{launch_file}' ]; then cat '{after_list_file}'; else cat '{list_file}'; fi ;;
  ready) printf 'ready\n' >> '{calls_file}'; if [ -f '{snapshot_ready_file}' ]; then cat '{snapshot_ready_file}'; elif [ -f '{launch_file}' ]; then cat '{after_ready_file}'; else cat '{ready_file}'; fi ;;
  *) printf 'unexpected bd command: %s\n' "$*" >&2; exit 64 ;;
esac
"#
            ),
        );
        executable(
            &shims.join("omo"),
            &format!(
                r#"#!/bin/sh
case "$*" in
  *"Bead: grv-5"*|*"Bead: grove:grv-5"*) bead=grv-5; printf '%s\n' "$bead" >> '{launch_file}' ;;
  *"Bead: grv-6"*|*"Bead: grove:grv-6"*) bead=grv-6; printf '%s\n' "$bead" >> '{launch_file}' ;;
  *"Bead: grv-7"*|*"Bead: grove:grv-7"*) bead=grv-7; printf '%s\n' "$bead" >> '{launch_file}' ;;
  *"Bead: grv-8"*|*"Bead: grove:grv-8"*) bead=grv-8; printf '%s\n' "$bead" >> '{launch_file}' ;;
  *) printf 'unknown bead\n' >> '{launch_file}'; exit 65 ;;
esac
if [ -f '{root_dir}/hold-'"$bead" ]; then exec sleep 5; fi
printf '%s\n' '{{"type":"agent_end","messages":[{{"role":"assistant","stopReason":"stop"}}]}}'
"#
            ),
        );

        Self {
            root: root.clone(),
            project,
            shims,
            launches,
            calls,
            snapshot_list,
            snapshot_ready,
            preview: root.join("preview.json"),
            run_dir: root.join("run"),
        }
    }

    fn command(&self) -> Command {
        let inherited_path = std::env::var_os("PATH").unwrap_or_default();
        let paths = std::iter::once(self.shims.clone())
            .chain(std::env::split_paths(&inherited_path))
            .collect::<Vec<_>>();
        let path = std::env::join_paths(paths).expect("fixture PATH entries are valid");
        let mut command = Command::new(env!("CARGO_BIN_EXE_bdi"));
        command
            .env_clear()
            .env("HOME", &self.root)
            .env("PATH", path)
            .current_dir(&self.project);
        command
    }

    fn plan(&self, options: &[&str]) {
        let output = self
            .command()
            .args(["coord", "plan", "--project-dir"])
            .arg(&self.project)
            .args(["--root", "grove:grv-4"])
            .args(options)
            .output()
            .expect("the bdi plan command runs");
        assert!(
            output.status.success(),
            "plan failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        std::fs::write(&self.preview, &output.stdout).expect("the preview is ours to write");
    }

    fn activate(&self, expected_success: bool) {
        let output = self
            .command()
            .args(["coord", "activate", "--plan"])
            .arg(&self.preview)
            .args(["--run-dir"])
            .arg(&self.run_dir)
            .arg("--disposable")
            .output()
            .expect("the bdi activation command runs");
        assert_eq!(
            output.status.success(),
            expected_success,
            "activation: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    fn status(&self) -> Value {
        let output = self
            .command()
            .args(["coord", "status", "--run-dir"])
            .arg(&self.run_dir)
            .output()
            .expect("the bdi status command runs");
        assert!(
            output.status.success(),
            "bdi status exited {}: {}",
            output.status,
            String::from_utf8_lossy(&output.stderr)
        );
        serde_json::from_slice(&output.stdout).expect("coordinator status is JSON")
    }

    fn launched(&self) -> Vec<String> {
        std::fs::read_to_string(&self.launches)
            .unwrap_or_default()
            .lines()
            .map(str::to_owned)
            .collect()
    }

    fn set_snapshot(&self, list: &str, ready: &str) {
        let staged_list = self.snapshot_list.with_extension("next");
        std::fs::write(&staged_list, list).expect("the staged list is ours to write");
        std::fs::rename(staged_list, &self.snapshot_list)
            .expect("the list snapshot is ours to publish");
        let staged_ready = self.snapshot_ready.with_extension("next");
        std::fs::write(&staged_ready, ready).expect("the staged ready list is ours to write");
        std::fs::rename(staged_ready, &self.snapshot_ready)
            .expect("the ready snapshot is ours to publish");
    }

    fn ready_polls(&self) -> usize {
        std::fs::read_to_string(&self.calls)
            .unwrap_or_default()
            .lines()
            .filter(|call| *call == "ready")
            .count()
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.root).expect("the fixture tree is ours to remove");
    }
}

fn executable(path: &Path, contents: &str) {
    std::fs::write(path, contents).expect("the shim is ours to write");
    let mut permissions = std::fs::metadata(path)
        .expect("the shim exists")
        .permissions();
    permissions.set_mode(0o755);
    std::fs::set_permissions(path, permissions).expect("the shim is ours to make executable");
}

fn graph(prerequisite_status: &str, accepted: bool) -> String {
    let receipt = json!({"path":"example","sha256":"a".repeat(64)});
    let work = json!({
        "version":1,"paths":["example"],"attempt":{"id":"11111111-1111-4111-8111-111111111111"},
        "checked":{"passed":true,"receipt":receipt},"accepted":{"passed":true,"receipt":receipt}
    });
    let metadata = if accepted {
        json!({"qrclipWork":work})
    } else {
        Value::Null
    };
    let assignee = if accepted {
        "omo:11111111-1111-4111-8111-111111111111"
    } else {
        ""
    };
    let beads = vec![
        json!({"id":"grv-4","issue_type":"epic","status":"open"}),
        json!({"id":"grv-5","issue_type":"task","status":prerequisite_status,"parent":"grv-4","assignee":assignee,"metadata":metadata}),
        json!({"id":"grv-6","issue_type":"task","status":"open","parent":"grv-4","dependencies":[{"depends_on_id":"grv-5","type":"blocks"}]}),
    ];
    serde_json::to_string(&beads).expect("the invented graph serializes")
}

fn exited_attempt(status: &Value, id: &str) -> bool {
    status["attempts"].as_array().is_some_and(|attempts| {
        attempts.iter().any(|attempt| {
            attempt["bead"]
                .as_str()
                .is_some_and(|bead| bead.ends_with(id))
                && attempt["state"] == "exited"
                && attempt["exit_code"] == 0
        })
    })
}

#[test]
fn a_clean_exit_or_ordinary_close_does_not_release_a_blocked_bead() {
    for (after_list, after_ready) in [
        (graph("open", false), r#"[{"id":"grv-5"}]"#),
        (graph("closed", false), r#"[{"id":"grv-6"}]"#),
    ] {
        let fixture = Fixture::new(&after_list, after_ready);
        fixture.plan(&["--model", "example/model", "--max-attempts", "3"]);
        fixture.activate(true);
        assert!(exited_attempt(&fixture.status(), "grv-5"));
        assert!(!fixture.launched().iter().any(|bead| bead == "grv-6"));
    }
}

#[test]
fn expired_deferral_does_not_release_work_awaiting_acceptance() {
    // Even a tracker ready answer cannot replace ordinary acceptance. Model
    // both an expired deferred row and a tracker that has reopened that row.
    for status in ["deferred", "open"] {
        for prerequisite_status in ["in_progress", "closed"] {
            let mut beads: Value =
                serde_json::from_str(&graph(prerequisite_status, false)).unwrap();
            beads[2]["status"] = json!(status);
            beads[2]["defer_until"] = json!("2000-01-01T00:00:00Z");
            let fixture = Fixture::new("[]", "[]");
            fixture.set_snapshot(&beads.to_string(), r#"[{"id":"grv-6"}]"#);
            fixture.plan(&["--model", "example/model"]);
            let preview: Value = serde_json::from_slice(
                &std::fs::read(&fixture.preview).expect("the preview is ours to read"),
            )
            .unwrap();
            let dependent = preview["nodes"]
                .as_array()
                .unwrap()
                .iter()
                .find(|node| node["id"] == "grv-6")
                .unwrap();
            assert_eq!(
                dependent["disposition"],
                if status == "open" {
                    "waiting_for_blocker"
                } else {
                    "not_open_unassigned"
                }
            );
            assert_eq!(
                dependent["blockers"]["grv-5"],
                if prerequisite_status == "closed" {
                    "closed_without_acceptance"
                } else {
                    "open"
                }
            );
            fixture.activate(true);
            assert!(fixture.launched().is_empty());
        }
    }
}

#[test]
fn fresh_matching_acceptance_releases_a_ready_dependent() {
    let fixture = Fixture::new(&graph("closed", true), r#"[{"id":"grv-6"}]"#);
    fixture.plan(&["--model", "example/model", "--max-attempts", "3"]);
    fixture.activate(true);
    assert!(exited_attempt(&fixture.status(), "grv-6"));
    assert!(fixture.launched().iter().any(|bead| bead == "grv-6"));
}

#[test]
fn a_plan_with_changed_settings_refuses_activation_before_dispatch() {
    let fixture = Fixture::new(&graph("open", false), r#"[{"id":"grv-6"}]"#);
    fixture.plan(&["--model", "example/model", "--max-attempts", "3"]);

    std::fs::write(
        fixture.project.join("bdi-coord.toml"),
        "[defaults]\nworker_seconds=91\n",
    )
    .expect("the changed coordinator defaults are ours to write");
    fixture.activate(false);
    assert!(
        fixture.launched().is_empty(),
        "stale preview launched a worker"
    );
}

#[test]
fn strict_preview_refuses_activation_before_dispatch() {
    let fixture = Fixture::new(&graph("open", false), r#"[{"id":"grv-6"}]"#);
    fixture.plan(&[
        "--preset",
        "strict",
        "--model",
        "example/model",
        "--max-attempts",
        "3",
    ]);
    fixture.activate(false);
    assert!(
        fixture.launched().is_empty(),
        "strict activation launched a worker"
    );
}

#[path = "coordinator/export.rs"]
mod export;

#[path = "coordinator/orchestration.rs"]
mod orchestration;

#[path = "coordinator/governed.rs"]
mod governed;
