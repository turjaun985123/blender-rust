//! Rust equivalent of the snap-cursor overlay state: a stack of snap
//! states over a default, snap-element resolution from tool settings,
//! surface-normal orientation frames, plane/box/point draw geometry,
//! and the update gate (event change, snap toggle inversion). Actual
//! scene raycasting/snap queries and GPU drawing are inputs/outputs.

pub const ORIGINAL_PATH: &str =
    "source/blender/editors/space_view3d/view3d_cursor_snap.cc";
pub const ORIGINAL_LINES: u32 = 1109;
pub const STATUS: &str = "written-partial: scene snap raycast and GPU overlay drawing as inputs/geometry outputs; keymap snap-invert hack as explicit flag";

pub type Vec3 = [f32; 3];
pub type Mat3 = [[f32; 3]; 3];
pub type Mat4 = [[f32; 4]; 4];

pub const V3D_SNAPCURSOR_TOGGLE_ALWAYS_TRUE: i32 = 1 << 0;
pub const V3D_SNAPCURSOR_OCCLUSION_ALWAYS_TRUE: i32 = 1 << 1;
pub const V3D_SNAPCURSOR_OCCLUSION_ALWAYS_FALSE: i32 = 1 << 2;
pub const V3D_SNAPCURSOR_SNAP_EDIT_GEOM_FINAL: i32 = 1 << 3;
pub const V3D_SNAPCURSOR_SNAP_EDIT_GEOM_CAGE: i32 = 1 << 4;
pub const V3D_SNAPCURSOR_IGNORE_GRID: i32 = 1 << 5;

pub const SCE_SNAP: i32 = 1 << 0;
pub const SCE_SNAP_ABS_GRID: i32 = 1 << 5;
pub const SCE_SNAP_TO_NONE: i32 = 0;
pub const SCE_SNAP_TO_POINT: i32 = 1 << 0;
pub const SCE_SNAP_TO_EDGE_MIDPOINT: i32 = 1 << 1;
pub const SCE_SNAP_TO_EDGE_ENDPOINT: i32 = 1 << 2;
pub const SCE_SNAP_TO_EDGE_PERPENDICULAR: i32 = 1 << 3;
pub const SCE_SNAP_TO_EDGE: i32 = 1 << 4;
pub const SCE_SNAP_TO_FACE: i32 = 1 << 5;
pub const SCE_SNAP_TO_VOLUME: i32 = 1 << 6;
pub const SCE_SNAP_TO_GRID: i32 = 1 << 7;
pub const SCE_SNAP_TO_INCREMENT: i32 = 1 << 8;
pub const SCE_SNAP_TO_FACE_MIDPOINT: i32 = 1 << 11;
pub const SCE_SNAP_TO_ORIGIN: i32 = 1 << 12;
pub const SCE_SNAP_TO_VERTEX: i32 = SCE_SNAP_TO_POINT | SCE_SNAP_TO_EDGE_ENDPOINT;

/// Dot products below this count as view-aligned; projecting the mouse
/// onto such a plane is not useful.
pub const EPS_VIEW_ALIGN: f32 = 1e-2;

#[derive(Clone, Debug, PartialEq)]
pub struct SnapCursorState {
    pub flag: i32,
    pub source_color: [u8; 4],
    pub target_color: [u8; 4],
    pub color_box: [u8; 4],
    pub prevpoint: Option<Vec3>,
    pub box_dimensions: Vec3,
    pub draw_point: bool,
    pub draw_plane: bool,
    pub draw_box: bool,
    pub has_poll: bool,
}

