// Rust port of `source/blender/editors/screen/screen_geometry.cc`.
// Screen vertices/edges: area map, active-edge hit test, vertex
// scaling to a new window rect, split-point calculation, and
// connected/extended edge selection with aligned merging.
// Vertices/edges/areas are index-addressed stand-ins.

pub const ORIGINAL_PATH: &str = "source/blender/editors/screen/screen_geometry.cc";
pub const ORIGINAL_LINES: u32 = 550;
pub const STATUS: &str = "written";

pub const AREA_MIN_X: i32 = 29;
pub const SPACE_ACTION: i32 = 12; // timeline editor, kept small on grow

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Rcti {
    pub xmin: i32,
    pub xmax: i32,
    pub ymin: i32,
    pub ymax: i32,
}

impl Rcti {
    pub fn size_x(&self) -> i32 {
        self.xmax - self.xmin
    }
    pub fn size_y(&self) -> i32 {
        self.ymax - self.ymin
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ScrVert {
    pub x: i16,
    pub y: i16,
    pub flag: i16,
    pub newv: Option<usize>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScrEdge {
    pub v1: usize,
    pub v2: usize,
}

/// Area corners: v1 bottom-left, v2 top-left, v3 top-right, v4 bottom-right.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScrArea {
    pub v: [usize; 4],
    pub space_type: i32,
    pub global_align: Option<GlobalAlign>,
    pub global_hidden: bool,
    pub global_fixed_height: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GlobalAlign {
    Top,
    Bottom,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct AreaMap {
    pub verts: Vec<ScrVert>,
    pub edges: Vec<ScrEdge>,
    pub areas: Vec<ScrArea>,
}

impl AreaMap {
    pub fn vertex_add(&mut self, x: i16, y: i16) -> usize {
        self.verts.push(ScrVert { x, y, flag: 0, newv: None });
        self.verts.len() - 1
    }
    pub fn edge_add(&mut self, v1: usize, v2: usize) -> usize {
        self.edges.push(ScrEdge { v1, v2 });
        self.edges.len() - 1
    }
    pub fn area_height(&self, area: &ScrArea) -> i32 {
        self.verts[area.v[1]].y as i32 - self.verts[area.v[0]].y as i32 + 1
    }
    pub fn area_width(&self, area: &ScrArea) -> i32 {
        self.verts[area.v[3]].x as i32 - self.verts[area.v[0]].x as i32 + 1
    }
    pub fn edge_is_horizontal(&self, e: &ScrEdge) -> bool {
        self.verts[e.v1].y == self.verts[e.v2].y
    }
    fn find_edge(&self, a: usize, b: usize) -> Option<usize> {
        self.edges
            .iter()
            .position(|e| (e.v1 == a && e.v2 == b) || (e.v1 == b && e.v2 == a))
    }
}

/// Edge under the cursor within `safety` px (min 2), excluding edges
/// lying on the bounds rect border.
pub fn find_active_scredge(
    map: &AreaMap,
    bounds: &Rcti,
    mx: i32,
    my: i32,
    safety: i32,
) -> Option<usize> {
    let safety = safety.max(2);
    for (i, e) in map.edges.iter().enumerate() {
        let (a, b) = (map.verts[e.v1], map.verts[e.v2]);
        if map.edge_is_horizontal(e) {
            let y = a.y as i32;
            if y > bounds.ymin && y < bounds.ymax - 1 {
                let (min, max) = ((a.x.min(b.x)) as i32, (a.x.max(b.x)) as i32);
                if (my - y).abs() <= safety && mx >= min && mx <= max {
                    return Some(i);
                }
            }
        } else {
            let x = a.x as i32;
            if x > bounds.xmin && x < bounds.xmax - 1 {
                let (min, max) = ((a.y.min(b.y)) as i32, (a.y.max(b.y)) as i32);
                if (mx - x).abs() <= safety && my >= min && my <= max {
                    return Some(i);
                }
            }
        }
    }
    None
}

/// Layout edges first (screen rect), then global-area edges (window
/// rect); locked edge resize finds nothing.
pub fn find_active_scredge_window(
    screen: &AreaMap,
    global_areas: &AreaMap,
    screen_rect: &Rcti,
    window_rect: &Rcti,
    mx: i32,
    my: i32,
    lock_edge_resize: bool,
    border_padding: i32,
    border_padding_global: i32,
) -> Option<(bool, usize)> {
    if lock_edge_resize {
        return None;
    }
    if let Some(i) = find_active_scredge(screen, screen_rect, mx, my, border_padding) {
        return Some((false, i));
    }
    find_active_scredge(global_areas, window_rect, mx, my, border_padding_global)
        .map(|i| (true, i))
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScaleParams {
    pub header_size: i32,
    pub border_width: i32, // ceil(U.border_width * UI_SCALE_FAC)
    pub pixel_size: i32,
}

/// One scaling pass; returns true when another pass should run (a
/// minimum-height fix moved vertices). Mirrors upstream: proportional
/// rescale with clamping, timeline kept small when growing, then
/// per-area minimum height enforcement.
pub fn vertices_scale_pass(map: &mut AreaMap, rect: &Rcti, p: &ScaleParams) -> bool {
    let (size_x, size_y) = (rect.size_x(), rect.size_y());
    let mut needs_another = false;
    let (mut min, mut max) = ([20000.0f32, 20000.0], [0.0f32, 0.0]);
    for v in &map.verts {
        min[0] = min[0].min(v.x as f32);
        min[1] = min[1].min(v.y as f32);
        max[0] = max[0].max(v.x as f32);
        max[1] = max[1].max(v.y as f32);
    }
    let prev_x = (max[0] - min[0]) as i32 + 1;
    let prev_y = (max[1] - min[1]) as i32 + 1;
    if prev_x == size_x && prev_y == size_y {
        return false;
    }
    let facx = (size_x as f32 - 1.0) / (prev_x as f32 - 1.0);
    let facy = (size_y as f32 - 1.0) / (prev_y as f32 - 1.0);
    for v in &mut map.verts {
        v.x = (rect.xmin + ((v.x as f32 - min[0]) * facx).round() as i32)
            .clamp(rect.xmin, rect.xmax - 1) as i16;
        v.y = (rect.ymin + ((v.y as f32 - min[1]) * facy).round() as i32)
            .clamp(rect.ymin, rect.ymax - 1) as i16;
    }

    if facy > 1.0 {
        for ai in 0..map.areas.len() {
            let area = map.areas[ai];
            let mut min_h = p.header_size + p.border_width;
            if map.verts[area.v[0]].y as i32 > rect.ymin {
                min_h += p.border_width;
            }
            if area.space_type == SPACE_ACTION
                && map.verts[area.v[0]].y as i32 == rect.ymin
                && map.area_height(&area) <= (min_h as f32 * 1.5) as i32
            {
                if let Some(ei) = map.find_edge(area.v[1], area.v[2]) {
                    let yval = map.verts[area.v[0]].y as i32 + min_h - 1;
                    select_connected_edge(map, ei);
                    for (vi, v) in map.verts.iter_mut().enumerate() {
                        if vi != area.v[0] && vi != area.v[3] && v.flag != 0 {
                            v.y = yval as i16;
                            needs_another = true;
                        }
                    }
                }
            }
        }
    }

    for ai in 0..map.areas.len() {
        let area = map.areas[ai];
        let mut min_h = p.header_size + 2 * p.border_width - p.pixel_size;
        if map.verts[area.v[2]].y as i32 >= rect.ymax - 1 {
            min_h = p.header_size + p.border_width;
        } else if map.verts[area.v[3]].y as i32 <= rect.ymin + 1 {
            min_h = p.header_size + p.border_width + 1;
        }
        if map.area_height(&area) < min_h {
            if let Some(ei) = map.find_edge(area.v[3], area.v[0]) {
                if area.v[0] != area.v[1] {
                    let yval = map.verts[area.v[1]].y as i32 - min_h;
                    select_connected_edge(map, ei);
                    for (vi, v) in map.verts.iter_mut().enumerate() {
                        if vi != area.v[1] && vi != area.v[2] && v.flag != 0 {
                            v.y = yval as i16;
                            needs_another = true;
                        }
                    }
                }
            }
        }
    }
    needs_another
}

/// Full layout scaling: up to 10 passes, then global areas are pinned
/// to their fixed height at the window top/bottom.
pub fn vertices_scale(
    map: &mut AreaMap,
    global_areas: &mut AreaMap,
    screen_rect: &Rcti,
    window_rect: &Rcti,
    p: &ScaleParams,
) {
    let mut passes_left = 10;
    loop {
        let again = vertices_scale_pass(map, screen_rect, p);
        passes_left -= 1;
        if !again || passes_left <= 0 {
            break;
        }
    }
    for ai in 0..global_areas.areas.len() {
        let area = global_areas.areas[ai];
        if area.global_hidden {
            continue;
        }
        let mut height = area.global_fixed_height - 1;
        if global_areas.verts[area.v[0]].y as i32 > window_rect.ymin {
            height += p.pixel_size;
        }
        if (global_areas.verts[area.v[1]].y as i32) < window_rect.ymax - 1 {
            height += p.pixel_size;
        }
        let (xmin, xmax) = (window_rect.xmin as i16, (window_rect.xmax - 1) as i16);
        let (ymin, ymax) = (window_rect.ymin as i16, (window_rect.ymax - 1) as i16);
        global_areas.verts[area.v[0]].x = xmin;
        global_areas.verts[area.v[1]].x = xmin;
        global_areas.verts[area.v[2]].x = xmax;
        global_areas.verts[area.v[3]].x = xmax;
        global_areas.verts[area.v[0]].y = ymin;
        global_areas.verts[area.v[3]].y = ymin;
        global_areas.verts[area.v[1]].y = ymax;
        global_areas.verts[area.v[2]].y = ymax;
        match area.global_align {
            Some(GlobalAlign::Top) => {
                let y = ymax as i32 - height;
                global_areas.verts[area.v[0]].y = y as i16;
                global_areas.verts[area.v[3]].y = y as i16;
            }
            Some(GlobalAlign::Bottom) => {
                let y = ymin as i32 + height;
                global_areas.verts[area.v[1]].y = y as i16;
                global_areas.verts[area.v[2]].y = y as i16;
            }
            None => {}
        }
    }
}

/// Split coordinate for `fac` along an axis, or 0 when the area is too
/// small; result keeps both sides at least the minimum size.
#[allow(clippy::too_many_arguments)]
pub fn find_area_split_point(
    map: &AreaMap,
    area: &ScrArea,
    window_rect: &Rcti,
    vertical_axis: bool,
    fac: f32,
    ui_scale: f32,
    header_size: i32,
    pixel_size: i32,
) -> i16 {
    let width = map.area_width(area);
    let height = map.area_height(area);
    let min_x = (AREA_MIN_X as f32 * ui_scale) as i32;
    let min_y = header_size;
    if vertical_axis && width <= 2 * min_x {
        return 0;
    }
    if !vertical_axis && height <= 2 * min_y {
        return 0;
    }
    let fac = fac.clamp(0.0, 1.0);
    let v1 = map.verts[area.v[0]];
    if !vertical_axis {
        let mut y = v1.y as i32 + (fac * height as f32).round() as i32;
        let mut area_min = min_y;
        if v1.y as i32 > window_rect.ymin {
            area_min += pixel_size;
        }
        if (map.verts[area.v[1]].y as i32) < window_rect.ymax - 1 {
            area_min += pixel_size;
        }
        if y - (v1.y as i32) < area_min {
            y = v1.y as i32 + area_min;
        } else if map.verts[area.v[1]].y as i32 - y < area_min {
            y = map.verts[area.v[1]].y as i32 - area_min;
        }
        y as i16
    } else {
        let mut x = v1.x as i32 + (fac * width as f32).round() as i32;
        let mut area_min = min_x;
        if v1.x as i32 > window_rect.xmin {
            area_min += pixel_size;
        }
        if (map.verts[area.v[3]].x as i32) < window_rect.xmax - 1 {
            area_min += pixel_size;
        }
        if x - (v1.x as i32) < area_min {
            x = v1.x as i32 + area_min;
        } else if map.verts[area.v[3]].x as i32 - x < area_min {
            x = map.verts[area.v[3]].x as i32 - area_min;
        }
        x as i16
    }
}

fn clear_flags(map: &mut AreaMap) {
    for v in &mut map.verts {
        v.flag = 0;
    }
}

/// Select (flag) all vertices connected through edges parallel to the
/// given edge — the set that moves together when dragging it.
pub fn select_connected_edge(map: &mut AreaMap, edge_idx: usize) {
    let e = map.edges[edge_idx];
    let vertical = map.verts[e.v1].x == map.verts[e.v2].x;
    clear_flags(map);
    map.verts[e.v1].flag = 1;
    map.verts[e.v2].flag = 1;
    loop {
        let mut one_selected = false;
        for i in 0..map.edges.len() {
            let se = map.edges[i];
            if map.verts[se.v1].flag + map.verts[se.v2].flag == 1 {
                let parallel = if vertical {
                    map.verts[se.v1].x == map.verts[se.v2].x
                } else {
                    map.verts[se.v1].y == map.verts[se.v2].y
                };
                if parallel {
                    map.verts[se.v1].flag = 1;
                    map.verts[se.v2].flag = 1;
                    one_selected = true;
                }
            }
        }
        if !one_selected {
            break;
        }
    }
}

/// True when an unconnected edge lies within align tolerance of the
/// connected set, so dragging can extend into it.
pub fn edge_can_extend(map: &mut AreaMap, edge_idx: usize, align_tolerance: i32) -> bool {
    let e = map.edges[edge_idx];
    let vertical = map.verts[e.v1].x == map.verts[e.v2].x;
    select_connected_edge(map, edge_idx);
    let mut can_extend = false;
    for i in 0..map.edges.len() {
        let se = map.edges[i];
        if map.verts[se.v1].flag + map.verts[se.v2].flag != 0 {
            continue;
        }
        for v in map.verts.clone() {
            if v.flag == 0 {
                continue;
            }
            let near = if vertical {
                v.y == map.verts[se.v1].y
                    && ((v.x as i32 - map.verts[se.v1].x as i32).abs() < align_tolerance
                        || (v.x as i32 - map.verts[se.v2].x as i32).abs() < align_tolerance)
            } else {
                v.x == map.verts[se.v1].x
                    && ((v.y as i32 - map.verts[se.v1].y as i32).abs() < align_tolerance
                        || (v.y as i32 - map.verts[se.v2].y as i32).abs() < align_tolerance)
            };
            if near {
                map.verts[se.v1].flag = 1;
                map.verts[se.v2].flag = 1;
                can_extend = true;
                break;
            }
        }
    }
    clear_flags(map);
    can_extend
}

/// Select all vertices aligned (within tolerance) with the edge line.
pub fn select_extended_edge(map: &mut AreaMap, edge_idx: usize, align_tolerance: i32) {
    let e = map.edges[edge_idx];
    let vertical = map.verts[e.v1].x == map.verts[e.v2].x;
    clear_flags(map);
    let line = if vertical { map.verts[e.v1].x as i32 } else { map.verts[e.v1].y as i32 };
    for v in &mut map.verts {
        let coord = if vertical { v.x as i32 } else { v.y as i32 };
        if (coord - line).abs() < align_tolerance {
            v.flag = 1;
        }
    }
}

/// Snap aligned vertices onto the edge line and merge coincident
/// vertices, rewiring edges/areas and dropping merged vertices.
/// Indices are remapped after removal.
pub fn edge_aligned_merge(map: &mut AreaMap, edge_idx: usize, align_tolerance: i32) {
    let e = map.edges[edge_idx];
    let vertical = map.verts[e.v1].x == map.verts[e.v2].x;
    select_extended_edge(map, edge_idx, align_tolerance);
    let target = map.verts[e.v2];
    for v in &mut map.verts {
        if vertical && (v.x as i32 - target.x as i32).abs() < align_tolerance {
            v.x = target.x;
        } else if !vertical && (v.y as i32 - target.y as i32).abs() < align_tolerance {
            v.y = target.y;
        }
    }
    // Mark duplicates of selected vertices.
    for i in 0..map.verts.len() {
        if map.verts[i].flag == 1 && map.verts[i].newv.is_none() {
            for j in (i + 1)..map.verts.len() {
                if map.verts[j].newv.is_none()
                    && (map.verts[j].x as i32 - map.verts[i].x as i32).abs() < align_tolerance
                    && (map.verts[j].y as i32 - map.verts[i].y as i32).abs() < align_tolerance
                {
                    map.verts[j].newv = Some(i);
                }
            }
        }
    }
    for e in &mut map.edges {
        if let Some(n) = map.verts[e.v1].newv {
            e.v1 = n;
        }
        if let Some(n) = map.verts[e.v2].newv {
            e.v2 = n;
        }
    }
    for a in &mut map.areas {
        for c in &mut a.v {
            if let Some(n) = map.verts[*c].newv {
                *c = n;
            }
        }
    }
    // Compact: build old->new index map for survivors.
    let mut remap = vec![usize::MAX; map.verts.len()];
    let mut kept = Vec::new();
    for (i, v) in map.verts.iter().enumerate() {
        if v.newv.is_none() {
            remap[i] = kept.len();
            kept.push(ScrVert { flag: 0, newv: None, ..*v });
        }
    }
    for e in &mut map.edges {
        e.v1 = remap[e.v1];
        e.v2 = remap[e.v2];
    }
    for a in &mut map.areas {
        for c in &mut a.v {
            *c = remap[*c];
        }
    }
    map.verts = kept;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn two_areas() -> AreaMap {
        // 1000x600 split vertically at x=400.
        let mut m = AreaMap::default();
        let v: Vec<usize> = [(0, 0), (0, 599), (399, 599), (399, 0), (999, 599), (999, 0)]
            .iter()
            .map(|&(x, y)| m.vertex_add(x, y))
            .collect();
        m.edge_add(v[0], v[1]);
        m.edge_add(v[3], v[2]);
        m.edge_add(v[5], v[4]);
        let mk = |c: [usize; 4]| ScrArea {
            v: c,
            space_type: 1,
            global_align: None,
            global_hidden: false,
            global_fixed_height: 0,
        };
        m.areas.push(mk([v[0], v[1], v[2], v[3]]));
        m.areas.push(mk([v[3], v[2], v[4], v[5]]));
        m
    }

    #[test]
    fn sizes_and_active_edge() {
        let m = two_areas();
        assert_eq!(m.area_width(&m.areas[0]), 400);
        assert_eq!(m.area_height(&m.areas[0]), 600);
        let bounds = Rcti { xmin: 0, xmax: 1000, ymin: 0, ymax: 600 };
        assert_eq!(find_active_scredge(&m, &bounds, 400, 300, 4), Some(1));
        assert_eq!(find_active_scredge(&m, &bounds, 0, 300, 4), None); // on border
    }

    #[test]
    fn split_point() {
        let m = two_areas();
        let win = Rcti { xmin: 0, xmax: 1000, ymin: 0, ymax: 600 };
        assert_eq!(find_area_split_point(&m, &m.areas[0], &win, true, 0.5, 1.0, 26, 1), 200);
        // Factor clamped to minimum size.
        assert_eq!(find_area_split_point(&m, &m.areas[0], &win, true, 0.0, 1.0, 26, 1), 29);
    }

    #[test]
    fn connected_selection_and_scale() {
        let mut m = two_areas();
        select_connected_edge(&mut m, 1);
        assert_eq!(m.verts.iter().filter(|v| v.flag != 0).count(), 2);
        let p = ScaleParams { header_size: 26, border_width: 1, pixel_size: 1 };
        let rect = Rcti { xmin: 0, xmax: 2000, ymin: 0, ymax: 1200 };
        vertices_scale_pass(&mut m, &rect, &p);
        assert_eq!(m.verts.iter().map(|v| v.x).max(), Some(1999));
    }
}
