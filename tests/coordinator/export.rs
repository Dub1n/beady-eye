//! Invented official-CLI wire captures. No server or credentials are used.

use super::*;
use sha2::{Digest, Sha256};

fn inventory() -> String {
    [
        json!({"id":"grv-4","issue_type":"epic","status":"open"}),
        json!({"id":"grv-5","issue_type":"task","status":"open","dependencies":[
            {"depends_on_id":"grv-4","type":"parent-child"},
            {"depends_on_id":"grv-gate","type":"blocks"},
            {"depends_on_id":"grv-closed","type":"related"},
            {"depends_on_id":"other-missing","type":"discovered-from"}
        ]}),
        json!({"id":"grv-gate","issue_type":"gate","status":"closed"}),
        json!({"id":"grv-closed","issue_type":"task","status":"closed"}),
        json!({"id":"grv-infra","issue_type":"task","status":"in_progress","labels":["gt:agent"]}),
        json!({"id":"grv-template","issue_type":"task","status":"open","is_template":true}),
        json!({"id":"grv-ephemeral","issue_type":"task","status":"open","ephemeral":true}),
        json!({"_type":"memory","key":"invented-key","value":"private invented memory"}),
    ]
    .iter()
    .map(|row| {
        let mut row = row.clone();
        if row.get("_type").is_none() {
            row["_type"] = json!("issue");
        }
        format!("{row}\n")
    })
    .collect()
}

fn capture_fixture() -> Fixture {
    let fixture = Fixture::new("[]", "[]");
    let context = json!({
        "schema_version":1,"bd_version":"1.3.4","backend":"dolt",
        "beads_dir":fixture.project.join(".beads"),"repo_root":fixture.project,
        "is_redirected":false,"dolt_mode":"server","database":"grove",
        "project_id":"invented-project","server_host":"127.0.0.1","server_port":13307,
        "cwd_repo_root":fixture.project,"is_worktree":false,"role":"maintainer",
        "sync_git_remote":"origin","sync_remote":""
    });
    for name in ["context.json", "after-context.json"] {
        std::fs::write(fixture.root.join(name), context.to_string()).unwrap();
    }
    for name in ["export.jsonl", "after-export.jsonl"] {
        std::fs::write(fixture.root.join(name), inventory()).unwrap();
    }
    for name in ["config.json", "after-config.json"] {
        std::fs::write(
            fixture.root.join(name),
            json!([
                {"key":"export.auto","value":"false","source":"default"},
                {"key":"export.path","value":"issues.jsonl","source":"default"}
            ])
            .to_string(),
        )
        .unwrap();
    }
    let root = fixture.root.display();
    let project = fixture.project.display();
    let calls = fixture.calls.display();
    executable(
        &fixture.shims.join("bd"),
        &format!(
            r#"#!/bin/sh
set -eu
[ "$PWD" = '{project}' ]
[ "$BEADS_DIR" = '{project}/.beads' ]
[ "$BD_NO_HOOKS" = true ]
[ "$BD_ROUTING_MODE" = manual ]
[ "$BEADS_DOLT_AUTO_START" = 0 ]
[ "$1" = --sandbox ] && [ "$2" = --readonly ]
shift 2
if [ -f '{root}/slow' ]; then sleep 6; fi
case "$*" in
  '--json context')
    printf 'context\n' >> '{calls}'
    if [ -f '{root}/seen-context' ]; then
      cat '{root}/after-context.json'
    else
      touch '{root}/seen-context'; cat '{root}/context.json'
    fi ;;
  '--json config show')
    printf 'config\n' >> '{calls}'
    if [ -f '{root}/config-error' ]; then exit 1; fi
    if [ -f '{root}/seen-config' ]; then
      cat '{root}/after-config.json'
    else
      touch '{root}/seen-config'; cat '{root}/config.json'
    fi ;;
  'export --all')
    [ "$#" -eq 2 ]
    printf 'export\n' >> '{calls}'
    if [ -f '{root}/export-error' ]; then
      printf 'private tracker error must stay private\n' >&2; exit 1
    fi
    if [ -f '{root}/seen-export' ]; then
      cat '{root}/after-export.jsonl'
    else
      touch '{root}/seen-export'; cat '{root}/export.jsonl'
    fi ;;
  *) exit 64 ;;
esac
"#
        ),
    );
    fixture
}

