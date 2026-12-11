//! Strict write-side use of the existing passive sources. Missing liveness is
//! never release evidence; the current generation must itself say terminal.

use super::{observation::Observations, read_bounded, safe_id, BeadInput, NativeRecord, OmoConfig};
use chrono::{DateTime, Duration, Utc};
use serde::Serialize;

#[derive(Debug, PartialEq, Eq, Serialize)]
pub(crate) struct Release {
    pub(crate) task: String,
    pub(crate) child: String,
    pub(crate) coordinator: String,
    pub(crate) attempt: String,
    generation: u64,
    updated_at: String,
}

pub(crate) fn confirmed_release(config: &OmoConfig, input: &BeadInput) -> Option<Release> {
    confirmed_release_at(config, input, Utc::now())
}

fn confirmed_release_at(
    config: &OmoConfig,
    input: &BeadInput,
    now: DateTime<Utc>,
) -> Option<Release> {
    let at = &input.fields["metadata"]["qrclipWork"]["attempt"];
    let receipt = &input.fields["metadata"]["qrclipDispatch"];
    let attempt = at["id"].as_str().filter(|id| safe_id(id))?;
    let coordinator = at["coordinator"].as_str().filter(|id| safe_id(id))?;
    let task = receipt["taskId"].as_str().filter(|id| safe_id(id))?;
    let child = receipt["childSession"].as_str().filter(|id| safe_id(id))?;
    let tool_call = receipt["toolCallId"].as_str().filter(|id| safe_id(id))?;
    if receipt["attemptId"].as_str() != Some(attempt)
        || receipt["outcome"].as_str() != Some("native-admitted")
        || !matches!(at["mode"].as_str(), Some("delegate"))
        || coordinator == child
        || tool_call == task
    {
        return None;
    }
    let path = config.task_directory.join(format!("{task}.json"));
    let (bytes, stamp) = read_bounded(&path, config.max_record_bytes)
        .ok()
        .flatten()?;
    let NativeRecord(native, _) = serde_json::from_slice::<NativeRecord>(&bytes).ok()?;
    let updated_at = native["updated_at"].as_str()?;
    let updated = DateTime::parse_from_rfc3339(updated_at)
        .ok()?
        .with_timezone(&Utc);
    let generation = native["notification"]["run_epoch"].as_u64()?;
    let fresh = |time: DateTime<Utc>| {
        time <= now + Duration::seconds(1) && now - time <= Duration::seconds(30)
    };
    if !fresh(updated)
        || !fresh(stamp.into())
        || native["task_id"].as_str() != Some(task)
        || native["version"].as_u64().is_some_and(|v| v != 1)
        || [
            ("project", input.project.as_str()),
            ("bead_id", input.bead_id.as_str()),
            ("attempt_id", attempt),
        ]
        .into_iter()
        .any(|(key, expected)| !native[key].is_null() && native[key].as_str() != Some(expected))
        || native["parent_session_id"].as_str() != Some(coordinator)
        || native["child_session_id"].as_str() != Some(child)
        || !matches!(
            native["status"].as_str(),
            Some("failed" | "cancelled" | "canceled")
        )
    {
        return None;
    }
    let mut observed = Observations::default();
    observed.refresh(config);
    let qualified = observed
        .qualify(config, input, receipt, &native, now)
        .ok()?;
    if qualified.session.as_deref() != Some(child)
        || !observed.current_release_window(config, input, &native, receipt, now)
        || read_bounded(&path, config.max_record_bytes)
            .ok()
            .flatten()?
            .0
            != bytes
    {
        return None;
    }
    Some(Release {
        task: task.into(),
        child: child.into(),
        coordinator: coordinator.into(),
        attempt: attempt.into(),
        generation,
        updated_at: updated_at.into(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collect::omo::observation::tests::Ground;
    use serde_json::json;
    use std::{fs, time::SystemTime};

    #[test]
    fn a_terminal_file_does_not_override_stale_or_contradictory_activity() {
        let mut ground = Ground::new();
        let now = Utc::now();
        ground.input.fields["metadata"]["qrclipWork"]["attempt"]["mode"] = json!("delegate");
        ground.input.fields["metadata"]["qrclipDispatch"]["childSession"] = json!("child-new");
        ground.frame["admissions"][0]["initialChild"] = json!("child-new");
        ground.frame["observedAt"] = json!(now);
        ground.frame["expiresAt"] = json!(now + Duration::seconds(3));
        ground.native["status"] = json!("cancelled");
        ground.native["updated_at"] = json!(now);

        let task = ground.config.task_directory.join("st_orchard.json");
        let frame = ground
            .config
            .observation_directory
            .as_ref()
            .unwrap()
            .join("frame-invented.json");
        let without_worker = {
            let mut value = ground.frame.clone();
            value["workers"] = json!([]);
            value
        };
        let write_task = |native: &serde_json::Value| {
            let file = fs::File::create(&task).unwrap();
            serde_json::to_writer(&file, native).unwrap();
            file.set_modified(SystemTime::from(now)).unwrap();
        };
        let release = || confirmed_release_at(&ground.config, &ground.input, now);
        write_task(&ground.native);
        assert!(release().is_none());

        fs::write(&frame, serde_json::to_vec(&ground.frame).unwrap()).unwrap();
        assert!(release().is_none());

        fs::write(&frame, serde_json::to_vec(&without_worker).unwrap()).unwrap();
        ground.native["updated_at"] = json!(now - Duration::seconds(60));
        write_task(&ground.native);
        assert!(release().is_none());

        ground.native["updated_at"] = json!(now);
        write_task(&ground.native);
        let verified = release().unwrap();
        assert_eq!(
            (verified.task.as_str(), verified.child.as_str()),
            ("st_orchard", "child-new")
        );

        ground.native["project"] = json!("other-project");
        write_task(&ground.native);
        assert!(release().is_none());
    }
}
