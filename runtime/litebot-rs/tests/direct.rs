//! Direct replies: a message that is only "version" (or "#version") is answered
//! from the stored value, with no model call. Anything longer goes to the model.
use litebot_rs::direct::{bot_version_result, direct_reply};

#[test]
fn single_word_version_is_answered_directly() {
    for text in [
        "version",
        "#version",
        "Version",
        "VERSION?",
        "  #version.  ",
        "version!",
    ] {
        assert_eq!(
            direct_reply(text, "0.1.20261223040000"),
            Some("My version is 0.1.20261223040000.".to_string()),
            "text: {text:?}"
        );
    }
}

#[test]
fn longer_messages_go_to_the_model() {
    for text in [
        "version of notecraft",
        "what version are you",
        "#versions",
        "#version and the arabic bugs",
        "latest version",
        "",
        "#",
    ] {
        assert_eq!(direct_reply(text, "0.1.1"), None, "text: {text:?}");
    }
}

#[test]
fn bot_version_tool_returns_only_this_bots_version() {
    let v = bot_version_result("0.1.20261223040000");
    assert_eq!(v["version"], "0.1.20261223040000");
    let about = v["about"].as_str().unwrap();
    assert!(
        about.contains("not the NoteCraft release"),
        "about: {about}"
    );
    assert!(!about.contains("0.1.20261223040000"));
}
