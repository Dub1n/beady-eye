//! Exercise the settings drawer through the installed Viewer key routing.

mod terminal;

use std::fs;

use terminal::driver::{Driven, GIVING_UP};
use terminal::shims::ShimmedTracker;
use terminal::{a_home_naming_one_project_settled, rows_drawn, window_over};

const TREE: &str = r#"[{"id":"ark-1","title":"Catalogue the folios","status":"open","priority":2,"issue_type":"task"}]"#;

#[test]
fn workspace_observation_toggle_requires_confirmation_and_preserves_other_settings() {
    let home = a_home_naming_one_project_settled("workspace-observation", "\n# Keep this.\n");
    let path = home.join(".config/beady-eye/config.toml");
    let original = fs::read_to_string(&path).unwrap();
    let tracker = ShimmedTracker::beside(&home);
    tracker.holds(TREE);
    let mut viewer = Driven::bdi(28, 100, home, &tracker.environment());
    viewer.read_until(b"Catalogue", GIVING_UP);
    viewer.send(b"g\r");
    viewer.read_until(b"Toggle live OmO observation", GIVING_UP);

    viewer.send(b"m");
    viewer.read_until(b"Disable live OmO observation", GIVING_UP);
    let cancel = viewer.send(b"\x1b");
    viewer.answer_to(cancel, GIVING_UP);
    assert_eq!(fs::read_to_string(&path).unwrap(), original);

    let toggle = viewer.send(b"m\r");
    viewer.answer_to(toggle, GIVING_UP);
    let repaint = viewer.resize(29, 100);
    viewer.answer_to(repaint, GIVING_UP);
    let off = fs::read_to_string(&path).unwrap();
    assert!(off.contains("# Keep this."));
    let mut edited: toml::Table = toml::from_str(&off).unwrap();
    let project = edited.get_mut("projects").unwrap().as_array_mut().unwrap()[0]
        .as_table_mut()
        .unwrap();
    assert_eq!(
        project.remove("observe_omo").unwrap().as_bool(),
        Some(false)
    );
    assert_eq!(edited, toml::from_str::<toml::Table>(&original).unwrap());

    viewer.send(b"m");
    viewer.read_until(b"Enable live OmO observation", GIVING_UP);
    let confirm = viewer.send(b"\r");
    viewer.answer_to(confirm, GIVING_UP);
    let on: toml::Table = toml::from_str(&fs::read_to_string(path).unwrap()).unwrap();
    assert_eq!(on["projects"][0]["observe_omo"].as_bool(), Some(true));
}

#[test]
fn settings_save_only_the_confirmed_edit_and_cancel_unwritten_input() {
    let home = a_home_naming_one_project_settled(
        "settings-confirm",
        "\n# Keep this comment.\n[row]\ncompact = true\n",
    );
    let path = home.join(".config/beady-eye/config.toml");
    let original = fs::read_to_string(&path).unwrap();
    let tracker = ShimmedTracker::beside(&home);
    tracker.holds(TREE);
    let mut viewer = Driven::bdi(24, 50, home, &tracker.environment());
    viewer.read_until(b"Catalogue", GIVING_UP);

    viewer.send(b",");
    viewer.read_until(b"Viewer settings", GIVING_UP);
    let repaint = viewer.resize(25, 50);
    let settings = viewer.answer_to(repaint, GIVING_UP);
    assert_eq!(window_over(&settings).as_deref(), Some("Viewer settings"));
    assert!(
        rows_drawn(&settings)
            .iter()
            .any(|row| row.contains("double_click_millis =")
                && !row.contains("double_click_millis = 200")),
        "{settings:?}"
    );

    viewer.send(b"not_");
    let enter = viewer.send(b"\r");
    viewer.answer_to(enter, GIVING_UP);
    let repaint = viewer.resize(26, 50);
    assert_eq!(
        window_over(&viewer.answer_to(repaint, GIVING_UP)).as_deref(),
        Some("Viewer settings")
    );
    assert_eq!(fs::read_to_string(&path).unwrap(), original);
    let cancel = viewer.send(b"\x1b");
    viewer.answer_to(cancel, GIVING_UP);
    assert_eq!(fs::read_to_string(&path).unwrap(), original);

    viewer.send(b",");
    viewer.read_until(b"Viewer settings", GIVING_UP);
    viewer.send(b"999");
    let dismiss = viewer.send(b",");
    viewer.answer_to(dismiss, GIVING_UP);
    assert_eq!(fs::read_to_string(&path).unwrap(), original);

    viewer.send(b",");
    viewer.read_until(b"Viewer settings", GIVING_UP);
    viewer.send(b"155");
    let save = viewer.send(b"\r");
    viewer.answer_to(save, GIVING_UP);
    let repaint = viewer.resize(27, 50);
    assert!(window_over(&viewer.answer_to(repaint, GIVING_UP)).is_none());

    let saved = fs::read_to_string(&path).unwrap();
    assert!(saved.contains("# Keep this comment."));
    let original = toml::from_str::<toml::Table>(&original).unwrap();
    let mut saved = toml::from_str::<toml::Table>(&saved).unwrap();
    let tui = saved.remove("tui").unwrap();
    assert_eq!(tui.as_table().unwrap().len(), 1);
    assert_eq!(tui["double_click_millis"].as_integer(), Some(155));
    assert_eq!(saved, original);

    viewer.send(b",");
    viewer.read_until(b"Viewer settings", GIVING_UP);
    viewer.send(b"\x15");
    viewer.send(b"999");
    let closing = viewer.send(b"\x03");
    viewer.answer_to(closing, GIVING_UP);
    let closed = fs::read_to_string(&path).unwrap();
    let closed = toml::from_str::<toml::Table>(&closed).unwrap();
    assert_eq!(closed["tui"]["double_click_millis"].as_integer(), Some(155));
}

#[test]
fn a_discovery_only_launch_can_save_settings_without_pinning_a_project() {
    let home = a_home_naming_one_project_settled("settings-discovery", "");
    let path = home.join(".config/beady-eye/config.toml");
    fs::remove_file(&path).unwrap();
    let tracker = ShimmedTracker::beside(&home);
    tracker.holds(TREE);
    tracker.tracks(&home);
    let mut env = tracker.environment();
    env.push(("BDI_PROJECT".into(), "arkham".into()));
    let mut viewer = Driven::bdi(24, 72, home.clone(), &env);
    viewer.read_until(b"Catalogue", GIVING_UP);
    viewer.send(b",");
    viewer.read_until(b"Viewer settings", GIVING_UP);
    viewer.send(b"321");
    let save = viewer.send(b"\r");
    viewer.answer_to(save, GIVING_UP);
    let repaint = viewer.resize(25, 72);
    let screen = viewer.answer_to(repaint, GIVING_UP);
    assert!(
        window_over(&screen).is_none(),
        "{}",
        rows_drawn(&screen).join("\n")
    );
    let saved = fs::read_to_string(path).unwrap();
    let table = toml::from_str::<toml::Table>(&saved).unwrap();
    assert_eq!(table.len(), 1);
    assert_eq!(table["tui"]["double_click_millis"].as_integer(), Some(321));
    let mut reopened = Driven::bdi(24, 72, home, &env);
    reopened.read_until(b"Catalogue", GIVING_UP);
    reopened.send(b",");
    reopened.read_until(b"Viewer settings", GIVING_UP);
    let repaint = reopened.resize(25, 72);
    let rows = rows_drawn(&reopened.answer_to(repaint, GIVING_UP));
    assert!(
        rows.iter()
            .any(|row| row.contains("double_click_millis = 321")),
        "{}",
        rows.join("\n")
    );
}
