//! Read the writer's historical acceptance record. This is not a fresh
//! verification of protected files and never grants guarded admission.

use serde::{Deserialize, Deserializer};
use serde_json::value::RawValue;

#[derive(Debug, Deserialize)]
pub(super) struct Metadata {
    #[serde(default, rename = "qrclipWork", deserialize_with = "decode_work")]
    work: WorkRecord,
}

#[derive(Debug, Default)]
enum WorkRecord {
    #[default]
    Absent,
    Parsed(Work),
    Invalid,
}

fn decode_work<'de, D: Deserializer<'de>>(de: D) -> Result<WorkRecord, D::Error> {
    let Some(raw) = Option::<Box<RawValue>>::deserialize(de)? else {
        return Ok(WorkRecord::Absent);
    };
    let value = raw.get().trim_start();
    let object = |json: &str| {
        json.trim_start()
            .starts_with('{')
            .then(|| serde_json::from_str::<Work>(json).ok())
            .flatten()
    };
    let parsed = if value.starts_with('"') {
        serde_json::from_str::<String>(value)
            .ok()
            .and_then(|decoded| object(&decoded))
    } else {
        object(value)
    };
    // Delay failure until graph ingestion has validated the owning bead ID.
    Ok(parsed.map_or(WorkRecord::Invalid, WorkRecord::Parsed))
}

#[derive(Debug, Deserialize)]
struct Work {
    version: Option<u32>,
    paths: Option<Vec<String>>,
    attempt: Option<Attempt>,
    checked: Option<Proof>,
    accepted: Option<Proof>,
    fixture: Option<serde::de::IgnoredAny>,
}

#[derive(Debug, Deserialize)]
struct Attempt {
    id: Option<String>,
}

#[derive(Debug, Deserialize)]
struct Proof {
    passed: Option<bool>,
    receipt: Option<Receipt>,
}

#[derive(Debug, PartialEq, Eq, Deserialize)]
struct Receipt {
    path: String,
    sha256: String,
}

impl Metadata {
    pub(super) fn managed(&self) -> bool {
        matches!(
            &self.work,
            WorkRecord::Parsed(Work {
                version: Some(1),
                paths: Some(_),
                fixture: None,
                ..
            })
        )
    }

    pub(super) fn passing_check(&self) -> bool {
        matches!(
            &self.work,
            WorkRecord::Parsed(Work {
                checked: Some(Proof {
                    passed: Some(true),
                    ..
                }),
                ..
            })
        )
    }

    pub(super) fn valid(&self) -> bool {
        !matches!(self.work, WorkRecord::Invalid)
    }

    pub(super) fn matches_owner(&self, assignee: Option<&str>) -> bool {
        let WorkRecord::Parsed(Work {
            version: Some(1),
            paths: Some(paths),
            attempt: Some(Attempt { id: Some(id) }),
            checked:
                Some(Proof {
                    passed: Some(true),
                    receipt: Some(checked),
                }),
            accepted:
                Some(Proof {
                    passed: Some(true),
                    receipt: Some(accepted),
                }),
            ..
        }) = &self.work
        else {
            return false;
        };
        let hex = |b: u8| b.is_ascii_digit() || (b'a'..=b'f').contains(&b);
        !paths.is_empty()
            && id.len() == 36
            && id.bytes().enumerate().all(|(i, b)| {
                if [8, 13, 18, 23].contains(&i) {
                    b == b'-'
                } else {
                    hex(b)
                }
            })
            && assignee.and_then(|a| a.strip_prefix("omo:")) == Some(id)
            && checked == accepted
            && !accepted.path.is_empty()
            && accepted.sha256.len() == 64
            && accepted.sha256.bytes().all(hex)
    }
}