fn read(fixture: &Fixture) -> std::process::Output {
    fixture
        .command()
        .args(["coord", "plan", "--project-dir"])
        .arg(&fixture.project)
        .args(["--all-issues", "grove", "--read-export", "--compact"])
        .output()
        .unwrap()
}

#[test]
fn fresh_export_keeps_every_issue_and_edge_in_compact_bound_inspection() {
    let fixture = capture_fixture();
    let output = read(&fixture);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        output.stdout.iter().filter(|&&byte| byte == b'\n').count(),
        1
    );
    let preview: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(preview["source"]["kind"], "bd_export");
    assert_eq!(
        preview["input"]["project"],
        fixture.project.to_str().unwrap()
    );
    assert_eq!(preview["input"]["scope"]["all_issues"], "grove");
    let capture = &preview["source"]["capture"];
    assert_eq!(capture["project_dir"], preview["input"]["project"]);
    assert_eq!(capture["route"]["database"], "grove");
    assert_eq!(capture["route"]["dolt_mode"], "server");
    assert_eq!(
        capture["sha256"],
        Sha256::digest(inventory().as_bytes())
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>()
    );
    let start =
        chrono::DateTime::parse_from_rfc3339(capture["started_at"].as_str().unwrap()).unwrap();
    let end =
        chrono::DateTime::parse_from_rfc3339(capture["captured_at"].as_str().unwrap()).unwrap();
    assert!(end >= start && (end - start).num_seconds() <= 30);
    assert_eq!(preview["contract"]["tools"], json!([]));
    assert_eq!(preview["contract"]["owned_paths"], json!([]));
    assert_eq!(preview["contract"]["role"], "inspection");
    let nodes = preview["nodes"].as_array().unwrap();
    assert_eq!(nodes.len(), 7);
    assert!(!String::from_utf8_lossy(&output.stdout).contains("invented-key"));
    assert!(!String::from_utf8_lossy(&output.stdout).contains("private invented memory"));
    let leaf = nodes.iter().find(|node| node["id"] == "grv-5").unwrap();
    assert_eq!(leaf["parent"], "grv-4");
    assert_eq!(leaf["dependencies"].as_array().unwrap().len(), 4);
    assert_eq!(leaf["blockers"]["grv-gate"], "closed_gate");
    assert_eq!(
        std::fs::read_to_string(&fixture.calls).unwrap(),
        "context\nconfig\nexport\nexport\nconfig\ncontext\n"
    );
    assert!(fixture.launched().is_empty());
    assert!(!fixture.run_dir.exists());
}

#[test]
fn inherited_blocker_export_preview_retains_graph_and_never_activates() {
    for (target_status, relation, expected) in [
        ("open", "blocks", "waiting_for_blocker"),
        ("closed", "blocks", "ready"),
        ("open", "related", "ready"),
    ] {
        let fixture = capture_fixture();
        let rows = [
            json!({"id":"grv-root","issue_type":"epic","status":"open","dependencies":[
                {"depends_on_id":"grv-target","type":relation}]}),
            json!({"id":"grv-middle","issue_type":"task","status":"open","parent":"grv-root"}),
            json!({"id":"grv-leaf","issue_type":"task","status":"open","dependencies":[
                {"depends_on_id":"grv-middle","type":"parent-child"},
                {"depends_on_id":"grv-done","type":"blocks"}]}),
            json!({"id":"grv-done","issue_type":"gate","status":"closed"}),
            json!({"id":"grv-target","issue_type":"task","status":target_status}),
        ];
        let bytes: String = rows.iter().map(|row| format!("{row}\n")).collect();
        for name in ["export.jsonl", "after-export.jsonl"] {
            std::fs::write(fixture.root.join(name), &bytes).unwrap();
        }
        let output = read(&fixture);
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let preview: Value = serde_json::from_slice(&output.stdout).unwrap();
        let nodes = preview["nodes"].as_array().unwrap();
        assert_eq!(nodes.len(), rows.len());
        for row in &rows {
            let node = nodes.iter().find(|node| node["id"] == row["id"]).unwrap();
            let mut edges = row["dependencies"].as_array().cloned().unwrap_or_default();
            edges.sort_by_key(|edge| edge["depends_on_id"].as_str().unwrap().to_owned());
            assert_eq!(node["dependencies"], json!(edges));
        }
        let leaf = nodes.iter().find(|node| node["id"] == "grv-leaf").unwrap();
        assert_eq!(leaf["disposition"], expected);
        assert_eq!(leaf["blockers"], json!({"grv-done":"closed_gate"}));
        if expected == "waiting_for_blocker" {
            assert_eq!(
                leaf["inherited_readiness"],
                json!({"status":"waiting_for_blocker",
                "ancestor":"grv-root","blocker":"grv-target"})
            );
        } else {
            assert_eq!(leaf["inherited_readiness"]["status"], "clear");
        }
        assert_eq!(preview["input"]["scope"]["all_issues"], "grove");
        assert_eq!(
            std::fs::read_to_string(&fixture.calls).unwrap(),
            "context\nconfig\nexport\nexport\nconfig\ncontext\n"
        );
        std::fs::write(&fixture.preview, &output.stdout).unwrap();
        fixture.activate(false);
        assert!(fixture.launched().is_empty());
        assert!(!fixture.run_dir.exists());
    }
}