impl Default for SnapCursorState {
    fn default() -> Self {
        Self {
            flag: V3D_SNAPCURSOR_SNAP_EDIT_GEOM_FINAL,
            source_color: [255, 255, 255, 128],
            target_color: [255, 255, 255, 255],
            color_box: [255, 255, 255, 128],
            prevpoint: None,
            box_dimensions: [1.0, 1.0, 1.0],
            draw_point: true,
            draw_plane: false,
            draw_box: false,
            has_poll: false,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SnapCursorData {
    pub type_source: i32,
    pub type_target: i32,
    pub loc: Vec3,
    pub nor: Vec3,
    pub obmat: Mat4,
    pub elem_index: [i32; 3],
    pub plane_omat: Mat3,
    pub is_snap_invert: bool,
    pub is_enabled: bool,
}

impl Default for SnapCursorData {
    fn default() -> Self {
        Self { type_source: SCE_SNAP_TO_NONE, type_target: SCE_SNAP_TO_NONE,
               loc: [0.0; 3], nor: [0.0, 0.0, 1.0],
               obmat: mat4_identity(), elem_index: [-1; 3],
               plane_omat: mat3_identity(), is_snap_invert: false,
               is_enabled: false }
    }
}

pub fn mat3_identity() -> Mat3 {
    [[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]]
}
pub fn mat4_identity() -> Mat4 {
    [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]]
}

fn dot(a: Vec3, b: Vec3) -> f32 { a[0]*b[0] + a[1]*b[1] + a[2]*b[2] }
fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]]
}
fn normalize(v: Vec3) -> Vec3 {
    let l = dot(v, v).sqrt();
    if l < 1e-12 { v } else { [v[0]/l, v[1]/l, v[2]/l] }
}

/// Orientation frame from a surface normal: pick the object axis most
/// aligned with the normal as Z, keep the other two object axes
/// (sign-flipped when needed) orthogonalized around it.
pub fn cursor_project_surface_normal(normal: Vec3, obmat: &Mat4) -> Mat3 {
    let mut mat: Mat3 = [
        normalize([obmat[0][0], obmat[0][1], obmat[0][2]]),
        normalize([obmat[1][0], obmat[1][1], obmat[1][2]]),
        normalize([obmat[2][0], obmat[2][1], obmat[2][2]]),
    ];
    let n = normalize(normal);
    let mut i_best = 0;
    let mut dot_best = dot(mat[0], n).abs();
    for i in 1..3 {
        let d = dot(mat[i], n).abs();
        if d > dot_best { i_best = i; dot_best = d; }
    }
    if dot(mat[i_best], n) < 0.0 {
        for k in [(i_best + 1) % 3, (i_best + 2) % 3] {
            mat[k] = [-mat[k][0], -mat[k][1], -mat[k][2]];
        }
    }
    mat[i_best] = n;
    // Orthogonalize the other axes against the normal, then rebuild a
    // right-handed frame: x, y = z cross x.
    let mut x = mat[(i_best + 1) % 3];
    let d = dot(x, n);
    x = normalize([x[0]-d*n[0], x[1]-d*n[1], x[2]-d*n[2]]);
    if dot(x, x) < 0.5 {
        // Degenerate: any perpendicular will do.
        let seed = if n[2].abs() < 0.9 { [0.0,0.0,1.0] } else { [1.0,0.0,0.0] };
        x = normalize(cross(seed, n));
    }
    let y = cross(n, x);
    [x, y, n]
}

/// Reorder matrix columns so `axis_align` holds the axis closest to
/// `v` (cyclic rotation, preserving handedness). True if reordered.
pub fn mat3_align_axis_to_v3(mat: &mut Mat3, axis_align: usize, v: Vec3)
    -> bool
{
    let mut axis_found = axis_align;
    let mut dot_best = -1.0f32;
    for i in 0..3 {
        let d = dot(mat[i], v).abs();
        if d > dot_best { dot_best = d; axis_found = i; }
    }
    if axis_align != axis_found {
        let old = *mat;
        let offset = (axis_found + 3 - axis_align) % 3;
        for i in 0..3 { mat[i] = old[(i + offset) % 3]; }
        return true;
    }
    false
}

/// Grid line endpoints for the snap plane, in plane-local space:
/// `resolution` cells spanning [-1, 1] on both axes.
pub fn cursor_plane_grid_lines(resolution: usize) -> Vec<(Vec3, Vec3)> {
    let mut lines = Vec::new();
    if resolution == 0 { return lines; }
    for i in 0..=resolution {
        let t = -1.0 + 2.0 * (i as f32) / (resolution as f32);
        lines.push(([t, -1.0, 0.0], [t, 1.0, 0.0]));
        lines.push(([-1.0, t, 0.0], [1.0, t, 0.0]));
    }
    lines
}

