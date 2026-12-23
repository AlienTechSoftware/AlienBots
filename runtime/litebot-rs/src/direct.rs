//! Direct replies: answers the bot gives from a stored value, with no model call.
//! Only a message that is exactly one keyword counts ("version", "#version",
//! "Version?"). Anything longer goes to the model, which can use the tools.
use serde_json::{json, Value};

/// The reply to a one-word version question, or None if the message is not one.
pub fn direct_reply(text: &str, bot_version: &str) -> Option<String> {
    let word = text
        .trim()
        .trim_start_matches('#')
        .trim_end_matches(['?', '.', '!'])
        .trim()
        .to_lowercase();
    (word == "version").then(|| format!("My version is {bot_version}."))
}

/// The result of the `bot_version` tool: this bot's own version, labelled so the
/// model never mixes it up with the NoteCraft release or another app's version.
pub fn bot_version_result(bot_version: &str) -> Value {
    json!({
        "version": bot_version,
        "about": "This bot's own runtime version. It is not the NoteCraft release and not the version of any other app.",
    })
}
