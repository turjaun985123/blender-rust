//! fileselect_add documentation: supported operator properties and poll warning.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.types.WindowManager.fileselect_add.0.py";
pub const ORIGINAL_LINES: u32 = 45;
pub const STATUS: &str = "written-partial: bpy window-manager file selector (documented property contract as data/logic)";
/// Properties the file selector fills on the invoking operator.
pub const SUPPORTED_PROPERTIES: &[(&str, &str, &str)] = &[
    ("filepath", "StringProperty(subtype=FILE_PATH)", "absolute path to the file"),
    ("dirpath", "StringProperty(subtype=DIR_PATH)", "absolute path to the directory"),
    ("filename", "StringProperty(subtype=FILE_NAME)", "filename without the leading directory"),
    ("files", "CollectionProperty(type=OperatorFileListElement)", "all selected files"),
    ("filter_glob", "StringProperty(default=*.ext)", "file filter, e.g. *.zip;*.py;*.exe"),
    ("check_existing", "BoolProperty", "warn (red filename field) if the path exists")];
pub const INVOKE_RETURN: &str = "RUNNING_MODAL";
#[derive(Clone, Debug, Default)] pub struct FileSelectResult { pub filepath: String,
    pub dirpath: String, pub filename: String, pub files: Vec<String> }
/// Split a chosen path into dirpath/filename the way the selector reports them.
pub fn split_filepath(filepath: &str) -> FileSelectResult {
    let (dirpath, filename) = match filepath.rfind('/') {
        Some(i) => (filepath[..=i].to_string(), filepath[i + 1..].to_string()),
        None => (String::new(), filepath.to_string()) };
    FileSelectResult { filepath: filepath.into(), dirpath, filename,
        files: vec![filepath.rsplit('/').next().unwrap_or(filepath).to_string()] } }
/// `filter_glob` matching: `;`-separated `*.ext` patterns; empty matches all.
pub fn matches_filter_glob(filename: &str, filter_glob: &str) -> bool {
    if filter_glob.is_empty() { return true; }
    filter_glob.split(';').any(|pat| { let pat = pat.trim();
        pat == "*" || pat.strip_prefix("*.").map(|ext| filename.ends_with(&format!(".{}", ext)))
            .unwrap_or(filename == pat) }) }
/// The documented execute-time guard: when invoked, re-check poll because
/// the user may have changed context while the file browser was open.
pub fn execute_guard(is_invoke: bool, poll_ok: bool) -> Result<(), (&'static str, &'static str)> {
    if is_invoke && !poll_ok { Err(("ERROR", "Invalid context")) } else { Ok(()) } }
#[cfg(test)] mod tests { use super::*;
    #[test] fn contract() { assert_eq!(SUPPORTED_PROPERTIES.len(), 6);
        assert!(matches_filter_glob("a.py", "*.zip;*.py")); assert!(!matches_filter_glob("a.txt", "*.py"));
        assert_eq!(split_filepath("/tmp/x.blend").filename, "x.blend");
        assert!(execute_guard(true, false).is_err()); assert!(execute_guard(false, false).is_ok()); } }
