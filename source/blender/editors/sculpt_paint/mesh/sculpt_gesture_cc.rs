//! Sculpt gesture initialization, affected tests and apply dispatch.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/sculpt_gesture.cc";
pub const ORIGINAL_LINES: u32 = 473;
pub const STATUS: &str = "written-partial: ViewContext projection, WM gesture modal handling, symmetry passes and PBVH node gathering replaced by stand-in transforms and node lists";
pub type Float2 = [f32; 2];
pub type Float3 = [f32; 3];
pub type Float4 = [f32; 4];
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum ShapeType { #[default] Box = 0, Lasso = 1, Line = 2 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum SelectionType { #[default] Inside = 0, Outside = 1 }
#[derive(Clone, Debug, Default)]
pub struct LassoData {
    pub boundbox: [i32; 4],
    pub width: i32,
    pub mask_px: Vec<bool>,
}
#[derive(Clone, Debug, Default)]
pub struct LineData {
    pub true_plane: Float4,
    pub plane: Float4,
    pub side_plane: [Float4; 2],
    pub true_side_plane: [Float4; 2],
    pub use_side_planes: bool,
    pub flip: bool,
}
#[derive(Clone, Debug, Default)]
pub struct GestureData {
    pub shape_type: ShapeType,
    pub front_faces_only: bool,
    pub selection_type: SelectionType,
    pub gesture_points: Vec<Float2>,
    pub view_normal: Float3,
    pub true_view_normal: Float3,
    pub view_origin: Float3,
    pub true_view_origin: Float3,
    pub clip_planes: [Float4; 4],
    pub true_clip_planes: [Float4; 4],
    pub lasso: LassoData,
    pub line: LineData,
    pub node_mask: Vec<usize>,
}
pub fn operator_properties(shape_type: ShapeType) -> Vec<&'static str> {
    let mut props = vec!["use_front_faces_only", "selection_type"];
    match shape_type {
        ShapeType::Box => props.extend(["xmin", "xmax", "ymin", "ymax"]),
        ShapeType::Lasso => props.push("path"),
        ShapeType::Line => props.extend(["xstart", "ystart", "xend", "yend", "flip"]),
    }
    props
}
fn init_common(shape_type: ShapeType, front_faces_only: bool,
    selection_type: SelectionType, view_normal: Float3, view_origin: Float3) -> GestureData {
    GestureData {
        shape_type, front_faces_only, selection_type,
        view_normal, true_view_normal: view_normal,
        view_origin, true_view_origin: view_origin,
        ..Default::default()
    }
}
/// Point-in-polygon rasterization of the lasso/polyline path into mask_px.
fn rasterize_path(points: &[Float2]) -> LassoData {
    if points.is_empty() { return LassoData::default(); }
    let (mut xmin, mut ymin, mut xmax, mut ymax) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for p in points {
        xmin = xmin.min(p[0]); ymin = ymin.min(p[1]);
        xmax = xmax.max(p[0]); ymax = ymax.max(p[1]);
    }
    let (x0, y0, x1, y1) = (xmin.floor() as i32, ymin.floor() as i32,
        xmax.ceil() as i32, ymax.ceil() as i32);
    let width = (x1 - x0).max(0);
    let height = (y1 - y0).max(0);
    let mut mask_px = vec![false; (width * height) as usize];
    for y in 0..height {
        for x in 0..width {
            let p = [x0 as f32 + x as f32 + 0.5, y0 as f32 + y as f32 + 0.5];
            // Even-odd ray cast.
            let mut inside = false;
            let mut j = points.len() - 1;
            for i in 0..points.len() {
                let (a, b) = (points[i], points[j]);
                if (a[1] > p[1]) != (b[1] > p[1])
                    && p[0] < (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) + a[0] {
                    inside = !inside;
                }
                j = i;
            }
            mask_px[(y * width + x) as usize] = inside;
        }
    }
    LassoData { boundbox: [x0, y0, x1, y1], width, mask_px }
}
pub fn init_from_box(rect: [i32; 4], front_faces_only: bool,
    selection_type: SelectionType, view_normal: Float3, view_origin: Float3) -> GestureData {
    let mut data = init_common(ShapeType::Box, front_faces_only, selection_type,
        view_normal, view_origin);
    let [xmin, ymin, xmax, ymax] = rect;
    data.gesture_points = vec![[xmin as f32, ymin as f32], [xmax as f32, ymin as f32],
        [xmax as f32, ymax as f32], [xmin as f32, ymax as f32]];
    data.lasso = rasterize_path(&data.gesture_points.clone());
    data
}
pub fn init_from_lasso(points: Vec<Float2>, front_faces_only: bool,
    selection_type: SelectionType, view_normal: Float3, view_origin: Float3) -> GestureData {
    let mut data = init_common(ShapeType::Lasso, front_faces_only, selection_type,
        view_normal, view_origin);
    data.lasso = rasterize_path(&points);
    data.gesture_points = points;
    data
}
/// Polyline gestures share the lasso shape handling upstream.
pub fn init_from_polyline(points: Vec<Float2>, front_faces_only: bool,
    selection_type: SelectionType, view_normal: Float3, view_origin: Float3) -> GestureData {
    init_from_lasso(points, front_faces_only, selection_type, view_normal, view_origin)
}
fn plane_from_points(a: Float3, b: Float3, c: Float3) -> Float4 {
    let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
    let n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
    let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
    if len == 0.0 { return [0.0; 4]; }
    let n = [n[0] / len, n[1] / len, n[2] / len];
    [n[0], n[1], n[2], -(n[0] * a[0] + n[1] * a[1] + n[2] * a[2])]
}
/// Line gesture: plane through the segment extruded along the view normal,
/// plus side planes limiting action to the segment length.
pub fn init_from_line(start: Float3, end: Float3, flip: bool, use_side_planes: bool,
    front_faces_only: bool, selection_type: SelectionType,
    view_normal: Float3, view_origin: Float3) -> GestureData {
    let mut data = init_common(ShapeType::Line, front_faces_only, selection_type,
        view_normal, view_origin);
    let far = [start[0] + view_normal[0] * 10.0, start[1] + view_normal[1] * 10.0,
        start[2] + view_normal[2] * 10.0];
    let mut plane = plane_from_points(start, end, far);
    if flip { for c in plane.iter_mut() { *c = -*c; } }
    let dir = [end[0] - start[0], end[1] - start[1], end[2] - start[2]];
    let side = |p: Float3, sign: f32| -> Float4 {
        let len = (dir[0] * dir[0] + dir[1] * dir[1] + dir[2] * dir[2]).sqrt();
        if len == 0.0 { return [0.0; 4]; }
        let n = [sign * dir[0] / len, sign * dir[1] / len, sign * dir[2] / len];
        [n[0], n[1], n[2], -(n[0] * p[0] + n[1] * p[1] + n[2] * p[2])]
    };
    data.line = LineData {
        true_plane: plane, plane,
        side_plane: [side(start, 1.0), side(end, -1.0)],
        true_side_plane: [side(start, 1.0), side(end, -1.0)],
        use_side_planes, flip,
    };
    data
}
pub fn flip_plane(plane: &mut Float4) {
    for c in plane.iter_mut() { *c = -*c; }
}
fn plane_side(plane: &Float4, p: &Float3) -> f32 {
    plane[0] * p[0] + plane[1] * p[1] + plane[2] * p[2] + plane[3]
}
/// Lasso test in screen space; `screen_pos` is the projected position.
pub fn is_affected_lasso(data: &GestureData, screen_pos: Float2) -> bool {
    let [xmin, ymin, xmax, ymax] = data.lasso.boundbox;
    let (x, y) = (screen_pos[0] as i32, screen_pos[1] as i32);
    if x < xmin || x >= xmax || y < ymin || y >= ymax { return false; }
    let idx = ((y - ymin) * data.lasso.width + (x - xmin)) as usize;
    data.lasso.mask_px.get(idx).copied().unwrap_or(false)
}
pub fn is_affected(data: &GestureData, position: &Float3, normal: &Float3,
    screen_pos: Float2) -> bool {
    let dot = normal[0] * data.view_normal[0] + normal[1] * data.view_normal[1]
        + normal[2] * data.view_normal[2];
    if data.front_faces_only && dot < 0.0 { return false; }
    let inside = match data.shape_type {
        ShapeType::Box | ShapeType::Lasso => is_affected_lasso(data, screen_pos),
        ShapeType::Line => {
            plane_side(&data.line.plane, position) > 0.0
                && (!data.line.use_side_planes
                    || (plane_side(&data.line.side_plane[0], position) > 0.0
                        && plane_side(&data.line.side_plane[1], position) > 0.0))
        }
    };
    match data.selection_type {
        SelectionType::Inside => inside,
        SelectionType::Outside => !inside,
    }
}
pub fn filter_factors(data: &GestureData, positions: &[Float3], normals: &[Float3],
    screen_positions: &[Float2], factors: &mut [f32]) {
    for (i, factor) in factors.iter_mut().enumerate() {
        let affected = positions.get(i).map_or(false, |p| {
            is_affected(data, p, normals.get(i).unwrap_or(&[0.0; 3]),
                screen_positions.get(i).copied().unwrap_or([0.0; 2]))
        });
        if !affected { *factor = 0.0; }
    }
}
/// Nodes whose bounds intersect the gesture (stand-in AABB centers test).
pub fn update_affected_nodes(data: &mut GestureData, node_centers: &[Float3],
    node_screen_centers: &[Float2]) {
    data.node_mask = node_centers.iter().enumerate()
        .filter(|(i, c)| is_affected(data, c, &[0.0; 3],
            node_screen_centers.get(*i).copied().unwrap_or([0.0; 2])))
        .map(|(i, _)| i).collect();
}
/// Apply dispatch: begin, apply per symmetry pass, end.
pub fn apply(data: &mut GestureData, symmetry_passes: u32,
    begin: &mut dyn FnMut(&mut GestureData),
    apply_pass: &mut dyn FnMut(&mut GestureData),
    end: &mut dyn FnMut(&mut GestureData)) {
    begin(data);
    for _ in 0..symmetry_passes.max(1) { apply_pass(data); }
    end(data);
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn box_lasso_and_line_tests() {
        let data = init_from_box([0, 0, 10, 10], false, SelectionType::Inside,
            [0.0, 0.0, 1.0], [0.0; 3]);
        assert!(is_affected(&data, &[0.0; 3], &[0.0, 0.0, 1.0], [5.0, 5.0]));
        assert!(!is_affected(&data, &[0.0; 3], &[0.0, 0.0, 1.0], [50.0, 5.0]));
        let line = init_from_line([0.0; 3], [1.0, 0.0, 0.0], false, true,
            false, SelectionType::Inside, [0.0, 0.0, 1.0], [0.0; 3]);
        // Points beyond the segment end are excluded by the side planes.
        assert!(!is_affected(&line, &[2.0, 1.0, 0.0], &[0.0, 0.0, 1.0], [0.0; 2]));
    }
}
