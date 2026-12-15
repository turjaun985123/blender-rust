//! Graph editor view framing, ghost curves and local view.
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_graph/graph_view.cc";
pub const ORIGINAL_LINES: u32 = 829;
pub const STATUS: &str = "written-partial: View2D, NLA remap, unit mapping and ghost-curve DNA storage omitted; local stand-ins used";

pub mod optype {
    pub const REGISTER: u32 = 1 << 0;
    pub const UNDO: u32 = 1 << 1;
}
#[derive(Clone, Copy, Debug)]
pub struct PropDef { pub name: &'static str, pub kind: &'static str,
                     pub label: &'static str, pub default: &'static str }
#[derive(Clone, Copy, Debug)]
pub struct OperatorDef { pub name: &'static str, pub idname: &'static str,
    pub description: &'static str, pub flag: u32, pub poll: &'static str,
    pub props: &'static [PropDef] }
const INCLUDE_HANDLES: &[PropDef] = &[PropDef {
    name: "include_handles", kind: "bool", label: "Include Handles", default: "true" }];
pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef { name: "Set Preview Range to Selected",
        idname: "GRAPH_OT_previewrange_set",
        description: "Set Preview Range based on range of selected keyframes",
        flag: optype::REGISTER | optype::UNDO,
        poll: "ED_operator_graphedit_active", props: &[] },
    OperatorDef { name: "Frame All", idname: "GRAPH_OT_view_all",
        description: "Reset viewable area to show full keyframe range",
        flag: 0, poll: "graphkeys_viewall_poll", props: INCLUDE_HANDLES },
    OperatorDef { name: "Frame Selected", idname: "GRAPH_OT_view_selected",
        description: "Reset viewable area to show selected keyframe range",
        flag: 0, poll: "graphkeys_viewall_poll", props: INCLUDE_HANDLES },
    OperatorDef { name: "Go to Current Frame", idname: "GRAPH_OT_view_frame",
        description: "Move the view to the current frame",
        flag: 0, poll: "ED_operator_region_graphedit_active", props: &[] },
    OperatorDef { name: "Create Ghost Curves", idname: "GRAPH_OT_ghost_curves_create",
        description: "Create a snapshot (Ghost) of selected F-Curves as a reference for animation tweaking",
        flag: optype::REGISTER | optype::UNDO,
        poll: "graphop_visible_keyframes_poll", props: &[] },
    OperatorDef { name: "Clear Ghost Curves", idname: "GRAPH_OT_ghost_curves_clear",
        description: "Clear F-Curve snapshots (Ghosts) for active Graph Editor",
        flag: optype::REGISTER | optype::UNDO,
        poll: "ED_operator_graphedit_active", props: &[] },
    OperatorDef { name: "Local View", idname: "GRAPH_OT_local_view",
        description: "Isolate selected F-Curves in Graph Editor view",
        flag: optype::UNDO, poll: "graph_local_view_poll",
        props: &[PropDef { name: "frame_selected", kind: "bool",
                           label: "Frame selected", default: "true" }] },
];

