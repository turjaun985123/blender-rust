//! Offscreen 3D viewport drawing: render a view3d into an offscreen
//! buffer (full and simple variants) with nested-call detection.
//! GPU drawing is recorded as actions; parameter resolution (size,
//! shading, camera/view matrix choice) and nesting state are real.

pub const ORIGINAL_PATH: &str = "source/blender/editors/include/ED_view3d_offscreen.hh";
pub const ORIGINAL_LINES: u32 = 134;
pub const STATUS: &str = "written-partial: GPU offscreen drawing recorded as actions";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShadingType { Wireframe, Solid, MaterialPreview, Rendered }

#[derive(Clone, Copy, Debug)]
pub struct View3dShading {
    pub shading_type: ShadingType,
    pub use_scene_lights: bool,
    pub use_scene_world: bool,
    pub show_cavity: bool,
    pub show_shadows: bool,
}
impl Default for View3dShading {
    fn default() -> Self {
        Self { shading_type: ShadingType::Solid, use_scene_lights: false,
            use_scene_world: false, show_cavity: false, show_shadows: false }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct OffscreenParams {
    pub width: i32,
    pub height: i32,
    pub shading: View3dShading,
    pub draw_background: bool,
    pub draw_overlays: bool,
    pub draw_gizmo: bool,
    pub is_persp: bool,
    pub view_matrix: [[f32; 4]; 4],
    pub win_matrix: [[f32; 4]; 4],
    pub camera: Option<u64>,
    pub scene: u64,
    pub view_layer: u64,
}
impl OffscreenParams {
    pub fn aspect(&self) -> f32 {
        if self.height <= 0 { 1.0 } else { self.width as f32 / self.height as f32 }
    }
    pub fn is_valid_size(&self) -> bool { self.width > 0 && self.height > 0 }
    /// Simple variant: overlays/gizmo/background forced off, solid
    /// shading unless material/rendered was requested.
    pub fn simplified(&self) -> Self {
        let mut params = *self;
        params.draw_overlays = false;
        params.draw_gizmo = false;
        params.draw_background = false;
        if params.shading.shading_type == ShadingType::Wireframe {
            params.shading.shading_type = ShadingType::Solid;
        }
        params
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum OffscreenAction {
    BindOffscreen { width: i32, height: i32 },
    DrawScene { scene: u64, view_layer: u64, shading: ShadingType },
    DrawOverlays,
    DrawGizmo,
    UnbindOffscreen,
    ReportError(String),
}

/// Tracks nested offscreen draws (a draw inside a draw is an error
/// the caller can check for).
#[derive(Clone, Debug, Default)]
pub struct OffscreenState {
    pub depth: u32,
    pub draws_completed: u64,
}
impl OffscreenState {
    pub fn check_nested(&self) -> bool { self.depth > 0 }

    pub fn draw_offscreen(&mut self, params: &OffscreenParams) -> Vec<OffscreenAction> {
        if !params.is_valid_size() {
            return vec![OffscreenAction::ReportError(format!(
                "Invalid offscreen size {}x{}", params.width, params.height))];
        }
        if self.check_nested() {
            return vec![OffscreenAction::ReportError(
                "Nested offscreen draw".into())];
        }
        self.depth += 1;
        let mut actions = vec![
            OffscreenAction::BindOffscreen { width: params.width, height: params.height },
            OffscreenAction::DrawScene { scene: params.scene,
                view_layer: params.view_layer, shading: params.shading.shading_type },
        ];
        if params.draw_overlays { actions.push(OffscreenAction::DrawOverlays); }
        if params.draw_gizmo { actions.push(OffscreenAction::DrawGizmo); }
        actions.push(OffscreenAction::UnbindOffscreen);
        self.depth -= 1;
        self.draws_completed += 1;
        actions
    }

    pub fn draw_offscreen_simple(&mut self, params: &OffscreenParams) -> Vec<OffscreenAction> {
        self.draw_offscreen(&params.simplified())
    }
}

pub fn identity4() -> [[f32; 4]; 4] {
    [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0],
     [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]]
}

/// Perspective window matrix from lens / clip settings (column-major
/// layout as used by the viewport).
pub fn perspective_win_matrix(aspect: f32, lens_mm: f32, sensor_mm: f32,
                              clip_start: f32, clip_end: f32) -> [[f32; 4]; 4] {
    let focal = if sensor_mm > 0.0 { lens_mm / sensor_mm } else { 1.0 };
    let (fx, fy) = if aspect >= 1.0 { (2.0 * focal / aspect, 2.0 * focal) }
        else { (2.0 * focal, 2.0 * focal * aspect) };
    let (near, far) = (clip_start.max(0.001), clip_end.max(clip_start + 0.001));
    let a = -(far + near) / (far - near);
    let b = -2.0 * far * near / (far - near);
    [[fx, 0.0, 0.0, 0.0], [0.0, fy, 0.0, 0.0],
     [0.0, 0.0, a, -1.0], [0.0, 0.0, b, 0.0]]
}

#[cfg(test)]
mod tests {
    use super::*;
    fn params() -> OffscreenParams {
        OffscreenParams { width: 640, height: 480, shading: View3dShading::default(),
            draw_background: true, draw_overlays: true, draw_gizmo: true,
            is_persp: true, view_matrix: identity4(), win_matrix: identity4(),
            camera: None, scene: 1, view_layer: 2 }
    }
    #[test]
    fn draw_and_simple() {
        let mut state = OffscreenState::default();
        assert!(!state.check_nested());
        assert_eq!(state.draw_offscreen(&params()).len(), 5);
        assert_eq!(state.draw_offscreen_simple(&params()).len(), 3);
        assert_eq!(state.draws_completed, 2);
        let mut bad = params();
        bad.width = 0;
        assert!(matches!(state.draw_offscreen(&bad)[0],
            OffscreenAction::ReportError(_)));
    }
    #[test]
    fn perspective_matrix_shape() {
        let m = perspective_win_matrix(16.0 / 9.0, 50.0, 36.0, 0.1, 100.0);
        assert!(m[0][0] > 0.0 && m[1][1] > m[0][0]);
        assert_eq!(m[2][3], -1.0);
    }
}
