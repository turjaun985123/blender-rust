//! Rust conversion of Blender `node_view.cc`: framing nodes (view all /
//! selected), compositor backdrop move/zoom/fit and backdrop color sampling.
//! View2D transforms modelled over stand-ins; draw callbacks omitted.
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_node/node_view.cc";
pub const ORIGINAL_LINES: u32 = 798;
pub const STATUS: &str = "written-partial: region draw callbacks, modal event loop and ImBuf pixel access omitted; operator tables, framing, backdrop transform and sampling math modelled";
pub const OPTYPE_BLOCKING: u32 = 1 << 5;
pub const OPTYPE_GRAB_CURSOR_XY: u32 = 1 << 10;
pub const NODE_SELECT: i32 = 1 << 0;
pub const SNODE_BACKDRAW: i32 = 1 << 1; // DNA_space_types.h SpaceNode flag
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PropertyDef { pub identifier: &'static str, pub label: &'static str, pub kind: &'static str,
    pub default_value: &'static str, pub range: Option<(f32, f32)> }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OperatorDef { pub name: &'static str, pub idname: &'static str, pub description: &'static str,
    pub poll: &'static str, pub exec: Option<&'static str>, pub invoke: Option<&'static str>,
    pub modal: Option<&'static str>, pub cancel: Option<&'static str>, pub flags: u32,
    pub properties: &'static [PropertyDef] }
const fn op(name: &'static str, idname: &'static str, desc: &'static str, poll: &'static str,
            flags: u32) -> OperatorDef {
    OperatorDef { name, idname, description: desc, poll, exec: None, invoke: None,
        modal: None, cancel: None, flags, properties: &[] } }
pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef { exec: Some("node_view_all_exec"),
        ..op("Frame All", "NODE_OT_view_all", "Resize view so you can see all nodes",
             "space_node_active_view_poll", 0) },
    OperatorDef { exec: Some("node_view_selected_exec"),
        ..op("Frame Selected", "NODE_OT_view_selected", "Resize view so you can see selected nodes",
             "space_node_active_view_poll", 0) },
    OperatorDef { invoke: Some("snode_bg_viewmove_invoke"), modal: Some("snode_bg_viewmove_modal"),
        cancel: Some("snode_bg_viewmove_cancel"),
        ..op("Background Image Move", "NODE_OT_backimage_move", "Move node backdrop",
             "space_node_composite_active_view_poll", OPTYPE_BLOCKING | OPTYPE_GRAB_CURSOR_XY) },
    OperatorDef { invoke: Some("backimage_zoom_invoke"), exec: Some("backimage_zoom_exec"),
        properties: &[
            PropertyDef { identifier: "factor", label: "Factor", kind: "float",
                default_value: "1.2", range: Some((0.0, 10.0)) },
            PropertyDef { identifier: "use_mouse_pos", label: "Use Mouse Position", kind: "bool",
                default_value: "true", range: None }],
        ..op("Background Image Zoom", "NODE_OT_backimage_zoom", "Zoom in/out the background image",
             "space_node_composite_active_view_poll", OPTYPE_BLOCKING) },
    OperatorDef { exec: Some("backimage_fit_exec"),
        ..op("Background Image Fit", "NODE_OT_backimage_fit", "Fit the background image to the view",
             "space_node_composite_active_view_poll", OPTYPE_BLOCKING) },
    OperatorDef { invoke: Some("sample_invoke"), modal: Some("sample_modal"),
        cancel: Some("sample_cancel"),
        ..op("Backimage Sample", "NODE_OT_backimage_sample", "Use mouse to sample background image",
             "space_node_active_view_poll", OPTYPE_BLOCKING) },
];
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Rect { pub xmin: f32, pub xmax: f32, pub ymin: f32, pub ymax: f32 }
impl Rect {
    pub fn union(&self, o: &Rect) -> Rect { Rect {
        xmin: self.xmin.min(o.xmin), xmax: self.xmax.max(o.xmax),
        ymin: self.ymin.min(o.ymin), ymax: self.ymax.max(o.ymax) } }
    pub fn width(&self) -> f32 { self.xmax - self.xmin }
    pub fn height(&self) -> f32 { self.ymax - self.ymin }
    pub fn center(&self) -> [f32; 2] { [(self.xmin + self.xmax) / 2.0, (self.ymin + self.ymax) / 2.0] }
}
#[derive(Debug, Clone, PartialEq)]
pub struct Node { pub rect: Rect, pub flag: i32 }
#[derive(Debug, Clone, PartialEq)]
pub struct SpaceNode {
    pub flag: i32, pub is_compositor: bool, pub has_edit_tree: bool,
    pub zoom: f32, pub xof: f32, pub yof: f32, pub nodes: Vec<Node>,
}
impl Default for SpaceNode {
    fn default() -> Self { Self { flag: 0, is_compositor: false, has_edit_tree: false,
        zoom: 1.0, xof: 0.0, yof: 0.0, nodes: Vec::new() } } }
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Region { pub winx: f32, pub winy: f32, pub sizex: f32, pub sizey: f32 }
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct View2D { pub cur: Rect, pub smooth_viewtx: i32 }
pub fn space_node_active_view_poll(space: Option<&SpaceNode>) -> bool {
    space.map(|s| s.has_edit_tree).unwrap_or(false) }
