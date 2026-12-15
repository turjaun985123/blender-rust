//! Rust conversion of upstream Blender tool `tools/utils_ide/qtcreator/externaltools/qtc_doxy_file.py`.
//!
//! Tool logic is implemented as pure functions where possible;
//! subprocess, filesystem, network, GUI and Blender-runtime effects are
//! recorded as action values for a caller to perform, and any such
//! omission is named in [`STATUS`].

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "tools/utils_ide/qtcreator/externaltools/qtc_doxy_file.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 47;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: filesystem walk, temp-file write, doxygen subprocess and browser opening recorded as actions, not executed";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    /// Walk parents of `from` until a `.git` entry exists.
    FindGitRoot { from: String },
    Chdir(String),
    /// Copy the Doxyfile to a temp file and append `INPUT=<sourcefile>`.
    WriteTempDoxyfile { doxyfile: String, appended_input: String },
    RunDoxygen { doxyfile_tmp: String },
    OpenBrowser(String),
}

/// Lexical parent-directory chain, mirroring the original loop that
/// stops when the path stops changing (filesystem root).
pub fn parent_chain(path: &str) -> Vec<String> {
    let mut chain = vec![path.to_string()];
    let mut cur = path.to_string();
    loop {
        let parent = match cur.rfind('/') {
            Some(0) => "/".to_string(),
            Some(i) => cur[..i].to_string(),
            None => String::new(),
        };
        if parent == cur { break; }
        chain.push(parent.clone());
        cur = parent;
        if cur.is_empty() || cur == "/" { break; }
    }
    chain
}

pub fn appended_input(sourcefile: &str) -> String { format!("\n\nINPUT={sourcefile}\n") }

/// Plan for `[--browse] <Doxyfile> <sourcefile>` given the found git root.
pub fn plan(args: &[String], git_root: &str, doxyfile_tmp: &str) -> Vec<Action> {
    let (doxyfile, sourcefile) = (&args[args.len() - 2], &args[args.len() - 1]);
    let doxy_full = format!("{git_root}/{doxyfile}");
    let doxy_dir = doxy_full.rsplit_once('/').map(|(d, _)| d.to_string()).unwrap_or_default();
    let mut actions = vec![
        Action::FindGitRoot { from: sourcefile.clone() },
        Action::Chdir(doxy_dir),
        Action::WriteTempDoxyfile { doxyfile: doxy_full, appended_input: appended_input(sourcefile) },
        Action::RunDoxygen { doxyfile_tmp: doxyfile_tmp.to_string() },
    ];
    if args.iter().any(|a| a == "--browse") {
        actions.push(Action::OpenBrowser("html/files.html".to_string()));
    }
    actions
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn chain() {
        assert_eq!(parent_chain("/a/b/c"), vec!["/a/b/c", "/a/b", "/a", "/"]);
        assert_eq!(appended_input("/x.c"), "\n\nINPUT=/x.c\n");
    }
}
