use super::*;
use std::thread;
use std::time::{Duration, Instant};

fn accepted_fields(attempt: &str) -> Value {
    let receipt = json!({"path":"example","sha256":"a".repeat(64)});
    let work = json!({
        "version":1,"paths":["example"],"attempt":{"id":attempt},
        "checked":{"passed":true,"receipt":receipt},
        "accepted":{"passed":true,"receipt":receipt}
    });
    json!({
        "status":"closed",
        "assignee":format!("omo:{attempt}"),
        "metadata":{"qrclipWork":work}
    })
}

fn leaf(id: &str, status: &str, parent: &str, issue_type: &str, blockers: &[&str]) -> Value {
    let dependencies = blockers
        .iter()
        .map(|blocker| json!({"depends_on_id":blocker,"type":"blocks"}))
        .collect::<Vec<_>>();
    json!({
        "id":id,"issue_type":issue_type,"status":status,"parent":parent,
        "dependencies":dependencies
    })
}

fn tracker(accepted: &[(&str, &str)], open: &[&str], blockers: &[(&str, &str, &[&str])]) -> String {
    let mut beads = vec![json!({"id":"grv-4","issue_type":"epic","status":"open"})];
    for (id, issue_type, dependencies) in blockers {
        if let Some((_, attempt)) = accepted.iter().find(|(accepted_id, _)| accepted_id == id) {
            let mut bead = leaf(id, "closed", "grv-4", issue_type, dependencies);
            let fields = accepted_fields(attempt);
            bead["status"] = fields["status"].clone();
            bead["assignee"] = fields["assignee"].clone();
            bead["metadata"] = fields["metadata"].clone();
            beads.push(bead);
        } else {
            beads.push(leaf(
                id,
                if open.contains(id) { "open" } else { "closed" },
                "grv-4",
                issue_type,
                dependencies,
            ));
        }
    }
    serde_json::to_string(&beads).expect("the invented tracker graph serializes")
}

fn plan_orchestration(fixture: &Fixture, allowed: &[&str], idle_seconds: u8) {
    let idle_seconds = idle_seconds.to_string();
    let mut options = vec![
        "--model",
        "example/model",
        "--orchestrate",
        "--max-attempts",
        "4",
        "--idle-seconds",
        idle_seconds.as_str(),
        "--worker-seconds",
        "1",
    ];
    for bead in allowed {
        options.extend(["--allow-bead", bead]);
    }
    fixture.plan(&options);
}

