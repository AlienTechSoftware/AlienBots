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
        model: cfg.get("model").cloned().unwrap_or(Value::Null),
        tools,
        soul,
        version: read_version(dir),
        about: std::fs::read_to_string(dir.join("capabilities.md")).unwrap_or_default(),
    })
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
