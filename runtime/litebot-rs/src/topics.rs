//! Topic hints and short forms, ported from topic_hints, short_forms and merge_keywords in bot.py.
//! Matching is on whole words and phrases, case-insensitive for topics and exact for short forms.
use serde_json::Value;

/// Shared entries, then the bot's own; an own entry with the same keyword replaces the shared one.
pub fn merge(shared: &[Value], own: &[Value]) -> Vec<Value> {
    let mut out: Vec<Value> = Vec::new();
    for e in shared.iter().chain(own.iter()) {
        let kw = e["keyword"].as_str().unwrap_or("").to_lowercase();
        if kw.is_empty() {
            continue;
        }
        match out
            .iter()
            .position(|x| x["keyword"].as_str().unwrap_or("").to_lowercase() == kw)
        {
            Some(i) => out[i] = e.clone(),
            None => out.push(e.clone()),
        }
    }
    out
}

fn whole_word_at(text: &str, term: &str, case_insensitive: bool) -> Option<usize> {
    let (hay, needle) = if case_insensitive {
        (text.to_lowercase(), term.to_lowercase())
    } else {
        (text.to_string(), term.to_string())
    };
    if needle.is_empty() {
        return None;
    }
    let mut from = 0;
    while let Some(pos) = hay[from..].find(&needle) {
        let start = from + pos;
        let end = start + needle.len();
        let before_ok = hay[..start]
            .chars()
            .next_back()
            .map(|c| !(c.is_alphanumeric() || c == '_'))
            .unwrap_or(true);
        let after_ok = hay[end..]
            .chars()
            .next()
            .map(|c| !(c.is_alphanumeric() || c == '_'))
            .unwrap_or(true);
        if before_ok && after_ok {
            return Some(start);
        }
        from = start + needle.len().max(1);
    }
    None
}

/// "Topics in this message" block: first 5 matched topics in order of first appearance.
pub fn topic_hints(text: &str, entries: &[Value]) -> String {
    let mut found: Vec<(usize, &Value)> = Vec::new();
    for e in entries {
        let mut terms = vec![e["keyword"].as_str().unwrap_or("").to_string()];
        terms.extend(
            e["alternatives"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .filter_map(|v| v.as_str().map(String::from))
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default(),
        );
        let pos = terms
            .iter()
            .filter_map(|t| whole_word_at(text, t, true))
            .min();
        if let Some(p) = pos {
            found.push((p, e));
        }
    }
    found.sort_by_key(|(p, _)| *p);
    let lines: Vec<String> = found
        .iter()
        .take(5)
        .map(|(_, e)| {
            format!(
                "- {}: {} Do: {}",
                e["keyword"].as_str().unwrap_or(""),
                e["description"].as_str().unwrap_or(""),
                e["prompt"].as_str().unwrap_or("")
            )
        })
        .collect();
    if lines.is_empty() {
        String::new()
    } else {
        format!(
            "Topics in this message (what each is, what to do):\n{}",
            lines.join("\n")
        )
    }
}

/// Short forms (PR, CI, RTL...) found in the text, as one line.
pub fn short_forms(text: &str, terms: &[Value]) -> String {
    let mut seen: Vec<String> = Vec::new();
    for t in terms {
        let forms: Vec<String> = t["forms"]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|v| v.as_str().map(String::from))
                    .collect()
            })
            .unwrap_or_else(|| vec![t["short"].as_str().unwrap_or("").to_string()]);
        for form in forms {
            if !form.is_empty() && whole_word_at(text, &form, false).is_some() {
                let hint = t["hint"]
                    .as_str()
                    .map(|h| format!(" ({h})"))
                    .unwrap_or_default();
                seen.push(format!(
                    "{form} = {}{hint}",
                    t["means"].as_str().unwrap_or("")
                ));
                break;
            }
        }
    }
    if seen.is_empty() {
        String::new()
    } else {
        format!("Short forms in this message: {}", seen.join("; "))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn whole_words_and_order() {
        let entries = vec![
            json!({"keyword": "bug", "alternatives": ["crash"], "description": "d1", "prompt": "p1"}),
            json!({"keyword": "download", "alternatives": [], "description": "d2", "prompt": "p2"}),
        ];
        let out = topic_hints("the app will crash, then a download", &entries);
        assert!(out.find("- bug").unwrap() < out.find("- download").unwrap());
        assert_eq!(topic_hints("switch to dark mode", &entries), "");
        assert_eq!(topic_hints("bugs everywhere", &entries), "");
    }

    #[test]
    fn own_entry_overrides_shared() {
        let shared = vec![json!({"keyword": "nightly", "description": "shared"})];
        let own = vec![json!({"keyword": "Nightly", "description": "own"})];
        let m = merge(&shared, &own);
        assert_eq!(m.len(), 1);
        assert_eq!(m[0]["description"], "own");
    }

    #[test]
    fn short_forms_match_whole_words() {
        let terms = vec![
            json!({"short": "PR", "forms": ["PR", "PRs"], "means": "pull request", "hint": "kind pr"}),
        ];
        assert!(short_forms("how many open PRs?", &terms).contains("PRs = pull request (kind pr)"));
        assert_eq!(short_forms("prism", &terms), "");
    }
}
