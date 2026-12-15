//! Rust equivalent of 3D viewport drawing support: view-matrix update
//! and pixel size, camera/render borders, grid scale and steps, view
//! naming, frame/FPS info text, clipping tests, depth-buffer queries,
//! offscreen-draw defaults, matrix backup/restore, and data-mask
//! decisions. GPU/DRW rendering itself is described, not executed.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_view3d/view3d_draw.cc";
pub const ORIGINAL_LINES: u32 = 2946;
pub const STATUS: &str = "written-partial: GPU/DRW/offscreen rendering and text drawing as descriptors; matrix/grid/clip/depth math implemented";

pub type Vec3 = [f32; 3];
pub type Mat4 = [[f32; 4]; 4];

pub const RV3D_ORTHO: i8 = 0;
pub const RV3D_PERSP: i8 = 1;
pub const RV3D_CAMOB: i8 = 2;
pub const RV3D_VIEW_USER: i8 = 0;
pub const RV3D_VIEW_FRONT: i8 = 1;
pub const RV3D_VIEW_BACK: i8 = 2;
pub const RV3D_VIEW_LEFT: i8 = 3;
pub const RV3D_VIEW_RIGHT: i8 = 4;
pub const RV3D_VIEW_TOP: i8 = 5;
pub const RV3D_VIEW_BOTTOM: i8 = 6;
pub const RV3D_VIEW_CAMERA: i8 = 8;
pub const RV3D_LOCK_ROTATION: u8 = 1 << 0;
pub const CAM_PERSP: i32 = 0;
pub const CAM_ORTHO: i32 = 1;
pub const CAM_PANO: i32 = 2;
pub const CAM_CUSTOM: i32 = 3;
pub const OB_CAMERA: i32 = 11;
pub const STEPS_LEN: usize = 8;

pub fn view_is_axis(view: i8) -> bool {
    (RV3D_VIEW_FRONT..=RV3D_VIEW_BOTTOM).contains(&view)
}

pub fn mat4_identity() -> Mat4 {
    [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]]
}
pub fn mat4_mul(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut r = [[0.0f32; 4]; 4];
    for c in 0..4 { for row in 0..4 {
        r[c][row] = (0..4).map(|k| a[k][row] * b[c][k]).sum();
    } }
    r
}
pub fn mat4_invert(m: &Mat4) -> Option<Mat4> {
    let a = |r: usize, c: usize| m[c][r];
    let det3 = |x: [[f32;3];3]| x[0][0]*(x[1][1]*x[2][2]-x[1][2]*x[2][1])
        - x[0][1]*(x[1][0]*x[2][2]-x[1][2]*x[2][0])
        + x[0][2]*(x[1][0]*x[2][1]-x[1][1]*x[2][0]);
    let mut cof = [[0.0f32;4];4];
    for r in 0..4 { for c in 0..4 {
        let mut sub = [[0.0f32;3];3]; let mut sr = 0;
        for i in 0..4 { if i == r { continue; } let mut sc = 0;
            for j in 0..4 { if j == c { continue; }
                sub[sr][sc] = a(i, j); sc += 1; } sr += 1; }
        cof[r][c] = if (r + c) % 2 == 0 { det3(sub) } else { -det3(sub) };
    } }
    let det: f32 = (0..4).map(|c| a(0, c) * cof[0][c]).sum();
    if det.abs() < 1e-12 { return None; }
    let mut inv = [[0.0f32;4];4];
    for r in 0..4 { for c in 0..4 { inv[c][r] = cof[c][r] / det; } }
    Some(inv)
}

#[derive(Clone, Debug)]
pub struct RegionView3d {
    pub viewmat: Mat4,
    pub winmat: Mat4,
    pub persmat: Mat4,
    pub persinv: Mat4,
    pub viewinv: Mat4,
    pub clip: [[f32; 4]; 6],
    pub clip_local: [[f32; 4]; 6],
    pub persp: i8,
    pub view: i8,
    pub viewlock: u8,
    pub is_persp: bool,
    pub pixsize: f32,
    pub viewcamtexcofac: [f32; 4],
}