fn wait_for(description: &str, mut condition: impl FnMut() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(5);
    while !condition() {
        assert!(
            Instant::now() < deadline,
            "timed out waiting for {description}"
        );
        thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn explicitly_listed_ordinary_leaf_types_are_dispatched() {
    let fixture = Fixture::new(&graph("open", false), r#"[{"id":"grv-5"}]"#);
    fixture.set_snapshot(
        &tracker(
            &[],
            &["grv-5", "grv-6", "grv-7", "grv-8"],
            &[
                ("grv-5", "task", &[]),
                ("grv-6", "bug", &[]),
                ("grv-7", "feature", &[]),
                ("grv-8", "chore", &[]),
            ],
        ),
        r#"[{"id":"grv-5"},{"id":"grv-6"},{"id":"grv-7"},{"id":"grv-8"}]"#,
    );
    plan_orchestration(&fixture, &["grv-5", "grv-6", "grv-7", "grv-8"], 1);
    fixture.activate(true);

    assert_eq!(
        fixture.launched(),
        vec![
            "grv-5".to_owned(),
            "grv-6".to_owned(),
            "grv-7".to_owned(),
            "grv-8".to_owned()
        ]
    );
}

fn activation(fixture: &Fixture) -> Command {
    let mut command = fixture.command();
    command
        .args(["coord", "activate", "--plan"])
        .arg(&fixture.preview)
        .args(["--run-dir"])
        .arg(&fixture.run_dir)
        .arg("--disposable");
    command
}

fn hold_worker(fixture: &Fixture, bead: &str) {
    std::fs::write(fixture.root.join(format!("hold-{bead}")), "")
        .expect("the worker hold marker is ours to create");
}

#[test]
fn a_newly_ready_allowed_bead_is_admitted_after_an_idle_poll() {
    let fixture = Fixture::new(&graph("open", false), r#"[{"id":"grv-5"}]"#);
    fixture.set_snapshot(
        &tracker(
            &[],
            &["grv-5", "grv-6", "grv-7"],
            &[
                ("grv-5", "task", &[]),
                ("grv-6", "feature", &["grv-5"]),
                ("grv-7", "chore", &[]),
            ],
        ),
        r#"[{"id":"grv-5"},{"id":"grv-7"}]"#,
    );
    plan_orchestration(&fixture, &["grv-5", "grv-6"], 3);

    thread::scope(|scope| {
        scope.spawn(|| {
            wait_for("the post-worker idle poll", || fixture.ready_polls() >= 5);
            fixture.set_snapshot(
                &tracker(
                    &[("grv-5", "11111111-1111-4111-8111-111111111111")],
                    &["grv-6", "grv-7"],
                    &[
                        ("grv-5", "task", &[]),
                        ("grv-6", "feature", &["grv-5"]),
                        ("grv-7", "chore", &[]),
                    ],
                ),
                r#"[{"id":"grv-6"},{"id":"grv-7"}]"#,
            );
            wait_for("the dependent worker launch", || {
                fixture.launched().iter().any(|bead| bead == "grv-6")
            });
            fixture.set_snapshot(
                &tracker(
                    &[],
                    &["grv-5", "grv-6", "grv-7"],
                    &[
                        ("grv-5", "task", &[]),
                        ("grv-6", "feature", &["grv-5"]),
                        ("grv-7", "chore", &[]),
                    ],
                ),
                r#"[{"id":"grv-5"},{"id":"grv-6"},{"id":"grv-7"}]"#,
            );
            wait_for("the poll after reopening an attempted bead", || {
                fixture.ready_polls() >= 8
            });
        });
        fixture.activate(true);
    });

    let status = fixture.status();
    for key in [
        "schema",
        "plan_digest",
        "project",
        "root",
        "phase",
        "reason",
        "attempts",
        "nodes",
    ] {
        assert!(status.get(key).is_some(), "status lost its {key} key");
    }
    assert_eq!(status["phase"], "quiescent");
    assert_eq!(
        fixture.launched(),
        vec!["grv-5".to_owned(), "grv-6".to_owned()],
        "the ready but unlisted leaf must never launch, and an attempted leaf must not repeat"
    );
    assert_eq!(status["attempts"].as_array().unwrap().len(), 2);
}

#[test]
fn fan_in_waits_for_native_acceptance_of_every_prerequisite() {
    let fixture = Fixture::new(&graph("open", false), r#"[{"id":"grv-5"}]"#);
    fixture.set_snapshot(
        &tracker(
            &[("grv-5", "11111111-1111-4111-8111-111111111111")],
            &["grv-6", "grv-7", "grv-8"],
            &[
                ("grv-5", "task", &[]),
                ("grv-6", "feature", &["grv-5", "grv-7"]),
                ("grv-7", "bug", &[]),
                ("grv-8", "chore", &[]),
            ],
        ),
        r#"[{"id":"grv-6"},{"id":"grv-7"},{"id":"grv-8"}]"#,
    );
    plan_orchestration(&fixture, &["grv-6"], 3);

    thread::scope(|scope| {
        scope.spawn(|| {
            wait_for("an idle poll with an open fan-in prerequisite", || {
                fixture.ready_polls() >= 5
            });
            assert!(fixture.launched().is_empty());
            fixture.set_snapshot(
                &tracker(
                    &[
                        ("grv-5", "11111111-1111-4111-8111-111111111111"),
                        ("grv-7", "22222222-2222-4222-8222-222222222222"),
                    ],
                    &["grv-6", "grv-8"],
                    &[
                        ("grv-5", "task", &[]),
                        ("grv-6", "feature", &["grv-5", "grv-7"]),
                        ("grv-7", "bug", &[]),
                        ("grv-8", "chore", &[]),
                    ],
                ),
                r#"[{"id":"grv-6"},{"id":"grv-8"}]"#,
            );
        });
        fixture.activate(true);
    });

    assert_eq!(fixture.launched(), vec!["grv-6".to_owned()]);
}

#[test]
fn a_worker_timeout_fails_the_run_without_another_launch() {
    let fixture = Fixture::new(&graph("open", false), r#"[{"id":"grv-5"}]"#);
    fixture.set_snapshot(
        &tracker(
            &[],
            &["grv-5", "grv-6"],
            &[("grv-5", "task", &[]), ("grv-6", "bug", &[])],
        ),
        r#"[{"id":"grv-5"},{"id":"grv-6"}]"#,
    );
    plan_orchestration(&fixture, &["grv-5", "grv-6"], 1);
    hold_worker(&fixture, "grv-5");
    let output = activation(&fixture)
        .output()
        .expect("the timed coordinator runs");
    assert_eq!(output.status.code(), Some(1));

    let status = fixture.status();
    assert_eq!(status["phase"], "failed");
    assert_eq!(
        status["attempts"].as_array().unwrap().last().unwrap()["state"],
        "timed_out"
    );
    assert_eq!(fixture.launched(), vec!["grv-5".to_owned()]);
}

#[test]
fn a_signal_stops_an_active_worker_and_prevents_the_next_launch() {
    let fixture = Fixture::new(&graph("open", false), r#"[{"id":"grv-5"}]"#);
    fixture.set_snapshot(
        &tracker(
            &[],
            &["grv-5", "grv-6"],
            &[("grv-5", "task", &[]), ("grv-6", "feature", &[])],
        ),
        r#"[{"id":"grv-5"},{"id":"grv-6"}]"#,
    );
    plan_orchestration(&fixture, &["grv-5", "grv-6"], 1);
    hold_worker(&fixture, "grv-5");
    let child = activation(&fixture)
        .spawn()
        .expect("the disposable coordinator starts");
    wait_for("the active worker launch", || {
        !fixture.launched().is_empty()
    });
    let pid = child.id().to_string();
    let signal = Command::new("/bin/kill")
        .args(["-TERM", pid.as_str()])
        .status()
        .expect("the system kill command sends SIGTERM");
    assert!(signal.success(), "SIGTERM was not delivered");
    let output = child.wait_with_output().expect("the coordinator is reaped");
    assert_eq!(output.status.code(), Some(130));

    let status = fixture.status();
    assert_eq!(status["phase"], "stopped");
    assert_eq!(
        status["attempts"].as_array().unwrap().last().unwrap()["state"],
        "stopped"
    );
    assert_eq!(fixture.launched(), vec!["grv-5".to_owned()]);
}
