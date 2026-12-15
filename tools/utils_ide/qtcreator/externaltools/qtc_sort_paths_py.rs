//! Rust conversion of upstream Blender tool `tools/utils_ide/qtcreator/externaltools/qtc_sort_paths.py`.
//!
//! Tool logic is implemented as pure functions where possible;
//! subprocess, filesystem, network, GUI and Blender-runtime effects are
//! recorded as action values for a caller to perform, and any such
//! omission is named in [`STATUS`].

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "tools/utils_ide/qtcreator/externaltools/qtc_sort_paths.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 42;

/// Conversion status of this file.
pub const STATUS: &str = "written";

use std::cmp::Ordering;

/// Sort key for a path line: `..` count when positive, otherwise
/// slash count minus 10000, so parent-relative paths sort last.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PathCmp { pub path: String, pub level: i64 }

impl PathCmp {
    pub fn new(path: &str) -> Self {
        let path = path.trim().to_string();
        let dots = path.matches("..").count() as i64;
        let level = if dots == 0 { path.matches('/').count() as i64 - 10000 } else { dots };
        Self { path, level }
    }
}
impl PartialOrd for PathCmp {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> { Some(self.cmp(other)) }
}
impl Ord for PathCmp {
    fn cmp(&self, other: &Self) -> Ordering {
        self.level.cmp(&other.level).then_with(|| self.path.cmp(&other.path))
    }
}

pub fn transform(txt: &str) -> String {
    let mut data: Vec<&str> = txt.split('\n').collect();
    data.sort_by_key(|a| PathCmp::new(a));
    data.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn sorts() {
        assert_eq!(transform("b/c\na\n../x"), "a\nb/c\n../x");
        assert_eq!(PathCmp::new("../../x").level, 2);
    }
}
