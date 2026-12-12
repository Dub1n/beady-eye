//! Editable global Viewer settings, kept as a TOML document so unrelated
//! formatting and comments survive a save.
// allow: SIZE_OK — one TOML edit-and-commit transaction with colocated tests;
// splitting it would exceed the bead's assigned paths.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use tempfile::Builder;
use thiserror::Error;
use toml_edit::{DocumentMut, Item};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Field {
    pub section: &'static str,
    pub key: &'static str,
    pub value: String,
}

#[derive(Debug, Error)]
pub(crate) enum Error {
    #[error("reading Viewer settings at {path}: {source}")]
    Read {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("parsing Viewer settings at {path}: {source}")]
    Parse {
        path: PathBuf,
        #[source]
        source: toml_edit::TomlError,
    },
    #[error("field {section}.{key} is not a valid TOML value: {source}")]
    Value {
        section: &'static str,
        key: &'static str,
        #[source]
        source: toml_edit::TomlError,
    },
    #[error("there is no Viewer setting at field index {0}")]
    UnknownField(usize),
    #[error("workspace {0} has no explicit [[projects]] entry in this config")]
    WorkspaceNotConfigured(String),
    #[error("validating Viewer settings: {0}")]
    Validate(#[source] anyhow::Error),
    #[error("Viewer settings changed outside this editor: {0}")]
    Conflict(PathBuf),
    #[error("Viewer settings path is a symbolic link: {0}")]
    Symlink(PathBuf),
    #[error("writing Viewer settings at {path}: {source}")]
    Write {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
}

#[derive(Debug, Clone, Copy)]
struct Setting {
    label: &'static str,
    section: &'static str,
    key: &'static str,
    alias: Option<&'static str>,
}

impl Setting {
    const fn new(
        location: (&'static str, &'static str),
        key: &'static str,
        alias: Option<&'static str>,
    ) -> Self {
        Self {
            label: location.0,
            section: location.1,
            key,
            alias,
        }
    }
}

const SETTINGS: &[Setting] = &[
    Setting::new(("TUI", "tui"), "double_click_millis", None),
    Setting::new(("TUI", "tui"), "refresh_seconds", None),
    Setting::new(("TUI", "tui"), "unanswered_after_seconds", None),
    Setting::new(("TUI", "tui"), "tail_refresh_millis", None),
    Setting::new(("TUI", "tui"), "wheel_notch_lines", None),
    Setting::new(("Rows", "row"), "compact", None),
    Setting::new(("Rows", "row"), "show_ids", None),
    Setting::new(("Rows", "row"), "indent", None),
    Setting::new(("Rows", "row"), "ascii", None),
    Setting::new(("Rows", "row"), "colour_brackets", None),
    Setting::new(("Rows", "row"), "hide_root_indent", Some("root_indent")),
    Setting::new(("Rows", "row"), "search_mode", None),
    Setting::new(("Rows", "row"), "sticky_headers", None),
    Setting::new(("Rows", "row"), "preview_min_height", None),
    Setting::new(("Rows", "row"), "dependencies", None),
    Setting::new(("Rows", "row"), "identity", None),
    Setting::new(("Rows", "row"), "title", None),
    Setting::new(("Rows", "row"), "state", None),
    Setting::new(("Rows", "row"), "open_id", None),
    Setting::new(("Theme", "theme"), "background", None),
    Setting::new(("Tail", "tail"), "crop", None),
    Setting::new(("Anomalies", "anomalies"), "stale_claim_days", None),
    Setting::new(("Join", "join"), "pane_key", None),
    Setting::new(("Join", "join"), "agent_session_key", None),
    Setting::new(("Delivery", "delivery"), "outside_key", None),
    Setting::new(("Delivery", "delivery"), "outcome_label", None),
    Setting::new(("Roots", "roots"), "explicit", None),
    Setting::new(("Global settings", ""), "badges", None),
    Setting::new(("Global settings", ""), "views", None),
    Setting::new(("Global settings", ""), "hide_titles", None),
    Setting::new(("Global settings", ""), "fixture_filters", None),
];

#[derive(Debug)]
pub(crate) struct Draft {
    path: PathBuf,
    original: Option<String>,
    permissions: Option<fs::Permissions>,
    fields: Vec<Field>,
    initial_values: Vec<String>,
}

impl Draft {
    /// Opens the existing settings file, or starts from an empty document.
    pub(crate) fn open(path: &Path) -> Result<Self, Error> {
        let (original, permissions) = match fs::symlink_metadata(path) {
            Ok(metadata) => {
                let text = fs::read_to_string(path).map_err(|source| Error::Read {
                    path: path.to_path_buf(),
                    source,
                })?;
                (Some(text), Some(metadata.permissions()))
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => (None, None),
            Err(source) => {
                return Err(Error::Read {
                    path: path.to_path_buf(),
                    source,
                });
            }
        };
        let document = match original.as_deref() {
            Some(text) => text.parse().map_err(|source| Error::Parse {
                path: path.to_path_buf(),
                source,
            })?,
            None => DocumentMut::new(),
        };
        let fields: Vec<Field> = SETTINGS
            .iter()
            .map(|setting| Field {
                section: setting.label,
                key: setting.key,
                value: item(&document, setting).map_or_else(String::new, editable_value),
            })
            .collect();
        let initial_values = fields.iter().map(|field| field.value.clone()).collect();
        Ok(Self {
            path: path.to_path_buf(),
            original,
            permissions,
            fields,
            initial_values,
        })
    }

    pub(crate) fn fields(&self) -> &[Field] {
        &self.fields
    }

    /// Replaces one allowlisted value with a TOML value snippet; an empty
    /// value clears that setting.
    pub(crate) fn set(&mut self, index: usize, value: String) -> Option<()> {
        let field = self.fields.get_mut(index)?;
        field.value = value;
        Some(())
    }

    /// Validates and atomically saves changed settings without replacing a
    /// symlink or a file changed since this draft was opened.
    pub(crate) fn save(
        &self,
        validate: impl FnOnce(&str) -> anyhow::Result<()>,
    ) -> Result<(), Error> {
        let mut document = self.document()?;
        if self
            .fields
            .iter()
            .zip(&self.initial_values)
            .all(|(field, initial)| &field.value == initial)
        {
            return Ok(());
        }
        for (index, setting) in SETTINGS.iter().enumerate() {
            let value = &self.fields[index].value;
            if value == &self.initial_values[index] {
                continue;
            }
            if value.trim().is_empty() {
                remove(&mut document, setting);
                continue;
            }
            let snippet = format!("{} = {value}", setting.key);
            let parsed: DocumentMut = snippet.parse().map_err(|source| Error::Value {
                section: setting.label,
                key: setting.key,
                source,
            })?;
            let value = parsed
                .get(setting.key)
                .cloned()
                .ok_or(Error::UnknownField(index))?;
            put(&mut document, setting, value);
        }
        self.persist(document, validate)
    }

    fn document(&self) -> Result<DocumentMut, Error> {
        match self.original.as_deref() {
            Some(text) => text.parse().map_err(|source| Error::Parse {
                path: self.path.clone(),
                source,
            }),
            None => Ok(DocumentMut::new()),
        }
    }

    fn persist(
        &self,
        document: DocumentMut,
        validate: impl FnOnce(&str) -> anyhow::Result<()>,
    ) -> Result<(), Error> {
        let text = document.to_string();
        if self.original.as_deref().unwrap_or_default() == text {
            return Ok(());
        }
        validate(&text).map_err(Error::Validate)?;
        if let Some(parent) = parent(&self.path) {
            let mut directories = fs::DirBuilder::new();
            directories.recursive(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::DirBuilderExt as _;
                directories.mode(0o700);
            }
            if !parent.exists() {
                directories.create(parent).map_err(|source| Error::Write {
                    path: parent.to_path_buf(),
                    source,
                })?;
            }
        }
        let parent = parent(&self.path).unwrap_or_else(|| Path::new("."));
        let mut temporary = Builder::new()
            .prefix(".bdi-settings-")
            .tempfile_in(parent)
            .map_err(|source| Error::Write {
                path: self.path.clone(),
                source,
            })?;
        temporary
            .write_all(text.as_bytes())
            .map_err(|source| Error::Write {
                path: self.path.clone(),
                source,
            })?;
        if let Some(permissions) = &self.permissions {
            temporary
                .as_file()
                .set_permissions(permissions.clone())
                .map_err(|source| Error::Write {
                    path: self.path.clone(),
                    source,
                })?;
        }
        match &self.original {
            Some(original) => {
                let metadata = fs::symlink_metadata(&self.path)
                    .map_err(|_| Error::Conflict(self.path.clone()))?;
                if metadata.file_type().is_symlink() {
                    return Err(Error::Symlink(self.path.clone()));
                }
                let current = fs::read_to_string(&self.path)
                    .map_err(|_| Error::Conflict(self.path.clone()))?;
                if current != *original {
                    return Err(Error::Conflict(self.path.clone()));
                }
                temporary
                    .persist(&self.path)
                    .map_err(|error| Error::Write {
                        path: self.path.clone(),
                        source: error.error,
                    })?;
            }
            None => {
                temporary.persist_noclobber(&self.path).map_err(|error| {
                    if error.error.kind() == std::io::ErrorKind::AlreadyExists {
                        Error::Conflict(self.path.clone())
                    } else {
                        Error::Write {
                            path: self.path.clone(),
                            source: error.error,
                        }
                    }
                })?;
            }
        }
        Ok(())
    }
}

/// The project, original file and intended action are captured before
/// confirmation. A file edited in the meantime is not overwritten.
pub(crate) struct ObserverToggle {
    file: Draft,
    document: DocumentMut,
    pub project: String,
    pub enabled: bool,
}

impl ObserverToggle {
    pub(crate) fn open(path: &Path, project: &str) -> Result<Self, Error> {
        let file = Draft::open(path)?;
        let mut document = file.document()?;
        let entry = document
            .get_mut("projects")
            .and_then(Item::as_array_of_tables_mut)
            .and_then(|rows| {
                rows.iter_mut()
                    .find(|row| row.get("name").and_then(Item::as_str) == Some(project))
            })
            .ok_or_else(|| Error::WorkspaceNotConfigured(project.into()))?;
        let enabled = !entry
            .get("observe_omo")
            .and_then(Item::as_bool)
            .unwrap_or(true);
        match entry.get_mut("observe_omo") {
            Some(Item::Value(toml_edit::Value::Boolean(previous))) => {
                let mut value = toml_edit::Formatted::new(enabled);
                *value.decor_mut() = previous.decor().clone();
                *previous = value;
            }
            _ => {
                entry["observe_omo"] = toml_edit::value(enabled);
            }
        }
        Ok(Self {
            file,
            document,
            project: project.into(),
            enabled,
        })
    }

    pub(crate) fn save(
        &self,
        validate: impl FnOnce(&str) -> anyhow::Result<()>,
    ) -> Result<(), Error> {
        self.file.persist(self.document.clone(), validate)
    }
}

/// Whether a parsed config contains only settings editable by the Viewer.
pub(crate) fn preferences_only(table: &toml::Table) -> bool {
    table.iter().all(|(section, value)| {
        if SETTINGS
            .iter()
            .any(|setting| setting.section.is_empty() && setting.key == section)
        {
            return value.is_array() || value.is_table();
        }
        let Some(fields) = value.as_table() else {
            return false;
        };
        SETTINGS.iter().any(|setting| setting.section == section)
            && fields.keys().all(|key| {
                SETTINGS.iter().any(|setting| {
                    setting.section == section
                        && (setting.key == key || setting.alias == Some(key.as_str()))
                })
            })
    })
}

fn editable_value(item: &Item) -> String {
    let Ok(mut value) = item.clone().into_value() else {
        return item.to_string().trim().to_owned();
    };
    value.decor_mut().clear();
    value.to_string()
}

fn parent(path: &Path) -> Option<&Path> {
    path.parent()
        .filter(|parent| !parent.as_os_str().is_empty())
}

fn item<'a>(document: &'a DocumentMut, setting: &Setting) -> Option<&'a Item> {
    let key = setting
        .alias
        .filter(|alias| {
            document
                .get(setting.section)
                .and_then(|table| table.get(*alias))
                .is_some()
        })
        .unwrap_or(setting.key);
    if setting.section.is_empty() {
        document.get(key)
    } else {
        document
            .get(setting.section)
            .and_then(|table| table.get(key))
    }
}

fn put(document: &mut DocumentMut, setting: &Setting, value: Item) {
    let key = setting
        .alias
        .filter(|alias| {
            document
                .get(setting.section)
                .and_then(|table| table.get(*alias))
                .is_some()
        })
        .unwrap_or(setting.key);
    let existing = if setting.section.is_empty() {
        document.get_mut(key)
    } else {
        document
            .get_mut(setting.section)
            .and_then(|table| table.get_mut(key))
    };
    if let (Some(existing), Some(new_value)) = (existing, value.as_value().cloned()) {
        if let Some(old_value) = existing.as_value() {
            let mut new_value = new_value;
            *new_value.decor_mut() = old_value.decor().clone();
            *existing = Item::Value(new_value);
            return;
        }
    }
    if setting.section.is_empty() {
        document[key] = value;
    } else {
        document[setting.section][key] = value;
    }
}

fn remove(document: &mut DocumentMut, setting: &Setting) {
    let key = setting
        .alias
        .filter(|alias| {
            document
                .get(setting.section)
                .and_then(|table| table.get(*alias))
                .is_some()
        })
        .unwrap_or(setting.key);
    if setting.section.is_empty() {
        document.as_table_mut().remove(key);
    } else if let Some(table) = document
        .get_mut(setting.section)
        .and_then(Item::as_table_mut)
    {
        table.remove(key);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saves_one_changed_preference_without_rewriting_other_sections() {
        let directory = tempfile::tempdir().expect("temp directory");
        let path = directory.path().join("config.toml");
        let original = "# keep this comment\n[projects]\nname = \"untouched\"\n\n[row]\ncompact = true # keep row comment\n";
        fs::write(&path, original).expect("write fixture");
        let mut draft = Draft::open(&path).expect("open draft");
        let index = draft
            .fields()
            .iter()
            .position(|field| field.key == "compact")
            .expect("compact field");
        draft.set(index, "false".to_string()).expect("set compact");

        draft
            .save(|text| {
                anyhow::ensure!(text.contains("compact = false"));
                Ok(())
            })
            .expect("save validated config");

        let saved = fs::read_to_string(path).expect("read saved config");
        assert!(saved.contains("# keep this comment"));
        assert!(saved.contains("name = \"untouched\""));
        assert!(saved.contains("compact = false # keep row comment"));
    }

    #[test]
    fn starts_unset_fields_blank_and_retains_the_row_indent_alias() {
        let directory = tempfile::tempdir().expect("temp directory");
        let path = directory.path().join("config.toml");
        fs::write(&path, "[row]\nroot_indent = \"always\"\n").expect("write fixture");
        let draft = Draft::open(&path).expect("open draft");
        let setting = draft
            .fields()
            .iter()
            .find(|field| field.key == "hide_root_indent")
            .expect("indent field");
        assert_eq!(setting.value.trim(), "\"always\"");
        assert!(draft
            .fields()
            .iter()
            .filter(|field| field.key == "ascii")
            .all(|field| field.value.is_empty()));
    }

    #[test]
    fn rejects_invalid_config_without_writing_it() {
        let directory = tempfile::tempdir().expect("temp directory");
        let path = directory.path().join("config.toml");
        fs::write(&path, "[row]\ncompact = true\n").expect("write fixture");
        let mut draft = Draft::open(&path).expect("open draft");
        let index = draft
            .fields()
            .iter()
            .position(|field| field.key == "compact")
            .expect("compact field");
        draft.set(index, "false".to_string()).expect("set compact");

        assert!(draft
            .save(|_| anyhow::bail!("invalid full config"))
            .is_err());
        assert_eq!(
            fs::read_to_string(path).expect("read original"),
            "[row]\ncompact = true\n"
        );
    }

    #[test]
    fn keeps_incomplete_edits_until_save_rejects_the_document() {
        let directory = tempfile::tempdir().expect("temp directory");
        let path = directory.path().join("config.toml");
        let original = "[row]\ncompact = true\n";
        fs::write(&path, original).expect("write fixture");
        let mut draft = Draft::open(&path).expect("open draft");
        let compact = draft
            .fields()
            .iter()
            .position(|field| field.key == "compact")
            .expect("compact field");
        let search = draft
            .fields()
            .iter()
            .position(|field| field.key == "search_mode")
            .expect("search field");
        draft
            .set(compact, "\"unfinished".into())
            .expect("keep incomplete edit");
        draft
            .set(search, "\"filter\"".into())
            .expect("switch field");

        assert_eq!(draft.fields()[compact].value, "\"unfinished");
        assert!(draft.save(|_| Ok(())).is_err());
        assert_eq!(
            fs::read_to_string(path).expect("read unchanged config"),
            original
        );
    }

    #[test]
    fn creates_an_absent_config_after_validation() {
        let directory = tempfile::tempdir().expect("temp directory");
        let path = directory.path().join("private").join("config.toml");
        let mut draft = Draft::open(&path).expect("open absent config");
        let index = draft
            .fields()
            .iter()
            .position(|field| field.key == "background")
            .expect("background field");
        draft
            .set(index, "\"light\"".to_string())
            .expect("set background");

        draft
            .save(|text| {
                anyhow::ensure!(text.contains("background = \"light\""));
                Ok(())
            })
            .expect("save config");

        assert!(fs::read_to_string(path)
            .expect("read new config")
            .contains("background = \"light\""));
    }

    #[test]
    fn refuses_to_clobber_a_file_created_after_open() {
        let directory = tempfile::tempdir().expect("temp directory");
        let path = directory.path().join("config.toml");
        let mut draft = Draft::open(&path).expect("open absent config");
        let index = draft
            .fields()
            .iter()
            .position(|field| field.key == "background")
            .expect("background field");
        draft
            .set(index, "\"light\"".to_string())
            .expect("set background");
        fs::write(&path, "# external owner\n").expect("create external file");

        assert!(matches!(draft.save(|_| Ok(())), Err(Error::Conflict(_))));
        assert_eq!(
            fs::read_to_string(path).expect("read external file"),
            "# external owner\n"
        );
    }

    #[test]
    fn refuses_to_replace_external_edits() {
        let directory = tempfile::tempdir().expect("temp directory");
        let path = directory.path().join("config.toml");
        fs::write(&path, "[row]\ncompact = true\n").expect("write fixture");
        let mut draft = Draft::open(&path).expect("open draft");
        let index = draft
            .fields()
            .iter()
            .position(|field| field.key == "compact")
            .expect("compact field");
        draft.set(index, "false".to_string()).expect("set compact");
        fs::write(&path, "[row]\ncompact = true # external\n").expect("external edit");

        assert!(matches!(draft.save(|_| Ok(())), Err(Error::Conflict(_))));
        assert!(fs::read_to_string(path)
            .expect("read external edit")
            .contains("# external"));
    }

    #[cfg(unix)]
    #[test]
    fn refuses_to_write_through_a_symlink() {
        let directory = tempfile::tempdir().expect("temp directory");
        let target = directory.path().join("target.toml");
        let link = directory.path().join("config.toml");
        fs::write(&target, "[row]\ncompact = true\n").expect("write target");
        std::os::unix::fs::symlink(&target, &link).expect("create symlink");
        let mut draft = Draft::open(&link).expect("open symlink target");
        let index = draft
            .fields()
            .iter()
            .position(|field| field.key == "compact")
            .expect("compact field");
        draft.set(index, "false".to_string()).expect("set compact");

        assert!(matches!(draft.save(|_| Ok(())), Err(Error::Symlink(_))));
        assert!(fs::read_to_string(target)
            .expect("read target")
            .contains("compact = true"));
    }

    #[test]
    fn preferences_only_uses_the_editable_section_allowlist() {
        let preferences: toml::Table =
            toml::from_str("[row]\ncompact = false\n[tui]\ndouble_click_millis = 300\n")
                .expect("parse preferences");
        let project: toml::Table =
            toml::from_str("[[projects]]\nname = \"sample\"\n").expect("parse project");
        let shared: toml::Table =
            toml::from_str("[watcher]\nsocket = \"/tmp/watch.sock\"\n").expect("parse watcher");

        assert!(preferences_only(&preferences));
        assert!(!preferences_only(&project));
        assert!(!preferences_only(&shared));
        assert!(preferences_only(&toml::Table::new()));
        assert!(preferences_only(&toml::from_str("[tui]\n").unwrap()));
        assert!(!preferences_only(&toml::from_str("[projects]\n").unwrap()));
    }

    #[test]
    fn exposes_compound_settings_as_single_line_toml_values() {
        let directory = tempfile::tempdir().expect("temp directory");
        let path = directory.path().join("config.toml");
        fs::write(
            &path,
            "[[badges]]\nkey = \"metadata.ticket\"\nrender = \"#{}\"\n[tail.crop]\nclaude = \"claude-code\"\n",
        ).expect("write fixture");
        let draft = Draft::open(&path).expect("open draft");
        for key in ["badges", "crop"] {
            let field = draft
                .fields()
                .iter()
                .find(|field| field.key == key)
                .expect("compound field");
            assert!(!field.value.contains('\n'));
            let parsed: toml::Value =
                toml::from_str(&format!("value = {}", field.value)).expect("readable TOML value");
            assert!(parsed.get("value").is_some());
        }
    }
}
