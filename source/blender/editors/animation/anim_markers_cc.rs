//! Rust port of `source/blender/editors/animation/anim_markers.cc`.
//! Time-marker model, selection, drawing geometry (as draw commands)
//! and the MARKER_OT_* operator table/logic over stand-ins. Context,
//! region and GPU/text rendering execution are recorded as actions.

pub const ORIGINAL_PATH: &str = "source/blender/editors/animation/anim_markers.cc";
pub const ORIGINAL_LINES: u32 = 2181;
pub const STATUS: &str = "written-partial: bContext/region resolution, GPU+text drawing, modal event loop and camera-binding depsgraph updates (recorded as actions)";

pub const MARKER_NAME_MAX: usize = 64;
pub const SELECT: u32 = 1;

#[derive(Clone, Debug, PartialEq)]
pub struct TimeMarker {
    pub frame: i32,
    pub name: String,
    pub selected: bool,
    /// Bound camera object name, if any.
    pub camera: Option<String>,
}
impl TimeMarker {
    pub fn new(frame: i32, name: impl Into<String>) -> Self {
        Self { frame, name: name.into(), selected: false, camera: None }
    }
}

/// Which list a context yields markers from (`ED_context_get_markers`
/// and sequencer variant): scene markers, or clip markers in the
/// movie-clip editor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarkerOwnerKind {
    Scene,
    MovieClip,
}
#[derive(Clone, Debug, Default)]
pub struct MarkerList {
    pub owner: String,
    pub kind: Option<MarkerOwnerKind>,
    pub markers: Vec<TimeMarker>,
    /// Marker editing locked (scene lock / clip lock).
    pub locked: bool,
}
impl MarkerList {
    pub fn new(owner: impl Into<String>, kind: MarkerOwnerKind) -> Self {
        Self { owner: owner.into(), kind: Some(kind), markers: Vec::new(), locked: false }
    }
    pub fn sort_by_frame(&mut self) {
        self.markers.sort_by_key(|m| m.frame);
    }
    /// `ED_markers_get_minmax`; None when empty.
    pub fn minmax(&self) -> Option<(i32, i32)> {
        let mut it = self.markers.iter().map(|m| m.frame);
        let first = it.next()?;
        Some(it.fold((first, first), |(lo, hi), f| (lo.min(f), hi.max(f))))
    }
    pub fn first_selected(&self) -> Option<&TimeMarker> {
        self.markers.iter().find(|m| m.selected)
    }
    pub fn selected_count(&self) -> usize {
        self.markers.iter().filter(|m| m.selected).count()
    }
    /// `ED_markers_find_nearest_marker`: nearest by frame distance;
    /// ties resolve to the earlier marker, as list scan order does.
    pub fn find_nearest(&self, frame: i32) -> Option<&TimeMarker> {
        self.markers.iter().min_by_key(|m| (m.frame - frame).abs())
    }
    pub fn find_nearest_time(&self, frame: i32) -> Option<i32> {
        self.find_nearest(frame).map(|m| m.frame)
    }
    pub fn at_frame(&self, frame: i32) -> Vec<&TimeMarker> {
        self.markers.iter().filter(|m| m.frame == frame).collect()
    }
    /// Unique name: `F_###` default, suffixed `.001` style on clash.
    pub fn unique_name(&self, base: &str) -> String {
        if !self.markers.iter().any(|m| m.name == base) {
            return base.to_string();
        }
        for i in 1..1000 {
            let cand = format!("{base}.{i:03}");
            if !self.markers.iter().any(|m| m.name == cand) {
                return cand;
            }
        }
        base.to_string()
    }
    pub fn default_name(&self, frame: i32) -> String {
        self.unique_name(&format!("F_{frame:02}"))
    }
}

