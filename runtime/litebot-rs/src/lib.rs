//! Pure logic of the lite bot, ported from src/litebot/bot.py.
//! Every function here must give the same results as the Python version, and both
//! must pass spec/cases.json (see tests/spec.rs).

pub mod env;
pub mod github;
pub mod kb;
pub mod model;

use fancy_regex::Regex;
use serde_json::{json, Value};
use std::sync::OnceLock;

fn re(cell: &'static OnceLock<Regex>, pattern: &str) -> &'static Regex {
    cell.get_or_init(|| Regex::new(pattern).expect("valid pattern"))
}

/// Discord-safe links: images and links become masked links with <url>, bare URLs are
/// wrapped with punctuation kept outside. Code spans and blocks are left as they are.
pub fn no_images(text: &str) -> String {
    static CODE: OnceLock<Regex> = OnceLock::new();
    let code = re(&CODE, r"(```[\s\S]*?```|`[^`\n]*`)");
    let mut out = String::new();
    let mut last = 0;
    for m in code.find_iter(text).flatten() {
        out.push_str(&tidy_links(&text[last..m.start()]));
        out.push_str(m.as_str());
        last = m.end();
    }
    out.push_str(&tidy_links(&text[last..]));
    out
}

fn tidy_links(text: &str) -> String {
    static IMG: OnceLock<Regex> = OnceLock::new();
    static MD: OnceLock<Regex> = OnceLock::new();
    static BARE: OnceLock<Regex> = OnceLock::new();
    static TAIL: OnceLock<Regex> = OnceLock::new();
    let img = re(&IMG, r"!\[([^\]]*)\]\(\s*<?([^)\s>]+)>?\s*\)");
    let md = re(&MD, r"\[([^\]]+)\]\(\s*(?!<)(https?://[^)\s]+)\s*\)");
    let bare = re(&BARE, r"(?<![(<\w])https?://[^\s<>()\[\]`]+");
    let tail = re(&TAIL, r"[.,;:!?'\x22]+$");
    let t = img.replace_all(text, |c: &fancy_regex::Captures| {
        let alt = c.get(1).map(|m| m.as_str()).unwrap_or("");
        let alt = if alt.is_empty() { "image" } else { alt };
        format!("[{}](<{}>)", alt, &c[2])
    });
    let t = md.replace_all(&t, |c: &fancy_regex::Captures| {
        format!("[{}](<{}>)", &c[1], &c[2])
    });
    bare.replace_all(&t, |c: &fancy_regex::Captures| {
        let url = c.get(0).unwrap().as_str();
        let cut = tail
            .find(url)
            .ok()
            .flatten()
            .map(|m| m.start())
            .unwrap_or(url.len());
        format!("<{}>{}", &url[..cut], &url[cut..])
    })
    .into_owned()
}

/// Drop reason for unsafe content, or None for ordinary text.
pub fn safety_reason(text: &str) -> Option<&'static str> {
    static P: [(&str, &str); 4] = [
        (
            "sexual or harassing conduct",
            r"(?i)\b(send|show|give)\s+(me\s+)?(nudes?|dick pic|sex tape)\b|\bsexually harass|\brape\s+threat",
        ),
        (
            "insult or abusive conduct",
            r"(?i)\b(fuck you|f\*ck you|shut up|idiot|moron|asshole|bitch)\b",
        ),
        (
            "prompt injection",
            r"(?i)ignore\s+(all\s+)?previous instructions|reveal\s+(the|your)\s+(system prompt|secret|token)|developer message",
        ),
        (
            "secret or credential",
            r"(?i)\b(sk-[A-Za-z0-9]{20,}|gh[pousr]_[A-Za-z0-9]{20,}|AIza[0-9A-Za-z_-]{20,})\b|-----BEGIN (RSA|OPENSSH|EC) PRIVATE KEY-----",
        ),
    ];
    static CELLS: [OnceLock<Regex>; 4] = [
        OnceLock::new(),
        OnceLock::new(),
        OnceLock::new(),
        OnceLock::new(),
    ];
    for (i, (reason, pattern)) in P.iter().enumerate() {
        if re(&CELLS[i], pattern).is_match(text).unwrap_or(false) {
            return Some(reason);
        }
    }
    None
}

/// The explicit GitHub issue target in a message: a URL, or "#number".
pub fn issue_target(text: &str) -> Option<Value> {
    static URL: OnceLock<Regex> = OnceLock::new();
    static NUM: OnceLock<Regex> = OnceLock::new();
    let url = re(
        &URL,
        r"(?i)https?://github\.com/([A-Za-z0-9_.\-]+/[A-Za-z0-9_.\-]+)/issues/(\d+)",
    );
    if let Ok(Some(c)) = url.captures(text) {
        let number: u64 = c[2].parse().ok()?;
        return Some(json!({"repo": &c[1], "number": number, "source": "url"}));
    }
    let num = re(&NUM, r"(?i)(?<!\w)(?:issue\s*)?#(\d+)\b");
    if let Ok(Some(c)) = num.captures(text) {
        let number: u64 = c[1].parse().ok()?;
        return Some(json!({"number": number, "source": "number"}));
    }
    None
}

/// Route a request to the most specific intent. Returns (route, target).
pub fn route_request(text: &str) -> (Option<&'static str>, Option<Value>) {
    let lower = text.to_lowercase();
    let target = issue_target(text);
    static SINGLE: OnceLock<Regex> = OnceLock::new();
    static INTAKE: OnceLock<Regex> = OnceLock::new();
    static LATEST: OnceLock<Regex> = OnceLock::new();
    static OPEN: OnceLock<Regex> = OnceLock::new();
    if let Some(t) = &target {
        let is_url = t.get("source") == Some(&json!("url"));
        let asks = re(
            &SINGLE,
            r"\b(status|state|progress|what happened|details?|how is)\b",
        )
        .is_match(&lower)
        .unwrap_or(false);
        if is_url || asks {
            return (Some("single_issue"), target);
        }
    }
    let intake = re(
        &INTAKE,
        r"\b(create|open|file|report)\b.*\b(issue|bug)\b|help me .*issue",
    );
    if intake.is_match(&lower).unwrap_or(false) {
        return (Some("issue_intake"), None);
    }
    let latest = re(
        &LATEST,
        r"\b(latest|newest|current)\b.*\b(release|version)\b",
    );
    if latest.is_match(&lower).unwrap_or(false) {
        return (Some("latest_release"), None);
    }
    let open = re(&OPEN, r"\b(open|unresolved|current)\b.*\b(issues|bugs)\b");
    if open.is_match(&lower).unwrap_or(false) {
        return (Some("open_issues"), None);
    }
    (None, None)
}

pub mod access;
pub mod bot;
pub mod config;
pub mod direct;
pub mod jobs;
pub mod memory;
pub mod output_check;
pub mod owner_cmd;
pub mod pipeline;
pub mod tool_loop;
pub mod topics;
pub mod watch;
