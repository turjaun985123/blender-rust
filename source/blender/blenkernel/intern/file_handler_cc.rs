//! Rust port of upstream Blender file
//! `source/blender/blenkernel/intern/file_handler.cc`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified).
//! File-handler registry (add/find/remove, drop polling), extension
//! parsing/filtering, default filename, label collapsing, filter glob.
//! The process-global vector is a `OnceLock<Mutex<..>>`; `poll_drop`
//! is supplied at poll time instead of stored with a `bContext`, and
//! label translation is identity (no i18n catalogue in this port).

use std::sync::{Mutex, OnceLock};

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/file_handler.cc";
pub const ORIGINAL_LINES: u32 = 220;
pub const STATUS: &str = "written";

/// One registered file handler (`FileHandlerType`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FileHandlerType {
    pub idname: String,
    pub label: String,
    /// Raw `;`-separated extension string as registered.
    pub file_extensions_str: String,
    /// Extensions parsed out of `file_extensions_str` on registration.
    pub file_extensions: Vec<String>,
    /// Whether a `poll_drop` callback exists; the callback itself is
    /// passed to `file_handlers_poll_file_drop`.
    pub has_poll_drop: bool,
}

impl FileHandlerType {
    pub fn new(idname: &str, label: &str, file_extensions_str: &str) -> Self {
        Self {
            idname: idname.to_string(),
            label: label.to_string(),
            file_extensions_str: file_extensions_str.to_string(),
            file_extensions: Vec::new(),
            has_poll_drop: false,
        }
    }

    /// Indices of `paths` whose extension this handler supports
    /// (case-insensitive). Paths without an extension are skipped.
    pub fn filter_supported_paths(&self, paths: &[String]) -> Vec<i64> {
        let mut indices = Vec::new();
        for (idx, path) in paths.iter().enumerate() {
            let Some(extension) = path_extension(path) else {
                continue;
            };
            if self
                .file_extensions
                .iter()
                .any(|test| extension.eq_ignore_ascii_case(test))
            {
                indices.push(idx as i64);
            }
        }
        indices
    }

    /// Default export filename: blank (empty or all spaces) becomes
    /// "Untitled", the first extension is ensured, unsafe characters
    /// are replaced with `_`.
    pub fn get_default_filename(&self, name: &str) -> String {
        let all_blank = name.is_empty() || name.chars().all(|c| c == ' ');
        let base = if all_blank { "Untitled" } else { name };
        let extension = self.file_extensions.first().map_or("", String::as_str);
        make_safe_filename(&path_extension_ensure(base, extension))
    }

    /// `label`, or `label (ext/ext*)` with collapsible extension
    /// groups shortened to `<common-prefix>*`.
    pub fn label_with_extensions(&self) -> String {
        if self.file_extensions.is_empty() {
            return self.label.clone();
        }
        let all = &self.file_extensions;
        let mut extensions = String::new();
        let mut group_start = 0usize;
        while group_start < all.len() {
            let mut group_size = 1usize;
            while group_start + group_size < all.len()
                && extensions_group_is_collapsible(&all[group_start..group_start + group_size + 1])
            {
                group_size += 1;
            }
            let group = &all[group_start..group_start + group_size];
            if !extensions.is_empty() {
                extensions.push('/');
            }
            if group.len() > 1 {
                extensions.push_str(&extensions_common_prefix(group));
                extensions.push('*');
            } else {
                extensions.push_str(&group[0]);
            }
            group_start += group_size;
        }
        format!("{} ({})", self.label, extensions)
    }

    /// `*.ext;*.ext2` glob, or `None` with no extensions. Extensions
    /// already starting with `.` do not gain another dot.
    pub fn filter_glob_from_extensions(&self) -> Option<String> {
        if self.file_extensions.is_empty() {
            return None;
        }
        let mut glob = String::new();
        for (i, extension) in self.file_extensions.iter().enumerate() {
            if i > 0 {
                glob.push(';');
            }
            glob.push_str(if extension.starts_with('.') { "*" } else { "*." });
            glob.push_str(extension);
        }
        Some(glob)
    }
}

/// Extension of a path including the dot (`.blend`), mirroring
/// `BLI_path_extension`: `None` when the basename has no dot, and a
/// leading dot of a hidden file does not count.
pub fn path_extension(path: &str) -> Option<&str> {
    let basename = path.rsplit(['/', '\\']).next().unwrap_or(path);
    let dot = basename.rfind('.')?;
    if dot == 0 {
        return None;
    }
    let offset = path.len() - basename.len();
    Some(&path[offset + dot..])
}

fn path_extension_ensure(filename: &str, extension: &str) -> String {
    if extension.is_empty() {
        return filename.to_string();
    }
    match path_extension(filename) {
        Some(existing) if existing.eq_ignore_ascii_case(extension) => filename.to_string(),
        Some(existing) => {
            format!("{}{}", &filename[..filename.len() - existing.len()], extension)
        }
        None => format!("{filename}{extension}"),
    }
}

fn make_safe_filename(filename: &str) -> String {
    filename
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, ' ' | '-' | '_' | '.') {
                c
            } else {
                '_'
            }
        })
        .collect()
}

fn extensions_common_prefix(extensions: &[String]) -> String {
    let mut prefix = extensions.first().cloned().unwrap_or_default();
    for extension in extensions.iter().skip(1) {
        let max_len = prefix.len().min(extension.len());
        let mut i = 0;
        while i < max_len && prefix.as_bytes()[i] == extension.as_bytes()[i] {
            i += 1;
        }
        prefix.truncate(i);
    }
    prefix
}

