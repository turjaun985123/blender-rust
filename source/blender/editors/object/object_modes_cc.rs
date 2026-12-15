//! Rust conversion of `source/blender/editors/object/object_modes.cc`
//! (upstream commit 7d892b4e): object mode compatibility, generic mode
//! enter/exit, pose-mode-for-weight-paint, and Transfer Mode operator.
//! Mode logic follows the upstream tables; context/depsgraph are stand-ins.

pub const ORIGINAL_PATH: &str = "source/blender/editors/object/object_modes.cc";
pub const ORIGINAL_LINES: u32 = 639;
pub const STATUS: &str =
    "written-partial: bContext/operator dispatch, depsgraph, overlay animation rendering omitted";

pub const OPTYPE_REGISTER: u32 = 1 << 0;
pub const OPTYPE_DEPENDS_ON_CURSOR: u32 = 1 << 1;

/// eObjectMode bit flags.
pub mod mode {
    pub const OBJECT: u32 = 0;
    pub const EDIT: u32 = 1 << 0;
    pub const SCULPT: u32 = 1 << 1;
    pub const VERTEX_PAINT: u32 = 1 << 2;
    pub const WEIGHT_PAINT: u32 = 1 << 3;
    pub const TEXTURE_PAINT: u32 = 1 << 4;
    pub const PARTICLE_EDIT: u32 = 1 << 5;
    pub const POSE: u32 = 1 << 6;
    pub const PAINT_GREASE_PENCIL: u32 = 1 << 7;
    pub const SCULPT_GREASE_PENCIL: u32 = 1 << 8;
    pub const WEIGHT_GREASE_PENCIL: u32 = 1 << 9;
    pub const VERTEX_GREASE_PENCIL: u32 = 1 << 10;
    pub const SCULPT_CURVES: u32 = 1 << 11;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectType {
    Mesh, CurveLegacy, Surface, Font, MetaBall, PointCloud, Lattice, Armature,
    Curves, GreasePencil, Empty, Camera, Light, Volume, Speaker,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ModeObject {
    pub name: String,
    pub kind: ObjectType,
    pub mode: u32,
    pub selected: bool,
    pub data_editable: bool,
    pub data_linked: bool,
    pub data_packed: bool,
    pub particle_edit_supported: bool,
    pub has_pose: bool,
}
impl ModeObject {
    pub fn new(name: &str, kind: ObjectType) -> Self {
        Self { name: name.to_string(), kind, mode: mode::OBJECT, selected: false,
               data_editable: true, data_linked: false, data_packed: false,
               particle_edit_supported: false, has_pose: kind == ObjectType::Armature }
    }
}

/// object_mode_op_string: operator that toggles the given mode.
pub fn object_mode_op_string(object_mode: u32) -> Option<&'static str> {
    if object_mode & mode::EDIT != 0 { return Some("OBJECT_OT_editmode_toggle"); }
    Some(match object_mode {
        mode::SCULPT => "SCULPT_OT_sculptmode_toggle",
        mode::VERTEX_PAINT => "PAINT_OT_vertex_paint_toggle",
        mode::WEIGHT_PAINT => "PAINT_OT_weight_paint_toggle",
        mode::TEXTURE_PAINT => "PAINT_OT_texture_paint_toggle",
        mode::PARTICLE_EDIT => "PARTICLE_OT_particle_edit_toggle",
        mode::POSE => "OBJECT_OT_posemode_toggle",
        mode::PAINT_GREASE_PENCIL => "GREASE_PENCIL_OT_paintmode_toggle",
        mode::SCULPT_GREASE_PENCIL => "GREASE_PENCIL_OT_sculptmode_toggle",
        mode::WEIGHT_GREASE_PENCIL => "GREASE_PENCIL_OT_weightmode_toggle",
        mode::VERTEX_GREASE_PENCIL => "GREASE_PENCIL_OT_vertexmode_toggle",
        mode::SCULPT_CURVES => "CURVES_OT_sculptmode_toggle",
        _ => return None,
    })
}

/// mode_compat_test, following the upstream type/mode matrix.
pub fn mode_compat_test(object: &ModeObject, object_mode: u32) -> bool {
    if object_mode == mode::OBJECT { return true; }
    match object.kind {
        ObjectType::Mesh => {
            if object_mode & (mode::EDIT | mode::SCULPT | mode::VERTEX_PAINT
                              | mode::WEIGHT_PAINT | mode::TEXTURE_PAINT) != 0 {
                return true;
            }
            if object_mode & mode::PARTICLE_EDIT != 0 && object.particle_edit_supported {
                return true;
            }
            false
        }
        ObjectType::CurveLegacy | ObjectType::Surface | ObjectType::Font
        | ObjectType::MetaBall | ObjectType::PointCloud | ObjectType::Lattice => {
            object_mode & mode::EDIT != 0
        }
        ObjectType::Armature => object_mode & (mode::EDIT | mode::POSE) != 0,
        ObjectType::Curves => object_mode & (mode::EDIT | mode::SCULPT_CURVES) != 0,
        ObjectType::GreasePencil => {
            object_mode & (mode::EDIT | mode::PAINT_GREASE_PENCIL | mode::SCULPT_GREASE_PENCIL
                           | mode::WEIGHT_GREASE_PENCIL | mode::VERTEX_GREASE_PENCIL) != 0
        }
        _ => false,
    }
}

/// mode_compat_set: leave the current mode when it blocks the target mode.
/// Returns Err with the upstream report text when the exit fails; the
/// stand-in exit always succeeds for known toggle operators.
pub fn mode_compat_set(object: &mut ModeObject, target_mode: u32) -> Result<bool, String> {
    if object.mode == target_mode || object.mode == mode::OBJECT {
        return Ok(true);
    }
    match object_mode_op_string(object.mode) {
        Some(op) => { object.mode = mode::OBJECT; let _ = op; Ok(true) }
        None => Err("Unable to execute, error changing modes".to_string()),
    }
}

/// mode_set_ex: set the active object's mode, with the upstream
/// linked/packed-data error messages when entry is refused.
pub fn mode_set_ex(
    active: Option<&mut ModeObject>, target_mode: u32, _use_undo: bool,
) -> Result<bool, String> {
    let Some(object) = active else {
        return Ok(target_mode == mode::OBJECT);
    };
    if object.mode == target_mode { return Ok(true); }
    if !mode_compat_test(object, target_mode) { return Ok(false); }
    let toggle_mode = if target_mode == mode::OBJECT { object.mode } else { target_mode };
    let Some(op) = object_mode_op_string(toggle_mode) else {
        return Err(format!("Unable to set invalid object mode {toggle_mode}"));
    };
    if target_mode != mode::OBJECT && !object.data_editable {
        if object.data_packed {
            return Err(format!(
                "The '{}' data-block is packed and not editable. Use \"Make Local\" to make it editable.",
                object.name));
        }
        if object.data_linked {
            return Err(format!(
                "The '{}' data-block is linked and not editable. Use \"Make Local\" to make it editable.",
                object.name));
        }
        return Err(format!("Unable to execute '{op}', error changing modes"));
    }
    object.mode = target_mode;
    Ok(true)
}
/// mode_set: no undo push by default upstream (lower-level callers).
pub fn mode_set(active: Option<&mut ModeObject>, target_mode: u32) -> Result<bool, String> {
    mode_set_ex(active, target_mode, true)
}

/// mode_generic_has_data: edit/pose data exists while in a non-object mode.
pub fn mode_generic_has_data(object: &ModeObject) -> bool {
    object.mode != mode::OBJECT
}
/// mode_generic_exit (ed_object_mode_generic_exit_ex): back to object mode
/// regardless of context; pose data is kept for armatures.
pub fn mode_generic_exit(object: &mut ModeObject) -> bool {
    let was = object.mode;
    object.mode = mode::OBJECT;
    was != mode::OBJECT
}

/// posemode_set_for_weight_paint: entering weight paint on a mesh with an
/// armature modifier puts the armature in pose mode (and vice versa).
pub fn posemode_set_for_weight_paint(
    armature: &mut ModeObject, is_mode_set: bool,
) -> bool {
    if armature.kind != ObjectType::Armature { return false; }
    if is_mode_set {
        if armature.mode == mode::OBJECT { armature.mode = mode::POSE; return true; }
    } else if armature.mode == mode::POSE {
        armature.mode = mode::OBJECT;
        return true;
    }
    false
}

// Transfer Mode operator
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OperatorDef {
    pub name: &'static str, pub idname: &'static str, pub description: &'static str,
    pub flags: u32,
}
pub const OPERATOR_TRANSFER_MODE: OperatorDef = OperatorDef {
    name: "Transfer Mode",
    idname: "OBJECT_OT_transfer_mode",
    description: "Switches the active object and assigns the same mode to a new one under the mouse cursor, leaving the active mode in the current one",
    flags: OPTYPE_REGISTER | OPTYPE_DEPENDS_ON_CURSOR,
};

pub fn object_transfer_mode_poll(active: Option<&ModeObject>, object_under_cursor: bool) -> bool {
    active.is_some_and(|o| o.mode != mode::OBJECT) && object_under_cursor
}

/// Overlay fade for the transfer animation (alpha_from_time_get):
/// linear fade-out over the animation duration, clamped to [0, 1].
pub const MODE_TRANSFER_ANIM_DURATION: f32 = 0.35;
pub fn alpha_from_time_get(anim_time: f32) -> f32 {
    (1.0 - anim_time / MODE_TRANSFER_ANIM_DURATION).clamp(0.0, 1.0)
}
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ModeTransferOverlay { pub start_time: f32, pub active: bool }
impl ModeTransferOverlay {
    pub fn start(&mut self, now: f32) { self.start_time = now; self.active = true; }
    pub fn alpha(&self, now: f32) -> f32 {
        if !self.active { return 0.0; }
        alpha_from_time_get(now - self.start_time)
    }
    pub fn finished(&self, now: f32) -> bool {
        !self.active || now - self.start_time >= MODE_TRANSFER_ANIM_DURATION
    }
}

/// object_transfer_mode_to_base / invoke: destination object takes over
/// the source's mode when compatible; source returns to object mode and
/// selection/active move to the destination.
pub fn object_transfer_mode_invoke(
    source: &mut ModeObject, destination: &mut ModeObject,
) -> Result<bool, String> {
    if source.mode == mode::OBJECT { return Ok(false); }
    if !mode_compat_test(destination, source.mode) { return Ok(false); }
    let transferred = source.mode;
    mode_generic_exit(source);
    source.selected = false;
    destination.selected = true;
    mode_set_ex(Some(destination), transferred, true)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn compat_matrix() {
        let mesh = ModeObject::new("Cube", ObjectType::Mesh);
        assert!(mode_compat_test(&mesh, mode::SCULPT));
        assert!(!mode_compat_test(&mesh, mode::POSE));
        assert!(!mode_compat_test(&mesh, mode::PARTICLE_EDIT));
        let arm = ModeObject::new("Rig", ObjectType::Armature);
        assert!(mode_compat_test(&arm, mode::POSE));
        let cam = ModeObject::new("Cam", ObjectType::Camera);
        assert!(mode_compat_test(&cam, mode::OBJECT));
        assert!(!mode_compat_test(&cam, mode::EDIT));
    }
    #[test]
    fn mode_set_and_op_string() {
        let mut mesh = ModeObject::new("Cube", ObjectType::Mesh);
        assert!(mode_set(Some(&mut mesh), mode::EDIT).unwrap());
        assert_eq!(object_mode_op_string(mesh.mode), Some("OBJECT_OT_editmode_toggle"));
        mesh.data_editable = false;
        mesh.data_linked = true;
        mesh.mode = mode::OBJECT;
        assert!(mode_set(Some(&mut mesh), mode::EDIT).is_err());
    }
    #[test]
    fn transfer_mode() {
        let mut a = ModeObject::new("A", ObjectType::Mesh);
        a.mode = mode::SCULPT;
        a.selected = true;
        let mut b = ModeObject::new("B", ObjectType::Mesh);
        assert!(object_transfer_mode_invoke(&mut a, &mut b).unwrap());
        assert_eq!(a.mode, mode::OBJECT);
        assert_eq!(b.mode, mode::SCULPT);
        assert!(b.selected && !a.selected);
        assert_eq!(alpha_from_time_get(0.0), 1.0);
        assert_eq!(alpha_from_time_get(10.0), 0.0);
    }
}
