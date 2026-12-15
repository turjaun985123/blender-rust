//! Dynamic topology toggle: triangulate, enable/disable the BMesh sculpt
//! session (with undo variants), attribute/modifier warnings, operator def.
//! Stand-in mesh: faces are index lists; session/undo/notifier effects are
//! recorded as flags instead of touching Main/Depsgraph/BMesh directly.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/sculpt_dyntopo.cc";
pub const ORIGINAL_LINES: u32 = 313;
pub const STATUS: &str = "written-partial: BMesh conversion, undo stack, particle/pointcache reset and confirm dialog as recorded state; triangulate/warning logic real";
pub type Float3 = [f32; 3];

pub mod warn_flag {
    pub const OKAY: u32 = 0;
    pub const ATTRIBUTES: u32 = 1 << 1;
    pub const MODIFIER: u32 = 1 << 2;
}

/// Fan-triangulate faces in place when not already all triangles
/// (upstream: only when totloop != totface * 3).
pub fn triangulate(faces: &mut Vec<Vec<i32>>) {
    let totloop: usize = faces.iter().map(|f| f.len()).sum();
    if totloop == faces.len() * 3 { return; }
    let mut out: Vec<Vec<i32>> = Vec::new();
    for face in faces.iter() {
        if face.len() < 3 { continue; }
        for i in 1..face.len() - 1 {
            out.push(vec![face[0], face[i], face[i + 1]]);
        }
    }
    *faces = out;
}

#[derive(Clone, Debug, Default)]
pub struct DyntopoObject {
    pub faces: Vec<Vec<i32>>,
    pub vert_count: usize,
    pub has_bmesh: bool,
    pub has_bmesh_log: bool,
    pub pbvh_valid: bool,
    pub deform_mats_valid: bool,
    pub mselect_cleared: bool,
    pub sculpt_mask_layer: bool,
    pub dyntopo_node_id_layers: bool,
    pub normals_updated: bool,
    pub geometry_tagged: bool,
    pub particles_reset: bool,
    pub pointcache_reset: bool,
    /// Undo step kinds pushed, in order ("DyntopoBegin"/"DyntopoEnd").
    pub undo_steps: Vec<&'static str>,
    pub wait_cursor: bool,
    pub notifier_sent: bool,
}
impl DyntopoObject {
    pub fn is_dyntopo(&self) -> bool { self.has_bmesh }
}

/// `enable_ex`: free PBVH + deform mats, clear mesh selection, convert mesh
/// to BMesh, triangulate, ensure `.sculpt_mask`, update normals if the face
/// count changed, tag geometry and update the depsgraph.
pub fn enable_ex(ob: &mut DyntopoObject) {
    ob.pbvh_valid = false;
    ob.deform_mats_valid = false;
    ob.mselect_cleared = true;
    let faces_before = ob.faces.len();
    triangulate(&mut ob.faces);
    ob.has_bmesh = true;
    ob.sculpt_mask_layer = true;
    if ob.faces.len() != faces_before { ob.normals_updated = true; }
    ob.geometry_tagged = true;
}

