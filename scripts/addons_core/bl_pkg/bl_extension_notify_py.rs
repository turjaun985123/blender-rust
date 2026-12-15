//! Rust port of `scripts/addons_core/bl_pkg/bl_extension_notify.py`.
//! Extension-update notifications: queued non-blocking sync of remote
//! repositories surfaced in status bar / preferences. Queueing, staleness,
//! locked-apply and status-text logic ported over stand-ins; spawning sync
//! sub-processes and driving `bpy` timers/regions is the named omission.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::path::{Path, PathBuf};

pub const ORIGINAL_PATH: &str = "scripts/addons_core/bl_pkg/bl_extension_notify.py";
pub const ORIGINAL_LINES: u32 = 631;
pub const STATUS: &str = "written-partial: bpy execution (timers, region redraw, window-manager state) and CommandBatch sub-process sync omitted";

pub const ALL: &[&str] = &[
    "update_non_blocking",
    "update_in_progress",
    "update_ui_text",
    "update_ui_region_register",
    "update_ui_region_unregister",
];
pub const USE_GRACEFUL_EXIT: bool = false;
pub const WM_EXTENSIONS_UPDATE_UNSET: i32 = -2;
pub const WM_EXTENSIONS_UPDATE_CHECKING: i32 = -1;
pub const TIME_WAIT_INIT: f64 = 0.05;
pub const TIME_WAIT_STEP: f64 = 0.1;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RepoNotifyItem {
    pub name: String,
    pub directory: String,
    pub remote_url: String,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StatusFlag {
    pub flag: u32,
    pub failure_count: usize,
    pub count: usize,
}
pub const STATUS_NOT_YET_STARTED: u32 = 0;
pub const STATUS_RUNNING: u32 = 1;
pub const STATUS_COMPLETE: u32 = 2;
pub type SyncInfo = (StatusFlag, i32, Vec<String>);

/// Count outdated packages, skipping repos vanished from preferences since
/// the notification started (must not raise).
pub fn sync_status_count_outdated_extensions(
    repos_notify: &[RepoNotifyItem],
    current_repo_directories: &HashSet<String>,
    outdated_by_directory: &dyn Fn(&str) -> usize,
) -> usize {
    repos_notify
        .iter()
        .filter(|r| current_repo_directories.contains(&r.directory))
        .map(|r| outdated_by_directory(&r.directory))
        .sum()
}

/// Directories whose `(directory, remote_url)` no longer matches prefs.
pub fn sync_calc_stale_repo_directories(
    repos_notify: &[RepoNotifyItem],
    repo_state_from_prefs: &HashSet<(String, String)>,
) -> HashSet<String> {
    repos_notify
        .iter()
        .map(|r| (r.directory.clone(), r.remote_url.clone()))
        .filter(|pair| !repo_state_from_prefs.contains(pair))
        .map(|(d, _)| d)
        .collect()
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SyncApplyResult {
    pub any_lock_errors: bool,
    pub any_stale_errors: bool,
    pub warnings: Vec<String>,
    pub applied: Vec<PathBuf>,
}

/// Move unique-extension temp files into place under repo lock (lock result
/// supplied as directory -> None/error, as `RepoLock.acquire` returns).
/// Stale/lock failure removes temp files and skips that repo.
pub fn sync_apply_locked(
    repos_notify: &[RepoNotifyItem],
    repos_notify_files: &[Vec<String>],
    unique_ext: &str,
    repo_state_from_prefs: &HashSet<(String, String)>,
    lock_result: &BTreeMap<String, Option<String>>,
) -> SyncApplyResult {
    let stale = sync_calc_stale_repo_directories(repos_notify, repo_state_from_prefs);
    let mut result = SyncApplyResult::default();
    for (repo_item, files_rel) in repos_notify.iter().zip(repos_notify_files.iter()) {
        let directory = &repo_item.directory;
        let repo_files: Vec<PathBuf> = files_rel
            .iter()
            .map(|rel| Path::new(directory).join(rel))
            .collect();
        let mut has_error = false;
        if stale.contains(directory) {
            result.warnings.push(format!(
                "Warning: \"{directory}\" has changed or been removed (skipping)"
            ));
            result.any_stale_errors = true;
            has_error = true;
        } else if let Some(Some(lock_error)) = lock_result.get(directory) {
            result.warnings.push(format!(
                "Warning: locking \"{directory}\" failed: {lock_error}"
            ));
            result.any_lock_errors = true;
            has_error = true;
        }
        if has_error {
            for filepath in &repo_files {
                if let Err(ex) = std::fs::remove_file(filepath) {
                    result.warnings.push(format!("Failed to remove file: {ex}"));
                }
            }
            continue;
        }
        for filepath in &repo_files {
            let filepath_str = filepath.to_string_lossy();
            let Some(dst_str) = filepath_str.strip_suffix(unique_ext) else {
                result.warnings.push(format!(
                    "Unexpected path without unique extension: {filepath_str}"
                ));
                continue;
            };
            let filepath_dst = PathBuf::from(dst_str);
            if filepath_dst.exists() {
                if let Err(ex) = std::fs::remove_file(&filepath_dst) {
                    result.warnings.push(format!(
                        "Failed to remove file before renaming: {ex}"
                    ));
                    continue;
                }
            }
            match std::fs::rename(filepath, &filepath_dst) {
                Ok(()) => result.applied.push(filepath_dst),
                Err(ex) => result
                    .warnings
                    .push(format!("Failed to rename file: {ex}")),
            }
        }
    }
    result
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SyncCommandPlan {
    pub directory: String,
    pub remote_name: String,
    pub remote_url: String,
    pub dry_run: bool,
    pub extension_override: String,
    pub force_exit_ok: bool,
    pub demote_connection_errors_to_status: bool,
}

/// Plan sync commands; without online access only `file://` repos sync.
/// `None` = no work, generator returns immediately.
pub fn sync_status_plan(
    repos_and_do_online: &[(RepoNotifyItem, bool)],
    online_access: bool,
    pid: u32,
    debug: bool,
) -> Option<Vec<SyncCommandPlan>> {
    let filtered: Vec<&(RepoNotifyItem, bool)> = repos_and_do_online
        .iter()
        .filter(|(repo, _)| online_access || repo.remote_url.starts_with("file://"))
        .collect();
    if filtered.is_empty() {
        return None;
    }
    let unique_ext = format!("@{pid:x}");
    Some(
        filtered
            .into_iter()
            .map(|(repo, do_online)| SyncCommandPlan {
                directory: repo.directory.clone(),
                remote_name: repo.name.clone(),
                remote_url: repo.remote_url.clone(),
                dry_run: !do_online,
                extension_override: unique_ext.clone(),
                force_exit_ok: !USE_GRACEFUL_EXIT,
                demote_connection_errors_to_status: !debug,
            })
            .collect(),
    )
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SyncMessageAction {
    CollectPath { command_index: usize, path: String },
    Report { ty: String, msg: String },
    Ignore,
}

/// Classify a batch message: PATH collects temp files; WARN/ERROR (and all
/// in debug) report, suffixed with process number when several run.
pub fn sync_message_action(
    command_index: usize,
    command_count: usize,
    ty: &str,
    msg: &str,
    debug: bool,
) -> SyncMessageAction {
    if ty == "PATH" {
        return SyncMessageAction::CollectPath {
            command_index,
            path: msg.to_string(),
        };
    }
    if !(debug || ty == "WARN" || ty == "ERROR") {
        return SyncMessageAction::Ignore;
    }
    let mut msg = msg.to_string();
    if command_count > 1 {
        msg = format!("{msg} (process {} of {command_count})", command_index + 1);
    }
    SyncMessageAction::Report {
        ty: if ty == "STATUS" { "INFO".into() } else { ty.into() },
        msg,
    }
}

pub fn sync_extra_warnings(any_lock_errors: bool, any_stale_errors: bool) -> Vec<String> {
    let mut warnings = Vec::new();
    if any_lock_errors {
        warnings.push(" Failed to acquire lock!".to_string());
    }
    if any_stale_errors {
        warnings.push(" Unexpected change in repository!".to_string());
    }
    warnings
}

/// Mirrors `CommandBatch.calc_status_text_icon_from_data`.
pub fn status_text_icon_from_data(
    status_data: StatusFlag,
    update_count: i32,
) -> (String, &'static str) {
    let fail_text = if status_data.failure_count == 0 {
        ""
    } else if status_data.failure_count == status_data.count {
        ", failed"
    } else {
        ", some actions failed"
    };
    if status_data.flag == (1 << STATUS_NOT_YET_STARTED)
        || status_data.flag & (1 << STATUS_RUNNING) != 0
    {
        return (format!("Checking for Extension Updates{fail_text}"), "SORTTIME");
    }
    if status_data.flag == (1 << STATUS_COMPLETE) {
        if update_count > 0 {
            let noun = if update_count == 1 {
                "Extension Update Available"
            } else {
                "Extension Updates Available"
            };
            return (format!("{noun} ({update_count}){fail_text}"), "INTERNET");
        }
        return (format!("All Extensions Up-to-date{fail_text}"), "CHECKMARK");
    }
    (format!("Internal error, unknown state!{fail_text}"), "ERROR")
}

/// One queued notification; only the first queue item may run.
#[derive(Clone, Debug, Default)]
pub struct NotifyHandle {
    pub sync_info: Option<SyncInfo>,
    repos: Vec<(RepoNotifyItem, bool)>,
    pub is_complete: bool,
    running: bool,
}

impl NotifyHandle {
    pub fn new(repos: Vec<(RepoNotifyItem, bool)>) -> Self {
        Self {
            sync_info: None,
            repos,
            is_complete: false,
            running: false,
        }
    }
    pub fn repos(&self) -> &[(RepoNotifyItem, bool)] {
        &self.repos
    }
    pub fn run(&mut self, queue: &[NotifyHandle], self_index: usize) -> bool {
        if !self.realize_repos_and_discard_outdated(queue, self_index) {
            return false;
        }
        self.running = true;
        true
    }
    pub fn run_ensure(&mut self, queue: &[NotifyHandle], self_index: usize) -> bool {
        if self.is_running() {
            return true;
        }
        self.run(queue, self_index)
    }
    /// Feed one generator step: outer None = exhausted, inner None = no
    /// change, tuple updates `sync_info`.
    pub fn run_step(&mut self, step: Option<Option<SyncInfo>>) -> Option<Option<SyncInfo>> {
        match &step {
            None => self.is_complete = true,
            Some(Some(info)) => self.sync_info = Some(info.clone()),
            Some(None) => {}
        }
        step
    }
    pub fn is_running(&self) -> bool {
        self.running
    }
    pub fn updates_count(&self) -> i32 {
        match &self.sync_info {
            None => WM_EXTENSIONS_UPDATE_CHECKING,
            Some((_, count, _)) => *count,
        }
    }
    pub fn ui_text(&self) -> (String, &'static str, i32) {
        match &self.sync_info {
            None => (
                "Checking for Extension Updates".into(),
                "SORTTIME",
                WM_EXTENSIONS_UPDATE_CHECKING,
            ),
            Some((status_data, update_count, extra_warnings)) => {
                let (mut text, icon) = status_text_icon_from_data(*status_data, *update_count);
                for warning in extra_warnings {
                    text.push_str(warning);
                }
                (text, icon, *update_count)
            }
        }
    }
    /// Drop repos a newer queued notification will sync online.
    pub fn realize_repos_and_discard_outdated(
        &mut self,
        queue: &[NotifyHandle],
        self_index: usize,
    ) -> bool {
        let repo_names: HashSet<&str> =
            self.repos.iter().map(|(r, _)| r.name.as_str()).collect();
        let mut other: HashSet<String> = HashSet::new();
        for notify in queue.iter().skip(self_index + 1) {
            for (repo, do_online) in notify.repos() {
                if *do_online && repo_names.contains(repo.name.as_str()) {
                    other.insert(repo.name.clone());
                }
            }
        }
        if !other.is_empty() {
            self.repos.retain(|(r, _)| !other.contains(&r.name));
            if self.repos.is_empty() {
                return false;
            }
        }
        true
    }
}

/// Queue + registered redraw regions (opaque ids; bpy validity omitted).
#[derive(Clone, Debug)]
pub struct NotifyQueue {
    pub queue: Vec<NotifyHandle>,
    pub regions: BTreeSet<u64>,
    pub extensions_updates: i32,
    pub extensions_blocked: i32,
}

impl Default for NotifyQueue {
    fn default() -> Self {
        Self::new()
    }
}

impl NotifyQueue {
    pub fn new() -> Self {
        Self {
            queue: Vec::new(),
            regions: BTreeSet::new(),
            extensions_updates: WM_EXTENSIONS_UPDATE_UNSET,
            extensions_blocked: 0,
        }
    }
    /// Queue notification, dropping completed head first. Returns timer
    /// first interval.
    pub fn update_non_blocking(
        &mut self,
        repos: Vec<(RepoNotifyItem, bool)>,
        immediate: bool,
    ) -> f64 {
        while self.queue.first().is_some_and(|n| n.is_complete) {
            self.queue.remove(0);
        }
        self.queue.push(NotifyHandle::new(repos));
        if immediate { 0.0 } else { TIME_WAIT_INIT }
    }
    pub fn update_in_progress(&self) -> Option<bool> {
        match self.queue.first() {
            Some(head) if !head.is_complete => Some(true),
            _ => None,
        }
    }
    pub fn update_ui_text(&self) -> (String, &'static str) {
        match self.queue.first() {
            Some(head) => {
                let (text, icon, _) = head.ui_text();
                (text, icon)
            }
            None => (String::new(), "NONE"),
        }
    }
    pub fn update_ui_region_register(&mut self, region: u64, valid: &HashSet<u64>) {
        self.regions.retain(|r| valid.contains(r));
        self.regions.insert(region);
    }
    pub fn update_ui_region_unregister(&mut self, region: u64) {
        self.regions.remove(&region);
    }
    pub fn region_refresh_registered(&mut self, valid: &HashSet<u64>) -> Vec<u64> {
        self.regions.retain(|r| valid.contains(r));
        self.regions.iter().copied().collect()
    }
    /// One timer tick; returns next wait or None to stop (finalizing the
    /// blocked count).
    pub fn ui_refresh_timer(
        &mut self,
        step: Option<Option<SyncInfo>>,
        blocked_count: i32,
    ) -> Option<f64> {
        loop {
            if self.queue.is_empty() {
                break;
            }
            let snapshot = self.queue.clone();
            if self.queue[0].run_ensure(&snapshot, 0) {
                break;
            }
            self.queue.remove(0);
        }
        if self.queue.is_empty() {
            if self.extensions_updates == WM_EXTENSIONS_UPDATE_CHECKING {
                self.extensions_updates = WM_EXTENSIONS_UPDATE_UNSET;
            }
            self.extensions_blocked = blocked_count;
            return None;
        }
        let sync_info = if self.queue[0].is_complete {
            None
        } else {
            match self.queue[0].run_step(step) {
                Some(None) => return Some(TIME_WAIT_STEP),
                other => other,
            }
        };
        if self.extensions_updates == WM_EXTENSIONS_UPDATE_UNSET {
            self.extensions_updates = WM_EXTENSIONS_UPDATE_CHECKING;
        }
        if sync_info.is_none() {
            if self.queue.len() <= 1 {
                if self.extensions_updates == WM_EXTENSIONS_UPDATE_CHECKING {
                    self.extensions_updates = WM_EXTENSIONS_UPDATE_UNSET;
                }
                self.extensions_blocked = blocked_count;
                return None;
            }
            self.queue.remove(0);
            return Some(TIME_WAIT_STEP);
        }
        let update_count = self.queue[0].updates_count();
        if update_count != self.extensions_updates {
            self.extensions_updates = update_count;
        }
        Some(TIME_WAIT_STEP)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn repo(name: &str, url: &str) -> RepoNotifyItem {
        RepoNotifyItem {
            name: name.into(),
            directory: format!("/repos/{name}"),
            remote_url: url.into(),
        }
    }
    #[test]
    fn stale_detection() {
        let repos = vec![repo("a", "https://x"), repo("b", "https://y")];
        let prefs: HashSet<_> = [("/repos/a".into(), "https://x".into())].into();
        assert_eq!(
            sync_calc_stale_repo_directories(&repos, &prefs),
            HashSet::from(["/repos/b".to_string()])
        );
    }
    #[test]
    fn plan_offline_file_only() {
        let repos = vec![
            (repo("a", "https://x"), true),
            (repo("b", "file:///tmp/r"), false),
        ];
        let plan = sync_status_plan(&repos, false, 0x2a, false).unwrap();
        assert_eq!(plan.len(), 1);
        assert!(plan[0].dry_run);
        assert_eq!(plan[0].extension_override, "@2a");
        assert!(sync_status_plan(&repos[..1], false, 1, false).is_none());
    }
    #[test]
    fn queue_discards_outdated() {
        let mut q = NotifyQueue::new();
        q.update_non_blocking(vec![(repo("a", "u"), true)], false);
        q.update_non_blocking(vec![(repo("a", "u"), true)], false);
        assert_eq!(q.ui_refresh_timer(Some(None), 0), Some(TIME_WAIT_STEP));
        assert_eq!(q.queue.len(), 1);
        assert_eq!(q.update_in_progress(), Some(true));
        assert_eq!(q.update_ui_text().1, "SORTTIME");
    }
    #[test]
    fn status_text_variants() {
        let done = StatusFlag {
            flag: 1 << STATUS_COMPLETE,
            failure_count: 0,
            count: 2,
        };
        assert_eq!(
            status_text_icon_from_data(done, 1).0,
            "Extension Update Available (1)"
        );
        assert_eq!(status_text_icon_from_data(done, 0).1, "CHECKMARK");
    }
}
