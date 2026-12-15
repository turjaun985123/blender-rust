//! File-browser operators: selection (pick/box/walk/all), bookmarks,
//! highlight, column sort, cancel/execute, external operations,
//! navigation history, smooth scroll, new directory, path entry
//! handling, hide-dot, filename increment, rename, delete, filter and
//! directory-path editing. Operator definitions are tables; execution
//! logic runs over stand-in state and returns effects (notifiers,
//! reports, filesystem actions) as data.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_file/file_ops.cc";
pub const ORIGINAL_LINES: u32 = 3440;
pub const STATUS: &str =
    "written-partial: modal gesture handling, OS external operations and trash deletion are effect data, not executed";

pub const OPERATOR_RUNNING_MODAL: i32 = 1 << 0;
pub const OPERATOR_CANCELLED: i32 = 1 << 1;
pub const OPERATOR_FINISHED: i32 = 1 << 2;
pub const OPERATOR_PASS_THROUGH: i32 = 1 << 3;
pub const OPTYPE_REGISTER: i32 = 1 << 0;
pub const OPTYPE_INTERNAL: i32 = 1 << 8;

pub const FILE_LAYOUT_HOR: i32 = 1;
pub const FILE_LAYOUT_VER: i32 = 2;
pub const FILE_MAX: usize = 1024;
pub const FILE_MAXDIR: usize = 768;
pub const FILE_MAXFILE: usize = 256;
pub const FILE_TYPE_DIR: u32 = 1 << 30;
pub const FILE_SEL_HIGHLIGHTED: i32 = 1 << 2;
pub const FILE_SEL_SELECTED: i32 = 1 << 3;
pub const FILE_SEL_EDITING: i32 = 1 << 4;
pub const FILE_DIRSEL_ONLY: i32 = 1 << 7;
pub const FILE_HIDE_DOT: i32 = 1 << 3;
pub const FILE_SORT_INVERT: i32 = 1 << 11;
pub const FILE_CHECK_EXISTING: i32 = 1 << 13;
pub const FILE_PATH_TOKENS_ALLOW: i32 = 1 << 10;
pub const FILE_PARAMS_RENAME_PENDING: i32 = 1 << 0;
pub const FILE_PARAMS_RENAME_ACTIVE: i32 = 1 << 1;
pub const FILE_PARAMS_RENAME_POSTSCROLL_PENDING: i32 = 1 << 2;
pub const FILE_PARAMS_RENAME_POSTSCROLL_ACTIVE: i32 = 1 << 3;
pub const FILE_BROWSE_MODE_FILES: i16 = 0;