pub fn space_node_composite_active_view_poll(space: Option<&SpaceNode>) -> bool {
    space.map(|s| s.has_edit_tree && s.is_compositor).unwrap_or(false) }
/// Frame nodes whose flag contains `node_flag` (0 = all). Returns the new
/// view rect, padded, or `None` when nothing matches.
pub fn space_node_view_flag(space: &SpaceNode, region: &Region, node_flag: i32,
                            smooth_viewtx: i32) -> Option<View2D> {
    let mut bounds: Option<Rect> = None;
    for node in &space.nodes {
        if node_flag == 0 || node.flag & node_flag == node_flag {
            bounds = Some(match bounds { None => node.rect, Some(b) => b.union(&node.rect) });
        }
    }
    let bounds = bounds?;
    // Keep region aspect: expand the smaller dimension around the center.
    let pad = 40.0;
    let mut w = bounds.width() + pad * 2.0;
    let mut h = bounds.height() + pad * 2.0;
    let aspect = if region.winy > 0.0 { region.winx / region.winy } else { 1.0 };
    if w / h.max(1.0) < aspect { w = h * aspect; } else { h = w / aspect; }
    let c = bounds.center();
    Some(View2D { cur: Rect { xmin: c[0] - w / 2.0, xmax: c[0] + w / 2.0,
        ymin: c[1] - h / 2.0, ymax: c[1] + h / 2.0 }, smooth_viewtx })
}
pub fn node_view_all_exec(space: &SpaceNode, region: &Region, smooth: i32) -> Option<View2D> {
    space_node_view_flag(space, region, 0, smooth) }
pub fn node_view_selected_exec(space: &SpaceNode, region: &Region, smooth: i32) -> Option<View2D> {
    space_node_view_flag(space, region, NODE_SELECT, smooth) }
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NodeViewMove { pub xmin: f32, pub xmax: f32, pub ymin: f32, pub ymax: f32,
    pub xof_orig: f32, pub yof_orig: f32 }