impl Default for RegionView3d {
    fn default() -> Self {
        Self { viewmat: mat4_identity(), winmat: mat4_identity(),
               persmat: mat4_identity(), persinv: mat4_identity(),
               viewinv: mat4_identity(), clip: [[0.0;4];6],
               clip_local: [[0.0;4];6], persp: RV3D_PERSP,
               view: RV3D_VIEW_USER, viewlock: 0, is_persp: true,
               pixsize: 1.0, viewcamtexcofac: [1.0,1.0,0.0,0.0] }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect { pub xmin: i32, pub ymin: i32, pub xmax: i32, pub ymax: i32 }
impl Rect {
    pub fn size_x(&self) -> i32 { self.xmax - self.xmin + 1 }
    pub fn size_y(&self) -> i32 { self.ymax - self.ymin + 1 }
    pub fn intersect(&self, other: &Rect) -> Rect {
        Rect { xmin: self.xmin.max(other.xmin),
               ymin: self.ymin.max(other.ymin),
               xmax: self.xmax.min(other.xmax),
               ymax: self.ymax.min(other.ymax) }
    }
}

/// Update derived matrices and pixel size. `camera_border` is the
/// normalized camera frame rect when in camera view (not offscreen).
pub fn ed_view3d_update_viewmat(
    rv3d: &mut RegionView3d, viewmat: Option<Mat4>, winmat: Option<Mat4>,
    rect: Option<Rect>, region_size: [i32; 2], offscreen: bool,
    camera_border: Option<[f32; 4]>)
{
    if let Some(m) = winmat { rv3d.winmat = m; }
    if let Some(m) = viewmat { rv3d.viewmat = m; }
    rv3d.persmat = mat4_mul(&rv3d.winmat, &rv3d.viewmat);
    if let Some(inv) = mat4_invert(&rv3d.persmat) { rv3d.persinv = inv; }
    if let Some(inv) = mat4_invert(&rv3d.viewmat) { rv3d.viewinv = inv; }

    if !offscreen && rv3d.persp == RV3D_CAMOB {
        if let Some(b) = camera_border {
            let (winx, winy) = (region_size[0] as f32, region_size[1] as f32);
            let fac_x = winx / ((b[2] - b[0]) * winx).max(1e-6) * winx / winx;
            // Normalized border: width in pixels is (xmax-xmin).
            let bw = (b[2] - b[0]).max(1e-6);
            let bh = (b[3] - b[1]).max(1e-6);
            let _ = fac_x;
            rv3d.viewcamtexcofac = [
                1.0 / bw, 1.0 / bh,
                -(1.0 / bw) * b[0], -(1.0 / bh) * b[1],
            ];
            let _ = winy;
        }
    } else {
        rv3d.viewcamtexcofac = [1.0, 1.0, 0.0, 0.0];
    }

    let v1 = [rv3d.persmat[0][0], rv3d.persmat[1][0], rv3d.persmat[2][0]];
    let v2 = [rv3d.persmat[0][1], rv3d.persmat[1][1], rv3d.persmat[2][1]];
    let len2 = |v: Vec3| v[0]*v[0] + v[1]*v[1] + v[2]*v[2];
    let len_px = 2.0 / len2(v1).min(len2(v2)).sqrt().max(1e-12);
    let len_sc = match rect {
        Some(r) => r.size_x().max(r.size_y()) as f32,
        None => region_size[0].max(region_size[1]) as f32,
    };
    rv3d.pixsize = len_px / len_sc.max(1.0);
}

/// Stereo is active only with a stereo window, enabled scene stereo,
/// and a camera view (or XR mirror surface).
pub fn stereo3d_active(window_stereo: bool, scene_stereo: bool,
                       persp: i8, xr_mirror: bool) -> bool {
    window_stereo && scene_stereo && (persp == RV3D_CAMOB || xr_mirror)
}

/// Render border in pixels from the normalized border, dashed red.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BorderDraw {
    pub rect_px: [f32; 4],
    pub color: [f32; 4],
    pub dash_width: f32,
    pub udash_factor: f32,
    pub line_width: f32,
}

pub fn render_border_draw(border: [f32; 4], winx: i32, winy: i32)
    -> BorderDraw
{
    BorderDraw {
        rect_px: [border[0] * winx as f32, border[1] * winy as f32,
                  border[2] * winx as f32, border[3] * winy as f32],
        color: [1.0, 0.25, 0.25, 1.0],
        dash_width: 6.0, udash_factor: 0.5, line_width: 1.0,
    }
}

/// Grid scale with unit system: base-unit scalar over unit scale.
pub fn scene_grid_scale(unit_system: bool, base_scalar: f64,
                        scale_length: f32) -> f32 {
    if unit_system && scale_length != 0.0 {
        (base_scalar / scale_length as f64) as f32
    } else { 1.0 }
}
pub fn view3d_grid_scale(grid: f32, unit_system: bool, base_scalar: f64,
                         scale_length: f32) -> f32 {
    grid * scene_grid_scale(unit_system, base_scalar, scale_length)
}

/// Grid step ladder. With units, steps are the unit scalars (largest
/// first), truncated at the base unit for user views; without units,
/// geometric subdivisions, extended three levels in axis views.
pub fn grid_steps(grid: f32, gridsubdiv: i32, view: i8,
                  unit_scalars: Option<&[f64]>, base_index: usize,
                  scale_length: f32) -> ([f32; STEPS_LEN], usize)
{
    let mut steps = [0.0f32; STEPS_LEN];
    if let Some(scalars) = unit_scalars {
        let mut len = scalars.len().min(STEPS_LEN);
        if view == RV3D_VIEW_USER { len = (base_index + 1).min(len); }
        let grid_scale = grid / scale_length.max(1e-12);
        for i in 0..len {
            steps[i] = scalars[len - 1 - i] as f32 * grid_scale;
        }
        for i in len..STEPS_LEN { steps[i] = steps[len - 1]; }
        (steps, len)
    } else {
        let mut grid_scale = grid;
        if view != RV3D_VIEW_USER {
            grid_scale /= (gridsubdiv as f32).powi(3);
        }
        let mut subdiv = 1i32;
        for i in 0..STEPS_LEN {
            steps[i] = grid_scale * subdiv as f32;
            subdiv *= gridsubdiv;
        }
        (steps, STEPS_LEN)
    }
}

/// Effective grid snap scale: in orthographic axis views, snap to the
/// prominently drawn grid level for the current zoom.
pub fn grid_view_scale(grid: f32, gridsubdiv: i32, rv3d: &RegionView3d,
                       region_sizex: i32,
                       unit_scalars: Option<&[f64]>, base_index: usize,
                       base_scalar: f64, scale_length: f32) -> f32
{
    if !rv3d.is_persp && view_is_axis(rv3d.view) {
        let dist = 10.0 * 12.0
            / (region_sizex as f32 * rv3d.winmat[0][0]).abs().max(1e-12);
        let (steps, len) = grid_steps(grid, gridsubdiv, rv3d.view,
                                      unit_scalars, base_index, scale_length);
        let mut i = 0;
        loop {
            if i == len - 1 { break; }
            if steps[i + 1] >= dist { break; }
            i += 1;
        }
        steps[i]
    } else {
        view3d_grid_scale(grid, unit_scalars.is_some(), base_scalar,
                          scale_length)
    }
}

/// Axis-gizmo layout: center near the top-right, draw order sorted by
/// view Z so nearer axes draw last.
pub fn view_axis_layout(rect: Rect, axis_size: f32, unit_x: f32,
                        unit_y: f32, viewinv_z: Vec3)
    -> ([f32; 2], [usize; 3])
{
    let start = [rect.xmax as f32 - (axis_size + unit_x * 1.5),
                 rect.ymax as f32 - (axis_size + unit_y)];
    let mut order = [0usize, 1, 2];
    order.sort_by(|&a, &b| viewinv_z[a].abs()
        .partial_cmp(&viewinv_z[b].abs()).unwrap_or(std::cmp::Ordering::Equal));
    (start, order)
}

/// Viewport name for the info overlay.
pub fn view3d_get_name(view: i8, persp: i8, viewlock: u8,
                       camera: Option<(i32, i32)>) -> &'static str {
    let locked = viewlock & RV3D_LOCK_ROTATION != 0;
    let axis = |plain: &'static str, ortho: &'static str,
                persp_name: &'static str| {
        if locked { plain }
        else if persp == RV3D_ORTHO { ortho } else { persp_name }
    };
    match view {
        RV3D_VIEW_FRONT => axis("Front", "Front Orthographic",
                                "Front Perspective"),
        RV3D_VIEW_BACK => axis("Back", "Back Orthographic",
                               "Back Perspective"),
        RV3D_VIEW_TOP => axis("Top", "Top Orthographic", "Top Perspective"),
        RV3D_VIEW_BOTTOM => axis("Bottom", "Bottom Orthographic",
                                 "Bottom Perspective"),
        RV3D_VIEW_RIGHT => axis("Right", "Right Orthographic",
                                "Right Perspective"),
        RV3D_VIEW_LEFT => axis("Left", "Left Orthographic",
                               "Left Perspective"),
        _ => {
            if persp == RV3D_CAMOB {
                match camera {
                    Some((OB_CAMERA, CAM_PERSP)) => "Camera Perspective",
                    Some((OB_CAMERA, CAM_ORTHO)) => "Camera Orthographic",
                    Some((OB_CAMERA, CAM_PANO)) => "Camera Panoramic",
                    Some((OB_CAMERA, _)) => "Camera Custom",
                    _ => "Object as Camera",
                }
            } else if persp == RV3D_ORTHO {
                "User Orthographic"
            } else {
                "User Perspective"
            }
        }
    }
}

