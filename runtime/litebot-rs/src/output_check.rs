//! Output check: runs on every answer before it is posted. In code, so it holds even when the model slips.
//! 1. A credential-shaped string means the answer is not posted at all.
//! 2. A link must start with an allowed prefix (our repos, Discord channels, the playground, the site).
//!    Any other link is replaced by "[link removed]".
//! 3. A kept link is wrapped in <...> so Discord shows no preview.

use crate::safety_reason;
use fancy_regex::Regex;
use std::sync::OnceLock;

/// Link prefixes the bots may point to.
pub const ALLOWED_PREFIXES: &[&str] = &[
    "https://github.com/AlienTechSoftware/",
    "https://github.com/storytold/",
    "https://discord.com/channels/",
    "https://discord.gg/",
    "https://playground.daijro.dev/",
    "https://notecraft.cloud/",
];

#[derive(Debug, PartialEq)]
pub struct Checked {
    pub text: String,
    pub issues: Vec<String>,
    pub posted: bool,
}

fn link_re() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    // An optional "<" and ">" around a URL; the URL stops at whitespace, brackets or backticks.
    R.get_or_init(|| Regex::new(r"<?(https?://[^\s<>()\[\]`]+)>?").expect("valid pattern"))
}

const TRAILING: &[char] = &['.', ',', ';', ':', '!', '?', '\'', '"'];

pub fn check(answer: &str) -> Checked {
    if safety_reason(answer) == Some("secret or credential") {
        return Checked {
            text: "I can't post that answer. It contained something that looks like a credential, so I did not send it."
                .to_string(),
            issues: vec!["credential-shaped text".to_string()],
            posted: false,
        };
    }
    let mut issues = Vec::new();
    let mut out = String::new();
    let mut last = 0;
    for caps in link_re().captures_iter(answer).flatten() {
        let whole = caps.get(0).expect("whole match");
        let raw = caps.get(1).expect("url group").as_str();
        // Punctuation after a URL is not part of it.
        let url = raw.trim_end_matches(TRAILING);
        let punct = &raw[url.len()..];
        out.push_str(&answer[last..whole.start()]);
        if ALLOWED_PREFIXES.iter().any(|p| url.starts_with(p)) {
            out.push_str(&format!("<{url}>{punct}"));
        } else {
            issues.push(format!("link not from an allowed source: {url}"));
            out.push_str(&format!("[link removed]{punct}"));
        }
        last = whole.end();
    }
    out.push_str(&answer[last..]);
    Checked {
        text: out,
        issues,
        posted: true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn credential_text_is_not_posted() {
        let c = check("here: ghp_abcdefghijklmnopqrstuvwxyz0123");
        assert!(!c.posted);
        assert_eq!(c.issues.len(), 1);
    }

    #[test]
    fn allowed_links_are_wrapped_and_others_removed() {
        let c = check("See https://github.com/AlienTechSoftware/notecraft/issues/1051. And https://evil.example/x now.");
        assert!(c.posted);
        assert_eq!(
            c.text,
            "See <https://github.com/AlienTechSoftware/notecraft/issues/1051>. And [link removed] now."
        );
        assert_eq!(
            c.issues,
            vec!["link not from an allowed source: https://evil.example/x".to_string()]
        );
    }

    #[test]
    fn plain_text_passes_unchanged() {
        let c = check("Two open PRs, both red.");
        assert_eq!(c.text, "Two open PRs, both red.");
        assert!(c.issues.is_empty());
    }
}
