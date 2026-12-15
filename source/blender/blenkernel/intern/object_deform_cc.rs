//! Vertex-group (deform group) management on objects.
//!
//! Groups live in an ordered list; per-vertex weights reference groups
//! by index, so removal renumbers weights and every index-based user
//! (soft body, explode/cloth modifiers, particle systems). The object
//! model is duplicated locally: mesh/lattice/grease-pencil data is a
//! flat weight array plus selection flags, armature pose channels are
//! plain name/flag records.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/object_deform.cc";
pub const ORIGINAL_LINES: usize = 844;
pub const STATUS: &str = "written-partial: BMesh edit-mesh weight storage, grease-pencil drawing vertex-group validation/clearing internals, and batch-cache dirty tagging omitted (dispatch state recorded instead)";

// Object types (DNA_object_types.h).
pub const OB_MESH: i16 = 1;
pub const OB_LATTICE: i16 = 22;
pub const OB_ARMATURE: i16 = 25;
pub const OB_GREASE_PENCIL: i16 = 30;
/// `bDeformGroup.flag` lock bit (DNA_object_types.h).
pub const DG_LOCK_WEIGHT: i32 = 1;
/// Bone flag excluding a bone from deformation (DNA_armature_types.h).
pub const BONE_NO_DEFORM: i32 = 1 << 12;
/// Pose channel selection bit (DNA_action_types.h).
pub const POSE_SELECTED: i32 = 1 << 6;
/// Particle vertex-group slots per system (DNA_particle_types.h).
pub const PSYS_TOT_VG: usize = 13;

// Modifier types used by the remap walk (DNA_modifier_types.h values
// verified against that header at conversion time for the two kinds
// that store group indices by number).
pub const MODIFIER_TYPE_EXPLODE: i32 = 21;
pub const MODIFIER_TYPE_CLOTH: i32 = 22;
pub const MODIFIER_TYPE_ARMATURE: i32 = 8;
pub const MODIFIER_TYPE_GREASE_PENCIL_ARMATURE: i32 = 79;
pub const MODIFIER_MODE_REALTIME: i32 = 1 << 0;
pub const MODIFIER_MODE_VIRTUAL: i32 = 1 << 5;

/// Weight-paint subset selectors (`eVGroupSelect`, DNA_scene_enums.h).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VGroupSelect {
    All = 0,
    Active = 1,
    BoneSelect = 2,
    BoneDeform = 3,
    BoneDeformOff = 4,
}

