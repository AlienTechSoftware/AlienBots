//! A bot's files: .env (secrets and access lists), config.yaml (models), tools.yaml (tools),
//! SOUL.md (persona) and keywords and knowledge. Read once at start.
use crate::env;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

pub struct Config {
    pub dir: PathBuf,
    pub name: String,
    pub env: HashMap<String, String>,
    pub model: Value,
    pub tools: Value,
    pub soul: String,
    pub version: String,
    pub about: String,
}

pub use serde_json::Value;

fn yaml_to_json(text: &str) -> Result<Value, String> {
    let y: serde_yml::Value = serde_yml::from_str(text).map_err(|e| format!("yaml: {e}"))?;
    serde_json::to_value(y).map_err(|e| e.to_string())
}

pub fn load(dir: &Path) -> Result<Config, String> {
    let mut env = env::load(&dir.join(".env")).map_err(|e| format!(".env: {e}"))?;
    // Container environment overrides the .env file (used for the test channel limit).
    for key in env.keys().cloned().collect::<Vec<_>>() {
        if let Ok(v) = std::env::var(&key) {
            env.insert(key, v);
        }
    }
    let cfg = yaml_to_json(
        &std::fs::read_to_string(dir.join("config.yaml")).map_err(|e| e.to_string())?,
    )?;
    let tools = yaml_to_json(
        &std::fs::read_to_string(dir.join("tools.yaml"))
            .unwrap_or_default()
            .replace('\t', "  "),
    )
    .unwrap_or(Value::Null);
    let soul = std::fs::read_to_string(dir.join("SOUL.md")).map_err(|e| format!("SOUL.md: {e}"))?;
    let name = std::env::var("BOT_NAME").unwrap_or_else(|_| "bot".into());
    Ok(Config {
        dir: dir.to_path_buf(),
        name,
        env,
        model: model_section(&cfg),
        tools,
        soul,
        version: read_version(dir),
        about: std::fs::read_to_string(dir.join("capabilities.md")).unwrap_or_default(),
    })
}

/// The `model` section, with a top-level `fallback_providers` list moved into it.
/// config.yaml writes the fallback next to `model:`, but the router reads it inside
/// `model:`. Without this, the fallback route was never tried.
pub fn model_section(cfg: &Value) -> Value {
    let mut model = cfg.get("model").cloned().unwrap_or(Value::Null);
    if let (Some(obj), Some(fb)) = (model.as_object_mut(), cfg.get("fallback_providers")) {
        obj.entry("fallback_providers")
            .or_insert_with(|| fb.clone());
    }
    model
}

/// Comma-separated IDs from an env value.
pub fn ids(value: Option<&String>) -> Vec<String> {
    value
        .map(|v| {
            v.split(',')
                .map(|x| x.trim().to_string())
                .filter(|x| !x.is_empty())
                .collect()
        })
        .unwrap_or_default()
}

/// <major>.<minor>.<YYYYMMDDHHmmss>, written by oci-apply at each deploy ("unknown" if absent).
pub fn read_version(dir: &Path) -> String {
    std::fs::read_to_string(dir.join("VERSION"))
        .ok()
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| "unknown".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn top_level_fallback_providers_reach_the_model_section() {
        let cfg = yaml_to_json(
            "model:\n  provider: gemini\n  default: m1\nfallback_providers:\n  - provider: groq\n    model: q1\n",
        )
        .unwrap();
        let m = model_section(&cfg);
        assert_eq!(m["provider"], "gemini");
        assert_eq!(m["fallback_providers"][0]["provider"], "groq");
        assert_eq!(m["fallback_providers"][0]["model"], "q1");
    }

    #[test]
    fn nested_fallback_providers_are_kept() {
        let cfg = yaml_to_json(
            "model:\n  provider: gemini\n  default: m1\n  fallback_providers:\n    - provider: groq\n      model: q2\n",
        )
        .unwrap();
        let m = model_section(&cfg);
        assert_eq!(m["fallback_providers"][0]["model"], "q2");
    }
}
