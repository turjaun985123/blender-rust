//! Rust conversion of upstream Blender tool `tools/utils_ide/qtcreator/externaltools/qtc_select_surround.py`.
//!
//! Tool logic is implemented as pure functions where possible;
//! subprocess, filesystem, network, GUI and Blender-runtime effects are
//! recorded as action values for a caller to perform, and any such
//! omission is named in [`STATUS`].

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "tools/utils_ide/qtcreator/externaltools/qtc_select_surround.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 13;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Wrap the selection in parentheses, exactly as the stdin/stdout filter did.
pub fn surround(txt: &str) -> String { format!("({txt})") }

/// The recorded stdin-to-stdout effect.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action { ReadStdin, WriteStdout(String) }

pub fn plan(txt: &str) -> Vec<Action> {
    vec![Action::ReadStdin, Action::WriteStdout(surround(txt))]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn wraps() { assert_eq!(surround("a+b"), "(a+b)"); assert_eq!(surround(""), "()"); }
}