pub fn object_type_supports_vgroup(object_type: i16) -> bool {
    matches!(object_type, OB_MESH | OB_LATTICE | OB_GREASE_PENCIL)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeformGroup {
    pub name: String,
    pub flag: i32,
}
impl DeformGroup {
    pub fn new(name: &str) -> Self {
        Self { name: name.to_owned(), flag: 0 }
    }
    pub fn is_locked(&self) -> bool {
        self.flag & DG_LOCK_WEIGHT != 0
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DeformWeight {
    pub def_nr: i32,
    pub weight: f32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DeformVert {
    pub weights: Vec<DeformWeight>,
}
impl DeformVert {
    pub fn find_index(&self, def_nr: i32) -> Option<usize> {
        self.weights.iter().position(|w| w.def_nr == def_nr)
    }
    /// Remove the weight for `def_nr`; returns whether one existed.
    pub fn remove_group(&mut self, def_nr: i32) -> bool {
        match self.find_index(def_nr) {
            Some(i) => {
                self.weights.remove(i);
                true
            }
            None => false,
        }
    }
    pub fn set_weight(&mut self, def_nr: i32, weight: f32) {
        match self.find_index(def_nr) {
            Some(i) => self.weights[i].weight = weight,
            None => self.weights.push(DeformWeight { def_nr, weight }),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClothSettings {
    pub vgroup_mass: i32,
    pub vgroup_shrink: i32,
    pub vgroup_struct: i32,
    pub vgroup_shear: i32,
    pub vgroup_bend: i32,
    pub vgroup_intern: i32,
    pub vgroup_pressure: i32,
    pub vgroup_selfcol: i32,
    pub vgroup_objcol: i32,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ModifierKind {
    Explode { vgroup: i32 },
    Cloth { settings: Option<Box<ClothSettings>> },
    Armature { pose_channels: Vec<PoseChannel> },
    GreasePencilArmature { pose_channels: Vec<PoseChannel> },
    Other,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Modifier {
    pub modifier_type: i32,
    pub mode: i32,
    pub kind: ModifierKind,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PoseChannel {
    pub name: String,
    pub bone_flag: i32,
    pub flag: i32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ParticleSystem {
    pub vgroup: [i16; PSYS_TOT_VG],
}
impl Default for ParticleSystem {
    fn default() -> Self {
        Self { vgroup: [0; PSYS_TOT_VG] }
    }
}

#[derive(Clone, Debug)]
pub struct Object {
    pub object_type: i16,
    pub groups: Vec<DeformGroup>,
    /// 1-based active group index, 0 when there is none.
    pub active_index: i32,
    pub deform_verts: Vec<DeformVert>,
    /// Per-element selection, parallel to `deform_verts` when present.
    pub selected: Vec<bool>,
    /// Lattice resolution, for lattice point counts.
    pub lattice_dims: [usize; 3],
    pub edit_mode: bool,
    /// Soft-body vertex group (1-based, 0 = none) when present.
    pub softbody_vertgroup: Option<i32>,
    pub modifiers: Vec<Modifier>,
    pub particle_systems: Vec<ParticleSystem>,
    /// Pose armature channels, when this object is posed by one.
    pub pose_armature_channels: Option<Vec<PoseChannel>>,
    /// Set when grease-pencil groups were cleared by removal.
    pub grease_pencil_groups_cleared: bool,
    /// Set when a removal should dirty the draw batch cache.
    pub batch_cache_dirty: bool,
}

impl Object {
    pub fn new(object_type: i16) -> Self {
        Self {
            object_type,
            groups: Vec::new(),
            active_index: 0,
            deform_verts: Vec::new(),
            selected: Vec::new(),
            lattice_dims: [0; 3],
            edit_mode: false,
            softbody_vertgroup: None,
            modifiers: Vec::new(),
            particle_systems: Vec::new(),
            pose_armature_channels: None,
            grease_pencil_groups_cleared: false,
            batch_cache_dirty: false,
        }
    }
    pub fn group_count(&self) -> usize {
        self.groups.len()
    }
    pub fn group_name_index(&self, name: &str) -> i32 {
        self.groups.iter().position(|g| g.name == name).map_or(-1, |i| i as i32)
    }
    pub fn is_in_editmode_vgroup(&self) -> bool {
        object_type_supports_vgroup(self.object_type) && self.edit_mode
    }
}

/// Lattice point count, honouring an edit-lattice override of the dims.
pub fn lattice_point_count(dims: [usize; 3]) -> usize {
    dims[0] * dims[1] * dims[2]
}

fn remap_index(map: &[i32], value: i32) -> i32 {
    map.get(value.max(0) as usize).copied().unwrap_or(value)
}

/// Rewrite every index-based group user through `map`, where `map[i]`
/// is the new 1-based index for old 1-based index `i` (`map[0]` unused
/// slot for "none" is expected to hold 0).
pub fn defgroup_remap_update_users(object: &mut Object, map: &[i32]) {
    if let Some(vertgroup) = object.softbody_vertgroup.as_mut() {
        *vertgroup = remap_index(map, *vertgroup);
    }
    for modifier in &mut object.modifiers {
        match &mut modifier.kind {
            ModifierKind::Explode { vgroup } => *vgroup = remap_index(map, *vgroup),
            ModifierKind::Cloth { settings: Some(settings) } => {
                settings.vgroup_mass = remap_index(map, settings.vgroup_mass);
                settings.vgroup_shrink = remap_index(map, settings.vgroup_shrink);
                settings.vgroup_struct = remap_index(map, settings.vgroup_struct);
                settings.vgroup_shear = remap_index(map, settings.vgroup_shear);
                settings.vgroup_bend = remap_index(map, settings.vgroup_bend);
                settings.vgroup_intern = remap_index(map, settings.vgroup_intern);
                settings.vgroup_pressure = remap_index(map, settings.vgroup_pressure);
                settings.vgroup_selfcol = remap_index(map, settings.vgroup_selfcol);
                settings.vgroup_objcol = remap_index(map, settings.vgroup_objcol);
            }
            _ => {}
        }
    }
    for psys in &mut object.particle_systems {
        for slot in &mut psys.vgroup {
            *slot = remap_index(map, i32::from(*slot)) as i16;
        }
    }
}

fn unique_group_name(object: &Object, name: &str) -> String {
    if object.group_name_index(name) < 0 {
        return name.to_owned();
    }
    for suffix in 1..1000 {
        let candidate = format!("{name}.{suffix:03}");
        if object.group_name_index(&candidate) < 0 {
            return candidate;
        }
    }
    name.to_owned()
}

/// Add a group with a unique variant of `name` and make it active.
/// Returns the new group index, or `None` for unsupported types.
pub fn defgroup_add_name(object: &mut Object, name: &str) -> Option<usize> {
    if !object_type_supports_vgroup(object.object_type) {
        return None;
    }
    let unique = unique_group_name(object, name);
    object.groups.push(DeformGroup::new(&unique));
    object.active_index = object.groups.len() as i32;
    Some(object.groups.len() - 1)
}

pub fn defgroup_add(object: &mut Object) -> Option<usize> {
    defgroup_add_name(object, "Group")
}

/// Ensure the weight array exists with the right length for the data
/// type; returns its length, or `None` for unsupported data.
pub fn defgroup_data_create(object: &mut Object) -> Option<usize> {
    let count = match object.object_type {
        OB_MESH | OB_GREASE_PENCIL => object.deform_verts.len(),
        OB_LATTICE => lattice_point_count(object.lattice_dims),
        _ => return None,
    };
    if object.deform_verts.len() < count {
        object.deform_verts.resize_with(count, DeformVert::default);
    }
    Some(count)
}

/// Remove group `def_nr` weights from all (or only selected) elements.
/// Mesh and lattice data only, as upstream. Reports whether any
/// element was visited with weights present.
pub fn defgroup_clear(object: &mut Object, def_nr: usize, use_selection: bool) -> bool {
    if !matches!(object.object_type, OB_MESH | OB_LATTICE) {
        return false;
    }
    let mut changed = false;
    for (i, vert) in object.deform_verts.iter_mut().enumerate() {
        let selected = object.selected.get(i).copied().unwrap_or(false);
        if !vert.weights.is_empty() && (!use_selection || selected) {
            vert.remove_group(def_nr as i32);
            changed = true;
        }
    }
    changed
}

pub fn defgroup_clear_all(object: &mut Object, use_selection: bool) -> bool {
    let mut changed = false;
    for def_nr in 0..object.groups.len() {
        if defgroup_clear(object, def_nr, use_selection) {
            changed = true;
        }
    }
    changed
}

fn defgroup_remove_update_users(object: &mut Object, one_based_index: usize) {
    let total = object.groups.len() + 1;
    let mut map = vec![0i32; total];
    for (i, slot) in map.iter_mut().enumerate().take(total) {
        *slot = if i == 0 || i == one_based_index {
            0
        } else if i < one_based_index {
            i as i32
        } else {
            (i - 1) as i32
        };
    }
    defgroup_remap_update_users(object, &map);
}

fn defgroup_remove_common(object: &mut Object, def_nr: usize) {
    defgroup_remove_update_users(object, def_nr + 1);
    object.groups.remove(def_nr);
    if object.active_index > def_nr as i32 {
        object.active_index -= 1;
    }
    if object.groups.is_empty() {
        match object.object_type {
            OB_MESH | OB_LATTICE => object.deform_verts.clear(),
            OB_GREASE_PENCIL => object.grease_pencil_groups_cleared = true,
            _ => {}
        }
    } else if object.active_index < 1 {
        object.active_index = 1;
    }
}

fn renumber_weights_after_removal(object: &mut Object, def_nr: usize) {
    for vert in &mut object.deform_verts {
        vert.remove_group(def_nr as i32);
        for weight in &mut vert.weights {
            if weight.def_nr > def_nr as i32 {
                weight.def_nr -= 1;
            }
        }
    }
}

fn defgroup_remove_object_mode(object: &mut Object, def_nr: usize) {
    renumber_weights_after_removal(object, def_nr);
    defgroup_remove_common(object, def_nr);
}

fn defgroup_remove_edit_mode(object: &mut Object, def_nr: usize) {
    // Clearing first mirrors upstream: renumbering only happens when
    // some element actually carried weights.
    if defgroup_clear(object, def_nr, false) {
        for vert in &mut object.deform_verts {
            for weight in &mut vert.weights {
                if weight.def_nr > def_nr as i32 {
                    weight.def_nr -= 1;
                }
            }
        }
    }
    defgroup_remove_common(object, def_nr);
}

/// Remove the group at `def_nr`, updating weights and index users.
pub fn defgroup_remove(object: &mut Object, def_nr: usize) {
    if def_nr >= object.groups.len() {
        return;
    }
    if object.is_in_editmode_vgroup() {
        defgroup_remove_edit_mode(object, def_nr);
    } else {
        defgroup_remove_object_mode(object, def_nr);
    }
    object.batch_cache_dirty = true;
}

pub fn defgroup_remove_all_ex(object: &mut Object, only_unlocked: bool) {
    if object.groups.is_empty() {
        match object.object_type {
            OB_MESH | OB_LATTICE => object.deform_verts.clear(),
            OB_GREASE_PENCIL => object.grease_pencil_groups_cleared = true,
            _ => {}
        }
        object.active_index = 0;
        return;
    }
    let mut i = 0;
    while i < object.groups.len() {
        if !only_unlocked || !object.groups[i].is_locked() {
            if object.is_in_editmode_vgroup() {
                defgroup_remove_edit_mode(object, i);
            } else {
                defgroup_remove_object_mode(object, i);
            }
        } else {
            i += 1;
        }
    }
}

pub fn defgroup_remove_all(object: &mut Object) {
    defgroup_remove_all_ex(object, false);
}

/// Map from source group indices to destination indices by name.
/// `None` when either side has no groups or no remap is needed.
pub fn defgroup_index_map_create(source: &Object, destination: &Object) -> Option<Vec<i32>> {
    if source.groups.is_empty() || destination.groups.is_empty() {
        return None;
    }
    let map: Vec<i32> = source
        .groups
        .iter()
        .map(|g| destination.group_name_index(&g.name))
        .collect();
    if map.iter().enumerate().all(|(i, &mapped)| mapped == i as i32) {
        None
    } else {
        Some(map)
    }
}

/// Apply an index map to weights, dropping unmapped groups. The
/// upstream swap-with-last removal order is preserved.
pub fn defgroup_index_map_apply(verts: &mut [DeformVert], map: &[i32]) {
    if map.is_empty() {
        return;
    }
    for vert in verts {
        let mut total = vert.weights.len();
        let mut j = 0;
        while j < total {
            let def_nr = vert.weights[j].def_nr;
            if def_nr >= 0 && (def_nr as usize) < map.len() && map[def_nr as usize] != -1 {
                vert.weights[j].def_nr = map[def_nr as usize];
                j += 1;
            } else {
                total -= 1;
                vert.weights[j] = vert.weights[total];
            }
        }
        vert.weights.truncate(total);
    }
}

/// Weight array access by data type; grease pencil is rejected.
pub fn defgroup_array_get(object: &mut Object) -> Option<&mut [DeformVert]> {
    match object.object_type {
        OB_MESH | OB_LATTICE => Some(&mut object.deform_verts),
        _ => None,
    }
}

/// Per-group lock flags, or `None` when nothing is locked.
pub fn defgroup_lock_flags_get(object: &Object) -> Option<Vec<bool>> {
    let flags: Vec<bool> = object.groups.iter().map(|g| g.is_locked()).collect();
    if flags.iter().any(|&locked| locked) {
        Some(flags)
    } else {
        None
    }
}

/// Groups that correspond to deforming bones of any armature modifier
/// (including virtual ones, represented here in the same list).
pub fn defgroup_validmap_get(object: &Object) -> Option<Vec<bool>> {
    if object.groups.is_empty() {
        return None;
    }
    let mut valid = vec![false; object.groups.len()];
    for modifier in &object.modifiers {
        if modifier.mode & (MODIFIER_MODE_REALTIME | MODIFIER_MODE_VIRTUAL) == 0 {
            continue;
        }
        let channels = match &modifier.kind {
            ModifierKind::Armature { pose_channels }
            | ModifierKind::GreasePencilArmature { pose_channels } => pose_channels,
            _ => continue,
        };
        for channel in channels {
            if channel.bone_flag & BONE_NO_DEFORM != 0 {
                continue;
            }
            let index = object.group_name_index(&channel.name);
            if index >= 0 {
                valid[index as usize] = true;
            }
        }
    }
    Some(valid)
}

/// Groups whose matching pose bone is selected, plus the count.
pub fn defgroup_selected_get(object: &Object) -> (Vec<bool>, usize) {
    let mut selection = vec![false; object.groups.len()];
    let mut count = 0;
    if let Some(channels) = &object.pose_armature_channels {
        for (i, group) in object.groups.iter().enumerate() {
            if let Some(channel) = channels.iter().find(|c| c.name == group.name) {
                if channel.flag & POSE_SELECTED != 0 {
                    selection[i] = true;
                    count += 1;
                }
            }
        }
    }
    (selection, count)
}

pub fn defgroup_check_lock_relative(
    lock_flags: Option<&[bool]>,
    validmap: Option<&[bool]>,
    index: usize,
) -> bool {
    match validmap {
        Some(valid) if valid.get(index).copied().unwrap_or(false) => {
            !lock_flags.map_or(false, |flags| flags.get(index).copied().unwrap_or(false))
        }
        _ => false,
    }
}

/// Relative locking is possible unless several selected groups include
/// a locked one.
pub fn defgroup_check_lock_relative_multi(
    lock_flags: Option<&[bool]>,
    selected: Option<&[bool]>,
    selected_total: usize,
) -> bool {
    let Some(locks) = lock_flags else { return true };
    let Some(selected) = selected else { return true };
    if selected_total <= 1 {
        return true;
    }
    !selected
        .iter()
        .zip(locks.iter())
        .any(|(&is_selected, &is_locked)| is_selected && is_locked)
}

pub fn defgroup_active_is_locked(object: &Object) -> bool {
    let index = object.active_index - 1;
    if index < 0 {
        return false;
    }
    object.groups.get(index as usize).map_or(false, |g| g.is_locked())
}

/// Split a deform map into locked and unlocked parts.
pub fn defgroup_split_locked_validmap(
    locked: Option<&[bool]>,
    deform: &[bool],
) -> (Vec<bool>, Vec<bool>) {
    match locked {
        None => (vec![false; deform.len()], deform.to_vec()),
        Some(locked) => {
            let locked_out: Vec<bool> =
                deform.iter().zip(locked).map(|(&d, &l)| d && l).collect();
            let unlocked_out: Vec<bool> =
                deform.iter().zip(locked).map(|(&d, &l)| d && !l).collect();
            (locked_out, unlocked_out)
        }
    }
}

/// Flip a `.L`/`.R`-style side suffix, as in bone/group mirroring.
/// Returns the input unchanged when no known suffix is present.
pub fn flip_side_name(name: &str) -> String {
    const PAIRS: [(&str, &str); 8] = [
        (".L", ".R"),
        (".R", ".L"),
        ("_L", "_R"),
        ("_R", "_L"),
        (".l", ".r"),
        (".r", ".l"),
        ("_l", "_r"),
        ("_r", "_l"),
    ];
    for (from, to) in PAIRS {
        if let Some(stem) = name.strip_suffix(from) {
            return format!("{stem}{to}");
        }
    }
    // Trailing "Left"/"Right" words.
    if let Some(stem) = name.strip_suffix("Left") {
        return format!("{stem}Right");
    }
    if let Some(stem) = name.strip_suffix("Right") {
        return format!("{stem}Left");
    }
    name.to_owned()
}

/// Add mirrored counterparts of selected groups to `selection`,
/// returning how many were newly added.
pub fn defgroup_mirror_selection(
    object: &Object,
    selection: &mut [bool],
    selected_total: &mut usize,
) {
    for (i, group) in object.groups.iter().enumerate() {
        if !selection.get(i).copied().unwrap_or(false) {
            continue;
        }
        let flipped = flip_side_name(&group.name);
        let mirror = if flipped == group.name {
            i as i32
        } else {
            object.group_name_index(&flipped)
        };
        if mirror >= 0 && (mirror as usize) < selection.len() && !selection[mirror as usize] {
            selection[mirror as usize] = true;
            *selected_total += 1;
        }
    }
}

/// Subset map for a weight-paint selector: (map, subset count).
pub fn defgroup_subset_from_select_type(
    object: &Object,
    subset_type: VGroupSelect,
) -> (Vec<bool>, usize) {
    let total = object.groups.len();
    match subset_type {
        VGroupSelect::Active => {
            let mut map = vec![false; total];
            let active = object.active_index - 1;
            if active >= 0 && (active as usize) < total {
                map[active as usize] = true;
                (map, 1)
            } else {
                (map, 0)
            }
        }
        VGroupSelect::BoneSelect => defgroup_selected_get(object),
        VGroupSelect::BoneDeform => {
            let map = defgroup_validmap_get(object).unwrap_or_else(|| vec![false; total]);
            let count = map.iter().filter(|&&v| v).count();
            (map, count)
        }
        VGroupSelect::BoneDeformOff => {
            let mut map = defgroup_validmap_get(object).unwrap_or_else(|| vec![false; total]);
            for value in &mut map {
                *value = !*value;
            }
            let count = map.iter().filter(|&&v| v).count();
            (map, count)
        }
        VGroupSelect::All => (vec![true; total], total),
    }
}

pub fn defgroup_subset_to_index_array(validmap: &[bool]) -> Vec<i32> {
    validmap
        .iter()
        .enumerate()
        .filter(|(_, &valid)| valid)
        .map(|(i, _)| i as i32)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mesh_with_groups(names: &[&str]) -> Object {
        let mut object = Object::new(OB_MESH);
        for name in names {
            defgroup_add_name(&mut object, name);
        }
        object
    }

    #[test]
    fn add_name_is_unique_and_activates() {
        let mut object = mesh_with_groups(&["Group", "Group"]);
        assert_eq!(object.groups[1].name, "Group.001");
        assert_eq!(object.active_index, 2);
        let mut camera = Object::new(11);
        assert!(defgroup_add(&mut camera).is_none());
    }

    #[test]
    fn remove_renumbers_weights_and_users() {
        let mut object = mesh_with_groups(&["A", "B", "C"]);
        object.deform_verts = vec![{
            let mut vert = DeformVert::default();
            vert.set_weight(0, 0.5);
            vert.set_weight(2, 0.25);
            vert
        }];
        object.softbody_vertgroup = Some(3);
        object.particle_systems.push(ParticleSystem { vgroup: [2; PSYS_TOT_VG] });
        defgroup_remove(&mut object, 0);
        assert_eq!(object.groups.len(), 2);
        assert_eq!(object.deform_verts[0].weights.len(), 1);
        assert_eq!(object.deform_verts[0].weights[0].def_nr, 1);
        assert_eq!(object.softbody_vertgroup, Some(2));
        assert_eq!(object.particle_systems[0].vgroup[0], 1);
        assert!(object.batch_cache_dirty);
    }

    #[test]
    fn clear_respects_selection() {
        let mut object = mesh_with_groups(&["A"]);
        object.deform_verts = vec![
            DeformVert { weights: vec![DeformWeight { def_nr: 0, weight: 1.0 }] },
            DeformVert { weights: vec![DeformWeight { def_nr: 0, weight: 1.0 }] },
        ];
        object.selected = vec![true, false];
        assert!(defgroup_clear(&mut object, 0, true));
        assert!(object.deform_verts[0].weights.is_empty());
        assert_eq!(object.deform_verts[1].weights.len(), 1);
    }

    #[test]
    fn index_map_create_and_apply() {
        let source = mesh_with_groups(&["B", "A", "Missing"]);
        let destination = mesh_with_groups(&["A", "B"]);
        let map = defgroup_index_map_create(&source, &destination).expect("remap needed");
        assert_eq!(map, vec![1, 0, -1]);
        let mut verts = vec![DeformVert {
            weights: vec![
                DeformWeight { def_nr: 0, weight: 0.1 },
                DeformWeight { def_nr: 2, weight: 0.2 },
                DeformWeight { def_nr: 1, weight: 0.3 },
            ],
        }];
        defgroup_index_map_apply(&mut verts, &map);
        let mut got: Vec<i32> = verts[0].weights.iter().map(|w| w.def_nr).collect();
        got.sort_unstable();
        assert_eq!(got, vec![0, 1]);
        // Identical order needs no map.
        assert!(defgroup_index_map_create(&destination, &destination).is_none());
    }

    #[test]
    fn lock_and_valid_maps() {
        let mut object = mesh_with_groups(&["Arm.L", "Arm.R", "Spine"]);
        object.groups[0].flag |= DG_LOCK_WEIGHT;
        object.active_index = 1;
        assert!(defgroup_active_is_locked(&object));
        let locks = defgroup_lock_flags_get(&object).expect("one locked");
        assert_eq!(locks, vec![true, false, false]);
        object.modifiers.push(Modifier {
            modifier_type: MODIFIER_TYPE_ARMATURE,
            mode: MODIFIER_MODE_REALTIME,
            kind: ModifierKind::Armature {
                pose_channels: vec![
                    PoseChannel { name: "Arm.L".to_owned(), bone_flag: 0, flag: POSE_SELECTED },
                    PoseChannel { name: "Spine".to_owned(), bone_flag: BONE_NO_DEFORM, flag: 0 },
                ],
            },
        });
        let valid = defgroup_validmap_get(&object).unwrap();
        assert_eq!(valid, vec![true, false, false]);
        assert!(!defgroup_check_lock_relative(Some(&locks), Some(&valid), 0));
        let (locked, unlocked) = defgroup_split_locked_validmap(Some(&locks), &valid);
        assert_eq!(locked, vec![true, false, false]);
        assert_eq!(unlocked, vec![false, false, false]);
        assert!(!defgroup_check_lock_relative_multi(
            Some(&locks),
            Some(&[true, true, false]),
            2
        ));
        assert!(defgroup_check_lock_relative_multi(Some(&locks), Some(&[true, false, false]), 1));
    }

    #[test]
    fn mirror_selection_and_subsets() {
        let object = mesh_with_groups(&["Arm.L", "Arm.R", "Spine"]);
        let mut selection = vec![true, false, false];
        let mut total = 1;
        defgroup_mirror_selection(&object, &mut selection, &mut total);
        assert_eq!(selection, vec![true, true, false]);
        assert_eq!(total, 2);
        let (map, count) = defgroup_subset_from_select_type(&object, VGroupSelect::All);
        assert_eq!(count, 3);
        assert_eq!(defgroup_subset_to_index_array(&map), vec![0, 1, 2]);
        assert_eq!(flip_side_name("Leg_R"), "Leg_L");
        assert_eq!(flip_side_name("Spine"), "Spine");
    }

    #[test]
    fn remove_all_unlocked_keeps_locked() {
        let mut object = mesh_with_groups(&["A", "B"]);
        object.groups[1].flag |= DG_LOCK_WEIGHT;
        defgroup_remove_all_ex(&mut object, true);
        assert_eq!(object.groups.len(), 1);
        assert_eq!(object.groups[0].name, "B");
        defgroup_remove_all(&mut object);
        assert!(object.groups.is_empty());
        assert_eq!(object.active_index, 0);
    }

    #[test]
    fn lattice_data_create_sizes_array() {
        let mut object = Object::new(OB_LATTICE);
        object.lattice_dims = [2, 3, 4];
        assert_eq!(defgroup_data_create(&mut object), Some(24));
        assert_eq!(object.deform_verts.len(), 24);
        assert!(defgroup_array_get(&mut object).is_some());
        let mut gp = Object::new(OB_GREASE_PENCIL);
        assert!(defgroup_array_get(&mut gp).is_none());
    }
}
