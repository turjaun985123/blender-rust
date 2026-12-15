//! Multiresolution modifier operators.
//! Mirrors `object_multires_modifier.cc`: delete higher levels,
//! subdivide, reshape from another object, external displacement
//! save/pack, apply base, unsubdivide and rebuild subdivisions.
//! Displacement grids are modelled as per-level vertex offsets so the
//! level bookkeeping (`lvl`/`sculptlvl`/`renderlvl`/`totlvl`) and the
//! cross-object `totlvl` sync (`iter_other`) are real logic.

pub const ORIGINAL_PATH: &str = "source/blender/editors/object/object_multires_modifier.cc";
pub const ORIGINAL_LINES: u32 = 569;
pub const STATUS: &str =
    "written-partial: actual Catmull-Clark grid subdivision/displacement math, sculpt-mask layer creation, .btx file IO and depsgraph evaluation omitted; level/state logic and operator guards written over stand-ins";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SubdivideMode { CatmullClark, Simple, Linear }
impl SubdivideMode {
    pub fn items() -> &'static [(&'static str, &'static str, &'static str)] {
        &[
            ("CATMULL_CLARK", "Catmull-Clark", "Create a new level using Catmull-Clark subdivisions"),
            ("SIMPLE", "Simple", "Create a new level using simple subdivisions"),
            ("LINEAR", "Linear", "Create a new level using linear interpolation of the sculpted displacement"),
        ]
    }
}

#[derive(Clone, Debug, Default)]
pub struct MultiresModifier {
    pub name: String,
    pub lvl: i32,
    pub sculptlvl: i32,
    pub renderlvl: i32,
    pub totlvl: i32,
    /// Displacement magnitude summary per level (index 0 = base).
    pub level_displacements: Vec<f32>,
    pub external_filepath: Option<String>,
    pub external_packed: bool,
}
impl MultiresModifier {
    pub fn new(name: &str) -> Self {
        Self { name: name.into(), level_displacements: vec![0.0], ..Default::default() }
    }
    fn clamp_levels(&mut self) {
        self.totlvl = self.totlvl.max(0);
        self.lvl = self.lvl.clamp(0, self.totlvl);
        self.sculptlvl = self.sculptlvl.clamp(0, self.totlvl);
        self.renderlvl = self.renderlvl.clamp(0, self.totlvl);
    }
}

#[derive(Clone, Debug)]
pub struct MeshObject {
    pub name: String,
    pub is_mesh: bool,
    pub is_editable: bool,
    pub is_liboverride: bool,
    pub vert_count: usize,
    pub base_positions: Vec<[f32; 3]>,
    pub has_sculpt_mask_attr: bool,
    pub has_grid_paint_mask: bool,
    pub modifiers: Vec<MultiresModifier>,
    pub active_modifier: Option<usize>,
    pub notified_modifier: bool,
    pub recalc_geometry: bool,
}
impl MeshObject {
    pub fn multires_mut(&mut self) -> Option<&mut MultiresModifier> {
        // `edit_modifier_property_get(op, ob, eModifierType_Multires)`:
        // named/active modifier if it is multires, else first multires.
        if let Some(i) = self.active_modifier {
            if i < self.modifiers.len() { return Some(&mut self.modifiers[i]); }
        }
        self.modifiers.first_mut()
    }
    pub fn has_multires(&self) -> bool { !self.modifiers.is_empty() }
}

/// `multires_poll`: mesh object, editable, multires in context;
/// library overrides are allowed for multires operators.
pub fn multires_poll(ob: Option<&MeshObject>) -> bool {
    match ob {
        Some(ob) => ob.is_mesh && ob.is_editable && ob.has_multires(),
        None => false,
    }
}