#[test]
fn tagged_proofs_decode_directly_and_keep_the_original_export_digest() {
    for encoded in [false, true] {
        let fixture = capture_fixture();
        let mut rows: Vec<Value> = serde_json::from_str(&graph("closed", true)).unwrap();
        for row in &mut rows {
            row["_type"] = json!("issue");
        }
        rows[1]["title"] = json!("Preserve the receipt when importing an issue");
        rows[1]["description"] = json!("A completed parser task with a historical receipt.");
        rows[1]["created_at"] = json!("2026-01-02T09:00:00Z");
        rows[1]["metadata"]["unrelated"] = json!({"revision":2});
        if encoded {
            rows[1]["metadata"]["qrclipWork"] =
                json!(rows[1]["metadata"]["qrclipWork"].to_string());
        }
        rows.push(json!({"_type":"memory","key":"import-note","value":"invented private note"}));
        let bytes: String = rows.iter().map(|row| format!("{row}\n")).collect();
        for name in ["export.jsonl", "after-export.jsonl"] {
            std::fs::write(fixture.root.join(name), &bytes).unwrap();
        }
        let output = read(&fixture);
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let preview: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(
            preview["source"]["capture"]["sha256"],
            Sha256::digest(bytes.as_bytes())
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect::<String>()
        );
        assert_eq!(preview["nodes"].as_array().unwrap().len(), 3);
        let accepted = &preview["nodes"][1];
        assert_eq!(accepted["id"], "grv-5");
        assert_eq!(accepted["disposition"], "recorded_accepted");
        assert_eq!(accepted["governance"]["managed"], true);
        assert_eq!(accepted["governance"]["submitted_check"], true);
        assert_eq!(accepted["governance"]["recorded_accepted"], true);
        assert_eq!(preview["nodes"][2]["parent"], "grv-4");
        assert_eq!(
            preview["nodes"][2]["blockers"]["grv-5"],
            "recorded_accepted"
        );
        assert_eq!(preview["nodes"][2]["disposition"], "ready");
        assert_eq!(
            preview["nodes"][2]["dependencies"],
            json!([{"depends_on_id":"grv-5","type":"blocks"}])
        );
        assert!(!String::from_utf8_lossy(&output.stdout).contains("invented private note"));
        assert!(!String::from_utf8_lossy(&output.stdout).contains("import-note"));
        std::fs::write(&fixture.preview, &output.stdout).unwrap();
        fixture.activate(false);
        assert!(fixture.launched().is_empty());
        assert!(!fixture.run_dir.exists());

        // The offline path reads the same official bytes without a conversion.
        let output = fixture
            .command()
            .args(["coord", "plan", "--project-dir"])
            .arg(&fixture.project)
            .args(["--all-issues", "grove", "--export"])
            .arg(fixture.root.join("export.jsonl"))
            .arg("--compact")
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let offline: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(offline["nodes"], preview["nodes"]);
        assert_eq!(
            offline["source"]["sha256"],
            preview["source"]["capture"]["sha256"]
        );
    }
}

