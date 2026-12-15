//! Preferences space: region layout, property-search state and tab
//! handling, and adding/removing asset libraries. Panel layout and
//! off-screen search drawing are modeled as data and decisions.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_userpref/space_userpref.cc";
pub const ORIGINAL_LINES: u32 = 609;
pub const STATUS: &str = "written-partial: live panel layout/off-screen search rendering, remote download requests and blend read/write are modeled, not executed";

// DNA values.
pub const SPACE_USERPREF: i32 = 19;
pub const RGN_TYPE_WINDOW: i32 = 0;
pub const RGN_TYPE_HEADER: i32 = 1;
pub const RGN_TYPE_UI: i32 = 4;
pub const RGN_TYPE_EXECUTE: i32 = 10;
pub const RGN_ALIGN_BOTTOM: i32 = 2;
pub const RGN_ALIGN_LEFT: i32 = 3;
pub const RGN_SPLIT_PREV: i32 = 1 << 5;
pub const RGN_FLAG_HIDDEN: i32 = 1 << 0;
pub const RGN_FLAG_DYNAMIC_SIZE: i32 = 1 << 2;
pub const RGN_FLAG_NO_USER_RESIZE: i32 = 1 << 4;
pub const RGN_FLAG_SEARCH_FILTER_ACTIVE: i32 = 1 << 8;
pub const RGN_FLAG_SEARCH_FILTER_UPDATE: i32 = 1 << 9;
pub const RGN_FLAG_INDICATE_OVERFLOW: i32 = 1 << 12;
pub const ASSET_LIBRARY_DISABLED: i32 = 1 << 1;
pub const ASSET_LIBRARY_USE_REMOTE_URL: i32 = 1 << 2;
pub const ASSET_LIBRARY_PROJECT_DEFINED: i32 = 1 << 4;
pub const USER_SECTION_ADDONS: i32 = 6;
pub const USER_SECTION_EXTENSIONS: i32 = 17;
pub const USER_SECTION_DEVELOPER_TOOLS: usize = 18;
pub const ED_KEYMAP_UI: i32 = 1 << 1;
pub const ED_KEYMAP_VIEW2D: i32 = 1 << 4;
pub const ED_KEYMAP_HEADER: i32 = 1 << 8;
pub const ED_KEYMAP_NAVBAR: i32 = 1 << 11;
pub const V2D_SCROLL_RIGHT: i32 = 1 << 1;
pub const V2D_SCROLL_VERTICAL_HIDE: i32 = 1 << 7;
pub const V2D_LOCKZOOM_X: i32 = 1 << 8;
pub const V2D_LOCKZOOM_Y: i32 = 1 << 9;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum AssetLibraryAddType {
    Remote = 0,
    Local = 1,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnumItem {
    pub value: i32,
    pub identifier: &'static str,
    pub icon: &'static str,
    pub name: &'static str,
    pub description: &'static str,
}

/// Shared by preferences and project setup UI; remote first.
pub const CUSTOM_LIBRARY_TYPE_ITEMS: &[EnumItem] = &[
    EnumItem {
        value: AssetLibraryAddType::Remote as i32,
        identifier: "REMOTE",
        icon: "INTERNET",
        name: "Add Remote Asset Library",
        description: "Add an asset library referencing a remote repository with support for listing and updating asset libraries",
    },
    EnumItem {
        value: AssetLibraryAddType::Local as i32,
        identifier: "LOCAL",
        icon: "DISK_DRIVE",
        name: "Add Local Asset Library",
        description: "Add an asset library managed via the file system without referencing an external repository",
    },
];

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Region {
    pub region_type: i32,
    pub alignment: i32,
    pub flag: i32,
    pub size_x: i32,
    pub v2d_scroll: i32,
    pub v2d_keepzoom: i32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpaceUserPrefRuntime {
    pub search_string: String,
    pub tab_search_results: [bool; USER_SECTION_DEVELOPER_TOOLS * 2],
}
impl Default for SpaceUserPrefRuntime {
    fn default() -> Self {
        Self { search_string: String::new(), tab_search_results: [false; USER_SECTION_DEVELOPER_TOOLS * 2] }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpaceUserPref {
    pub space_type: i32,
    pub regions: Vec<Region>,
    pub runtime: SpaceUserPrefRuntime,
}

/// Navigation region widths (UI units, before scaling).
pub const UI_NAVIGATION_REGION_WIDTH: i32 = 160;
pub const UI_NARROW_NAVIGATION_REGION_WIDTH: i32 = 100;

/// Create: header (always bottom), navigation (narrow in small
/// areas), execution and main regions.
pub fn userpref_create(area_winx: i32, ui_scale: f32) -> SpaceUserPref {
    let mut nav = Region {
        region_type: RGN_TYPE_UI,
        alignment: RGN_ALIGN_LEFT,
        ..Default::default()
    };
    nav.flag &= !RGN_FLAG_HIDDEN;
    if area_winx != 0
        && (area_winx as f32) < 3.0 * UI_NAVIGATION_REGION_WIDTH as f32 * ui_scale
    {
        nav.size_x = UI_NARROW_NAVIGATION_REGION_WIDTH;
    }
    SpaceUserPref {
        space_type: SPACE_USERPREF,
        regions: vec![
            Region { region_type: RGN_TYPE_HEADER, alignment: RGN_ALIGN_BOTTOM, ..Default::default() },
            nav,
            Region {
                region_type: RGN_TYPE_EXECUTE,
                alignment: RGN_ALIGN_BOTTOM | RGN_SPLIT_PREV,
                flag: RGN_FLAG_DYNAMIC_SIZE | RGN_FLAG_NO_USER_RESIZE,
                ..Default::default()
            },
            Region { region_type: RGN_TYPE_WINDOW, ..Default::default() },
        ],
        runtime: SpaceUserPrefRuntime::default(),
    }
}

pub fn userpref_free(space: &mut SpaceUserPref) {
    space.runtime = SpaceUserPrefRuntime::default();
}
pub fn userpref_init() {}
/// Duplicate keeps the DNA fields but gets fresh runtime state.
pub fn userpref_duplicate(space: &SpaceUserPref) -> SpaceUserPref {
    SpaceUserPref { runtime: SpaceUserPrefRuntime::default(), ..space.clone() }
}

pub fn userpref_main_region_init(region: &mut Region) -> (&'static str, i32, i32) {
    region.v2d_scroll = V2D_SCROLL_RIGHT | V2D_SCROLL_VERTICAL_HIDE;
    ("Preferences", SPACE_USERPREF, RGN_TYPE_WINDOW)
}
pub fn userpref_navigation_region_init(region: &mut Region) -> (&'static str, i32, i32) {
    region.v2d_scroll = V2D_SCROLL_RIGHT | V2D_SCROLL_VERTICAL_HIDE;
    region.flag |= RGN_FLAG_INDICATE_OVERFLOW;
    ("Preferences_nav", SPACE_USERPREF, RGN_TYPE_UI)
}
pub fn userpref_header_region_init(_region: &mut Region) {}
pub fn userpref_execute_region_init(region: &mut Region) {
    region.v2d_keepzoom |= V2D_LOCKZOOM_X | V2D_LOCKZOOM_Y;
}
/// Execution region only shows when the header is hidden.
pub fn userpref_execute_region_poll(header_visible: bool) -> bool {
    !header_visible
}
pub fn userpref_operatortypes() {}
pub fn userpref_keymap() -> (&'static str, i32, i32) {
    ("Preferences", SPACE_USERPREF, RGN_TYPE_WINDOW)
}
pub fn userpref_main_region_listener() {}
pub fn userpref_header_listener() {}
pub fn userpref_navigation_region_listener() {}
pub fn userpref_execute_region_listener() {}
/// After blend read, runtime state is recreated empty; on write it
/// is nulled out of the stored struct.
pub fn userpref_blend_read_data(space: &mut SpaceUserPref) {
    space.runtime = SpaceUserPrefRuntime::default();
}

// Search-string accessors.
pub fn ed_userpref_search_string_get(space: &SpaceUserPref) -> &str {
    &space.runtime.search_string
}
pub fn ed_userpref_search_string_length(space: &SpaceUserPref) -> usize {
    space.runtime.search_string.len()
}
pub fn ed_userpref_search_string_set(space: &mut SpaceUserPref, value: Option<&str>) {
    space.runtime.search_string = value.unwrap_or("").to_string();
}
pub fn ed_userpref_tab_has_search_result(space: &SpaceUserPref, index: usize) -> bool {
    space.runtime.tab_search_results[index]
}

/// Tab list from the section enum items: spacers (no name) become -1.
pub fn ed_userpref_tabs_list(items: &[(i32, Option<&str>)]) -> Vec<i32> {
    items.iter().map(|(value, name)| if name.is_some() { *value } else { -1 }).collect()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AssetLibrary {
    pub name: String,
    /// Directory for local libraries, URL for remote ones.
    pub path: String,
    pub flag: i32,
    pub has_auth_token: bool,
}

fn strip_trailing_slashes(path: &str) -> &str {
    path.trim_end_matches(['/', '\\'])
}
fn file_part(path: &str) -> &str {
    let trimmed = strip_trailing_slashes(path);
    match trimmed.rfind(['/', '\\']) {
        Some(i) => &trimmed[i + 1..],
        None => trimmed,
    }
}
fn strip_invalid_utf8(s: &str) -> String {
    s.chars().filter(|c| *c != '\u{fffd}').collect()
}

/// Derive a display name from a remote URL: last path component
/// without query/fragment or a trailing `.json`/`.zip`-style suffix
/// is left to the preferences layer; here the host/path tail is used.
pub fn remote_to_name(url: &str) -> String {
    let no_query = url.split(['?', '#']).next().unwrap_or("");
    let tail = file_part(no_query);
    if tail.is_empty() || tail.contains("://") {
        String::new()
    } else {
        tail.to_string()
    }
}

/// Add a library, naming it from the directory/URL when unnamed,
/// keeping user libraries before project-defined ones, and making
/// the new library active. Returns its index; `request_download`
/// in the result flags remote libraries needing a fetch.
pub struct NewLibrary {
    pub index: usize,
    pub request_download: bool,
}

pub fn ed_userpref_asset_library_new(
    libraries: &mut Vec<AssetLibrary>,
    active: &mut i32,
    name: &str,
    dirpath: &str,
    library_type: AssetLibraryAddType,
    is_project_defined: bool,
    has_auth_token: bool,
    ui_index_of: impl Fn(&[AssetLibrary], usize) -> i32,
) -> NewLibrary {
    let mut final_name = name.to_string();
    let (path, mut flag) = match library_type {
        AssetLibraryAddType::Local => {
            let dir = strip_trailing_slashes(dirpath).to_string();
            if final_name.is_empty() && dir != "{project_root}" {
                final_name = strip_invalid_utf8(file_part(&dir));
            }
            if final_name.is_empty() {
                final_name = "Local Asset Library".to_string();
            }
            (dir, 0)
        }
        AssetLibraryAddType::Remote => {
            if final_name.is_empty() {
                final_name = remote_to_name(dirpath);
            }
            if final_name.is_empty() {
                final_name = "Remote Asset Library".to_string();
            }
            (dirpath.to_string(), ASSET_LIBRARY_USE_REMOTE_URL)
        }
    };
    if is_project_defined {
        flag |= ASSET_LIBRARY_PROJECT_DEFINED;
    }
    libraries.push(AssetLibrary { name: final_name, path, flag, has_auth_token });
    let mut index = libraries.len() - 1;
    if !is_project_defined {
        if let Some(first_project) =
            libraries.iter().position(|l| l.flag & ASSET_LIBRARY_PROJECT_DEFINED != 0)
        {
            if first_project < index {
                let lib = libraries.remove(index);
                libraries.insert(first_project, lib);
                index = first_project;
            }
        }
    }
    *active = ui_index_of(libraries, index);
    NewLibrary { index, request_download: flag & ASSET_LIBRARY_USE_REMOTE_URL != 0 }
}

/// Remove a library. A remote library hidden by the experimental
/// flag is kept (pretend-deleted) so hidden data is not destroyed.
/// The active index is clamped into the remaining UI list range.
pub fn ed_userpref_asset_library_remove(
    libraries: &mut Vec<AssetLibrary>,
    index: usize,
    active: &mut i32,
    use_remote_libraries: bool,
    ui_count_after: impl Fn(&[AssetLibrary]) -> i32,
) {
    let is_remote = libraries
        .get(index)
        .map(|l| l.flag & ASSET_LIBRARY_USE_REMOTE_URL != 0)
        .unwrap_or(false);
    if !(is_remote && !use_remote_libraries) && index < libraries.len() {
        libraries.remove(index);
    }
    let count = ui_count_after(libraries);
    *active = (*active).clamp(0, count - 1);
}

/// Lower-cased section identifier used as the panel context.
pub fn property_search_context(section_identifier: &str) -> String {
    section_identifier.to_ascii_lowercase()
}

/// Move to the next tab (wrapping) that has search results.
pub fn userpref_search_move_to_next_tab_with_results(
    runtime: &SpaceUserPrefRuntime,
    tabs: &[i32],
    section_active: &mut i32,
) {
    let current = tabs.iter().position(|t| t == section_active).unwrap_or(0);
    for i in (current + 1)..tabs.len() {
        if runtime.tab_search_results[i] {
            *section_active = tabs[i];
            return;
        }
    }
    for i in 0..current {
        if runtime.tab_search_results[i] {
            *section_active = tabs[i];
            return;
        }
    }
}

/// Tabs actually searched off-screen: skips spacers, the extensions
/// and add-ons tabs, and the current tab (searched in layout).
pub fn tabs_to_search(tabs: &[i32], section_active: i32) -> Vec<usize> {
    tabs.iter()
        .enumerate()
        .filter(|(_, t)| {
            **t != -1
                && **t != USER_SECTION_EXTENSIONS
                && **t != USER_SECTION_ADDONS
                && **t != section_active
        })
        .map(|(i, _)| i)
        .collect()
}

/// Main-region layout decision: panel context from the active
/// section (unknown/future sections fall back to the first), and
/// whether property search runs afterwards.
pub fn userpref_main_region_layout(
    section_items: &[&str],
    section_active_index: i32,
    region_flag: i32,
) -> (String, bool) {
    let i = if section_active_index < 0 { 0 } else { section_active_index as usize };
    let id = section_items.get(i).copied().unwrap_or("");
    (
        property_search_context(id),
        region_flag & RGN_FLAG_SEARCH_FILTER_ACTIVE != 0,
    )
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RegionType {
    pub region_id: i32,
    pub init: &'static str,
    pub layout: Option<&'static str>,
    pub draw: &'static str,
    pub listener: &'static str,
    pub poll: Option<&'static str>,
    pub prefsize_x: Option<i32>,
    pub prefsize_y_header: bool,
    pub keymap_flag: i32,
    pub hide_single_panel_categories: bool,
    pub register_panels: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpaceType {
    pub space_id: i32,
    pub name: &'static str,
    pub create: &'static str,
    pub free: &'static str,
    pub init: &'static str,
    pub duplicate: &'static str,
    pub operatortypes: &'static str,
    pub keymap: &'static str,
    pub blend_read_data: &'static str,
    pub blend_write: &'static str,
    /// Region types in registration order (each added at the head).
    pub region_types: Vec<RegionType>,
}

pub fn ed_spacetype_userpref() -> SpaceType {
    let base = RegionType {
        region_id: 0,
        init: "",
        layout: None,
        draw: "",
        listener: "",
        poll: None,
        prefsize_x: None,
        prefsize_y_header: false,
        keymap_flag: 0,
        hide_single_panel_categories: false,
        register_panels: false,
    };
    SpaceType {
        space_id: SPACE_USERPREF,
        name: "Userpref",
        create: "userpref_create",
        free: "userpref_free",
        init: "userpref_init",
        duplicate: "userpref_duplicate",
        operatortypes: "userpref_operatortypes",
        keymap: "userpref_keymap",
        blend_read_data: "userpref_blend_read_data",
        blend_write: "userpref_space_blend_write",
        region_types: vec![
            RegionType {
                region_id: RGN_TYPE_EXECUTE,
                init: "userpref_execute_region_init",
                layout: Some("ED_region_panels_layout"),
                draw: "ED_region_panels_draw",
                listener: "userpref_execute_region_listener",
                poll: Some("userpref_execute_region_poll"),
                prefsize_y_header: true,
                keymap_flag: ED_KEYMAP_UI,
                ..base.clone()
            },
            RegionType {
                region_id: RGN_TYPE_UI,
                init: "userpref_navigation_region_init",
                draw: "userpref_navigation_region_draw",
                listener: "userpref_navigation_region_listener",
                prefsize_x: Some(UI_NAVIGATION_REGION_WIDTH),
                keymap_flag: ED_KEYMAP_UI | ED_KEYMAP_NAVBAR,
                hide_single_panel_categories: true,
                ..base.clone()
            },
            RegionType {
                region_id: RGN_TYPE_HEADER,
                init: "userpref_header_region_init",
                draw: "userpref_header_region_draw",
                listener: "userpref_header_listener",
                prefsize_y_header: true,
                keymap_flag: ED_KEYMAP_UI | ED_KEYMAP_VIEW2D | ED_KEYMAP_HEADER,
                ..base.clone()
            },
            RegionType {
                region_id: RGN_TYPE_WINDOW,
                init: "userpref_main_region_init",
                layout: Some("userpref_main_region_layout"),
                draw: "ED_region_panels_draw",
                listener: "userpref_main_region_listener",
                keymap_flag: ED_KEYMAP_UI,
                register_panels: true,
                ..base
            },
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn create_regions() {
        let space = userpref_create(300, 1.0);
        assert_eq!(space.regions.len(), 4);
        assert_eq!(space.regions[0].alignment, RGN_ALIGN_BOTTOM);
        assert_eq!(space.regions[1].size_x, UI_NARROW_NAVIGATION_REGION_WIDTH);
        let wide = userpref_create(2000, 1.0);
        assert_eq!(wide.regions[1].size_x, 0);
        assert!(!userpref_execute_region_poll(true));
    }
    #[test]
    fn search_state_and_tabs() {
        let mut space = userpref_create(0, 1.0);
        ed_userpref_search_string_set(&mut space, Some("font"));
        assert_eq!(ed_userpref_search_string_length(&space), 4);
        ed_userpref_search_string_set(&mut space, None);
        assert_eq!(ed_userpref_search_string_get(&space), "");
        assert_eq!(
            ed_userpref_tabs_list(&[(0, Some("Interface")), (-1, None), (4, Some("Theme"))]),
            vec![0, -1, 4]
        );
        assert_eq!(tabs_to_search(&[0, -1, 6, 17, 4], 0), vec![4]);
        let mut runtime = SpaceUserPrefRuntime::default();
        runtime.tab_search_results[2] = true;
        let mut active = 0;
        userpref_search_move_to_next_tab_with_results(&runtime, &[0, 1, 4], &mut active);
        assert_eq!(active, 4);
    }
    #[test]
    fn asset_libraries() {
        let mut libs = vec![AssetLibrary {
            name: "Project".to_string(),
            path: "/p".to_string(),
            flag: ASSET_LIBRARY_PROJECT_DEFINED,
            has_auth_token: false,
        }];
        let mut active = 0;
        let added = ed_userpref_asset_library_new(
            &mut libs, &mut active, "", "/home/user/My Libs/",
            AssetLibraryAddType::Local, false, false,
            |_, i| i as i32 + 2,
        );
        assert_eq!(added.index, 0);
        assert_eq!(libs[0].name, "My Libs");
        assert_eq!(active, 2);
        let remote = ed_userpref_asset_library_new(
            &mut libs, &mut active, "", "https://example.org/libs.json",
            AssetLibraryAddType::Remote, false, true,
            |_, i| i as i32,
        );
        assert!(remote.request_download);
        // Hidden remote library survives removal.
        let before = libs.len();
        ed_userpref_asset_library_remove(&mut libs, remote.index, &mut active, false, |l| l.len() as i32 + 2);
        assert_eq!(libs.len(), before);
        ed_userpref_asset_library_remove(&mut libs, remote.index, &mut active, true, |l| l.len() as i32 + 2);
        assert_eq!(libs.len(), before - 1);
        assert_eq!(CUSTOM_LIBRARY_TYPE_ITEMS[0].identifier, "REMOTE");
        assert_eq!(ed_spacetype_userpref().region_types.len(), 4);
    }
}