/// Wire-box edges for the drop preview box (half-dimensions given).
pub fn cursor_box_edges(dimensions: Vec3) -> Vec<(Vec3, Vec3)> {
    let [x, y, z] = dimensions;
    let corners = [
        [-x,-y,-z],[x,-y,-z],[x,y,-z],[-x,y,-z],
        [-x,-y,z],[x,-y,z],[x,y,z],[-x,y,z],
    ];
    let pairs = [(0,1),(1,2),(2,3),(3,0),(4,5),(5,6),(6,7),(7,4),
                 (0,4),(1,5),(2,6),(3,7)];
    pairs.iter().map(|&(a, b)| (corners[a], corners[b])).collect()
}

/// Whether a view ray can usefully intersect the snap plane.
pub fn plane_ray_usable(plane_normal: Vec3, view_dir: Vec3) -> bool {
    dot(normalize(plane_normal), normalize(view_dir)).abs() > EPS_VIEW_ALIGN
}

#[derive(Clone, Copy, Debug, Default)]
pub struct ToolSettingsSnap {
    pub snap_mode_tools: i32,
    pub snap_mode: i32,
    pub snap_flag: i32,
}

/// Resolve effective snap elements: tool mode wins; scene mode is the
/// fallback, with absolute-grid increment promoted to grid snapping;
/// states may opt out of grid snapping entirely.
pub fn cursor_snap_elements(tool: &ToolSettingsSnap,
                            state: &SnapCursorState) -> i32 {
    let mut mode = tool.snap_mode_tools;
    if mode == SCE_SNAP_TO_NONE {
        mode = tool.snap_mode;
        if mode & SCE_SNAP_TO_INCREMENT != 0
            && tool.snap_flag & SCE_SNAP_ABS_GRID != 0 {
            mode |= SCE_SNAP_TO_GRID;
        }
    }
    if state.flag & V3D_SNAPCURSOR_IGNORE_GRID != 0 {
        mode &= !SCE_SNAP_TO_GRID;
    }
    mode
}

/// Whether snapping is currently enabled for this state, given the
/// scene snap toggle and the invert (held-modifier) state. States with
/// TOGGLE_ALWAYS_TRUE ignore both.
pub fn snap_enabled(state: &SnapCursorState, tool: &ToolSettingsSnap,
                    is_snap_invert: bool) -> bool {
    if state.flag & V3D_SNAPCURSOR_TOGGLE_ALWAYS_TRUE != 0 {
        return true;
    }
    is_snap_invert == (tool.snap_flag & SCE_SNAP != 0)
}

/// The state stack plus shared snap data (upstream globals, owned here).
#[derive(Clone, Debug)]
pub struct SnapCursorIntern {
    pub state_default: SnapCursorState,
    pub states: Vec<SnapCursorState>,
    pub snap_data: SnapCursorData,
    pub scene_id: Option<u64>,
    pub has_snap_context: bool,
    pub overlay_active: bool,
    pub initiated: bool,
    pub last_mval: [i32; 2],
    pub last_modifier: u8,
    pub prevpoint_stack: Vec3,
}

impl Default for SnapCursorIntern {
    fn default() -> Self {
        Self { state_default: SnapCursorState::default(), states: Vec::new(),
               snap_data: SnapCursorData::default(), scene_id: None,
               has_snap_context: false, overlay_active: false,
               initiated: false, last_mval: [0, 0], last_modifier: 0,
               prevpoint_stack: [0.0; 3] }
    }
}

impl SnapCursorIntern {
    /// Active state: top of stack, else the default.
    pub fn active_state(&self) -> &SnapCursorState {
        self.states.last().unwrap_or(&self.state_default)
    }

    /// Create a state from the default and push it; first creation
    /// activates the cursor overlay.
    pub fn state_create(&mut self) -> usize {
        if !self.overlay_active {
            self.initiated = true;
            self.overlay_active = true;
        }
        self.states.push(self.state_default.clone());
        self.states.len() - 1
    }

