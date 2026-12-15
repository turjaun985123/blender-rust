//! Rust equivalent of upstream Blender file
//! `source/blender/asset_system/AS_asset_catalog_path.hh` (plus the behavior
//! of its `intern/asset_catalog_path.cc` implementation, so this file is
//! self-contained and not module-wired to sibling conversions).
//!
//! Location of an asset catalog in the catalog tree, denoted by
//! slash-separated path components. Each component may not contain slashes
//! or colons (colons are the delimiter of the catalog definition file
//! format). All paths are absolute, so there is no leading slash. Paths are
//! stored as byte sequences assumed to be UTF-8; here they are `String`s.

use std::collections::hash_map::DefaultHasher;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::ops::Div;

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/asset_system/AS_asset_catalog_path.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 131;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Slash-separated catalog path, e.g. `Characters/Ellie/Poses/Hand`.
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AssetCatalogPath {
    path: String,
}

impl AssetCatalogPath {
    /// Component separator.
    pub const SEPARATOR: char = '/';

    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_string(path: String) -> Self {
        Self { path }
    }

    pub fn from_str_ref(path: &str) -> Self {
        Self {
            path: path.to_string(),
        }
    }

    /// Creates a path and ensures it is cleaned up (see [`Self::cleanup`]).
    pub fn from_user_input(path: &str) -> Self {
        Self::from_str_ref(path).cleanup()
    }

    /// Hash of the underlying path string (upstream uses `std::hash`).
    pub fn hash(&self) -> u64 {
        let mut hasher = DefaultHasher::new();
        self.path.hash(&mut hasher);
        hasher.finish()
    }

    /// Length of the path in bytes.
    pub fn length(&self) -> u64 {
        self.path.len() as u64
    }

    pub fn as_str(&self) -> &str {
        &self.path
    }

    /// The last path component, used as label in the tree view. For an empty
    /// path this is the empty string.
    pub fn name(&self) -> &str {
        match self.path.rfind(Self::SEPARATOR) {
            None => &self.path,
            Some(index) => &self.path[index + 1..],
        }
    }

    /// True when the path is empty (negation of upstream `operator bool`).
    pub fn is_empty(&self) -> bool {
        self.path.is_empty()
    }

    /// Concatenate two paths; joining with an empty path yields the other.
    pub fn join(&self, path_to_append: &AssetCatalogPath) -> AssetCatalogPath {
        if self.is_empty() {
            return path_to_append.clone();
        }
        if path_to_append.is_empty() {
            return self.clone();
        }
        AssetCatalogPath::from_string(format!(
            "{}{}{}",
            self.path,
            Self::SEPARATOR,
            path_to_append.path
        ))
    }

    /// Clean up the path: every component is stripped of leading/trailing
    /// whitespace, empty components (double/leading/trailing slashes) are
    /// removed, and invalid characters are replaced (colon becomes `-`).
    /// Backslashes also count as component separators here, which helps
    /// clean up backslash-separated paths.
    pub fn cleanup(&self) -> AssetCatalogPath {
        let mut clean = String::new();
        let mut first_component_seen = false;
        self.iterate_components(|component_name, _is_last| {
            let clean_component = Self::cleanup_component(component_name);
            if clean_component.is_empty() {
                return;
            }
            if first_component_seen {
                clean.push(Self::SEPARATOR);
            }
            first_component_seen = true;
            clean.push_str(&clean_component);
        });
        AssetCatalogPath::from_string(clean)
    }

    /// Strip leading/trailing whitespace and replace disallowed characters.
    fn cleanup_component(component_name: &str) -> String {
        component_name.trim().replace(':', "-")
    }

    /// True only if `other_path` is a parent of this path, or equal to it
    /// (a weak subset relation). The empty path contains all paths.
    /// Non-cleaned-up paths (leading/trailing slash) are not supported.
    pub fn is_contained_in(&self, other_path: &AssetCatalogPath) -> bool {
        if other_path.is_empty() {
            return true;
        }
        if self.path == other_path.path {
            return true;
        }
        // A child must be at least a separator and one more character longer.
        if self.length() < other_path.length() + 2 {
            return false;
        }
        self.path.starts_with(&other_path.path)
            && self.path.as_bytes()[other_path.path.len()] == Self::SEPARATOR as u8
    }

    /// The parent path, or an empty path if there is no parent.
    pub fn parent(&self) -> AssetCatalogPath {
        if self.is_empty() {
            return AssetCatalogPath::new();
        }
        match self.path.rfind(Self::SEPARATOR) {
            None => AssetCatalogPath::new(),
            Some(index) => AssetCatalogPath::from_str_ref(&self.path[..index]),
        }
    }

    /// Change the initial part of the path from `from_path` to `to_path`.
    /// If this path does not start with `from_path`, returns an empty path.
    /// Example: `some/path/to/catalog`.rebase(`some/path`, `new/base`)
    /// gives `new/base/to/catalog`.
    pub fn rebase(
        &self,
        from_path: &AssetCatalogPath,
        to_path: &AssetCatalogPath,
    ) -> AssetCatalogPath {
        if from_path.is_empty() {
            if to_path.is_empty() {
                return AssetCatalogPath::new();
            }
            return to_path.join(self);
        }
        if !self.is_contained_in(from_path) {
            return AssetCatalogPath::new();
        }
        if self == from_path {
            return to_path.clone();
        }
        // Skip `from_path` plus its trailing separator.
        let suffix = &self.path[from_path.path.len() + 1..];
        to_path.join(&AssetCatalogPath::from_str_ref(suffix))
    }

