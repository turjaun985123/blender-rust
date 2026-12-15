//! Rust equivalent of Blender `filelist_sort.cc`: ordering of file-list
//! entries by name/date/size/extension/asset-catalog, directories first.

pub const ORIGINAL_PATH: &str =
    "source/blender/editors/space_file/filelist/filelist_sort.cc";
pub const ORIGINAL_LINES: u32 = 354;
pub const STATUS: &str = "written-partial: natural-sort collation approximated; comparator logic over stand-ins";

use std::cmp::Ordering;

/// Sort modes (DNA eFileSortType, verified values).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i16)]
pub enum FileSortType {
    Default = 0,
    Alpha = 1,
    Extension = 2,
    Time = 3,
    Size = 4,
    AssetCatalog = 5,
}

// Entry type flags (DNA eFileSel_File_Types subset used by sorting).
pub const FILE_TYPE_BLENDER: u32 = 1 << 2;
pub const FILE_TYPE_BLENDER_BACKUP: u32 = 1 << 3;
pub const FILE_TYPE_DIR: u32 = 1 << 30;
pub const FILE_TYPE_BLENDERLIB: u32 = 1 << 31;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct InternEntry {
    pub name: String,
    pub relpath: String,
    pub typeflag: u32,
    pub blentype: i32,
    pub size: u64,
    pub mtime: i64,
    pub is_local_id: bool,
    pub catalog_path: Option<String>,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct FileSortData {
    pub inverted: bool,
}

fn apply_inverted(ord: Ordering, data: FileSortData) -> Ordering {
    if data.inverted { ord.reverse() } else { ord }
}

/// Case-insensitive natural ordering: digit runs compare numerically.
pub fn natural_cmp(a: &str, b: &str) -> Ordering {
    let (a, b) = (a.to_lowercase(), b.to_lowercase());
    let (mut ai, mut bi) = (a.chars().peekable(), b.chars().peekable());
    loop {
        match (ai.peek(), bi.peek()) {
            (None, None) => return Ordering::Equal,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(&ca), Some(&cb)) => {
                if ca.is_ascii_digit() && cb.is_ascii_digit() {
                    let na: String = std::iter::from_fn(|| ai.next_if(|c| c.is_ascii_digit())).collect();
                    let nb: String = std::iter::from_fn(|| bi.next_if(|c| c.is_ascii_digit())).collect();
                    let ord = na.trim_start_matches('0').len()
                        .cmp(&nb.trim_start_matches('0').len())
                        .then_with(|| na.trim_start_matches('0').cmp(nb.trim_start_matches('0')));
                    if ord != Ordering::Equal {
                        return ord;
                    }
                } else {
                    if ca != cb {
                        return ca.cmp(&cb);
                    }
                    ai.next();
                    bi.next();
                }
            }
        }
    }
}

/// Final tiebreaker: name, then ID type, then local IDs first.
pub fn compare_tiebreaker(e1: &InternEntry, e2: &InternEntry) -> Ordering {
    natural_cmp(&e1.name, &e2.name)
        .then_with(|| match (e1.is_local_id, e2.is_local_id) {
            (true, true) => e1.blentype.cmp(&e2.blentype),
            (true, false) => Ordering::Less,
            (false, true) => Ordering::Greater,
            (false, false) => Ordering::Equal,
        })
}

/// Directory grouping, never inverted: real dirs, then .blend libraries,
/// then library categories, then files; `.`/`..` always first.
pub fn compare_direntry_generic(e1: &InternEntry, e2: &InternEntry) -> Ordering {
    let rank = |e: &InternEntry| -> u8 {
        if e.relpath == "." {
            0
        } else if e.relpath == ".." {
            1
        } else if e.typeflag & FILE_TYPE_DIR != 0 {
            if e.typeflag & FILE_TYPE_BLENDERLIB != 0 {
                4
            } else if e.typeflag & (FILE_TYPE_BLENDER | FILE_TYPE_BLENDER_BACKUP) != 0 {
                3
            } else {
                2
            }
        } else {
            5
        }
    };
    rank(e1).cmp(&rank(e2))
}

fn extension(name: &str) -> &str {
    name.rsplit_once('.').map_or("", |(_, ext)| ext)
}

pub fn compare_name(e1: &InternEntry, e2: &InternEntry, data: FileSortData) -> Ordering {
    compare_direntry_generic(e1, e2)
        .then_with(|| apply_inverted(compare_tiebreaker(e1, e2), data))
}

