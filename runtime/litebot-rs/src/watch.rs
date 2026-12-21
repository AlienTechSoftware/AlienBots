//! Watch your open PRs' CI and report only changes (ported in spirit from the scheduled-trigger plan).
//! Pure: `status_from_checks` and `changes` are tested. The loop that calls GitHub and sends the DM is in bot.rs.
use serde_json::Value;
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Passing,
    Pending,
    Failing,
    None,
}

/// From a check-runs reply: any failure means Failing; any unfinished run means Pending.
pub fn status_from_checks(reply: &Value) -> Status {
    let runs = match reply["check_runs"].as_array() {
        Some(r) if !r.is_empty() => r,
        _ => return Status::None,
    };
    if runs.iter().any(|r| {
        matches!(
            r["conclusion"].as_str(),
            Some("failure") | Some("timed_out") | Some("cancelled") | Some("action_required")
        )
    }) {
        return Status::Failing;
    }
    if runs
        .iter()
        .any(|r| r["status"].as_str() != Some("completed"))
    {
        return Status::Pending;
    }
    Status::Passing
}

/// One PR as the watcher sees it now.
pub struct Pr {
    pub number: u64,
    pub title: String,
    pub url: String,
    pub status: Status,
}

/// Messages for PRs whose status changed since the last poll. New PRs are recorded silently
/// unless they are already failing. `last` is updated in place.
pub fn changes(last: &mut HashMap<u64, Status>, now: &[Pr]) -> Vec<String> {
    let mut out = Vec::new();
    for p in now {
        let before = last.get(&p.number).copied();
        if before == Some(p.status) {
            continue;
        }
        let msg = match (before, p.status) {
            (_, Status::Failing) => Some(format!(
                "CI failed on your PR #{}: {} <{}>",
                p.number, p.title, p.url
            )),
            (Some(Status::Failing), Status::Passing) => Some(format!(
                "CI passing again on PR #{}: {} <{}>",
                p.number, p.title, p.url
            )),
            _ => None,
        };
        if let Some(m) = msg {
            out.push(m);
        }
        last.insert(p.number, p.status);
    }
    out
}

impl Status {
    pub fn as_str(self) -> &'static str {
        match self {
            Status::Passing => "passing",
            Status::Pending => "pending",
            Status::Failing => "failing",
            Status::None => "none",
        }
    }

    pub fn parse(s: &str) -> Option<Status> {
        Some(match s {
            "passing" => Status::Passing,
            "pending" => Status::Pending,
            "failing" => Status::Failing,
            "none" => Status::None,
            _ => return None,
        })
    }
}

/// Last known status per PR, saved in the bot's state folder so restarts do not repeat messages.
pub fn load_state(path: &std::path::Path) -> Option<HashMap<u64, Status>> {
    let v: Value = serde_json::from_str(&std::fs::read_to_string(path).ok()?).ok()?;
    Some(
        v.as_object()?
            .iter()
            .filter_map(|(k, s)| Some((k.parse().ok()?, Status::parse(s.as_str()?)?)))
            .collect(),
    )
}

pub fn save_state(path: &std::path::Path, last: &HashMap<u64, Status>) -> std::io::Result<()> {
    let obj: serde_json::Map<String, Value> = last
        .iter()
        .map(|(n, s)| (n.to_string(), Value::String(s.as_str().into())))
        .collect();
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(path, Value::Object(obj).to_string())
}
