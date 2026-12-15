//! Rust port of upstream Blender file `intern/cycles/test/util_path_test.cpp` (Cycles test).
//! Self-contained: the code under test is a local stand-in, cases mirror upstream.
pub const ORIGINAL_PATH: &str = "intern/cycles/test/util_path_test.cpp";
pub const ORIGINAL_LINES: u32 = 389;
pub const STATUS: &str = "written";

//! Path helpers (util/path.cpp), both separator conventions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Platform { Unix, Windows }
impl Platform {
    fn dir_sep(&self) -> char { match self { Platform::Unix => '/', Platform::Windows => '\\' } }
    fn is_sep(&self, c: char) -> bool {
        match self {
            Platform::Unix => c == '/',
            Platform::Windows => c == '\\' || c == '/',
        }
    }
    fn find_last_slash(&self, path: &str) -> Option<usize> {
        path.char_indices().rev().find(|(_, c)| self.is_sep(*c)).map(|(i, _)| i)
    }
}
pub fn path_filename_on(platform: Platform, path: &str) -> String {
    if let Some(index) = platform.find_last_slash(path) {
        if platform == Platform::Unix && index == 0 && path.len() == 1 {
            return path.to_string();
        }
        if index == path.len() - 1 {
            if platform == Platform::Windows && index == 2 {
                return platform.dir_sep().to_string();
            }
            return ".".to_string();
        }
        return path[index + 1..].to_string();
    }
    path.to_string()
}
pub fn path_dirname_on(platform: Platform, path: &str) -> String {
    if let Some(index) = platform.find_last_slash(path) {
        if platform == Platform::Unix && index == 0 && path.len() > 1 {
            return platform.dir_sep().to_string();
        }
        return path[..index].to_string();
    }
    String::new()
}
pub fn path_join_on(platform: Platform, dir: &str, file: &str) -> String {
    if dir.is_empty() { return file.to_string(); }
    if file.is_empty() { return dir.to_string(); }
    let mut result = dir.to_string();
    let need_sep = match platform {
        Platform::Unix => !dir.ends_with('/') && !file.starts_with('/'),
        Platform::Windows => {
            !dir.ends_with('\\') && !dir.ends_with('/')
                && !file.starts_with('\\') && !file.starts_with('/')
        }
    };
    if need_sep { result.push(platform.dir_sep()); }
    result += file;
    result
}
pub fn path_escape(path: &str) -> String { path.replace(' ', "\\ ") }
pub fn path_is_relative_on(platform: Platform, path: &str) -> bool {
    // std::filesystem is_relative semantics per platform.
    match platform {
        Platform::Unix => !path.starts_with('/'),
        Platform::Windows => {
            let b = path.as_bytes();
            !(b.len() >= 3 && b[1] == b':' && (b[2] == b'\\' || b[2] == b'/'))
                && !path.starts_with("\\\\")
        }
    }
}
pub const CURRENT: Platform = if cfg!(windows) { Platform::Windows } else { Platform::Unix };
pub fn path_filename(p: &str) -> String { path_filename_on(CURRENT, p) }
pub fn path_dirname(p: &str) -> String { path_dirname_on(CURRENT, p) }
pub fn path_join(d: &str, f: &str) -> String { path_join_on(CURRENT, d, f) }
pub fn path_is_relative(p: &str) -> bool { path_is_relative_on(CURRENT, p) }
#[cfg(test)]
mod tests {
    use super::*;
    use Platform::{Unix, Windows};
    #[test] fn filename() {
        assert_eq!(path_filename_on(Unix, "/tmp/foo.txt"), "foo.txt");
        assert_eq!(path_filename_on(Unix, "/"), "/");
        assert_eq!(path_filename_on(Unix, "/tmp/foo.txt/"), ".");
        assert_eq!(path_filename_on(Unix, "/tmp\\foo.txt"), "tmp\\foo.txt");
        assert_eq!(path_filename_on(Unix, "foo.txt"), "foo.txt");
        assert_eq!(path_filename_on(Unix, ""), "");
        assert_eq!(path_filename_on(Windows, "C:\\tmp\\foo.txt"), "foo.txt");
        assert_eq!(path_filename_on(Windows, "C:\\"), "\\");
        assert_eq!(path_filename_on(Windows, "C:\\tmp\\foo.txt\\"), ".");
        assert_eq!(path_filename_on(Windows, "C:\\tmp/foo.txt"), "foo.txt");
    }
    #[test] fn dirname() {
        assert_eq!(path_dirname_on(Unix, "/tmp/foo.txt"), "/tmp");
        assert_eq!(path_dirname_on(Unix, "/"), "");
        assert_eq!(path_dirname_on(Unix, "/tmp/foo.txt/"), "/tmp/foo.txt");
        assert_eq!(path_dirname_on(Unix, "/tmp\\foo.txt"), "/");
        assert_eq!(path_dirname_on(Unix, "foo.txt"), "");
        assert_eq!(path_dirname_on(Unix, ""), "");
        assert_eq!(path_dirname_on(Windows, "C:\\tmp\\foo.txt"), "C:\\tmp");
        assert_eq!(path_dirname_on(Windows, "C:\\"), "C:");
        assert_eq!(path_dirname_on(Windows, "C:\\tmp\\foo.txt\\"), "C:\\tmp\\foo.txt");
        assert_eq!(path_dirname_on(Windows, "C:\\tmp/foo.txt"), "C:\\tmp");
    }
    #[test] fn join() {
        for platform in [Unix, Windows] {
            assert_eq!(path_join_on(platform, "", ""), "");
            assert_eq!(path_join_on(platform, "", "foo.txt"), "foo.txt");
            assert_eq!(path_join_on(platform, "foo", ""), "foo");
        }
        assert_eq!(path_join_on(Unix, "foo", "bar"), "foo/bar");
        assert_eq!(path_join_on(Unix, "foo/", "bar"), "foo/bar");
        assert_eq!(path_join_on(Unix, "foo", "/bar"), "foo/bar");
        assert_eq!(path_join_on(Unix, "foo/", "/bar"), "foo//bar");
        assert_eq!(path_join_on(Unix, "foo\\", "bar"), "foo\\/bar");
        assert_eq!(path_join_on(Unix, "foo", "\\bar"), "foo/\\bar");
        assert_eq!(path_join_on(Unix, "", "/foo.txt"), "/foo.txt");
        assert_eq!(path_join_on(Unix, "", "\\foo.txt"), "\\foo.txt");
        assert_eq!(path_join_on(Unix, "foo/", ""), "foo/");
        assert_eq!(path_join_on(Unix, "foo\\", ""), "foo\\");
        assert_eq!(path_join_on(Windows, "foo", "bar"), "foo\\bar");
        assert_eq!(path_join_on(Windows, "foo\\", "bar"), "foo\\bar");
        assert_eq!(path_join_on(Windows, "foo", "\\bar"), "foo\\bar");
        assert_eq!(path_join_on(Windows, "foo\\", "\\bar"), "foo\\\\bar");
        assert_eq!(path_join_on(Windows, "foo/", "bar"), "foo/bar");
        assert_eq!(path_join_on(Windows, "foo", "/bar"), "foo/bar");
        assert_eq!(path_join_on(Windows, "foo/", "/bar"), "foo//bar");
        assert_eq!(path_join_on(Windows, "", "\\foo.txt"), "\\foo.txt");
        assert_eq!(path_join_on(Windows, "", "/foo.txt"), "/foo.txt");
        assert_eq!(path_join_on(Windows, "foo\\", ""), "foo\\");
        assert_eq!(path_join_on(Windows, "foo/", ""), "foo/");
    }
    #[test] fn escape() {
        assert_eq!(path_escape("/tmp/foo/bar"), "/tmp/foo/bar");
        assert_eq!(path_escape("/tmp/foo bar"), "/tmp/foo\\ bar");
        assert_eq!(path_escape("/tmp/foo/bar "), "/tmp/foo/bar\\ ");
        assert_eq!(path_escape("/tmp/foo  bar"), "/tmp/foo\\ \\ bar");
        assert_eq!(path_escape("/tmp/foo/bar  "), "/tmp/foo/bar\\ \\ ");
    }
    #[test] fn is_relative() {
        assert!(path_is_relative_on(Unix, "foo.txt"));
        assert!(!path_is_relative_on(Unix, "/tmp/foo.txt"));
        assert!(path_is_relative_on(Unix, "tmp/foo.txt"));
        assert!(path_is_relative_on(Unix, "C:\\tmp\\foo.txt"));
        assert!(path_is_relative_on(Unix, "tmp\\foo.txt"));
        assert!(!path_is_relative_on(Windows, "C:\\tmp\\foo.txt"));
        assert!(path_is_relative_on(Windows, "tmp\\foo.txt"));
        // Upstream expects /tmp/foo.txt relative on Windows (no drive).
        assert!(path_is_relative_on(Windows, "/tmp/foo.txt"));
        assert!(path_is_relative_on(Windows, "tmp/foo.txt"));
    }
}
