//! Modifier stack operators.
//! Mirrors `object_modifier.cc`: add/remove/clear/move (with PinLast and
//! RequiresOriginalData move rules), apply / apply-as-shape-key /
//! convert particles, copy / copy-to-selected / set-active, skin
//! root/loose/radii/armature, bind operators (corrective smooth, mesh
//! deform, laplacian, surface deform), explode refresh, ocean bake
//! job state, geometry-nodes attribute toggle / tree copy-assign, and
//! Grease Pencil dash/time modifier segment editing.

pub const ORIGINAL_PATH: &str = "source/blender/editors/object/object_modifier.cc";
pub const ORIGINAL_LINES: u32 = 4119;
pub const STATUS: &str =
    "written-partial: depsgraph-evaluated apply geometry conversion, particle-to-mesh conversion, ocean bake rendering, skin armature bone generation and node-tree internals omitted; stack/segment/bind logic and operator guards written over stand-ins";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModifierKind { OnlyDeform, Constructive, NonGeometrical }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModifierType {
    Subsurf, Armature, Lattice, Curve, Mirror, Array, Boolean, Bevel, Solidify,
    Multires, Skin, ParticleSystem, Softbody, Cloth, Collision, Surface,
    CorrectiveSmooth, MeshDeform, LaplacianDeform, SurfaceDeform, Explode,
    Ocean, Nodes, GreasePencilDash, GreasePencilTime, Other,
}
impl ModifierType {
    pub fn kind(self) -> ModifierKind {
        match self {
            Self::Armature | Self::Lattice | Self::Curve | Self::CorrectiveSmooth
            | Self::MeshDeform | Self::LaplacianDeform | Self::SurfaceDeform => ModifierKind::OnlyDeform,
            Self::ParticleSystem | Self::Softbody | Self::Cloth | Self::Collision
            | Self::Surface | Self::Explode | Self::Ocean => ModifierKind::NonGeometrical,
            _ => ModifierKind::Constructive,
        }
    }
    /// `eModifierTypeFlag_RequiresOriginalData` (e.g. multires, skin).
    pub fn requires_original_data(self) -> bool {
        matches!(self, Self::Multires | Self::Skin)
    }
    pub fn default_name(self) -> &'static str {
        match self {
            Self::Subsurf => "Subdivision", Self::Armature => "Armature",
            Self::Lattice => "Lattice", Self::Curve => "Curve", Self::Mirror => "Mirror",
            Self::Array => "Array", Self::Boolean => "Boolean", Self::Bevel => "Bevel",
            Self::Solidify => "Solidify", Self::Multires => "Multires", Self::Skin => "Skin",
            Self::ParticleSystem => "ParticleSystem", Self::Softbody => "Softbody",
            Self::Cloth => "Cloth", Self::Collision => "Collision", Self::Surface => "Surface",
            Self::CorrectiveSmooth => "CorrectiveSmooth", Self::MeshDeform => "MeshDeform",
            Self::LaplacianDeform => "LaplacianDeform", Self::SurfaceDeform => "SurfaceDeform",
            Self::Explode => "Explode", Self::Ocean => "Ocean", Self::Nodes => "GeometryNodes",
            Self::GreasePencilDash => "Dash", Self::GreasePencilTime => "Time",
            Self::Other => "Modifier",
        }
    }
}

pub const MODIFIER_PIN_LAST: u32 = 1 << 0;

#[derive(Clone, Debug, PartialEq)]
pub struct DashSegment { pub dash: i32, pub gap: i32, pub layer: String }
#[derive(Clone, Debug, PartialEq)]
pub struct TimeSegment { pub frame_offset: i32, pub layer: String }

