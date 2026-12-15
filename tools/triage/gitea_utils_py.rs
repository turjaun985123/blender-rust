//! Helpers for inspecting Gitea users, pulls and issues via the
//! projects.blender.org API. Converted from upstream Blender
//! `tools/triage/gitea_utils.py` (GPL-2.0-or-later).
//!
//! HTTP and subprocess effects are not performed here: callers supply a
//! fetcher closure, and [`git_username_detect_action`] records the git
//! command that would be run.

use std::collections::BTreeMap;

pub const ORIGINAL_PATH: &str = "tools/triage/gitea_utils.py";
pub const ORIGINAL_LINES: u32 = 274;
pub const STATUS: &str =
    "written-partial: HTTP requests and git subprocess recorded as caller-supplied fetcher/actions, not executed";

pub const API_TOKEN_ENV: &str = "GITEA_API_TOKEN";
pub const BASE_API_URL: &str = "https://projects.blender.org/api/v1";

/// Minimal JSON value (the original worked with untyped dicts/lists).
#[derive(Debug, Clone, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<Json>),
    Obj(BTreeMap<String, Json>),
}

impl Json {
    pub fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Obj(m) => m.get(key),
            _ => None,
        }
    }
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Json::Str(s) => Some(s),
            _ => None,
        }
    }
    pub fn as_arr(&self) -> Option<&[Json]> {
        match self {
            Json::Arr(a) => Some(a),
            _ => None,
        }
    }
    pub fn truthy(&self) -> bool {
        match self {
            Json::Null => false,
            Json::Bool(b) => *b,
            Json::Num(n) => *n != 0.0,
            Json::Str(s) => !s.is_empty(),
            Json::Arr(a) => !a.is_empty(),
            Json::Obj(m) => !m.is_empty(),
        }
    }
}

/// Parse JSON text (objects, arrays, strings with escapes incl.
/// surrogate pairs, numbers, literals). `None` on malformed input.
pub fn json_parse(text: &str) -> Option<Json> {
    let b: Vec<char> = text.chars().collect();
    let mut pos = 0usize;
    fn ws(b: &[char], p: &mut usize) {
        while *p < b.len() && b[*p].is_whitespace() {
            *p += 1;
        }
    }
    fn value(b: &[char], p: &mut usize) -> Option<Json> {
        ws(b, p);
        match *b.get(*p)? {
            '{' => {
                *p += 1;
                let mut map = BTreeMap::new();
                ws(b, p);
                if b.get(*p) == Some(&'}') {
                    *p += 1;
                    return Some(Json::Obj(map));
                }
                loop {
                    let key = match value(b, p)? {
                        Json::Str(s) => s,
                        _ => return None,
                    };
                    ws(b, p);
                    if b.get(*p) != Some(&':') {
                        return None;
                    }
                    *p += 1;
                    let v = value(b, p)?;
                    map.insert(key, v);
                    ws(b, p);
                    match b.get(*p) {
                        Some(',') => *p += 1,
                        Some('}') => {
                            *p += 1;
                            return Some(Json::Obj(map));
                        }
                        _ => return None,
                    }
                }
            }
            '[' => {
                *p += 1;
                let mut arr = Vec::new();
                ws(b, p);
                if b.get(*p) == Some(&']') {
                    *p += 1;
                    return Some(Json::Arr(arr));
                }
                loop {
                    arr.push(value(b, p)?);
                    ws(b, p);
                    match b.get(*p) {
                        Some(',') => *p += 1,
                        Some(']') => {
                            *p += 1;
                            return Some(Json::Arr(arr));
                        }
                        _ => return None,
                    }
                }
            }
            '"' => {
                *p += 1;
                let mut s = String::new();
                loop {
                    let c = *b.get(*p)?;
                    *p += 1;
                    match c {
                        '"' => return Some(Json::Str(s)),
                        '\\' => {
                            let e = *b.get(*p)?;
                            *p += 1;
                            match e {
                                'n' => s.push('\n'),
                                't' => s.push('\t'),
                                'r' => s.push('\r'),
                                'b' => s.push('\u{8}'),
                                'f' => s.push('\u{c}'),
                                'u' => {
                                    let hex: String = b.get(*p..*p + 4)?.iter().collect();
                                    *p += 4;
                                    let mut code = u32::from_str_radix(&hex, 16).ok()?;
                                    if (0xD800..0xDC00).contains(&code)
                                        && b.get(*p) == Some(&'\\')
                                        && b.get(*p + 1) == Some(&'u')
                                    {
                                        let hex2: String =
                                            b.get(*p + 2..*p + 6)?.iter().collect();
                                        let lo = u32::from_str_radix(&hex2, 16).ok()?;
                                        code = 0x10000 + ((code - 0xD800) << 10) + (lo - 0xDC00);
                                        *p += 6;
                                    }
                                    s.push(char::from_u32(code).unwrap_or('\u{fffd}'));
                                }
                                other => s.push(other),
                            }
                        }
                        other => s.push(other),
                    }
                }
            }
            't' if b.get(*p..*p + 4) == Some(&['t', 'r', 'u', 'e'][..]) => {
                *p += 4;
                Some(Json::Bool(true))
            }
            'f' if b.get(*p..*p + 5) == Some(&['f', 'a', 'l', 's', 'e'][..]) => {
                *p += 5;
                Some(Json::Bool(false))
            }
            'n' if b.get(*p..*p + 4) == Some(&['n', 'u', 'l', 'l'][..]) => {
                *p += 4;
                Some(Json::Null)
            }
            _ => {
                let start = *p;
                while *p < b.len() && "-+0123456789.eE".contains(b[*p]) {
                    *p += 1;
                }
                if start == *p {
                    return None;
                }
                let text: String = b[start..*p].iter().collect();
                text.parse::<f64>().ok().map(Json::Num)
            }
        }
    }
    let v = value(&b, &mut pos)?;
    ws(&b, &mut pos);
    if pos == b.len() {
        Some(v)
    } else {
        None
    }
}