/// FPS overlay text; fractional and alert-tinted when more than half a
/// frame behind target.
pub fn fps_string(fps_average: f32, fps_target: f32,
                  target_is_fractional: bool) -> (String, bool) {
    let mut fractional = target_is_fractional;
    let mut low = false;
    if fps_average + 0.5 < fps_target {
        fractional = true;
        low = true;
    }
    let text = if fractional {
        format!("{fps_average:.2} fps")
    } else {
        format!("{} fps", (fps_average + 0.5) as i32)
    };
    (text, low)
}

/// Frame-info line: frame, fps, marker, keying set, ` | `-joined.
pub fn frame_info_string(cfra: i32, fps: Option<&str>,
                         marker: Option<&str>,
                         keying_set: Option<&str>) -> String {
    let mut parts = vec![format!("({cfra})")];
    if let Some(f) = fps { parts.push(format!("({f})")); }
    if let Some(m) = marker { if !m.is_empty() { parts.push(m.to_string()); } }
    if let Some(k) = keying_set {
        if !k.is_empty() { parts.push(k.to_string()); }
    }
    parts.join(" | ")
}

fn plane_side(plane: [f32; 4], co: Vec3) -> f32 {
    plane[0]*co[0] + plane[1]*co[1] + plane[2]*co[2] + plane[3]
}