#[derive(Clone, Debug)]
pub struct ModifierData {
    pub name: String,
    pub mod_type: ModifierType,
    pub flag: u32,
    pub show_viewport: bool,
    pub show_render: bool,
    pub bound: bool,
    pub bind_target: Option<usize>,
    pub dash_segments: Vec<DashSegment>,
    pub active_dash_segment: usize,
    pub time_segments: Vec<TimeSegment>,
    pub active_time_segment: usize,
    /// Geometry-nodes input attributes: (name, is_attribute).
    pub node_inputs: Vec<(String, bool)>,
    pub node_tree_id: u64,
}
impl ModifierData {
    pub fn new(mod_type: ModifierType) -> Self {
        Self { name: mod_type.default_name().into(), mod_type, flag: 0,
               show_viewport: true, show_render: true, bound: false, bind_target: None,
               dash_segments: Vec::new(), active_dash_segment: 0,
               time_segments: Vec::new(), active_time_segment: 0,
               node_inputs: Vec::new(), node_tree_id: 0 }
    }
    pub fn pin_last(&self) -> bool { self.flag & MODIFIER_PIN_LAST != 0 }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObjectType { Mesh, Curve, Surface, Font, Lattice, Empty, GreasePencil, Curves, PointCloud, Volume, Other }

#[derive(Clone, Debug)]
pub struct Object {
    pub name: String,
    pub ob_type: ObjectType,
    pub modifiers: Vec<ModifierData>,
    pub active_modifier: Option<usize>,
    pub editable: bool,
    pub is_liboverride: bool,
    pub data_users: u32,
    pub data_id: u64,
    pub in_sculpt_mode: bool,
    pub has_softbody: bool,
    pub has_collision: bool,
    pub has_particles: bool,
    pub shape_keys: Vec<String>,
    pub skin_verts: Vec<SkinVert>,
    pub recalc_geometry: bool,
    pub notified_modifier: bool,
}
impl Object {
    pub fn new(name: &str, ob_type: ObjectType) -> Self {
        Self { name: name.into(), ob_type, modifiers: Vec::new(), active_modifier: None,
               editable: true, is_liboverride: false, data_users: 1, data_id: 0,
               in_sculpt_mode: false, has_softbody: false, has_collision: false,
               has_particles: false, shape_keys: Vec::new(), skin_verts: Vec::new(),
               recalc_geometry: false, notified_modifier: false }
    }
    pub fn find_modifier(&self, name: &str) -> Option<usize> {
        self.modifiers.iter().position(|m| m.name == name)
    }
    fn unique_modifier_name(&self, base: &str) -> String {
        if self.find_modifier(base).is_none() { return base.to_string(); }
        for n in 1..1000 {
            let candidate = format!("{base}.{n:03}");
            if self.find_modifier(&candidate).is_none() { return candidate; }
        }
        base.to_string()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperatorStatus { Finished, Cancelled }
#[derive(Clone, Debug, Default)]
pub struct Reports(pub Vec<String>);

pub fn object_has_modifier(ob: &Object, exclude: Option<usize>, mod_type: ModifierType) -> bool {
    ob.modifiers.iter().enumerate()
        .any(|(i, m)| Some(i) != exclude && m.mod_type == mod_type)
}

/// Safe to delete custom data only if no other modifier of that type
/// exists on this object or any object sharing the data (`iter_other`).
pub fn modifier_safe_to_delete(
    objects: &[Object], ob: usize, exclude: usize, mod_type: ModifierType,
) -> bool {
    if object_has_modifier(&objects[ob], Some(exclude), mod_type) { return false; }
    let data = objects[ob].data_id;
    !objects.iter().enumerate().any(|(i, o)| {
        i != ob && data != 0 && o.data_id == data && object_has_modifier(o, None, mod_type)
    })
}

/// `modifier_add`: appends (before any PinLast modifiers), uniquifies
/// the name, makes it active.
pub fn modifier_add(ob: &mut Object, mod_type: ModifierType, name: Option<&str>) -> usize {
    let mut md = ModifierData::new(mod_type);
    if let Some(n) = name { md.name = n.to_string(); }
    md.name = ob.unique_modifier_name(&md.name.clone());
    let insert_at = ob.modifiers.iter().position(|m| m.pin_last())
        .unwrap_or(ob.modifiers.len());
    ob.modifiers.insert(insert_at, md);
    ob.active_modifier = Some(insert_at);
    ob.recalc_geometry = true;
    ob.notified_modifier = true;
    insert_at
}

fn object_modifier_remove(objects: &mut [Object], ob: usize, index: usize) -> bool {
    if index >= objects[ob].modifiers.len() { return false; }
    let mod_type = objects[ob].modifiers[index].mod_type;
    // Side-effect cleanup per type, as upstream.
    match mod_type {
        ModifierType::Softbody => objects[ob].has_softbody = false,
        ModifierType::Collision => objects[ob].has_collision = false,
        ModifierType::Multires | ModifierType::Skin => {
            let _safe = modifier_safe_to_delete(objects, ob, index, mod_type);
            // Custom data (MDISPS / skin) freed only when safe; the
            // modifier itself is removed either way.
        }
        _ => {}
    }
    objects[ob].modifiers.remove(index);
    if let Some(active) = objects[ob].active_modifier {
        objects[ob].active_modifier = if objects[ob].modifiers.is_empty() { None }
            else { Some(active.min(objects[ob].modifiers.len() - 1)) };
    }
    objects[ob].recalc_geometry = true;
    true
}

pub fn modifier_remove(
    reports: &mut Reports, objects: &mut [Object], ob: usize, index: usize,
) -> bool {
    let name = objects[ob].modifiers.get(index).map(|m| m.name.clone()).unwrap_or_default();
    if !object_modifier_remove(objects, ob, index) {
        reports.0.push(format!("Modifier '{}' not in object '{}'", name, objects[ob].name));
        return false;
    }
    true
}

pub fn modifiers_clear(objects: &mut [Object], ob: usize) {
    while !objects[ob].modifiers.is_empty() {
        object_modifier_remove(objects, ob, 0);
    }
    objects[ob].active_modifier = None;
}

// --- Move rules ---------------------------------------------------------------

pub fn check_move_before(reports: &mut Reports, ob: &Object, index: usize) -> bool {
    if index == 0 || index >= ob.modifiers.len() {
        reports.0.push("Cannot move modifier beyond the start of the list".into());
        return false;
    }
    let (md, prev) = (&ob.modifiers[index], &ob.modifiers[index - 1]);
    if md.pin_last() && !prev.pin_last() {
        return false; // pinned modifiers stay at the end
    }
    if md.mod_type.kind() != ModifierKind::OnlyDeform
        && prev.mod_type.requires_original_data() {
        reports.0.push("Cannot move above a modifier requiring original data".into());
        return false;
    }
    true
}
pub fn check_move_after(reports: &mut Reports, ob: &Object, index: usize) -> bool {
    if index + 1 >= ob.modifiers.len() {
        reports.0.push("Cannot move modifier beyond the end of the list".into());
        return false;
    }
    let (md, next) = (&ob.modifiers[index], &ob.modifiers[index + 1]);
    if next.pin_last() && !md.pin_last() {
        return false;
    }
    if md.mod_type.requires_original_data()
        && next.mod_type.kind() != ModifierKind::OnlyDeform {
        reports.0.push("Cannot move beyond a non-deforming modifier".into());
        return false;
    }
    true
}

pub fn modifier_move_up(reports: &mut Reports, ob: &mut Object, index: usize) -> bool {
    if !check_move_before(reports, ob, index) { return false; }
    ob.modifiers.swap(index, index - 1);
    if ob.active_modifier == Some(index) { ob.active_modifier = Some(index - 1); }
    ob.recalc_geometry = true;
    true
}
pub fn modifier_move_down(reports: &mut Reports, ob: &mut Object, index: usize) -> bool {
    if !check_move_after(reports, ob, index) { return false; }
    ob.modifiers.swap(index, index + 1);
    if ob.active_modifier == Some(index) { ob.active_modifier = Some(index + 1); }
    ob.recalc_geometry = true;
    true
}

/// Move to index, optionally stopping part-way when a move rule blocks
/// (`allow_partial`); without it, a blocked move fails in place.
pub fn modifier_move_to_index(
    reports: &mut Reports, ob: &mut Object, mut index: usize, target: i32, allow_partial: bool,
) -> bool {
    if target < 0 || target as usize >= ob.modifiers.len() {
        reports.0.push("Cannot move modifier beyond the end of the stack".into());
        return false;
    }
    let target = target as usize;
    while index < target {
        if !modifier_move_down(reports, ob, index) {
            return allow_partial && index != target || index == target;
        }
        index += 1;
    }
    while index > target {
        if !modifier_move_up(reports, ob, index) {
            return allow_partial;
        }
        index -= 1;
    }
    true
}

/// Replace dst's stack with a copy of src's (`modifier_link`).
pub fn modifier_link(dst: &mut Object, src: &Object) {
    dst.modifiers = src.modifiers.clone();
    dst.active_modifier = src.active_modifier;
    dst.recalc_geometry = true;
    dst.notified_modifier = true;
}

pub fn modifier_copy(ob: &mut Object, index: usize) -> Option<usize> {
    let md = ob.modifiers.get(index)?.clone();
    let mut copy = md;
    copy.name = ob.unique_modifier_name(&copy.name.clone());
    ob.modifiers.insert(index + 1, copy);
    ob.active_modifier = Some(index + 1);
    ob.recalc_geometry = true;
    Some(index + 1)
}

// --- Poll / property resolution -------------------------------------------------

#[derive(Clone, Copy, Debug)]
pub struct EditContext {
    pub active_object: Option<usize>,
    pub pointer_owner: Option<usize>,
    pub use_selected_objects: bool,
}

pub fn edit_modifier_poll_generic(
    objects: &[Object], ctx: &EditContext, allowed_types: &[ObjectType],
    liboverride_allowed: bool,
) -> bool {
    let Some(owner) = ctx.pointer_owner.or(ctx.active_object) else { return false };
    let Some(ob) = objects.get(owner) else { return false };
    if !allowed_types.is_empty() && !allowed_types.contains(&ob.ob_type) { return false; }
    if ob.is_liboverride && !liboverride_allowed { return false; }
    ob.editable
}
pub fn edit_modifier_poll(objects: &[Object], ctx: &EditContext) -> bool {
    edit_modifier_poll_generic(objects, ctx, &[], false)
}

/// Resolve modifier by `modifier` name property, else active modifier.
pub fn edit_modifier_property_get(ob: &Object, prop_name: Option<&str>) -> Option<usize> {
    match prop_name {
        Some(name) => ob.find_modifier(name),
        None => ob.active_modifier.filter(|&i| i < ob.modifiers.len()),
    }
}

// --- Apply ------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ApplyAs { Data, ShapeKey }

pub fn modifier_apply_poll(objects: &[Object], ctx: &EditContext) -> Result<(), &'static str> {
    if !edit_modifier_poll(objects, ctx) { return Err(""); }
    let ob = &objects[ctx.pointer_owner.or(ctx.active_object).unwrap()];
    if ob.ob_type == ObjectType::Empty { return Err(""); }
    if ob.is_liboverride { return Err(""); }
    if ob.in_sculpt_mode {
        if let Some(active) = ob.active_modifier {
            let constructive_after_multires = ob.modifiers[..active].iter()
                .any(|m| m.mod_type == ModifierType::Multires)
                && ob.modifiers[active].mod_type.kind() == ModifierKind::Constructive;
            if constructive_after_multires {
                return Err("Constructive modifier cannot be applied to multi-res data in sculpt mode");
            }
        }
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, Default)]
pub struct ApplyProps {
    pub report: bool,
    pub single_user: bool,
    pub merge_customdata: bool,
    pub all_keyframes: bool,
}

/// Apply bakes the stack up to and including the modifier into the
/// data and removes those modifiers; as shape key it records a new
/// shape key named after the modifier and removes only that modifier.
pub fn modifier_apply(
    reports: &mut Reports, objects: &mut [Object], ob: usize, index: usize,
    apply_as: ApplyAs, props: ApplyProps,
) -> bool {
    if index >= objects[ob].modifiers.len() { return false; }
    let name = objects[ob].modifiers[index].name.clone();
    if apply_as == ApplyAs::Data && props.single_user && objects[ob].data_users > 1 {
        objects[ob].data_users = 1; // single_obdata_user_make stand-in
    }
    match apply_as {
        ApplyAs::Data => {
            for _ in 0..=index { object_modifier_remove(objects, ob, 0); }
        }
        ApplyAs::ShapeKey => {
            if objects[ob].shape_keys.is_empty() {
                objects[ob].shape_keys.push("Basis".into());
            }
            let key_name = objects[ob].unique_modifier_name(&name);
            objects[ob].shape_keys.push(key_name);
            object_modifier_remove(objects, ob, index);
        }
    }
    objects[ob].recalc_geometry = true;
    objects[ob].notified_modifier = true;
    if props.report && reports.0.is_empty() {
        reports.0.push(format!("Applied modifier: {name}"));
    }
    true
}

pub fn modifier_convert_exec(ob: &mut Object, prop: Option<&str>) -> OperatorStatus {
    // Convert particles to mesh: needs a particle system modifier.
    let Some(idx) = edit_modifier_property_get(ob, prop) else { return OperatorStatus::Cancelled };
    if ob.modifiers[idx].mod_type != ModifierType::ParticleSystem {
        return OperatorStatus::Cancelled;
    }
    ob.has_particles = false;
    ob.recalc_geometry = true;
    OperatorStatus::Finished
}

// --- Copy to selected ---------------------------------------------------------------

pub fn modifier_copy_to_selected_exec(
    objects: &mut [Object], active: usize, selected: &[usize], prop: Option<&str>,
) -> OperatorStatus {
    let Some(idx) = edit_modifier_property_get(&objects[active], prop) else {
        return OperatorStatus::Cancelled;
    };
    let md = objects[active].modifiers[idx].clone();
    let mut done = false;
    for &i in selected {
        if i == active || !objects[i].editable { continue; }
        let mut copy = md.clone();
        copy.name = objects[i].unique_modifier_name(&copy.name.clone());
        objects[i].modifiers.push(copy);
        objects[i].recalc_geometry = true;
        done = true;
    }
    if done { OperatorStatus::Finished } else { OperatorStatus::Cancelled }
}

pub fn modifiers_copy_to_selected_exec(
    objects: &mut [Object], active: usize, selected: &[usize],
) -> OperatorStatus {
    let stack = objects[active].modifiers.clone();
    let mut done = false;
    for &i in selected {
        if i == active || !objects[i].editable { continue; }
        objects[i].modifiers = stack.clone();
        objects[i].active_modifier = objects[active].active_modifier;
        objects[i].recalc_geometry = true;
        done = true;
    }
    if done { OperatorStatus::Finished } else { OperatorStatus::Cancelled }
}

pub fn modifier_set_active_exec(ob: &mut Object, prop: Option<&str>) -> OperatorStatus {
    match edit_modifier_property_get(ob, prop) {
        Some(idx) => { ob.active_modifier = Some(idx); OperatorStatus::Finished }
        None => OperatorStatus::Cancelled,
    }
}

pub fn modifiers_clear_exec(objects: &mut [Object], selected: &[usize]) -> OperatorStatus {
    let mut done = false;
    for &i in selected {
        if !objects[i].modifiers.is_empty() {
            modifiers_clear(objects, i);
            done = true;
        }
    }
    if done { OperatorStatus::Finished } else { OperatorStatus::Cancelled }
}

// --- Skin ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SkinVert {
    pub selected: bool,
    pub is_root: bool,
    pub is_loose: bool,
    pub radius: [f32; 2],
    pub neighbours: [i32; 4],
}

/// Mark selected verts as roots; a root clears roots in its connected
/// component (`skin_root_clear` flood fill), so each component keeps
/// exactly the newly marked roots.
pub fn skin_root_mark_exec(ob: &mut Object) -> OperatorStatus {
    if !ob.modifiers.iter().any(|m| m.mod_type == ModifierType::Skin) {
        return OperatorStatus::Cancelled;
    }
    let selected: Vec<usize> = ob.skin_verts.iter().enumerate()
        .filter(|(_, v)| v.selected).map(|(i, _)| i).collect();
    if selected.is_empty() { return OperatorStatus::Cancelled; }
    // Clear existing roots reachable from any selected vert.
    let mut visited = vec![false; ob.skin_verts.len()];
    let mut stack = selected.clone();
    while let Some(i) = stack.pop() {
        if visited[i] { continue; }
        visited[i] = true;
        if !selected.contains(&i) { ob.skin_verts[i].is_root = false; }
        for n in ob.skin_verts[i].neighbours {
            if n >= 0 && (n as usize) < ob.skin_verts.len() { stack.push(n as usize); }
        }
    }
    for i in selected { ob.skin_verts[i].is_root = true; }
    ob.recalc_geometry = true;
    OperatorStatus::Finished
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SkinLooseAction { Mark, Clear }
pub fn skin_loose_mark_clear_exec(ob: &mut Object, action: SkinLooseAction) -> OperatorStatus {
    let mut done = false;
    for v in &mut ob.skin_verts {
        if v.selected {
            v.is_loose = action == SkinLooseAction::Mark;
            done = true;
        }
    }
    if done { ob.recalc_geometry = true; OperatorStatus::Finished }
    else { OperatorStatus::Cancelled }
}

/// Equalize radii of selected verts to their per-axis average.
pub fn skin_radii_equalize_exec(ob: &mut Object) -> OperatorStatus {
    let selected: Vec<usize> = ob.skin_verts.iter().enumerate()
        .filter(|(_, v)| v.selected).map(|(i, _)| i).collect();
    if selected.is_empty() { return OperatorStatus::Cancelled; }
    let mut avg = [0.0f32; 2];
    for &i in &selected { avg[0] += ob.skin_verts[i].radius[0]; avg[1] += ob.skin_verts[i].radius[1]; }
    avg[0] /= selected.len() as f32;
    avg[1] /= selected.len() as f32;
    for i in selected { ob.skin_verts[i].radius = avg; }
    ob.recalc_geometry = true;
    OperatorStatus::Finished
}

/// Skin armature create: one bone per edge from a root, named after the
/// child vert; returns bone names (bone generation itself omitted).
pub fn skin_armature_create_exec(ob: &Object) -> Option<Vec<String>> {
    if !ob.modifiers.iter().any(|m| m.mod_type == ModifierType::Skin) { return None; }
    let roots: Vec<usize> = ob.skin_verts.iter().enumerate()
        .filter(|(_, v)| v.is_root).map(|(i, _)| i).collect();
    if roots.is_empty() { return None; }
    let mut bones = Vec::new();
    let mut visited = vec![false; ob.skin_verts.len()];
    let mut stack = roots;
    while let Some(i) = stack.pop() {
        if visited[i] { continue; }
        visited[i] = true;
        for n in ob.skin_verts[i].neighbours {
            if n >= 0 && (n as usize) < ob.skin_verts.len() && !visited[n as usize] {
                bones.push(format!("Bone.{n:03}"));
                stack.push(n as usize);
            }
        }
    }
    Some(bones)
}

// --- Bind / refresh / bake ------------------------------------------------------------

fn bind_exec(ob: &mut Object, prop: Option<&str>, want: ModifierType) -> OperatorStatus {
    let Some(idx) = edit_modifier_property_get(ob, prop) else { return OperatorStatus::Cancelled };
    if ob.modifiers[idx].mod_type != want { return OperatorStatus::Cancelled; }
    // Binding toggles: bind when unbound (needs target for cage types),
    // unbind when already bound.
    if ob.modifiers[idx].bound {
        ob.modifiers[idx].bound = false;
    } else {
        let needs_target = matches!(want, ModifierType::MeshDeform | ModifierType::SurfaceDeform);
        if needs_target && ob.modifiers[idx].bind_target.is_none() {
            return OperatorStatus::Cancelled;
        }
        ob.modifiers[idx].bound = true;
    }
    ob.recalc_geometry = true;
    OperatorStatus::Finished
}
pub fn correctivesmooth_bind_exec(ob: &mut Object, p: Option<&str>) -> OperatorStatus {
    bind_exec(ob, p, ModifierType::CorrectiveSmooth)
}
pub fn meshdeform_bind_exec(ob: &mut Object, p: Option<&str>) -> OperatorStatus {
    bind_exec(ob, p, ModifierType::MeshDeform)
}
pub fn laplaciandeform_bind_exec(ob: &mut Object, p: Option<&str>) -> OperatorStatus {
    bind_exec(ob, p, ModifierType::LaplacianDeform)
}
pub fn surfacedeform_bind_exec(ob: &mut Object, p: Option<&str>) -> OperatorStatus {
    bind_exec(ob, p, ModifierType::SurfaceDeform)
}
pub fn explode_refresh_exec(ob: &mut Object, p: Option<&str>) -> OperatorStatus {
    let Some(idx) = edit_modifier_property_get(ob, p) else { return OperatorStatus::Cancelled };
    if ob.modifiers[idx].mod_type != ModifierType::Explode { return OperatorStatus::Cancelled; }
    ob.recalc_geometry = true;
    OperatorStatus::Finished
}

#[derive(Clone, Debug)]
pub struct OceanBakeJob {
    pub frame_start: i32,
    pub frame_end: i32,
    pub filepath: String,
    pub progress: f32,
    pub cancelled: bool,
}
impl OceanBakeJob {
    pub fn new(frame_start: i32, frame_end: i32, filepath: &str) -> Option<Self> {
        if frame_end < frame_start || filepath.is_empty() { return None; }
        Some(Self { frame_start, frame_end, filepath: filepath.into(),
                    progress: 0.0, cancelled: false })
    }
    pub fn frame_count(&self) -> i32 { self.frame_end - self.frame_start + 1 }
    pub fn update(&mut self, frame: i32) {
        self.progress = ((frame - self.frame_start + 1) as f32 / self.frame_count() as f32)
            .clamp(0.0, 1.0);
    }
}
pub fn ocean_bake_exec(ob: &Object, p: Option<&str>, job: &OceanBakeJob) -> OperatorStatus {
    let Some(idx) = edit_modifier_property_get(ob, p) else { return OperatorStatus::Cancelled };
    if ob.modifiers[idx].mod_type != ModifierType::Ocean { return OperatorStatus::Cancelled; }
    let _ = job;
    OperatorStatus::Finished
}

// --- Geometry nodes ----------------------------------------------------------------------

/// Toggle a nodes-modifier input between value and attribute mode.
pub fn geometry_nodes_input_attribute_toggle_exec(
    ob: &mut Object, prop: Option<&str>, input_name: &str,
) -> OperatorStatus {
    let Some(idx) = edit_modifier_property_get(ob, prop) else { return OperatorStatus::Cancelled };
    if ob.modifiers[idx].mod_type != ModifierType::Nodes { return OperatorStatus::Cancelled; }
    for input in &mut ob.modifiers[idx].node_inputs {
        if input.0 == input_name {
            input.1 = !input.1;
            ob.recalc_geometry = true;
            return OperatorStatus::Finished;
        }
    }
    OperatorStatus::Cancelled
}

/// Copy the node tree and assign the copy (fresh id) to the modifier.
pub fn geometry_node_tree_copy_assign_exec(ob: &mut Object, prop: Option<&str>, fresh_tree_id: u64) -> OperatorStatus {
    let Some(idx) = edit_modifier_property_get(ob, prop) else { return OperatorStatus::Cancelled };
    if ob.modifiers[idx].mod_type != ModifierType::Nodes
        || ob.modifiers[idx].node_tree_id == 0 {
        return OperatorStatus::Cancelled;
    }
    ob.modifiers[idx].node_tree_id = fresh_tree_id;
    ob.recalc_geometry = true;
    OperatorStatus::Finished
}

// --- Grease Pencil segments -----------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SegmentMove { Up, Down }

fn segment_move<T>(segments: &mut [T], active: &mut usize, dir: SegmentMove) -> bool {
    match dir {
        SegmentMove::Up if *active > 0 => {
            segments.swap(*active, *active - 1);
            *active -= 1;
            true
        }
        SegmentMove::Down if *active + 1 < segments.len() => {
            segments.swap(*active, *active + 1);
            *active += 1;
            true
        }
        _ => false,
    }
}

fn dash_modifier_mut<'a>(ob: &'a mut Object, prop: Option<&str>) -> Option<&'a mut ModifierData> {
    let idx = edit_modifier_property_get(ob, prop)?;
    if ob.modifiers[idx].mod_type != ModifierType::GreasePencilDash { return None; }
    Some(&mut ob.modifiers[idx])
}
fn time_modifier_mut<'a>(ob: &'a mut Object, prop: Option<&str>) -> Option<&'a mut ModifierData> {
    let idx = edit_modifier_property_get(ob, prop)?;
    if ob.modifiers[idx].mod_type != ModifierType::GreasePencilTime { return None; }
    Some(&mut ob.modifiers[idx])
}

