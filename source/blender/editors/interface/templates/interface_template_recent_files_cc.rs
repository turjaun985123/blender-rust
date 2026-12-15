//! Interface template: `interface_template_recent_files.cc` (upstream Blender, commit 7d892b4e).
//! Rust conversion over self-contained stand-ins; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/editors/interface/templates/interface_template_recent_files.cc";
pub const ORIGINAL_LINES: u32 = 332;
pub const STATUS: &str = "written-partial: tooltip image loading and button drawing omitted; recent-file/project selection, grouping, icons and tooltip text implemented over stand-ins";

//! Recent files / recent projects splash template.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecentFile { pub filepath: String, pub exists: bool }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecentProject { pub name: String, pub path: String }
pub fn file_name(path: &str) -> &str { path.rsplit(['/', '\\']).next().unwrap_or(path) }
pub fn dir_name(path: &str) -> &str {
    match path.rfind(['/', '\\']) { Some(i) => &path[..i], None => "" } }
pub fn is_blend_file(path: &str) -> bool { file_name(path).to_lowercase().ends_with(".blend") }
pub fn recent_file_icon(path: &str) -> &'static str {
    if is_blend_file(path) { "FILE_BLEND" } else { "FILE_BACKUP" } }
pub fn path_contains(root: &str, path: &str) -> bool {
    let root = root.trim_end_matches(['/', '\\']);
    path == root || path.starts_with(&format!("{root}/")) || path.starts_with(&format!("{root}\\")) }
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RecentFilesList { pub project_files: Vec<String>, pub other_files: Vec<String> }
impl RecentFilesList { pub fn total(&self) -> usize { self.project_files.len() + self.other_files.len() } }
/// recent_files_get: in a project, reserve `project_rows` for the most
/// recent project files, fill the rest with the most recent others;
/// project group listed first. Duplicates shown once.
pub fn recent_files_get(recents: &[RecentFile], project_root: Option<&str>,
                        rows: usize, project_rows: usize) -> RecentFilesList {
    let mut shown: Vec<&RecentFile> = Vec::new();
    if let Some(root) = project_root {
        for r in recents {
            if shown.len() >= project_rows.min(rows) { break; }
            if path_contains(root, &r.filepath) && !shown.contains(&r) { shown.push(r); } } }
    for r in recents {
        if shown.len() >= rows { break; }
        if !shown.contains(&r) { shown.push(r); } }
    let mut list = RecentFilesList::default();
    for r in shown {
        if project_root.map(|root| path_contains(root, &r.filepath)).unwrap_or(false) {
            list.project_files.push(r.filepath.clone());
        } else { list.other_files.push(r.filepath.clone()); } }
    list
}
/// Tooltip: optional project header, filename, directory, missing warning.
pub fn recent_file_tooltip(file: &RecentFile, project_root: Option<&str>,
                           projects: &[RecentProject]) -> Vec<String> {
    let mut lines = Vec::new();
    if let Some(root) = project_root {
        if path_contains(root, &file.filepath) {
            let name = projects.iter().find(|p| p.path.trim_end_matches('/') == root.trim_end_matches('/'))
                .map(|p| p.name.clone()).unwrap_or_else(|| root.to_string());
            lines.push(name); lines.push(String::new()); } }
    lines.push(file_name(&file.filepath).to_string());
    lines.push(dir_name(&file.filepath).to_string());
    if !file.exists { lines.push(String::new()); lines.push("File not found".into()); }
    lines
}
/// template_recent_projects: at most `rows` entries, returns count drawn.
pub fn template_recent_projects(projects: &[RecentProject], rows: usize) -> Vec<&RecentProject> {
    projects.iter().take(rows).collect() }
pub fn template_recent_files(recents: &[RecentFile], project_root: Option<&str>,
                             rows: usize, project_rows: usize) -> RecentFilesList {
    recent_files_get(recents, project_root, rows, project_rows) }
#[cfg(test)]
mod tests {
    use super::*;
    fn rf(p: &str) -> RecentFile { RecentFile { filepath: p.into(), exists: true } }
    #[test] fn project_reservation() {
        let recents = vec![rf("/other/a.blend"), rf("/proj/b.blend"), rf("/proj/c.blend"), rf("/other/d.blend")];
        let list = recent_files_get(&recents, Some("/proj"), 3, 2);
        assert_eq!(list.project_files, vec!["/proj/b.blend", "/proj/c.blend"]);
        assert_eq!(list.other_files, vec!["/other/a.blend"]);
    }
    #[test] fn no_project_plain_recent() {
        let recents = vec![rf("/a.blend"), rf("/b.blend1")];
        let list = recent_files_get(&recents, None, 5, 2);
        assert_eq!(list.total(), 2);
        assert_eq!(recent_file_icon("/b.blend1"), "FILE_BACKUP");
    }
    #[test] fn tooltip_missing() {
        let f = RecentFile { filepath: "/x/y.blend".into(), exists: false };
        let tip = recent_file_tooltip(&f, None, &[]);
        assert_eq!(tip[0], "y.blend"); assert!(tip.contains(&"File not found".to_string()));
    }
}
