//! Rust mirror of upstream `bpath_test.cc` (commit 7d892b4e): the
//! `BPathTest` fixture exercising relative rebase, relative/absolute
//! conversion and path-list backup/restore over a `Text` and a `MovieClip`
//! data-block.
//!
//! Self-contained: the small path model below reproduces the `//`
//! blend-relative semantics the upstream tests assert (the full traversal
//! implementation lives in `bpath_cc.rs`).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/bpath_test.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 160;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Absolute root prefix (`ABSOLUTE_ROOT`); `C:\` on Windows upstream.
pub const ABSOLUTE_ROOT: &str = "/";
pub const RELATIVE_ROOT: &str = "//";
pub const BASE_DIR: &str = "/blendfiles/";
pub const REBASE_DIR: &str = "/blendfiles/rebase/";
pub const BLENDFILE_PATH: &str = "/blendfiles/bpath.blend";

pub const TEXT_PATH_ITEM: &str = "texts/text.txt";
pub const TEXT_PATH_ABSOLUTE: &str = "/texts/text.txt";
pub const TEXT_PATH_RELATIVE: &str = "//texts/text.txt";
pub const TEXT_PATH_RELATIVE_MADE_ABSOLUTE: &str = "/blendfiles/texts/text.txt";

pub const MOVIECLIP_PATH_ITEM: &str = "movieclips/movieclip.avi";
pub const MOVIECLIP_PATH_ABSOLUTE: &str = "/movieclips/movieclip.avi";
pub const MOVIECLIP_PATH_ABSOLUTE_MADE_RELATIVE: &str = "//../movieclips/movieclip.avi";
pub const MOVIECLIP_PATH_RELATIVE: &str = "//movieclips/movieclip.avi";
pub const MOVIECLIP_PATH_RELATIVE_MADE_ABSOLUTE: &str = "/blendfiles/movieclips/movieclip.avi";

/// `PathStore` handle: backed-up paths in traversal order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PathStore {
    pub filepaths: Vec<String>,
}

impl PathStore {
    pub fn count(&self) -> usize {
        self.filepaths.len()
    }
}

/// Minimal `Main` with the two data-blocks of the upstream fixture.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BPathTestMain {
    pub filepath: String,
    pub text_filepath: String,
    pub movieclip_filepath: String,
}

impl BPathTestMain {
    fn paths_mut(&mut self) -> [&mut String; 2] {
        [&mut self.text_filepath, &mut self.movieclip_filepath]
    }
}

/// `BPathTest` fixture (`SetUp`/`TearDown`).
pub struct BPathTest {
    pub bmain: BPathTestMain,
}

impl Default for BPathTest {
    fn default() -> Self {
        Self::set_up()
    }
}

impl BPathTest {
    pub fn set_up() -> Self {
        Self {
            bmain: BPathTestMain {
                filepath: BLENDFILE_PATH.to_owned(),
                text_filepath: String::new(),
                movieclip_filepath: String::new(),
            },
        }
    }
}

fn is_rel(path: &str) -> bool {
    path.starts_with(RELATIVE_ROOT)
}

fn base_directory(base: &str) -> &str {
    base.trim_end_matches('/')
}

/// `BLI_path_abs` for `//` paths against a base directory.
fn path_abs(path: &str, base: &str) -> String {
    if is_rel(path) {
        format!("{}/{}", base_directory(base), &path[2..])
    } else {
        path.to_owned()
    }
}

/// `BLI_path_rel`: absolute path to `//`-relative against a base directory.
fn path_rel(path: &str, base: &str) -> String {
    if is_rel(path) || !path.starts_with('/') {
        return path.to_owned();
    }
    let base_parts: Vec<&str> = base_directory(base)
        .split('/')
        .filter(|p| !p.is_empty())
        .collect();
    let path_parts: Vec<&str> = path.split('/').filter(|p| !p.is_empty()).collect();
    let mut common = 0;
    while common < base_parts.len()
        && common < path_parts.len()
        && base_parts[common] == path_parts[common]
    {
        common += 1;
    }
    let mut relative = String::from(RELATIVE_ROOT);
    for _ in common..base_parts.len() {
        relative.push_str("../");
    }
    relative.push_str(&path_parts[common..].join("/"));
    relative
}

/// `BKE_bpath_relative_rebase` over the fixture's paths.
pub fn bpath_relative_rebase(main: &mut BPathTestMain, basedir_src: &str, basedir_dst: &str) {
    for path in main.paths_mut() {
        if is_rel(path) {
            let absolute = path_abs(path, basedir_src);
            *path = path_rel(&absolute, basedir_dst);
        }
    }
}

