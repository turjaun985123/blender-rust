//! Object relations: parenting, tracking, linking, local/single-user.
//! Mirrors `object_relations.cc`: vertex parenting (nearest 1/3 verts),
//! parent set/clear with inverse-matrix handling and loop checks,
//! track constraints, make-links scene/data, make-local, library
//! overrides, make-single-user, drop material/geometry-nodes, unlink.

pub const ORIGINAL_PATH: &str = "source/blender/editors/object/object_relations.cc";
pub const ORIGINAL_LINES: u32 = 3298;
pub const STATUS: &str =
    "written-partial: depsgraph evaluation, armature bone parenting internals, ID remapping/user-count machinery and override diffing omitted; relation logic and operator guards written over stand-ins";

// --- Minimal 4x4 matrix (row-major) ---------------------------------------
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mat4(pub [[f32; 4]; 4]);
impl Mat4 {
    pub fn identity() -> Self {
        let mut m = [[0.0; 4]; 4];
        for i in 0..4 { m[i][i] = 1.0; }
        Self(m)
    }
    pub fn translation(t: [f32; 3]) -> Self {
        let mut m = Self::identity();
        m.0[0][3] = t[0]; m.0[1][3] = t[1]; m.0[2][3] = t[2];
        m
    }
    pub fn mul(self, o: Self) -> Self {
        let mut r = [[0.0; 4]; 4];
        for i in 0..4 { for j in 0..4 {
            r[i][j] = (0..4).map(|k| self.0[i][k] * o.0[k][j]).sum();
        } }
        Self(r)
    }
    pub fn transform_point(self, p: [f32; 3]) -> [f32; 3] {
        [0, 1, 2].map(|i| self.0[i][0] * p[0] + self.0[i][1] * p[1]
            + self.0[i][2] * p[2] + self.0[i][3])
    }
    pub fn inverse(self) -> Option<Self> {
        // Gauss-Jordan with partial pivoting.
        let mut a = self.0;
        let mut inv = Self::identity().0;
        for col in 0..4 {
            let pivot = (col..4).max_by(|&x, &y| a[x][col].abs().total_cmp(&a[y][col].abs()))?;
            if a[pivot][col].abs() < 1e-12 { return None; }
            a.swap(col, pivot); inv.swap(col, pivot);
            let d = a[col][col];
            for j in 0..4 { a[col][j] /= d; inv[col][j] /= d; }
            for row in 0..4 {
                if row == col { continue; }
                let f = a[row][col];
                if f != 0.0 {
                    for j in 0..4 { a[row][j] -= f * a[col][j]; inv[row][j] -= f * inv[col][j]; }
                }
            }
        }
        Some(Self(inv))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObjectType { Mesh, Armature, Lattice, Curve, Empty, Camera, Light, Font, GreasePencil, Other }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParType { Object, Skel, Vert1, Vert3, Bone }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClearParentType { All, KeepTransform, Inverse }
impl ClearParentType {
    pub fn items() -> &'static [(&'static str, &'static str)] {
        &[("CLEAR", "Clear Parent"), ("CLEAR_KEEP_TRANSFORM", "Clear and Keep Transformation"),
          ("CLEAR_INVERSE", "Clear Parent Inverse")]
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MakeParentType {
    Object, Armature, ArmatureName, ArmatureAuto, ArmatureEnvelope,
    Bone, BoneRelative, Curve, Follow, PathConst, Lattice, Vertex, VertexTri,
}
impl MakeParentType {
    pub fn items() -> &'static [(&'static str, &'static str)] {
        &[
            ("OBJECT", "Object"), ("ARMATURE", "Armature Deform"),
            ("ARMATURE_NAME", "With Empty Groups"), ("ARMATURE_AUTO", "With Automatic Weights"),
            ("ARMATURE_ENVELOPE", "With Envelope Weights"), ("BONE", "Bone"),
            ("BONE_RELATIVE", "Bone Relative"), ("CURVE", "Curve Deform"),
            ("FOLLOW", "Follow Path"), ("PATH_CONST", "Path Constraint"),
            ("LATTICE", "Lattice Deform"), ("VERTEX", "Vertex"), ("VERTEX_TRI", "Vertex (Triangle)"),
        ]
    }
    pub fn is_armature(self) -> bool {
        matches!(self, Self::Armature | Self::ArmatureName | Self::ArmatureAuto | Self::ArmatureEnvelope)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ModifierRef { pub mod_type: &'static str, pub target: Option<usize> }
#[derive(Clone, Debug, PartialEq)]
pub struct ConstraintRef { pub con_type: &'static str, pub target: Option<usize>, pub subtarget: String }

#[derive(Clone, Debug)]
pub struct Object {
    pub name: String,
    pub ob_type: ObjectType,
    pub parent: Option<usize>,
    pub partype: ParType,
    pub parsubstr: String,
    pub parentinv: Mat4,
    pub matrix_world: Mat4,
    pub loc: [f32; 3],
    pub modifiers: Vec<ModifierRef>,
    pub constraints: Vec<ConstraintRef>,
    pub data_id: u64,
    pub material_ids: Vec<u64>,
    pub collections: Vec<u64>,
    pub scenes: Vec<u64>,
    pub selected: bool,
    pub editable: bool,
    pub is_liboverride: bool,
    pub is_linked_library: bool,
    pub data_users: u32,
    pub object_users: u32,
    pub has_animation: bool,
    pub vertex_groups: Vec<String>,
    pub recalc_transform: bool,
    pub recalc_geometry: bool,
}
impl Object {
    pub fn new(name: &str, ob_type: ObjectType) -> Self {
        Self { name: name.into(), ob_type, parent: None, partype: ParType::Object,
               parsubstr: String::new(), parentinv: Mat4::identity(),
               matrix_world: Mat4::identity(), loc: [0.0; 3], modifiers: Vec::new(),
               constraints: Vec::new(), data_id: 0, material_ids: Vec::new(),
               collections: Vec::new(), scenes: Vec::new(), selected: false, editable: true,
               is_liboverride: false, is_linked_library: false, data_users: 1, object_users: 1,
               has_animation: false, vertex_groups: Vec::new(),
               recalc_transform: false, recalc_geometry: false }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperatorStatus { Finished, Cancelled }
#[derive(Clone, Debug, Default)]
pub struct Reports(pub Vec<String>);

/// `BKE_object_parent_loop_check`: walking up from `par` must not hit `ob`.
pub fn parent_loop_check(objects: &[Object], par: usize, ob: usize) -> bool {
    let mut cur = Some(par);
    let mut guard = 0;
    while let Some(i) = cur {
        if i == ob { return true; }
        cur = objects.get(i).and_then(|o| o.parent);
        guard += 1;
        if guard > objects.len() + 1 { return true; }
    }
    false
}

fn parent_clear_data(ob: &mut Object) {
    ob.parent = None;
    ob.partype = ParType::Object;
    ob.parsubstr.clear();
}

/// Remove deform modifiers tied to the parent being cleared
/// (Armature/Lattice/Curve modifier referencing that parent).
pub fn object_remove_parent_deform_modifiers(objects: &mut [Object], ob: usize) {
    let Some(par) = objects[ob].parent else { return };
    let par_type = objects[par].ob_type;
    let want = match par_type {
        ObjectType::Armature => "ARMATURE",
        ObjectType::Lattice => "LATTICE",
        ObjectType::Curve => "CURVE",
        _ => return,
    };
    objects[ob].modifiers.retain(|m| !(m.mod_type == want && m.target == Some(par)));
}

pub fn parent_clear(objects: &mut [Object], ob: usize, clear_type: ClearParentType) {
    if objects[ob].parent.is_none() && clear_type != ClearParentType::Inverse {
        // Upstream still resets parentinv below for consistency.
    }
    match clear_type {
        ClearParentType::All => {
            object_remove_parent_deform_modifiers(objects, ob);
            parent_clear_data(&mut objects[ob]);
        }
        ClearParentType::KeepTransform => {
            // Bake the world transform into loc before unparenting.
            let world = objects[ob].matrix_world;
            objects[ob].loc = [world.0[0][3], world.0[1][3], world.0[2][3]];
            parent_clear_data(&mut objects[ob]);
        }
        ClearParentType::Inverse => {
            // Stay parented; only the inverse correction is cleared.
        }
    }
    objects[ob].parentinv = Mat4::identity();
    objects[ob].recalc_transform = true;
    objects[ob].recalc_geometry = true;
}

pub fn parent_clear_exec(
    objects: &mut [Object], selected: &[usize], clear_type: ClearParentType,
) -> OperatorStatus {
    if selected.is_empty() { return OperatorStatus::Cancelled; }
    for &i in selected { parent_clear(objects, i, clear_type); }
    OperatorStatus::Finished
}

/// Low-level `parent_set`: loop or missing parent clears parenting.
pub fn parent_set(objects: &mut [Object], ob: usize, par: Option<usize>, partype: ParType, substr: &str) {
    objects[ob].parentinv = Mat4::identity();
    match par {
        Some(p) if !parent_loop_check(objects, p, ob) => {
            objects[ob].parent = Some(p);
            objects[ob].partype = partype;
            objects[ob].parsubstr = substr.to_string();
        }
        _ => parent_clear_data(&mut objects[ob]),
    }
}

/// Nearest vertex indices to a point (KD-tree stand-in, brute force).
pub fn parent_set_vert_find(verts: &[[f32; 3]], point: [f32; 3], count: usize) -> Vec<usize> {
    let mut scored: Vec<(f32, usize)> = verts.iter().enumerate().map(|(i, v)| {
        ((v[0]-point[0]).powi(2) + (v[1]-point[1]).powi(2) + (v[2]-point[2]).powi(2), i)
    }).collect();
    scored.sort_by(|a, b| a.0.total_cmp(&b.0));
    scored.into_iter().take(count).map(|(_, i)| i).collect()
}

#[derive(Clone, Debug, Default)]
pub struct ParentingContext {
    pub active: Option<usize>,
    pub selected: Vec<usize>,
    pub keep_transform: bool,
    pub xmirror: bool,
}

/// `parent_set_exec` core: parent every selected object (except the
/// active parent itself) according to `kind`, adding deform modifiers /
/// constraints / vertex groups where the type demands it. With
/// `keep_transform`, parentinv preserves the current world transform:
/// `parentinv = parent_world^-1 * child_world`.
pub fn parent_set_exec(
    reports: &mut Reports, objects: &mut [Object], ctx: &ParentingContext, kind: MakeParentType,
) -> OperatorStatus {
    let Some(active) = ctx.active else { return OperatorStatus::Cancelled };
    let children: Vec<usize> = ctx.selected.iter().copied().filter(|&i| i != active).collect();
    if children.is_empty() {
        reports.0.push("No object selected to parent".into());
        return OperatorStatus::Cancelled;
    }
    // Type requirements on the parent.
    let par_type = objects[active].ob_type;
    let type_ok = match kind {
        k if k.is_armature() || matches!(k, MakeParentType::Bone | MakeParentType::BoneRelative) =>
            par_type == ObjectType::Armature,
        MakeParentType::Curve | MakeParentType::Follow => par_type == ObjectType::Curve,
        MakeParentType::Lattice => par_type == ObjectType::Lattice,
        MakeParentType::Vertex | MakeParentType::VertexTri => par_type == ObjectType::Mesh,
        _ => true,
    };
    if !type_ok {
        reports.0.push(format!("Parent type does not support {:?}", kind));
        return OperatorStatus::Cancelled;
    }
    for child in children {
        if parent_loop_check(objects, active, child) {
            reports.0.push(format!("Loop in parents: '{}'", objects[child].name));
            continue;
        }
        let partype = match kind {
            MakeParentType::Vertex => ParType::Vert1,
            MakeParentType::VertexTri => ParType::Vert3,
            MakeParentType::Bone | MakeParentType::BoneRelative => ParType::Bone,
            k if k.is_armature() => ParType::Skel,
            _ => ParType::Object,
        };
        let child_world = objects[child].matrix_world;
        parent_set(objects, child, Some(active), partype, "");
        if ctx.keep_transform {
            if let Some(inv) = objects[active].matrix_world.inverse() {
                objects[child].parentinv = inv.mul(child_world);
            }
        }
        match kind {
            k if k.is_armature() => {
                objects[child].modifiers.push(ModifierRef { mod_type: "ARMATURE", target: Some(active) });
                if k != MakeParentType::Armature {
                    // Empty/auto/envelope weights create vertex groups.
                    if objects[child].vertex_groups.is_empty() {
                        objects[child].vertex_groups.push("Bone".into());
                    }
                }
            }
            MakeParentType::Lattice =>
                objects[child].modifiers.push(ModifierRef { mod_type: "LATTICE", target: Some(active) }),
            MakeParentType::Curve =>
                objects[child].modifiers.push(ModifierRef { mod_type: "CURVE", target: Some(active) }),
            MakeParentType::Follow =>
                objects[child].constraints.push(ConstraintRef {
                    con_type: "FOLLOW_PATH", target: Some(active), subtarget: String::new() }),
            MakeParentType::PathConst =>
                objects[child].constraints.push(ConstraintRef {
                    con_type: "OBJECT_SOLVER", target: Some(active), subtarget: String::new() }),
            _ => {}
        }
        objects[child].recalc_transform = true;
    }
    OperatorStatus::Finished
}

/// Without inverse: parentinv stays identity, so the child jumps to the
/// parent's transform (unless keep_transform bakes loc instead).
pub fn parent_noinv_set_exec(
    objects: &mut [Object], ctx: &ParentingContext,
) -> OperatorStatus {
    let mut reports = Reports::default();
    let status = parent_set_exec(&mut reports, objects, ctx, MakeParentType::Object);
    if status == OperatorStatus::Finished {
        for &i in &ctx.selected {
            if Some(i) != ctx.active { objects[i].parentinv = Mat4::identity(); }
        }
    }
    status
}

/// Vertex parent: active object must be a mesh in edit mode with 1 or 3
/// selected verts; selected objects parent to those verts.
pub fn vertex_parent_set_exec(
    reports: &mut Reports, objects: &mut [Object], active: usize,
    selected: &[usize], selected_verts: &[usize],
) -> OperatorStatus {
    if objects[active].ob_type != ObjectType::Mesh {
        reports.0.push("Active object is not a mesh".into());
        return OperatorStatus::Cancelled;
    }
    let partype = match selected_verts.len() {
        1 => ParType::Vert1,
        3 => ParType::Vert3,
        _ => {
            reports.0.push("Select 1 or 3 vertices to parent to".into());
            return OperatorStatus::Cancelled;
        }
    };
    let mut done = false;
    for &child in selected {
        if child == active || parent_loop_check(objects, active, child) { continue; }
        parent_set(objects, child, Some(active), partype, "");
        objects[child].recalc_transform = true;
        done = true;
    }
    if done { OperatorStatus::Finished } else { OperatorStatus::Cancelled }
}

// --- Tracking ---------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrackType { DampedTrack, TrackTo, LockTrack }
impl TrackType {
    pub fn items() -> &'static [(&'static str, &'static str)] {
        &[("DAMPTRACK", "Damped Track Constraint"), ("TRACKTO", "Track to Constraint"),
          ("LOCKTRACK", "Lock Track Constraint")]
    }
    pub fn constraint_type(self) -> &'static str {
        match self { Self::DampedTrack => "DAMPED_TRACK", Self::TrackTo => "TRACK_TO",
                     Self::LockTrack => "LOCKED_TRACK" }
    }
}

pub fn track_set_exec(
    objects: &mut [Object], active: usize, selected: &[usize], kind: TrackType,
) -> OperatorStatus {
    let mut done = false;
    for &i in selected {
        if i == active { continue; }
        objects[i].constraints.push(ConstraintRef {
            con_type: kind.constraint_type(), target: Some(active), subtarget: String::new() });
        done = true;
    }
    if done { OperatorStatus::Finished } else { OperatorStatus::Cancelled }
}

/// Clear track: remove tracking constraints (and legacy track flag).
pub fn track_clear_exec(objects: &mut [Object], selected: &[usize]) -> OperatorStatus {
    let mut done = false;
    for &i in selected {
        let before = objects[i].constraints.len();
        objects[i].constraints.retain(|c| !matches!(c.con_type,
            "DAMPED_TRACK" | "TRACK_TO" | "LOCKED_TRACK"));
        done |= objects[i].constraints.len() != before;
    }
    if done { OperatorStatus::Finished } else { OperatorStatus::Cancelled }
}

// --- Make links ---------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MakeLinksType { ObjectData, Materials, Collections, Fonts, Modifiers, Constraints }
impl MakeLinksType {
    pub fn items() -> &'static [(&'static str, &'static str)] {
        &[("OBDATA", "Link Object Data"), ("MATERIALS", "Link Materials"),
          ("GROUP", "Link Collections"), ("FONTS", "Link Fonts to Text"),
          ("MODIFIERS", "Copy Modifiers"), ("CONSTRAINTS", "Copy Constraints")]
    }
}

pub fn make_links_scene_exec(
    objects: &mut [Object], selected: &[usize], scene: u64,
) -> OperatorStatus {
    let mut done = false;
    for &i in selected {
        if !objects[i].scenes.contains(&scene) {
            objects[i].scenes.push(scene);
            done = true;
        }
    }
    if done { OperatorStatus::Finished } else { OperatorStatus::Cancelled }
}

/// `allow_make_links_data`: data linking needs matching types (fonts
/// only to text); materials/modifiers/constraints are broader.
pub fn allow_make_links_data(kind: MakeLinksType, src: &Object, dst: &Object) -> bool {
    match kind {
        MakeLinksType::ObjectData => src.ob_type == dst.ob_type && src.data_id != 0,
        MakeLinksType::Fonts => src.ob_type == ObjectType::Font && dst.ob_type == ObjectType::Font,
        MakeLinksType::Materials => !src.material_ids.is_empty(),
        MakeLinksType::Collections => !src.collections.is_empty(),
        MakeLinksType::Modifiers | MakeLinksType::Constraints => true,
    }
}

pub fn make_links_data_exec(
    reports: &mut Reports, objects: &mut [Object], active: usize,
    selected: &[usize], kind: MakeLinksType,
) -> OperatorStatus {
    let src = objects[active].clone();
    let mut done = false;
    for &i in selected {
        if i == active { continue; }
        if !allow_make_links_data(kind, &src, &objects[i]) {
            reports.0.push(format!("Cannot link data to '{}'", objects[i].name));
            continue;
        }
        match kind {
            MakeLinksType::ObjectData | MakeLinksType::Fonts => objects[i].data_id = src.data_id,
            MakeLinksType::Materials => objects[i].material_ids = src.material_ids.clone(),
            MakeLinksType::Collections => {
                for c in &src.collections {
                    if !objects[i].collections.contains(c) { objects[i].collections.push(*c); }
                }
            }
            MakeLinksType::Modifiers => objects[i].modifiers = src.modifiers.clone(),
            MakeLinksType::Constraints => objects[i].constraints = src.constraints.clone(),
        }
        objects[i].recalc_geometry = true;
        done = true;
    }
    if done { OperatorStatus::Finished } else { OperatorStatus::Cancelled }
}

// --- Single user / local / override -------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SingleUserScope { Selected, All }
#[derive(Clone, Copy, Debug, Default)]
pub struct SingleUserProps {
    pub object: bool,
    pub obdata: bool,
    pub material: bool,
    pub animation: bool,
    pub obdata_animation: bool,
}

static NEXT_ID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1_000_000);
fn fresh_id() -> u64 { NEXT_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed) }

/// Make data single-user: objects sharing data with others get a fresh
/// copy (new id) when they have more than one user.
pub fn make_single_user_exec(
    objects: &mut [Object], selected: &[usize], scope: SingleUserScope, props: SingleUserProps,
) -> OperatorStatus {
    let targets: Vec<usize> = match scope {
        SingleUserScope::Selected => selected.to_vec(),
        SingleUserScope::All => (0..objects.len()).collect(),
    };
    let mut done = false;
    for i in targets {
        if props.obdata && objects[i].data_users > 1 {
            objects[i].data_id = fresh_id();
            objects[i].data_users = 1;
            done = true;
        }
        if props.object && objects[i].object_users > 1 {
            objects[i].object_users = 1;
            done = true;
        }
        if props.material && !objects[i].material_ids.is_empty() {
            objects[i].material_ids = objects[i].material_ids.iter().map(|_| fresh_id()).collect();
            done = true;
        }
        if (props.animation || props.obdata_animation) && objects[i].has_animation {
            done = true; // action duplicated in upstream
        }
    }
    if done { OperatorStatus::Finished } else { OperatorStatus::Cancelled }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MakeLocalType { SelectedObjects, SelectedObjectsAndData, All }
impl MakeLocalType {
    pub fn items() -> &'static [(&'static str, &'static str)] {
        &[("SELECT_OBJECT", "Selected Objects"),
          ("SELECT_OBDATA", "Selected Objects and Data"), ("ALL", "All")]
    }
}

pub fn make_local_exec(
    objects: &mut [Object], selected: &[usize], kind: MakeLocalType,
) -> OperatorStatus {
    let targets: Vec<usize> = match kind {
        MakeLocalType::All => (0..objects.len()).collect(),
        _ => selected.to_vec(),
    };
    let mut done = false;
    for i in targets {
        if objects[i].is_linked_library {
            objects[i].is_linked_library = false;
            if kind != MakeLocalType::SelectedObjects {
                objects[i].data_id = fresh_id();
            }
            done = true;
        }
    }
    if done { OperatorStatus::Finished } else { OperatorStatus::Cancelled }
}

/// Override creation requires a linked (library) object that is not
/// already an override.
pub fn make_override_library_exec(
    reports: &mut Reports, objects: &mut [Object], selected: &[usize],
) -> OperatorStatus {
    let mut done = false;
    for &i in selected {
        if !objects[i].is_linked_library {
            reports.0.push(format!("'{}' is not a linked object", objects[i].name));
            continue;
        }
        if objects[i].is_liboverride { continue; }
        objects[i].is_liboverride = true;
        objects[i].is_linked_library = false;
        done = true;
    }
    if done { OperatorStatus::Finished } else { OperatorStatus::Cancelled }
}

pub fn reset_override_library_exec(objects: &mut [Object], selected: &[usize]) -> OperatorStatus {
    let mut done = false;
    for &i in selected {
        if objects[i].is_liboverride {
            objects[i].loc = [0.0; 3]; // back to linked reference values
            objects[i].recalc_transform = true;
            done = true;
        }
    }
    if done { OperatorStatus::Finished } else { OperatorStatus::Cancelled }
}

pub fn clear_override_library_exec(objects: &mut [Object], selected: &[usize]) -> OperatorStatus {
    let mut done = false;
    for &i in selected {
        if objects[i].is_liboverride {
            objects[i].is_liboverride = false;
            objects[i].is_linked_library = true;
            done = true;
        }
    }
    if done { OperatorStatus::Finished } else { OperatorStatus::Cancelled }
}

// --- Drop / unlink --------------------------------------------------------------

pub fn drop_named_material_exec(ob: &mut Object, material: u64) -> OperatorStatus {
    if ob.material_ids.contains(&material) { return OperatorStatus::Cancelled; }
    ob.material_ids.push(material);
    ob.recalc_geometry = true;
    OperatorStatus::Finished
}

/// Geometry-node sockets must be compatible (stand-in check) before a
/// node group can be dropped as a modifier.
pub fn check_geometry_node_group_sockets(has_geometry_in: bool, has_geometry_out: bool) -> bool {
    has_geometry_in && has_geometry_out
}

pub fn drop_geometry_nodes_exec(
    reports: &mut Reports, ob: &mut Object, node_group: u64,
    has_geometry_in: bool, has_geometry_out: bool,
) -> OperatorStatus {
    if !check_geometry_node_group_sockets(has_geometry_in, has_geometry_out) {
        reports.0.push("Node group has no geometry input/output".into());
        return OperatorStatus::Cancelled;
    }
    let _ = node_group;
    ob.modifiers.push(ModifierRef { mod_type: "NODES", target: None });
    ob.recalc_geometry = true;
    OperatorStatus::Finished
}

/// Unlink data: only when the data has other users (else it would be
/// orphaned with no user at all).
pub fn object_unlink_data_exec(ob: &mut Object) -> OperatorStatus {
    if ob.data_id == 0 || ob.data_users <= 1 { return OperatorStatus::Cancelled; }
    ob.data_users -= 1;
    ob.data_id = fresh_id();
    OperatorStatus::Finished
}

#[derive(Clone, Copy, Debug)]
pub struct OperatorDef {
    pub idname: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub props: &'static [&'static str],
}
pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef { idname: "OBJECT_OT_vertex_parent_set", name: "Make Vertex Parent",
        description: "Parent selected objects to the selected vertices", props: &[] },
    OperatorDef { idname: "OBJECT_OT_parent_clear", name: "Clear Parent",
        description: "Clear the object's parenting", props: &["type"] },
    OperatorDef { idname: "OBJECT_OT_parent_set", name: "Make Parent",
        description: "Set the object's parenting", props: &["type", "xmirror", "keep_transform"] },
    OperatorDef { idname: "OBJECT_OT_parent_no_inverse_set", name: "Make Parent without Inverse",
        description: "Set the object's parenting without setting the inverse parent correction",
        props: &["keep_transform"] },
    OperatorDef { idname: "OBJECT_OT_track_clear", name: "Clear Track",
        description: "Clear tracking constraint or flag from object", props: &["type"] },
    OperatorDef { idname: "OBJECT_OT_track_set", name: "Make Track",
        description: "Make the object track another object, using various methods/constraints",
        props: &["type"] },
    OperatorDef { idname: "OBJECT_OT_make_links_scene", name: "Link Objects to Scene",
        description: "Link selection to another scene", props: &["scene"] },
    OperatorDef { idname: "OBJECT_OT_make_links_data", name: "Link/Transfer Data",
        description: "Transfer data from active object to selected objects", props: &["type"] },
    OperatorDef { idname: "OBJECT_OT_make_local", name: "Make Local",
        description: "Make library linked data-blocks local to this file", props: &["type"] },
    OperatorDef { idname: "OBJECT_OT_make_override_library", name: "Make Library Override",
        description: "Make a library override for the selected linked objects",
        props: &["collection"] },
    OperatorDef { idname: "OBJECT_OT_reset_override_library", name: "Reset Library Override",
        description: "Reset the selected local overrides to their linked references values",
        props: &[] },
    OperatorDef { idname: "OBJECT_OT_clear_override_library", name: "Clear Library Override",
        description: "Clear the selected local overrides", props: &[] },
    OperatorDef { idname: "OBJECT_OT_make_single_user", name: "Make Single User",
        description: "Make linked data local to each object",
        props: &["type", "object", "obdata", "material", "animation", "obdata_animation"] },
    OperatorDef { idname: "OBJECT_OT_drop_named_material", name: "Drop Named Material on Object",
        description: "Assign a material to the object by name", props: &["material"] },
    OperatorDef { idname: "OBJECT_OT_drop_geometry_nodes", name: "Drop Geometry Node Group on Object",
        description: "Add a geometry nodes modifier from the dropped node group",
        props: &["session_uid", "show_datablock_in_modifier"] },
    OperatorDef { idname: "OBJECT_OT_unlink_data", name: "Unlink",
        description: "Unlink the object data", props: &[] },
];

#[cfg(test)]
mod tests {
    use super::*;
    fn scene() -> Vec<Object> {
        vec![Object::new("Parent", ObjectType::Empty),
             Object::new("Child", ObjectType::Mesh),
             Object::new("GrandChild", ObjectType::Mesh)]
    }
    #[test]
    fn parent_set_keep_transform_and_loop() {
        let mut obs = scene();
        obs[0].matrix_world = Mat4::translation([10.0, 0.0, 0.0]);
        obs[1].matrix_world = Mat4::translation([12.0, 0.0, 0.0]);
        let ctx = ParentingContext { active: Some(0), selected: vec![0, 1],
                                     keep_transform: true, xmirror: false };
        let mut r = Reports::default();
        assert_eq!(parent_set_exec(&mut r, &mut obs, &ctx, MakeParentType::Object),
                   OperatorStatus::Finished);
        // parentinv * child local keeps world at x=12: inv offset is +2.
        assert!((obs[1].parentinv.0[0][3] - 2.0).abs() < 1e-6);
        // Parenting parent under child would loop.
        let ctx = ParentingContext { active: Some(1), selected: vec![0, 1],
                                     keep_transform: false, xmirror: false };
        parent_set_exec(&mut r, &mut obs, &ctx, MakeParentType::Object);
        assert_eq!(obs[0].parent, None);
    }
    #[test]
    fn clear_types_and_deform_modifier_removal() {
        let mut obs = scene();
        obs[0].ob_type = ObjectType::Armature;
        let ctx = ParentingContext { active: Some(0), selected: vec![0, 1],
                                     keep_transform: false, xmirror: false };
        let mut r = Reports::default();
        parent_set_exec(&mut r, &mut obs, &ctx, MakeParentType::ArmatureAuto);
        assert_eq!(obs[1].modifiers.len(), 1);
        assert!(!obs[1].vertex_groups.is_empty());
        parent_clear(&mut obs, 1, ClearParentType::Inverse);
        assert_eq!(obs[1].parent, Some(0)); // still parented
        parent_clear(&mut obs, 1, ClearParentType::All);
        assert_eq!(obs[1].parent, None);
        assert!(obs[1].modifiers.is_empty());
    }
    #[test]
    fn vertex_parent_and_track() {
        let mut obs = scene();
        let mut r = Reports::default();
        assert_eq!(vertex_parent_set_exec(&mut r, &mut obs, 1, &[1, 2], &[3]),
                   OperatorStatus::Finished);
        assert_eq!(obs[2].partype, ParType::Vert1);
        assert_eq!(vertex_parent_set_exec(&mut r, &mut obs, 1, &[2], &[1, 2]),
                   OperatorStatus::Cancelled);
        track_set_exec(&mut obs, 0, &[1], TrackType::DampedTrack);
        assert_eq!(obs[1].constraints[0].con_type, "DAMPED_TRACK");
        assert_eq!(track_clear_exec(&mut obs, &[1]), OperatorStatus::Finished);
        assert!(obs[1].constraints.is_empty());
        let verts = [[0.0,0.0,0.0],[1.0,0.0,0.0],[5.0,0.0,0.0]];
        assert_eq!(parent_set_vert_find(&verts, [0.9, 0.0, 0.0], 2), vec![1, 0]);
    }
    #[test]
    fn links_single_user_local_override() {
        let mut obs = scene();
        obs[1].data_id = 42; obs[1].data_users = 2;
        obs[2].data_id = 42; obs[2].data_users = 2;
        let mut r = Reports::default();
        assert_eq!(make_links_data_exec(&mut r, &mut obs, 1, &[2], MakeLinksType::ObjectData),
                   OperatorStatus::Finished);
        assert_eq!(make_single_user_exec(&mut obs, &[1], SingleUserScope::Selected,
                   SingleUserProps { obdata: true, ..Default::default() }),
                   OperatorStatus::Finished);
        assert_ne!(obs[1].data_id, 42);
        obs[2].is_linked_library = true;
        assert_eq!(make_override_library_exec(&mut r, &mut obs, &[2]), OperatorStatus::Finished);
        assert!(obs[2].is_liboverride);
        assert_eq!(clear_override_library_exec(&mut obs, &[2]), OperatorStatus::Finished);
        assert!(obs[2].is_linked_library);
        assert_eq!(make_local_exec(&mut obs, &[2], MakeLocalType::SelectedObjectsAndData),
                   OperatorStatus::Finished);
        assert!(!obs[2].is_linked_library);
    }
}