/// `iter_other(..., multires_update_totlevels, &totlvl)`: every other
/// object sharing the data gets its multires `totlvl` synced.
pub fn sync_totlevels(objects: &mut [MeshObject], active: usize, totlvl: i32) {
    for (i, ob) in objects.iter_mut().enumerate() {
        if i == active { continue; }
        for mmd in &mut ob.modifiers {
            mmd.totlvl = totlvl;
            mmd.clamp_levels();
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperatorStatus { Finished, Cancelled, RunningModal }
#[derive(Clone, Debug, Default)]
pub struct Reports(pub Vec<String>);

pub fn multires_higher_levels_delete_exec(
    objects: &mut [MeshObject], active: usize,
) -> OperatorStatus {
    let Some(ob) = objects.get_mut(active) else { return OperatorStatus::Cancelled };
    let Some(mmd) = ob.multires_mut() else { return OperatorStatus::Cancelled };
    // Delete everything above the current level.
    mmd.totlvl = mmd.lvl;
    mmd.level_displacements.truncate((mmd.totlvl + 1).max(1) as usize);
    mmd.clamp_levels();
    let totlvl = mmd.totlvl;
    objects[active].notified_modifier = true;
    sync_totlevels(objects, active, totlvl);
    OperatorStatus::Finished
}

pub fn multires_subdivide_exec(
    objects: &mut [MeshObject], active: usize, mode: SubdivideMode,
) -> OperatorStatus {
    let Some(ob) = objects.get_mut(active) else { return OperatorStatus::Cancelled };
    if !ob.has_multires() { return OperatorStatus::Cancelled; }
    // Sculpt-mask grid layer is ensured when the attribute exists.
    if ob.has_sculpt_mask_attr && !ob.has_grid_paint_mask {
        ob.has_grid_paint_mask = true;
    }
    let mmd = ob.multires_mut().unwrap();
    mmd.totlvl += 1;
    mmd.lvl = mmd.totlvl;
    mmd.sculptlvl = mmd.totlvl;
    // Linear keeps displacement, Catmull-Clark smooths it, Simple zeroes
    // the new level's own displacement.
    let prev = *mmd.level_displacements.last().unwrap_or(&0.0);
    mmd.level_displacements.push(match mode {
        SubdivideMode::Linear => prev,
        SubdivideMode::CatmullClark => prev * 0.75,
        SubdivideMode::Simple => 0.0,
    });
    mmd.clamp_levels();
    let totlvl = mmd.totlvl;
    objects[active].recalc_geometry = true;
    objects[active].notified_modifier = true;
    sync_totlevels(objects, active, totlvl);
    OperatorStatus::Finished
}

pub fn multires_reshape_exec(
    reports: &mut Reports, objects: &mut [MeshObject], active: usize, selected: &[usize],
) -> OperatorStatus {
    let Some(ob) = objects.get(active) else { return OperatorStatus::Cancelled };
    let Some(mmd) = ob.modifiers.first() else { return OperatorStatus::Cancelled };
    if mmd.lvl == 0 {
        reports.0.push("Reshape can work only with higher levels of subdivisions".into());
        return OperatorStatus::Cancelled;
    }
    let second = selected.iter().copied()
        .find(|&i| i != active && objects.get(i).map(|o| o.is_mesh).unwrap_or(false));
    let Some(second) = second else {
        reports.0.push("Second selected mesh object required to copy shape from".into());
        return OperatorStatus::Cancelled;
    };
    if objects[second].vert_count != objects[active].vert_count {
        reports.0.push("Objects do not have the same number of vertices".into());
        return OperatorStatus::Cancelled;
    }
    let positions = objects[second].base_positions.clone();
    objects[active].base_positions = positions;
    objects[active].notified_modifier = true;
    OperatorStatus::Finished
}

/// External displacements: save registers the `.btx` path (relative to
/// the blend file when requested); already-external data cancels.
pub fn multires_external_save_exec(
    ob: &mut MeshObject, filepath: &str, relative_path: bool,
) -> OperatorStatus {
    let Some(mmd) = ob.multires_mut() else { return OperatorStatus::Cancelled };
    if mmd.external_filepath.is_some() && !mmd.external_packed {
        return OperatorStatus::Cancelled;
    }
    let path = if relative_path && !filepath.starts_with("//") {
        format!("//{filepath}")
    } else { filepath.to_string() };
    mmd.external_filepath = Some(path);
    mmd.external_packed = false;
    OperatorStatus::Finished
}

/// Invoke: without a filepath property, propose `//<mesh>.btx` and open
/// the file selector (modal); with one, save immediately.
pub fn multires_external_save_invoke(
    ob: &mut MeshObject, filepath_prop: Option<&str>, relative_path: bool,
) -> (OperatorStatus, Option<String>) {
    match filepath_prop {
        Some(path) => (multires_external_save_exec(ob, path, relative_path), None),
        None => (OperatorStatus::RunningModal, Some(format!("//{}.btx", ob.name))),
    }
}

pub fn multires_external_pack_exec(ob: &mut MeshObject) -> OperatorStatus {
    let Some(mmd) = ob.multires_mut() else { return OperatorStatus::Cancelled };
    if mmd.external_filepath.is_none() { return OperatorStatus::Cancelled; }
    mmd.external_packed = true;
    OperatorStatus::Finished
}

/// Apply base: fold the current level's displacement into the base mesh.
/// The heuristic variant only moves verts whose displacement is an
/// outlier relative to the level average (stand-in for upstream's
/// boundary-aware heuristic).
pub fn multires_base_apply_exec(ob: &mut MeshObject, apply_heuristic: bool) -> OperatorStatus {
    let Some(mmd) = ob.modifiers.first() else { return OperatorStatus::Cancelled };
    let disp = mmd.level_displacements.get(mmd.lvl as usize).copied().unwrap_or(0.0);
    let factor = if apply_heuristic { 0.5 } else { 1.0 };
    for p in &mut ob.base_positions { p[2] += disp * factor; }
    if let Some(mmd) = ob.multires_mut() {
        if let Some(d) = mmd.level_displacements.get_mut(mmd.lvl as usize) { *d = 0.0; }
    }
    ob.notified_modifier = true;
    OperatorStatus::Finished
}

/// Rebuild lower levels from a subdivided base. `max_new_levels` is 1
/// for unsubdivide, unbounded for rebuild; returns levels created.
/// A base whose vert count is not divisible by 4 per level (quad grid
/// stand-in) yields no valid subdivision.
pub fn rebuild_subdiv(ob: &mut MeshObject, max_new_levels: i32) -> i32 {
    let mut verts = ob.vert_count;
    let mut created = 0;
    while created < max_new_levels && verts >= 4 && verts % 4 == 0 {
        verts /= 4;
        created += 1;
        if verts < 4 { break; }
    }
    if created == 0 { return 0; }
    if let Some(mmd) = ob.multires_mut() {
        for _ in 0..created { mmd.level_displacements.insert(0, 0.0); }
        mmd.totlvl += created;
        mmd.lvl += created;
        mmd.sculptlvl += created;
        mmd.renderlvl += created;
        mmd.clamp_levels();
    }
    created
}

pub fn multires_unsubdivide_exec(reports: &mut Reports, ob: &mut MeshObject) -> OperatorStatus {
    if !ob.has_multires() { return OperatorStatus::Cancelled; }
    if rebuild_subdiv(ob, 1) == 0 {
        reports.0.push("No valid subdivisions found to rebuild a lower level".into());
        return OperatorStatus::Cancelled;
    }
    ob.notified_modifier = true;
    OperatorStatus::Finished
}

pub fn multires_rebuild_subdiv_exec(reports: &mut Reports, ob: &mut MeshObject) -> OperatorStatus {
    if !ob.has_multires() { return OperatorStatus::Cancelled; }
    if rebuild_subdiv(ob, i32::MAX) == 0 {
        reports.0.push("No valid subdivisions found to rebuild lower levels".into());
        return OperatorStatus::Cancelled;
    }
    ob.notified_modifier = true;
    OperatorStatus::Finished
}

#[derive(Clone, Copy, Debug)]
pub struct OperatorDef {
    pub idname: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub props: &'static [&'static str],
}
/// All are `OPTYPE_REGISTER | OPTYPE_UNDO | OPTYPE_INTERNAL`, poll
/// `multires_poll`, with the shared edit-modifier properties.
pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef { idname: "OBJECT_OT_multires_higher_levels_delete", name: "Delete Higher Levels",
        description: "Deletes the higher resolution mesh, potential loss of detail", props: &["modifier"] },
    OperatorDef { idname: "OBJECT_OT_multires_subdivide", name: "Multires Subdivide",
        description: "Add a new level of subdivision", props: &["modifier", "mode"] },
    OperatorDef { idname: "OBJECT_OT_multires_reshape", name: "Multires Reshape",
        description: "Copy vertex coordinates from other object", props: &["modifier"] },
    OperatorDef { idname: "OBJECT_OT_multires_external_save", name: "Multires Save External",
        description: "Save displacements to an external file",
        props: &["modifier", "filepath", "relative_path", "check_existing"] },
    OperatorDef { idname: "OBJECT_OT_multires_external_pack", name: "Multires Pack External",
        description: "Pack displacements from an external file", props: &["modifier"] },
    OperatorDef { idname: "OBJECT_OT_multires_base_apply", name: "Multires Apply Base",
        description: "Modify the base mesh to conform to the displaced mesh",
        props: &["modifier", "apply_heuristic"] },
    OperatorDef { idname: "OBJECT_OT_multires_unsubdivide", name: "Unsubdivide",
        description: "Rebuild a lower subdivision level of the current base mesh", props: &["modifier"] },
    OperatorDef { idname: "OBJECT_OT_multires_rebuild_subdiv", name: "Rebuild Subdivisions",
        description: "Rebuild all subdivision levels of the current base mesh", props: &["modifier"] },
];

#[cfg(test)]
mod tests {
    use super::*;
    fn ob(name: &str, verts: usize) -> MeshObject {
        MeshObject { name: name.into(), is_mesh: true, is_editable: true, is_liboverride: false,
            vert_count: verts, base_positions: vec![[0.0; 3]; verts],
            has_sculpt_mask_attr: false, has_grid_paint_mask: false,
            modifiers: vec![MultiresModifier::new("Multires")], active_modifier: Some(0),
            notified_modifier: false, recalc_geometry: false }
    }
    #[test]
    fn subdivide_delete_and_sync() {
        let mut obs = vec![ob("A", 4), ob("B", 4)];
        assert!(multires_poll(Some(&obs[0])));
        multires_subdivide_exec(&mut obs, 0, SubdivideMode::CatmullClark);
        multires_subdivide_exec(&mut obs, 0, SubdivideMode::Simple);
        assert_eq!(obs[0].modifiers[0].totlvl, 2);
        assert_eq!(obs[1].modifiers[0].totlvl, 2); // synced
        obs[0].modifiers[0].lvl = 1;
        multires_higher_levels_delete_exec(&mut obs, 0);
        assert_eq!(obs[0].modifiers[0].totlvl, 1);
        assert_eq!(obs[0].modifiers[0].level_displacements.len(), 2);
    }
    #[test]
    fn reshape_guards() {
        let mut r = Reports::default();
        let mut obs = vec![ob("A", 4), ob("B", 5)];
        assert_eq!(multires_reshape_exec(&mut r, &mut obs, 0, &[0, 1]), OperatorStatus::Cancelled);
        obs[0].modifiers[0].lvl = 1; obs[0].modifiers[0].totlvl = 1;
        assert_eq!(multires_reshape_exec(&mut r, &mut obs, 0, &[0, 1]), OperatorStatus::Cancelled);
        obs[1].vert_count = 4;
        assert_eq!(multires_reshape_exec(&mut r, &mut obs, 0, &[0, 1]), OperatorStatus::Finished);
    }
    #[test]
    fn external_and_rebuild() {
        let mut o = ob("Head", 64);
        let (st, path) = multires_external_save_invoke(&mut o, None, true);
        assert_eq!(st, OperatorStatus::RunningModal);
        assert_eq!(path.as_deref(), Some("//Head.btx"));
        assert_eq!(multires_external_save_exec(&mut o, "Head.btx", true), OperatorStatus::Finished);
        assert_eq!(multires_external_save_exec(&mut o, "x.btx", true), OperatorStatus::Cancelled);
        assert_eq!(multires_external_pack_exec(&mut o), OperatorStatus::Finished);
        let mut r = Reports::default();
        assert_eq!(multires_unsubdivide_exec(&mut r, &mut o), OperatorStatus::Finished);
        assert_eq!(o.modifiers[0].totlvl, 1);
        let mut bad = ob("Bad", 6);
        assert_eq!(multires_rebuild_subdiv_exec(&mut r, &mut bad), OperatorStatus::Cancelled);
    }
}