/// A recorded external effect (HTTP request or subprocess).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Action {
    pub kind: &'static str,
    pub detail: String,
}

/// Authorization header value for a token, if present (original read it
/// from the `GITEA_API_TOKEN` environment variable).
pub fn authorization_header(token: Option<&str>) -> Option<String> {
    token.filter(|t| !t.is_empty()).map(|t| format!("token {t}"))
}

/// Percent-encode a query component (urlencode semantics: space -> `+`).
pub fn url_encode_component(s: &str) -> String {
    let mut out = String::new();
    for byte in s.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'_' | b'.' | b'-' | b'~' => {
                out.push(byte as char)
            }
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

pub fn url_encode_query(params: &[(String, String)]) -> String {
    params
        .iter()
        .map(|(k, v)| format!("{}={}", url_encode_component(k), url_encode_component(v)))
        .collect::<Vec<_>>()
        .join("&")
}

/// Fetch JSON via the caller's transport (URL + optional Authorization
/// header -> body or error string; original printed errors unless quiet).
pub fn url_json_get<F>(url: &str, token: Option<&str>, quiet: bool, fetch: &F) -> Option<Json>
where
    F: Fn(&str, Option<&str>) -> Result<String, String>,
{
    let auth = authorization_header(token);
    match fetch(url, auth.as_deref()) {
        Ok(body) => json_parse(&body),
        Err(ex) => {
            if !quiet {
                println!("{url}");
                println!("Error making HTTP request: {ex}");
            }
            None
        }
    }
}

/// Fetch all pages of a list endpoint. Page 1 omits the `page`
/// parameter (server quirk noted in the original).
pub fn url_json_get_all_pages<F>(
    url: &str,
    token: Option<&str>,
    verbose: bool,
    fetch: &F,
) -> Vec<Json>
where
    F: Fn(&str, Option<&str>) -> Result<String, String>,
{
    let mut result = Vec::new();
    let mut page = 1u32;
    loop {
        if verbose {
            print!("Requesting page {page}\r");
        }
        let page_url;
        let target = if page == 1 {
            url
        } else {
            let separator = if url.contains('?') { '&' } else { '?' };
            page_url = format!("{url}{separator}page={page}");
            &page_url
        };
        match url_json_get(target, token, false, fetch) {
            Some(Json::Arr(items)) if !items.is_empty() => result.extend(items),
            _ => break,
        }
        page += 1;
    }
    result
}

pub fn gitea_user_url(username: &str) -> String {
    format!("{BASE_API_URL}/users/{username}")
}

pub fn gitea_issue_url(issue_fullname: &str) -> String {
    format!("{BASE_API_URL}/repos/{issue_fullname}")
}

pub fn gitea_activities_url(username: &str, date: &str) -> String {
    format!("{BASE_API_URL}/users/{username}/activities/feeds?only-performed-by=true&date={date}")
}

pub fn gitea_pull_request_by_base_and_head_url(repo_name: &str, base: &str, head: &str) -> String {
    format!("{BASE_API_URL}/repos/{repo_name}/pulls/{base}/{head}")
}

pub fn gitea_compare_commits_url(repo_name: &str, compare: &str) -> String {
    // Skip the files of each commit: not needed, slower.
    format!("{BASE_API_URL}/repos/{repo_name}/compare/{compare}?files=false")
}

/// Commit list from a compare response (empty when uncomparable).
pub fn compare_commits(result: Option<&Json>) -> Vec<Json> {
    match result.and_then(|r| r.get("commits")) {
        Some(Json::Arr(items)) => items.clone(),
        _ => Vec::new(),
    }
}

#[derive(Debug, Clone, Default)]
pub struct IssueSearch {
    pub repo: Option<String>,
    pub kind: Option<String>,
    pub since: Option<String>,
    pub before: Option<String>,
    pub state: String,
    pub labels: Option<String>,
    pub created: bool,
    pub reviewed: bool,
    pub access_token: Option<String>,
    pub verbose: bool,
}

/// Build the issue-search URL: only truthy parameters are sent,
/// booleans become "true". Also returns printable (token-free) params.
pub fn gitea_json_issues_search_url(search: &IssueSearch) -> (String, Vec<(String, String)>) {
    let mut params: Vec<(String, String)> = Vec::new();
    let mut push_opt = |key: &str, value: &Option<String>| {
        if let Some(v) = value {
            if !v.is_empty() {
                params.push((key.to_string(), v.clone()));
            }
        }
    };
    push_opt("type", &search.kind);
    push_opt("since", &search.since);
    push_opt("before", &search.before);
    if !search.state.is_empty() {
        params.push(("state".to_string(), search.state.clone()));
    }
    push_opt("labels", &search.labels);
    if search.created {
        params.push(("created".to_string(), "true".to_string()));
    }
    if search.reviewed {
        params.push(("reviewed".to_string(), "true".to_string()));
    }
    push_opt("access_token", &search.access_token);
    let printable: Vec<(String, String)> = params
        .iter()
        .filter(|(k, _)| k != "type" && k != "access_token")
        .cloned()
        .collect();
    let base = match &search.repo {
        None => format!("{BASE_API_URL}/repos/issues/search"),
        Some(repo) => format!("{BASE_API_URL}/repos/{repo}/issues"),
    };
    (format!("{base}?{}", url_encode_query(&params)), printable)
}

pub fn gitea_json_issues_search<F>(search: &IssueSearch, token: Option<&str>, fetch: &F) -> Vec<Json>
where
    F: Fn(&str, Option<&str>) -> Result<String, String>,
{
    let (url, printable) = gitea_json_issues_search_url(search);
    if search.verbose {
        println!(
            "# Searching for {} #",
            search.kind.as_deref().unwrap_or("issues and pulls")
        );
        println!("Query params: {printable:?}");
    }
    let issues = url_json_get_all_pages(&url, token, search.verbose, fetch);
    if search.verbose {
        println!("Total: {}        \n", issues.len());
    }
    issues
}

/// Timeline URL with optional RFC3339 since/before bounds.
pub fn issue_timeline_url(
    issue_fullname: &str,
    date_start: Option<&str>,
    date_end: Option<&str>,
) -> String {
    let mut url = format!("{BASE_API_URL}/repos/{issue_fullname}/timeline");
    let mut params = Vec::new();
    if let Some(s) = date_start {
        params.push(("since".to_string(), s.to_string()));
    }
    if let Some(e) = date_end {
        params.push(("before".to_string(), e.to_string()));
    }
    if !params.is_empty() {
        url.push('?');
        url.push_str(&url_encode_query(&params));
    }
    url
}

/// Filter timeline events: with both labels and event types given, an
/// event is included if either matches.
pub fn filter_issue_events(
    events: Vec<Json>,
    username: Option<&str>,
    labels: Option<&[&str]>,
    event_types: Option<&[&str]>,
) -> Vec<Json> {
    let mut result = Vec::new();
    for event in events {
        if !event.truthy() {
            continue;
        }
        if let Some(name) = username {
            let event_user = event
                .get("user")
                .and_then(|u| u.get("username"))
                .and_then(Json::as_str);
            if event_user != Some(name) {
                continue;
            }
        }
        let event_type = event.get("type").and_then(Json::as_str).unwrap_or("");
        let label_match = labels.is_some_and(|ls| {
            event_type == "label"
                && event
                    .get("label")
                    .and_then(|l| l.get("name"))
                    .and_then(Json::as_str)
                    .is_some_and(|n| ls.contains(&n))
        });
        let type_match = event_types.is_some_and(|ts| ts.contains(&event_type));
        if label_match || type_match {
            // pass
        } else if labels.is_some() || event_types.is_some() {
            continue;
        }
        result.push(event);
    }
    result
}

/// The git command the original ran to detect the configured username.
/// Recorded, not run.
pub fn git_username_detect_action(repo_dir: &str) -> Action {
    Action {
        kind: "subprocess",
        detail: format!("git config user.username (cwd={repo_dir})"),
    }
}

pub fn git_username_from_output(stdout: &str, success: bool) -> Option<String> {
    if success {
        Some(stdout.trim_end().to_string())
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_values() {
        let v = json_parse("{\"a\":[1,true,null,\"x\\n\"],\"b\":{\"c\":2.5}}").unwrap();
        assert_eq!(v.get("b").and_then(|b| b.get("c")), Some(&Json::Num(2.5)));
        assert_eq!(v.get("a").map(|a| a.as_arr().unwrap().len()), Some(4));
        assert!(json_parse("{bad").is_none());
    }

    #[test]
    fn pagination_stops_on_empty() {
        let fetch = |url: &str, _auth: Option<&str>| -> Result<String, String> {
            if url.contains("page=2") {
                Ok("[3]".to_string())
            } else if url.contains("page=") {
                Ok("[]".to_string())
            } else {
                Ok("[1,2]".to_string())
            }
        };
        assert_eq!(url_json_get_all_pages("https://x/y", None, false, &fetch).len(), 3);
    }

    #[test]
    fn search_url_filters_falsy() {
        let search = IssueSearch {
            repo: Some("blender/blender".into()),
            kind: Some("issues".into()),
            state: "open".into(),
            labels: Some("Severity/High".into()),
            verbose: true,
            ..Default::default()
        };
        let (url, printable) = gitea_json_issues_search_url(&search);
        assert!(url.contains("labels=Severity%2FHigh"));
        assert!(!url.contains("created"));
        assert!(printable.iter().all(|(k, _)| k != "type"));
    }

    #[test]
    fn event_filter_label_or_type() {
        let events = vec![
            json_parse("{\"type\":\"label\",\"label\":{\"name\":\"Status/Confirmed\"},\"user\":{\"username\":\"u\"}}").unwrap(),
            json_parse("{\"type\":\"close\",\"user\":{\"username\":\"u\"}}").unwrap(),
            json_parse("{\"type\":\"comment\",\"user\":{\"username\":\"v\"}}").unwrap(),
        ];
        let kept = filter_issue_events(events, Some("u"), Some(&["Status/Confirmed"]), Some(&["close"]));
        assert_eq!(kept.len(), 2);
    }
}