/// Internal disable: drop node-id layers, free PBVH, restore geometry from
/// the undo step when given else write BMesh back, free BMesh + log, reset
/// particles and pointcache, tag geometry.
fn disable_internal(ob: &mut DyntopoObject, restore_from_undo: bool) {
    if ob.has_bmesh { ob.dyntopo_node_id_layers = false; }
    ob.pbvh_valid = false;
    let _ = restore_from_undo; // geometry source choice recorded by caller
    if ob.has_bmesh {
        ob.has_bmesh = false;
        ob.has_bmesh_log = false;
    }
    ob.particles_reset = true;
    ob.pointcache_reset = true;
    ob.geometry_tagged = true;
}
pub fn disable(ob: &mut DyntopoObject, has_undo_step: bool) {
    disable_internal(ob, has_undo_step);
}
pub fn disable_with_undo(ob: &mut DyntopoObject, use_undo: bool) {
    if ob.has_bmesh && use_undo { ob.undo_steps.push("DyntopoEnd"); }
    disable_internal(ob, false);
}
pub fn enable_with_undo(ob: &mut DyntopoObject, use_undo: bool) {
    if !ob.has_bmesh {
        if use_undo { ob.undo_steps.push("DyntopoBegin"); }
        enable_ex(ob);
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum OperatorStatus { Finished, Cancelled, RunningModal }
/// Toggle exec: wait cursor, disable or enable with undo, notify.
pub fn sculpt_dynamic_topology_toggle_exec(ob: &mut DyntopoObject, use_undo: bool) -> OperatorStatus {
    ob.wait_cursor = true;
    if ob.has_bmesh { disable_with_undo(ob, use_undo); }
    else { enable_with_undo(ob, use_undo); }
    ob.wait_cursor = false;
    ob.notifier_sent = true;
    OperatorStatus::Finished
}

pub fn dyntopo_supports_layer(name: &str, is_float: bool, stored_in_bmesh_builtin: bool) -> bool {
    if is_float && name == ".sculpt_mask" { return true; }
    stored_in_bmesh_builtin
}
/// Warn about unsupported attribute layers and enabled constructive
/// (generative) modifiers. Caller asserts dyntopo is not yet enabled.
pub fn check_attribute_warning(layers: &[(&str, bool, bool)],
    modifiers: &[ModifierInfo]) -> u32 {
    let mut flag = warn_flag::OKAY;
    if layers.iter().any(|&(n, f, b)| !dyntopo_supports_layer(n, f, b)) {
        flag |= warn_flag::ATTRIBUTES;
    }
    for md in modifiers {
        if md.enabled_realtime && md.constructive {
            flag |= warn_flag::MODIFIER;
            break;
        }
    }
    flag
}
#[derive(Clone, Copy, Debug, Default)]
pub struct ModifierInfo { pub enabled_realtime: bool, pub constructive: bool }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ToggleInvoke {
    Exec,
    /// Attribute warning reported; still proceeds to exec upstream.
    ExecWithAttributeWarning,
    /// Generative modifiers: confirmation dialog required.
    ConfirmModifiers,
}
pub fn sculpt_dynamic_topology_toggle_invoke(ob: &DyntopoObject, flag: u32) -> ToggleInvoke {
    if ob.has_bmesh { return ToggleInvoke::Exec; }
    if flag & warn_flag::MODIFIER != 0 { return ToggleInvoke::ConfirmModifiers; }
    if flag & warn_flag::ATTRIBUTES != 0 { return ToggleInvoke::ExecWithAttributeWarning; }
    ToggleInvoke::Exec
}
pub const MODIFIER_WARNING: &str =
    "Keeping the modifiers will increase polycount when returning to object mode";

/// Operator definition (`SCULPT_OT_dynamic_topology_toggle`) as data.
#[derive(Clone, Copy, Debug)]
pub struct OperatorDef {
    pub idname: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub poll_sculpt_mode: bool,
}
pub fn sculpt_ot_dynamic_topology_toggle() -> OperatorDef {
    OperatorDef {
        idname: "SCULPT_OT_dynamic_topology_toggle",
        name: "Dynamic Topology Toggle",
        description: "Toggle dynamic topology sculpting",
        poll_sculpt_mode: true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn triangulate_quad() {
        let mut faces = vec![vec![0, 1, 2, 3], vec![0, 2, 4]];
        triangulate(&mut faces);
        assert_eq!(faces.len(), 3);
        assert!(faces.iter().all(|f| f.len() == 3));
        let mut tris = vec![vec![0, 1, 2]];
        triangulate(&mut tris);
        assert_eq!(tris.len(), 1);
    }
    #[test]
    fn toggle_round_trip() {
        let mut ob = DyntopoObject { faces: vec![vec![0, 1, 2, 3]], vert_count: 4,
                                     ..Default::default() };
        assert_eq!(sculpt_dynamic_topology_toggle_exec(&mut ob, true), OperatorStatus::Finished);
        assert!(ob.is_dyntopo() && ob.sculpt_mask_layer && ob.normals_updated);
        assert_eq!(ob.undo_steps, vec!["DyntopoBegin"]);
        sculpt_dynamic_topology_toggle_exec(&mut ob, true);
        assert!(!ob.is_dyntopo() && ob.particles_reset);
        assert_eq!(ob.undo_steps, vec!["DyntopoBegin", "DyntopoEnd"]);
    }
    #[test]
    fn warnings() {
        let layers = [(".sculpt_mask", true, false), ("color", false, false)];
        let mods = [ModifierInfo { enabled_realtime: true, constructive: true }];
        let flag = check_attribute_warning(&layers, &mods);
        assert_eq!(flag, warn_flag::ATTRIBUTES | warn_flag::MODIFIER);
        let ob = DyntopoObject::default();
        assert_eq!(sculpt_dynamic_topology_toggle_invoke(&ob, flag),
                   ToggleInvoke::ConfirmModifiers);
    }
}
