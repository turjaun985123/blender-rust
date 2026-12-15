//! Per-commit author overrides: fully replace authors gathered from git commit info for these hashes.
//! Converted from upstream Blender `tools/utils/git_data_sha1_override_authors.py` (GPL-2.0-or-later).

pub const ORIGINAL_PATH: &str = "tools/utils/git_data_sha1_override_authors.py";
pub const ORIGINAL_LINES: u32 = 38;
pub const STATUS: &str = "written";

use std::collections::HashMap;

/// (full git hash bytes, replacement authors).
pub static SHA1_AUTHORS: &[(&[u8], &[&str])] = &[
    (b"ba3d49225c9ff3514fb87ae5d692baefe5edec30", &["Sergey Sharybin <sergey@blender.org>"]),
    (b"4b6a4b5bc25bce10367dffadf7718e373f81f299", &["Antonio Vazquez <blendergit@gmail.com>"]),
    (b"584b96018a575d56e564a239dce0de572bf26c48", &["Lukasz Czyz <lukasz.czyzz@gmail.com>"]),
    (b"a76e69f5f75c06dda6d35113d80b6b65dcc94ea0", &["John Cox <johnedwardcox@yahoo.com>"]),
    (b"bd86e719ab917e455c728837b6de61d480d9b1df", &["Henry Chang <34479+henry-chang@noreply.localhost>"]),
    (b"72b3a3952891e4cb035df26b3a50eb3ddd7163f4", &["Aditya Giri <74224708+adityagiri3600@users.noreply.github.com>"]),
];

/// SHA1 to authors map.
pub fn sha1_authors_map() -> HashMap<&'static [u8], &'static [&'static str]> {
    SHA1_AUTHORS.iter().copied().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn map_matches_table() {
        let map = sha1_authors_map();
        assert_eq!(map.len(), SHA1_AUTHORS.len());
        for (k, v) in SHA1_AUTHORS {
            assert_eq!(map.get(k), Some(v));
        }
    }
}
