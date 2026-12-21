//! Reads a bot's .env (KEY=VALUE lines). Values are never printed by this crate.
use std::collections::HashMap;

pub fn parse(text: &str) -> HashMap<String, String> {
    let mut out = HashMap::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some((k, v)) = line.split_once('=') {
            out.insert(k.trim().to_string(), v.trim().trim_matches('"').to_string());
        }
    }
    out
}

pub fn load(path: &std::path::Path) -> std::io::Result<HashMap<String, String>> {
    Ok(parse(&std::fs::read_to_string(path)?))
}

/// A required secret or setting; the error names the key, never the value.
pub fn need<'a>(env: &'a HashMap<String, String>, key: &str) -> Result<&'a str, String> {
    match env.get(key) {
        Some(v) if !v.is_empty() => Ok(v.as_str()),
        _ => Err(format!("missing {key}")),
    }
}