    /// Move an existing state to the top of the stack.
    pub fn state_active_set(&mut self, index: usize) -> bool {
        if index >= self.states.len() { return false; }
        if index == self.states.len() - 1 { return true; }
        let state = self.states.remove(index);
        self.states.push(state);
        true
    }

    /// Free a state; freeing the last one tears down overlay + context.
    pub fn state_free(&mut self, index: usize) {
        if self.states.is_empty() || index >= self.states.len() { return; }
        self.states.remove(index);
        if self.states.is_empty() {
            self.overlay_active = false;
            self.has_snap_context = false;
            self.scene_id = None;
        }
    }

    /// Install a new default; transient tool fields are reset.
    pub fn state_default_set(&mut self, mut state: SnapCursorState) {
        state.prevpoint = None;
        state.draw_plane = false;
        state.draw_box = false;
        state.has_poll = false;
        self.state_default = state;
    }

    pub fn state_prevpoint_set(&mut self, index: Option<usize>,
                               prev_point: Option<Vec3>) {
        let idx = index.or_else(|| self.states.len().checked_sub(1));
        if let Some(p) = prev_point { self.prevpoint_stack = p; }
        if let Some(i) = idx {
            if let Some(state) = self.states.get_mut(i) {
                state.prevpoint = prev_point.map(|_| self.prevpoint_stack);
            }
        }
    }

    /// Any state needing the placement plane forces plane computation.
    pub fn calc_plane(&self) -> bool {
        self.states.iter().any(|s| s.draw_plane || s.draw_box)
    }

    /// Snap context is per-scene; switching scene recreates it.
    pub fn context_ensure(&mut self, scene_id: u64) {
        if self.has_snap_context && self.scene_id != Some(scene_id) {
            self.has_snap_context = false;
        }
        if !self.has_snap_context {
            self.has_snap_context = true;
            self.scene_id = Some(scene_id);
        }
    }

    pub fn eventstate_has_changed(&self, mval: [i32; 2],
                                  modifier: u8,
                                  state: Option<&SnapCursorState>) -> bool {
        if mval != self.last_mval { return true; }
        let always = state.map_or(false, |s|
            s.flag & V3D_SNAPCURSOR_TOGGLE_ALWAYS_TRUE != 0);
        if !always && modifier != self.last_modifier { return true; }
        false
    }

    /// Update gate + element resolution for one mouse event. The caller
    /// runs the actual snap query with the returned elements and fills
    /// `snap_data`; when disabled without a plane need, target clears.
    pub fn data_update_plan(&mut self, tool: &ToolSettingsSnap,
                            mval: [i32; 2], modifier: u8,
                            is_snap_invert: bool) -> Option<i32> {
        let state = self.active_state().clone();
        if !self.eventstate_has_changed(mval, modifier, Some(&state)) {
            return None;
        }
        self.last_mval = mval;
        self.last_modifier = modifier;
        let mut elements = cursor_snap_elements(tool, &state);
        let enabled = snap_enabled(&state, tool, is_snap_invert);
        self.snap_data.is_enabled = enabled;
        self.snap_data.is_snap_invert = is_snap_invert;
        if !enabled {
            if !self.calc_plane() {
                self.snap_data.type_target = SCE_SNAP_TO_NONE;
                return None;
            }
            elements = SCE_SNAP_TO_NONE;
        }
        Some(elements)
    }
}

/// Draw descriptor for the source/target markers.
#[derive(Clone, Debug, PartialEq)]
pub struct SnapDrawUtil {
    pub source_loc: Vec3,
    pub target_loc: Vec3,
    pub draw_source: bool,
    pub draw_target: bool,
    pub source_color: [u8; 4],
    pub target_color: [u8; 4],
}

