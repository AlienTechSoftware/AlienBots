//! Runs the public language-neutral spec against the Rust runtime.
use litebot_rs::{issue_target, no_images, route_request, safety_reason};
use serde_json::Value;
use std::path::PathBuf;

fn spec() -> Value {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("spec/cases.json");
    serde_json::from_str(&std::fs::read_to_string(p).expect("spec file")).expect("valid json")
}

#[test]
fn links_match_spec() {
    for c in spec()["no_images"].as_array().unwrap() {
        assert_eq!(
            no_images(c["in"].as_str().unwrap()),
            c["out"].as_str().unwrap(),
            "{}",
            c["in"]
        );
    }
}

#[test]
fn safety_matches_spec() {
    for c in spec()["safety_reason"].as_array().unwrap() {
        let got = safety_reason(c["in"].as_str().unwrap());
        let want = c["out"].as_str();
        assert_eq!(got, want, "{}", c["in"]);
    }
}

#[test]
fn issue_target_matches_spec() {
    for c in spec()["issue_target"].as_array().unwrap() {
        let got = issue_target(c["in"].as_str().unwrap());
        let want = if c["out"].is_null() {
            None
        } else {
            Some(c["out"].clone())
        };
        assert_eq!(got, want, "{}", c["in"]);
    }
}

#[test]
fn route_matches_spec() {
    for c in spec()["route_request"].as_array().unwrap() {
        let (route, target) = route_request(c["in"].as_str().unwrap());
        let want = c["out"].as_array().unwrap();
        let want_route = want[0].as_str();
        let want_target = if want[1].is_null() {
            None
        } else {
            Some(want[1].clone())
        };
        assert_eq!((route, target), (want_route, want_target), "{}", c["in"]);
    }
}