/// True when the point is clipped away (outside any of the first four
/// clip planes, matching upstream's test).
pub fn clipping_test(rv3d: &RegionView3d, co: Vec3, is_local: bool) -> bool {
    let clip = if is_local { &rv3d.clip_local } else { &rv3d.clip };
    !(plane_side(clip[0], co) > 0.0 && plane_side(clip[1], co) > 0.0
      && plane_side(clip[2], co) > 0.0 && plane_side(clip[3], co) > 0.0)
}

pub fn backbuf_sample_size_clamp(winx: i32, winy: i32, dist: f32) -> i32 {
    (dist.ceil() as i32).min(winx.max(winy))
}

#[derive(Clone, Debug)]
pub struct ViewDepths {
    pub x: i32, pub y: i32, pub w: i32, pub h: i32,
    pub depths: Vec<f32>,
    pub depth_range: [f32; 2],
}

impl ViewDepths {
    pub fn new(x: i32, y: i32, w: i32, h: i32, depths: Vec<f32>) -> Self {
        Self { x, y, w, h, depths, depth_range: [0.0, 1.0] }
    }
    /// Nearest depth strictly inside the range, with its pixel; the
    /// far value (FLT_MAX) when nothing qualifies.
    pub fn depth_near_ex(&self) -> (f32, Option<[i32; 2]>) {
        let (near, far_real) = (self.depth_range[0], self.depth_range[1]);
        let mut far = far_real;
        let mut found: Option<usize> = None;
        for (i, &depth) in self.depths.iter().enumerate() {
            if depth < far && depth > near {
                far = depth;
                found = Some(i);
            }
        }
        if far == far_real {
            (f32::MAX, None)
        } else {
            let xy = found.map(|i| [self.x + (i as i32 % self.w.max(1)),
                                     self.y + (i as i32 / self.w.max(1))]);
            (far, xy)
        }
    }
    pub fn depth_near(&self) -> f32 { self.depth_near_ex().0 }
}

/// Clamp a requested depth-read rect to the region.
pub fn depths_rect_clamp(winx: i32, winy: i32, rect: Rect) -> Option<Rect> {
    let region = Rect { xmin: 0, ymin: 0, xmax: winx - 1, ymax: winy - 1 };
    let r = region.intersect(&rect);
    if r.size_x() <= 0 || r.size_y() <= 0 { None } else { Some(r) }
}

