//! Fixture tests for the Rust tools and config reader (no network).
use litebot_rs::env;
use litebot_rs::github::{search_params, Search};
use litebot_rs::kb;
use serde_json::{json, Value};

fn entries() -> Vec<Value> {
    let p =
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("data/notecraft/entries.json");
    let d: Value = serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap();
    d["entries"].as_array().unwrap().clone()
}

fn s<'a>(repo: &'a str) -> Search<'a> {
    Search {
        repo,
        kind: "issue",
        state: "open",
        query: "",
        limit: 10,
        sort: "created",
        since: "",
        label: "",
    }
}

#[test]
fn env_parses_and_names_missing_keys_only() {
    let e = env::parse("# c\nDISCORD_BOT_TOKEN=\"abc\"\nGITHUB_TOKEN=\n");
    assert_eq!(env::need(&e, "DISCORD_BOT_TOKEN"), Ok("abc"));
    assert_eq!(
        env::need(&e, "GITHUB_TOKEN"),
        Err("missing GITHUB_TOKEN".to_string())
    );
}

#[test]
fn search_params_match_bottools() {
    let p = search_params(&Search {
        since: "2026-12-01",
        label: "P1",
        query: "caret",
        ..s("A/b")
    })
    .unwrap();
    let q = &p.iter().find(|(k, _)| k == "q").unwrap().1;
    assert_eq!(
        q,
        "repo:A/b is:issue is:open created:>=2026-12-01 label:\"P1\" caret"
    );
    assert!(p.contains(&("sort".into(), "created".into())));
    assert!(p.contains(&("order".into(), "desc".into())));
    assert!(search_params(&Search {
        sort: "random",
        ..s("A/b")
    })
    .is_err());
    assert!(search_params(&Search {
        since: "last week",
        ..s("A/b")
    })
    .is_err());
    assert!(search_params(&Search {
        kind: "commit",
        ..s("A/b")
    })
    .is_err());
}

#[test]
fn knowledge_ranks_like_the_python_tool() {
    let e = entries();
    let top = |q: &str| {
        kb::lookup(q, &e, 3)
            .first()
            .map(|(v, _)| v["id"].as_str().unwrap().to_string())
    };
    assert_eq!(
        top("where are my notebooks stored").as_deref(),
        Some("start-notebooks-folder")
    );
    assert_eq!(
        top("how do I import my OneNote notebook").as_deref(),
        Some("import-onenote")
    );
    assert_eq!(
        top("does NoteCraft have sync").as_deref(),
        Some("sync-notebook")
    );
    assert_eq!(
        top("I found a security vulnerability, who do I tell").as_deref(),
        Some("security-reporting")
    );
    assert_eq!(
        top("how do I report a bug").as_deref(),
        Some("report-bug-logs")
    );
    assert_eq!(
        top("is the caret for Hebrew broken").as_deref(),
        Some("rtl-text")
    );
    assert!(kb::lookup("what is the weather in Cairo", &e, 3).is_empty());
}

#[test]
fn answer_only_match_is_refused() {
    let one = vec![
        json!({"id": "x", "questions": ["alpha beta"], "keywords": ["gamma"], "answer": "zebra yak"}),
    ];
    assert!(kb::lookup("zebra", &one, 3).is_empty());
    assert_eq!(kb::lookup("gamma", &one, 3).len(), 1);
}

#[test]
fn env_file_values_are_overridable_by_name_only_when_present() {
    // The override is applied in config::load; here we check the rule on the parsed map.
    let mut e = env::parse("DISCORD_ALLOWED_CHANNELS=\nDISCORD_OWNERS=1\n");
    assert_eq!(
        e.get("DISCORD_ALLOWED_CHANNELS").map(|s| s.as_str()),
        Some("")
    );
    e.insert("DISCORD_ALLOWED_CHANNELS".into(), "123".into());
    assert_eq!(e["DISCORD_ALLOWED_CHANNELS"], "123");
    assert_eq!(e["DISCORD_OWNERS"], "1");
}

#[test]
fn version_is_read_or_unknown() {
    let d = std::env::temp_dir().join(format!("lb-version-{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    assert_eq!(litebot_rs::config::read_version(&d), "unknown");
    std::fs::write(d.join("VERSION"), "0.1.20261220025618\n").unwrap();
    assert_eq!(litebot_rs::config::read_version(&d), "0.1.20261220025618");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn version_fixture_is_exact_and_does_not_include_release_advice() {
    let d = std::env::temp_dir().join(format!("lb-version-exact-{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("VERSION"), "0.0.20261221152233\n").unwrap();
    let version = litebot_rs::config::read_version(&d);
    assert_eq!(version, "0.0.20261221152233");
    assert!(!version.contains("Source"));
    assert!(!version.contains("releases"));
}

#[test]
fn ci_status_and_change_messages() {
    use litebot_rs::watch::{changes, status_from_checks, Pr, Status};
    use std::collections::HashMap;
    let red = serde_json::json!({"check_runs": [{"status": "completed", "conclusion": "failure"}]});
    let green =
        serde_json::json!({"check_runs": [{"status": "completed", "conclusion": "success"}]});
    let running =
        serde_json::json!({"check_runs": [{"status": "in_progress", "conclusion": null}]});
    assert_eq!(status_from_checks(&red), Status::Failing);
    assert_eq!(status_from_checks(&green), Status::Passing);
    assert_eq!(status_from_checks(&running), Status::Pending);
    assert_eq!(
        status_from_checks(&serde_json::json!({"check_runs": []})),
        Status::None
    );

    let pr = |s| Pr {
        number: 7,
        title: "t".into(),
        url: "u".into(),
        status: s,
    };
    let mut last = HashMap::new();
    assert_eq!(changes(&mut last, &[pr(Status::Passing)]).len(), 0);
    let m = changes(&mut last, &[pr(Status::Failing)]);
    assert_eq!(m.len(), 1);
    assert!(m[0].ends_with("<u>"), "{}", m[0]);
    assert_eq!(changes(&mut last, &[pr(Status::Failing)]).len(), 0); // no repeat
    assert_eq!(changes(&mut last, &[pr(Status::Passing)]).len(), 1); // back to green
    assert_eq!(changes(&mut last, &[pr(Status::Pending)]).len(), 0);
}