pub const SEL_TOGGLE: i32 = 0;
pub const SEL_SELECT: i32 = 1;
pub const SEL_DESELECT: i32 = 2;
pub const SEL_INVERT: i32 = 3;
pub const SEL_OP_ADD: i32 = 1;
pub const SEL_OP_SUB: i32 = 2;
pub const SEL_OP_SET: i32 = 3;
pub const SEL_OP_AND: i32 = 4;
pub const SEL_OP_XOR: i32 = 5;
pub const UI_SELECT_WALK_UP: i32 = 0;
pub const UI_SELECT_WALK_DOWN: i32 = 1;
pub const UI_SELECT_WALK_LEFT: i32 = 2;
pub const UI_SELECT_WALK_RIGHT: i32 = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum FileSelType { Remove = 0, Add = 1, Toggle = 2 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum FileCheckType { Dirs = 1, Files = 2, All = 3 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum FileSelect { Nothing = 0, Dir = 1, File = 2 }

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RectI { pub xmin: i32, pub xmax: i32, pub ymin: i32, pub ymax: i32 }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RectF { pub xmin: f32, pub xmax: f32, pub ymin: f32, pub ymax: f32 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FileSelection { pub first: i32, pub last: i32 }

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Entry {
    pub relpath: String,
    pub redirection_path: Option<String>,
    pub typeflag: u32,
    pub selection: i32,
}
impl Entry {
    pub fn is_parent(&self) -> bool { self.relpath == ".." }
    pub fn is_currpar(&self) -> bool {
        self.relpath == "." || self.relpath == ".."
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Layout {
    pub flag: i32,
    pub tile_w: i32, pub tile_h: i32,
    pub tile_border_x: i32, pub tile_border_y: i32,
    pub offset_top: i32,
    pub rows: i32, pub flow_columns: i32,
    pub column_sort_types: [i16; 3],
}
impl Layout {
    pub fn tilepos(&self, file: i32) -> (i32, i32) {
        let step_x = self.tile_w + 2 * self.tile_border_x;
        let step_y = self.tile_h + 2 * self.tile_border_y;
        if self.flag & FILE_LAYOUT_HOR != 0 {
            let rows = self.rows.max(1);
            ((file / rows) * step_x, (file % rows) * step_y)
        } else {
            let cols = self.flow_columns.max(1);
            ((file % cols) * step_x, (file / cols) * step_y)
        }
    }
    /// Index of the tile at layout-space point, or -1 outside.
    pub fn offset_at(&self, x: i32, y: i32) -> i32 {
        let step_x = self.tile_w + 2 * self.tile_border_x;
        let step_y = self.tile_h + 2 * self.tile_border_y;
        if x < 0 || y < 0 || step_x <= 0 || step_y <= 0 {
            return -1;
        }
        if self.flag & FILE_LAYOUT_HOR != 0 {
            (x / step_x) * self.rows.max(1) + (y / step_y)
        } else {
            (y / step_y) * self.flow_columns.max(1) + (x / step_x)
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Params {
    pub dir: String,
    pub file: String,
    pub renamefile: String,
    pub rename_flag: i32,
    pub active_file: i32,
    pub highlight_file: i32,
    pub sel_first: i32,
    pub sel_last: i32,
    pub flag: i32,
    pub sort: i16,
    pub recursion_level: i32,
    pub title: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SpaceFile {
    pub params: Option<Params>,
    pub entries: Vec<Entry>,
    pub has_files: bool,
    pub has_layout: bool,
    pub layout: Layout,
    pub browse_mode: i16,
    pub has_operator: bool,
    pub operator_description: String,
    pub bookmarknr: i32,
    pub folders_prev: Vec<String>,
    pub folders_next: Vec<String>,
    pub scroll_offset: i32,
    pub has_smoothscroll_timer: bool,
    pub blendfile_path: String,
    pub is_library: bool,
}
impl SpaceFile {
    pub fn numfiles(&self) -> i32 { self.entries.len() as i32 }
    fn check_passes(&self, idx: usize, check: FileCheckType) -> bool {
        let is_dir = self.entries[idx].typeflag & FILE_TYPE_DIR != 0;
        match check {
            FileCheckType::All => true,
            FileCheckType::Dirs => is_dir,
            FileCheckType::Files => !is_dir,
        }
    }
    pub fn entry_select_get(&self, idx: i32, check: FileCheckType) -> i32 {
        if idx < 0 || idx as usize >= self.entries.len()
            || !self.check_passes(idx as usize, check)
        {
            0
        } else {
            self.entries[idx as usize].selection
        }
    }
    pub fn entry_select_set(
        &mut self,
        idx: i32,
        select: FileSelType,
        flag: i32,
        check: FileCheckType,
    ) {
        if idx < 0 || idx as usize >= self.entries.len()
            || !self.check_passes(idx as usize, check)
        {
            return;
        }
        let e = &mut self.entries[idx as usize];
        match select {
            FileSelType::Remove => e.selection &= !flag,
            FileSelType::Add => e.selection |= flag,
            FileSelType::Toggle => e.selection ^= flag,
        }
    }
    pub fn range_select_set(
        &mut self,
        sel: FileSelection,
        select: FileSelType,
        flag: i32,
        check: FileCheckType,
    ) {
        if sel.first >= 0 && sel.first < self.numfiles()
            && sel.last >= 0 && sel.last < self.numfiles()
        {
            for i in sel.first..=sel.last {
                self.entry_select_set(i, select, flag, check);
            }
        }
    }
    pub fn deselect_all(&mut self, flag: i32) {
        for e in self.entries.iter_mut() {
            e.selection &= !flag;
        }
    }
    pub fn parent_select_set(
        &mut self,
        select: FileSelType,
        flag: i32,
        check: FileCheckType,
        hide_parent: bool,
    ) {
        if !hide_parent {
            self.entry_select_set(0, select, flag, check);
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Effects {
    pub notifiers: Vec<&'static str>,
    pub reports: Vec<(&'static str, String)>,
    pub change_dir: bool,
    pub redraw: bool,
    pub mousemove: bool,
    pub draw_check: bool,
    pub fileselect_event: Option<&'static str>,
    pub clear_list: bool,
    pub write_bookmarks: bool,
}

pub fn parent_dir(path: &str) -> Option<String> {
    let trimmed = path.trim_end_matches('/');
    match trimmed.rfind('/') {
        Some(0) => Some("/".into()),
        Some(i) => Some(format!("{}/", &trimmed[..i])),
        None => None,
    }
}
pub fn normalize_dir(path: &str) -> String {
    if path.is_empty() || path.ends_with('/') {
        path.to_string()
    } else {
        format!("{path}/")
    }
}
pub fn join_dir(dir: &str, rel: &str) -> String {
    format!("{}{}", normalize_dir(dir), rel.trim_start_matches('/'))
}
pub fn split_dir_file(path: &str) -> (String, String) {
    match path.rfind('/') {
        Some(i) => (path[..=i].to_string(), path[i + 1..].to_string()),
        None => (String::new(), path.to_string()),
    }
}

/// Mouse rect (region space) to file index range, via the view rect.
pub fn find_file_mouse_rect(
    layout: &Layout,
    view_tot: RectF,
    rect_view: RectI,
) -> FileSelection {
    let first = layout.offset_at(
        rect_view.xmin - view_tot.xmin as i32,
        view_tot.ymax as i32 - rect_view.ymax);
    let last = layout.offset_at(
        rect_view.xmax - view_tot.xmin as i32,
        view_tot.ymax as i32 - rect_view.ymin);
    FileSelection { first: first.min(last), last: first.max(last) }
}

pub fn clamp_to_filelist(numfiles: i32, sel: &mut FileSelection) {
    if sel.first < 0 && sel.last >= 0 {
        sel.first = 0;
    }
    if sel.first >= numfiles && (sel.last < 0 || sel.last >= numfiles) {
        sel.first = -1;
        sel.last = -1;
    }
    if sel.first > 0 && sel.last < 0 {
        sel.last = numfiles - 1;
    }
    if sel.first >= numfiles {
        sel.first = numfiles - 1;
    }
    if sel.last >= numfiles {
        sel.last = numfiles - 1;
    }
}

pub fn file_selection_get(
    sfile: &SpaceFile,
    raw_sel: FileSelection,
    fill: bool,
) -> FileSelection {
    let numfiles = sfile.numfiles();
    let mut sel = raw_sel;
    if !(sel.first == -1 && sel.last == -1) {
        clamp_to_filelist(numfiles, &mut sel);
    }
    if fill && sel.last >= 0 && sel.last < numfiles {
        let mut found = None;
        for f in (0..=sel.last).rev() {
            if sfile.entry_select_get(f, FileCheckType::All) != 0 {
                found = Some(f);
                break;
            }
        }
        if let Some(f) = found {
            sel.first = f + 1;
        } else {
            for f in sel.first.max(0)..numfiles {
                if sfile.entry_select_get(f, FileCheckType::All) != 0 {
                    sel.last = f - 1;
                    break;
                }
            }
        }
    }
    sel
}

/// Activate an entry; entering directories when `do_diropen`.
pub fn file_select_do(
    sfile: &mut SpaceFile,
    selected_idx: i32,
    do_diropen: bool,
    effects: &mut Effects,
) -> FileSelect {
    let numfiles = sfile.numfiles();
    if selected_idx < 0 || selected_idx >= numfiles {
        return FileSelect::Nothing;
    }
    let entry = sfile.entries[selected_idx as usize].clone();
    let Some(params) = &mut sfile.params else {
        return FileSelect::Nothing;
    };
    params.highlight_file = selected_idx;
    params.active_file = selected_idx;
    let retval = if entry.typeflag & FILE_TYPE_DIR != 0 {
        if !do_diropen {
            FileSelect::Dir
        } else if !entry.is_parent()
            && params.dir.len() + entry.relpath.len() >= FILE_MAX
        {
            FileSelect::Nothing
        } else {
            if entry.is_parent() {
                if let Some(parent) = parent_dir(&params.dir.clone()) {
                    params.dir = parent;
                }
                if params.recursion_level > 1 {
                    params.recursion_level = 0;
                }
            } else if let Some(redir) = &entry.redirection_path {
                params.dir = normalize_dir(redir);
            } else {
                params.dir = normalize_dir(&join_dir(&params.dir.clone(),
                                                     &entry.relpath));
            }
            effects.change_dir = true;
            FileSelect::Dir
        }
    } else {
        FileSelect::File
    };
    // fileselect_file_set: name field follows the active entry.
    if entry.typeflag & FILE_TYPE_DIR == 0 {
        if let Some(params) = &mut sfile.params {
            params.file = entry.relpath.clone();
        }
    }
    retval
}

pub fn file_is_any_selected(sfile: &SpaceFile) -> bool {
    (0..sfile.numfiles())
        .any(|i| sfile.entry_select_get(i, FileCheckType::All) != 0)
}

pub fn file_current_selection_range_get(sfile: &SpaceFile) -> FileSelection {
    let mut sel = FileSelection { first: -1, last: -1 };
    for i in 0..sfile.numfiles() {
        if sfile.entries[i as usize].selection != 0 {
            if sel.first == -1 {
                sel.first = i;
            }
            sel.last = i;
        }
    }
    sel
}

pub fn tile_boundbox(
    region_tot_ymax: i32,
    layout: &Layout,
    file: i32,
) -> RectI {
    let (xmin, ty) = layout.tilepos(file);
    let ymax = region_tot_ymax - ty;
    RectI {
        xmin,
        xmax: xmin + layout.tile_w + layout.tile_border_x,
        ymin: ymax - layout.tile_h - layout.tile_border_y,
        ymax,
    }
}

/// Adjust the view rect so a tile is inside it; true when changed.
pub fn file_ensure_inside_viewbounds(
    cur: &mut RectF,
    region_winx: i32,
    region_winy: i32,
    region_tot_ymax: i32,
    layout: &Layout,
    file: i32,
) -> bool {
    let rect = tile_boundbox(region_tot_ymax, layout, file);
    if cur.ymin > rect.ymin as f32 || layout.tile_h > region_winy {
        cur.ymin = (rect.ymin - 2 * layout.tile_border_y) as f32;
        cur.ymax = cur.ymin + region_winy as f32;
    } else if cur.ymax - layout.offset_top as f32 <= rect.ymax as f32
        && (cur.ymax - layout.offset_top as f32) < rect.ymax as f32
    {
        cur.ymax =
            (rect.ymax + layout.tile_border_y + layout.offset_top) as f32;
        cur.ymin = cur.ymax - region_winy as f32;
    } else if cur.xmin > rect.xmin as f32 || layout.tile_w > region_winx {
        cur.xmin = (rect.xmin - layout.tile_border_x) as f32;
        cur.xmax = cur.xmin + region_winx as f32;
    } else if cur.xmax < rect.xmax as f32 {
        cur.xmax = (rect.xmax + 2 * layout.tile_border_x) as f32;
        cur.xmin = cur.xmax - region_winx as f32;
    } else {
        return false;
    }
    true
}

pub fn file_ensure_selection_inside_viewbounds(
    cur: &mut RectF,
    region_winx: i32,
    region_winy: i32,
    region_tot_ymax: i32,
    layout: &Layout,
    sel: FileSelection,
) {
    if layout.flag & FILE_LAYOUT_HOR != 0
        && region_winx as f32 <= 1.2 * layout.tile_w as f32
        && layout.flag & FILE_LAYOUT_VER != 0
        && region_winy as f32 <= 2.0 * layout.tile_h as f32
    {
        return;
    }
    file_ensure_inside_viewbounds(
        cur, region_winx, region_winy, region_tot_ymax, layout, sel.last);
    file_ensure_inside_viewbounds(
        cur, region_winx, region_winy, region_tot_ymax, layout, sel.first);
}

pub fn file_select(
    sfile: &mut SpaceFile,
    raw_sel: FileSelection,
    mut select: FileSelType,
    fill: bool,
    do_diropen: bool,
    hide_parent: bool,
    effects: &mut Effects,
) -> FileSelect {
    let sel = file_selection_get(sfile, raw_sel, fill);
    let check = if sfile.params.as_ref()
        .map_or(false, |p| p.flag & FILE_DIRSEL_ONLY != 0)
    {
        FileCheckType::Dirs
    } else {
        FileCheckType::All
    };
    sfile.range_select_set(sel, select, FILE_SEL_SELECTED, check);
    let mut retval = FileSelect::Nothing;
    if sel.first != sel.last {
        // Do not act on multiple selected files.
        select = FileSelType::Remove;
        if sel.last >= 0
            && sfile.entry_select_get(sel.last, check) != 0
        {
            // Upstream zeroes the select type, which equals REMOVE in
            // this enum and so skips activation below.
            retval = FileSelect::Nothing;
        }
    } else if sel.last >= 0 && select != FileSelType::Remove {
        if sfile.entry_select_get(sel.last, check) != 0 {
            retval = file_select_do(sfile, sel.last, do_diropen, effects);
        }
    }
    let _ = hide_parent;
    if select != FileSelType::Add && !file_is_any_selected(sfile) {
        if let Some(params) = &mut sfile.params {
            params.active_file = -1;
        }
    }
    effects.draw_check = true;
    retval
}

/// Bookmark file write result handling.
pub fn fsmenu_write_result(
    config_dir: Option<&str>,
    write_ok: bool,
    effects: &mut Effects,
) -> bool {
    let Some(cfgdir) = config_dir else {
        effects.reports.push((
            "error",
            "Unable to create configuration directory to write bookmarks"
                .into()));
        return false;
    };
    if !write_ok {
        effects.reports.push((
            "error",
            format!("Unable to open or write bookmark file \
                     \"{cfgdir}/bookmarks.txt\"")));
        return false;
    }
    effects.write_bookmarks = true;
    effects.redraw = true;
    true
}

pub fn file_box_select_find_last_selected(
    layout: &Layout,
    region_tot_ymax: i32,
    sel: FileSelection,
    mouse_view: (i32, i32),
) -> i32 {
    let first = tile_boundbox(region_tot_ymax, layout, sel.first);
    let last = tile_boundbox(region_tot_ymax, layout, sel.last);
    let dist = |r: RectI, v: i32, vertical: bool| {
        if vertical {
            if v < r.ymin { r.ymin - v }
            else if v > r.ymax { v - r.ymax } else { 0 }
        } else if v < r.xmin {
            r.xmin - v
        } else if v > r.xmax {
            v - r.xmax
        } else {
            0
        }
    };
    let vertical = (layout.flag & FILE_LAYOUT_HOR != 0
        && first.xmin == last.xmin)
        || (layout.flag & FILE_LAYOUT_VER != 0 && first.ymin != last.ymin);
    let (df, dl) = if vertical {
        (dist(first, mouse_view.1, true), dist(last, mouse_view.1, true))
    } else {
        (dist(first, mouse_view.0, false), dist(last, mouse_view.0, false))
    };
    if df < dl { sel.first } else { sel.last }
}

/// Box-select modal step: highlight the range, excluding currpar.
pub fn file_box_select_modal(
    sfile: &mut SpaceFile,
    raw_sel: FileSelection,
    mouse_view: (i32, i32),
    region_tot_ymax: i32,
    running: bool,
    effects: &mut Effects,
) -> i32 {
    if !running {
        if let Some(params) = &mut sfile.params {
            params.highlight_file = -1;
            params.sel_first = -1;
            params.sel_last = -1;
        }
        sfile.deselect_all(FILE_SEL_HIGHLIGHTED);
        effects.notifiers.push("NC_SPACE|ND_SPACE_FILE_PARAMS");
        return OPERATOR_FINISHED;
    }
    let sel = file_selection_get(sfile, raw_sel, false);
    let changed = sfile.params.as_ref()
        .map_or(true, |p| sel.first != p.sel_first || sel.last != p.sel_last);
    if changed {
        sfile.deselect_all(FILE_SEL_HIGHLIGHTED);
        sfile.range_select_set(
            sel, FileSelType::Add, FILE_SEL_HIGHLIGHTED, FileCheckType::All);
        effects.notifiers.push("NC_SPACE|ND_SPACE_FILE_PARAMS");
        for idx in (0..=sel.last).rev() {
            if idx >= 0 && (idx as usize) < sfile.entries.len()
                && sfile.entries[idx as usize].is_currpar()
            {
                sfile.entry_select_set(idx, FileSelType::Remove,
                                       FILE_SEL_HIGHLIGHTED,
                                       FileCheckType::All);
            }
            if sel.last == idx {
                if let Some(params) = &mut sfile.params {
                    params.highlight_file = idx;
                }
            }
        }
    }
    let layout = sfile.layout.clone();
    if let Some(params) = &mut sfile.params {
        params.sel_first = sel.first;
        params.sel_last = sel.last;
        params.active_file = file_box_select_find_last_selected(
            &layout, region_tot_ymax, sel, mouse_view);
    }
    OPERATOR_RUNNING_MODAL
}

pub fn file_box_select_exec(
    sfile: &mut SpaceFile,
    raw_sel: FileSelection,
    sel_op: i32,
    hide_parent: bool,
    effects: &mut Effects,
) -> i32 {
    if !sfile.has_files || !sfile.has_layout {
        return OPERATOR_CANCELLED;
    }
    let select = sel_op != SEL_OP_SUB;
    if sel_op == SEL_OP_SET {
        sfile.deselect_all(FILE_SEL_SELECTED);
    }
    let ret = file_select(
        sfile, raw_sel,
        if select { FileSelType::Add } else { FileSelType::Remove },
        false, false, hide_parent, effects);
    sfile.parent_select_set(FileSelType::Remove, FILE_SEL_SELECTED,
                            FileCheckType::All, hide_parent);
    match ret {
        FileSelect::Dir =>
            effects.notifiers.push("NC_SPACE|ND_SPACE_FILE_LIST"),
        FileSelect::File =>
            effects.notifiers.push("NC_SPACE|ND_SPACE_FILE_PARAMS"),
        FileSelect::Nothing => {}
    }
    OPERATOR_FINISHED
}

pub fn file_select_mval_to_select_rect(mval: (i32, i32)) -> RectI {
    RectI { xmin: mval.0, xmax: mval.0, ymin: mval.1, ymax: mval.1 }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SelectProps {
    pub extend: bool,
    pub fill: bool,
    pub open: bool,
    pub deselect_all: bool,
    pub only_activate_if_selected: bool,
    pub pass_through: bool,
    pub wait_to_deselect_others: bool,
}

pub fn file_select_exec(
    sfile: &mut SpaceFile,
    raw_sel: FileSelection,
    inside: bool,
    props: &SelectProps,
    hide_parent: bool,
    effects: &mut Effects,
) -> i32 {
    if !sfile.has_files || !sfile.has_layout {
        return OPERATOR_CANCELLED;
    }
    if !inside {
        return OPERATOR_CANCELLED | OPERATOR_PASS_THROUGH;
    }
    let mut wait = props.wait_to_deselect_others;
    if props.extend || props.fill {
        wait = false;
    }
    let mut ret_val = OPERATOR_FINISHED;
    if let Some(params) = &sfile.params {
        let idx = params.highlight_file;
        if idx >= 0 && idx < sfile.numfiles() {
            let is_selected = sfile.entry_select_get(
                idx, FileCheckType::All) & FILE_SEL_SELECTED != 0;
            if props.only_activate_if_selected && is_selected {
                // Keep other selections.
            } else if wait && is_selected {
                ret_val = OPERATOR_RUNNING_MODAL;
            } else if !props.extend {
                sfile.deselect_all(FILE_SEL_SELECTED);
            }
        }
    }
    let ret = file_select(
        sfile, raw_sel,
        if props.extend { FileSelType::Toggle } else { FileSelType::Add },
        props.fill, props.open, hide_parent, effects);
    if props.extend {
        sfile.parent_select_set(FileSelType::Remove, FILE_SEL_SELECTED,
                                FileCheckType::All, hide_parent);
    }
    match ret {
        FileSelect::Nothing => {
            if props.deselect_all {
                sfile.deselect_all(FILE_SEL_SELECTED);
            }
        }
        FileSelect::Dir =>
            effects.notifiers.push("NC_SPACE|ND_SPACE_FILE_LIST"),
        FileSelect::File =>
            effects.notifiers.push("NC_SPACE|ND_SPACE_FILE_PARAMS"),
    }
    effects.mousemove = true;
    effects.notifiers.push("NC_SPACE|ND_SPACE_FILE_PARAMS");
    if ret_val == OPERATOR_FINISHED && props.pass_through {
        ret_val |= OPERATOR_PASS_THROUGH;
    }
    ret_val
}

/// Keyboard walk selection. Returns true when selection changed.
pub fn file_walk_select_do(
    sfile: &mut SpaceFile,
    direction: i32,
    extend: bool,
    fill: bool,
    hide_parent: bool,
    effects: &mut Effects,
) -> bool {
    let numfiles = sfile.numfiles();
    if numfiles == 0 {
        return false;
    }
    let has_selection = file_is_any_selected(sfile);
    let active_old = sfile.params.as_ref().map_or(-1, |p| p.active_file);
    let last_sel = active_old;
    let mut active_new = -1;
    let mut other_side = -1;
    if has_selection {
        let layout = &sfile.layout;
        let idx_shift = if layout.flag & FILE_LAYOUT_HOR != 0 {
            layout.rows
        } else {
            layout.flow_columns
        };
        let hor = layout.flag & FILE_LAYOUT_HOR != 0;
        let ver = layout.flag & FILE_LAYOUT_VER != 0;
        if (hor && direction == UI_SELECT_WALK_UP)
            || (ver && direction == UI_SELECT_WALK_LEFT)
        {
            active_new = active_old - 1;
            other_side = active_old + 1;
        } else if (hor && direction == UI_SELECT_WALK_DOWN)
            || (ver && direction == UI_SELECT_WALK_RIGHT)
        {
            active_new = active_old + 1;
            other_side = active_old - 1;
        } else if (hor && direction == UI_SELECT_WALK_LEFT)
            || (ver && direction == UI_SELECT_WALK_UP)
        {
            active_new = active_old - idx_shift;
            other_side = active_old + idx_shift;
        } else if (hor && direction == UI_SELECT_WALK_RIGHT)
            || (ver && direction == UI_SELECT_WALK_DOWN)
        {
            active_new = active_old + idx_shift;
            other_side = active_old - idx_shift;
        }
        if active_new < 0 || active_new >= numfiles {
            if extend {
                return false;
            }
            if active_new != 0 {
                active_new = active_old;
            }
        }
        if other_side < 0 || other_side >= numfiles {
            other_side = -1;
        }
    }
    // Selection-set step.
    let mut active = active_old;
    let mut deselect = false;
    if has_selection {
        if extend
            && sfile.entry_select_get(active_old, FileCheckType::All) != 0
            && sfile.entry_select_get(active_new, FileCheckType::All) != 0
        {
            deselect = fill || other_side == -1
                || sfile.entry_select_get(other_side, FileCheckType::All) == 0;
            if let Some(p) = &mut sfile.params {
                p.active_file = active_new;
            }
            if deselect && fill {
                active = active_new;
            }
        } else {
            active = active_new;
            if let Some(p) = &mut sfile.params {
                p.active_file = active_new;
            }
        }
    } else if direction == UI_SELECT_WALK_UP
        || direction == UI_SELECT_WALK_LEFT
    {
        active = numfiles - 1;
        if let Some(p) = &mut sfile.params {
            p.active_file = active;
        }
    } else {
        active = 0;
        if let Some(p) = &mut sfile.params {
            p.active_file = active;
        }
    }
    if active < 0 {
        return false;
    }
    if extend {
        if let Some(p) = &mut sfile.params {
            p.highlight_file = p.active_file;
        }
        sfile.parent_select_set(FileSelType::Remove, FILE_SEL_SELECTED,
                                FileCheckType::All, hide_parent);
    } else {
        sfile.deselect_all(FILE_SEL_SELECTED);
        if let Some(p) = &mut sfile.params {
            p.highlight_file = -1;
        }
        effects.mousemove = true;
    }
    if fill {
        let sel = FileSelection {
            first: active.min(last_sel),
            last: active.max(last_sel),
        };
        sfile.range_select_set(
            sel,
            if deselect { FileSelType::Remove } else { FileSelType::Add },
            FILE_SEL_SELECTED, FileCheckType::All);
        if deselect {
            sfile.entry_select_set(active, FileSelType::Add,
                                   FILE_SEL_SELECTED, FileCheckType::All);
        }
        if sel.last - sel.first > 1 {
            sfile.parent_select_set(FileSelType::Remove, FILE_SEL_SELECTED,
                                    FileCheckType::All, hide_parent);
        }
    } else {
        sfile.entry_select_set(
            active,
            if deselect { FileSelType::Remove } else { FileSelType::Add },
            FILE_SEL_SELECTED, FileCheckType::All);
    }
    true
}

pub fn file_select_all_exec(
    sfile: &mut SpaceFile,
    action_in: i32,
    effects: &mut Effects,
) -> i32 {
    if !sfile.has_files || sfile.params.is_none() {
        return OPERATOR_CANCELLED;
    }
    let numfiles = sfile.numfiles();
    let mut action = action_in;
    if action == SEL_TOGGLE {
        action = if file_is_any_selected(sfile) {
            SEL_DESELECT
        } else {
            SEL_SELECT
        };
    }
    let dirsel_only = sfile.params.as_ref()
        .map_or(false, |p| p.flag & FILE_DIRSEL_ONLY != 0);
    let (check, sel_type) = match action {
        SEL_SELECT | SEL_INVERT => (
            if dirsel_only { FileCheckType::Dirs } else { FileCheckType::Files },
            if action == SEL_INVERT {
                FileSelType::Toggle
            } else {
                FileSelType::Add
            },
        ),
        SEL_DESELECT => (FileCheckType::All, FileSelType::Remove),
        _ => return OPERATOR_CANCELLED,
    };
    sfile.range_select_set(
        FileSelection { first: 0, last: numfiles - 1 },
        sel_type, FILE_SEL_SELECTED, check);
    if let Some(p) = &mut sfile.params {
        p.active_file = -1;
    }
    if action != SEL_DESELECT {
        for i in 0..numfiles {
            if sfile.entry_select_get(i, check) != 0 {
                if let Some(p) = &mut sfile.params {
                    p.active_file = i;
                }
                break;
            }
        }
    }
    effects.draw_check = true;
    effects.mousemove = true;
    effects.redraw = true;
    OPERATOR_FINISHED
}

pub fn file_view_selected_exec(
    sfile: &SpaceFile,
    effects: &mut Effects,
) -> Option<FileSelection> {
    if !sfile.has_files || sfile.params.is_none() {
        return None;
    }
    let mut sel = file_current_selection_range_get(sfile);
    let active = sfile.params.as_ref().map_or(-1, |p| p.active_file);
    if sel.first == -1 && sel.last == -1 && active == -1 {
        return None;
    }
    if active != -1 {
        if sel.first == -1 || active < sel.first {
            sel.first = active;
        }
        if sel.last == -1 || active > sel.last {
            sel.last = active;
        }
    }
    effects.draw_check = true;
    effects.mousemove = true;
    effects.redraw = true;
    Some(sel)
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FsMenu {
    pub bookmarks: Vec<String>,
    pub recent: Vec<String>,
}

pub fn bookmark_select_exec(
    sfile: &mut SpaceFile,
    dir: &str,
    effects: &mut Effects,
) -> i32 {
    let Some(params) = &mut sfile.params else {
        return OPERATOR_CANCELLED;
    };
    params.dir = normalize_dir(dir);
    effects.change_dir = true;
    effects.notifiers.push("NC_SPACE|ND_SPACE_FILE_LIST");
    OPERATOR_FINISHED
}

pub fn bookmark_add_exec(
    sfile: &SpaceFile,
    menu: &mut FsMenu,
    effects: &mut Effects,
) -> i32 {
    let Some(params) = &sfile.params else {
        return OPERATOR_CANCELLED;
    };
    if !params.dir.is_empty() {
        if menu.bookmarks.contains(&params.dir) {
            effects.reports.push((
                "info", format!("Already bookmarked: \"{}\"", params.dir)));
            return OPERATOR_CANCELLED;
        }
        menu.bookmarks.push(params.dir.clone());
        effects.write_bookmarks = true;
    }
    OPERATOR_FINISHED
}

pub fn bookmark_delete_exec(
    sfile: &SpaceFile,
    menu: &mut FsMenu,
    index_prop: Option<i32>,
    effects: &mut Effects,
) -> i32 {
    let index = index_prop.unwrap_or(sfile.bookmarknr);
    if index > -1 && (index as usize) < menu.bookmarks.len() {
        menu.bookmarks.remove(index as usize);
        effects.write_bookmarks = true;
    }
    OPERATOR_FINISHED
}

pub fn bookmark_cleanup_exec(
    menu: &mut FsMenu,
    is_dir: impl Fn(&str) -> bool,
    effects: &mut Effects,
) -> i32 {
    let before = menu.bookmarks.len();
    menu.bookmarks.retain(|p| is_dir(p));
    if menu.bookmarks.len() != before {
        effects.write_bookmarks = true;
    }
    OPERATOR_FINISHED
}

pub const FILE_BOOKMARK_MOVE_TOP: i32 = -2;
pub const FILE_BOOKMARK_MOVE_UP: i32 = -1;
pub const FILE_BOOKMARK_MOVE_DOWN: i32 = 1;
pub const FILE_BOOKMARK_MOVE_BOTTOM: i32 = 2;
pub const BOOKMARK_MOVE_ITEMS: &[(i32, &str, &str, &str)] = &[
    (FILE_BOOKMARK_MOVE_TOP, "TOP", "Top", "Top of the list"),
    (FILE_BOOKMARK_MOVE_UP, "UP", "Up", ""),
    (FILE_BOOKMARK_MOVE_DOWN, "DOWN", "Down", ""),
    (FILE_BOOKMARK_MOVE_BOTTOM, "BOTTOM", "Bottom", "Bottom of the list"),
];

pub fn bookmark_move_exec(
    sfile: &mut SpaceFile,
    menu: &mut FsMenu,
    direction: i32,
    effects: &mut Effects,
) -> i32 {
    let tot = menu.bookmarks.len() as i32;
    let act = sfile.bookmarknr;
    if tot < 2 {
        return OPERATOR_CANCELLED;
    }
    let new_index = match direction {
        FILE_BOOKMARK_MOVE_TOP => 0,
        FILE_BOOKMARK_MOVE_BOTTOM => tot - 1,
        d => (tot + act + d) % tot,
    };
    if new_index == act {
        return OPERATOR_CANCELLED;
    }
    let item = menu.bookmarks.remove(act as usize);
    menu.bookmarks.insert(new_index as usize, item);
    sfile.bookmarknr = new_index;
    effects.write_bookmarks = true;
    OPERATOR_FINISHED
}
pub fn file_bookmark_move_poll(sfile: &SpaceFile, browsing_active: bool) -> bool {
    browsing_active && sfile.bookmarknr != -1
}

pub fn reset_recent_exec(menu: &mut FsMenu, effects: &mut Effects) -> i32 {
    menu.recent.clear();
    effects.write_bookmarks = true;
    OPERATOR_FINISHED
}

/// Highlight from mouse position; true when it changed.
pub fn file_highlight_set(
    sfile: &mut SpaceFile,
    mouse: (i32, i32),
    region_origin: (i32, i32),
    inside: bool,
    layout_index: i32,
) -> bool {
    if !sfile.has_files || !sfile.has_layout || sfile.params.is_none() {
        return false;
    }
    let _ = (mouse, region_origin);
    let numfiles = sfile.numfiles();
    let params = sfile.params.as_mut().unwrap();
    let orig = params.highlight_file;
    params.highlight_file = if inside
        && layout_index >= 0 && layout_index < numfiles
    {
        layout_index
    } else {
        -1
    };
    params.highlight_file != orig
}

pub fn file_column_sort_ui_context_invoke(
    sfile: &mut SpaceFile,
    header_inside: bool,
    column_type: i32,
    effects: &mut Effects,
) -> i32 {
    if header_inside && column_type >= 0 {
        let sort_type =
            sfile.layout.column_sort_types[column_type as usize];
        if let Some(params) = &mut sfile.params {
            if params.sort == sort_type {
                params.flag ^= FILE_SORT_INVERT;
            } else {
                params.sort = sort_type;
                params.flag &= !FILE_SORT_INVERT;
            }
            effects.notifiers.push("NC_SPACE|ND_SPACE_FILE_PARAMS");
        }
    }
    OPERATOR_PASS_THROUGH
}

pub fn file_operator_poll(sfile: &SpaceFile, browsing_active: bool) -> bool {
    browsing_active && sfile.has_operator
}
pub fn file_cancel_exec(sfile: &mut SpaceFile, effects: &mut Effects) -> i32 {
    sfile.has_operator = false;
    effects.fileselect_event = Some("EVT_FILESELECT_CANCEL");
    OPERATOR_FINISHED
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct OperatorProps {
    pub relative_path: Option<bool>,
    pub filename: Option<String>,
    pub directory: Option<String>,
    pub filepath: Option<String>,
    pub files: Option<Vec<String>>,
    pub dirs: Option<Vec<String>>,
    pub updated: Vec<&'static str>,
}

fn set_prop(
    slot: &mut Option<String>,
    value: &str,
    name: &'static str,
    updated: &mut Vec<&'static str>,
) {
    if let Some(old) = slot {
        if old != value {
            updated.push(name);
        }
        *old = value.to_string();
    }
}

/// Push space state into the invoking operator's properties; returns
/// the full filepath.
pub fn file_sfile_to_operator_ex(
    sfile: &SpaceFile,
    op: &mut OperatorProps,
) -> String {
    let Some(params) = &sfile.params else { return String::new() };
    let mut dir = normalize_dir(&params.dir);
    let mut filepath = if !params.file.is_empty() {
        join_dir(&params.dir, &params.file)
    } else {
        dir.clone()
    };
    if op.relative_path == Some(true) && !sfile.blendfile_path.is_empty() {
        let base = split_dir_file(&sfile.blendfile_path).0;
        let rel = |p: &str| {
            p.strip_prefix(&base)
                .map(|r| format!("//{r}"))
                .unwrap_or_else(|| p.to_string())
        };
        filepath = rel(&filepath);
        dir = rel(&dir);
    }
    let mut updated = Vec::new();
    set_prop(&mut op.filename, &params.file, "filename", &mut updated);
    set_prop(&mut op.directory, &dir, "directory", &mut updated);
    set_prop(&mut op.filepath, &filepath, "filepath", &mut updated);
    op.updated = updated;
    if op.files.is_some() {
        let mut files: Vec<String> = sfile.entries.iter()
            .filter(|e| e.selection != 0
                && e.typeflag & FILE_TYPE_DIR == 0
                && e.redirection_path.is_none())
            .map(|e| e.relpath.clone()).collect();
        if files.is_empty() {
            files.push(params.file.clone());
        }
        op.files = Some(files);
    }
    if op.dirs.is_some() {
        let mut dirs: Vec<String> = sfile.entries.iter()
            .filter(|e| e.selection != 0 && e.typeflag & FILE_TYPE_DIR != 0)
            .map(|e| e.relpath.clone()).collect();
        if dirs.is_empty() {
            dirs.push(params.dir.clone());
        }
        op.dirs = Some(dirs);
    }
    filepath
}

pub fn file_operator_to_sfile(sfile: &mut SpaceFile, op: &OperatorProps) {
    let Some(params) = &mut sfile.params else { return };
    if let Some(filepath) = &op.filepath {
        let (dir, file) = split_dir_file(filepath);
        params.dir = dir;
        params.file = file;
    } else {
        if let Some(filename) = &op.filename {
            params.file = filename.clone();
        }
        if let Some(directory) = &op.directory {
            params.dir = directory.clone();
        }
    }
}

pub fn file_sfile_filepath_set(
    sfile: &mut SpaceFile,
    filepath: &str,
    is_dir: bool,
) {
    let Some(params) = &mut sfile.params else { return };
    if is_dir {
        params.dir = filepath.to_string();
    } else if params.flag & FILE_DIRSEL_ONLY == 0 {
        let (dir, file) = split_dir_file(filepath);
        params.dir = dir;
        params.file = file;
    } else {
        params.dir = split_dir_file(filepath).0;
    }
}

/// Run the invoking operator's check callback round-trip.
pub fn file_draw_check_ex(
    sfile: &mut SpaceFile,
    op: &mut OperatorProps,
    is_file_space: bool,
    check_changed: bool,
    effects: &mut Effects,
) {
    if !is_file_space || !sfile.has_operator {
        return;
    }
    file_sfile_to_operator_ex(sfile, op);
    if check_changed {
        file_operator_to_sfile(sfile, op);
        effects.redraw = true;
    }
}
pub fn file_draw_check_exists(
    sfile: &SpaceFile,
    filepath_is_file: bool,
) -> bool {
    sfile.has_operator
        && sfile.params.as_ref()
            .map_or(false, |p| p.flag & FILE_CHECK_EXISTING != 0)
        && filepath_is_file
}

pub const FILE_EXTERNAL_OPERATION_OPEN: i32 = 1;
pub const FILE_EXTERNAL_OPERATION_FOLDER_OPEN: i32 = 2;
pub const FILE_EXTERNAL_OPERATION_EDIT: i32 = 3;
pub const FILE_EXTERNAL_OPERATION_NEW: i32 = 4;
pub const FILE_EXTERNAL_OPERATION_FIND: i32 = 5;
pub const FILE_EXTERNAL_OPERATION_SHOW: i32 = 6;
pub const FILE_EXTERNAL_OPERATION_PLAY: i32 = 7;
pub const FILE_EXTERNAL_OPERATION_BROWSE: i32 = 8;
pub const FILE_EXTERNAL_OPERATION_PREVIEW: i32 = 9;
pub const FILE_EXTERNAL_OPERATION_PRINT: i32 = 10;
pub const FILE_EXTERNAL_OPERATION_INSTALL: i32 = 11;
pub const FILE_EXTERNAL_OPERATION_RUNAS: i32 = 12;
pub const FILE_EXTERNAL_OPERATION_PROPERTIES: i32 = 13;
pub const FILE_EXTERNAL_OPERATION_FOLDER_FIND: i32 = 14;
pub const FILE_EXTERNAL_OPERATION_FOLDER_CMD: i32 = 15;
pub const FILE_EXTERNAL_OPERATION_ITEMS: &[(i32, &str, &str, &str)] = &[
    (1, "OPEN", "Open", "Open the file"),
    (2, "FOLDER_OPEN", "Open Folder", "Open the folder"),
    (3, "EDIT", "Edit", "Edit the file"),
    (4, "NEW", "New", "Create a new file of this type"),
    (5, "FIND", "Find File", "Search for files of this type"),
    (6, "SHOW", "Show", "Show this file"),
    (7, "PLAY", "Play", "Play this file"),
    (8, "BROWSE", "Browse", "Browse this file"),
    (9, "PREVIEW", "Preview", "Preview this file"),
    (10, "PRINT", "Print", "Print this file"),
    (11, "INSTALL", "Install", "Install this file"),
    (12, "RUNAS", "Run As User", "Run as specific user"),
    (13, "PROPERTIES", "Properties", "Show OS Properties for this item"),
    (14, "FOLDER_FIND", "Find in Folder", "Search for items in this folder"),
    (15, "CMD", "Command Prompt Here", "Open a command prompt here"),
];

fn single_selected(sfile: &SpaceFile) -> Option<&Entry> {
    let mut found = None;
    let mut count = 0;
    for e in &sfile.entries {
        if e.selection != 0 {
            found = Some(e);
            count += 1;
        }
    }
    if count == 1 { found } else { None }
}

/// External operation: resolves the target path; execution is an effect.
pub fn file_external_operation_exec(
    sfile: &SpaceFile,
    operation: i32,
    root: &str,
    browsing_active: bool,
    effects: &mut Effects,
) -> Option<(String, i32)> {
    if !browsing_active || sfile.params.is_none() || sfile.is_library {
        return None;
    }
    let entry = single_selected(sfile)?;
    let path = if entry.typeflag & FILE_TYPE_DIR == 0
        && operation == FILE_EXTERNAL_OPERATION_FOLDER_OPEN
    {
        root.to_string()
    } else {
        join_dir(root, &entry.relpath)
    };
    let _ = effects;
    Some((path, operation))
}
pub fn file_external_operation_description(operation: i32) -> &'static str {
    FILE_EXTERNAL_OPERATION_ITEMS.iter()
        .find(|(v, ..)| *v == operation)
        .map_or("", |item| item.3)
}

/// Menu items for the external-operations menu (non-Windows subset is
/// open/open-folder only).
pub fn file_os_operations_menu_items(
    sfile: &SpaceFile,
    windows: bool,
    supported: impl Fn(i32) -> bool,
) -> Vec<i32> {
    if sfile.is_library {
        return Vec::new();
    }
    let Some(entry) = single_selected(sfile) else {
        return Vec::new();
    };
    let ops: &[i32] = if entry.typeflag & FILE_TYPE_DIR != 0 {
        &[FILE_EXTERNAL_OPERATION_FOLDER_OPEN,
          FILE_EXTERNAL_OPERATION_FOLDER_CMD,
          FILE_EXTERNAL_OPERATION_PROPERTIES]
    } else {
        &[FILE_EXTERNAL_OPERATION_OPEN, FILE_EXTERNAL_OPERATION_EDIT,
          FILE_EXTERNAL_OPERATION_NEW, FILE_EXTERNAL_OPERATION_FIND,
          FILE_EXTERNAL_OPERATION_SHOW, FILE_EXTERNAL_OPERATION_PLAY,
          FILE_EXTERNAL_OPERATION_BROWSE, FILE_EXTERNAL_OPERATION_PREVIEW,
          FILE_EXTERNAL_OPERATION_PRINT, FILE_EXTERNAL_OPERATION_INSTALL,
          FILE_EXTERNAL_OPERATION_RUNAS,
          FILE_EXTERNAL_OPERATION_FOLDER_OPEN,
          FILE_EXTERNAL_OPERATION_FOLDER_CMD,
          FILE_EXTERNAL_OPERATION_PROPERTIES]
    };
    ops.iter().copied().filter(|op| {
        if windows {
            supported(*op)
        } else {
            *op == FILE_EXTERNAL_OPERATION_OPEN
                || *op == FILE_EXTERNAL_OPERATION_FOLDER_OPEN
        }
    }).collect()
}
pub fn file_os_operations_menu_poll(
    sfile: &SpaceFile,
    browsing_active: bool,
) -> Result<(), &'static str> {
    if !browsing_active || sfile.params.is_none() || sfile.is_library {
        return Err("");
    }
    let count = sfile.entries.iter().filter(|e| e.selection != 0).count();
    match count {
        1 => Ok(()),
        0 => Err("No items are selected"),
        _ => Err("More than one item is selected"),
    }
}
pub const EXTERNAL_OPERATIONS_MENU: (&str, &str) =
    ("FILEBROWSER_MT_operations_menu", "External");

/// Execute: enter a directory, or finish the invoking operator.
pub fn file_execute(
    sfile: &mut SpaceFile,
    menu: &mut FsMenu,
    dir_exists: bool,
    effects: &mut Effects,
) -> bool {
    let Some(params) = &sfile.params else { return false };
    let active = params.active_file;
    let entry = if active >= 0 && (active as usize) < sfile.entries.len() {
        Some(sfile.entries[active as usize].clone())
    } else {
        None
    };
    if let Some(entry) = &entry {
        if let Some(redir) = &entry.redirection_path {
            let (dir, file) = split_dir_file(redir);
            if let Some(p) = &mut sfile.params {
                p.dir = dir;
                p.file = file.clone();
            }
            if active >= 0 {
                sfile.entries[active as usize].relpath = file;
            }
        }
    }
    let entry = if active >= 0 && (active as usize) < sfile.entries.len() {
        Some(sfile.entries[active as usize].clone())
    } else {
        None
    };
    if let Some(entry) = entry.filter(|e| e.typeflag & FILE_TYPE_DIR != 0) {
        if entry.relpath.is_empty() {
            return false;
        }
        if let Some(p) = &mut sfile.params {
            if entry.is_parent() {
                if let Some(parent) = parent_dir(&p.dir.clone()) {
                    p.dir = parent;
                }
            } else {
                p.dir = normalize_dir(&join_dir(&p.dir.clone(),
                                                &entry.relpath));
            }
        }
        effects.change_dir = true;
    } else if sfile.has_operator {
        sfile.has_operator = false;
        let dir = sfile.params.as_ref().map_or(String::new(), |p| p.dir.clone());
        if dir_exists && !menu.recent.contains(&dir) {
            menu.recent.insert(0, dir);
        }
        effects.write_bookmarks = true;
        effects.fileselect_event = Some("EVT_FILESELECT_EXEC");
    }
    true
}
pub fn file_execute_description(sfile: &SpaceFile) -> String {
    if sfile.has_operator {
        sfile.operator_description.clone()
    } else {
        String::new()
    }
}
pub fn file_execute_mouse_invoke(
    sfile: &mut SpaceFile,
    menu: &mut FsMenu,
    inside: bool,
    hovered_sel: FileSelection,
    dir_exists: bool,
    effects: &mut Effects,
) -> i32 {
    if !inside {
        return OPERATOR_CANCELLED | OPERATOR_PASS_THROUGH;
    }
    let ret = file_select(sfile, hovered_sel, FileSelType::Add, false,
                          false, false, effects);
    if ret == FileSelect::Nothing {
        return OPERATOR_CANCELLED;
    }
    if !file_execute(sfile, menu, dir_exists, effects) {
        return OPERATOR_CANCELLED;
    }
    OPERATOR_FINISHED
}

pub fn file_refresh_exec(effects: &mut Effects) -> i32 {
    effects.clear_list = true;
    effects.notifiers.push("NC_SPACE|ND_SPACE_FILE_LIST");
    OPERATOR_FINISHED
}
pub fn file_parent_exec(sfile: &mut SpaceFile, effects: &mut Effects) -> i32 {
    if let Some(params) = &mut sfile.params {
        if let Some(parent) = parent_dir(&params.dir.clone()) {
            params.dir = normalize_dir(&parent);
            effects.change_dir = true;
            if params.recursion_level > 1 {
                params.recursion_level = 0;
            }
            effects.notifiers.push("NC_SPACE|ND_SPACE_FILE_LIST");
        }
    }
    OPERATOR_FINISHED
}
pub fn file_previous_exec(sfile: &mut SpaceFile, effects: &mut Effects) -> i32 {
    if let Some(params) = &mut sfile.params {
        let cur = params.dir.clone();
        sfile.folders_next.push(cur);
        if let Some(prev) = sfile.folders_prev.pop() {
            params.dir = prev.clone();
            sfile.folders_next.push(prev);
        }
        effects.change_dir = true;
    }
    effects.notifiers.push("NC_SPACE|ND_SPACE_FILE_LIST");
    OPERATOR_FINISHED
}
pub fn file_next_exec(sfile: &mut SpaceFile, effects: &mut Effects) -> i32 {
    if let Some(params) = &mut sfile.params {
        let cur = params.dir.clone();
        sfile.folders_prev.push(cur);
        if let Some(next) = sfile.folders_next.pop() {
            params.dir = next.clone();
            sfile.folders_prev.push(next);
        }
        effects.change_dir = true;
    }
    effects.notifiers.push("NC_SPACE|ND_SPACE_FILE_LIST");
    OPERATOR_FINISHED
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SmoothScrollInputs {
    pub timer_matches: bool,
    pub numfiles: i32,
    pub numfiles_layout: i32,
    pub first_visible: i32,
    pub tot_min: f32,
    pub tot_max: f32,
    pub cur_min: f32,
    pub cur_max: f32,
    pub list_ready: bool,
}
#[derive(Clone, Debug, PartialEq)]
pub enum SmoothScrollAction {
    PassThrough,
    Finished { clear_timer: bool, clear_rename: bool },
    Pan { deltax: i32, deltay: i32 },
}
pub fn file_smoothscroll_invoke(
    sfile: &mut SpaceFile,
    input: &SmoothScrollInputs,
) -> SmoothScrollAction {
    if !sfile.has_smoothscroll_timer || !input.timer_matches {
        return SmoothScrollAction::PassThrough;
    }
    let rename_flag = sfile.params.as_ref().map_or(0, |p| p.rename_flag);
    let mut edit_idx = -1;
    for (i, e) in sfile.entries.iter().enumerate() {
        if e.selection & (FILE_SEL_EDITING | FILE_SEL_HIGHLIGHTED) != 0 {
            edit_idx = i as i32;
            break;
        }
    }
    if edit_idx == -1 {
        return SmoothScrollAction::PassThrough;
    }
    let horizontal = sfile.layout.flag & FILE_LAYOUT_HOR != 0;
    let block = if horizontal {
        sfile.layout.rows.max(1)
    } else {
        sfile.layout.flow_columns.max(1)
    };
    if sfile.scroll_offset == 0 {
        sfile.scroll_offset = (edit_idx / block) * block;
    }
    let last_visible = input.first_visible + input.numfiles_layout + 1;
    let middle = ((input.first_visible + last_visible) / 2
        - if horizontal { 0 } else { block }).max(0);
    let min_middle = input.numfiles_layout / 2;
    let max_middle = ((input.numfiles / block) * block
        + if input.numfiles % block != 0 { block } else { 0 })
        - input.numfiles_layout / 2;
    let centered = (middle / block - sfile.scroll_offset / block).abs() == 0;
    let full_start = sfile.scroll_offset < min_middle
        && input.cur_min - input.tot_min < 1.0
        && middle - min_middle < block;
    let full_end = sfile.scroll_offset > max_middle
        && input.tot_max - input.cur_max < 1.0
        && max_middle - middle < block;
    if input.list_ready && (centered || full_start || full_end) {
        return SmoothScrollAction::Finished {
            clear_timer: true,
            clear_rename: rename_flag
                & FILE_PARAMS_RENAME_POSTSCROLL_ACTIVE != 0,
        };
    }
    let diff = sfile.scroll_offset / block - middle / block;
    let tile = if horizontal {
        sfile.layout.tile_w + 2 * sfile.layout.tile_border_x
    } else {
        sfile.layout.tile_h + 2 * sfile.layout.tile_border_y
    };
    let delta = (diff.abs() * tile / 15).max(2);
    let (deltax, deltay) = if diff < 0 {
        if horizontal { (-delta, 0) } else { (0, delta) }
    } else if horizontal {
        (delta, 0)
    } else {
        (0, -delta)
    };
    SmoothScrollAction::Pan { deltax, deltay }
}

pub fn filepath_drop_exec(
    sfile: &mut SpaceFile,
    filepath: &str,
    exists: bool,
    is_dir: bool,
    effects: &mut Effects,
) -> i32 {
    if !exists {
        effects.reports.push(("error", "File does not exist".into()));
        return OPERATOR_CANCELLED;
    }
    file_sfile_filepath_set(sfile, filepath, is_dir);
    if sfile.has_operator {
        effects.draw_check = true;
    }
    effects.notifiers.push("NC_SPACE|ND_SPACE_FILE_PARAMS");
    OPERATOR_FINISHED
}

pub fn new_folder_path(
    parent: &str,
    exists: impl Fn(&str) -> bool,
) -> Option<(String, String)> {
    let mut name = "New Folder".to_string();
    let mut full = join_dir(parent, &name);
    let mut i = 1;
    let mut len = 0usize;
    while exists(&full) && len < FILE_MAXFILE {
        name = format!("New Folder({i})");
        len = name.len();
        full = join_dir(parent, &name);
        i += 1;
    }
    (len < FILE_MAXFILE).then_some((full, name))
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DirectoryNewProps {
    pub directory: String,
    pub open: bool,
    pub confirm: bool,
}
pub fn file_directory_new_exec(
    sfile: &mut SpaceFile,
    props: &DirectoryNewProps,
    exists: impl Fn(&str) -> bool,
    create_ok: bool,
    errno_message: Option<&str>,
    effects: &mut Effects,
) -> i32 {
    let Some(params) = &sfile.params else {
        effects.reports.push(("warning", "No parent directory given".into()));
        return OPERATOR_CANCELLED;
    };
    let parent = params.dir.clone();
    let (dirpath, dirname) = if props.directory.is_empty() {
        match new_folder_path(&parent, &exists) {
            Some(pair) => pair,
            None => {
                effects.reports.push((
                    "error", "Could not create new folder name".into()));
                return OPERATOR_CANCELLED;
            }
        }
    } else {
        let safe = props.directory.chars()
            .map(|c| if matches!(c, ':' | '*' | '?' | '"' | '<' | '>' | '|') {
                '_'
            } else {
                c
            }).collect::<String>();
        if safe != props.directory {
            effects.reports.push(("warning", format!(
                "'{}' given path is OS-invalid, creating '{}' path instead",
                props.directory, safe)));
        }
        let name = split_dir_file(&safe).1;
        (safe, name)
    };
    if !create_ok || !exists(&dirpath) {
        effects.reports.push(("error", format!(
            "Could not create new folder: {}",
            errno_message.unwrap_or("unknown error"))));
        return OPERATOR_CANCELLED;
    }
    if let Some(params) = &mut sfile.params {
        if !props.open {
            params.renamefile = dirname;
            params.rename_flag = FILE_PARAMS_RENAME_PENDING;
        }
    }
    effects.clear_list = true;
    if props.open {
        if let Some(params) = &mut sfile.params {
            params.dir = dirpath;
        }
        effects.change_dir = true;
    }
    effects.notifiers.push("NC_SPACE|ND_SPACE_FILE_LIST");
    OPERATOR_FINISHED
}

pub fn file_expand_directory(
    dir: &str,
    blendfile_path: &str,
    home_dir: Option<&str>,
    root_fallback: &str,
) -> String {
    if dir.is_empty() {
        return root_fallback.to_string();
    }
    if let Some(rest) = dir.strip_prefix("//") {
        if blendfile_path.is_empty() {
            return root_fallback.to_string();
        }
        let base = split_dir_file(blendfile_path).0;
        return join_dir(&base, rest);
    }
    if let Some(rest) = dir.strip_prefix('~') {
        return match home_dir {
            Some(home) => join_dir(home, rest.trim_start_matches('/')),
            None => root_fallback.to_string(),
        };
    }
    dir.to_string()
}

pub fn can_create_dir_from_user_input(
    dir: &str,
    is_abs: bool,
    parent_until_exists: bool,
) -> bool {
    let _ = dir;
    is_abs && parent_until_exists
}

#[derive(Clone, Debug, PartialEq)]
pub enum DirectoryEnterAction {
    ChangeDir,
    Unchanged,
    PromptCreate { directory: String },
    RestoreLast(String),
}
pub fn file_directory_enter_handle(
    sfile: &mut SpaceFile,
    expanded_dir: String,
    is_dir: bool,
    is_file: bool,
    library_explode: Option<(String, Option<String>, Option<String>)>,
    can_create: bool,
    effects: &mut Effects,
) -> DirectoryEnterAction {
    let Some(params) = &mut sfile.params else {
        return DirectoryEnterAction::Unchanged;
    };
    let old_dir = params.dir.clone();
    params.dir = expanded_dir;
    if !is_dir {
        if is_file {
            let (dir, file) = split_dir_file(&params.dir.clone());
            params.dir = dir;
            params.file = file;
        } else if let Some((mut tdir, group, name)) = library_explode {
            if let Some(group) = group {
                tdir = join_dir(&tdir, &group);
            }
            params.dir = tdir;
            params.file = name.unwrap_or_default();
        }
    }
    params.dir = normalize_dir(&params.dir.clone());
    let now_dir = is_dir || is_file;
    if now_dir {
        if params.dir != old_dir {
            effects.change_dir = true;
            effects.notifiers.push("NC_SPACE|ND_SPACE_FILE_LIST");
            return DirectoryEnterAction::ChangeDir;
        }
        effects.notifiers.push("NC_SPACE|ND_SPACE_FILE_LIST");
        return DirectoryEnterAction::Unchanged;
    }
    if !can_create {
        if let Some(last) = sfile.folders_prev.last().cloned() {
            if let Some(params) = &mut sfile.params {
                params.dir = last.clone();
            }
            effects.notifiers.push("NC_SPACE|ND_SPACE_FILE_LIST");
            return DirectoryEnterAction::RestoreLast(last);
        }
    }
    let wanted = sfile.params.as_ref().map_or(String::new(), |p| p.dir.clone());
    if let Some(last) = sfile.folders_prev.last().cloned() {
        if let Some(params) = &mut sfile.params {
            params.dir = last;
        }
    }
    effects.notifiers.push("NC_SPACE|ND_SPACE_FILE_LIST");
    DirectoryEnterAction::PromptCreate { directory: wanted }
}

pub fn make_safe_filename(name: &str, allow_tokens: bool) -> String {
    name.chars().map(|c| {
        let bad = matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<'
                           | '>' | '|')
            || (!allow_tokens && matches!(c, '#' | '{' | '}'));
        if bad { '_' } else { c }
    }).collect()
}

/// Filename entry: pattern match first, then make the name safe.
pub fn file_filename_enter_handle(
    sfile: &mut SpaceFile,
    matches: i32,
    matched_file: &str,
    matched_is_dir: bool,
    effects: &mut Effects,
) {
    let Some(params) = &mut sfile.params else { return };
    let allow_tokens = params.flag & FILE_PATH_TOKENS_ALLOW != 0;
    params.file = make_safe_filename(&params.file.clone(), allow_tokens);
    if matches != 0 {
        params.file = matched_file.to_string();
        effects.notifiers.push("NC_SPACE|ND_SPACE_FILE_PARAMS");
        if matches == 1 && matched_is_dir {
            let filepath = join_dir(&params.dir.clone(), matched_file);
            params.dir = normalize_dir(&filepath);
            params.file = String::new();
            effects.change_dir = true;
            effects.notifiers.push("NC_SPACE|ND_SPACE_FILE_PARAMS");
        } else if matches > 1 {
            effects.draw_check = true;
        }
    }
}

pub fn file_hidedot_exec(sfile: &mut SpaceFile, effects: &mut Effects) -> i32 {
    if let Some(params) = &mut sfile.params {
        params.flag ^= FILE_HIDE_DOT;
        effects.clear_list = true;
        effects.notifiers.push("NC_SPACE|ND_SPACE_FILE_LIST");
    }
    OPERATOR_FINISHED
}
pub fn file_filenum_poll(sfile: &SpaceFile, browsing_active: bool) -> bool {
    browsing_active && sfile.params.as_ref()
        .map_or(false, |p| p.flag & FILE_CHECK_EXISTING != 0)
}

/// Adjust the trailing number in a filename, shrinking the digit count
/// when crossing a power of ten downwards.
pub fn filenum_newname(filename: &str, add: i32) -> String {
    let bytes = filename.as_bytes();
    let mut end = bytes.len();
    // Skip a single extension dot segment when finding digits.
    let mut digit_end = end;
    while digit_end > 0 && !bytes[digit_end - 1].is_ascii_digit() {
        digit_end -= 1;
    }
    if digit_end == 0 {
        return format!("{filename}{}", add.max(0));
    }
    let mut digit_start = digit_end;
    while digit_start > 0 && bytes[digit_start - 1].is_ascii_digit() {
        digit_start -= 1;
    }
    end = digit_end;
    let head = &filename[..digit_start];
    let tail = &filename[end..];
    let mut digits = (digit_end - digit_start) as u32;
    let mut pic: i64 = filename[digit_start..digit_end].parse().unwrap_or(0);
    if add < 0 && digits > 0 {
        let mut exp = 1i64;
        for _ in 1..digits {
            exp *= 10;
        }
        if pic >= exp && pic + add as i64 < exp {
            digits -= 1;
        }
    }
    pic = (pic + add as i64).max(0);
    format!("{head}{pic:0width$}{tail}", width = digits as usize)
}
pub fn file_filenum_exec(
    sfile: &mut SpaceFile,
    increment: i32,
    effects: &mut Effects,
) -> i32 {
    if increment != 0 {
        if let Some(params) = &mut sfile.params {
            params.file = filenum_newname(&params.file.clone(), increment);
            effects.redraw = true;
            effects.draw_check = true;
        }
    }
    OPERATOR_FINISHED
}

pub fn file_rename_state_activate(
    sfile: &mut SpaceFile,
    file_idx: i32,
    require_selected: bool,
) {
    if file_idx < 0 || file_idx >= sfile.numfiles() {
        return;
    }
    let selected = sfile.entry_select_get(file_idx, FileCheckType::All)
        & FILE_SEL_SELECTED != 0;
    if !require_selected || selected {
        sfile.entry_select_set(file_idx, FileSelType::Add, FILE_SEL_EDITING,
                               FileCheckType::All);
        let relpath = sfile.entries[file_idx as usize].relpath.clone();
        if let Some(params) = &mut sfile.params {
            params.renamefile = relpath;
            params.rename_flag = FILE_PARAMS_RENAME_ACTIVE;
        }
    }
}
pub fn file_rename_exec(sfile: &mut SpaceFile, effects: &mut Effects) -> i32 {
    if let Some(params) = &sfile.params {
        let active = params.active_file;
        file_rename_state_activate(sfile, active, false);
        effects.redraw = true;
    }
    OPERATOR_FINISHED
}

pub fn file_delete_poll(sfile: &SpaceFile, browsing_active: bool) -> bool {
    browsing_active && sfile.params.is_some() && !sfile.is_library
        && sfile.entries.iter().any(|e| e.selection != 0)
}
/// Selected paths to move to trash, plus error reporting.
pub fn file_delete_exec(
    sfile: &SpaceFile,
    root: &str,
    delete_results: &[bool],
    error_message: Option<&str>,
    errno_message: Option<&str>,
    effects: &mut Effects,
) -> Vec<String> {
    let selected: Vec<String> = sfile.entries.iter()
        .filter(|e| e.selection != 0)
        .map(|e| join_dir(root, &e.relpath)).collect();
    let report_error = delete_results.iter().any(|ok| !ok);
    if report_error {
        let errno = errno_message.unwrap_or("unknown error");
        let msg = match error_message {
            Some(m) => format!(
                "Could not delete file or directory: {m}, {errno}"),
            None => format!(
                "Could not delete file or directory: {errno}"),
        };
        effects.reports.push(("error", msg));
    }
    effects.clear_list = true;
    effects.notifiers.push("NC_SPACE|ND_SPACE_FILE_LIST");
    selected
}
pub const DELETE_CONFIRM: (&str, &str) = ("Delete selected files?", "Delete");

pub fn file_start_filter_exec(
    sfile: &SpaceFile,
) -> Option<(&'static str, &'static str)> {
    let region = if sfile.browse_mode == FILE_BROWSE_MODE_FILES {
        "RGN_TYPE_UI"
    } else {
        "RGN_TYPE_HEADER"
    };
    Some((region, "filter_search"))
}
pub fn file_edit_directory_path_exec() -> &'static str { "directory" }
/// No macro operators are defined upstream yet.
pub fn ed_operatormacros_file() -> Vec<&'static str> { Vec::new() }

#[derive(Clone, Debug, PartialEq)]
pub struct OperatorDef {
    pub idname: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub poll: &'static str,
    pub flag: i32,
    pub props: Vec<PropDef>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct PropDef {
    pub name: &'static str,
    pub kind: &'static str,
    pub label: &'static str,
    pub default: &'static str,
    pub range: Option<(i32, i32)>,
    pub skip_save: bool,
    pub hidden: bool,
}
fn prop(name: &'static str, kind: &'static str, label: &'static str)
    -> PropDef
{
    PropDef { name, kind, label, default: "", range: None,
              skip_save: true, hidden: false }
}
fn op(idname: &'static str, name: &'static str, description: &'static str,
      poll: &'static str) -> OperatorDef {
    OperatorDef { idname, name, description, poll, flag: 0, props: Vec::new() }
}

pub fn operator_definitions() -> Vec<OperatorDef> {
    let mut ops = Vec::new();
    let mut o = op("FILE_OT_select_box", "Box Select",
        "Activate/select the file(s) contained in the border",
        "ED_operator_file_active");
    o.props = vec![prop("mode", "enum", "Mode")];
    ops.push(o);
    let mut o = op("FILE_OT_select", "Select",
        "Handle mouse clicks to select and activate items",
        "ED_operator_region_file_active");
    o.props = vec![
        prop("extend", "bool", "Extend"),
        prop("fill", "bool", "Fill"),
        PropDef { default: "true", ..prop("open", "bool", "Open") },
        prop("deselect_all", "bool", "Deselect On Nothing"),
        prop("only_activate_if_selected", "bool",
             "Only Activate if Selected"),
        PropDef { hidden: true, ..prop("pass_through", "bool", "Pass Through") },
    ];
    ops.push(o);
    let mut o = op("FILE_OT_select_walk", "Walk Select/Deselect File",
        "Select/Deselect files by walking through them",
        "ED_operator_file_active");
    o.props = vec![prop("direction", "enum", "Direction"),
                   prop("extend", "bool", "Extend"),
                   prop("fill", "bool", "Fill")];
    ops.push(o);
    let mut o = op("FILE_OT_select_all", "(De)select All Files",
        "Select or deselect all files", "ED_operator_file_active");
    o.props = vec![prop("action", "enum", "Action")];
    ops.push(o);
    ops.push(op("FILE_OT_view_selected", "Frame Selected",
        "Scroll the selected files into view", "ED_operator_file_active"));
    let mut o = op("FILE_OT_select_bookmark", "Select Directory",
        "Select a bookmarked directory", "ED_operator_file_browsing_active");
    o.props = vec![PropDef { range: Some((0, FILE_MAXDIR as i32)),
                             ..prop("dir", "string", "Directory") }];
    ops.push(o);
    ops.push(op("FILE_OT_bookmark_add", "Add Bookmark",
        "Add a bookmark for the selected/active directory",
        "ED_operator_file_browsing_active"));
    let mut o = op("FILE_OT_bookmark_delete", "Delete Bookmark",
        "Delete selected bookmark", "ED_operator_file_browsing_active");
    o.props = vec![PropDef { default: "-1", range: Some((-1, 20000)),
                             ..prop("index", "int", "Index") }];
    ops.push(o);
    ops.push(op("FILE_OT_bookmark_cleanup", "Cleanup Bookmarks",
        "Delete all invalid bookmarks", "ED_operator_file_browsing_active"));
    let mut o = op("FILE_OT_bookmark_move", "Move Bookmark",
        "Move the active bookmark up/down in the list",
        "file_bookmark_move_poll");
    o.flag = OPTYPE_REGISTER;
    o.props = vec![prop("direction", "enum", "Direction")];
    ops.push(o);
    ops.push(op("FILE_OT_reset_recent", "Reset Recent",
        "Reset recent files", "ED_operator_file_browsing_active"));
    ops.push(op("FILE_OT_highlight", "Highlight File",
        "Highlight selected file(s)", "ED_operator_file_active"));
    let mut o = op("FILE_OT_sort_column_ui_context", "Sort from Column",
        "Change sorting to use column under cursor",
        "ED_operator_file_active");
    o.flag = OPTYPE_INTERNAL;
    ops.push(o);
    ops.push(op("FILE_OT_cancel", "Cancel File Operation",
        "Cancel file operation", "file_operator_poll"));
    let mut o = op("FILE_OT_external_operation", "External File Operation",
        "Perform external operation on a file or folder", "");
    o.flag = OPTYPE_REGISTER;
    o.props = vec![PropDef { default: "OPEN",
                             ..prop("operation", "enum", "Operation") }];
    ops.push(o);
    ops.push(op("FILE_OT_execute", "Execute File Window",
        "Execute selected file", "ED_operator_file_browsing_active"));
    let mut o = op("FILE_OT_mouse_execute", "Execute File",
        "Perform the current execute action for the file under the cursor \
         (e.g. open the file)", "ED_operator_file_browsing_active");
    o.flag = OPTYPE_INTERNAL;
    ops.push(o);
    for (idname, name, desc) in [
        ("FILE_OT_refresh", "Refresh File List", "Refresh the file list"),
        ("FILE_OT_parent", "Parent Directory", "Move to parent directory"),
        ("FILE_OT_previous", "Previous Folder", "Move to previous folder"),
        ("FILE_OT_next", "Next Folder", "Move to next folder"),
    ] {
        ops.push(op(idname, name, desc, "ED_operator_file_browsing_active"));
    }
    ops.push(op("FILE_OT_smoothscroll", "Smooth Scroll",
        "Smooth scroll to make editable file visible",
        "ED_operator_file_active"));
    let mut o = op("FILE_OT_filepath_drop", "File Selector Drop", "",
        "ED_operator_file_browsing_active");
    o.props = vec![PropDef { default: "Path",
                             range: Some((0, FILE_MAX as i32)),
                             ..prop("filepath", "string", "") }];
    ops.push(o);
    let mut o = op("FILE_OT_directory_new", "Create New Directory",
        "Create a new directory", "ED_operator_file_browsing_active");
    o.props = vec![
        PropDef { range: Some((0, FILE_MAX as i32)),
                  ..prop("directory", "string", "Directory") },
        prop("open", "bool", "Open"),
        prop("confirm", "bool", "Confirm"),
    ];
    ops.push(o);
    ops.push(op("FILE_OT_hidedot", "Toggle Hide Dot Files",
        "Toggle hide hidden dot files", "ED_operator_file_browsing_active"));
    let mut o = op("FILE_OT_filenum", "Increment Number in Filename",
        "Increment number in filename", "file_filenum_poll");
    o.props = vec![PropDef { default: "1", range: Some((-100, 100)),
                             skip_save: false,
                             ..prop("increment", "int", "Increment") }];
    ops.push(o);
    ops.push(op("FILE_OT_rename", "Rename File or Directory",
        "Rename file or file directory", "ED_operator_file_browsing_active"));
    ops.push(op("FILE_OT_delete", "Delete Selected Files",
        "Move selected files to the trash or recycle bin",
        "file_delete_poll"));
    ops.push(op("FILE_OT_start_filter", "Filter",
        "Start entering filter text", "ED_operator_file_active"));
    ops.push(op("FILE_OT_edit_directory_path", "Edit Directory Path",
        "Start editing directory field", "ED_operator_file_active"));
    ops
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sfile() -> SpaceFile {
        SpaceFile {
            params: Some(Params { dir: "/home/user/".into(),
                active_file: -1, highlight_file: -1, sel_first: -1,
                sel_last: -1, ..Default::default() }),
            entries: vec![
                Entry { relpath: "..".into(), typeflag: FILE_TYPE_DIR,
                        ..Default::default() },
                Entry { relpath: "a.txt".into(), ..Default::default() },
                Entry { relpath: "b.txt".into(), ..Default::default() },
                Entry { relpath: "sub".into(), typeflag: FILE_TYPE_DIR,
                        ..Default::default() },
            ],
            has_files: true, has_layout: true,
            layout: Layout { flag: FILE_LAYOUT_VER, tile_w: 100,
                tile_h: 20, tile_border_x: 5, tile_border_y: 2,
                rows: 4, flow_columns: 1, ..Default::default() },
            ..Default::default()
        }
    }
    #[test]
    fn operator_table_complete() {
        let ops = operator_definitions();
        assert_eq!(ops.len(), 30);
        assert!(ops.iter().any(|o| o.idname == "FILE_OT_delete"));
        assert!(ops.iter().all(|o| o.idname.starts_with("FILE_OT_")));
    }
    #[test]
    fn select_all_and_walk() {
        let mut s = sfile();
        let mut fx = Effects::default();
        assert_eq!(file_select_all_exec(&mut s, SEL_SELECT, &mut fx),
                   OPERATOR_FINISHED);
        // Files only: the two text files, not directories.
        assert_eq!(s.entries[1].selection & FILE_SEL_SELECTED,
                   FILE_SEL_SELECTED);
        assert_eq!(s.entries[3].selection, 0);
        assert_eq!(s.params.as_ref().unwrap().active_file, 1);
        assert!(file_walk_select_do(
            &mut s, UI_SELECT_WALK_DOWN, false, false, false, &mut fx));
        assert_eq!(s.params.as_ref().unwrap().active_file, 2);
    }
    #[test]
    fn clamp_and_fill() {
        let mut sel = FileSelection { first: -5, last: 2 };
        clamp_to_filelist(4, &mut sel);
        assert_eq!(sel, FileSelection { first: 0, last: 2 });
        let mut sel = FileSelection { first: 9, last: 12 };
        clamp_to_filelist(4, &mut sel);
        assert_eq!(sel, FileSelection { first: -1, last: -1 });
    }
    #[test]
    fn bookmarks_move_and_cleanup() {
        let mut s = sfile();
        s.bookmarknr = 0;
        let mut menu = FsMenu {
            bookmarks: vec!["/a".into(), "/b".into(), "/gone".into()],
            recent: vec!["/r".into()],
        };
        let mut fx = Effects::default();
        assert_eq!(bookmark_move_exec(
            &mut s, &mut menu, FILE_BOOKMARK_MOVE_DOWN, &mut fx),
            OPERATOR_FINISHED);
        assert_eq!(menu.bookmarks[0], "/b");
        bookmark_cleanup_exec(&mut menu, |p| p != "/gone", &mut fx);
        assert_eq!(menu.bookmarks.len(), 2);
        reset_recent_exec(&mut menu, &mut fx);
        assert!(menu.recent.is_empty());
    }
    #[test]
    fn filenum_and_new_folder() {
        assert_eq!(filenum_newname("render0100.png", -1), "render099.png");
        assert_eq!(filenum_newname("render0099.png", 1), "render0100.png");
        assert_eq!(filenum_newname("file1.txt", -5), "file0.txt");
        let (full, name) = new_folder_path("/d", |p| {
            p == "/d/New Folder" || p == "/d/New Folder(1)"
        }).unwrap();
        assert_eq!(name, "New Folder(2)");
        assert_eq!(full, "/d/New Folder(2)");
    }
    #[test]
    fn execute_enters_directory() {
        let mut s = sfile();
        s.params.as_mut().unwrap().active_file = 3;
        let mut menu = FsMenu::default();
        let mut fx = Effects::default();
        assert!(file_execute(&mut s, &mut menu, true, &mut fx));
        assert_eq!(s.params.as_ref().unwrap().dir, "/home/user/sub/");
        assert!(fx.change_dir);
    }
    #[test]
    fn history_navigation() {
        let mut s = sfile();
        s.folders_prev = vec!["/prev/".into()];
        let mut fx = Effects::default();
        file_previous_exec(&mut s, &mut fx);
        assert_eq!(s.params.as_ref().unwrap().dir, "/prev/");
        file_next_exec(&mut s, &mut fx);
        assert_eq!(s.params.as_ref().unwrap().dir, "/home/user/");
    }
}
