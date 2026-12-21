//! The bot's scheduled tasks: a small registry saved in the bot's state folder. Each task has an
//! audience ("owner" = for you, "community" = for the server), an interval and an on/off switch.
//! The owner lists, pauses and resumes them by DM. Pure here; the loops are in bot.rs.
use serde_json::{json, Value};
use std::path::Path;

#[derive(Debug, Clone, PartialEq)]
pub struct Job {
    pub id: String,
    pub title: String,
    pub audience: String,
    pub every_minutes: u64,
    pub enabled: bool,
}

pub fn defaults() -> Vec<Job> {
    vec![Job {
        id: "ci-watch".into(),
        title: "CI status of your open PRs (DM on change)".into(),
        audience: "owner".into(),
        every_minutes: 60,
        enabled: true,
    }]
}

pub fn load(path: &Path) -> Vec<Job> {
    let parsed: Option<Vec<Job>> = std::fs::read_to_string(path)
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .and_then(|v| {
            v["jobs"].as_array().map(|a| {
                a.iter()
                    .filter_map(|j| {
                        Some(Job {
                            id: j["id"].as_str()?.to_string(),
                            title: j["title"].as_str()?.to_string(),
                            audience: j["audience"].as_str()?.to_string(),
                            every_minutes: j["every_minutes"].as_u64()?.max(15),
                            enabled: j["enabled"].as_bool()?,
                        })
                    })
                    .collect()
            })
        });
    parsed.unwrap_or_else(defaults)
}

pub fn save(path: &Path, jobs: &[Job]) -> std::io::Result<()> {
    let v: Vec<Value> = jobs
        .iter()
        .map(|j| json!({"id": j.id, "title": j.title, "audience": j.audience, "every_minutes": j.every_minutes, "enabled": j.enabled}))
        .collect();
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(path, json!({"jobs": v}).to_string())
}

/// The list the owner sees: their own tasks first, then the community's.
pub fn list_text(jobs: &[Job]) -> String {
    let line = |j: &Job| {
        format!(
            "- {} ({}): {} every {} h, {}",
            j.id,
            j.title,
            if j.enabled { "on" } else { "paused" },
            j.every_minutes as f64 / 60.0,
            j.audience
        )
    };
    let mine: Vec<String> = jobs
        .iter()
        .filter(|j| j.audience == "owner")
        .map(line)
        .collect();
    let community: Vec<String> = jobs
        .iter()
        .filter(|j| j.audience == "community")
        .map(line)
        .collect();
    format!(
        "Your tasks:\n{}\n\nCommunity tasks:\n{}",
        if mine.is_empty() {
            "- none".into()
        } else {
            mine.join("\n")
        },
        if community.is_empty() {
            "- none yet".into()
        } else {
            community.join("\n")
        }
    )
}

/// Sets a task on or off. Returns false if no task has that id.
pub fn set_enabled(jobs: &mut [Job], id: &str, enabled: bool) -> bool {
    match jobs.iter_mut().find(|j| j.id == id) {
        Some(j) => {
            j.enabled = enabled;
            true
        }
        None => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn list_groups_by_audience_and_pause_works() {
        let mut jobs = defaults();
        jobs.push(Job {
            id: "stats".into(),
            title: "project stats".into(),
            audience: "community".into(),
            every_minutes: 360,
            enabled: true,
        });
        let text = list_text(&jobs);
        assert!(text.find("Your tasks").unwrap() < text.find("Community tasks").unwrap());
        assert!(text.contains("ci-watch") && text.contains("stats"));
        assert!(set_enabled(&mut jobs, "ci-watch", false));
        assert!(list_text(&jobs).contains("paused"));
        assert!(!set_enabled(&mut jobs, "nope", true));
    }

    #[test]
    fn saves_and_loads_and_never_below_15_minutes() {
        let d = std::env::temp_dir().join(format!("lb-jobs-{}", std::process::id()));
        let p = d.join("jobs.json");
        assert_eq!(load(&p), defaults());
        let mut jobs = defaults();
        jobs[0].every_minutes = 5;
        save(&p, &jobs).unwrap();
        assert_eq!(load(&p)[0].every_minutes, 15);
        let _ = std::fs::remove_dir_all(&d);
    }
}
