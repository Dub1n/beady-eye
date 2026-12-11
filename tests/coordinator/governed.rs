//! Real coordinator entry point, with invented tracker and writer transports.
use super::*;
use sha2::{Digest, Sha256};

fn governed_fixture(beads: Value) -> Fixture {
    let fixture = Fixture::new("[]", "[]");
    fixture.set_snapshot(&beads.to_string(), "[]");
    let writer = fixture.root.join("governed-writer");
    let work_policy = fixture.root.join("work-policy.json");
    std::fs::write(fixture.root.join("writer-state.json"), beads[0].to_string())
        .expect("the invented writer state is ours to write");
    executable(
        &writer,
        r#"#!/usr/bin/python3
import json, os, pathlib, sys
at = pathlib.Path(__file__).parent
operation = sys.argv[1]
state = json.loads((at / 'writer-state.json').read_text())
if operation == 'policy':
    print(json.dumps({'version':1, 'project':os.getcwd(), 'level':'management', 'trustedFixtures':['governed-check']}))
    sys.exit(0)
if operation == 'show':
    print(json.dumps(state))
    sys.exit(0)
if operation == 'prepare':
    with (at / 'writer-prepare.log').open('a') as log: log.write('prepare\n')
    attempt = '22222222-2222-4222-8222-222222222222'
    state['status'], state['assignee'] = 'in_progress', 'omo:' + attempt
    state['metadata']['qrclipWork']['attempt'] = {'id':attempt, 'mode':'direct', 'coordinator':os.environ['QRCLIP_AGENT_SESSION']}
    result = {'id':state['id'], 'attempt':attempt}
elif operation == 'check':
    if (at / 'uncertain-check').exists(): sys.exit(64)
    counter = at / 'checks'
    count = int(counter.read_text()) + 1 if counter.exists() else 1
    counter.write_text(str(count))
    result = {'passed':count > 1, 'receipt':{'path':'src', 'sha256':'a' * 64}}
    state['metadata']['qrclipWork']['checked'] = result
elif operation == 'accept':
    state['status'] = 'closed'
    state['metadata']['qrclipWork']['accepted'] = state['metadata']['qrclipWork']['checked']
    result = {'id':state['id'], 'accepted':True}
else:
    sys.exit(64)
(at / 'writer-state.json').write_text(json.dumps(state))
(at / 'snapshot-list.json').write_text(json.dumps([state]))
print(json.dumps(result))
"#,
    );
    std::fs::write(&work_policy, br#"{"version":1,"projects":[]}"#)
        .expect("the private work policy is ours to write");
    std::fs::set_permissions(&work_policy, std::fs::Permissions::from_mode(0o600))
        .expect("the work policy is ours to make private");
    let mut hashes = serde_json::Map::new();
    for actor in ["operator", "worker", "lead", "reviewer"] {
        let secret = format!("invented-private-credential-for-{actor}");
        let credential = fixture.root.join(format!("{actor}.credential"));
        std::fs::write(&credential, &secret).expect("the synthetic credential is ours to write");
        std::fs::set_permissions(credential, std::fs::Permissions::from_mode(0o600))
            .expect("the credential is ours to make private");
        hashes.insert(
            actor.into(),
            json!(Sha256::digest(secret.as_bytes())
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect::<String>()),
        );
    }
    let policy = json!({
        "version":1, "project":fixture.project, "root":"grove:grv-4", "writer":writer,
        "work_policy":work_policy, "selection_label":"governed", "fixture":"governed-check",
        "operator":"operator", "worker":"worker", "root_approver":"lead",
        "parent_owners":{"grv-4":"reviewer"}, "credentials":hashes
    });
    let policy_path = fixture.root.join("governed-policy.json");
    std::fs::write(&policy_path, policy.to_string()).expect("the operator policy is ours to write");
    std::fs::set_permissions(&policy_path, std::fs::Permissions::from_mode(0o600))
        .expect("the operator policy is ours to make private");
    fixture.plan(&[]);
    let started = fixture
        .command()
        .args(["coord", "governed", "start", "--plan"])
        .arg(&fixture.preview)
        .arg("--policy")
        .arg(policy_path)
        .arg("--run-dir")
        .arg(&fixture.run_dir)
        .arg("--credential")
        .arg(fixture.root.join("operator.credential"))
        .arg("--disposable")
        .output()
        .expect("the governed start command runs");
    assert!(
        started.status.success(),
        "start: {}",
        String::from_utf8_lossy(&started.stderr)
    );
    fixture
}

fn action(fixture: &Fixture, verb: &str, actor: &str) -> std::process::Output {
    let mut command = fixture.command();
    command
        .args(["coord", "governed", verb, "--run-dir"])
        .arg(&fixture.run_dir)
        .arg("--credential")
        .arg(fixture.root.join(format!("{actor}.credential")));
    if verb != "reconcile" {
        command.args(["--bead", "grv-4"]);
    }
    command.output().expect("the governed command runs")
}

fn success(output: std::process::Output) -> Value {
    assert!(
        output.status.success(),
        "governed action: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).expect("the governed result is JSON")
}

fn root() -> Value {
    json!({"id":"grv-4", "issue_type":"epic", "status":"open", "labels":["governed"],
        "metadata":{"qrclipWork":{"version":1,"paths":["src"]}}})
}

fn journal(fixture: &Fixture) -> Value {
    serde_json::from_slice(
        &std::fs::read(fixture.run_dir.join("governed.json")).expect("the governed journal exists"),
    )
    .expect("the journal is JSON")
}

#[test]
fn prepare_rejects_closed_or_stale_descendants_before_writer_transition() {
    let accepted_attempt = "11111111-1111-4111-8111-111111111111";
    let receipt = json!({"path":"src","sha256":"a".repeat(64)});
    for historically_accepted in [false, true] {
        let mut child = json!({"id":"grv-5", "issue_type":"task", "status":"closed", "parent":"grv-4",
            "labels":["governed"], "metadata":{"qrclipWork":{"version":1,"paths":["src"]}}});
        if historically_accepted {
            child["assignee"] = json!(format!("omo:{accepted_attempt}"));
            child["metadata"]["qrclipWork"]["attempt"] = json!({"id":accepted_attempt});
            child["metadata"]["qrclipWork"]["checked"] = json!({"passed":true,"receipt":receipt});
            child["metadata"]["qrclipWork"]["accepted"] = json!({"passed":true,"receipt":receipt});
        }
        let mut beads = vec![root(), child];
        if historically_accepted {
            beads.push(
                json!({"id":"grv-6", "issue_type":"task", "status":"open", "parent":"grv-5",
                "labels":["unselected"], "metadata":{"qrclipWork":{"version":1,"paths":["src"]}}}),
            );
        }
        let fixture = governed_fixture(json!(beads));
        let prepared = action(&fixture, "prepare", "lead");
        assert!(!prepared.status.success());
        assert!(
            String::from_utf8_lossy(&prepared.stderr).contains("unaccepted ownership descendants")
        );
        let report = success(action(&fixture, "reconcile", "operator"));
        assert_eq!(report["selected"][0]["bead"], "grv-4");
        assert_eq!(report["selected"][0]["stage"], "waiting_for_dependencies");
        let state = journal(&fixture);
        assert!(state["pending"].is_null());
        assert_eq!(state["actions"], 0);
        assert!(!fixture.root.join("writer-prepare.log").exists());
        assert!(fixture.launched().is_empty());
    }
}

#[test]
fn a_definite_failed_check_allows_rework_without_repeating_preparation() {
    let fixture = governed_fixture(json!([root()]));
    success(action(&fixture, "prepare", "lead"));
    // Every action is a new process reading the durable run. Restarting must
    // not prepare the same owned bead again.
    assert!(!action(&fixture, "prepare", "lead").status.success());
    success(action(&fixture, "submit", "worker"));
    let failed = action(&fixture, "accept", "lead");
    assert!(!failed.status.success());
    assert!(String::from_utf8_lossy(&failed.stderr).contains("attempt rejected for rework"));
    let state = journal(&fixture);
    assert!(state["pending"].is_null());
    assert_eq!(state["leases"]["grv-4"]["stage"], "rejected");
    let report = success(action(&fixture, "reconcile", "operator"));
    assert_eq!(report["selected"][0]["stage"], "rejected");
    assert_eq!(report["selected"][0]["status"], "in_progress");
    assert!(!action(&fixture, "accept", "worker").status.success());
    success(action(&fixture, "submit", "worker"));
    let accepted = success(action(&fixture, "accept", "lead"));
    assert_eq!(accepted["all_selected_accepted"], true);
    assert_eq!(
        std::fs::read_to_string(fixture.root.join("writer-prepare.log")).unwrap(),
        "prepare\n"
    );
    assert!(fixture.launched().is_empty());
}

#[test]
fn an_unconfirmed_writer_call_still_freezes_the_submission() {
    let fixture = governed_fixture(json!([root()]));
    success(action(&fixture, "prepare", "lead"));
    success(action(&fixture, "submit", "worker"));
    std::fs::write(fixture.root.join("uncertain-check"), "").expect("the failure flag is ours");
    assert!(!action(&fixture, "accept", "lead").status.success());
    let state = journal(&fixture);
    assert_eq!(state["pending"]["operation"], "accept");
    assert_eq!(state["leases"]["grv-4"]["stage"], "submitted");
    assert!(!action(&fixture, "submit", "worker").status.success());
    let report = success(action(&fixture, "reconcile", "operator"));
    assert_eq!(report["selected"][0]["status"], "in_progress");
    assert!(!report["pending"].is_null());
}
