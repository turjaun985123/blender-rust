//! Rust conversion of upstream Blender tool `tools/utils/gitea_inactive_developers.py`.
//!
//! Tool logic is implemented as pure functions where possible;
//! subprocess, filesystem, network, GUI and Blender-runtime effects are
//! recorded as action values for a caller to perform, and any such
//! omission is named in [`STATUS`].

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "tools/utils/gitea_inactive_developers.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 254;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: Gitea HTTP API requests with retry and CSV file writes recorded as actions, not executed; token read from environment by caller";

pub const GITEA_DOMAIN: &str = "https://projects.blender.org/";
pub const RESULTS_PER_PAGE: usize = 25;
pub const TEAMS: &[&str] = &[
    "Developers", "Add-ons", "Translation", "Documentation",
    "Technical-Artists", "Contributors",
];
pub const ORGANIZATION_NAME: &str = "blender";
/// Retry policy of the original decorator.
pub const RETRY_TRIES: u32 = 10;
pub const RETRY_DELAY_SECS: u64 = 1;
pub const RETRY_BACKOFF: u64 = 2;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TeamMember {
    pub id: i64,
    pub login: String,
    pub full_name: String,
    /// ISO-8601 timestamp as returned by the API.
    pub last_login: String,
}

impl std::fmt::Display for TeamMember {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{};{};{};{};{}{}\n", self.id, self.login, self.full_name,
               self.last_login, GITEA_DOMAIN, self.login)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    /// GET `<api_url>/<method>?limit=25&page=<page>` with token auth header.
    ApiGet { method: String, page: usize },
    WriteFile { path: String, contents: String },
    Log(String),
    Exit(i32),
}

/// Next page, if the current page does not cover `X-Total-Count`.
pub fn get_next_page(total_count: usize, page: usize) -> Option<usize> {
    if page * RESULTS_PER_PAGE >= total_count { None } else { Some(page + 1) }
}

pub fn api_url() -> String { format!("{GITEA_DOMAIN}api/v1/") }

pub fn teams_method(org: &str) -> String { format!("orgs/{org}/teams") }
pub fn members_method(team_id: i64) -> String { format!("teams/{team_id}/members") }

/// Find a team id by name in `(name, id)` pairs from the API.
pub fn find_team_id(teams: &[(String, i64)], team_name: &str) -> Option<i64> {
    teams.iter().find(|(name, _)| name == team_name).map(|(_, id)| *id)
}

/// Days since epoch for an ISO date `YYYY-MM-DD...` (civil algorithm).
pub fn date_to_days(iso: &str) -> Option<i64> {
    let y: i64 = iso.get(0..4)?.parse().ok()?;
    let m: i64 = iso.get(5..7)?.parse().ok()?;
    let d: i64 = iso.get(8..10)?.parse().ok()?;
    let y_adj = if m <= 2 { y - 1 } else { y };
    let era = if y_adj >= 0 { y_adj } else { y_adj - 399 } / 400;
    let yoe = y_adj - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some(era * 146097 + doe - 719468)
}

/// Inactive when the last login is more than two years (730 days) ago.
pub fn is_inactive(member: &TeamMember, now_iso: &str) -> bool {
    match (date_to_days(&member.last_login), date_to_days(now_iso)) {
        (Some(last), Some(now)) => last < now - 2 * 365,
        _ => false,
    }
}

pub fn csv_for_team(members: &[TeamMember], now_iso: &str) -> String {
    let mut out = String::from("id;login;full_name;last_login;url\n");
    for member in members.iter().filter(|m| is_inactive(m, now_iso)) {
        out.push_str(&member.to_string());
    }
    out
}

/// Plan for one team, given its fetched members.
pub fn team_plan(team_name: &str, team_id: Option<i64>,
                 members: &[TeamMember], now_iso: &str) -> Vec<Action> {
    let mut actions = vec![
        Action::Log(team_name.to_string()),
        Action::ApiGet { method: teams_method(ORGANIZATION_NAME), page: 1 },
    ];
    let team_id = match team_id {
        Some(id) => id,
        None => {
            actions.push(Action::Log(format!("No team found with name: {team_name}")));
            actions.push(Action::Exit(2));
            return actions;
        }
    };
    actions.push(Action::ApiGet { method: members_method(team_id), page: 1 });
    let inactive = members.iter().filter(|m| is_inactive(m, now_iso)).count();
    actions.push(Action::Log(format!("  Total members:{}", members.len())));
    actions.push(Action::Log(format!("  Inactive members: {inactive}")));
    let file_name = format!("{}.csv", team_name.to_lowercase());
    actions.push(Action::WriteFile {
        path: file_name.clone(), contents: csv_for_team(members, now_iso) });
    actions.push(Action::Log(format!("  Output file: {file_name}")));
    actions
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn paging_and_inactive() {
        assert_eq!(get_next_page(60, 1), Some(2));
        assert_eq!(get_next_page(60, 3), None);
        let member = TeamMember { id: 1, login: "ann".into(), full_name: "Ann".into(),
                                  last_login: "2020-01-01T00:00:00Z".into() };
        assert!(is_inactive(&member, "2026-01-01"));
        assert!(member.to_string().ends_with("https://projects.blender.org/ann\n"));
        assert_eq!(date_to_days("1970-01-01"), Some(0));
    }
}