fn extensions_group_is_collapsible(extensions: &[String]) -> bool {
    let prefix = extensions_common_prefix(extensions);
    let prefix_letters = prefix.len() - usize::from(prefix.starts_with('.'));
    prefix_letters >= 3 && extensions.iter().all(|e| e.len() <= prefix.len() + 1)
}

/* ------------------------------------------------------------------ */
/* Registry (upstream process-global vector)                           */

fn file_handlers_vector() -> &'static Mutex<Vec<FileHandlerType>> {
    static HANDLERS: OnceLock<Mutex<Vec<FileHandlerType>>> = OnceLock::new();
    HANDLERS.get_or_init(|| Mutex::new(Vec::new()))
}

/// Snapshot of the registered handlers, in registration order.
pub fn file_handlers() -> Vec<FileHandlerType> {
    file_handlers_vector().lock().unwrap().clone()
}

/// Index of the handler with `idname`, if registered.
pub fn file_handler_find(idname: &str) -> Option<usize> {
    file_handlers_vector()
        .lock()
        .unwrap()
        .iter()
        .position(|handler| handler.idname == idname)
}

/// Register a handler, parsing its `;`-separated extensions; segments
/// of length <= 1 (empty, `"."`, single characters) are dropped.
/// Debug-asserts on duplicate `idname`, like upstream. Returns the
/// registration index.
pub fn file_handler_add(mut file_handler: FileHandlerType) -> usize {
    debug_assert!(file_handler_find(&file_handler.idname).is_none());
    for segment in file_handler.file_extensions_str.split(';') {
        if segment.len() > 1 {
            file_handler.file_extensions.push(segment.to_string());
        }
    }
    let mut handlers = file_handlers_vector().lock().unwrap();
    handlers.push(file_handler);
    handlers.len() - 1
}

/// Remove the handler at `index` (upstream removes by pointer).
pub fn file_handler_remove(index: usize) {
    let mut handlers = file_handlers_vector().lock().unwrap();
    if index < handlers.len() {
        handlers.remove(index);
    }
}

/// Remove by idname; returns whether one was present.
pub fn file_handler_remove_by_idname(idname: &str) -> bool {
    let mut handlers = file_handlers_vector().lock().unwrap();
    match handlers.iter().position(|h| h.idname == idname) {
        Some(pos) => {
            handlers.remove(pos);
            true
        }
        None => false,
    }
}

/// Indices of handlers supporting at least one dropped path extension
/// (case-insensitive, duplicate extensions ignored) whose poll
/// accepts. Handlers without a poll callback never match, as upstream.
pub fn file_handlers_poll_file_drop(
    paths: &[String],
    poll_drop: impl Fn(&FileHandlerType) -> bool,
) -> Vec<usize> {
    let mut path_extensions: Vec<&str> = Vec::new();
    for path in paths {
        if let Some(extension) = path_extension(path) {
            if !path_extensions.contains(&extension) {
                path_extensions.push(extension);
            }
        }
    }
    let handlers = file_handlers_vector().lock().unwrap();
    let mut result = Vec::new();
    for (index, handler) in handlers.iter().enumerate() {
        let supports_any = path_extensions.iter().any(|extension| {
            handler
                .file_extensions
                .iter()
                .any(|test| extension.eq_ignore_ascii_case(test))
        });
        if supports_any && handler.has_poll_drop && poll_drop(handler) {
            result.push(index);
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn handler(label: &str, extensions: &[&str]) -> FileHandlerType {
        let mut h = FileHandlerType::new("test", label, "");
        h.file_extensions = extensions.iter().map(|s| s.to_string()).collect();
        h
    }

    #[test]
    fn label_collapsing() {
        assert_eq!(handler("Wavefront OBJ", &[]).label_with_extensions(), "Wavefront OBJ");
        assert_eq!(
            handler("Wavefront OBJ", &[".obj"]).label_with_extensions(),
            "Wavefront OBJ (.obj)"
        );
        assert_eq!(
            handler("Universal Scene Description", &[".usd", ".usda", ".usdc"])
                .label_with_extensions(),
            "Universal Scene Description (.usd*)"
        );
        assert_eq!(
            handler("Multiple Groups", &[".foo", ".fooz", ".bar"]).label_with_extensions(),
            "Multiple Groups (.foo*/.bar)"
        );
    }

    #[test]
    fn glob_and_filter() {
        let h = handler("Blend", &[".blend", "txt"]);
        assert_eq!(h.filter_glob_from_extensions().unwrap(), "*.blend;*.txt");
        assert_eq!(handler("None", &[]).filter_glob_from_extensions(), None);
        let paths = vec!["a.BLEND".to_string(), "b.png".to_string(), "noext".to_string()];
        assert_eq!(h.filter_supported_paths(&paths), vec![0]);
    }

    #[test]
    fn default_filename() {
        let h = handler("Blend", &[".blend"]);
        assert_eq!(h.get_default_filename(""), "Untitled.blend");
        assert_eq!(h.get_default_filename("   "), "Untitled.blend");
        assert_eq!(h.get_default_filename("my file"), "my file.blend");
        assert_eq!(h.get_default_filename("old.txt"), "old.blend");
    }
}
