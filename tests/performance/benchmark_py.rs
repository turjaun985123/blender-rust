//! Main entry point for running benchmark tests.
//! Rust conversion of upstream Blender `tests/performance/benchmark.py` (commit 7d892b4e).
//! Self-contained stand-ins replace bpy/gtest/CMake runtime where noted.

pub const ORIGINAL_PATH: &str = "tests/performance/benchmark.py";
pub const ORIGINAL_LINES: u32 = 733;
pub const STATUS: &str = "written-partial: environment/build/run/graph execution delegated to injected stand-ins; status layout and CLI parsing modeled";


use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};
pub fn find_blender_git_dir_from(cwd: &Path) -> Option<PathBuf> {
    let mut cur = Some(cwd);
    while let Some(p) = cur { if p.join(".git").exists() { return Some(p.to_path_buf()); } cur = p.parent(); }
    None
}
pub fn find_blender_git_dir() -> Option<PathBuf> {
    std::env::current_dir().ok().and_then(|c| find_blender_git_dir_from(&c))
}
pub fn get_tests_base_dir(blender_git_dir: &Path) -> PathBuf {
    blender_git_dir.parent().map(|p| p.join("benchmark")).unwrap_or_else(|| PathBuf::from("benchmark"))
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Entry {
    pub test: String, pub category: String, pub revision: String, pub device_id: String,
    pub status: String, pub error_msg: String, pub exception_msg: String,
    pub output: BTreeMap<String,f64>,
}
#[derive(Clone, Debug, Default)]
pub struct Config {
    pub benchmark_type: String, pub entries: Vec<Entry>, pub revision_names: Vec<String>,
    pub has_multiple_categories: bool, pub has_multiple_devices: bool,
}
impl Config {
    pub fn new(benchmark_type: &str, entries: Vec<Entry>, revision_names: Vec<String>) -> Self {
        let cats: HashSet<_> = entries.iter().map(|e| &e.category).collect();
        let devs: HashSet<_> = entries.iter().map(|e| normalize_device_id(&e.device_id)).collect();
        Self { benchmark_type: benchmark_type.into(), has_multiple_categories: cats.len()>1,
               has_multiple_devices: devs.len()>1, entries, revision_names }
    }
}
pub fn normalize_device_id(device_id: &str) -> String {
    device_id.split('+').map(|id| match id.rsplit_once('_') {
        Some((_, s)) if !s.is_empty() && s.chars().all(|c| c.is_ascii_digit()) => id.to_string(),
        _ => format!("{id}_0"),
    }).collect::<Vec<_>>().join("+")
}
pub fn use_revision_columns(config: &Config) -> bool {
    config.benchmark_type == "comparison" && !config.entries.is_empty()
}
pub const STATUS_FIELDS: &[&str] = &["revision", "device"];
pub const ROW_FIELDS: &[&str] = &["revision", "category", "device"];
pub fn status_field_name(field: &str) -> &'static str {
    match field { "revision" => "Revision", "category" => "Category", "device" => "Device", _ => "" }
}
pub fn parse_status_columns(columns_arg: &str) -> Result<Vec<String>, String> {
    let columns: Vec<String> = columns_arg.split(',').map(|s| s.trim().to_lowercase()).filter(|s| !s.is_empty()).collect();
    let invalid: Vec<&String> = columns.iter().filter(|c| !STATUS_FIELDS.contains(&c.as_str())).collect();
    if !invalid.is_empty() {
        return Err(format!("Unknown field: {} (valid fields are: {})",
            invalid.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(", "), STATUS_FIELDS.join(", ")));
    }
    for c in &columns {
        if columns.iter().filter(|x| *x == c).count() > 1 {
            return Err(format!("Field listed multiple times: {c}"));
        }
    }
    Ok(columns)
}
pub fn field_value(entry: &Entry, field: &str) -> String {
    match field { "revision" => entry.revision.clone(), "category" => entry.category.clone(),
                  _ => normalize_device_id(&entry.device_id) }
}
pub fn field_values(config: &Config, entries: &[Entry], field: &str) -> Vec<String> {
    if field == "revision" { return config.revision_names.clone(); }
    let mut v: Vec<String> = entries.iter().map(|e| field_value(e, field)).collect();
    v.sort(); v.dedup(); v
}
#[derive(Clone, Debug, PartialEq)]
pub struct StatusLayout { pub default: bool, pub left: Vec<String>, pub dims: Vec<String>, pub combos: Vec<Vec<String>> }
pub fn resolve_status_layout(config: &Config, columns: &[String]) -> StatusLayout {
    let (dims, mut left): (Vec<String>, Vec<String>) = if columns.is_empty() {
        let (dims, mut left) = if use_revision_columns(config) { (vec!["revision".into()], vec![]) }
                               else { (vec![], vec!["revision".into()]) };
        if config.has_multiple_categories { left.push("category".into()); }
        if config.has_multiple_devices { left.push("device".into()); }
        (dims, left)
    } else {
        let mut left = Vec::new();
        let revisions: HashSet<_> = config.entries.iter().map(|e| field_value(e,"revision")).collect();
        if revisions.len() > 1 { left.push("revision".into()); }
        if config.has_multiple_categories { left.push("category".into()); }
        if config.has_multiple_devices { left.push("device".into()); }
        left.retain(|f| !columns.contains(f));
        (columns.to_vec(), left)
    };
    let mut combos: Vec<Vec<String>> = vec![Vec::new()];
    for field in &dims {
        combos = combos.iter().flat_map(|combo| field_values(config, &config.entries, field)
            .into_iter().map(move |v| { let mut c = combo.clone(); c.push(v); c })).collect();
    }
    let _ = &mut left;
    StatusLayout { default: columns.is_empty(), left, dims, combos }
}
pub fn status_rows(config: &Config, layout: &StatusLayout) -> Vec<Vec<Entry>> {
    let keys: Vec<&str> = ROW_FIELDS.iter().copied().filter(|f| !layout.dims.iter().any(|d| d == f)).collect();
    let mut groups: BTreeMap<Vec<String>, Vec<Entry>> = BTreeMap::new();
    for e in &config.entries {
        let mut key: Vec<String> = keys.iter().map(|f| field_value(e, f)).collect();
        key.push(e.test.clone());
        groups.entry(key).or_default().push(e.clone());
    }
    groups.into_values().collect()
}
#[derive(Clone, Debug)]
pub struct Column { pub name: String, pub width: usize, pub right: bool, pub key: Option<Vec<(String,String)>> }
pub fn init_table(config: &Config, layout: Option<&StatusLayout>) -> Vec<Column> {
    let owned;
    let layout = match layout { Some(l) => l, None => { owned = resolve_status_layout(config, &[]); &owned } };
    let mut cols: Vec<Column> = layout.left.iter().map(|f| Column{
        name: status_field_name(f).into(), width: 10, right: false, key: None }).collect();
    cols.push(Column{ name: "Test".into(), width: 40, right: false, key: None });
    if !layout.dims.is_empty() {
        for combo in &layout.combos {
            cols.push(Column{ name: combo.join(" / "), width: 20, right: true,
                key: Some(layout.dims.iter().cloned().zip(combo.iter().cloned()).collect()) });
        }
    } else {
        cols.push(Column{ name: "Result".into(), width: 20, right: true, key: None });
    }
    cols
}
pub fn entry_result(entry: &Entry) -> String {
    if (entry.status == "done" || entry.status == "outdated") && !entry.output.is_empty() {
        let mut result = if let Some(t) = entry.output.get("time") { format!("{t:7.4} s") }
            else if let Some(f) = entry.output.get("fps") { format!("{f:8.3} fps") } else { String::new() };
        if entry.status == "outdated" { result.push_str(" (outdated)"); }
        result
    } else if entry.status == "failed" { format!("failed: {}", entry.error_msg) }
    else { entry.status.clone() }
}
pub fn print_row(columns: &[Column], entries: &[Entry]) -> Vec<String> {
    columns.iter().map(|col| match &col.key {
        None => match col.name.as_str() {
            "Revision" => entries[0].revision.clone(),
            "Category" => entries[0].category.clone(),
            "Device" => normalize_device_id(&entries[0].device_id),
            "Test" => entries[0].test.clone(),
            _ => entry_result(&entries[0]),
        },
        Some(key) => entries.iter().find(|e| key.iter().all(|(f,v)| &field_value(e,f) == v))
            .map(entry_result).unwrap_or_default(),
    }).collect()
}
pub fn print_entry(columns: &[Column], entry: &Entry) -> Vec<String> {
    let mut lines = vec![print_row(columns, std::slice::from_ref(entry)).join(" | ")];
    if entry.status == "failed" && !entry.exception_msg.is_empty() { lines.push(entry.exception_msg.clone()); }
    lines
}
pub fn fnmatch(name: &str, pattern: &str) -> bool {
    fn inner(n: &[u8], p: &[u8]) -> bool {
        if p.is_empty() { return n.is_empty(); }
        match p[0] { b'*' => (0..=n.len()).any(|i| inner(&n[i..], &p[1..])),
                     b'?' => !n.is_empty() && inner(&n[1..], &p[1..]),
                     c => !n.is_empty() && n[0] == c && inner(&n[1..], &p[1..]) }
    }
    inner(name.as_bytes(), pattern.as_bytes())
}
pub fn match_entry(entry: &Entry, test_filter: &str) -> bool {
    fnmatch(&entry.test, test_filter) || fnmatch(&entry.category, test_filter)
        || entry.test.contains(test_filter) || entry.category.contains(test_filter)
}
/// Run one entry via injected runner; returns (updated, failed).
pub fn run_entry<F: FnMut(&Entry) -> Result<BTreeMap<String,f64>, String>>(
    entry: &mut Entry, update_only: bool, mut runner: F) -> (bool, bool) {
    if update_only && entry.status != "queued" && entry.status != "outdated" { return (false, false); }
    match runner(entry) {
        Ok(output) => { entry.output = output; entry.status = "done".into(); (true, false) }
        Err(msg) => { entry.status = "failed".into(); entry.error_msg = msg; (true, true) }
    }
}
pub const COMMANDS: &[&str] = &["init","list","status","reset","build","run","bisect","graph"];
pub fn parse_command(argv: &[String]) -> Result<(String, Vec<String>), String> {
    match argv.first() {
        Some(cmd) if COMMANDS.contains(&cmd.as_str()) => Ok((cmd.clone(), argv[1..].to_vec())),
        Some(cmd) => Err(format!("Unknown command: {cmd} (valid: {})", COMMANDS.join(", "))),
        None => Err(format!("Usage: benchmark <{}>", COMMANDS.join("|"))),
    }
}
pub fn cmd_status(config: &Config, columns_arg: &str) -> Result<Vec<Vec<String>>, String> {
    let columns = parse_status_columns(columns_arg)?;
    let layout = resolve_status_layout(config, &columns);
    let table = init_table(config, Some(&layout));
    Ok(status_rows(config, &layout).iter().map(|row| print_row(&table, row)).collect())
}
pub fn cmd_list(config: &Config, filter: &str) -> Vec<String> {
    config.entries.iter().filter(|e| match_entry(e, filter))
        .map(|e| format!("{}/{}", e.category, e.test)).collect()
}
pub fn cmd_reset(config: &mut Config, filter: &str) -> usize {
    let mut n = 0;
    for e in &mut config.entries { if match_entry(e, filter) { e.status = "queued".into(); e.output.clear(); n += 1; } }
    n
}
pub fn main(argv: &[String]) -> i32 { match parse_command(argv) { Ok(_) => 0, Err(e) => { eprintln!("{e}"); 1 } } }
#[cfg(test)]
mod tests {
    use super::*;
    fn cfg() -> Config {
        let mk = |rev: &str, t: f64| Entry{ test:"cube".into(), category:"cycles".into(), revision:rev.into(),
            device_id:"CPU".into(), status:"done".into(), output:[("time".into(),t)].into(), ..Default::default() };
        Config::new("comparison", vec![mk("r1",1.0), mk("r2",0.5)], vec!["r1".into(),"r2".into()])
    }
    #[test] fn columns_validation() {
        assert_eq!(parse_status_columns("revision, device").unwrap(), vec!["revision","device"]);
        assert!(parse_status_columns("bogus").is_err());
        assert!(parse_status_columns("device,device").is_err());
    }
    #[test] fn layout_and_status() {
        let c = cfg();
        let layout = resolve_status_layout(&c, &[]);
        assert_eq!(layout.dims, vec!["revision"]); assert_eq!(layout.combos.len(), 2);
        let rows = cmd_status(&c, "").unwrap();
        assert_eq!(rows.len(), 1);
        assert!(rows[0].iter().any(|v| v.contains("1.0000 s")));
        assert!(rows[0].iter().any(|v| v.contains("0.5000 s")));
    }
    #[test] fn entry_result_formats() {
        let mut e = Entry{ status:"failed".into(), error_msg:"boom".into(), ..Default::default() };
        assert_eq!(entry_result(&e), "failed: boom");
        e.status = "queued".into(); assert_eq!(entry_result(&e), "queued");
    }
    #[test] fn match_and_reset() {
        let mut c = cfg();
        assert_eq!(cmd_list(&c, "cub*").len(), 2);
        assert_eq!(cmd_reset(&mut c, "cycles"), 2);
        assert!(c.entries.iter().all(|e| e.status == "queued"));
    }
    #[test] fn base_dir() { assert_eq!(get_tests_base_dir(Path::new("/src/blender")), PathBuf::from("/src/benchmark")); }
}