pub fn dash_segment_add_exec(ob: &mut Object, p: Option<&str>) -> OperatorStatus {
    let Some(md) = dash_modifier_mut(ob, p) else { return OperatorStatus::Cancelled };
    md.dash_segments.push(DashSegment { dash: 3, gap: 2, layer: String::new() });
    md.active_dash_segment = md.dash_segments.len() - 1;
    OperatorStatus::Finished
}
pub fn dash_segment_remove_exec(ob: &mut Object, p: Option<&str>) -> OperatorStatus {
    let Some(md) = dash_modifier_mut(ob, p) else { return OperatorStatus::Cancelled };
    if md.dash_segments.is_empty() { return OperatorStatus::Cancelled; }
    let idx = md.active_dash_segment.min(md.dash_segments.len() - 1);
    md.dash_segments.remove(idx);
    md.active_dash_segment = idx.min(md.dash_segments.len().saturating_sub(1));
    OperatorStatus::Finished
}
pub fn dash_segment_move_exec(ob: &mut Object, p: Option<&str>, dir: SegmentMove) -> OperatorStatus {
    let Some(md) = dash_modifier_mut(ob, p) else { return OperatorStatus::Cancelled };
    if segment_move(&mut md.dash_segments, &mut md.active_dash_segment, dir) {
        OperatorStatus::Finished
    } else { OperatorStatus::Cancelled }
}
pub fn time_segment_add_exec(ob: &mut Object, p: Option<&str>) -> OperatorStatus {
    let Some(md) = time_modifier_mut(ob, p) else { return OperatorStatus::Cancelled };
    md.time_segments.push(TimeSegment { frame_offset: 0, layer: String::new() });
    md.active_time_segment = md.time_segments.len() - 1;
    OperatorStatus::Finished
}
pub fn time_segment_remove_exec(ob: &mut Object, p: Option<&str>) -> OperatorStatus {
    let Some(md) = time_modifier_mut(ob, p) else { return OperatorStatus::Cancelled };
    if md.time_segments.is_empty() { return OperatorStatus::Cancelled; }
    let idx = md.active_time_segment.min(md.time_segments.len() - 1);
    md.time_segments.remove(idx);
    md.active_time_segment = idx.min(md.time_segments.len().saturating_sub(1));
    OperatorStatus::Finished
}
pub fn time_segment_move_exec(ob: &mut Object, p: Option<&str>, dir: SegmentMove) -> OperatorStatus {
    let Some(md) = time_modifier_mut(ob, p) else { return OperatorStatus::Cancelled };
    if segment_move(&mut md.time_segments, &mut md.active_time_segment, dir) {
        OperatorStatus::Finished
    } else { OperatorStatus::Cancelled }
}