/// Backdrop move limits derived from region and image size at current zoom.
pub fn snode_bg_viewmove_init(space: &SpaceNode, region: &Region, image: [f32; 2]) -> NodeViewMove {
    let pad = 20.0;
    NodeViewMove {
        xmin: -(region.winx / 2.0) - image[0] * 0.5 * space.zoom + pad,
        xmax: (region.winx / 2.0) + image[0] * 0.5 * space.zoom - pad,
        ymin: -(region.winy / 2.0) - image[1] * 0.5 * space.zoom + pad,
        ymax: (region.winy / 2.0) + image[1] * 0.5 * space.zoom - pad,
        xof_orig: space.xof, yof_orig: space.yof }
}
pub fn snode_bg_viewmove_modal(space: &mut SpaceNode, limits: &NodeViewMove, delta: [f32; 2]) {
    space.xof = (limits.xof_orig + delta[0]).clamp(limits.xmin, limits.xmax);
    space.yof = (limits.yof_orig + delta[1]).clamp(limits.ymin, limits.ymax);
}
pub fn snode_bg_viewmove_cancel(space: &mut SpaceNode, limits: &NodeViewMove) {
    space.xof = limits.xof_orig; space.yof = limits.yof_orig; }
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BackImageZoomData { pub factor: f32, pub offset: [f32; 2] }
pub fn backimage_zoom_init(space: &SpaceNode, factor: f32) -> BackImageZoomData {
    BackImageZoomData { factor, offset: [space.xof, space.yof] } }
pub fn backimage_zoom_exec(space: &mut SpaceNode, data: &BackImageZoomData) {
    space.zoom *= data.factor;
    space.xof = data.offset[0]; space.yof = data.offset[1];
}
/// Zoom keeping the image point under the mouse stationary.
pub fn backimage_zoom_invoke(space: &mut SpaceNode, factor: f32, use_mouse_pos: bool,
                             mouse: [f32; 2], image_center: [f32; 2]) {
    let mut data = backimage_zoom_init(space, factor);
    if use_mouse_pos {
        data.offset = [space.xof + (mouse[0] - image_center[0]) * (1.0 - factor),
                       space.yof + (mouse[1] - image_center[1]) * (1.0 - factor)];
    }
    backimage_zoom_exec(space, &data);
}
pub fn backimage_fit_exec(space: &mut SpaceNode, region: &Region, image: [f32; 2], ui_scale: f32) -> bool {
    if image[0] <= 0.0 || image[1] <= 0.0 || space.zoom == 0.0 { return false; }
    let pad = 20.0;
    let facx = (region.sizex - pad) / (image[0] * space.zoom);
    let facy = (region.sizey - pad) / (image[1] * space.zoom);
    space.zoom *= facx.min(facy) * ui_scale;
    space.xof = 0.0; space.yof = 0.0;
    true
}
#[derive(Debug, Clone, PartialEq)]
pub struct ImageBuffer { pub x: i32, pub y: i32, pub pixels: Vec<[f32; 4]>,
    pub display_offset: Option<[i32; 2]> }
/// Normalized backdrop position for a region-space mouse coordinate.
pub fn ed_space_node_get_position(space: &SpaceNode, region: &Region, mouse: [f32; 2],
                                  image: &ImageBuffer) -> Option<[f32; 2]> {
    if !space.is_compositor || space.flag & SNODE_BACKDRAW == 0 { return None; }
    let bufx = image.x as f32 * space.zoom;
    let bufy = image.y as f32 * space.zoom;
    if bufx == 0.0 || bufy == 0.0 { return None; }
    let mut fpos = [(mouse[0] - region.winx / 2.0 - space.xof) / bufx + 0.5,
                    (mouse[1] - region.winy / 2.0 - space.yof) / bufy + 0.5];
    if let Some(offset) = image.display_offset {
        fpos[0] -= offset[0] as f32 / image.x as f32;
        fpos[1] -= offset[1] as f32 / image.y as f32;
    }
    Some(fpos)
}
pub fn ed_space_node_color_sample(space: &SpaceNode, region: &Region, mouse: [f32; 2],
                                  image: &ImageBuffer) -> Option<[f32; 4]> {
    let fpos = ed_space_node_get_position(space, region, mouse, image)?;
    if !(0.0..=1.0).contains(&fpos[0]) || !(0.0..=1.0).contains(&fpos[1]) { return None; }
    let px = ((fpos[0] * image.x as f32) as i32).clamp(0, image.x - 1);
    let py = ((fpos[1] * image.y as f32) as i32).clamp(0, image.y - 1);
    image.pixels.get((py * image.x + px) as usize).copied()
}
#[derive(Debug, Clone, PartialEq)]
pub struct ImageSampleInfo { pub color: [f32; 4], pub active: bool }
pub fn sample_apply(info: &mut ImageSampleInfo, space: &SpaceNode, region: &Region,
                    mouse: [f32; 2], image: &ImageBuffer) -> bool {
    match ed_space_node_color_sample(space, region, mouse, image) {
        Some(color) => { info.color = color; info.active = true; true }
        None => { info.active = false; false }
    }
}
pub fn sample_exit(info: &mut ImageSampleInfo) { info.active = false; }
pub fn sample_invoke(space: &SpaceNode) -> bool {
    space.is_compositor && space.flag & SNODE_BACKDRAW != 0 }