/// `ED_markers_select_all` actions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectAllAction {
    Select,
    Deselect,
    Invert,
}
pub fn select_all(list: &mut MarkerList, action: SelectAllAction) -> usize {
    let mut changed = 0;
    for m in &mut list.markers {
        let new = match action {
            SelectAllAction::Select => true,
            SelectAllAction::Deselect => false,
            SelectAllAction::Invert => !m.selected,
        };
        if new != m.selected {
            m.selected = new;
            changed += 1;
        }
    }
    changed
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LeftRightMode {
    Left,
    Right,
}
/// `MARKER_OT_select_leftright`: select on/before or on/after frame;
/// `extend` keeps the existing selection.
pub fn select_leftright(list: &mut MarkerList, frame: i32, mode: LeftRightMode, extend: bool) {
    for m in &mut list.markers {
        let hit = match mode {
            LeftRightMode::Left => m.frame <= frame,
            LeftRightMode::Right => m.frame >= frame,
        };
        m.selected = if extend { m.selected || hit } else { hit };
    }
}

/// Box select over frame range (region x already converted).
pub fn select_box(list: &mut MarkerList, lo: i32, hi: i32, extend: bool, deselect: bool) {
    let (lo, hi) = (lo.min(hi), lo.max(hi));
    for m in &mut list.markers {
        if (lo..=hi).contains(&m.frame) {
            m.selected = !deselect;
        } else if !extend {
            m.selected = false;
        }
    }
}

/// Click select: nearest marker within `threshold_frames`; without
/// extend, others deselect. Returns the picked frame.
pub fn select_nearest(
    list: &mut MarkerList,
    frame: i32,
    threshold: i32,
    extend: bool,
) -> Option<i32> {
    let idx = list
        .markers
        .iter()
        .enumerate()
        .min_by_key(|(_, m)| (m.frame - frame).abs())
        .filter(|(_, m)| (m.frame - frame).abs() <= threshold)
        .map(|(i, _)| i)?;
    if !extend {
        for m in &mut list.markers {
            m.selected = false;
        }
    }
    list.markers[idx].selected = true;
    Some(list.markers[idx].frame)
}

/// CfraElem stand-in: one entry per distinct keyframe time.
#[derive(Clone, Debug, PartialEq)]
pub struct CfraElem {
    pub frame: f32,
    pub selected: bool,
}
/// `ED_markers_make_cfra_list`.
pub fn make_cfra_list(list: &MarkerList, only_selected: bool) -> Vec<CfraElem> {
    let mut out: Vec<CfraElem> = Vec::new();
    for m in &list.markers {
        if only_selected && !m.selected {
            continue;
        }
        match out.iter_mut().find(|e| e.frame == m.frame as f32) {
            Some(e) => e.selected |= m.selected,
            None => out.push(CfraElem { frame: m.frame as f32, selected: m.selected }),
        }
    }
    out.sort_by(|a, b| a.frame.partial_cmp(&b.frame).unwrap_or(std::cmp::Ordering::Equal));
    out
}

/// Poll predicates (`ed_markers_poll_*`).
#[derive(Clone, Copy, Debug, Default)]
pub struct MarkerPoll {
    pub has_markers: bool,
    pub any_selected: bool,
    pub locked: bool,
    pub region_visible: bool,
}
impl MarkerPoll {
    pub fn from_list(list: Option<&MarkerList>, region_visible: bool) -> Self {
        match list {
            Some(l) => Self {
                has_markers: !l.markers.is_empty(),
                any_selected: l.selected_count() > 0,
                locked: l.locked,
                region_visible,
            },
            None => Self { region_visible, ..Default::default() },
        }
    }
    pub fn selected(&self) -> bool {
        self.any_selected
    }
    pub fn selected_no_locked(&self) -> bool {
        self.any_selected && !self.locked
    }
    pub fn exist(&self) -> bool {
        self.has_markers
    }
    pub fn exist_visible(&self) -> bool {
        self.has_markers && self.region_visible
    }
    pub fn no_locked(&self) -> bool {
        self.has_markers && !self.locked
    }
}

/// Add at current frame; refuses when locked. New marker selected,
/// others deselected (editor behaviour), list kept sorted.
pub fn marker_add(list: &mut MarkerList, frame: i32) -> Option<String> {
    if list.locked {
        return None;
    }
    let name = list.default_name(frame);
    for m in &mut list.markers {
        m.selected = false;
    }
    let mut m = TimeMarker::new(frame, name.clone());
    m.selected = true;
    list.markers.push(m);
    list.sort_by_frame();
    Some(name)
}

/// Modal move state (`MarkerMove`).
#[derive(Clone, Debug)]
pub struct MarkerMove {
    pub initial_frames: Vec<i32>,
    pub start_frame: i32,
    pub delta: i32,
    /// Move by whole seconds (ctrl) instead of frames.
    pub use_time: bool,
    pub fps: f32,
}
impl MarkerMove {
    pub fn begin(list: &MarkerList, start_frame: i32, fps: f32) -> Self {
        Self {
            initial_frames: list.markers.iter().filter(|m| m.selected).map(|m| m.frame).collect(),
            start_frame,
            delta: 0,
            use_time: false,
            fps: if fps > 0.0 { fps } else { 24.0 },
        }
    }
    /// Snap delta: to seconds when use_time, else whole frames.
    pub fn snapped_delta(&self, raw_frame: i32) -> i32 {
        let d = raw_frame - self.start_frame;
        if self.use_time {
            ((d as f32 / self.fps).round() * self.fps).round() as i32
        } else {
            d
        }
    }
    pub fn apply(&mut self, list: &mut MarkerList, raw_frame: i32) {
        self.delta = self.snapped_delta(raw_frame);
        let mut initials = self.initial_frames.iter();
        for m in list.markers.iter_mut().filter(|m| m.selected) {
            if let Some(init) = initials.next() {
                m.frame = init + self.delta;
            }
        }
    }
    pub fn cancel(&self, list: &mut MarkerList) {
        let mut initials = self.initial_frames.iter();
        for m in list.markers.iter_mut().filter(|m| m.selected) {
            if let Some(init) = initials.next() {
                m.frame = *init;
            }
        }
    }
    pub fn header_text(&self) -> String {
        if self.use_time {
            format!("Move Markers: {:.2}s", self.delta as f32 / self.fps)
        } else {
            format!("Move Markers: {} frames", self.delta)
        }
    }
}

/// `ED_markers_post_apply_transform`: re-sort after transform and
/// report whether any selected marker changed frame.
pub fn post_apply_transform(list: &mut MarkerList, before: &[i32]) -> bool {
    let changed = list
        .markers
        .iter()
        .filter(|m| m.selected)
        .map(|m| m.frame)
        .ne(before.iter().copied());
    list.sort_by_frame();
    changed
}

/// Duplicate selected; copies become the selection.
pub fn marker_duplicate(list: &mut MarkerList) -> usize {
    if list.locked {
        return 0;
    }
    let copies: Vec<TimeMarker> =
        list.markers.iter().filter(|m| m.selected).cloned().collect();
    let n = copies.len();
    for m in &mut list.markers {
        m.selected = false;
    }
    for mut c in copies {
        c.name = list.unique_name(&c.name);
        c.selected = true;
        list.markers.push(c);
    }
    list.sort_by_frame();
    n
}

pub fn marker_delete_selected(list: &mut MarkerList) -> usize {
    if list.locked {
        return 0;
    }
    let before = list.markers.len();
    list.markers.retain(|m| !m.selected);
    before - list.markers.len()
}

/// Rename first selected; empty names rejected, clash uniquified.
pub fn marker_rename(list: &mut MarkerList, new_name: &str) -> Option<String> {
    let trimmed = new_name.trim();
    if trimmed.is_empty() || list.locked {
        return None;
    }
    let idx = list.markers.iter().position(|m| m.selected)?;
    let mut name: String = trimmed.chars().take(MARKER_NAME_MAX - 1).collect();
    if list.markers.iter().enumerate().any(|(i, m)| i != idx && m.name == name) {
        name = list.unique_name(&name);
    }
    list.markers[idx].name = name.clone();
    Some(name)
}

/// Copy selected markers to another scene's list (make-links).
pub fn copy_to_scene(src: &MarkerList, dst: &mut MarkerList) -> usize {
    let mut n = 0;
    for m in src.markers.iter().filter(|m| m.selected) {
        let mut c = m.clone();
        c.name = dst.unique_name(&c.name);
        dst.markers.push(c);
        n += 1;
    }
    dst.sort_by_frame();
    n
}

/// Bind camera: marker at frame gets the camera; other markers bound
/// to the same camera at other frames keep theirs (binding is per
/// marker), matching camera-switch behaviour. Creates marker if the
/// frame has none. Returns action for depsgraph/camera update.
#[derive(Clone, Debug, PartialEq)]
pub enum MarkerAction {
    CameraBound { frame: i32, camera: String },
    RedrawRegions,
    Notifier(String),
}
pub fn camera_bind(
    list: &mut MarkerList,
    frame: i32,
    camera: &str,
) -> Option<Vec<MarkerAction>> {
    if list.locked {
        return None;
    }
    match list.markers.iter_mut().find(|m| m.frame == frame) {
        Some(m) => m.camera = Some(camera.to_string()),
        None => {
            let name = list.default_name(frame);
            let mut m = TimeMarker::new(frame, name);
            m.camera = Some(camera.to_string());
            m.selected = true;
            list.markers.push(m);
            list.sort_by_frame();
        }
    }
    Some(vec![
        MarkerAction::CameraBound { frame, camera: camera.to_string() },
        MarkerAction::RedrawRegions,
    ])
}

/// Camera active at `frame`: last bound marker at or before it.
pub fn active_camera_at<'a>(list: &'a MarkerList, frame: i32) -> Option<&'a str> {
    list.markers
        .iter()
        .filter(|m| m.frame <= frame && m.camera.is_some())
        .max_by_key(|m| m.frame)
        .and_then(|m| m.camera.as_deref())
}

