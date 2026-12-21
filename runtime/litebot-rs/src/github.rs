//! Read-only GitHub calls (the Rust side of bottools/github.py). The request builders are pure and
//! tested; `get` does the one HTTP request. A token is optional (public repos, lower rate limit).
use serde_json::Value;

pub const API: &str = "https://api.github.com";
const SORTS: &[&str] = &["created", "updated", "comments", "reactions"];

/// Options for an issue or PR search in one repo (same names as the tool arguments).
pub struct Search<'a> {
    pub repo: &'a str,
    pub kind: &'a str,
    pub state: &'a str,
    pub query: &'a str,
    pub limit: u32,
    pub sort: &'a str,
    pub since: &'a str,
    pub label: &'a str,
}

/// Query parameters for the search endpoint (the caller adds the path /search/issues).
pub fn search_params(o: &Search) -> Result<Vec<(String, String)>, String> {
    let Search {
        repo,
        kind,
        state,
        query,
        limit,
        sort,
        since,
        label,
    } = *o;
    if kind != "issue" && kind != "pr" {
        return Err("kind must be issue or pr".into());
    }
    if !SORTS.contains(&sort) {
        return Err("sort must be created, updated, comments or reactions".into());
    }
    let mut q = format!("repo:{repo} is:{kind}");
    if state == "open" || state == "closed" {
        q.push_str(&format!(" is:{state}"));
    }
    if !since.is_empty() {
        if !is_date(since) {
            return Err("since must be YYYY-MM-DD".into());
        }
        q.push_str(&format!(" created:>={since}"));
    }
    if !label.is_empty() {
        q.push_str(&format!(" label:\"{}\"", label.replace('"', "")));
    }
    if !query.is_empty() {
        q.push(' ');
        q.push_str(query);
    }
    let limit = limit.clamp(1, 30);
    Ok(vec![
        ("q".into(), q),
        ("per_page".into(), limit.to_string()),
        ("sort".into(), sort.into()),
        ("order".into(), "desc".into()),
    ])
}

fn is_date(s: &str) -> bool {
    s.len() == 10
        && s.as_bytes()[4] == b'-'
        && s.as_bytes()[7] == b'-'
        && s.chars()
            .enumerate()
            .all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit())
}

/// One GET to the GitHub API. Errors name the status, never the token.
pub fn get(token: &str, path: &str, params: &[(String, String)]) -> Result<Value, String> {
    let client = reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(20))
        .build()
        .map_err(|e| e.to_string())?;
    let mut req = client
        .get(format!("{API}{path}"))
        .query(params)
        .header("Accept", "application/vnd.github+json")
        .header("X-GitHub-Api-Version", "2022-11-28")
        .header("User-Agent", "alientech-litebot-rs/1.0");
    if !token.is_empty() {
        req = req.bearer_auth(token);
    }
    let resp = req
        .send()
        .map_err(|e| format!("GitHub unreachable: {}", e.without_url()))?;
    let status = resp.status();
    if !status.is_success() {
        return Err(match status.as_u16() {
            401 => "GitHub refused the token".into(),
            403 => "GitHub rate limit or no access".into(),
            404 => "not found (or no access)".into(),
            422 => "GitHub rejected the query".into(),
            code => format!("GitHub error {code}"),
        });
    }
    resp.json::<Value>()
        .map_err(|e| format!("bad GitHub reply: {e}"))
}