pub fn cursor_snap_draw_util(source_loc: Vec3, target_loc: Vec3,
                             source_type: i32, target_type: i32,
                             source_color: [u8; 4],
                             target_color: [u8; 4]) -> SnapDrawUtil {
    SnapDrawUtil {
        source_loc, target_loc,
        draw_source: source_type != SCE_SNAP_TO_NONE,
        draw_target: target_type != SCE_SNAP_TO_NONE,
        source_color, target_color,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn default_state() {
        let s = SnapCursorState::default();
        assert_eq!(s.flag, V3D_SNAPCURSOR_SNAP_EDIT_GEOM_FINAL);
        assert_eq!(s.target_color, [255,255,255,255]);
        assert_eq!(s.source_color[3], 128);
        assert!(s.draw_point);
    }
    #[test]
    fn elements_resolution() {
        let tool = ToolSettingsSnap { snap_mode_tools: SCE_SNAP_TO_NONE,
            snap_mode: SCE_SNAP_TO_INCREMENT, snap_flag: SCE_SNAP_ABS_GRID };
        let state = SnapCursorState::default();
        assert_eq!(cursor_snap_elements(&tool, &state),
                   SCE_SNAP_TO_INCREMENT | SCE_SNAP_TO_GRID);
        let mut ignoring = state.clone();
        ignoring.flag |= V3D_SNAPCURSOR_IGNORE_GRID;
        assert_eq!(cursor_snap_elements(&tool, &ignoring),
                   SCE_SNAP_TO_INCREMENT);
        let tool2 = ToolSettingsSnap { snap_mode_tools: SCE_SNAP_TO_FACE,
            ..tool };
        assert_eq!(cursor_snap_elements(&tool2, &state), SCE_SNAP_TO_FACE);
    }
    #[test]
    fn surface_frame_z_is_normal() {
        let frame = cursor_project_surface_normal([0.0,0.0,1.0],
                                                  &mat4_identity());
        assert_eq!(frame[2], [0.0,0.0,1.0]);
        let frame2 = cursor_project_surface_normal([1.0,0.0,0.0],
                                                   &mat4_identity());
        assert_eq!(frame2[2], [1.0,0.0,0.0]);
        // Right-handed: x cross y == z.
        let c = cross(frame2[0], frame2[1]);
        assert!((c[0]-1.0).abs() < 1e-6);
    }
    #[test]
    fn align_axis_reorders() {
        let mut mat = mat3_identity();
        assert!(mat3_align_axis_to_v3(&mut mat, 2, [1.0,0.0,0.0]));
        assert_eq!(mat[2], [1.0,0.0,0.0]);
        let mut mat2 = mat3_identity();
        assert!(!mat3_align_axis_to_v3(&mut mat2, 2, [0.0,0.0,1.0]));
    }
    #[test]
    fn stack_lifecycle() {
        let mut intern = SnapCursorIntern::default();
        assert_eq!(intern.active_state().flag,
                   V3D_SNAPCURSOR_SNAP_EDIT_GEOM_FINAL);
        let a = intern.state_create();
        let _b = intern.state_create();
        assert!(intern.overlay_active);
        intern.states[a].draw_plane = true;
        assert!(intern.calc_plane());
        assert!(intern.state_active_set(a));
        assert!(intern.active_state().draw_plane);
        intern.state_free(0);
        intern.state_free(0);
        assert!(!intern.overlay_active);
    }
    #[test]
    fn update_gate_and_toggle() {
        let mut intern = SnapCursorIntern::default();
        intern.state_create();
        let tool = ToolSettingsSnap { snap_mode_tools: SCE_SNAP_TO_VERTEX,
            snap_mode: 0, snap_flag: 0 };
        // Snap off, no invert: disabled, no plane -> no plan.
        assert_eq!(intern.data_update_plan(&tool, [10,10], 0, false), None);
        assert!(!intern.snap_data.is_enabled);
        // Invert held: enabled.
        assert_eq!(intern.data_update_plan(&tool, [11,10], 0, true),
                   Some(SCE_SNAP_TO_VERTEX));
        // Same event again: gated.
        assert_eq!(intern.data_update_plan(&tool, [11,10], 0, true), None);
    }
    #[test]
    fn geometry_counts() {
        assert_eq!(cursor_plane_grid_lines(4).len(), 10);
        assert_eq!(cursor_box_edges([1.0,2.0,3.0]).len(), 12);
        assert!(!plane_ray_usable([0.0,0.0,1.0], [1.0,0.0,0.0]));
        assert!(plane_ray_usable([0.0,0.0,1.0], [0.0,0.0,-1.0]));
    }
}