/// Drawing: geometry/colour decisions as commands.
#[derive(Clone, Debug, PartialEq)]
pub enum MarkerDraw {
    Background { rect: [f32; 4] },
    Line { x: i32, ymin: i32, ymax: i32, color: [u8; 4] },
    Icon { x: i32, y: i32, icon: &'static str, color: [u8; 4] },
    Name { x: i32, y: i32, text: String, color: [u8; 4] },
}
/// `marker_color_get`: selected / camera-bound / plain.
pub fn marker_color(m: &TimeMarker) -> [u8; 4] {
    if m.selected {
        [255, 255, 255, 255]
    } else if m.camera.is_some() {
        [180, 180, 255, 255]
    } else {
        [160, 160, 160, 255]
    }
}
pub fn marker_icon(m: &TimeMarker) -> &'static str {
    if m.camera.is_some() {
        "MARKER_HLT"
    } else if m.selected {
        "MARKER_HLT"
    } else {
        "MARKER"
    }
}
pub fn marker_in_frame_range(m: &TimeMarker, range: [i32; 2]) -> bool {
    m.frame >= range[0] && m.frame <= range[1]
}
/// Clip range from view: visible frames padded by one marker width.
pub fn clip_frame_range(view_min: f32, view_max: f32, xscale: f32) -> [i32; 2] {
    let pad = if xscale > 0.0 { (20.0 / xscale).ceil() as i32 } else { 0 };
    [view_min.floor() as i32 - pad, view_max.ceil() as i32 + pad]
}
/// Build draw commands for visible markers; name truncated to the
/// space before the next marker / region edge.
pub fn draw_markers(
    list: &MarkerList,
    frame_to_x: impl Fn(i32) -> i32,
    region_width: i32,
    region_height: i32,
    range: [i32; 2],
) -> Vec<MarkerDraw> {
    let mut out = vec![MarkerDraw::Background {
        rect: [0.0, 0.0, region_width as f32, region_height as f32],
    }];
    let visible: Vec<&TimeMarker> =
        list.markers.iter().filter(|m| marker_in_frame_range(m, range)).collect();
    for (i, m) in visible.iter().enumerate() {
        let x = frame_to_x(m.frame);
        let color = marker_color(m);
        out.push(MarkerDraw::Line { x, ymin: 0, ymax: region_height, color });
        out.push(MarkerDraw::Icon { x, y: region_height - 16, icon: marker_icon(m), color });
        let xmax = visible.get(i + 1).map(|n| frame_to_x(n.frame)).unwrap_or(region_width);
        let max_chars = ((xmax - x - 12).max(0) / 7) as usize;
        if max_chars > 0 {
            out.push(MarkerDraw::Name {
                x: x + 10,
                y: region_height - 14,
                text: m.name.chars().take(max_chars).collect(),
                color,
            });
        }
    }
    out
}
/// Hit test: marker whose icon box contains region x.
pub fn region_position_over_marker<'a>(
    list: &'a MarkerList,
    frame_to_x: impl Fn(i32) -> i32,
    mouse_x: i32,
) -> Option<&'a TimeMarker> {
    list.markers.iter().find(|m| (frame_to_x(m.frame) - mouse_x).abs() <= 8)
}
pub fn debug_print_list(list: &MarkerList) -> String {
    list.markers
        .iter()
        .map(|m| format!("{} @{} sel={} cam={:?}", m.name, m.frame, m.selected, m.camera))
        .collect::<Vec<_>>()
        .join("\n")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorDef {
    pub idname: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub flags: &'static [&'static str],
}
pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef { idname: "MARKER_OT_add", name: "Add Time Marker", description: "Add a new time marker", flags: &["REGISTER", "UNDO"] },
    OperatorDef { idname: "MARKER_OT_move", name: "Move Time Marker", description: "Move selected time marker(s)", flags: &["REGISTER", "UNDO", "BLOCKING", "GRAB_CURSOR_X"] },
    OperatorDef { idname: "MARKER_OT_duplicate", name: "Duplicate Time Marker", description: "Duplicate selected time marker(s)", flags: &["REGISTER", "UNDO"] },
    OperatorDef { idname: "MARKER_OT_select", name: "Select Time Marker", description: "Select time marker(s)", flags: &["UNDO"] },
    OperatorDef { idname: "MARKER_OT_select_box", name: "Marker Box Select", description: "Select all time markers using box selection", flags: &["UNDO"] },
    OperatorDef { idname: "MARKER_OT_select_all", name: "(De)select all Markers", description: "Change selection of all time markers", flags: &["REGISTER", "UNDO"] },
    OperatorDef { idname: "MARKER_OT_select_leftright", name: "Select Markers Before/After Current Frame", description: "Select markers on and left/right of the current frame", flags: &["REGISTER", "UNDO"] },
    OperatorDef { idname: "MARKER_OT_delete", name: "Delete Markers", description: "Delete selected time marker(s)", flags: &["REGISTER", "UNDO"] },
    OperatorDef { idname: "MARKER_OT_rename", name: "Rename Marker", description: "Rename first selected time marker", flags: &["REGISTER", "UNDO"] },
    OperatorDef { idname: "MARKER_OT_make_links_scene", name: "Copy Markers to Scene", description: "Copy selected markers to another scene", flags: &["REGISTER", "UNDO"] },
    OperatorDef { idname: "MARKER_OT_camera_bind", name: "Bind Camera to Markers", description: "Bind the selected camera to a marker on the current frame", flags: &["REGISTER", "UNDO"] },
];