/// Whether the depth buffer needs an override pass for selection:
/// paint/particle modes with a visible evaluated active object do;
/// an already-overridden buffer does not.
pub fn depth_override_needed(already_overridden: bool,
                             active_mode: i32, shading_type: i32,
                             xray: bool, active_visible: bool) -> bool {
    if already_overridden || !active_visible { return false; }
    const VERTEX_PAINT: i32 = 1 << 2;
    const WEIGHT_PAINT: i32 = 1 << 3;
    const TEXTURE_PAINT: i32 = 1 << 4;
    const PARTICLE_EDIT: i32 = 1 << 5;
    const OB_WIRE: i32 = 2;
    if active_mode & (VERTEX_PAINT | WEIGHT_PAINT) != 0 { return true; }
    if active_mode & TEXTURE_PAINT != 0 && shading_type > OB_WIRE {
        return true;
    }
    if active_mode & PARTICLE_EDIT != 0 && !xray { return true; }
    false
}

#[derive(Clone, Debug)]
pub struct Rv3dMatrixStore {
    pub viewmat: Mat4, pub winmat: Mat4, pub persmat: Mat4,
    pub persinv: Mat4, pub viewinv: Mat4, pub pixsize: f32,
}

pub fn mats_rv3d_backup(rv3d: &RegionView3d) -> Rv3dMatrixStore {
    Rv3dMatrixStore { viewmat: rv3d.viewmat, winmat: rv3d.winmat,
                      persmat: rv3d.persmat, persinv: rv3d.persinv,
                      viewinv: rv3d.viewinv, pixsize: rv3d.pixsize }
}
pub fn mats_rv3d_restore(rv3d: &mut RegionView3d, store: &Rv3dMatrixStore) {
    rv3d.viewmat = store.viewmat;
    rv3d.winmat = store.winmat;
    rv3d.persmat = store.persmat;
    rv3d.persinv = store.persinv;
    rv3d.viewinv = store.viewinv;
    rv3d.pixsize = store.pixsize;
}

/// Render border from scene border fractions, clamped to the frame.
pub fn calc_render_border(border: [f32; 4], size_x: i32, size_y: i32)
    -> Option<Rect>
{
    let r = Rect {
        xmin: (border[0] * size_x as f32) as i32,
        ymin: (border[1] * size_y as f32) as i32,
        xmax: (border[2] * size_x as f32) as i32,
        ymax: (border[3] * size_y as f32) as i32,
    };
    if r.xmax <= r.xmin || r.ymax <= r.ymin { None } else { Some(r) }
}

/// Offscreen overlay defaults: no gizmos/overlays/annotations, solid
/// shading unless a draw type was requested.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OffscreenDefaults {
    pub show_overlays: bool,
    pub show_gizmo: bool,
    pub show_annotation: bool,
    pub shading_type: i32,
}

pub fn offscreen_overlay_defaults(requested_draw_type: Option<i32>)
    -> OffscreenDefaults
{
    OffscreenDefaults { show_overlays: false, show_gizmo: false,
                        show_annotation: false,
                        shading_type: requested_draw_type.unwrap_or(3) }
}

/// Engine for a draw type: rendered shading uses the scene engine,
/// everything else the workbench/EEVEE viewport engines by name role.
pub fn engine_type_name(draw_type: i32, scene_engine: &str) -> &str {
    const OB_RENDER: i32 = 6;
    if draw_type == OB_RENDER { scene_engine } else { "BLENDER_WORKBENCH" }
}

/// Data-mask summary: which evaluated data the viewport needs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DataMask {
    pub mesh: bool, pub curve: bool, pub armature: bool,
    pub grease_pencil: bool, pub pointcloud: bool, pub volume: bool,
}

pub fn datamask(has_mesh: bool, has_curve: bool, has_armature: bool,
                has_grease_pencil: bool, has_pointcloud: bool,
                has_volume: bool) -> DataMask {
    DataMask { mesh: has_mesh, curve: has_curve, armature: has_armature,
               grease_pencil: has_grease_pencil,
               pointcloud: has_pointcloud, volume: has_volume }
}

/// Viewport color sampling session state.
#[derive(Clone, Debug, Default)]
pub struct ColorSampleSession {
    pub active: bool,
    pub pixels: Vec<[f32; 3]>,
    pub width: i32,
}