#[test]
fn additional_context_fields_are_accepted_without_serializing_unknown_data() {
    let fixture = capture_fixture();
    let mut context: Value =
        serde_json::from_slice(&std::fs::read(fixture.root.join("context.json")).unwrap()).unwrap();
    // Additional public fields in the documented official context shape.
    context["cwd_repo_root"] = json!(fixture.project);
    context["is_worktree"] = json!(false);
    context["role"] = json!("maintainer");
    context["sync_git_remote"] = json!("origin");
    context["sync_remote"] = json!("");
    // Unknown input is discarded, including hypothetical credential fields.
    context["credentials"] = json!({"password":"invented-context-secret"});
    for name in ["context.json", "after-context.json"] {
        std::fs::write(fixture.root.join(name), context.to_string()).unwrap();
    }
    let output = read(&fixture);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let preview: Value = serde_json::from_slice(&output.stdout).unwrap();
    let route = &preview["source"]["capture"]["route"];
    let known = [
        "schema_version",
        "bd_version",
        "backend",
        "beads_dir",
        "repo_root",
        "is_redirected",
        "dolt_mode",
        "database",
        "project_id",
        "server_host",
        "server_port",
    ];
    assert_eq!(route.as_object().unwrap().len(), known.len());
    for key in known {
        assert_eq!(route[key], context[key], "{key}");
    }
    assert!(!String::from_utf8_lossy(&output.stdout).contains("invented-context-secret"));
    assert!(fixture.launched().is_empty());
    assert!(!fixture.run_dir.exists());
}

#[test]
fn tagged_proof_errors_remain_private_and_duplicate_issue_tags_refuse() {
    for row in [
        r#"{"_type":"issue","_type":"issue","id":"grv-9","issue_type":"task","status":"open"}"#,
        r#"{"_type":"memory","_type":"issue","id":"grv-9","issue_type":"task","status":"open"}"#,
        r#"{"_type":"issue","id":"grv-9","issue_type":"task","status":"open","metadata":{"qrclipWork":"invented-private-proof"}}"#,
        r#"{"_type":"issue","id":"grv-9","issue_type":"task","status":"open","metadata":{"qrclipWork":"\"{}\""}}"#,
    ] {
        let fixture = capture_fixture();
        for name in ["export.jsonl", "after-export.jsonl"] {
            std::fs::write(fixture.root.join(name), format!("{}{row}\n", inventory())).unwrap();
        }
        let output = read(&fixture);
        assert!(!output.status.success());
        assert!(output.stdout.is_empty());
        assert!(!String::from_utf8_lossy(&output.stderr).contains("invented-private-proof"));
        assert!(fixture.launched().is_empty());
        assert!(!fixture.run_dir.exists());
    }
}

#[test]
fn captured_tree_cannot_activate_or_start_a_governed_run() {
    let fixture = capture_fixture();
    fixture.plan(&["--read-export", "--model", "example/model"]);
    fixture.activate(false);
    let output = fixture
        .command()
        .args(["coord", "governed", "start", "--plan"])
        .arg(&fixture.preview)
        .args(["--run-dir"])
        .arg(&fixture.run_dir)
        .args([
            "--policy",
            "absent-policy.json",
            "--credential",
            "absent-credential.json",
            "--disposable",
        ])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("local embedded tracker"),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(fixture.launched().is_empty());
    assert!(!fixture.run_dir.exists());
}

#[test]
fn changed_snapshot_or_route_discards_capture() {
    for change in [
        "export",
        "database",
        "project_id",
        "server_host",
        "server_port",
        "beads_dir",
        "repo_root",
        "schema_version",
        "bd_version",
        "backend",
        "is_redirected",
        "dolt_mode",
    ] {
        let fixture = capture_fixture();
        if change == "export" {
            std::fs::write(fixture.root.join("after-export.jsonl"), "").unwrap();
        } else {
            let path = fixture.root.join("after-context.json");
            let mut context: Value =
                serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
            context[change] = match change {
                "schema_version" => json!(2),
                "server_port" => json!(13308),
                "is_redirected" => json!(true),
                _ => json!("other"),
            };
            std::fs::write(path, context.to_string()).unwrap();
        }
        let output = read(&fixture);
        assert!(!output.status.success());
        assert!(output.stdout.is_empty());
        assert!(String::from_utf8_lossy(&output.stderr).contains("changed during capture"));
    }
}

#[test]
fn mismatched_project_or_unsupported_context_fails_before_export() {
    for (key, value) in [
        ("repo_root", json!("/invented/other")),
        ("beads_dir", json!("/invented/other/.beads")),
        ("schema_version", json!(2)),
        ("schema_version", json!("1")),
        ("bd_version", json!("0.0.0")),
        ("backend", json!("other")),
        ("is_redirected", json!(true)),
        ("dolt_mode", json!("proxied")),
        ("database", json!("")),
        ("project_id", json!({"id":"other"})),
        ("server_host", json!(12)),
        ("server_port", json!("13307")),
        ("server_port", json!(65536)),
    ] {
        let fixture = capture_fixture();
        let path = fixture.root.join("context.json");
        let mut context: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        context[key] = value;
        std::fs::write(path, context.to_string()).unwrap();
        let output = read(&fixture);
        assert!(!output.status.success());
        assert!(output.stdout.is_empty());
        assert_eq!(
            std::fs::read_to_string(&fixture.calls).unwrap(),
            "context\n"
        );
    }
}

