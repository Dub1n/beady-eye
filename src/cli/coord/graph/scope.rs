//! Project-qualified scope and full bead identifier validation.

use serde::{Deserialize, Serialize};
use std::str::FromStr;

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(try_from = "String", into = "String")]
pub(in crate::cli::coord) struct Key {
    project: Project,
    pub id: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(try_from = "String", into = "String")]
pub(in crate::cli::coord) struct Project(String);

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub(in crate::cli::coord) enum Scope {
    Tree(Key),
    AllIssues(Project),
}

pub(in crate::cli::coord) fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 128
        && id.as_bytes()[0].is_ascii_alphanumeric()
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
}

impl FromStr for Project {
    type Err = &'static str;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        if !valid_id(text) {
            return Err("invalid project name");
        }
        Ok(Self(text.to_owned()))
    }
}

impl TryFrom<String> for Project {
    type Error = &'static str;
    fn try_from(project: String) -> Result<Self, Self::Error> {
        project.parse()
    }
}

impl From<Project> for String {
    fn from(project: Project) -> Self {
        project.0
    }
}

impl FromStr for Key {
    type Err = &'static str;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let (project, id) = text.split_once(':').ok_or("expected PROJECT:FULL_ID")?;
        if !valid_id(id) {
            return Err("invalid full bead ID");
        }
        Ok(Self {
            project: project.parse()?,
            id: id.to_owned(),
        })
    }
}

impl TryFrom<String> for Key {
    type Error = &'static str;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        value.parse()
    }
}

impl From<Key> for String {
    fn from(key: Key) -> Self {
        format!("{}:{}", key.project.0, key.id)
    }
}
