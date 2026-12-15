//! Rust port of `extern/gtest/src/gtest-filepath.cc`.
//! Third-party: GoogleTest, Copyright Google Inc., BSD-3-Clause.
//! `FilePath`: path manipulation used for XML/JSON output files and
//! test-data lookup. String logic follows the original (both `/` and,
//! on Windows, `\` are separators; trailing separators are significant
//! for directories).
pub const ORIGINAL_PATH: &str = "extern/gtest/src/gtest-filepath.cc";
pub const ORIGINAL_LINES: u32 = 414;
pub const STATUS: &str = "written";

use std::path::Path;

pub const PATH_SEPARATOR: char = if cfg!(windows) { '\\' } else { '/' };

pub fn is_path_separator(c: char) -> bool {
    c == '/' || (cfg!(windows) && c == '\\')
}

/// Length of the root prefix: `/` on POSIX, `C:\` / `\\server\share\`
/// style roots on Windows (`CalculateRootLength`).
pub fn calculate_root_length(path: &str) -> usize {
    let bytes = path.as_bytes();
    if cfg!(windows) {
        // UNC: \\server\share\
        if bytes.len() >= 2 && is_path_separator(bytes[0] as char)
            && is_path_separator(bytes[1] as char)
        {
            let mut seen = 0;
            for (i, &b) in bytes.iter().enumerate().skip(2) {
                if is_path_separator(b as char) {
                    seen += 1;
                    if seen == 2 { return i + 1; }
                }
            }
            return bytes.len();
        }
        // Drive: C:\ or C:
        if bytes.len() >= 2 && bytes[1] == b':' {
            return if bytes.len() >= 3 && is_path_separator(bytes[2] as char) {
                3
            } else {
                2
            };
        }
    }
    if bytes.first().is_some_and(|&b| is_path_separator(b as char)) { 1 } else { 0 }
}

fn find_last_path_separator(path: &str) -> Option<usize> {
    path.char_indices().rev()
        .find(|(_, c)| is_path_separator(*c))
        .map(|(i, _)| i)
}

/// A file or directory path (`internal::FilePath`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct FilePath {
    path: String,
}

impl FilePath {
    pub fn new(path: impl Into<String>) -> Self { Self { path: path.into() } }
    pub fn as_str(&self) -> &str { &self.path }
    pub fn is_empty(&self) -> bool { self.path.is_empty() }
    pub fn len(&self) -> usize { self.path.len() }

    pub fn is_absolute_path(&self) -> bool {
        calculate_root_length(&self.path) > 0
            && !(cfg!(windows)
                && self.path.len() == 2
                && self.path.as_bytes()[1] == b':')
    }
    pub fn is_root_directory(&self) -> bool {
        !self.path.is_empty()
            && calculate_root_length(&self.path) == self.path.len()
    }
    /// Directory paths end with a separator (original convention).
    pub fn is_directory(&self) -> bool {
        self.path.chars().last().is_some_and(is_path_separator)
    }

