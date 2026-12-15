// Top-bar space: region layout, redraw listeners, and the recent
// files / undo history menus. Drawing itself is expressed as menu
// item models the UI layer renders.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_topbar/space_topbar.cc";
pub const ORIGINAL_LINES: u32 = 385;
pub const STATUS: &str = "written-partial: live UI layout/drawing, message-bus subscription and blend-file writing are modeled as data, not executed";

// DNA space / region values.
pub const SPACE_TOPBAR: i32 = 21;
pub const SPACE_EMPTY: i32 = 0;
pub const RGN_TYPE_WINDOW: i32 = 0;
pub const RGN_TYPE_HEADER: i32 = 1;
pub const RGN_ALIGN_TOP: i32 = 1;
pub const RGN_ALIGN_RIGHT: i32 = 4;
pub const RGN_SPLIT_PREV: i32 = 1 << 5;
pub const RGN_FLAG_DYNAMIC_SIZE: i32 = 1 << 2;
// Notifier categories / data (WM_types).
pub const NC_WM: u32 = 1 << 24;
pub const NC_WORKSPACE: u32 = 3 << 24;
pub const NC_SCREEN: u32 = 4 << 24;
pub const NC_SCENE: u32 = 5 << 24;
pub const NC_SPACE: u32 = 16 << 24;
pub const NC_GPENCIL: u32 = 23 << 24;
pub const ND_HISTORY: u32 = 4 << 16;
pub const ND_JOB: u32 = 5 << 16;
pub const ND_SCENEBROWSE: u32 = 1 << 16;
pub const ND_MODE: u32 = 11 << 16;
pub const ND_LAYER: u32 = 16 << 16;
pub const ND_DATA: u32 = 91 << 16;
pub const ND_SPACE_INFO: u32 = 3 << 16;
pub const ND_SPACE_VIEW3D: u32 = 10 << 16;
// Keymap flags for the regions (ED_KEYMAP_*).
pub const ED_KEYMAP_UI: i32 = 1 << 1;
pub const ED_KEYMAP_VIEW2D: i32 = 1 << 4;
pub const ED_KEYMAP_HEADER: i32 = 1 << 8;

