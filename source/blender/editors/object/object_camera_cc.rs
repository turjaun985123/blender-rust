//! Custom-camera update operator (`OBJECT_OT_camera_custom_update`).
//! Conversion over stand-ins for context/object/camera/engine vtable; the
//! poll/exec decisions and operator definition are reproduced, engine
//! creation is a caller callback.

pub const ORIGINAL_PATH: &str = "source/blender/editors/object/object_camera.cc";
pub const ORIGINAL_LINES: u32 = 86;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObjectType { Empty, Mesh, Camera, Light, Other(i32) }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CameraType { Perspective, Orthographic, Panoramic, Custom }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CustomCameraMode { Internal, ExternalFile }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Camera {
    pub camera_type: CameraType,
    pub custom_mode: CustomCameraMode,
    pub custom_filepath: String,
    pub has_custom_shader: bool,
}
impl Camera {
    pub fn custom_internal(has_shader: bool) -> Self {
        Self { camera_type: CameraType::Custom, custom_mode: CustomCameraMode::Internal,
               custom_filepath: String::new(), has_custom_shader: has_shader }
    }
    pub fn custom_external(filepath: impl Into<String>) -> Self {
        Self { camera_type: CameraType::Custom, custom_mode: CustomCameraMode::ExternalFile,
               custom_filepath: filepath.into(), has_custom_shader: false }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Object { pub object_type: ObjectType, pub camera: Option<Camera> }

/// `RenderEngineType` subset: presence of `update_custom_camera` hook.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RenderEngineType {
    pub idname: &'static str,
    pub supports_custom_camera_update: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Context {
    pub active_object: Option<Object>,
    pub engine_type: Option<RenderEngineType>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorStatus(pub u32);
impl OperatorStatus {
    pub const FINISHED: Self = Self(1);
    pub const CANCELLED: Self = Self(2);
    pub const RUNNING_MODAL: Self = Self(4);
    pub const PASS_THROUGH: Self = Self(8);
}
impl std::ops::BitOr for OperatorStatus {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}

/// Poll: engine supports custom cameras, active object is a custom camera,
/// and its shader source (external path or internal text) is present.
pub fn object_camera_custom_update_poll(ctx: &Context) -> bool {
    let Some(engine) = ctx.engine_type else { return false };
    if !engine.supports_custom_camera_update { return false; }
    let Some(object) = &ctx.active_object else { return false };
    if object.object_type != ObjectType::Camera { return false; }
    let Some(camera) = &object.camera else { return false };
    if camera.camera_type != CameraType::Custom { return false; }
    match camera.custom_mode {
        CustomCameraMode::ExternalFile => !camera.custom_filepath.is_empty(),
        CustomCameraMode::Internal => camera.has_custom_shader,
    }
}

#[derive(Debug)]
pub struct RenderEngine<'a> {
    pub engine_type: RenderEngineType,
    pub report_sink_id: u64,
    pub camera: &'a Camera,
}

/// Exec: create engine, forward reports, call hook, free engine, finish.
/// Upstream dereferences active/camera unconditionally (poll guarantees);
/// missing pieces cancel here instead of crashing.
pub fn object_camera_custom_update_exec<F>(
    ctx: &Context, report_sink_id: u64, mut update_custom_camera: F,
) -> OperatorStatus where F: FnMut(&mut RenderEngine<'_>) {
    let (Some(engine_type), Some(object)) = (ctx.engine_type, &ctx.active_object) else {
        return OperatorStatus::CANCELLED;
    };
    let Some(camera) = &object.camera else { return OperatorStatus::CANCELLED };
    let mut engine = RenderEngine { engine_type, report_sink_id, camera };
    update_custom_camera(&mut engine);
    OperatorStatus::FINISHED
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorDef {
    pub name: &'static str,
    pub description: &'static str,
    pub idname: &'static str,
    pub exec: &'static str,
    pub poll: &'static str,
    pub invoke: Option<&'static str>,
    pub modal: Option<&'static str>,
    pub flags: u32,
}
pub const OPTYPE_REGISTER: u32 = 1;
pub const OPTYPE_UNDO: u32 = 2;
pub const OPTYPE_INTERNAL: u32 = 4;

pub fn object_ot_camera_custom_update() -> OperatorDef {
    OperatorDef {
        name: "Custom Camera Update",
        description: "Update custom camera with new parameters from the shader",
        idname: "OBJECT_OT_camera_custom_update",
        exec: "object_camera_custom_update_exec",
        poll: "object_camera_custom_update_poll",
        invoke: None, modal: None,
        flags: OPTYPE_REGISTER | OPTYPE_UNDO,
    }
}
pub const OPERATORS: &[fn() -> OperatorDef] = &[object_ot_camera_custom_update];

#[cfg(test)]
mod tests {
    use super::*;
    fn ctx(camera: Option<Camera>, supported: Option<bool>) -> Context {
        Context {
            active_object: Some(Object { object_type: ObjectType::Camera, camera }),
            engine_type: supported.map(|s| RenderEngineType {
                idname: "TEST", supports_custom_camera_update: s }),
        }
    }
    #[test]
    fn poll_requires_engine_hook() {
        assert!(!object_camera_custom_update_poll(&ctx(Some(Camera::custom_internal(true)), Some(false))));
        assert!(!object_camera_custom_update_poll(&ctx(Some(Camera::custom_internal(true)), None)));
    }
    #[test]
    fn poll_requires_custom_camera_with_shader() {
        assert!(object_camera_custom_update_poll(&ctx(Some(Camera::custom_internal(true)), Some(true))));
        assert!(!object_camera_custom_update_poll(&ctx(Some(Camera::custom_internal(false)), Some(true))));
        assert!(object_camera_custom_update_poll(&ctx(Some(Camera::custom_external("/tmp/c.glsl")), Some(true))));
        assert!(!object_camera_custom_update_poll(&ctx(Some(Camera::custom_external("")), Some(true))));
        let mut p = Camera::custom_internal(true);
        p.camera_type = CameraType::Perspective;
        assert!(!object_camera_custom_update_poll(&ctx(Some(p), Some(true))));
    }
    #[test]
    fn poll_rejects_non_camera_and_missing() {
        let mut c = ctx(Some(Camera::custom_internal(true)), Some(true));
        c.active_object.as_mut().unwrap().object_type = ObjectType::Mesh;
        assert!(!object_camera_custom_update_poll(&c));
        c.active_object = None;
        assert!(!object_camera_custom_update_poll(&c));
    }
    #[test]
    fn exec_calls_hook_once() {
        let c = ctx(Some(Camera::custom_external("x.glsl")), Some(true));
        let mut calls = 0;
        let s = object_camera_custom_update_exec(&c, 7, |e| {
            calls += 1;
            assert_eq!(e.report_sink_id, 7);
            assert_eq!(e.camera.custom_filepath, "x.glsl");
        });
        assert_eq!(s, OperatorStatus::FINISHED);
        assert_eq!(calls, 1);
    }
    #[test]
    fn def_matches() {
        let d = object_ot_camera_custom_update();
        assert_eq!(d.idname, "OBJECT_OT_camera_custom_update");
        assert_eq!(d.flags, OPTYPE_REGISTER | OPTYPE_UNDO);
    }
}