#[cfg(test)]
mod tests {
    use super::*;
    fn space() -> SpaceNode {
        SpaceNode { flag: SNODE_BACKDRAW, is_compositor: true, has_edit_tree: true, zoom: 1.0,
            xof: 0.0, yof: 0.0, nodes: vec![
                Node { rect: Rect { xmin: 0.0, xmax: 100.0, ymin: 0.0, ymax: 50.0 }, flag: NODE_SELECT },
                Node { rect: Rect { xmin: 300.0, xmax: 400.0, ymin: 0.0, ymax: 50.0 }, flag: 0 }] } }
    fn region() -> Region { Region { winx: 800.0, winy: 600.0, sizex: 800.0, sizey: 600.0 } }
    #[test] fn operators() {
        assert_eq!(OPERATORS.len(), 6);
        let zoom = OPERATORS.iter().find(|o| o.idname == "NODE_OT_backimage_zoom").unwrap();
        assert_eq!(zoom.properties[0].default_value, "1.2");
        assert_eq!(zoom.properties[0].range, Some((0.0, 10.0)));
    }
    #[test] fn framing() {
        let all = node_view_all_exec(&space(), &region(), 0).unwrap();
        let sel = node_view_selected_exec(&space(), &region(), 0).unwrap();
        assert!(all.cur.width() > sel.cur.width());
        assert_eq!(sel.cur.center(), [50.0, 25.0]);
        let mut empty = space(); empty.nodes.clear();
        assert!(node_view_all_exec(&empty, &region(), 0).is_none());
    }
    #[test] fn backdrop_move_zoom_fit() {
        let mut s = space();
        let limits = snode_bg_viewmove_init(&s, &region(), [200.0, 100.0]);
        snode_bg_viewmove_modal(&mut s, &limits, [10_000.0, 0.0]);
        assert_eq!(s.xof, limits.xmax);
        snode_bg_viewmove_cancel(&mut s, &limits);
        assert_eq!(s.xof, 0.0);
        backimage_zoom_invoke(&mut s, 1.2, false, [0.0, 0.0], [0.0, 0.0]);
        assert!((s.zoom - 1.2).abs() < 1e-6);
        assert!(backimage_fit_exec(&mut s, &region(), [200.0, 100.0], 1.0));
    }
    #[test] fn sampling() {
        let s = space();
        let image = ImageBuffer { x: 2, y: 1, pixels: vec![[1.0, 0.0, 0.0, 1.0], [0.0, 1.0, 0.0, 1.0]], display_offset: None };
        // Center of region maps to image center boundary; left-of-center is red.
        let color = ed_space_node_color_sample(&s, &region(), [399.0, 300.0], &image).unwrap();
        assert_eq!(color, [1.0, 0.0, 0.0, 1.0]);
        assert!(ed_space_node_color_sample(&s, &region(), [-10_000.0, 300.0], &image).is_none());
        let mut no_draw = space(); no_draw.flag = 0;
        assert!(!sample_invoke(&no_draw));
    }
}