#[derive(Clone, Copy, Debug)]
pub struct OperatorDef {
    pub idname: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub props: &'static [&'static str],
}
/// Edit-modifier operators share `modifier`/`report` properties and
/// `OPTYPE_REGISTER | OPTYPE_UNDO` (most also `OPTYPE_INTERNAL`).
pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef { idname: "OBJECT_OT_modifier_add", name: "Add Modifier",
        description: "Add a procedural operation/effect to the active object",
        props: &["type", "use_selected_objects"] },
    OperatorDef { idname: "OBJECT_OT_modifier_remove", name: "Remove Modifier",
        description: "Remove a modifier from the active object", props: &["modifier", "report"] },
    OperatorDef { idname: "OBJECT_OT_modifiers_clear", name: "Clear Object Modifiers",
        description: "Clear all modifiers from the selected objects", props: &[] },
    OperatorDef { idname: "OBJECT_OT_modifier_move_up", name: "Move Up Modifier",
        description: "Move modifier up in the stack", props: &["modifier", "report"] },
    OperatorDef { idname: "OBJECT_OT_modifier_move_down", name: "Move Down Modifier",
        description: "Move modifier down in the stack", props: &["modifier", "report"] },
    OperatorDef { idname: "OBJECT_OT_modifier_move_to_index", name: "Move Active Modifier to Index",
        description: "Move the active modifier to the given index in the stack",
        props: &["modifier", "report", "index"] },
    OperatorDef { idname: "OBJECT_OT_modifier_apply", name: "Apply Modifier",
        description: "Apply modifier and remove from the stack",
        props: &["modifier", "report", "single_user", "merge_customdata", "all_keyframes"] },
    OperatorDef { idname: "OBJECT_OT_modifier_apply_as_shapekey", name: "Apply Modifier as Shape Key",
        description: "Apply modifier as a new shape key and remove from the stack",
        props: &["modifier", "report"] },
    OperatorDef { idname: "OBJECT_OT_modifier_convert", name: "Convert Particles to Mesh",
        description: "Convert particles to a mesh object", props: &["modifier", "report"] },
    OperatorDef { idname: "OBJECT_OT_modifier_copy", name: "Copy Modifier",
        description: "Duplicate modifier at the same position in the stack",
        props: &["modifier", "report"] },
    OperatorDef { idname: "OBJECT_OT_modifier_set_active", name: "Set Active Modifier",
        description: "Activate the modifier to use as the context", props: &["modifier", "report"] },
    OperatorDef { idname: "OBJECT_OT_modifier_copy_to_selected", name: "Copy Modifier to Selected",
        description: "Copy the modifier from the active object to all selected objects",
        props: &["modifier", "report"] },
    OperatorDef { idname: "OBJECT_OT_modifiers_copy_to_selected", name: "Copy Modifiers to Selected Objects",
        description: "Copy modifiers to other selected objects", props: &[] },
    OperatorDef { idname: "OBJECT_OT_skin_root_mark", name: "Skin Root Mark",
        description: "Mark selected vertices as roots", props: &[] },
    OperatorDef { idname: "OBJECT_OT_skin_loose_mark_clear", name: "Skin Mark/Clear Loose",
        description: "Mark/clear selected vertices as loose", props: &["action"] },
    OperatorDef { idname: "OBJECT_OT_skin_radii_equalize", name: "Skin Radii Equalize",
        description: "Make skin radii of selected vertices equal on each axis", props: &[] },
    OperatorDef { idname: "OBJECT_OT_skin_armature_create", name: "Skin Armature Create",
        description: "Create an armature that parallels the skin layout", props: &[] },
    OperatorDef { idname: "OBJECT_OT_correctivesmooth_bind", name: "Corrective Smooth Bind",
        description: "Bind base pose in Corrective Smooth modifier", props: &["modifier", "report"] },
    OperatorDef { idname: "OBJECT_OT_meshdeform_bind", name: "Mesh Deform Bind",
        description: "Bind mesh to cage in mesh deform modifier", props: &["modifier", "report"] },
    OperatorDef { idname: "OBJECT_OT_explode_refresh", name: "Explode Refresh",
        description: "Refresh data in the Explode modifier", props: &["modifier", "report"] },
    OperatorDef { idname: "OBJECT_OT_ocean_bake", name: "Bake Ocean",
        description: "Bake an image sequence of ocean data", props: &["modifier", "report"] },
    OperatorDef { idname: "OBJECT_OT_laplaciandeform_bind", name: "Laplacian Deform Bind",
        description: "Bind mesh to system in laplacian deform modifier", props: &["modifier", "report"] },
    OperatorDef { idname: "OBJECT_OT_surfacedeform_bind", name: "Surface Deform Bind",
        description: "Bind mesh to target in surface deform modifier", props: &["modifier", "report"] },
    OperatorDef { idname: "OBJECT_OT_geometry_nodes_input_attribute_toggle",
        name: "Input Attribute Toggle",
        description: "Toggle whether the input is a single value or an attribute",
        props: &["modifier", "input_name"] },
    OperatorDef { idname: "OBJECT_OT_geometry_node_tree_copy_assign",
        name: "New Geometry Node Group",
        description: "Duplicate the geometry node group and assign it to the modifier",
        props: &["modifier"] },
    OperatorDef { idname: "OBJECT_OT_grease_pencil_dash_modifier_segment_add", name: "Add Segment",
        description: "Add a segment to the dash modifier", props: &["modifier"] },
    OperatorDef { idname: "OBJECT_OT_grease_pencil_dash_modifier_segment_remove",
        name: "Remove Dash Segment",
        description: "Remove the active segment from the dash modifier", props: &["modifier"] },
    OperatorDef { idname: "OBJECT_OT_grease_pencil_dash_modifier_segment_move",
        name: "Move Dash Segment",
        description: "Move the active dash segment up or down", props: &["modifier", "direction"] },
    OperatorDef { idname: "OBJECT_OT_grease_pencil_time_modifier_segment_add", name: "Add Segment",
        description: "Add a segment to the time modifier", props: &["modifier"] },
    OperatorDef { idname: "OBJECT_OT_grease_pencil_time_modifier_segment_remove",
        name: "Remove Segment",
        description: "Remove the active segment from the time modifier", props: &["modifier"] },
    OperatorDef { idname: "OBJECT_OT_grease_pencil_time_modifier_segment_move",
        name: "Move Segment",
        description: "Move the active time segment up or down", props: &["modifier", "direction"] },
];