#[cfg(test)]
mod tests {
    use super::*;
    fn sample() -> MarkerList {
        let mut l = MarkerList::new("Scene", MarkerOwnerKind::Scene);
        for (f, n) in [(1, "A"), (10, "B"), (25, "C")] {
            l.markers.push(TimeMarker::new(f, n));
        }
        l
    }
    #[test]
    fn queries_and_select() {
        let mut l = sample();
        assert_eq!(l.minmax(), Some((1, 25)));
        assert_eq!(l.find_nearest_time(12), Some(10));
        select_leftright(&mut l, 10, LeftRightMode::Right, false);
        assert_eq!(l.selected_count(), 2);
        assert_eq!(make_cfra_list(&l, true).len(), 2);
        assert_eq!(select_all(&mut l, SelectAllAction::Invert), 3);
    }
    #[test]
    fn add_move_duplicate_delete() {
        let mut l = sample();
        assert_eq!(marker_add(&mut l, 10).as_deref(), Some("F_10"));
        let mut mv = MarkerMove::begin(&l, 10, 24.0);
        mv.apply(&mut l, 34);
        assert_eq!(l.first_selected().unwrap().frame, 34);
        mv.cancel(&mut l);
        assert_eq!(l.first_selected().unwrap().frame, 10);
        assert_eq!(marker_duplicate(&mut l), 1);
        assert_eq!(marker_delete_selected(&mut l), 1);
    }
    #[test]
    fn camera_and_draw() {
        let mut l = sample();
        camera_bind(&mut l, 10, "CamA");
        camera_bind(&mut l, 40, "CamB");
        assert_eq!(active_camera_at(&l, 39), Some("CamA"));
        assert_eq!(active_camera_at(&l, 40), Some("CamB"));
        let cmds = draw_markers(&l, |f| f * 4, 400, 40, [0, 100]);
        assert!(cmds.iter().any(|c| matches!(c, MarkerDraw::Name { .. })));
        assert_eq!(OPERATORS.len(), 11);
    }
}