pub fn compare_date(e1: &InternEntry, e2: &InternEntry, data: FileSortData) -> Ordering {
    // Newest first before inversion.
    compare_direntry_generic(e1, e2).then_with(|| {
        apply_inverted(
            e2.mtime.cmp(&e1.mtime).then_with(|| compare_tiebreaker(e1, e2)),
            data,
        )
    })
}

pub fn compare_size(e1: &InternEntry, e2: &InternEntry, data: FileSortData) -> Ordering {
    // Largest first before inversion.
    compare_direntry_generic(e1, e2).then_with(|| {
        apply_inverted(
            e2.size.cmp(&e1.size).then_with(|| compare_tiebreaker(e1, e2)),
            data,
        )
    })
}

pub fn compare_extension(e1: &InternEntry, e2: &InternEntry, data: FileSortData) -> Ordering {
    compare_direntry_generic(e1, e2).then_with(|| {
        apply_inverted(
            natural_cmp(extension(&e1.name), extension(&e2.name))
                .then_with(|| compare_tiebreaker(e1, e2)),
            data,
        )
    })
}

pub fn compare_asset_catalog(e1: &InternEntry, e2: &InternEntry, data: FileSortData) -> Ordering {
    compare_direntry_generic(e1, e2).then_with(|| {
        apply_inverted(
            e1.catalog_path
                .as_deref()
                .unwrap_or("")
                .cmp(e2.catalog_path.as_deref().unwrap_or(""))
                .then_with(|| compare_tiebreaker(e1, e2)),
            data,
        )
    })
}

#[derive(Clone, Debug, Default)]
pub struct FileList {
    pub entries: Vec<InternEntry>,
    pub sort: FileSortType,
    pub invert_sort: bool,
}

impl Default for FileSortType {
    fn default() -> Self {
        Self::Alpha
    }
}

pub fn filelist_setsorting(filelist: &mut FileList, sort: FileSortType, invert_sort: bool) {
    filelist.sort = sort;
    filelist.invert_sort = invert_sort;
}

pub fn filelist_sort(filelist: &mut FileList) {
    let data = FileSortData { inverted: filelist.invert_sort };
    let cmp: fn(&InternEntry, &InternEntry, FileSortData) -> Ordering = match filelist.sort {
        FileSortType::Time => compare_date,
        FileSortType::Size => compare_size,
        FileSortType::Extension => compare_extension,
        FileSortType::AssetCatalog => compare_asset_catalog,
        FileSortType::Default | FileSortType::Alpha => compare_name,
    };
    filelist.entries.sort_by(|a, b| cmp(a, b, data));
}

#[cfg(test)]
mod tests {
    use super::*;
    fn entry(name: &str, typeflag: u32) -> InternEntry {
        InternEntry { name: name.into(), relpath: name.into(), typeflag, ..Default::default() }
    }
    #[test]
    fn dirs_first_natural_names() {
        let mut fl = FileList {
            entries: vec![
                entry("file10.txt", 0),
                entry("zdir", FILE_TYPE_DIR),
                entry("file2.txt", 0),
                entry("..", FILE_TYPE_DIR),
            ],
            ..Default::default()
        };
        filelist_sort(&mut fl);
        let names: Vec<_> = fl.entries.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(names, ["..", "zdir", "file2.txt", "file10.txt"]);
    }
    #[test]
    fn size_and_invert() {
        let mut a = entry("a", 0);
        a.size = 10;
        let mut b = entry("b", 0);
        b.size = 99;
        let mut fl = FileList { entries: vec![a, b], ..Default::default() };
        filelist_setsorting(&mut fl, FileSortType::Size, false);
        filelist_sort(&mut fl);
        assert_eq!(fl.entries[0].name, "b");
        filelist_setsorting(&mut fl, FileSortType::Size, true);
        filelist_sort(&mut fl);
        assert_eq!(fl.entries[0].name, "a");
    }
    #[test]
    fn catalog_then_name() {
        let mut a = entry("zebra", 0);
        a.catalog_path = Some("Animals".into());
        let mut b = entry("apple", 0);
        b.catalog_path = Some("Food".into());
        assert_eq!(
            compare_asset_catalog(&a, &b, FileSortData::default()),
            Ordering::Less
        );
    }
}