#[test]
fn incomplete_server_identity_refuses_before_config_or_export() {
    for (key, value) in [
        ("server_host", None),
        ("server_port", None),
        ("server_host", Some(json!(""))),
        ("server_host", Some(json!(" \t\r\n"))),
        ("server_port", Some(json!(0))),
        ("server_host", Some(Value::Null)),
        ("server_port", Some(Value::Null)),
    ] {
        let fixture = capture_fixture();
        let path = fixture.root.join("context.json");
        let mut context: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        if let Some(value) = value {
            context[key] = value;
        } else {
            context.as_object_mut().unwrap().remove(key);
        }
        std::fs::write(path, context.to_string()).unwrap();
        let output = read(&fixture);
        assert!(!output.status.success(), "accepted {key}: {context}");
        assert!(output.stdout.is_empty());
        assert!(
            String::from_utf8_lossy(&output.stderr).contains("supported project and Dolt route")
        );
        assert_eq!(
            std::fs::read_to_string(&fixture.calls).unwrap(),
            "context\n"
        );
    }
}

#[test]
fn valid_server_and_embedded_context_contracts_remain_supported() {
    for (mode, host, port) in [
        ("server", Some("127.0.0.1"), Some(13307)),
        ("server", Some(" 127.0.0.1 "), Some(1)),
        ("embedded", None, None),
        ("embedded", Some(""), Some(0)),
    ] {
        let fixture = capture_fixture();
        let path = fixture.root.join("context.json");
        let mut context: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        context["dolt_mode"] = json!(mode);
        context.as_object_mut().unwrap().remove("server_host");
        context.as_object_mut().unwrap().remove("server_port");
        if let Some(host) = host {
            context["server_host"] = json!(host);
        }
        if let Some(port) = port {
            context["server_port"] = json!(port);
        }
        for name in ["context.json", "after-context.json"] {
            std::fs::write(fixture.root.join(name), context.to_string()).unwrap();
        }
        let output = read(&fixture);
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let preview: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(preview["source"]["capture"]["route"]["dolt_mode"], mode);
        assert_eq!(
            std::fs::read_to_string(&fixture.calls).unwrap(),
            "context\nconfig\nexport\nexport\nconfig\ncontext\n"
        );
        assert!(fixture.launched().is_empty());
        assert!(!fixture.run_dir.exists());
    }
}

#[test]
fn malformed_duplicate_and_failed_exports_never_produce_a_preview() {
    for data in [
        "not json\n".to_string(),
        inventory() + "{\"id\":\"grv-4\",\"issue_type\":\"epic\",\"status\":\"open\"}\n",
        inventory() + &inventory(),
    ] {
        let fixture = capture_fixture();
        for name in ["export.jsonl", "after-export.jsonl"] {
            std::fs::write(fixture.root.join(name), &data).unwrap();
        }
        let output = read(&fixture);
        assert!(!output.status.success());
        assert!(output.stdout.is_empty());
    }
    let fixture = capture_fixture();
    std::fs::write(fixture.root.join("export-error"), "").unwrap();
    let output = read(&fixture);
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    assert!(!String::from_utf8_lossy(&output.stderr).contains("private tracker error"));
}

#[test]
fn stale_capture_is_discarded_even_when_bytes_and_route_match() {
    let fixture = capture_fixture();
    std::fs::write(fixture.root.join("slow"), "").unwrap();
    let output = read(&fixture);
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains("capture is stale"));
}

#[test]
fn fresh_reads_reject_offline_inputs_and_orchestration() {
    for options in [
        vec!["--export", "unused.jsonl"],
        vec!["--orchestrate", "--allow-bead", "grv-5"],
    ] {
        let fixture = capture_fixture();
        let output = fixture
            .command()
            .args(["coord", "plan", "--project-dir"])
            .arg(&fixture.project)
            .args(["--root", "grove:grv-4", "--read-export"])
            .args(options)
            .output()
            .unwrap();
        assert!(!output.status.success());
        assert!(!fixture.calls.exists());
    }
}