impl ColorSampleSession {
    pub fn init(&mut self, width: i32, pixels: Vec<[f32; 3]>) -> bool {
        if width <= 0 || pixels.is_empty() { return false; }
        self.active = true;
        self.width = width;
        self.pixels = pixels;
        true
    }
    pub fn sample(&self, mval: [i32; 2]) -> Option<[f32; 3]> {
        if !self.active || mval[0] < 0 || mval[1] < 0 { return None; }
        let idx = (mval[1] * self.width + mval[0]) as usize;
        self.pixels.get(idx).copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn grid_steps_no_units() {
        let (steps, len) = grid_steps(1.0, 10, RV3D_VIEW_USER, None, 0, 1.0);
        assert_eq!(len, 8);
        assert_eq!(steps[0], 1.0);
        assert_eq!(steps[1], 10.0);
        let (axis_steps, _) = grid_steps(1.0, 10, RV3D_VIEW_TOP, None, 0, 1.0);
        assert!((axis_steps[0] - 0.001).abs() < 1e-9);
    }
    #[test]
    fn grid_steps_units() {
        // Scalars smallest-first; user view truncates at base index.
        let scalars = [0.001, 0.01, 0.1, 1.0, 1000.0];
        let (steps, len) = grid_steps(1.0, 10, RV3D_VIEW_USER,
                                      Some(&scalars), 3, 1.0);
        assert_eq!(len, 4);
        assert_eq!(steps[0], 1.0);
        assert!((steps[3] - 0.001).abs() < 1e-9);
    }
    #[test]
    fn names_and_fps() {
        assert_eq!(view3d_get_name(RV3D_VIEW_FRONT, RV3D_ORTHO, 0, None),
                   "Front Orthographic");
        assert_eq!(view3d_get_name(RV3D_VIEW_FRONT, RV3D_PERSP,
                                   RV3D_LOCK_ROTATION, None), "Front");
        assert_eq!(view3d_get_name(RV3D_VIEW_USER, RV3D_CAMOB, 0,
                                   Some((OB_CAMERA, CAM_PANO))),
                   "Camera Panoramic");
        assert_eq!(view3d_get_name(RV3D_VIEW_USER, RV3D_CAMOB, 0, None),
                   "Object as Camera");
        let (text, low) = fps_string(10.0, 24.0, false);
        assert_eq!(text, "10.00 fps");
        assert!(low);
        assert_eq!(fps_string(23.6, 24.0, false).0, "24 fps");
    }
    #[test]
    fn clipping_and_depth() {
        let mut rv3d = RegionView3d::default();
        // Plane x + 1 > 0 keeps points with x > -1.
        rv3d.clip = [[1.0,0.0,0.0,1.0],[0.0,1.0,0.0,10.0],
                     [0.0,0.0,1.0,10.0],[0.0,0.0,-1.0,10.0],
                     [0.0;4],[0.0;4]];
        assert!(!clipping_test(&rv3d, [0.0,0.0,0.0], false));
        assert!(clipping_test(&rv3d, [-2.0,0.0,0.0], false));
        let depths = ViewDepths::new(0, 0, 2, 2, vec![1.0, 0.5, 0.25, 0.0]);
        assert_eq!(depths.depth_near_ex(), (0.25, Some([0, 1])));
        let empty = ViewDepths::new(0, 0, 1, 1, vec![1.0]);
        assert_eq!(empty.depth_near(), f32::MAX);
        assert_eq!(backbuf_sample_size_clamp(800, 600, 900.2), 800);
    }
    #[test]
    fn viewmat_update_pixsize() {
        let mut rv3d = RegionView3d::default();
        ed_view3d_update_viewmat(&mut rv3d, None, None, None,
                                 [800, 600], false, None);
        assert!((rv3d.pixsize - 2.0 / 800.0).abs() < 1e-9);
        let store = mats_rv3d_backup(&rv3d);
        rv3d.pixsize = 9.0;
        mats_rv3d_restore(&mut rv3d, &store);
        assert!(rv3d.pixsize < 1.0);
    }
    #[test]
    fn borders_and_sampling() {
        let b = render_border_draw([0.25,0.25,0.75,0.75], 800, 600);
        assert_eq!(b.rect_px, [200.0,150.0,600.0,450.0]);
        assert_eq!(b.color, [1.0,0.25,0.25,1.0]);
        assert!(calc_render_border([0.5,0.5,0.5,0.9], 100, 100).is_none());
        let mut session = ColorSampleSession::default();
        assert!(session.init(2, vec![[1.0,0.0,0.0],[0.0,1.0,0.0]]));
        assert_eq!(session.sample([1,0]), Some([0.0,1.0,0.0]));
        assert_eq!(session.sample([5,0]), None);
    }
}
