//! Knowledge search (BM25), ported from src/litebot/bottools/kb.py. Same scoring and rules:
//! a query matches only through a question or keyword, and loose matches below MIN_SCORE are dropped.
use serde_json::Value;
use std::collections::{HashMap, HashSet};

pub const K1: f64 = 1.5;
pub const B: f64 = 0.75;
pub const MIN_SCORE: f64 = 0.4;
const STOP: &[&str] = &[
    "a", "an", "the", "is", "are", "of", "to", "in", "on", "and", "or", "do", "does", "i", "my",
    "it", "how", "what", "where", "can", "be", "for", "with", "this", "that", "me", "you", "there",
];

pub fn tokens(text: &str) -> Vec<String> {
    text.to_lowercase()
        .split(|c: char| !(c.is_alphanumeric() || c == '_' || c == '.' || c == '+' || c == '-'))
        .filter(|t| t.chars().count() > 1 && !STOP.contains(t))
        .map(|t| t.to_string())
        .collect()
}

fn doc(e: &Value) -> Vec<String> {
    let qs: Vec<&str> = e["questions"]
        .as_array()
        .map(|a| a.iter().filter_map(|v| v.as_str()).collect())
        .unwrap_or_default();
    let kws: Vec<&str> = e["keywords"]
        .as_array()
        .map(|a| a.iter().filter_map(|v| v.as_str()).collect())
        .unwrap_or_default();
    let mut d = Vec::new();
    let qtext = qs.join(" ");
    d.extend(tokens(&format!("{qtext} {qtext}")));
    d.extend(tokens(&kws.join(" ")));
    d.extend(tokens(e["answer"].as_str().unwrap_or("")));
    d
}

/// (index, score) for each entry; 0 unless a query word matches a question or keyword.
pub fn bm25(query: &str, entries: &[Value]) -> Vec<(usize, f64)> {
    let qwords: HashSet<String> = tokens(query).into_iter().collect();
    let docs: Vec<Vec<String>> = entries.iter().map(doc).collect();
    let n = docs.len() as f64;
    let avg = if docs.is_empty() {
        1.0
    } else {
        docs.iter().map(|d| d.len()).sum::<usize>() as f64 / n
    };
    let mut df: HashMap<&str, usize> = HashMap::new();
    for d in &docs {
        let uniq: HashSet<&str> = d.iter().map(|s| s.as_str()).collect();
        for w in uniq {
            *df.entry(w).or_insert(0) += 1;
        }
    }
    entries
        .iter()
        .enumerate()
        .map(|(i, e)| {
            let direct: HashSet<String> = tokens(&format!(
                "{} {}",
                e["questions"]
                    .as_array()
                    .map(|a| a
                        .iter()
                        .filter_map(|v| v.as_str())
                        .collect::<Vec<_>>()
                        .join(" "))
                    .unwrap_or_default(),
                e["keywords"]
                    .as_array()
                    .map(|a| a
                        .iter()
                        .filter_map(|v| v.as_str())
                        .collect::<Vec<_>>()
                        .join(" "))
                    .unwrap_or_default()
            ))
            .into_iter()
            .collect();
            if qwords.intersection(&direct).next().is_none() {
                return (i, 0.0);
            }
            let d = &docs[i];
            let mut tf: HashMap<&str, usize> = HashMap::new();
            for w in d {
                *tf.entry(w.as_str()).or_insert(0) += 1;
            }
            let mut score = 0.0;
            for w in &qwords {
                let f = *tf.get(w.as_str()).unwrap_or(&0);
                if f == 0 {
                    continue;
                }
                let dfw = *df.get(w.as_str()).unwrap_or(&0) as f64;
                let idf = (1.0 + (n - dfw + 0.5) / (dfw + 0.5)).ln().max(0.5);
                let f = f as f64;
                score += idf * f * (K1 + 1.0) / (f + K1 * (1.0 - B + B * d.len() as f64 / avg));
            }
            (i, score)
        })
        .collect()
}

/// The best entries for a query (at most `limit`), with the score; empty when nothing fits.
pub fn lookup<'a>(query: &str, entries: &'a [Value], limit: usize) -> Vec<(&'a Value, f64)> {
    let mut ranked = bm25(query, entries);
    ranked.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    ranked
        .into_iter()
        .take(limit.clamp(1, 5))
        .take_while(|(_, s)| *s >= MIN_SCORE)
        .map(|(i, s)| (&entries[i], s))
        .collect()
}