    /// Strip the extension: `foo/bar.cc` -> `foo/bar`; a leading dot in
    /// the final component is not an extension (`RemoveExtension`).
    pub fn remove_extension(&self) -> FilePath {
        let name_start = find_last_path_separator(&self.path).map_or(0, |i| i + 1);
        match self.path[name_start..].rfind('.') {
            Some(0) | None => self.clone(),
            Some(dot) => FilePath::new(&self.path[..name_start + dot]),
        }
    }
    pub fn extension(&self) -> &str {
        let name_start = find_last_path_separator(&self.path).map_or(0, |i| i + 1);
        match self.path[name_start..].rfind('.') {
            Some(0) | None => "",
            Some(dot) => &self.path[name_start + dot + 1..],
        }
    }
    /// Final component (`RemoveDirectoryName`).
    pub fn remove_directory_name(&self) -> FilePath {
        let trimmed = self.remove_trailing_path_separator();
        match find_last_path_separator(&trimmed.path) {
            Some(i) => FilePath::new(&trimmed.path[i + 1..]),
            None => trimmed,
        }
    }
    /// Everything up to and including the last separator
    /// (`RemoveFileName`); empty if there is no directory part.
    pub fn remove_file_name(&self) -> FilePath {
        match find_last_path_separator(&self.path) {
            Some(i) => FilePath::new(&self.path[..=i]),
            None => FilePath::default(),
        }
    }
    pub fn remove_trailing_path_separator(&self) -> FilePath {
        let root = calculate_root_length(&self.path);
        let mut end = self.path.len();
        while end > root && is_path_separator(self.path.as_bytes()[end - 1] as char) {
            end -= 1;
        }
        FilePath::new(&self.path[..end])
    }
    /// Join a directory and a file name with exactly one separator
    /// (`ConcatPaths` / `MakeFileName`).
    pub fn concat_paths(&self, other: &FilePath) -> FilePath {
        if other.is_absolute_path() || self.is_empty() {
            return other.clone();
        }
        if self.is_directory() {
            FilePath::new(format!("{}{}", self.path, other.path))
        } else {
            FilePath::new(format!("{}{}{}", self.path, PATH_SEPARATOR, other.path))
        }
    }
    pub fn make_file_name(&self, base: &str, extension: &str) -> FilePath {
        let name = if extension.is_empty() {
            base.to_owned()
        } else {
            format!("{base}.{extension}")
        };
        self.concat_paths(&FilePath::new(name))
    }
    /// Normalise separators to the platform separator (`Normalize`).
    pub fn normalize(&self) -> FilePath {
        if cfg!(windows) {
            FilePath::new(self.path.replace('/', "\\"))
        } else {
            self.clone()
        }
    }

    pub fn file_or_directory_exists(&self) -> bool {
        Path::new(&self.path).exists()
    }
    pub fn directory_exists(&self) -> bool {
        Path::new(&self.path).is_dir()
    }
    /// Create this directory and parents (`CreateDirectoriesRecursively`).
    pub fn create_directories_recursively(&self) -> bool {
        std::fs::create_dir_all(&self.path).is_ok()
    }
    pub fn create_folder(&self) -> bool {
        std::fs::create_dir(&self.path).is_ok() || self.directory_exists()
    }
}

impl std::fmt::Display for FilePath {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.path)
    }
}
impl From<&str> for FilePath {
    fn from(s: &str) -> Self { Self::new(s) }
}

/// Current working directory as a directory path (`GetCurrentDir`).
pub fn get_current_dir() -> FilePath {
    match std::env::current_dir() {
        Ok(dir) => {
            let mut s = dir.to_string_lossy().into_owned();
            if !s.ends_with(PATH_SEPARATOR) { s.push(PATH_SEPARATOR); }
            FilePath::new(s)
        }
        Err(_) => FilePath::new(format!(".{PATH_SEPARATOR}")),
    }
}

/// Unique file name in `directory` based on `base` + counter, avoiding
/// existing files (`GenerateUniqueFileName`).
pub fn generate_unique_file_name(directory: &FilePath, base: &str, extension: &str)
    -> FilePath
{
    let mut candidate = directory.make_file_name(base, extension);
    let mut counter = 1;
    while candidate.file_or_directory_exists() {
        candidate = directory.make_file_name(&format!("{base}_{counter}"), extension);
        counter += 1;
    }
    candidate
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn path_string_logic() {
        let p = FilePath::new("foo/bar.cc");
        assert_eq!(p.remove_extension().as_str(), "foo/bar");
        assert_eq!(p.extension(), "cc");
        assert_eq!(p.remove_directory_name().as_str(), "bar.cc");
        assert_eq!(p.remove_file_name().as_str(), "foo/");
        assert_eq!(FilePath::new(".hidden").remove_extension().as_str(), ".hidden");
        let joined = FilePath::new("foo/").concat_paths(&FilePath::new("bar.txt"));
        assert_eq!(joined.as_str(), "foo/bar.txt");
        assert!(FilePath::new("/").is_root_directory());
        assert!(FilePath::new("/tmp/").is_directory());
        assert_eq!(
            FilePath::new("a/b/").remove_trailing_path_separator().as_str(), "a/b");
    }
}
