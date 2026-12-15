//! Rust equivalent of viewport view operators and view-matrix setup:
//! align camera to view, frame selected in camera, set active object
//! as camera, local view, local collections and XR mirror state.
//! Draw-engine GPU selection and smooth-view animation are modelled
//! only at their data level.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_view3d/view3d_view.cc";
pub const ORIGINAL_LINES: u32 = 1505;
pub const STATUS: &str = "written-partial: draw-engine GPU selection passes, depsgraph evaluation, smooth-view animation, XR session mirroring internals, notifiers";

pub const OPTYPE_REGISTER: u32 = 1 << 0;
pub const OPTYPE_UNDO: u32 = 1 << 1;

#[derive(Debug, Clone, Copy)]
pub struct PropDef {
    pub identifier: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub default: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct OperatorDef {
    pub idname: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub flags: u32,
    pub poll: &'static str,
    pub exec: &'static str,
    pub properties: &'static [PropDef],
}

const NO_PROPS: &[PropDef] = &[];
const LOCALVIEW_PROPS: &[PropDef] = &[PropDef {
    identifier: "frame_selected",
    name: "Frame Selected",
    description: "Move the view to frame the selected objects",
    default: true,
}];

pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef {
        idname: "VIEW3D_OT_camera_to_view", name: "Align Camera to View",
        description: "Set camera view to active view",
        flags: OPTYPE_REGISTER | OPTYPE_UNDO,
        poll: "view3d_camera_to_view_poll", exec: "view3d_camera_to_view_exec",
        properties: NO_PROPS,
    },
    OperatorDef {
        idname: "VIEW3D_OT_camera_to_view_selected",
        name: "Camera Fit Frame to Selected",
        description: "Move the camera so selected objects are framed",
        flags: OPTYPE_REGISTER | OPTYPE_UNDO,
        poll: "ED_operator_scene_editable",
        exec: "view3d_camera_to_view_selected_exec",
        properties: NO_PROPS,
    },
    OperatorDef {
        idname: "VIEW3D_OT_object_as_camera",
        name: "Set Active Object as Camera",
        description: "Set the active object as the active camera for this view or scene",
        flags: OPTYPE_REGISTER | OPTYPE_UNDO,
        poll: "ED_operator_rv3d_user_region_poll",
        exec: "view3d_setobjectascamera_exec",
        properties: NO_PROPS,
    },
    OperatorDef {
        idname: "VIEW3D_OT_localview", name: "Local View",
        description: "Toggle display of selected object(s) separately and centered in view",
        flags: OPTYPE_UNDO,
        poll: "ED_operator_view3d_active", exec: "localview_exec",
        properties: LOCALVIEW_PROPS,
    },
    OperatorDef {
        idname: "VIEW3D_OT_localview_remove_from",
        name: "Remove from Local View",
        description: "Move selected objects out of local view",
        flags: OPTYPE_UNDO,
        poll: "localview_remove_from_poll",
        exec: "localview_remove_from_exec",
        properties: NO_PROPS,
    },
];

pub fn operator_by_idname(idname: &str) -> Option<&'static OperatorDef> {
    OPERATORS.iter().find(|o| o.idname == idname)
}

pub type Vec3 = [f32; 3];
pub type Quat = [f32; 4];
pub type Mat4 = [[f32; 4]; 4];