    /// Call `callback` for each path component, left to right, with a flag
    /// telling whether it is the last component. Both `/` and `\` separate
    /// components; a trailing separator produces no final empty component,
    /// while leading/double separators produce empty components.
    pub fn iterate_components<F: FnMut(&str, bool)>(&self, mut callback: F) {
        let bytes = self.path.as_bytes();
        let mut start = 0usize;
        while start < bytes.len() {
            let mut end = start;
            while end < bytes.len() && bytes[end] != b'/' && bytes[end] != b'\\' {
                end += 1;
            }
            let is_last = end == bytes.len();
            callback(&self.path[start..end], is_last);
            if is_last {
                break;
            }
            start = end + 1;
        }
    }

    /// All components as owned strings, in left-to-right order.
    pub fn components(&self) -> Vec<String> {
        let mut result = Vec::new();
        self.iterate_components(|component, _is_last| result.push(component.to_string()));
        result
    }
}

impl From<&str> for AssetCatalogPath {
    fn from(path: &str) -> Self {
        Self::from_str_ref(path)
    }
}

impl From<String> for AssetCatalogPath {
    fn from(path: String) -> Self {
        Self::from_string(path)
    }
}

impl Div for &AssetCatalogPath {
    type Output = AssetCatalogPath;

    fn div(self, rhs: &AssetCatalogPath) -> AssetCatalogPath {
        self.join(rhs)
    }
}

impl fmt::Display for AssetCatalogPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(path: &str) -> AssetCatalogPath {
        AssetCatalogPath::from_str_ref(path)
    }

    #[test]
    fn name_and_parent() {
        assert_eq!(p("Characters/Ellie/Poses").name(), "Poses");
        assert_eq!(p("Characters").name(), "Characters");
        assert_eq!(p("").name(), "");
        assert_eq!(p("a/b/c").parent(), p("a/b"));
        assert_eq!(p("a").parent(), p(""));
        assert_eq!(p("").parent(), p(""));
    }

    #[test]
    fn join_with_empty() {
        assert_eq!(p("").join(&p("path")), p("path"));
        assert_eq!(p("path").join(&p("")), p("path"));
        assert_eq!(&p("a") / &p("b/c"), p("a/b/c"));
    }

    #[test]
    fn cleanup_strips_and_replaces() {
        assert_eq!(p("  a : b // c:d / ").cleanup(), p("a - b/c-d"));
        assert_eq!(p("/a//b/").cleanup(), p("a/b"));
        assert_eq!(p("a\\b\\c").cleanup(), p("a/b/c"));
        assert_eq!(AssetCatalogPath::from_user_input(" x:y "), p("x-y"));
        assert_eq!(p("").cleanup(), p(""));
        assert_eq!(p("///").cleanup(), p(""));
    }

    #[test]
    fn containment_is_weak_subset() {
        assert!(p("some/path/there").is_contained_in(&p("some/path")));
        assert!(p("some/path").is_contained_in(&p("some/path")));
        assert!(p("anything").is_contained_in(&p("")));
        assert!(!p("path/there").is_contained_in(&p("some/path/there")));
        assert!(!p("some/pathology").is_contained_in(&p("some/path")));
        assert!(!p("some").is_contained_in(&p("some/path")));
    }

    #[test]
    fn rebase_cases() {
        assert_eq!(
            p("some/path/to/some/catalog").rebase(&p("some/path"), &p("new/base")),
            p("new/base/to/some/catalog")
        );
        assert_eq!(p("some/path").rebase(&p("some/path"), &p("new")), p("new"));
        assert_eq!(p("other").rebase(&p("some"), &p("new")), p(""));
        assert_eq!(p("a/b").rebase(&p(""), &p("root")), p("root/a/b"));
        assert_eq!(p("a/b").rebase(&p(""), &p("")), p(""));
        assert_eq!(p("a/b").rebase(&p("a"), &p("")), p("b"));
    }

    #[test]
    fn iterate_components_flags() {
        let mut seen: Vec<(String, bool)> = Vec::new();
        p("a/b/c").iterate_components(|c, last| seen.push((c.to_string(), last)));
        assert_eq!(
            seen,
            vec![
                ("a".to_string(), false),
                ("b".to_string(), false),
                ("c".to_string(), true)
            ]
        );
        assert_eq!(p("a/b/").components(), vec!["a", "b"]);
        assert_eq!(p("/a").components(), vec!["", "a"]);
        assert!(p("").components().is_empty());
    }

    #[test]
    fn ordering_length_and_display() {
        assert!(p("a/b") < p("a/c"));
        assert_eq!(p("a/b").length(), 3);
        assert_eq!(format!("{}", p("a/b")), "a/b");
        assert_eq!(p("a/b").hash(), p("a/b").hash());
        assert!(p("").is_empty());
    }
}
