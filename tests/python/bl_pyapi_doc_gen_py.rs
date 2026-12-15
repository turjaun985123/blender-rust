//! Rust port of upstream Blender test `tests/python/bl_pyapi_doc_gen.py` (stand-in model).
//! Upstream commit: 7d892b4e. Names/assertions preserved; no upstream code copied.
pub const ORIGINAL_PATH: &str = "tests/python/bl_pyapi_doc_gen.py";
pub const ORIGINAL_LINES: u32 = 155;
pub const STATUS: &str = "written-partial: live sphinx_doc_gen/sphinx_stub_gen subprocesses omitted; generation pipeline modelled over a virtual FS";
use std::collections::HashSet;
pub const SPHINX_DOC_GEN_DIR: &str = "doc/python_api";
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Global {
    /// `--output`: write here and do not remove afterwards.
    pub user_output_dir: Option<String>,
    /// `--skip-stubs`: skip the stub sub-test.
    pub skip_stubs: bool,
}
impl Global {
    pub fn parse_args(argv: &[&str]) -> (Self, Vec<String>) {
        let mut global = Global::default();
        let mut rest = Vec::new();
        let mut i = 0;
        while i < argv.len() {
            match argv[i] {
                "--output" if i + 1 < argv.len() => { global.user_output_dir = Some(argv[i + 1].to_string()); i += 2; }
                "--skip-stubs" => { global.skip_stubs = true; i += 1; }
                other => { rest.push(other.to_string()); i += 1; }
            }
        }
        (global, rest)
    }
}
#[derive(Default, Debug)]
pub struct VirtualFs { pub dirs: HashSet<String>, pub files: HashSet<String> }
impl VirtualFs {
    pub fn mkdirs(&mut self, dir: &str) { self.dirs.insert(dir.to_string()); }
    pub fn write(&mut self, path: &str) {
        if let Some((dir, _)) = path.rsplit_once('/') { self.dirs.insert(dir.to_string()); }
        self.files.insert(path.to_string());
    }
    pub fn isdir(&self, dir: &str) -> bool { self.dirs.contains(dir) }
    pub fn glob_ext(&self, dir: &str, ext: &str, recursive: bool) -> Vec<String> {
        let prefix = format!("{dir}/");
        self.files.iter().filter(|f| {
            f.starts_with(&prefix) && f.ends_with(ext)
                && (recursive || !f[prefix.len()..].contains('/'))
        }).cloned().collect()
    }
    pub fn remove_tree(&mut self, dir: &str) {
        let prefix = format!("{dir}/");
        self.files.retain(|f| !f.starts_with(&prefix));
        self.dirs.retain(|d| d != dir && !d.starts_with(&prefix));
    }
}
/// `output_dir_context`: temporary (removed on exit) unless user-specified.
pub struct OutputDirContext { pub path: String, pub persistent: bool }
impl OutputDirContext {
    pub fn enter(global: &Global, fs: &mut VirtualFs) -> Self {
        match &global.user_output_dir {
            Some(dir) => { fs.mkdirs(dir); Self { path: dir.clone(), persistent: true } }
            None => { let dir = "/tmp/doc-gen-test".to_string(); fs.mkdirs(&dir);
                      Self { path: dir, persistent: false } }
        }
    }
    pub fn exit(self, fs: &mut VirtualFs) { if !self.persistent { fs.remove_tree(&self.path); } }
}
/// Stand-in generators: doc-gen emits RST per API module; stub-gen emits a
/// `.pyi` per RST (strict-docs), failing on an empty input tree.
pub fn sphinx_doc_gen_main(fs: &mut VirtualFs, output_dir: &str, modules: &[&str]) -> i32 {
    if modules.is_empty() { return 1; }
    for module in modules {
        fs.write(&format!("{output_dir}/sphinx-in/{module}.rst"));
    }
    0
}
pub fn sphinx_stub_gen(fs: &mut VirtualFs, rst_dir: &str, stubs_dir: &str) -> i32 {
    let rst_files = fs.glob_ext(rst_dir, ".rst", false);
    if rst_files.is_empty() { return 1; }
    for rst in rst_files {
        let stem = rst.rsplit('/').next().unwrap().trim_end_matches(".rst");
        fs.write(&format!("{stubs_dir}/{stem}.pyi"));
    }
    0
}
#[derive(Debug, PartialEq)]
pub enum Outcome { Passed, SkippedStubs, DocGenFailed }
/// `DocGenTest.test_doc_gen_and_stubs` flow, including early return and skip.
pub fn test_doc_gen_and_stubs(global: &Global, fs: &mut VirtualFs, modules: &[&str]) -> Outcome {
    let ctx = OutputDirContext::enter(global, fs);
    let output_dir = ctx.path.clone();
    let rst_dir = format!("{output_dir}/sphinx-in");
    let stubs_dir = format!("{output_dir}/stubs");
    let rc = sphinx_doc_gen_main(fs, &output_dir, modules);
    let doc_gen_ok = rc == 0 && fs.isdir(&rst_dir) && !fs.glob_ext(&rst_dir, ".rst", false).is_empty();
    let outcome = if !doc_gen_ok {
        Outcome::DocGenFailed
    } else if global.skip_stubs {
        Outcome::SkippedStubs
    } else {
        let rc = sphinx_stub_gen(fs, &rst_dir, &stubs_dir);
        assert_eq!(rc, 0, "sphinx_stub_gen.py failed (returncode={rc})");
        assert!(fs.isdir(&stubs_dir), "missing directory: {stubs_dir}");
        assert!(!fs.glob_ext(&stubs_dir, ".pyi", true).is_empty(), "no .pyi files generated in {stubs_dir}");
        Outcome::Passed
    };
    ctx.exit(fs);
    outcome
}
pub fn main() {}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn test_doc_gen_and_stubs() {
        let mut fs = VirtualFs::default();
        let global = Global::default();
        assert_eq!(test_doc_gen_and_stubs(&global, &mut fs, &["bpy", "bpy.types", "mathutils"]), Outcome::Passed);
        assert!(!fs.isdir("/tmp/doc-gen-test"), "temporary output removed");
    }
    #[test] fn test_doc_gen_user_output_dir_persists() {
        let mut fs = VirtualFs::default();
        let (global, _) = Global::parse_args(&["--output", "/out/docs"]);
        assert_eq!(test_doc_gen_and_stubs(&global, &mut fs, &["bpy"]), Outcome::Passed);
        assert!(fs.isdir("/out/docs/sphinx-in"));
        assert!(!fs.glob_ext("/out/docs/stubs", ".pyi", true).is_empty());
    }
    #[test] fn test_doc_gen_skip_stubs() {
        let mut fs = VirtualFs::default();
        let (global, rest) = Global::parse_args(&["--skip-stubs", "--verbose"]);
        assert!(global.skip_stubs);
        assert_eq!(rest, vec!["--verbose".to_string()]);
        assert_eq!(test_doc_gen_and_stubs(&global, &mut fs, &["bpy"]), Outcome::SkippedStubs);
    }
    #[test] fn test_doc_gen_failure_short_circuits() {
        let mut fs = VirtualFs::default();
        assert_eq!(test_doc_gen_and_stubs(&Global::default(), &mut fs, &[]), Outcome::DocGenFailed);
    }
}