/// `BKE_bpath_relative_convert`.
pub fn bpath_relative_convert(main: &mut BPathTestMain, basedir: &str) {
    for path in main.paths_mut() {
        if !path.is_empty() && !is_rel(path) {
            *path = path_rel(path, basedir);
        }
    }
}

/// `BKE_bpath_absolute_convert`.
pub fn bpath_absolute_convert(main: &mut BPathTestMain, basedir: &str) {
    for path in main.paths_mut() {
        if is_rel(path) {
            *path = path_abs(path, basedir);
        }
    }
}

/// `BKE_bpath_list_backup`.
pub fn bpath_list_backup(main: &BPathTestMain) -> PathStore {
    PathStore {
        filepaths: vec![
            main.text_filepath.clone(),
            main.movieclip_filepath.clone(),
        ],
    }
}

/// `BKE_bpath_list_restore`: consumes the backup.
pub fn bpath_list_restore(main: &mut BPathTestMain, store: &mut PathStore) {
    let stored = std::mem::take(&mut store.filepaths);
    for (path, saved) in main.paths_mut().into_iter().zip(stored) {
        *path = saved;
    }
}

/// `BKE_bpath_list_free`.
pub fn bpath_list_free(store: PathStore) {
    debug_assert_eq!(store.count(), 0);
    drop(store);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rebase_on_relative() {
        let mut test = BPathTest::set_up();
        test.bmain.text_filepath = TEXT_PATH_RELATIVE.to_owned();
        test.bmain.movieclip_filepath = MOVIECLIP_PATH_RELATIVE.to_owned();
        bpath_relative_rebase(&mut test.bmain, BASE_DIR, REBASE_DIR);
        assert_eq!(test.bmain.text_filepath, "//../texts/text.txt");
        assert_eq!(
            test.bmain.movieclip_filepath,
            "//../movieclips/movieclip.avi"
        );
    }

    #[test]
    fn rebase_on_absolute() {
        let mut test = BPathTest::set_up();
        test.bmain.text_filepath = TEXT_PATH_ABSOLUTE.to_owned();
        test.bmain.movieclip_filepath = MOVIECLIP_PATH_ABSOLUTE.to_owned();
        bpath_relative_rebase(&mut test.bmain, BASE_DIR, REBASE_DIR);
        assert_eq!(test.bmain.text_filepath, TEXT_PATH_ABSOLUTE);
        assert_eq!(test.bmain.movieclip_filepath, MOVIECLIP_PATH_ABSOLUTE);
    }

    #[test]
    fn convert_to_relative() {
        let mut test = BPathTest::set_up();
        test.bmain.text_filepath = TEXT_PATH_RELATIVE.to_owned();
        test.bmain.movieclip_filepath = MOVIECLIP_PATH_ABSOLUTE.to_owned();
        bpath_relative_convert(&mut test.bmain, BASE_DIR);
        assert_eq!(test.bmain.text_filepath, TEXT_PATH_RELATIVE);
        assert_eq!(
            test.bmain.movieclip_filepath,
            MOVIECLIP_PATH_ABSOLUTE_MADE_RELATIVE
        );
    }

    #[test]
    fn convert_to_absolute() {
        let mut test = BPathTest::set_up();
        test.bmain.text_filepath = TEXT_PATH_RELATIVE.to_owned();
        test.bmain.movieclip_filepath = MOVIECLIP_PATH_ABSOLUTE.to_owned();
        bpath_absolute_convert(&mut test.bmain, BASE_DIR);
        assert_eq!(
            test.bmain.text_filepath,
            TEXT_PATH_RELATIVE_MADE_ABSOLUTE
        );
        assert_eq!(test.bmain.movieclip_filepath, MOVIECLIP_PATH_ABSOLUTE);
    }

    #[test]
    fn list_backup_restore() {
        let mut test = BPathTest::set_up();
        test.bmain.text_filepath = TEXT_PATH_RELATIVE.to_owned();
        test.bmain.movieclip_filepath = MOVIECLIP_PATH_ABSOLUTE.to_owned();
        let mut store = bpath_list_backup(&test.bmain);
        assert_eq!(store.count(), 2);

        test.bmain.text_filepath = TEXT_PATH_ABSOLUTE.to_owned();
        test.bmain.movieclip_filepath = MOVIECLIP_PATH_RELATIVE.to_owned();

        bpath_list_restore(&mut test.bmain, &mut store);
        assert_eq!(test.bmain.text_filepath, TEXT_PATH_RELATIVE);
        assert_eq!(test.bmain.movieclip_filepath, MOVIECLIP_PATH_ABSOLUTE);
        assert_eq!(store.count(), 0);
        bpath_list_free(store);
    }
}