/// Minimum key spacing in x; tiny y threshold (upstream zoom guard).
pub const ZOOM_THRESHOLD_X: f32 = 0.000_01;
pub const ZOOM_THRESHOLD_Y: f32 = 0.0001;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect { pub xmin: f32, pub ymin: f32, pub xmax: f32, pub ymax: f32 }
impl Rect {
    pub fn is_valid(self) -> bool {
        self.xmin <= self.xmax && self.ymin <= self.ymax
            && self.xmin.is_finite() && self.ymax.is_finite()
    }
    pub fn sanitize(&mut self) {
        if self.xmin > self.xmax { std::mem::swap(&mut self.xmin, &mut self.xmax); }
        if self.ymin > self.ymax { std::mem::swap(&mut self.ymin, &mut self.ymax); }
    }
    pub fn union(&mut self, other: Rect) {
        self.xmin = self.xmin.min(other.xmin);
        self.ymin = self.ymin.min(other.ymin);
        self.xmax = self.xmax.max(other.xmax);
        self.ymax = self.ymax.max(other.ymax);
    }
    pub fn union_x(&mut self, x: f32) {
        self.xmin = self.xmin.min(x); self.xmax = self.xmax.max(x);
    }
    pub fn union_y(&mut self, y: f32) {
        self.ymin = self.ymin.min(y); self.ymax = self.ymax.max(y);
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Key { pub frame: f32, pub value: f32,
                 pub left: [f32; 2], pub right: [f32; 2], pub selected: bool }
#[derive(Clone, Debug, Default)]
pub struct FCurve {
    pub keys: Vec<Key>, pub selected: bool, pub visible: bool,
    pub local_view_bit: u16, pub ghost: Vec<[f32; 2]>,
    /// NLA time remap: scene_frame = offset + scale * key_frame.
    pub nla_offset: f32, pub nla_scale: f32,
    /// Unit mapping for values: mapped = offset + scale * value.
    pub unit_offset: f32, pub unit_scale: f32,
}
impl FCurve {
    pub fn new(keys: Vec<Key>) -> Self {
        Self { keys, visible: true, nla_scale: 1.0, unit_scale: 1.0,
               ..Default::default() }
    }
    fn map_x(&self, x: f32) -> f32 { self.nla_offset + self.nla_scale * x }
    fn map_y(&self, y: f32) -> f32 { self.unit_offset + self.unit_scale * y }
}

pub fn keyframe_bounds_defaults(playback: Option<(i32, i32)>) -> Rect {
    let (xmin, xmax) = match playback {
        Some((start, end)) => (start as f32, (end as f32).max(start as f32 + 1.0)),
        None => (-5.0, 100.0),
    };
    Rect { xmin, ymin: -5.0, xmax, ymax: 5.0 }
}

pub fn calculate_keyframe_bounds(curves: &[FCurve], only_selected: bool,
                                 include_handles: bool) -> Option<Rect> {
    if curves.is_empty() { return None; }
    let mut bounds = Rect { xmin: f32::INFINITY, ymin: f32::INFINITY,
                            xmax: f32::NEG_INFINITY, ymax: f32::NEG_INFINITY };
    let mut found = false;
    for fcu in curves {
        let mut fb: Option<Rect> = None;
        for key in &fcu.keys {
            if only_selected && !key.selected { continue; }
            let mut r = Rect { xmin: key.frame, ymin: key.value,
                               xmax: key.frame, ymax: key.value };
            if include_handles {
                r.union_x(key.left[0]); r.union_y(key.left[1]);
                r.union_x(key.right[0]); r.union_y(key.right[1]);
            }
            match &mut fb { Some(b) => b.union(r), None => fb = Some(r) }
        }
        if let Some(mut fb) = fb {
            fb.xmin = fcu.map_x(fb.xmin); fb.xmax = fcu.map_x(fb.xmax);
            fb.ymin = fcu.map_y(fb.ymin); fb.ymax = fcu.map_y(fb.ymax);
            fb.sanitize();
            bounds.union(fb);
            found = true;
        }
    }
    if found && bounds.is_valid() { Some(bounds) } else { None }
}

pub fn get_graph_keyframe_extents(curves: &[FCurve], playback: Option<(i32, i32)>,
                                  only_selected: bool, include_handles: bool) -> Rect {
    match calculate_keyframe_bounds(curves, only_selected, include_handles) {
        Some(mut b) => {
            if (b.xmax - b.xmin).abs() < ZOOM_THRESHOLD_X {
                b.xmin -= ZOOM_THRESHOLD_X / 2.0;
                b.xmax += ZOOM_THRESHOLD_X / 2.0;
            }
            if (b.ymax - b.ymin).abs() < ZOOM_THRESHOLD_Y {
                b.ymin -= ZOOM_THRESHOLD_Y / 2.0;
                b.ymax += ZOOM_THRESHOLD_Y / 2.0;
            }
            b
        }
        None => keyframe_bounds_defaults(playback),
    }
}

/// Pad bounds by half the distance to neighbouring keys of selected keys.
pub fn add_contextual_padding(curves: &[FCurve], pad_x: bool, pad_y: bool,
                              bounds: &mut Rect) {
    if !pad_x && !pad_y { return; }
    for fcu in curves {
        for (i, key) in fcu.keys.iter().enumerate() {
            if !key.selected { continue; }
            let kx = key.frame;
            let ky = fcu.map_y(key.value);
            if i > 0 {
                let prev = &fcu.keys[i - 1];
                if pad_x { bounds.union_x(kx - (kx - prev.frame) / 2.0); }
                if pad_y {
                    let pad = (fcu.map_y(prev.value) - ky).abs() / 2.0;
                    bounds.union_y(ky - pad); bounds.union_y(ky + pad);
                }
            }
            if i + 1 < fcu.keys.len() {
                let next = &fcu.keys[i + 1];
                if pad_x { bounds.union_x(kx + (next.frame - kx) / 2.0); }
                if pad_y {
                    let pad = (fcu.map_y(next.value) - ky).abs() / 2.0;
                    bounds.union_y(ky - pad); bounds.union_y(ky + pad);
                }
            }
        }
    }
}

pub fn get_graph_view_bounds(curves: &[FCurve], playback: Option<(i32, i32)>,
                             only_selected: bool, include_handles: bool) -> Rect {
    let mut bounds = get_graph_keyframe_extents(curves, playback,
                                                only_selected, include_handles);
    if only_selected {
        add_contextual_padding(curves, true, true, &mut bounds);
    }
    bounds
}

#[derive(Clone, Debug, Default)]
pub struct Scene {
    pub preview_range: Option<(i32, i32)>, pub current_frame: i32,
}
pub fn graphkeys_previewrange_exec(scene: &mut Scene, curves: &[FCurve]) -> bool {
    match calculate_keyframe_bounds(curves, true, false) {
        Some(b) => {
            scene.preview_range = Some((b.xmin.floor() as i32, b.xmax.ceil() as i32));
            true
        }
        None => false,
    }
}
pub fn graphkeys_viewall_poll(graphedit_active: bool, region_active: bool) -> bool {
    graphedit_active && region_active
}
/// Frame all/selected: bounds plus a small x margin (2% each side).
pub fn graphkeys_viewall(curves: &[FCurve], playback: Option<(i32, i32)>,
                         only_selected: bool, include_handles: bool) -> Rect {
    let mut b = get_graph_view_bounds(curves, playback, only_selected, include_handles);
    let margin = ((b.xmax - b.xmin) * 0.02).max(1.0);
    b.xmin -= margin; b.xmax += margin;
    b
}
pub fn graphkeys_viewall_exec(curves: &[FCurve], playback: Option<(i32, i32)>,
                              include_handles: bool) -> Rect {
    graphkeys_viewall(curves, playback, false, include_handles)
}
pub fn graphkeys_view_selected_exec(curves: &[FCurve], playback: Option<(i32, i32)>,
                                    include_handles: bool) -> Rect {
    graphkeys_viewall(curves, playback, true, include_handles)
}
/// Shift view horizontally so the current frame is centred, width kept.
pub fn graphkeys_view_frame_exec(cur: Rect, current_frame: i32) -> Rect {
    let width = cur.xmax - cur.xmin;
    let cx = current_frame as f32;
    Rect { xmin: cx - width / 2.0, xmax: cx + width / 2.0, ..cur }
}

/// Snapshot selected curves as ghost polylines over [start, end].
pub fn create_ghost_curves(curves: &mut [FCurve], start: i32, end: i32,
                           eval: &dyn Fn(&FCurve, f32) -> f32) -> bool {
    if end < start { return false; }
    for fcu in curves.iter_mut() {
        if !fcu.selected { continue; }
        fcu.ghost = (start..=end)
            .map(|f| [f as f32, fcu.map_y(eval(fcu, f as f32))]).collect();
    }
    true
}
pub fn graphkeys_create_ghostcurves_exec(curves: &mut [FCurve],
                                         visible_range: (i32, i32),
                                         eval: &dyn Fn(&FCurve, f32) -> f32) -> bool {
    create_ghost_curves(curves, visible_range.0, visible_range.1, eval)
}
pub fn graphkeys_clear_ghostcurves_exec(curves: &mut [FCurve]) -> bool {
    for fcu in curves { fcu.ghost.clear(); }
    true
}

/// First unused local-view bit (1..=15), 0 when all taken.
pub fn find_free_localview_bit(used_bits: u16) -> u16 {
    (1..16).map(|i| 1u16 << i).find(|bit| used_bits & bit == 0).unwrap_or(0)
}
pub fn local_view_enter(curves: &mut [FCurve], used_bits: u16) -> Option<u16> {
    let bit = find_free_localview_bit(used_bits);
    if bit == 0 { return None; }
    for fcu in curves.iter_mut() {
        if fcu.selected { fcu.local_view_bit |= bit; }
    }
    Some(bit)
}
pub fn local_view_exit(curves: &mut [FCurve], bit: u16) {
    for fcu in curves { fcu.local_view_bit &= !bit; }
}
pub fn graph_local_view_poll(graphedit_active: bool, any_selected: bool,
                             in_local_view: bool) -> bool {
    graphedit_active && (any_selected || in_local_view)
}
/// Toggle local view; returns the active bit after the operation.
pub fn graph_local_view_exec(curves: &mut [FCurve], used_bits: u16,
                             current_bit: u16) -> u16 {
    if current_bit != 0 {
        local_view_exit(curves, current_bit);
        0
    } else {
        local_view_enter(curves, used_bits).unwrap_or(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn key(f: f32, v: f32, sel: bool) -> Key {
        Key { frame: f, value: v, left: [f - 1.0, v], right: [f + 1.0, v], selected: sel }
    }
    #[test] fn bounds_and_defaults() {
        let curves = vec![FCurve::new(vec![key(0.0, 0.0, true), key(10.0, 2.0, false)])];
        let b = get_graph_keyframe_extents(&curves, Some((1, 250)), false, false);
        assert_eq!((b.xmin, b.xmax, b.ymax), (0.0, 10.0, 2.0));
        let d = get_graph_keyframe_extents(&[], Some((5, 5)), false, false);
        assert_eq!((d.xmin, d.xmax, d.ymin, d.ymax), (5.0, 6.0, -5.0, 5.0));
        let single = vec![FCurve::new(vec![key(3.0, 1.0, true)])];
        let s = get_graph_keyframe_extents(&single, None, false, false);
        assert!(s.xmax > s.xmin && s.ymax > s.ymin);
    }
    #[test] fn preview_and_frame() {
        let curves = vec![FCurve::new(vec![key(2.2, 0.0, true), key(8.8, 1.0, true)])];
        let mut scene = Scene::default();
        assert!(graphkeys_previewrange_exec(&mut scene, &curves));
        assert_eq!(scene.preview_range, Some((2, 9)));
        let cur = Rect { xmin: 0.0, ymin: -1.0, xmax: 10.0, ymax: 1.0 };
        let moved = graphkeys_view_frame_exec(cur, 20);
        assert_eq!((moved.xmin, moved.xmax), (15.0, 25.0));
    }
    #[test] fn ghost_and_local() {
        let mut curves = vec![FCurve::new(vec![key(0.0, 0.0, true)])];
        curves[0].selected = true;
        assert!(create_ghost_curves(&mut curves, 0, 2, &|_, f| f * 2.0));
        assert_eq!(curves[0].ghost.len(), 3);
        assert!(graphkeys_clear_ghostcurves_exec(&mut curves));
        assert!(curves[0].ghost.is_empty());
        assert_eq!(find_free_localview_bit(0), 2);
        let bit = graph_local_view_exec(&mut curves, 0, 0);
        assert_eq!(curves[0].local_view_bit, bit);
        assert_eq!(graph_local_view_exec(&mut curves, bit, bit), 0);
        assert_eq!(curves[0].local_view_bit, 0);
    }
}
