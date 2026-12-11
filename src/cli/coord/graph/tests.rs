use super::*;

#[test]
fn outside_blocker_never_joins_ownership_and_missing_blocker_waits() {
    let beads = serde_json::from_str(
        r#"[
      {"id":"grv-4","status":"open","issue_type":"epic"},
      {"id":"grv-7","status":"open","issue_type":"task","dependencies":[
        {"depends_on_id":"grv-4","type":"parent-child"},
        {"depends_on_id":"grv-9","type":"blocks"},
        {"depends_on_id":"fen-9","type":"blocks"}]},
      {"id":"grv-9","status":"closed","issue_type":"gate"}
    ]"#,
    )
    .unwrap();
    let nodes = ownership(&Scope::Tree("grove:grv-4".parse().unwrap()), beads, None).unwrap();
    assert_eq!(
        nodes
            .iter()
            .map(|node| node.id.as_str())
            .collect::<Vec<_>>(),
        ["grv-4", "grv-7"]
    );
    assert!(matches!(
        nodes[1].disposition,
        Disposition::WaitingForBlocker
    ));
    assert!(matches!(nodes[1].blockers["grv-9"], Blocker::ClosedGate));
    assert!(matches!(nodes[1].blockers["fen-9"], Blocker::Missing));
}

#[test]
fn ownership_cycle_refuses_the_preview() {
    let beads = serde_json::from_str(
        r#"[
        {"id":"grv-4","status":"open","issue_type":"epic","parent":"grv-7"},
        {"id":"grv-7","status":"open","issue_type":"task","parent":"grv-4"}
    ]"#,
    )
    .unwrap();
    let result = ownership(&Scope::Tree("grove:grv-4".parse().unwrap()), beads, None);
    assert!(result.unwrap_err().to_string().contains("ownership tree"));
}

#[test]
fn blocker_cycle_is_reported_without_dispatching_its_dependents() {
    let beads = serde_json::from_str(
        r#"[
        {"id":"grv-4","status":"open","issue_type":"epic"},
        {"id":"grv-5","status":"open","issue_type":"task","parent":"grv-4",
         "dependencies":[{"depends_on_id":"grv-6","type":"blocks"}]},
        {"id":"grv-6","status":"open","issue_type":"task",
         "dependencies":[{"depends_on_id":"grv-7","type":"blocks"}]},
        {"id":"grv-7","status":"open","issue_type":"task",
         "dependencies":[{"depends_on_id":"grv-6","type":"blocks"}]}
    ]"#,
    )
    .unwrap();
    let nodes = ownership(&Scope::Tree("grove:grv-4".parse().unwrap()), beads, None).unwrap();
    assert_eq!(nodes[1].id, "grv-5");
    assert!(matches!(nodes[1].disposition, Disposition::DependencyCycle));
}

#[test]
fn inventory_retains_disconnected_issues_and_every_dependency_kind() {
    let beads = serde_json::from_str(
        r#"[
        {"id":"grv-5","status":"open","issue_type":"task","dependencies":[
            {"depends_on_id":"grv-6","type":"related"},
            {"depends_on_id":"grv-6","type":"blocks"},
            {"depends_on_id":"fen-9","type":"custom"}
        ]},
        {"id":"grv-6","status":"closed","issue_type":"task"},
        {"id":"grv-9","status":"open","issue_type":"epic"}
    ]"#,
    )
    .unwrap();
    let nodes = ownership(&Scope::AllIssues("grove".parse().unwrap()), beads, None).unwrap();
    let wire = serde_json::to_value(nodes).unwrap();
    assert_eq!(wire[2]["id"], "grv-9");
    assert_eq!(
        wire[0]["dependencies"],
        serde_json::json!([
            {"depends_on_id":"fen-9","type":"custom"},
            {"depends_on_id":"grv-6","type":"blocks"},
            {"depends_on_id":"grv-6","type":"related"}
        ])
    );
}

#[test]
fn once_encoded_work_preserves_writer_acceptance() {
    let proof = serde_json::json!({
        "passed": true, "receipt": {"path": "receipt.json", "sha256": "a".repeat(64)}
    });
    let record = serde_json::json!({
        "version":1,"paths":["src"],"attempt":{"id":"11111111-1111-4111-8111-111111111111"},
        "checked": proof,"accepted":proof
    });
    let encoded = serde_json::to_string(&record).unwrap();
    let wire = serde_json::json!([
        {"id":"grv-4","issue_type":"epic","status":"open"},
        {"id":"grv-5","issue_type":"task","status":"closed","parent":"grv-4",
         "assignee":"omo:11111111-1111-4111-8111-111111111111",
         "metadata":{"qrclipWork":encoded}},
        {"id":"grv-6","issue_type":"task","status":"open","parent":"grv-4",
         "dependencies":[{"depends_on_id":"grv-5","type":"blocks"}]}
    ]);
    // Use the real JSON boundary: RawValue holds a slice of the wire, not a Value.
    let beads = serde_json::from_slice(&serde_json::to_vec(&wire).unwrap()).unwrap();
    let nodes = ownership(&Scope::Tree("grove:grv-4".parse().unwrap()), beads, None).unwrap();
    assert!(matches!(
        nodes[1].disposition,
        Disposition::RecordedAccepted
    ));
    assert!(matches!(nodes[2].disposition, Disposition::Ready));
}