pub fn rgn_align_enum_from_mask(alignment: i32) -> i32 {
    alignment & ((1 << 4) - 1)
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Region {
    pub region_type: i32,
    pub alignment: i32,
    pub flag: i32,
    pub winx: i32,
    pub winy: i32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpaceTopBar {
    pub space_type: i32,
    pub regions: Vec<Region>,
}

/// Create: two header regions (top, then right split from previous)
/// and the main window region.
pub fn topbar_create() -> SpaceTopBar {
    SpaceTopBar {
        space_type: SPACE_TOPBAR,
        regions: vec![
            Region { region_type: RGN_TYPE_HEADER, alignment: RGN_ALIGN_TOP, ..Default::default() },
            Region {
                region_type: RGN_TYPE_HEADER,
                alignment: RGN_ALIGN_RIGHT | RGN_SPLIT_PREV,
                ..Default::default()
            },
            Region { region_type: RGN_TYPE_WINDOW, ..Default::default() },
        ],
    }
}

pub fn topbar_free(_space: &SpaceTopBar) {}
pub fn topbar_init() {}
pub fn topbar_duplicate(space: &SpaceTopBar) -> SpaceTopBar {
    space.clone()
}

/// Right-aligned regions get dynamic sizing. Returns the keymap to
/// install, when the region kind has one.
pub fn topbar_main_region_init(region: &mut Region) -> (&'static str, i32, i32) {
    if rgn_align_enum_from_mask(region.alignment) == RGN_ALIGN_RIGHT {
        region.flag |= RGN_FLAG_DYNAMIC_SIZE;
    }
    ("View2D Buttons List", SPACE_EMPTY, RGN_TYPE_WINDOW)
}

pub fn topbar_header_region_init(region: &mut Region) {
    if rgn_align_enum_from_mask(region.alignment) == RGN_ALIGN_RIGHT {
        region.flag |= RGN_FLAG_DYNAMIC_SIZE;
    }
}

pub fn topbar_operatortypes() {}
pub fn topbar_keymap() {}

/// Main region redraws on history, mode, view3d-space and grease
/// pencil data changes.
pub fn topbar_main_region_listener(category: u32, data: u32) -> bool {
    matches!(
        (category, data),
        (NC_WM, ND_HISTORY)
            | (NC_SCENE, ND_MODE)
            | (NC_SPACE, ND_SPACE_VIEW3D)
            | (NC_GPENCIL, ND_DATA)
    )
}

/// Header redraws on jobs, any workspace change, info-space, layer
/// and scene-browse changes.
pub fn topbar_header_listener(category: u32, data: u32) -> bool {
    category == NC_WORKSPACE
        || matches!(
            (category, data),
            (NC_WM, ND_JOB)
                | (NC_SPACE, ND_SPACE_INFO)
                | (NC_SCREEN, ND_LAYER)
                | (NC_SCENE, ND_SCENEBROWSE)
        )
}

/// RNA property the header subscribes to for redraws.
pub const HEADER_MESSAGE_SUBSCRIPTION: (&str, &str) = ("WorkSpace", "tools");

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MenuItem {
    Label(String),
    Separator,
    Operator { idname: &'static str, label: String, icon: &'static str, props: Vec<(&'static str, String)> },
    RecentFiles { filter: RecentFilesFilter, rows: i32 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecentFilesFilter {
    All,
    Project,
    Other,
}

/// Recent-files list body. Without a project it is one flat list;
/// with one, project files and other files get their own headings
/// (each heading only when its list is non-empty, separated when
/// both are present). Returns items and the total file count.
pub fn recent_files_menu_list(
    project_name: Option<&str>,
    rows: i32,
    found_project: i32,
    found_other: i32,
) -> (Vec<MenuItem>, i32) {
    let Some(name) = project_name else {
        return (vec![MenuItem::RecentFiles { filter: RecentFilesFilter::All, rows }], found_project + found_other);
    };
    let mut items = Vec::new();
    if found_project != 0 {
        items.push(MenuItem::Label(format!("Project: {name}")));
    }
    items.push(MenuItem::RecentFiles { filter: RecentFilesFilter::Project, rows });
    if found_other != 0 {
        if found_project != 0 {
            items.push(MenuItem::Separator);
        }
        let label = if found_project != 0 { "Other Recent Files" } else { "Recent Files" };
        items.push(MenuItem::Label(label.to_string()));
    }
    items.push(MenuItem::RecentFiles { filter: RecentFilesFilter::Other, rows });
    (items, found_project + found_other)
}

/// Full recent-files menu. Menu search shows the plain list capped
/// by the preference; otherwise at most 20 rows plus More/Clear, or
/// a "No Recent Files" label.
pub fn recent_files_menu_draw(
    is_menu_search: bool,
    recent_files_pref: i32,
    project_name: Option<&str>,
    found_project: i32,
    found_other: i32,
) -> Vec<MenuItem> {
    if is_menu_search {
        return vec![MenuItem::RecentFiles {
            filter: RecentFilesFilter::All,
            rows: recent_files_pref,
        }];
    }
    let limit = recent_files_pref.min(20);
    let (mut items, found) = recent_files_menu_list(project_name, limit, found_project, found_other);
    if found != 0 {
        items.push(MenuItem::Separator);
        items.push(MenuItem::Operator {
            idname: "WM_OT_search_single_menu",
            label: "More...".to_string(),
            icon: "VIEWZOOM",
            props: vec![("menu_idname", "TOPBAR_MT_file_open_recent".to_string())],
        });
        items.push(MenuItem::Operator {
            idname: "WM_OT_clear_recent_files",
            label: "Clear Recent Files List...".to_string(),
            icon: "TRASH",
            props: Vec::new(),
        });
    } else {
        items.retain(|i| !matches!(i, MenuItem::RecentFiles { .. }));
        items.push(MenuItem::Label("No Recent Files".to_string()));
    }
    items
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UndoStepInfo {
    pub name: String,
    pub skip: bool,
}

/// Undo history menu columns: most recent first, skipped steps
/// omitted, the active step disabled and marked. Column size grows
/// with the step count (`20 + count / 12`).
pub fn undo_history_menu_columns(
    steps_oldest_first: &[UndoStepInfo],
    active_index: Option<usize>,
) -> Vec<Vec<MenuItem>> {
    let visible = steps_oldest_first.iter().filter(|s| !s.skip).count();
    let col_size = 20 + visible / 12;
    let mut columns: Vec<Vec<MenuItem>> = Vec::new();
    let mut shown = 0usize;
    for (i, step) in steps_oldest_first.iter().enumerate().rev() {
        if step.skip {
            continue;
        }
        if shown % col_size == 0 {
            columns.push(Vec::new());
        }
        let is_active = active_index == Some(i);
        columns.last_mut().unwrap().push(MenuItem::Operator {
            idname: "ED_OT_undo_history",
            label: step.name.clone(),
            icon: if is_active { "LAYER_ACTIVE" } else { "NONE" },
            props: vec![("item", i.to_string()), ("enabled", (!is_active).to_string())],
        });
        shown += 1;
    }
    columns
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MenuType {
    pub idname: &'static str,
    pub label: &'static str,
    pub translation_context: &'static str,
    pub draw: &'static str,
    pub keep_order: bool,
}

pub const RECENT_FILES_MENU: MenuType = MenuType {
    idname: "TOPBAR_MT_file_open_recent",
    label: "Open Recent",
    translation_context: "*",
    draw: "recent_files_menu_draw",
    keep_order: true,
};
pub const UNDO_HISTORY_MENU: MenuType = MenuType {
    idname: "TOPBAR_MT_undo_history",
    label: "Undo History",
    translation_context: "*",
    draw: "undo_history_draw_menu",
    keep_order: false,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RegionType {
    pub region_id: i32,
    pub init: &'static str,
    pub layout: &'static str,
    pub draw: &'static str,
    pub listener: &'static str,
    pub message_subscribe: Option<&'static str>,
    /// Preferred width in UI units (x) / header heights (y).
    pub prefsize_x_units: i32,
    pub prefsize_y_header: bool,
    pub keymap_flag: i32,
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
    pub blend_write: &'static str,
    /// Region types in registration order (each added at the head).
    pub region_types: Vec<RegionType>,
    pub menus: Vec<MenuType>,
}

pub fn ed_spacetype_topbar() -> SpaceType {
    let keymap_flag = ED_KEYMAP_UI | ED_KEYMAP_VIEW2D | ED_KEYMAP_HEADER;
    SpaceType {
        space_id: SPACE_TOPBAR,
        name: "Top Bar",
        create: "topbar_create",
        free: "topbar_free",
        init: "topbar_init",
        duplicate: "topbar_duplicate",
        operatortypes: "topbar_operatortypes",
        keymap: "topbar_keymap",
        blend_write: "topbar_space_blend_write",
        region_types: vec![
            RegionType {
                region_id: RGN_TYPE_HEADER,
                init: "topbar_header_region_init",
                layout: "ED_region_header_layout",
                draw: "ED_region_header_draw",
                listener: "topbar_header_listener",
                message_subscribe: Some("topbar_header_region_message_subscribe"),
                prefsize_x_units: 5,
                prefsize_y_header: true,
                keymap_flag,
            },
            RegionType {
                region_id: RGN_TYPE_WINDOW,
                init: "topbar_main_region_init",
                layout: "ED_region_header_layout",
                draw: "ED_region_header_draw",
                listener: "topbar_main_region_listener",
                message_subscribe: None,
                prefsize_x_units: 5,
                prefsize_y_header: false,
                keymap_flag,
            },
        ],
        menus: vec![RECENT_FILES_MENU, UNDO_HISTORY_MENU],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn create_and_init() {
        let space = topbar_create();
        assert_eq!(space.regions.len(), 3);
        assert_eq!(space.regions[1].alignment, RGN_ALIGN_RIGHT | RGN_SPLIT_PREV);
        let mut region = space.regions[1].clone();
        topbar_header_region_init(&mut region);
        assert_ne!(region.flag & RGN_FLAG_DYNAMIC_SIZE, 0);
        assert_eq!(topbar_duplicate(&space), space);
    }
    #[test]
    fn listeners() {
        assert!(topbar_main_region_listener(NC_WM, ND_HISTORY));
        assert!(!topbar_main_region_listener(NC_WM, ND_JOB));
        assert!(topbar_header_listener(NC_WORKSPACE, 0));
        assert!(topbar_header_listener(NC_SCREEN, ND_LAYER));
    }
    #[test]
    fn menus() {
        let items = recent_files_menu_draw(false, 30, Some("Film"), 2, 3);
        assert!(items.iter().any(|i| matches!(i, MenuItem::Label(l) if l == "Project: Film")));
        assert!(items.iter().any(|i| matches!(i, MenuItem::RecentFiles { rows: 20, .. })));
        let empty = recent_files_menu_draw(false, 10, None, 0, 0);
        assert_eq!(empty, vec![MenuItem::Label("No Recent Files".to_string())]);
        let steps: Vec<_> = (0..3)
            .map(|i| UndoStepInfo { name: format!("Step {i}"), skip: i == 1 })
            .collect();
        let cols = undo_history_menu_columns(&steps, Some(2));
        assert_eq!(cols.len(), 1);
        assert_eq!(cols[0].len(), 2);
        assert_eq!(ed_spacetype_topbar().menus.len(), 2);
    }
}
