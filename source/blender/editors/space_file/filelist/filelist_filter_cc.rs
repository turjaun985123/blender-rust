//! Filtering of file-list entries: hidden/dot rules, type and ID-type
//! filters, glob search text, asset catalog/online visibility, the
//! fuzzy asset search pass, and filter-option change detection.
//! "Filtered" here means *kept*: predicates return true for visible.

pub const ORIGINAL_PATH: &str =
    "source/blender/editors/space_file/filelist/filelist_filter.cc";
pub const ORIGINAL_LINES: u32 = 442;
pub const STATUS: &str =
    "written-partial: fuzzy ranking simplified to word-substring scoring (upstream string-search heuristic not ported)";

pub const FILE_TYPE_BLENDER: u64 = 1 << 2;
pub const FILE_TYPE_BLENDER_BACKUP: u64 = 1 << 3;
pub const FILE_TYPE_FOLDER: u64 = 1 << 11;
pub const FILE_TYPE_ASSET: u64 = 1 << 28;
pub const FILE_TYPE_DIR: u64 = 1 << 30;
pub const FILE_TYPE_BLENDERLIB: u64 = 1 << 31;
pub const FILE_ATTR_HIDDEN: u32 = 1 << 1;

pub const FLF_DO_FILTER: i16 = 1 << 0;
pub const FLF_HIDE_DOT: i16 = 1 << 1;
pub const FLF_HIDE_PARENT: i16 = 1 << 2;
pub const FLF_HIDE_LIB_DIR: i16 = 1 << 3;
pub const FLF_ASSETS_ONLY: i16 = 1 << 4;
pub const FLF_ASSETS_HIDE_ONLINE: i16 = 1 << 5;
pub const FLF_ASSETS_HIDE_OFFLINE: i16 = 1 << 6;
pub const FL_NEED_FILTERING: i16 = 1 << 5;
pub const FL_NEED_RESET_GLOB: i16 = 1 << 9;
pub const FILELIST_TAGS_APPLY_FUZZY_SEARCH: i16 = 1 << 1;
pub const FILEDIR_NBR_ENTRIES_UNSET: i32 = -1;
/// All ID-type filter bits set (stand-in value; exact bit layout is
/// owned by the ID-type table).
pub const FILTER_ID_ALL: u64 = u64::MAX;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AssetData {
    pub catalog_id: Option<String>,
    pub tags: Vec<String>,
    pub hidden: bool,
    pub online_only: bool,
    pub experimental_catalog: bool,
    pub catalog_visible: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Entry {
    pub relpath: String,
    pub name: Option<String>,
    pub typeflag: u64,
    pub blentype: i32,
    pub attributes: u32,
    pub asset: Option<AssetData>,
    pub is_main_file: bool,
    /// Filter bit for this entry's ID type (0 for non-library entries).
    pub id_filter_bit: u64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FileListFilter {
    pub filter: u64,
    pub filter_id: u64,
    /// Search text wrapped in implicit `*` wildcards, or empty.
    pub filter_search: String,
    pub flags: i16,
    pub has_asset_catalog_filter: bool,
}

fn is_currpar(name: &str) -> bool { name == "." || name == ".." }

pub fn is_filtered_hidden(filename: &str, filter: &FileListFilter, file: &Entry) -> bool {
    if filename == "." {
        return true;
    }
    if filter.flags & FLF_HIDE_PARENT != 0 && filename == ".." {
        return true;
    }
    if filter.flags & FLF_HIDE_DOT != 0 && file.attributes & FILE_ATTR_HIDDEN != 0 {
        return true;
    }
    if file.typeflag & FILE_TYPE_DIR == 0
        && file.typeflag & FILE_TYPE_BLENDERLIB != 0
        && filter.flags & FLF_ASSETS_ONLY != 0
        && file.typeflag & FILE_TYPE_ASSET == 0
    {
        return true;
    }
    false
}

/// Case-insensitive glob match supporting `*` and `?`.
pub fn fnmatch_casefold(pattern: &str, text: &str) -> bool {
    let p: Vec<char> = pattern.to_lowercase().chars().collect();
    let t: Vec<char> = text.to_lowercase().chars().collect();
    fn go(p: &[char], t: &[char]) -> bool {
        match p.first() {
            None => t.is_empty(),
            Some('*') => (0..=t.len()).any(|i| go(&p[1..], &t[i..])),
            Some('?') => !t.is_empty() && go(&p[1..], &t[1..]),
            Some(c) => t.first() == Some(c) && go(&p[1..], &t[1..]),
        }
    }
    go(&p, &t)
}

pub fn is_filtered_file_relpath(file: &Entry, filter: &FileListFilter) -> bool {
    filter.filter_search.is_empty()
        || fnmatch_casefold(&filter.filter_search, &file.relpath)
}
pub fn is_filtered_file_name(file: &Entry, filter: &FileListFilter) -> bool {
    filter.filter_search.is_empty()
        || file.name.as_deref().map_or(false, |n| {
            fnmatch_casefold(&filter.filter_search, n)
        })
}

pub fn is_filtered_file_type(file: &Entry, filter: &FileListFilter) -> bool {
    if is_filtered_hidden(&file.relpath, filter, file) {
        return false;
    }
    if is_currpar(&file.relpath) {
        return false;
    }
    if filter.filter != 0 && filter.flags & FLF_DO_FILTER != 0 {
        if file.typeflag & FILE_TYPE_DIR != 0 {
            if file.typeflag
                & (FILE_TYPE_BLENDERLIB | FILE_TYPE_BLENDER | FILE_TYPE_BLENDER_BACKUP)
                != 0
            {
                if filter.filter & (FILE_TYPE_BLENDER | FILE_TYPE_BLENDER_BACKUP) == 0 {
                    return false;
                }
            } else if filter.filter & FILE_TYPE_FOLDER == 0 {
                return false;
            }
        } else if file.typeflag & filter.filter == 0 {
            return false;
        }
    }
    true
}

pub fn is_filtered_file(file: &Entry, filter: &FileListFilter) -> bool {
    is_filtered_file_type(file, filter)
        && (is_filtered_file_relpath(file, filter)
            || is_filtered_file_name(file, filter))
}

pub fn is_filtered_id_file_type(
    file: &Entry,
    id_code: i32,
    name: Option<&str>,
    filter: &FileListFilter,
) -> bool {
    if !is_filtered_file_type(file, filter) {
        return false;
    }
    if (filter.filter != 0 || filter.filter_id != 0)
        && filter.flags & FLF_DO_FILTER != 0
        && id_code != 0
    {
        if name.is_none() && filter.flags & FLF_HIDE_LIB_DIR != 0 {
            return false;
        }
        if file.id_filter_bit & filter.filter_id == 0 {
            return false;
        }
    }
    true
}

pub fn prepare_filter_asset_library(
    filter: &FileListFilter,
    has_asset_library: bool,
) -> bool {
    if !filter.has_asset_catalog_filter {
        return false;
    }
    debug_assert!(has_asset_library);
    true // catalog filter data would be refreshed here
}

pub fn is_filtered_asset(file: &Entry, filter: &FileListFilter) -> bool {
    let Some(asset) = &file.asset else { return false };
    if asset.hidden {
        return false;
    }
    if filter.has_asset_catalog_filter && !asset.catalog_visible {
        return false;
    }
    if filter.flags & FLF_ASSETS_HIDE_ONLINE != 0 && asset.online_only {
        return false;
    }
    if filter.flags & FLF_ASSETS_HIDE_OFFLINE != 0 && !asset.online_only {
        return false;
    }
    if asset.experimental_catalog {
        return false;
    }
    true
}

pub fn is_filtered_lib_type(file: &Entry, filter: &FileListFilter) -> bool {
    if file.typeflag & FILE_TYPE_BLENDERLIB != 0 {
        is_filtered_id_file_type(file, file.blentype, file.name.as_deref(), filter)
    } else {
        is_filtered_file_type(file, filter)
    }
}
pub fn is_filtered_lib(file: &Entry, filter: &FileListFilter) -> bool {
    is_filtered_lib_type(file, filter) && is_filtered_file_relpath(file, filter)
}
pub fn is_filtered_main_assets(file: &Entry, filter: &FileListFilter) -> bool {
    is_filtered_id_file_type(file, file.blentype, file.name.as_deref(), filter)
        && is_filtered_asset(file, filter)
}
pub fn is_filtered_asset_library(file: &Entry, filter: &FileListFilter) -> bool {
    if file.is_main_file {
        is_filtered_main_assets(file, filter)
    } else {
        is_filtered_lib_type(file, filter) && is_filtered_asset(file, filter)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FileList {
    pub entries: Vec<Entry>,
    pub entries_num: i32,
    pub entries_filtered_num: i32,
    pub filtered: Vec<usize>,
    pub flags: i16,
    pub tags: i16,
    pub filter_data: FileListFilter,
    pub max_recursion: i16,
    pub is_library_root: bool,
    pub cache_cleared: bool,
    pub glob_reset: bool,
    pub filter_kind: FilterKind,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FilterKind {
    #[default]
    File,
    Lib,
    MainAssets,
    AssetLibrary,
}
impl FileList {
    pub fn tag_needs_filtering(&mut self) { self.flags |= FL_NEED_FILTERING; }
    pub fn needs_filtering(&self) -> bool { self.flags & FL_NEED_FILTERING != 0 }
    fn apply_filter(&self, e: &Entry) -> bool {
        match self.filter_kind {
            FilterKind::File => is_filtered_file(e, &self.filter_data),
            FilterKind::Lib => is_filtered_lib(e, &self.filter_data),
            FilterKind::MainAssets => is_filtered_main_assets(e, &self.filter_data),
            FilterKind::AssetLibrary => {
                is_filtered_asset_library(e, &self.filter_data)
            }
        }
    }
}

/// Score for the fuzzy pass: every query word must appear in the
/// searchable text; earlier/tighter matches rank first.
fn fuzzy_score(searchable: &str, query: &str) -> Option<i32> {
    let hay = searchable.to_lowercase();
    let mut score = 0i32;
    for word in query.to_lowercase().split_whitespace() {
        let pos = hay.find(word)?;
        score += pos as i32;
    }
    Some(score)
}

pub fn filelist_filter_and_sort_assets(list: &mut FileList, kept: Vec<usize>) {
    if list.filter_data.filter_search.is_empty() {
        list.entries_filtered_num = kept.len() as i32;
        list.filtered = kept;
        return;
    }
    // Stored search text is "*query*"; strip the implicit wildcards.
    let raw = &list.filter_data.filter_search;
    let query = raw.strip_prefix('*').unwrap_or(raw);
    let query = query.strip_suffix('*').unwrap_or(query).to_string();
    let mut scored: Vec<(i32, usize)> = kept.into_iter().filter_map(|i| {
        let e = &list.entries[i];
        let mut text = e.name.clone().unwrap_or_default();
        if let Some(asset) = &e.asset {
            for tag in &asset.tags {
                text.push(' ');
                text.push_str(tag);
            }
        }
        fuzzy_score(&text, &query).map(|s| (s, i))
    }).collect();
    scored.sort_by_key(|&(s, i)| (s, i));
    list.filtered = scored.into_iter().map(|(_, i)| i).collect();
    list.entries_filtered_num = list.filtered.len() as i32;
}

pub fn filelist_filter(list: &mut FileList) {
    if list.entries_num == FILEDIR_NBR_ENTRIES_UNSET || list.entries_num == 0 {
        return;
    }
    if !list.needs_filtering() {
        return;
    }
    if list.flags & FL_NEED_RESET_GLOB != 0 {
        list.glob_reset = true;
    }
    list.filter_data.flags &= !FLF_HIDE_LIB_DIR;
    if list.max_recursion != 0 && !list.is_library_root {
        list.filter_data.flags |= FLF_HIDE_LIB_DIR;
    }
    let kept: Vec<usize> = list.entries.iter().enumerate()
        .filter_map(|(i, e)| list.apply_filter(e).then_some(i)).collect();
    if list.tags & FILELIST_TAGS_APPLY_FUZZY_SEARCH != 0 {
        filelist_filter_and_sort_assets(list, kept);
    } else {
        list.entries_filtered_num = kept.len() as i32;
        list.filtered = kept;
    }
    list.cache_cleared = true;
    list.flags &= !FL_NEED_FILTERING;
}

fn set_flag(flags: &mut i16, bit: i16, value: bool, update: &mut bool) {
    if (*flags & bit != 0) != value {
        *flags ^= bit;
        *update = true;
    }
}

/// Update filter options; tags the list for re-filtering on any change.
/// Returns whether anything changed.
#[allow(clippy::too_many_arguments)]
pub fn filelist_setfilter_options(
    list: &mut FileList,
    do_filter: bool,
    hide_dot: bool,
    hide_parent: bool,
    filter: u64,
    filter_id: u64,
    filter_assets_only: bool,
    hide_online: bool,
    hide_offline: bool,
    filter_search: &str,
) -> bool {
    let mut update = false;
    let f = &mut list.filter_data;
    set_flag(&mut f.flags, FLF_DO_FILTER, do_filter, &mut update);
    set_flag(&mut f.flags, FLF_HIDE_DOT, hide_dot, &mut update);
    set_flag(&mut f.flags, FLF_HIDE_PARENT, hide_parent, &mut update);
    set_flag(&mut f.flags, FLF_ASSETS_ONLY, filter_assets_only, &mut update);
    set_flag(&mut f.flags, FLF_ASSETS_HIDE_ONLINE, hide_online, &mut update);
    set_flag(&mut f.flags, FLF_ASSETS_HIDE_OFFLINE, hide_offline, &mut update);
    if f.filter != filter {
        f.filter = filter;
        update = true;
    }
    let new_filter_id = if filter & FILE_TYPE_BLENDERLIB != 0 {
        filter_id
    } else {
        FILTER_ID_ALL
    };
    if f.filter_id != new_filter_id {
        f.filter_id = new_filter_id;
        update = true;
    }
    // Search text is stored padded with '*' at both ends; compare
    // ignoring that padding.
    let stored = f.filter_search.trim_matches('*');
    if stored != filter_search {
        f.filter_search = if filter_search.is_empty() {
            String::new()
        } else {
            format!("*{filter_search}*")
        };
        update = true;
    }
    if update {
        list.tag_needs_filtering();
    }
    update
}

#[cfg(test)]
mod tests {
    use super::*;
    fn entry(relpath: &str, typeflag: u64) -> Entry {
        Entry { relpath: relpath.into(), name: Some(relpath.into()),
                typeflag, ..Default::default() }
    }
    #[test]
    fn hidden_and_currpar() {
        let mut filter = FileListFilter::default();
        assert!(!is_filtered_file(&entry(".", 0), &filter));
        assert!(!is_filtered_file(&entry("..", 0), &filter));
        filter.flags |= FLF_HIDE_DOT;
        let mut hidden = entry(".secret", 0);
        hidden.attributes = FILE_ATTR_HIDDEN;
        assert!(!is_filtered_file(&hidden, &filter));
        assert!(is_filtered_file(&entry("visible.txt", 0), &filter));
    }
    #[test]
    fn type_filter_dirs() {
        let filter = FileListFilter { filter: FILE_TYPE_FOLDER,
            flags: FLF_DO_FILTER, ..Default::default() };
        assert!(is_filtered_file(&entry("dir", FILE_TYPE_DIR), &filter));
        assert!(!is_filtered_file(
            &entry("x.blend", FILE_TYPE_DIR | FILE_TYPE_BLENDER), &filter));
        assert!(!is_filtered_file(&entry("x.png", 1 << 4), &filter));
    }
    #[test]
    fn search_glob_and_options() {
        let mut list = FileList { entries_num: 2,
            entries: vec![entry("Apple.png", 1 << 4), entry("banana.png", 1 << 4)],
            ..Default::default() };
        assert!(filelist_setfilter_options(
            &mut list, false, false, false, 0, 0, false, false, false, "app"));
        assert!(list.needs_filtering());
        filelist_filter(&mut list);
        assert_eq!(list.filtered, vec![0]);
        // Same options again: no change, no re-tag.
        assert!(!filelist_setfilter_options(
            &mut list, false, false, false, 0, 0, false, false, false, "app"));
    }
    #[test]
    fn asset_online_filter() {
        let mut e = entry("asset", FILE_TYPE_ASSET);
        e.asset = Some(AssetData { online_only: true, catalog_visible: true,
                                   ..Default::default() });
        let filter = FileListFilter { flags: FLF_ASSETS_HIDE_ONLINE,
                                      ..Default::default() };
        assert!(!is_filtered_asset(&e, &filter));
        let filter = FileListFilter { flags: FLF_ASSETS_HIDE_OFFLINE,
                                      ..Default::default() };
        assert!(is_filtered_asset(&e, &filter));
    }
}