#[test]
fn exclusions_and_indeterminate_effective_config_refuse_before_export() {
    let base = json!([
        {"key":"export.auto","value":"false","source":"default"},
        {"key":"export.path","value":"issues.jsonl","source":"default"}
    ]);
    for data in [
        "not json".to_string(),
        "[]".to_string(),
        "{}".to_string(),
        {
            let mut entries = base.clone();
            entries.as_array_mut().unwrap().push(json!({"key":"export.exclude_owners","value":"excluded@example.invalid","source":"config.yaml"}));
            entries.to_string()
        },
        {
            let mut entries = base.clone();
            entries
                .as_array_mut()
                .unwrap()
                .push(json!({"key":"export.exclude_owners","value":null,"source":"config.yaml"}));
            entries.to_string()
        },
        {
            let mut entries = base.clone();
            let duplicate = entries[0].clone();
            entries.as_array_mut().unwrap().push(duplicate);
            entries.to_string()
        },
    ] {
        let fixture = capture_fixture();
        std::fs::write(fixture.root.join("config.json"), data).unwrap();
        let output = read(&fixture);
        assert!(!output.status.success());
        assert!(output.stdout.is_empty());
        assert!(!String::from_utf8_lossy(&output.stderr).contains("excluded@example.invalid"));
        assert_eq!(
            std::fs::read_to_string(&fixture.calls).unwrap(),
            "context\nconfig\n"
        );
    }
    let fixture = capture_fixture();
    std::fs::write(fixture.root.join("config-error"), "").unwrap();
    assert!(!read(&fixture).status.success());
}

#[test]
fn changed_or_excluded_config_after_sampling_refuses() {
    for entry in [
        json!({"key":"export.exclude_owners","value":"excluded@example.invalid","source":"config.yaml"}),
        json!({"key":"export.exclude_owners","value":"","source":"config.yaml"}),
    ] {
        let fixture = capture_fixture();
        let path = fixture.root.join("after-config.json");
        let mut entries: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        entries.as_array_mut().unwrap().push(entry);
        std::fs::write(path, entries.to_string()).unwrap();
        let output = read(&fixture);
        assert!(!output.status.success());
        assert!(output.stdout.is_empty());
    }
}

#[test]
fn invalid_tagged_records_fail_without_disclosing_memory_content() {
    for row in [
        json!({"_type":"other","key":"private-key","value":"private-value"}),
        json!({"_type":12,"id":"grv-ambiguous","issue_type":"task","status":"open"}),
        json!({"_type":{},"id":"grv-ambiguous","issue_type":"task","status":"open"}),
        json!({"_type":["issue"],"id":"grv-ambiguous","issue_type":"task","status":"open"}),
        json!({"_type":"Issue","id":"grv-ambiguous","issue_type":"task","status":"open"}),
        json!({"_type":"memory","key":"private-key"}),
        json!({"_type":"issue","key":"private-key","value":"private-value"}),
        json!({"_type":"memory","key":12,"value":"private-value"}),
        json!({"_type":"memory","key":"private-key","value":12}),
        json!({"_type":"memory","key":"","value":"private-value"}),
        json!({"_type":"memory","key":" \t","value":"private-value"}),
        json!({"_type":"memory","key":"invented-key","value":"private-value"}),
        json!({"_type":"memory","key":"private-key","value":"private-value","id":"grv-ambiguous"}),
        json!({"_type":null,"id":"grv-ambiguous","issue_type":"task","status":"open"}),
    ] {
        let fixture = capture_fixture();
        for name in ["export.jsonl", "after-export.jsonl"] {
            std::fs::write(fixture.root.join(name), format!("{}{row}\n", inventory())).unwrap();
        }
        let output = read(&fixture);
        assert!(!output.status.success());
        assert!(output.stdout.is_empty());
        let error = String::from_utf8_lossy(&output.stderr);
        assert!(!error.contains("private-key") && !error.contains("private-value"));
    }
    let fixture = capture_fixture();
    for name in ["export.jsonl", "after-export.jsonl"] {
        std::fs::write(fixture.root.join(name), format!("{}{{\"_type\":\"memory\",\"key\":\"a\",\"key\":\"b\",\"value\":\"private-value\"}}\n", inventory())).unwrap();
    }
    assert!(!read(&fixture).status.success());
}