#[test]
fn export_inherits_ancestor_blocks_but_native_readiness_keeps_its_contract() {
    let wire = serde_json::json!([
        {"id":"grv-root","issue_type":"epic","status":"open","dependencies":[
            {"depends_on_id":"grv-blocker","type":"blocks"}]},
        {"id":"grv-middle","issue_type":"task","status":"open","parent":"grv-root"},
        {"id":"grv-leaf","issue_type":"task","status":"open","dependencies":[
            {"depends_on_id":"grv-middle","type":"parent-child"},
            {"depends_on_id":"grv-done","type":"blocks"}]},
        {"id":"grv-done","issue_type":"gate","status":"closed"},
        {"id":"grv-blocker","issue_type":"task","status":"open"}
    ]);
    let bytes = serde_json::to_vec(&wire).unwrap();
    // An ancestor outside the selected tree still contributes from the full index.
    let scope = Scope::Tree("grove:grv-middle".parse().unwrap());
    let nodes = ownership(&scope, serde_json::from_slice(&bytes).unwrap(), None).unwrap();
    let leaf = nodes.iter().find(|node| node.id == "grv-leaf").unwrap();
    assert!(matches!(leaf.disposition, Disposition::WaitingForBlocker));
    assert_eq!(leaf.blockers.len(), 1);
    assert!(matches!(leaf.blockers["grv-done"], Blocker::ClosedGate));
    assert!(matches!(&leaf.inherited_readiness,
        Some(InheritedReadiness::WaitingForBlocker { ancestor, blocker })
        if ancestor == "grv-root" && blocker == "grv-blocker"));

    let ready = BTreeSet::from(["grv-leaf".to_owned()]);
    let nodes = ownership(
        &scope,
        serde_json::from_slice(&bytes).unwrap(),
        Some(&ready),
    )
    .unwrap();
    let leaf = nodes.iter().find(|node| node.id == "grv-leaf").unwrap();
    assert!(matches!(leaf.disposition, Disposition::Ready));
    assert!(leaf.inherited_readiness.is_none());
}

#[test]
fn export_ancestry_distinguishes_terminal_related_missing_unsupported_and_cycles() {
    for (
        parent_status,
        target_status,
        edge_kind,
        missing_target,
        missing_parent,
        cycle,
        expected,
    ) in [
        ("open", "closed", "blocks", false, false, false, "clear"),
        ("open", "pinned", "blocks", false, false, false, "clear"),
        ("closed", "open", "blocks", false, false, false, "clear"),
        ("pinned", "open", "blocks", false, false, false, "clear"),
        ("open", "open", "related", false, false, false, "clear"),
        ("open", "open", "related", true, false, false, "clear"),
        ("open", "open", "blocks", true, false, false, "unavailable"),
        ("open", "open", "blocks", false, true, false, "unavailable"),
        (
            "open",
            "closed",
            "waits-for",
            false,
            false,
            false,
            "unavailable",
        ),
        (
            "open",
            "closed",
            "blocks",
            false,
            false,
            true,
            "ownership_cycle",
        ),
    ] {
        let mut rows = vec![
            serde_json::json!({"id":"grv-leaf","issue_type":"task","status":"open","parent":"grv-parent"}),
            serde_json::json!({"id":"grv-parent","issue_type":"epic","status":parent_status,
                "dependencies":[{"depends_on_id":"grv-target","type":edge_kind}]}),
            serde_json::json!({"id":"grv-target","issue_type":"task","status":target_status}),
        ];
        if cycle {
            // The leaf descends from, but is not a member of, an ownership cycle.
            rows[1]["parent"] = serde_json::json!("grv-parent");
        }
        if missing_target {
            rows.pop();
        }
        if missing_parent {
            rows.remove(1);
        }
        let bytes = serde_json::to_vec(&rows).unwrap();
        let nodes = ownership(
            &Scope::AllIssues("grove".parse().unwrap()),
            serde_json::from_slice(&bytes).unwrap(),
            None,
        )
        .unwrap();
        let leaf = nodes.iter().find(|node| node.id == "grv-leaf").unwrap();
        let wire = serde_json::to_value(leaf).unwrap();
        assert_eq!(wire["inherited_readiness"]["status"], expected, "{rows:?}");
        assert_eq!(
            matches!(leaf.disposition, Disposition::Ready),
            expected == "clear",
            "{rows:?}"
        );
    }
}

#[test]
fn closed_middle_ancestor_stops_blocking_propagation() {
    let beads = serde_json::from_str(r#"[
        {"id":"grv-root","issue_type":"epic","status":"open","dependencies":[{"depends_on_id":"grv-target","type":"blocks"}]},
        {"id":"grv-middle","issue_type":"task","status":"closed","parent":"grv-root"},
        {"id":"grv-leaf","issue_type":"task","status":"open","parent":"grv-middle"},
        {"id":"grv-target","issue_type":"task","status":"open"}
    ]"#).unwrap();
    let nodes = ownership(&Scope::AllIssues("grove".parse().unwrap()), beads, None).unwrap();
    let leaf = nodes.iter().find(|node| node.id == "grv-leaf").unwrap();
    assert!(matches!(leaf.disposition, Disposition::Ready));
}

#[test]
fn malformed_encoded_work_reports_bead_not_payload_even_outside_a_root() {
    for payload in [
        "private error payload",
        "[]",
        "\"{}\"",
        "null",
        "{\"version\":\"private-value\"}",
    ] {
        let wire = serde_json::json!([
            {"id":"grv-4","issue_type":"epic","status":"open"},
            {"id":"grv-9","issue_type":"task","status":"open","metadata":{"qrclipWork":payload}}
        ]);
        let beads = serde_json::from_slice(&serde_json::to_vec(&wire).unwrap()).unwrap();
        let result = ownership(&Scope::Tree("grove:grv-4".parse().unwrap()), beads, None);
        let error = result.unwrap_err().to_string();
        assert!(error.contains("metadata.qrclipWork for bead grv-9"));
        assert!(!error.contains(payload));
    }
}
