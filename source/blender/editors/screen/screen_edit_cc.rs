//! Rust port of `source/blender/editors/screen/screen_edit.cc`.
//! Screen/area lifecycle over index-addressed stand-ins: add, split,
//! join (orientation/offsets/alignment), close, region polling,
//! active-region tracking, global areas, screen state transitions
//! (normal/maximized/fullscreen/temp), and animation-timer logic.

pub const ORIGINAL_PATH: &str = "source/blender/editors/screen/screen_edit.cc";
pub const ORIGINAL_LINES: u32 = 2204;
pub const STATUS: &str = "written";

pub const AREA_MIN_X: i32 = 29;
pub const HEADER_Y: i32 = 26;
pub const SPACE_EMPTY: i32 = 0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Rcti {
    pub xmin: i32,
    pub xmax: i32,
    pub ymin: i32,
    pub ymax: i32,
}

impl Rcti {
    pub fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.xmin && x <= self.xmax && y >= self.ymin && y <= self.ymax
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScreenDir {
    None,
    West,
    North,
    East,
    South,
}

impl ScreenDir {
    pub fn is_vertical(self) -> bool {
        matches!(self, Self::North | Self::South)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Region {
    pub region_type: i32,
    pub winrct: Rcti,
    pub visible: bool,
    pub poll_visible: bool,
    pub overlap: bool,
    pub cursor: i32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Area {
    pub v: [usize; 4], // BL, TL, TR, BR
    pub space_type: i32,
    pub regions: Vec<Region>,
    pub totrct: Rcti,
    pub status_text: Option<String>,
    pub global_align: Option<GlobalAlign>,
    pub global_hidden: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GlobalAlign {
    Top,
    Bottom,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScreenState {
    Normal,
    Maximized,
    Fullscreen,
    Temp,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Screen {
    pub name: String,
    pub verts: Vec<(i16, i16)>,
    pub edges: Vec<(usize, usize)>,
    pub areas: Vec<Area>,
    pub state: ScreenState,
    pub winid: i32,
    pub do_refresh: bool,
    pub do_draw: bool,
    pub active_region: Option<(usize, usize)>, // area, region
    pub scene: Option<usize>,
}

impl Screen {
    fn vertex_add(&mut self, x: i16, y: i16) -> usize {
        self.verts.push((x, y));
        self.verts.len() - 1
    }
    fn edge_add(&mut self, a: usize, b: usize) {
        self.edges.push((a, b));
    }
    fn add_area(&mut self, v: [usize; 4], space_type: i32) -> usize {
        self.areas.push(Area {
            v,
            space_type,
            regions: Vec::new(),
            totrct: Rcti::default(),
            status_text: None,
            global_align: None,
            global_hidden: false,
        });
        self.areas.len() - 1
    }
    pub fn area_rect(&self, area: &Area) -> Rcti {
        Rcti {
            xmin: self.verts[area.v[0]].0 as i32,
            xmax: self.verts[area.v[2]].0 as i32,
            ymin: self.verts[area.v[0]].1 as i32,
            ymax: self.verts[area.v[2]].1 as i32,
        }
    }
    fn remove_double_edges(&mut self) {
        let mut seen: Vec<(usize, usize)> = Vec::new();
        self.edges.retain(|&(a, b)| {
            let key = (a.min(b), a.max(b));
            if seen.contains(&key) {
                false
            } else {
                seen.push(key);
                true
            }
        });
    }
    fn remove_unused_edges(&mut self) {
        let used: Vec<usize> = self.areas.iter().flat_map(|a| a.v).collect();
        self.edges.retain(|&(a, b)| used.contains(&a) && used.contains(&b));
    }
}

/// `screen_add`: one dummy empty area filling the rect.
pub fn screen_add(name: &str, rect: &Rcti) -> Screen {
    let mut s = Screen {
        name: name.to_string(),
        verts: Vec::new(),
        edges: Vec::new(),
        areas: Vec::new(),
        state: ScreenState::Normal,
        winid: 0,
        do_refresh: false,
        do_draw: false,
        active_region: None,
        scene: None,
    };
    let sv1 = s.vertex_add(rect.xmin as i16, rect.ymin as i16);
    let sv2 = s.vertex_add(rect.xmin as i16, (rect.ymax - 1) as i16);
    let sv3 = s.vertex_add((rect.xmax - 1) as i16, (rect.ymax - 1) as i16);
    let sv4 = s.vertex_add((rect.xmax - 1) as i16, rect.ymin as i16);
    s.edge_add(sv1, sv2);
    s.edge_add(sv2, sv3);
    s.edge_add(sv3, sv4);
    s.edge_add(sv4, sv1);
    s.add_area([sv1, sv2, sv3, sv4], SPACE_EMPTY);
    s
}

pub fn screen_new_activate_prepare(screen: &mut Screen, winid: i32) {
    screen.winid = winid;
    screen.do_refresh = true;
    screen.do_draw = true;
}

/// Split-point calculation (see screen_geometry): 0 = cannot split.
pub fn split_point(
    rect: &Rcti,
    window: &Rcti,
    vertical_axis: bool,
    fac: f32,
    ui_scale: f32,
    header_size: i32,
    pixel_size: i32,
) -> i16 {
    let width = rect.xmax - rect.xmin + 1;
    let height = rect.ymax - rect.ymin + 1;
    let min_x = (AREA_MIN_X as f32 * ui_scale) as i32;
    if vertical_axis && width <= 2 * min_x {
        return 0;
    }
    if !vertical_axis && height <= 2 * header_size {
        return 0;
    }
    let fac = fac.clamp(0.0, 1.0);
    if !vertical_axis {
        let mut y = rect.ymin + (fac * height as f32).round() as i32;
        let mut area_min = header_size;
        if rect.ymin > window.ymin {
            area_min += pixel_size;
        }
        if rect.ymax < window.ymax - 1 {
            area_min += pixel_size;
        }
        if y - rect.ymin < area_min {
            y = rect.ymin + area_min;
        } else if rect.ymax - y < area_min {
            y = rect.ymax - area_min;
        }
        y as i16
    } else {
        let mut x = rect.xmin + (fac * width as f32).round() as i32;
        let mut area_min = min_x;
        if rect.xmin > window.xmin {
            area_min += pixel_size;
        }
        if rect.xmax < window.xmax - 1 {
            area_min += pixel_size;
        }
        if x - rect.xmin < area_min {
            x = rect.xmin + area_min;
        } else if rect.xmax - x < area_min {
            x = rect.xmax - area_min;
        }
        x as i16
    }
}

/// `area_split`: new area takes the larger side's identity rule —
/// `fac > 0.5` the new area is top/right, else bottom/left; space
/// data is copied to the new area either way.
pub fn area_split(
    screen: &mut Screen,
    area_idx: usize,
    window: &Rcti,
    vertical_axis: bool,
    fac: f32,
    ui_scale: f32,
    header_size: i32,
) -> Option<usize> {
    let area = screen.areas.get(area_idx)?.clone();
    let rect = screen.area_rect(&area);
    let split = split_point(&rect, window, vertical_axis, fac, ui_scale, header_size, 1);
    if split == 0 {
        return None;
    }
    let (v1, v2, v3, v4) = (area.v[0], area.v[1], area.v[2], area.v[3]);
    let new_idx;
    if !vertical_axis {
        let sv1 = screen.vertex_add(screen.verts[v1].0, split);
        let sv2 = screen.vertex_add(screen.verts[v4].0, split);
        screen.edge_add(v1, sv1);
        screen.edge_add(sv1, v2);
        screen.edge_add(v3, sv2);
        screen.edge_add(sv2, v4);
        screen.edge_add(sv1, sv2);
        if fac > 0.5 {
            new_idx = screen.add_area([sv1, v2, v3, sv2], area.space_type);
            screen.areas[area_idx].v[1] = sv1;
            screen.areas[area_idx].v[2] = sv2;
        } else {
            new_idx = screen.add_area([v1, sv1, sv2, v4], area.space_type);
            screen.areas[area_idx].v[0] = sv1;
            screen.areas[area_idx].v[3] = sv2;
        }
    } else {
        let sv1 = screen.vertex_add(split, screen.verts[v1].1);
        let sv2 = screen.vertex_add(split, screen.verts[v2].1);
        screen.edge_add(v1, sv1);
        screen.edge_add(sv1, v4);
        screen.edge_add(v2, sv2);
        screen.edge_add(sv2, v3);
        screen.edge_add(sv1, sv2);
        if fac > 0.5 {
            new_idx = screen.add_area([sv1, sv2, v3, v4], area.space_type);
            screen.areas[area_idx].v[2] = sv2;
            screen.areas[area_idx].v[3] = sv1;
        } else {
            new_idx = screen.add_area([v1, v2, sv2, sv1], area.space_type);
            screen.areas[area_idx].v[0] = sv1;
            screen.areas[area_idx].v[1] = sv2;
        }
    }
    screen.areas[new_idx].regions = area.regions.clone();
    screen.remove_double_edges();
    screen.remove_unused_edges();
    Some(new_idx)
}

/// Direction of `b` relative to `a`, requiring a shared edge with at
/// least the join-tolerance overlap.
pub fn area_getorientation(
    a: &Rcti,
    b: &Rcti,
    same_area: bool,
    ui_scale: f32,
) -> ScreenDir {
    if same_area {
        return ScreenDir::None;
    }
    let overlap_x = a.xmax.min(b.xmax) - a.xmin.max(b.xmin);
    let overlap_y = a.ymax.min(b.ymax) - a.ymin.max(b.ymin);
    let min_x = ((AREA_MIN_X as f32 * ui_scale) as i32)
        .min(a.xmax - a.xmin)
        .min(b.xmax - b.xmin);
    let min_y = ((HEADER_Y as f32 * ui_scale) as i32)
        .min(a.ymax - a.ymin)
        .min(b.ymax - b.ymin);
    if a.ymax == b.ymin && overlap_x >= min_x {
        ScreenDir::North
    } else if a.ymin == b.ymax && overlap_x >= min_x {
        ScreenDir::South
    } else if a.xmin == b.xmax && overlap_y >= min_y {
        ScreenDir::West
    } else if a.xmax == b.xmin && overlap_y >= min_y {
        ScreenDir::East
    } else {
        ScreenDir::None
    }
}

/// Alignment offsets of adjacent areas; `i32::MAX` pair when invalid.
pub fn area_getoffsets(a: Option<&Rcti>, b: Option<&Rcti>, dir: ScreenDir) -> (i32, i32) {
    let (Some(a), Some(b)) = (a, b) else {
        return (i32::MAX, i32::MAX);
    };
    match dir {
        ScreenDir::West => (b.ymax - a.ymax, b.ymin - a.ymin),
        ScreenDir::North => (a.xmin - b.xmin, a.xmax - b.xmax),
        ScreenDir::East => (b.ymax - a.ymax, b.ymin - a.ymin),
        ScreenDir::South => (a.xmin - b.xmin, a.xmax - b.xmax),
        ScreenDir::None => (i32::MAX, i32::MAX),
    }
}

fn verts_halign(screen: &mut Screen, from_x: i16, to_x: i16) {
    for v in &mut screen.verts {
        if v.0 == from_x {
            v.0 = to_x;
        }
    }
}

fn verts_valign(screen: &mut Screen, from_y: i16, to_y: i16) {
    for v in &mut screen.verts {
        if v.1 == from_y {
            v.1 = to_y;
        }
    }
}

/// Whether two adjoining areas can be aligned by moving shared-edge
/// vertices: offsets must be within join tolerance on both ends.
pub fn screen_areas_can_align(offsets: (i32, i32), dir: ScreenDir, ui_scale: f32) -> bool {
    if dir == ScreenDir::None {
        return false;
    }
    let tol = if dir.is_vertical() {
        AREA_MIN_X as f32 * ui_scale
    } else {
        HEADER_Y as f32 * ui_scale
    } as i32;
    offsets.0.abs() <= tol && offsets.1.abs() <= tol
}

/// Align `b`'s edges to `a`'s by moving vertices (halign/valign).
pub fn screen_areas_align(screen: &mut Screen, a_idx: usize, b_idx: usize, dir: ScreenDir) {
    let a = screen.area_rect(&screen.areas[a_idx].clone());
    let b = screen.area_rect(&screen.areas[b_idx].clone());
    match dir {
        ScreenDir::North | ScreenDir::South => {
            verts_halign(screen, b.xmin as i16, a.xmin as i16);
            verts_halign(screen, b.xmax as i16, a.xmax as i16);
        }
        ScreenDir::West | ScreenDir::East => {
            verts_valign(screen, b.ymin as i16, a.ymin as i16);
            verts_valign(screen, b.ymax as i16, a.ymax as i16);
        }
        ScreenDir::None => {}
    }
}

/// Join two aligned neighbours: `a` expands over `b`, `b` is removed.
/// Returns false when not neighbours or not alignable.
pub fn screen_area_join(
    screen: &mut Screen,
    a_idx: usize,
    b_idx: usize,
    ui_scale: f32,
) -> bool {
    if a_idx == b_idx || a_idx >= screen.areas.len() || b_idx >= screen.areas.len() {
        return false;
    }
    let a_rect = screen.area_rect(&screen.areas[a_idx].clone());
    let b_rect = screen.area_rect(&screen.areas[b_idx].clone());
    let dir = area_getorientation(&a_rect, &b_rect, false, ui_scale);
    if dir == ScreenDir::None {
        return false;
    }
    let offsets = area_getoffsets(Some(&a_rect), Some(&b_rect), dir);
    if offsets != (0, 0) {
        if !screen_areas_can_align(offsets, dir, ui_scale) {
            return false;
        }
        screen_areas_align(screen, a_idx, b_idx, dir);
    }
    // Expand a over the union rect by reassigning its far corners to
    // b's far vertices, then delete b.
    let b_area = screen.areas[b_idx].clone();
    match dir {
        ScreenDir::North => {
            screen.areas[a_idx].v[1] = b_area.v[1];
            screen.areas[a_idx].v[2] = b_area.v[2];
        }
        ScreenDir::South => {
            screen.areas[a_idx].v[0] = b_area.v[0];
            screen.areas[a_idx].v[3] = b_area.v[3];
        }
        ScreenDir::East => {
            screen.areas[a_idx].v[2] = b_area.v[2];
            screen.areas[a_idx].v[3] = b_area.v[3];
        }
        ScreenDir::West => {
            screen.areas[a_idx].v[0] = b_area.v[0];
            screen.areas[a_idx].v[1] = b_area.v[1];
        }
        ScreenDir::None => return false,
    }
    screen.areas.remove(b_idx);
    screen.remove_double_edges();
    screen.remove_unused_edges();
    true
}

/// Close an area: the most-aligned neighbour (smallest total offset)
/// takes its place. `not_area` is excluded as the absorbing neighbour.
pub fn screen_area_close(
    screen: &mut Screen,
    area_idx: usize,
    not_area: Option<usize>,
    ui_scale: f32,
) -> bool {
    if screen.areas.len() <= 1 || area_idx >= screen.areas.len() {
        return false;
    }
    let rect = screen.area_rect(&screen.areas[area_idx].clone());
    let mut best: Option<(usize, i32)> = None;
    for i in 0..screen.areas.len() {
        if i == area_idx || Some(i) == not_area {
            continue;
        }
        let other = screen.area_rect(&screen.areas[i].clone());
        let dir = area_getorientation(&other, &rect, false, ui_scale);
        if dir == ScreenDir::None {
            continue;
        }
        let (o1, o2) = area_getoffsets(Some(&other), Some(&rect), dir);
        if !screen_areas_can_align((o1, o2), dir, ui_scale) {
            continue;
        }
        let score = o1.abs() + o2.abs();
        if best.map(|(_, s)| score < s).unwrap_or(true) {
            best = Some((i, score));
        }
    }
    match best {
        Some((neighbour, _)) => screen_area_join(screen, neighbour, area_idx, ui_scale),
        None => false,
    }
}

/// Region polling: apply poll visibility; true if anything changed
/// (area re-init needed).
pub fn area_regions_poll(area: &mut Area) -> bool {
    let mut changed = false;
    for r in &mut area.regions {
        if r.visible != r.poll_visible {
            r.visible = r.poll_visible;
            changed = true;
        }
    }
    changed
}

pub fn screen_regions_poll(screen: &mut Screen) -> bool {
    let mut changed = false;
    for area in &mut screen.areas {
        changed |= area_regions_poll(area);
    }
    changed
}

/// Set the active region from a cursor position: overlapping regions
/// first, then normal ones; returns whether it changed.
pub fn screen_set_active_region(screen: &mut Screen, xy: [i32; 2]) -> bool {
    let mut found = None;
    for pass_overlap in [true, false] {
        for (ai, area) in screen.areas.iter().enumerate() {
            for (ri, region) in area.regions.iter().enumerate() {
                if region.overlap == pass_overlap
                    && region.visible
                    && region.winrct.contains(xy[0], xy[1])
                {
                    found = Some((ai, ri));
                    break;
                }
            }
            if found.is_some() {
                break;
            }
        }
        if found.is_some() {
            break;
        }
    }
    let changed = screen.active_region != found;
    screen.active_region = found;
    changed
}

/// Cursor for a position: active region's cursor, or resize cursors
/// near area edges (modelled as codes: 0 default, 1 ew, 2 ns).
pub fn screen_cursor_set(screen: &Screen, xy: [i32; 2], border_padding: i32) -> i32 {
    for area in &screen.areas {
        let r = screen.area_rect(area);
        if (xy[0] - r.xmin).abs() <= border_padding || (xy[0] - r.xmax).abs() <= border_padding {
            if xy[1] >= r.ymin && xy[1] <= r.ymax {
                return 1;
            }
        }
        if (xy[1] - r.ymin).abs() <= border_padding || (xy[1] - r.ymax).abs() <= border_padding {
            if xy[0] >= r.xmin && xy[0] <= r.xmax {
                return 2;
            }
        }
    }
    screen
        .active_region
        .and_then(|(ai, ri)| screen.areas.get(ai)?.regions.get(ri))
        .map(|r| r.cursor)
        .unwrap_or(0)
}

/// Global areas (topbar/statusbar): sync creates missing ones,
/// refresh pins them to the window edges at header height.
pub fn global_areas_refresh(areas: &mut Vec<Area>, window: &Rcti, header_size: i32) {
    for area in areas.iter_mut() {
        let Some(align) = area.global_align else { continue };
        area.totrct = match align {
            GlobalAlign::Top => Rcti {
                xmin: window.xmin,
                xmax: window.xmax - 1,
                ymin: window.ymax - header_size,
                ymax: window.ymax - 1,
            },
            GlobalAlign::Bottom => Rcti {
                xmin: window.xmin,
                xmax: window.xmax - 1,
                ymin: window.ymin,
                ymax: window.ymin + header_size - 1,
            },
        };
    }
}

pub fn global_areas_sync(areas: &mut Vec<Area>, want_topbar: bool, want_statusbar: bool) {
    let has = |areas: &[Area], a: GlobalAlign| areas.iter().any(|x| x.global_align == Some(a));
    let mk = |align| Area {
        v: [0; 4],
        space_type: SPACE_EMPTY,
        regions: Vec::new(),
        totrct: Rcti::default(),
        status_text: None,
        global_align: Some(align),
        global_hidden: false,
    };
    if want_topbar && !has(areas, GlobalAlign::Top) {
        areas.push(mk(GlobalAlign::Top));
    }
    if want_statusbar && !has(areas, GlobalAlign::Bottom) {
        areas.push(mk(GlobalAlign::Bottom));
    }
    areas.retain(|a| match a.global_align {
        Some(GlobalAlign::Top) => want_topbar,
        Some(GlobalAlign::Bottom) => want_statusbar,
        None => true,
    });
}

/// Screen change: prepare (carry scene/winid) then update flags.
pub fn screen_change_prepare(old: &Screen, new: &mut Screen) {
    new.winid = old.winid;
    if new.scene.is_none() {
        new.scene = old.scene;
    }
}

pub fn screen_change_update(screen: &mut Screen) {
    screen.do_refresh = true;
    screen.do_draw = true;
    screen.active_region = None;
}

/// State toggle: normal -> maximized/fullscreen (single area copy),
/// non-normal -> restore normal. Returns the resulting state.
pub fn screen_state_toggle(current: ScreenState, want_fullscreen: bool) -> ScreenState {
    match current {
        ScreenState::Normal => {
            if want_fullscreen {
                ScreenState::Fullscreen
            } else {
                ScreenState::Maximized
            }
        }
        _ => ScreenState::Normal,
    }
}

/// Temporary-space open/restore bookkeeping.
#[derive(Debug, Clone, PartialEq)]
pub struct TempSpace {
    pub prev_space_type: i32,
    pub temp_space_type: i32,
    pub display_mode: i32,
}

impl TempSpace {
    pub fn open(prev_space_type: i32, temp_space_type: i32, display_mode: i32) -> Self {
        Self { prev_space_type, temp_space_type, display_mode }
    }
    pub fn restore_type(&self) -> i32 {
        self.prev_space_type
    }
}

/// Animation timer: frame advance with sync modes; redraw flag set
/// aggregates region redraw requests (`ED_screen_animation_timer_update`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AnimationTimer {
    pub playing: bool,
    pub frame: i32,
    pub frame_start: i32,
    pub frame_end: i32,
    pub fps: f32,
    pub redraws: i32,
}

impl AnimationTimer {
    pub fn stop(&mut self) {
        self.playing = false;
    }
    /// Advance one tick; wraps at the end frame. Returns new frame.
    pub fn tick(&mut self) -> i32 {
        if !self.playing {
            return self.frame;
        }
        self.frame += 1;
        if self.frame > self.frame_end {
            self.frame = self.frame_start;
        }
        self.frame
    }
    pub fn timer_update(&mut self, redraws: i32) {
        self.redraws |= redraws;
    }
}

/// Stereo-3D requirement: any area/region requesting stereo display.
pub fn screen_stereo3d_required(area_requests_stereo: &[bool], scene_stereo: bool) -> bool {
    scene_stereo && area_requests_stereo.iter().any(|r| *r)
}

/// Find area containing spacedata id / scene lookup helpers.
pub fn screen_area_find_with_spacedata(
    area_space_data: &[Option<usize>],
    wanted: usize,
) -> Option<usize> {
    area_space_data.iter().position(|d| *d == Some(wanted))
}

pub fn area_name(space_type: i32) -> &'static str {
    match space_type {
        1 => "3D Viewport",
        2 => "Image Editor",
        3 => "Node Editor",
        4 => "Properties",
        5 => "Outliner",
        6 => "Timeline",
        7 => "Graph Editor",
        8 => "Dope Sheet",
        9 => "Video Sequencer",
        10 => "Text Editor",
        11 => "Python Console",
        12 => "Info",
        _ => "Empty",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn win() -> Rcti {
        Rcti { xmin: 0, xmax: 1000, ymin: 0, ymax: 600 }
    }

    #[test]
    fn add_and_split() {
        let mut s = screen_add("Layout", &win());
        assert_eq!(s.areas.len(), 1);
        let new = area_split(&mut s, 0, &win(), true, 0.5, 1.0, 26).unwrap();
        assert_eq!(s.areas.len(), 2);
        assert_eq!(s.area_rect(&s.areas[new]).xmin, 500);
        // Too small to split further vertically many times eventually fails.
        let tiny = Rcti { xmin: 0, xmax: 50, ymin: 0, ymax: 600 };
        assert_eq!(split_point(&tiny, &win(), true, 0.5, 1.0, 26, 1), 0);
    }

    #[test]
    fn orientation_offsets_join_close() {
        let mut s = screen_add("Layout", &win());
        area_split(&mut s, 0, &win(), true, 0.5, 1.0, 26).unwrap();
        let a = s.area_rect(&s.areas[0].clone());
        let b = s.area_rect(&s.areas[1].clone());
        assert_eq!(area_getorientation(&a, &b, false, 1.0), ScreenDir::East);
        assert_eq!(area_getoffsets(Some(&a), Some(&b), ScreenDir::East), (0, 0));
        assert!(screen_area_close(&mut s, 1, None, 1.0));
        assert_eq!(s.areas.len(), 1);
        assert_eq!(s.area_rect(&s.areas[0]).xmax, 999);
    }

    #[test]
    fn poll_active_and_timer() {
        let mut s = screen_add("Layout", &win());
        s.areas[0].regions.push(Region {
            region_type: 1,
            winrct: Rcti { xmin: 0, xmax: 999, ymin: 0, ymax: 599 },
            visible: false,
            poll_visible: true,
            overlap: false,
            cursor: 7,
        });
        assert!(screen_regions_poll(&mut s));
        assert!(screen_set_active_region(&mut s, [10, 10]));
        assert_eq!(screen_cursor_set(&s, [500, 300], 2), 7);
        let mut t = AnimationTimer {
            playing: true,
            frame: 250,
            frame_start: 1,
            frame_end: 250,
            fps: 24.0,
            redraws: 0,
        };
        assert_eq!(t.tick(), 1);
    }
}