pub const MAT4_IDENTITY: Mat4 = [
    [1.0, 0.0, 0.0, 0.0],
    [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0],
    [0.0, 0.0, 0.0, 1.0],
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpStatus {
    Finished,
    Cancelled,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SceneObject {
    pub name: String,
    pub location: Vec3,
    pub rotation_quat: Quat,
    pub selected: bool,
    pub is_active: bool,
    pub local_view_bits: u32,
    pub local_collections_bits: u16,
    /// Bounding sphere radius, for framing.
    pub radius: f32,
}

impl SceneObject {
    pub fn new(name: &str, location: Vec3) -> Self {
        Self {
            name: name.to_string(),
            location,
            rotation_quat: [1.0, 0.0, 0.0, 0.0],
            selected: false,
            is_active: false,
            local_view_bits: 0,
            local_collections_bits: 0,
            radius: 1.0,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ViewState {
    /// Camera bound to this viewport, if any (else the scene camera).
    pub view_camera: Option<String>,
    pub scene_camera: Option<String>,
    pub ofs: Vec3,
    pub dist: f32,
    pub viewquat: Quat,
    pub in_camera_view: bool,
    pub local_view_uid: u32,
    pub in_local_view: bool,
    pub local_collections_uid: u16,
}

impl Default for ViewState {
    fn default() -> Self {
        Self {
            view_camera: None,
            scene_camera: None,
            ofs: [0.0; 3],
            dist: 10.0,
            viewquat: [1.0, 0.0, 0.0, 0.0],
            in_camera_view: false,
            local_view_uid: 0,
            in_local_view: false,
            local_collections_uid: 0,
        }
    }
}

impl ViewState {
    pub fn active_camera_name(&self) -> Option<&str> {
        self.view_camera.as_deref().or(self.scene_camera.as_deref())
    }
    pub fn center(&self) -> Vec3 {
        [-self.ofs[0], -self.ofs[1], -self.ofs[2]]
    }
}

// ---------------------------------------------------------------------------
// Camera operators
// ---------------------------------------------------------------------------

/// Poll for align-camera: needs a camera and camera view.
pub fn view3d_camera_to_view_poll(view: &ViewState) -> bool {
    view.active_camera_name().is_some() && view.in_camera_view
}

/// Move the camera object to the current viewpoint: center plus the
/// view direction times distance. The view quaternion's forward axis
/// is taken as the camera's -Z.
pub fn view3d_camera_to_view_exec(
    view: &ViewState,
    objects: &mut [SceneObject],
) -> (OpStatus, Option<&'static str>) {
    let Some(camera_name) = view.active_camera_name().map(str::to_string) else {
        return (OpStatus::Cancelled, Some("No active camera"));
    };
    let Some(camera) = objects.iter_mut().find(|o| o.name == camera_name) else {
        return (OpStatus::Cancelled, Some("No active camera"));
    };
    let forward = quat_rotate(view.viewquat, [0.0, 0.0, 1.0]);
    let center = view.center();
    camera.location = [
        center[0] + forward[0] * view.dist,
        center[1] + forward[1] * view.dist,
        center[2] + forward[2] * view.dist,
    ];
    camera.rotation_quat = view.viewquat;
    (OpStatus::Finished, None)
}

/// Frame the selected objects in the camera by moving it back along
/// its view direction until the selection's bounding sphere fits the
/// given half-angle.
pub fn view3d_camera_to_view_selected_exec(
    view: &ViewState,
    objects: &mut [SceneObject],
    half_angle_rad: f32,
) -> (OpStatus, Option<&'static str>) {
    let Some(camera_name) = view.active_camera_name().map(str::to_string) else {
        return (OpStatus::Cancelled, Some("No active camera"));
    };
    let selected: Vec<&SceneObject> = objects.iter().filter(|o| o.selected).collect();
    if selected.is_empty() {
        return (OpStatus::Cancelled, Some("No selected objects"));
    }
    let mut center = [0.0f32; 3];
    for ob in &selected {
        for i in 0..3 {
            center[i] += ob.location[i];
        }
    }
    for c in &mut center {
        *c /= selected.len() as f32;
    }
    let radius = selected
        .iter()
        .map(|ob| dist(ob.location, center) + ob.radius)
        .fold(0.0f32, f32::max);
    let needed = if half_angle_rad > 0.0 {
        radius / half_angle_rad.tan().max(f32::EPSILON)
    } else {
        radius * 2.0
    };
    let Some(camera) = objects.iter_mut().find(|o| o.name == camera_name) else {
        return (OpStatus::Cancelled, Some("No active camera"));
    };
    let back = quat_rotate(camera.rotation_quat, [0.0, 0.0, 1.0]);
    camera.location = [
        center[0] + back[0] * needed,
        center[1] + back[1] * needed,
        center[2] + back[2] * needed,
    ];
    (OpStatus::Finished, None)
}

/// Set the active object as camera: bound to the viewport when it has
/// its own camera slot in use, otherwise the scene camera. Entering
/// camera view is implied.
pub fn view3d_setobjectascamera_exec(
    view: &mut ViewState,
    objects: &[SceneObject],
    bind_to_view: bool,
) -> OpStatus {
    let Some(active) = objects.iter().find(|o| o.is_active) else {
        return OpStatus::Cancelled;
    };
    if bind_to_view {
        view.view_camera = Some(active.name.clone());
    } else {
        view.scene_camera = Some(active.name.clone());
    }
    view.in_camera_view = true;
    OpStatus::Finished
}

pub fn ed_operator_rv3d_user_region_poll(has_view3d: bool, has_user_region: bool) -> bool {
    has_view3d && has_user_region
}

// ---------------------------------------------------------------------------
// Matrices
// ---------------------------------------------------------------------------

pub fn quat_rotate(q: Quat, v: Vec3) -> Vec3 {
    let (w, x, y, z) = (q[0], q[1], q[2], q[3]);
    // v + 2 * cross(q.xyz, cross(q.xyz, v) + w * v)
    let uv = [
        y * v[2] - z * v[1],
        z * v[0] - x * v[2],
        x * v[1] - y * v[0],
    ];
    let uuv = [
        y * uv[2] - z * uv[1],
        z * uv[0] - x * uv[2],
        x * uv[1] - y * uv[0],
    ];
    [
        v[0] + 2.0 * (w * uv[0] + uuv[0]),
        v[1] + 2.0 * (w * uv[1] + uuv[1]),
        v[2] + 2.0 * (w * uv[2] + uuv[2]),
    ]
}

fn dist(a: Vec3, b: Vec3) -> f32 {
    let d = [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt()
}

fn quat_to_mat4(q: Quat) -> Mat4 {
    let len = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt();
    let (w, x, y, z) = if len > 0.0 {
        (q[0] / len, q[1] / len, q[2] / len, q[3] / len)
    } else {
        (1.0, 0.0, 0.0, 0.0)
    };
    let mut m = MAT4_IDENTITY;
    m[0][0] = 1.0 - 2.0 * (y * y + z * z);
    m[0][1] = 2.0 * (x * y + z * w);
    m[0][2] = 2.0 * (x * z - y * w);
    m[1][0] = 2.0 * (x * y - z * w);
    m[1][1] = 1.0 - 2.0 * (x * x + z * z);
    m[1][2] = 2.0 * (y * z + x * w);
    m[2][0] = 2.0 * (x * z + y * w);
    m[2][1] = 2.0 * (y * z - x * w);
    m[2][2] = 1.0 - 2.0 * (x * x + y * y);
    m
}

/// Object matrix to view matrix: inverse rotation, translation so the
/// object origin lands at the given distance along -Z.
pub fn obmat_to_viewmat(location: Vec3, rotation_quat: Quat, dist: f32) -> Mat4 {
    let inv = [rotation_quat[0], -rotation_quat[1], -rotation_quat[2], -rotation_quat[3]];
    let mut m = quat_to_mat4(inv);
    let rotated = quat_rotate(inv, location);
    m[3][0] = -rotated[0];
    m[3][1] = -rotated[1];
    m[3][2] = -rotated[2] - dist;
    m
}

/// View matrix from view state.
pub fn view3d_viewmatrix_set(view: &ViewState) -> Mat4 {
    obmat_to_viewmat(view.center(), view.viewquat, view.dist)
}

/// Window (projection) matrix: perspective or orthographic.
pub fn view3d_winmatrix_set(
    is_persp: bool,
    clip_start: f32,
    clip_end: f32,
    half_width: f32,
    half_height: f32,
    dist: f32,
) -> Mat4 {
    let mut m = [[0.0f32; 4]; 4];
    if is_persp {
        let near = clip_start.max(f32::EPSILON);
        let far = clip_end.max(near + f32::EPSILON);
        m[0][0] = dist / half_width.max(f32::EPSILON);
        m[1][1] = dist / half_height.max(f32::EPSILON);
        m[2][2] = -(far + near) / (far - near);
        m[2][3] = -1.0;
        m[3][2] = -2.0 * far * near / (far - near);
    } else {
        m[0][0] = 1.0 / half_width.max(f32::EPSILON);
        m[1][1] = 1.0 / half_height.max(f32::EPSILON);
        let range = (clip_end - clip_start).abs().max(f32::EPSILON);
        m[2][2] = -2.0 / range;
        m[3][2] = -(clip_end + clip_start) / range;
        m[3][3] = 1.0;
    }
    m
}

// ---------------------------------------------------------------------------
// GPU selection filter (data level)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelectFilter {
    All,
    /// Only objects in the locked mode's type.
    SameTypeAsActive,
    /// Weight-paint: only the active object.
    ActiveOnly,
}

/// Mode-lock determines which objects the selection buffer contains.
pub fn ed_view3d_select_filter_from_mode(
    mode_lock: bool,
    weight_paint: bool,
    has_active: bool,
) -> SelectFilter {
    if weight_paint && has_active {
        SelectFilter::ActiveOnly
    } else if mode_lock {
        SelectFilter::SameTypeAsActive
    } else {
        SelectFilter::All
    }
}

/// Cache guard for repeated GPU selection passes within one gesture.
#[derive(Debug, Default)]
pub struct GpuSelectCache {
    pub active: bool,
    pub passes: u32,
}

impl GpuSelectCache {
    pub fn begin(&mut self) {
        self.active = true;
        self.passes = 0;
    }
    pub fn record_pass(&mut self) -> bool {
        if !self.active {
            return false;
        }
        self.passes += 1;
        true
    }
    pub fn end(&mut self) {
        self.active = false;
    }
}

// ---------------------------------------------------------------------------
// Local view
// ---------------------------------------------------------------------------

/// First unused local-view bit across all viewports/objects. Bits are
/// powers of two; zero means none free.
pub fn free_localview_bit(used_bits: u32) -> u32 {
    for i in 0..32 {
        let bit = 1u32 << i;
        if used_bits & bit == 0 {
            return bit;
        }
    }
    0
}

pub fn view3d_localview_init(
    view: &mut ViewState,
    objects: &mut [SceneObject],
    used_bits: u32,
) -> bool {
    let bit = free_localview_bit(used_bits);
    if bit == 0 {
        return false;
    }
    view.local_view_uid = bit;
    view.in_local_view = true;
    for ob in objects.iter_mut().filter(|o| o.selected) {
        ob.local_view_bits |= bit;
    }
    true
}

pub fn view3d_localview_exit(view: &mut ViewState, objects: &mut [SceneObject]) {
    let bit = view.local_view_uid;
    for ob in objects.iter_mut() {
        ob.local_view_bits &= !bit;
    }
    view.local_view_uid = 0;
    view.in_local_view = false;
}

/// Exit local view when nothing remains in it.
pub fn ed_localview_exit_if_empty(view: &mut ViewState, objects: &mut [SceneObject]) -> bool {
    if !view.in_local_view {
        return false;
    }
    let any = objects.iter().any(|o| o.local_view_bits & view.local_view_uid != 0);
    if any {
        return false;
    }
    view3d_localview_exit(view, objects);
    true
}

/// Toggle local view. Entering requires a selection; optionally frames
/// it by centering the view on the selection.
pub fn localview_exec(
    view: &mut ViewState,
    objects: &mut [SceneObject],
    frame_selected: bool,
    used_bits: u32,
) -> (OpStatus, Option<&'static str>) {
    if view.in_local_view {
        view3d_localview_exit(view, objects);
        return (OpStatus::Finished, None);
    }
    if !objects.iter().any(|o| o.selected) {
        return (OpStatus::Cancelled, Some("No object selected"));
    }
    if !view3d_localview_init(view, objects, used_bits) {
        return (OpStatus::Cancelled, Some("No free local view"));
    }
    if frame_selected {
        let selected: Vec<&SceneObject> = objects.iter().filter(|o| o.selected).collect();
        let mut center = [0.0f32; 3];
        for ob in &selected {
            for i in 0..3 {
                center[i] += ob.location[i];
            }
        }
        for (i, c) in center.iter_mut().enumerate() {
            *c /= selected.len() as f32;
            view.ofs[i] = -*c;
        }
    }
    (OpStatus::Finished, None)
}

pub fn localview_remove_from_poll(view: &ViewState, has_edit_object: bool) -> bool {
    !has_edit_object && view.in_local_view
}

/// Remove selected objects from local view, deselecting them and
/// clearing the active object when it was removed.
pub fn localview_remove_from_exec(
    view: &mut ViewState,
    objects: &mut [SceneObject],
) -> (OpStatus, Option<&'static str>) {
    let mut changed = false;
    for ob in objects.iter_mut() {
        if ob.selected && ob.local_view_bits & view.local_view_uid != 0 {
            ob.local_view_bits &= !view.local_view_uid;
            ob.selected = false;
            if ob.is_active {
                ob.is_active = false;
            }
            changed = true;
        }
    }
    if !changed {
        return (OpStatus::Cancelled, Some("No object selected"));
    }
    ed_localview_exit_if_empty(view, objects);
    (OpStatus::Finished, None)
}

// ---------------------------------------------------------------------------
// Local collections and XR mirror
// ---------------------------------------------------------------------------

pub fn free_localcollection_bit(used_bits: u16) -> u16 {
    for i in 0..16 {
        let bit = 1u16 << i;
        if used_bits & bit == 0 {
            return bit;
        }
    }
    0
}

/// Assign a local-collections uid, resetting all bits first when the
/// 16-bit space is exhausted (upstream resets UUIDs in that case).
pub fn ed_view3d_local_collections_set(
    view: &mut ViewState,
    objects: &mut [SceneObject],
    used_bits: u16,
) -> bool {
    let mut bit = free_localcollection_bit(used_bits);
    if bit == 0 {
        for ob in objects.iter_mut() {
            ob.local_collections_bits = 0;
        }
        bit = 1;
    }
    view.local_collections_uid = bit;
    true
}

pub fn ed_view3d_local_collections_reset(view: &mut ViewState, objects: &mut [SceneObject]) {
    let bit = view.local_collections_uid;
    for ob in objects.iter_mut() {
        ob.local_collections_bits &= !bit;
    }
    view.local_collections_uid = 0;
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct XrMirrorState {
    pub active: bool,
    pub shading_copied: bool,
}

impl XrMirrorState {
    pub fn begin(&mut self) {
        self.active = true;
    }
    pub fn end(&mut self) {
        self.active = false;
        self.shading_copied = false;
    }
    pub fn update_shading(&mut self) {
        if self.active {
            self.shading_copied = true;
        }
    }
    pub fn is_region_active(&self) -> bool {
        self.active
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn objects() -> Vec<SceneObject> {
        let mut cam = SceneObject::new("Camera", [0.0, -10.0, 0.0]);
        cam.selected = false;
        let mut cube = SceneObject::new("Cube", [2.0, 0.0, 0.0]);
        cube.selected = true;
        cube.is_active = true;
        vec![cam, cube]
    }

    #[test]
    fn operator_table() {
        assert_eq!(OPERATORS.len(), 5);
        let lv = operator_by_idname("VIEW3D_OT_localview").unwrap();
        assert_eq!(lv.flags, OPTYPE_UNDO);
        assert!(lv.properties[0].default);
    }

    #[test]
    fn camera_ops() {
        let mut view = ViewState {
            scene_camera: Some("Camera".to_string()),
            in_camera_view: true,
            dist: 5.0,
            ..Default::default()
        };
        assert!(view3d_camera_to_view_poll(&view));
        let mut obs = objects();
        assert_eq!(view3d_camera_to_view_exec(&view, &mut obs).0, OpStatus::Finished);
        assert_eq!(obs[0].location, [0.0, 0.0, 5.0]);
        assert_eq!(
            view3d_camera_to_view_selected_exec(&view, &mut obs, 0.5).0,
            OpStatus::Finished
        );
        assert!(obs[0].location[2] > 0.0);
        assert_eq!(view3d_setobjectascamera_exec(&mut view, &obs, false), OpStatus::Finished);
        assert_eq!(view.scene_camera.as_deref(), Some("Cube"));
    }

    #[test]
    fn local_view_lifecycle() {
        let mut view = ViewState::default();
        let mut obs = objects();
        assert_eq!(localview_exec(&mut view, &mut obs, true, 0).0, OpStatus::Finished);
        assert!(view.in_local_view);
        assert_eq!(view.ofs, [-2.0, 0.0, 0.0]);
        assert!(obs[1].local_view_bits & view.local_view_uid != 0);
        assert!(localview_remove_from_poll(&view, false));
        assert_eq!(localview_remove_from_exec(&mut view, &mut obs).0, OpStatus::Finished);
        // Removing the only member exits local view.
        assert!(!view.in_local_view);
        assert!(!obs[1].selected && !obs[1].is_active);
        assert_eq!(free_localview_bit(0b101), 0b010);
        assert_eq!(free_localview_bit(u32::MAX), 0);
    }

    #[test]
    fn matrices_and_filters() {
        let m = view3d_winmatrix_set(true, 0.1, 100.0, 1.0, 1.0, 10.0);
        assert_eq!(m[2][3], -1.0);
        let o = view3d_winmatrix_set(false, -10.0, 10.0, 2.0, 2.0, 10.0);
        assert_eq!(o[3][3], 1.0);
        assert_eq!(
            ed_view3d_select_filter_from_mode(true, false, true),
            SelectFilter::SameTypeAsActive
        );
        assert_eq!(
            ed_view3d_select_filter_from_mode(true, true, true),
            SelectFilter::ActiveOnly
        );
        let mut cache = GpuSelectCache::default();
        assert!(!cache.record_pass());
        cache.begin();
        assert!(cache.record_pass());
        cache.end();
        assert_eq!(cache.passes, 1);
    }

    #[test]
    fn local_collections_and_xr() {
        let mut view = ViewState::default();
        let mut obs = objects();
        obs[0].local_collections_bits = u16::MAX;
        assert!(ed_view3d_local_collections_set(&mut view, &mut obs, u16::MAX));
        assert_eq!(view.local_collections_uid, 1);
        assert_eq!(obs[0].local_collections_bits, 0);
        let mut xr = XrMirrorState::default();
        xr.begin();
        xr.update_shading();
        assert!(xr.is_region_active() && xr.shading_copied);
        xr.end();
        assert!(!xr.is_region_active());
    }
}