#[cfg(test)]
mod tests {
    use super::*;
    fn ob() -> Object { Object::new("Cube", ObjectType::Mesh) }
    #[test]
    fn add_uniquify_pin_last_and_move_rules() {
        let mut o = ob();
        modifier_add(&mut o, ModifierType::Subsurf, None);
        modifier_add(&mut o, ModifierType::Subsurf, None);
        assert_eq!(o.modifiers[1].name, "Subdivision.001");
        let mut pinned = ModifierData::new(ModifierType::Other);
        pinned.flag = MODIFIER_PIN_LAST;
        o.modifiers.push(pinned);
        modifier_add(&mut o, ModifierType::Mirror, None);
        assert_eq!(o.modifiers[2].mod_type, ModifierType::Mirror); // before pinned
        let mut r = Reports::default();
        assert!(!modifier_move_up(&mut r, &mut o, 0));
        // Cannot move a constructive modifier above multires.
        let mut o = ob();
        modifier_add(&mut o, ModifierType::Multires, None);
        modifier_add(&mut o, ModifierType::Subsurf, None);
        assert!(!modifier_move_up(&mut r, &mut o, 1));
        assert!(r.0.iter().any(|m| m.contains("requiring original data")));
        // Deform modifier may move above multires.
        modifier_add(&mut o, ModifierType::Armature, None);
        assert!(modifier_move_up(&mut r, &mut o, 2));
        assert!(modifier_move_to_index(&mut r, &mut o, 2, 0, false) == false
            || o.modifiers[0].mod_type == ModifierType::Armature);
    }
    #[test]
    fn apply_data_and_shapekey() {
        let mut obs = vec![ob()];
        modifier_add(&mut obs[0], ModifierType::Mirror, None);
        modifier_add(&mut obs[0], ModifierType::Subsurf, None);
        let mut r = Reports::default();
        assert!(modifier_apply(&mut r, &mut obs, 0, 1, ApplyAs::ShapeKey,
                ApplyProps { report: true, ..Default::default() }));
        assert_eq!(obs[0].shape_keys, vec!["Basis".to_string(), "Subdivision".to_string()]);
        assert_eq!(obs[0].modifiers.len(), 1);
        assert!(modifier_apply(&mut r, &mut obs, 0, 0, ApplyAs::Data, ApplyProps::default()));
        assert!(obs[0].modifiers.is_empty());
    }
    #[test]
    fn copy_to_selected_and_clear() {
        let mut obs = vec![ob(), Object::new("Other", ObjectType::Mesh)];
        modifier_add(&mut obs[0], ModifierType::Bevel, None);
        assert_eq!(modifier_copy_to_selected_exec(&mut obs, 0, &[0, 1], None),
                   OperatorStatus::Finished);
        assert_eq!(obs[1].modifiers.len(), 1);
        assert_eq!(modifiers_clear_exec(&mut obs, &[0, 1]), OperatorStatus::Finished);
        assert!(obs[0].modifiers.is_empty() && obs[1].modifiers.is_empty());
    }
    #[test]
    fn skin_root_loose_radii() {
        let mut o = ob();
        modifier_add(&mut o, ModifierType::Skin, None);
        o.skin_verts = vec![
            SkinVert { selected: true, is_root: false, is_loose: false,
                       radius: [1.0, 3.0], neighbours: [1, -1, -1, -1] },
            SkinVert { selected: false, is_root: true, is_loose: false,
                       radius: [3.0, 1.0], neighbours: [0, -1, -1, -1] },
        ];
        assert_eq!(skin_root_mark_exec(&mut o), OperatorStatus::Finished);
        assert!(o.skin_verts[0].is_root && !o.skin_verts[1].is_root);
        assert_eq!(skin_loose_mark_clear_exec(&mut o, SkinLooseAction::Mark),
                   OperatorStatus::Finished);
        assert!(o.skin_verts[0].is_loose);
        o.skin_verts[1].selected = true;
        skin_radii_equalize_exec(&mut o);
        assert_eq!(o.skin_verts[0].radius, [2.0, 2.0]);
        assert_eq!(skin_armature_create_exec(&o).map(|b| b.len()), Some(1));
    }
    #[test]
    fn bind_segments_and_nodes() {
        let mut o = ob();
        modifier_add(&mut o, ModifierType::MeshDeform, None);
        assert_eq!(meshdeform_bind_exec(&mut o, None), OperatorStatus::Cancelled); // no cage
        o.modifiers[0].bind_target = Some(1);
        assert_eq!(meshdeform_bind_exec(&mut o, None), OperatorStatus::Finished);
        assert!(o.modifiers[0].bound);
        modifier_add(&mut o, ModifierType::GreasePencilDash, None);
        dash_segment_add_exec(&mut o, None);
        dash_segment_add_exec(&mut o, None);
        assert_eq!(dash_segment_move_exec(&mut o, None, SegmentMove::Up), OperatorStatus::Finished);
        assert_eq!(dash_segment_remove_exec(&mut o, None), OperatorStatus::Finished);
        modifier_add(&mut o, ModifierType::Nodes, None);
        let idx = o.active_modifier.unwrap();
        o.modifiers[idx].node_inputs.push(("Scale".into(), false));
        o.modifiers[idx].node_tree_id = 5;
        assert_eq!(geometry_nodes_input_attribute_toggle_exec(&mut o, None, "Scale"),
                   OperatorStatus::Finished);
        assert!(o.modifiers[idx].node_inputs[0].1);
        assert_eq!(geometry_node_tree_copy_assign_exec(&mut o, None, 9), OperatorStatus::Finished);
        assert_eq!(o.modifiers[idx].node_tree_id, 9);
    }
}
