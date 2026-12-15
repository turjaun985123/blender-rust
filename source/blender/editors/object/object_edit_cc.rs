//! Rust conversion of `source/blender/editors/object/object_edit.cc`
//! (upstream commit 7d892b4e): hide/show, edit/pose mode toggles, motion
//! paths, shade smooth/flat, mode-set and move/link-to-collection ops.
//! Operator definitions are data tables; logic runs over stand-ins.

pub const ORIGINAL_PATH: &str = "source/blender/editors/object/object_edit.cc";
pub const ORIGINAL_LINES: u32 = 2559;
pub const STATUS: &str =
    "written-partial: DNA/edit-mode data loading, BMesh, motion-path baking, menus and depsgraph omitted";

pub const OPTYPE_REGISTER: u32 = 1 << 0;
pub const OPTYPE_UNDO: u32 = 1 << 1;
const RU: u32 = OPTYPE_REGISTER | OPTYPE_UNDO;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OperatorDef {
    pub name: &'static str, pub idname: &'static str, pub description: &'static str,
    pub flags: u32, pub properties: &'static [&'static str],
}
const fn op(name: &'static str, idname: &'static str, description: &'static str, flags: u32, properties: &'static [&'static str]) -> OperatorDef {
    OperatorDef { name, idname, description, flags, properties }
}
pub const OPERATORS: &[OperatorDef] = &[
    op("Show Hidden Objects", "OBJECT_OT_hide_view_clear", "Reveal temporarily hidden objects", RU, &["select"]),
    op("Hide Objects", "OBJECT_OT_hide_view_set", "Temporarily hide objects from the viewport", RU, &["unselected"]),
    op("Hide Other Collections", "OBJECT_OT_hide_collection", "Show only objects in collection (Shift to extend)", RU, &["collection_index", "toggle", "extend"]),
    op("Edit Mode", "OBJECT_OT_editmode_toggle", "Toggle object's edit mode", RU, &[]),
    op("Toggle Pose Mode", "OBJECT_OT_posemode_toggle", "Enable or disable posing/selecting bones", RU, &[]),
    op("Toggle Force Field", "OBJECT_OT_forcefield_toggle", "Toggle object's force field", RU, &[]),
    op("Calculate Object Motion Paths", "OBJECT_OT_paths_calculate", "Generate motion paths for the selected objects", RU, &["display_type", "range", "bake_location"]),
    op("Update Object Paths", "OBJECT_OT_paths_update", "Recalculate motion paths for selected objects", RU, &[]),
    op("Update All Object Paths", "OBJECT_OT_paths_update_visible", "Recalculate all visible motion paths for objects and poses", RU, &[]),
    op("Clear Object Paths", "OBJECT_OT_paths_clear", "Clear object paths", RU, &["only_selected"]),
    op("Shade Flat", "OBJECT_OT_shade_flat", "Render and display faces uniform, using face normals", RU, &[]),
    op("Shade Smooth", "OBJECT_OT_shade_smooth", "Render and display faces smooth, using interpolated vertex normals", RU, &["use_auto_smooth"]),
    op("Shade Smooth by Angle", "OBJECT_OT_shade_smooth_by_angle", "Set the sharpness of mesh edges based on the angle between the neighboring faces", RU, &["angle", "keep_sharp_edges"]),
    op("Shade Auto Smooth", "OBJECT_OT_shade_auto_smooth", "Add modifier to automatically set the sharpness of mesh edges based on the angle between the neighboring faces", RU, &["angle"]),
    op("Set Object Mode", "OBJECT_OT_mode_set", "Sets the object interaction mode", 0, &["mode", "toggle"]),
    op("Set Object Mode with Sub-mode", "OBJECT_OT_mode_set_with_submode", "Sets the object interaction mode with a sub-mode", 0, &["mode", "toggle"]),
    op("Move to Collection", "OBJECT_OT_move_to_collection", "Move objects to a collection", RU, &["collection_index", "is_new", "new_collection_name"]),
    op("Link to Collection", "OBJECT_OT_link_to_collection", "Link objects to a collection", RU, &["collection_index", "is_new", "new_collection_name"]),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectType { Mesh, Curve, Surface, Font, MetaBall, Armature, Lattice, Empty, Camera, Light, GreasePencil, Curves, PointCloud, Volume, Speaker, LightProbe }
impl ObjectType {
    pub fn supports_edit_mode(self) -> bool {
        matches!(self, Self::Mesh | Self::Curve | Self::Surface | Self::Font | Self::MetaBall
                 | Self::Armature | Self::Lattice | Self::GreasePencil | Self::Curves | Self::PointCloud)
    }
    pub fn supports_shade(self) -> bool { matches!(self, Self::Mesh | Self::Curve | Self::Surface | Self::Font) }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Object {
    pub name: String,
    pub kind: ObjectType,
    pub selected: bool,
    pub is_active: bool,
    pub hide_viewport: bool,
    pub mode: String,
    pub collections: Vec<String>,
    pub has_force_field: bool,
    pub has_motion_paths: bool,
    pub shade_smooth: bool,
    pub data_editable: bool,
    pub data_linked: bool,
    pub data_packed: bool,
}
impl Object {
    pub fn new(name: &str, kind: ObjectType) -> Self {
        Self { name: name.to_string(), kind, selected: false, is_active: false,
               hide_viewport: false, mode: "OBJECT".to_string(), collections: Vec::new(),
               has_force_field: false, has_motion_paths: false, shade_smooth: false,
               data_editable: true, data_linked: false, data_packed: false }
    }
    pub fn in_mode(&self) -> bool { self.mode != "OBJECT" }
}

/// object_mode_set_ok_or_report: linked/packed data blocks mode entry.
pub fn object_mode_set_ok_or_report(object: &Object) -> Result<(), String> {
    if object.data_packed {
        return Err(format!("The '{}' data-block is packed and not editable. Use \"Make Local\" to make it editable.", object.name));
    }
    if object.data_linked || !object.data_editable {
        return Err(format!("The '{}' data-block is linked and not editable. Use \"Make Local\" to make it editable.", object.name));
    }
    Ok(())
}
pub fn context_active_object(objects: &[Object]) -> Option<&Object> {
    objects.iter().find(|o| o.is_active)
}
/// objects_in_mode_or_selected / object_in_mode_to_index helpers.
pub fn objects_in_mode_or_selected(objects: &[Object]) -> Vec<&Object> {
    let in_mode: Vec<&Object> = objects.iter().filter(|o| o.in_mode()).collect();
    if !in_mode.is_empty() { return in_mode; }
    objects.iter().filter(|o| o.selected).collect()
}
pub fn object_in_mode_to_index(objects: &[Object], name: &str) -> Option<usize> {
    objects.iter().filter(|o| o.in_mode()).position(|o| o.name == name)
}
pub fn object_in_mode_from_index(objects: &[Object], index: usize) -> Option<&Object> {
    objects.iter().filter(|o| o.in_mode()).nth(index)
}

// Hide / show
pub fn object_hide_poll(objects: &[Object]) -> bool { !objects.is_empty() }
/// hide_view_clear: reveal all; optionally select the revealed objects.
pub fn object_hide_view_clear_exec(objects: &mut [Object], select: bool) -> usize {
    let mut revealed = 0;
    for o in objects.iter_mut() {
        if o.hide_viewport {
            o.hide_viewport = false;
            revealed += 1;
            if select { o.selected = true; }
        }
    }
    revealed
}
/// hide_view_set: hide selected (or unselected with the property).
pub fn object_hide_view_set_exec(objects: &mut [Object], unselected: bool) -> usize {
    let mut hidden = 0;
    for o in objects.iter_mut() {
        if o.selected != unselected && !o.hide_viewport {
            o.hide_viewport = true;
            o.selected = false;
            hidden += 1;
        }
    }
    hidden
}
/// hide_collection: show only objects in the given collection; `extend`
/// keeps currently visible objects visible, `toggle` inverts if already
/// isolated.
pub fn object_hide_collection_exec(
    objects: &mut [Object], collection: &str, extend: bool, toggle: bool,
) -> usize {
    let already_isolated = objects.iter().all(|o| {
        o.hide_viewport == !o.collections.iter().any(|c| c == collection)
    });
    let mut changed = 0;
    for o in objects.iter_mut() {
        let in_collection = o.collections.iter().any(|c| c == collection);
        let new_hide = if toggle && already_isolated { false }
                       else if extend { o.hide_viewport && !in_collection }
                       else { !in_collection };
        if o.hide_viewport != new_hide { o.hide_viewport = new_hide; changed += 1; }
        if o.hide_viewport { o.selected = false; }
    }
    changed
}

// Edit / pose mode
pub fn mesh_needs_keyindex(has_shape_keys: bool, has_vertex_groups: bool) -> bool {
    has_shape_keys || has_vertex_groups
}
pub fn editmode_toggle_poll(objects: &[Object]) -> bool {
    context_active_object(objects).is_some_and(|o| o.kind.supports_edit_mode())
}
/// editmode_toggle_exec over the active object (multi-object edit upstream).
pub fn editmode_toggle_exec(objects: &mut [Object]) -> Result<bool, String> {
    let Some(active) = objects.iter_mut().find(|o| o.is_active) else { return Ok(false) };
    if !active.kind.supports_edit_mode() { return Ok(false); }
    if active.mode == "EDIT" {
        active.mode = "OBJECT".to_string();
    } else {
        object_mode_set_ok_or_report(active)?;
        active.mode = "EDIT".to_string();
    }
    Ok(true)
}
/// posemode_exec: armature only.
pub fn posemode_exec(objects: &mut [Object]) -> Result<bool, String> {
    let Some(active) = objects.iter_mut().find(|o| o.is_active) else { return Ok(false) };
    if active.kind != ObjectType::Armature { return Ok(false); }
    if active.mode == "POSE" {
        active.mode = "OBJECT".to_string();
    } else {
        object_mode_set_ok_or_report(active)?;
        active.mode = "POSE".to_string();
    }
    Ok(true)
}
/// flush_bone_selection_to_pose / flush_pose_selection_to_bone: the two
/// selection sets mirror each other by bone name.
pub fn flush_selection(source_selected: &[String], target: &mut [String]) {
    target.clear();
    target.extend(source_selected.iter().cloned());
}

// Force field
pub fn check_force_modifiers(has_force_modifier: bool) -> bool { has_force_modifier }
pub fn forcefield_toggle_exec(objects: &mut [Object]) -> bool {
    match objects.iter_mut().find(|o| o.is_active) {
        Some(o) => { o.has_force_field = !o.has_force_field; true }
        None => false,
    }
}

// Motion paths
pub fn has_object_motion_paths(objects: &[Object]) -> bool {
    objects.iter().any(|o| o.has_motion_paths)
}
pub fn object_calculate_paths_exec(objects: &mut [Object]) -> usize {
    let mut count = 0;
    for o in objects.iter_mut().filter(|o| o.selected) {
        o.has_motion_paths = true;
        count += 1;
    }
    count
}
pub fn object_update_paths_poll(objects: &[Object]) -> bool {
    objects.iter().any(|o| o.selected && o.has_motion_paths)
}
pub fn object_update_all_paths_poll(objects: &[Object]) -> bool { has_object_motion_paths(objects) }
pub fn motion_paths_clear(objects: &mut [Object], only_selected: bool) -> usize {
    let mut cleared = 0;
    for o in objects.iter_mut() {
        if o.has_motion_paths && (!only_selected || o.selected) {
            o.has_motion_paths = false;
            cleared += 1;
        }
    }
    cleared
}

// Shade smooth / flat
pub fn shade_poll(objects: &[Object]) -> bool {
    objects.iter().any(|o| o.selected && o.kind.supports_shade())
}
pub fn shade_smooth_exec(objects: &mut [Object], smooth: bool) -> usize {
    let mut changed = 0;
    for o in objects.iter_mut().filter(|o| o.selected && o.kind.supports_shade()) {
        if o.shade_smooth != smooth { o.shade_smooth = smooth; changed += 1; }
    }
    changed
}
/// Shade Smooth by Angle: edge is sharp when the face angle exceeds the
/// threshold (default 30 degrees upstream); keep_sharp_edges preserves
/// edges already marked sharp.
pub fn edge_sharp_by_angle(face_angle_deg: f32, threshold_deg: f32, was_sharp: bool, keep_sharp_edges: bool) -> bool {
    face_angle_deg > threshold_deg || (keep_sharp_edges && was_sharp)
}
pub fn is_smooth_by_angle_modifier(modifier_name: &str, node_group_name: &str) -> bool {
    modifier_name == "Smooth by Angle" || node_group_name.contains("Smooth by Angle")
}
pub const DEFAULT_SMOOTH_BY_ANGLE_DEG: f32 = 30.0;

// Mode set
pub fn object_mode_set_poll(objects: &[Object]) -> bool { context_active_object(objects).is_some() }
pub fn object_mode_set_exec(objects: &mut [Object], mode: &str, toggle: bool) -> Result<bool, String> {
    let Some(active) = objects.iter_mut().find(|o| o.is_active) else { return Ok(false) };
    if toggle && active.mode == mode {
        active.mode = "OBJECT".to_string();
        return Ok(true);
    }
    if mode != "OBJECT" { object_mode_set_ok_or_report(active)?; }
    active.mode = mode.to_string();
    Ok(true)
}

// Move / link to collection
pub fn move_to_collection_poll(objects: &[Object]) -> bool {
    objects.iter().any(|o| o.selected)
}
/// Move: selected objects end up only in the target collection.
/// Link: target is added to their memberships.
pub fn move_to_collection_exec(objects: &mut [Object], collection: &str, link_only: bool) -> usize {
    let mut changed = 0;
    for o in objects.iter_mut().filter(|o| o.selected) {
        if link_only {
            if !o.collections.iter().any(|c| c == collection) {
                o.collections.push(collection.to_string());
                changed += 1;
            }
        } else if o.collections != [collection.to_string()] {
            o.collections = vec![collection.to_string()];
            changed += 1;
        }
    }
    changed
}
pub const MENUS: &[&str] = &["OBJECT_MT_move_to_collection", "OBJECT_MT_link_to_collection"];

#[cfg(test)]
mod tests {
    use super::*;
    fn scene() -> Vec<Object> {
        let mut a = Object::new("Cube", ObjectType::Mesh);
        a.selected = true; a.is_active = true; a.collections = vec!["Scene".into()];
        let mut b = Object::new("Lamp", ObjectType::Light);
        b.collections = vec!["Lights".into()];
        vec![a, b]
    }
    #[test]
    fn hide_and_show() {
        let mut s = scene();
        assert_eq!(object_hide_view_set_exec(&mut s, false), 1);
        assert!(s[0].hide_viewport && !s[0].selected);
        assert_eq!(object_hide_view_clear_exec(&mut s, true), 1);
        assert!(s[0].selected);
    }
    #[test]
    fn hide_collection_isolates() {
        let mut s = scene();
        object_hide_collection_exec(&mut s, "Lights", false, false);
        assert!(s[0].hide_viewport && !s[1].hide_viewport);
    }
    #[test]
    fn edit_toggle_and_linked_report() {
        let mut s = scene();
        assert!(editmode_toggle_exec(&mut s).unwrap());
        assert_eq!(s[0].mode, "EDIT");
        s[0].mode = "OBJECT".into();
        s[0].data_linked = true;
        assert!(editmode_toggle_exec(&mut s).is_err());
    }
    #[test]
    fn move_vs_link() {
        let mut s = scene();
        move_to_collection_exec(&mut s, "New", true);
        assert_eq!(s[0].collections.len(), 2);
        move_to_collection_exec(&mut s, "Only", false);
        assert_eq!(s[0].collections, vec!["Only".to_string()]);
    }
}
