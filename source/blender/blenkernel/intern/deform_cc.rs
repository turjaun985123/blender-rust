//! Vertex groups and per-vertex deform weights: group list
//! management, weight lookup/editing, normalisation with locked and
//! soft-locked groups, mirroring/flipping, extraction to
//! edge/loop/face weights, data-transfer mapping for groups, the
//! weight colour ramp, and gather/mix helpers.
//!
//! Self-contained owned types replace DNA structs and ListBase.
//! Omissions (named): .blend file read/write (BlendWriter/Reader),
//! the VArray virtual-array wrapper (replaced by plain slices /
//! `VertexWeights` accessor with the same get/set semantics), and
//! Object/ID dispatch (replaced by `IdKind` + `DefGroupOwner`).

use std::collections::HashMap;

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/deform.cc";
pub const ORIGINAL_LINES: u32 = 1852;
pub const STATUS: &str = "written-partial";

pub const MAX_VGROUP_NAME: usize = 64;
/// `bDeformGroup.flag` bits.
pub const DG_LOCK_WEIGHT: i32 = 1 << 0;
pub const DG_VERTEX_WEIGHT: i32 = 1 << 1;

#[derive(Clone, Debug, PartialEq)]
pub struct MDeformWeight {
    pub def_nr: i32,
    pub weight: f32,
}
impl MDeformWeight {
    pub fn new(def_nr: i32, weight: f32) -> Self {
        Self { def_nr, weight }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MDeformVert {
    pub dw: Vec<MDeformWeight>,
}
impl MDeformVert {
    pub fn totweight(&self) -> usize {
        self.dw.len()
    }
    pub fn is_empty(&self) -> bool {
        self.dw.is_empty()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct BDeformGroup {
    pub name: String,
    pub flag: i32,
}
impl BDeformGroup {
    pub fn new(name: &str) -> Self {
        Self { name: truncate_name(name), flag: 0 }
    }
    pub fn is_locked(&self) -> bool {
        self.flag & DG_LOCK_WEIGHT != 0
    }
}

fn truncate_name(name: &str) -> String {
    name.chars().take(MAX_VGROUP_NAME - 1).collect()
}

// ---- group list -------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IdKind {
    Mesh,
    Lattice,
    Curve,
    GreasePencil,
    PointCloud,
    Other,
}

pub fn bke_id_supports_vertex_groups(kind: Option<IdKind>) -> bool {
    matches!(
        kind,
        Some(IdKind::Mesh | IdKind::Lattice | IdKind::Curve | IdKind::GreasePencil | IdKind::PointCloud)
    )
}

/// Owner stand-in for Object + its data ID.
#[derive(Clone, Debug, Default)]
pub struct DefGroupOwner {
    pub kind: IdKind,
    pub groups: Vec<BDeformGroup>,
    pub active_index: i32, // 1-based like Object.actdef, 0 = none
}
impl Default for IdKind {
    fn default() -> Self {
        IdKind::Mesh
    }
}

impl DefGroupOwner {
    pub fn supports_vertex_groups(&self) -> bool {
        bke_id_supports_vertex_groups(Some(self.kind))
    }
    pub fn count(&self) -> usize {
        self.groups.len()
    }
    pub fn find_name(&self, name: &str) -> Option<&BDeformGroup> {
        self.groups.iter().find(|g| g.name == name)
    }
    pub fn name_index(&self, name: &str) -> i32 {
        defgroup_name_index(&self.groups, name)
    }
    pub fn active_index_get(&self) -> i32 {
        self.active_index
    }
    pub fn active_index_set(&mut self, new_index: i32) {
        self.active_index = new_index.clamp(0, self.groups.len() as i32);
    }
    /// Add a group, making its name unique, and activate it.
    pub fn defgroup_new(&mut self, name: &str) -> usize {
        let mut group = BDeformGroup::new(name);
        make_unique_name(&self.groups, &mut group.name, None);
        self.groups.push(group);
        self.active_index = self.groups.len() as i32;
        self.groups.len() - 1
    }
    pub fn set_name(&mut self, index: usize, new_name: &str) {
        if index >= self.groups.len() {
            return;
        }
        let mut name = truncate_name(new_name);
        make_unique_name(&self.groups, &mut name, Some(index));
        self.groups[index].name = name;
    }
    pub fn unique_name(&mut self, index: usize) {
        if index < self.groups.len() {
            let mut name = self.groups[index].name.clone();
            make_unique_name(&self.groups, &mut name, Some(index));
            self.groups[index].name = name;
        }
    }
}

pub fn defgroup_copy_list(src: &[BDeformGroup]) -> Vec<BDeformGroup> {
    src.to_vec()
}
pub fn defgroup_duplicate(group: &BDeformGroup) -> BDeformGroup {
    group.clone()
}
pub fn defgroup_name_index(groups: &[BDeformGroup], name: &str) -> i32 {
    groups.iter().position(|g| g.name == name).map_or(-1, |i| i as i32)
}
pub fn defgroup_listbase_name_find(groups: &[BDeformGroup], name: &str) -> bool {
    groups.iter().any(|g| g.name == name)
}

/// Blender-style uniquification: `Name`, `Name.001`, `Name.002`, ...
fn make_unique_name(groups: &[BDeformGroup], name: &mut String, skip: Option<usize>) {
    let taken = |candidate: &str| {
        groups.iter().enumerate().any(|(i, g)| Some(i) != skip && g.name == candidate)
    };
    if !taken(name) {
        return;
    }
    // Strip an existing numeric suffix to find the base.
    let base = match name.rsplit_once('.') {
        Some((b, suffix)) if suffix.len() == 3 && suffix.chars().all(|c| c.is_ascii_digit()) => {
            b.to_string()
        }
        _ => name.clone(),
    };
    for n in 1..1000 {
        let candidate = format!("{base}.{n:03}");
        let candidate = truncate_name(&candidate);
        if !taken(&candidate) {
            *name = candidate;
            return;
        }
    }
}

// ---- flip / mirror maps -----------------------------------------------------

/// Left/right suffix pairs recognised for mirroring.
const FLIP_SUFFIXES: &[(&str, &str)] = &[
    (".L", ".R"),
    (".l", ".r"),
    ("_L", "_R"),
    ("_l", "_r"),
    ("Left", "Right"),
    ("left", "right"),
];

pub fn flipped_name(name: &str) -> Option<String> {
    for (a, b) in FLIP_SUFFIXES {
        if let Some(base) = name.strip_suffix(a) {
            return Some(format!("{base}{b}"));
        }
        if let Some(base) = name.strip_suffix(b) {
            return Some(format!("{base}{a}"));
        }
    }
    None
}

/// Map each group to its mirrored counterpart index, or -1.
/// With `use_default`, groups without a counterpart map to themselves.
pub fn defgroup_flip_map(groups: &[BDeformGroup], use_default: bool) -> Vec<i32> {
    groups
        .iter()
        .enumerate()
        .map(|(i, g)| match flipped_name(&g.name).and_then(|n| {
            groups.iter().position(|o| o.name == n)
        }) {
            Some(j) => j as i32,
            None if use_default => i as i32,
            None => -1,
        })
        .collect()
}

/// Like `defgroup_flip_map`, but locked groups are excluded (-1)
/// unless `use_default` keeps them mapped to themselves.
pub fn defgroup_flip_map_unlocked(groups: &[BDeformGroup], use_default: bool) -> Vec<i32> {
    let mut map = defgroup_flip_map(groups, use_default);
    for (i, g) in groups.iter().enumerate() {
        if g.is_locked() {
            map[i] = if use_default { i as i32 } else { -1 };
        }
    }
    map
}

pub fn defgroup_flip_index(groups: &[BDeformGroup], index: i32, use_default: bool) -> i32 {
    if index < 0 || index as usize >= groups.len() {
        return -1;
    }
    defgroup_flip_map(groups, use_default)[index as usize]
}

// ---- per-vertex weight editing ----------------------------------------------

pub fn defvert_find_weight(dvert: &MDeformVert, defgroup: i32) -> f32 {
    dvert.dw.iter().find(|w| w.def_nr == defgroup).map_or(0.0, |w| w.weight)
}

pub fn defvert_array_find_weight_safe(
    dverts: &[MDeformVert],
    index: usize,
    defgroup: i32,
) -> f32 {
    dverts.get(index).map_or(0.0, |d| defvert_find_weight(d, defgroup))
}

pub fn defvert_find_index(dvert: &MDeformVert, defgroup: i32) -> Option<usize> {
    dvert.dw.iter().position(|w| w.def_nr == defgroup)
}

pub fn defvert_ensure_index(dvert: &mut MDeformVert, defgroup: i32) -> usize {
    match defvert_find_index(dvert, defgroup) {
        Some(i) => i,
        None => {
            dvert.dw.push(MDeformWeight::new(defgroup, 0.0));
            dvert.dw.len() - 1
        }
    }
}

/// Add (or overwrite) a weight without checking for duplicates first
/// beyond the ensure step, mirroring the original's fast path.
pub fn defvert_add_index_notest(dvert: &mut MDeformVert, defgroup: i32, weight: f32) {
    let i = defvert_ensure_index(dvert, defgroup);
    dvert.dw[i].weight = weight;
}

pub fn defvert_remove_group(dvert: &mut MDeformVert, index: usize) {
    if index < dvert.dw.len() {
        dvert.dw.remove(index);
    }
}

pub fn defvert_clear(dvert: &mut MDeformVert) {
    dvert.dw.clear();
}

pub fn defvert_copy(dst: &mut MDeformVert, src: &MDeformVert) {
    dst.dw.clone_from(&src.dw);
}

/// Copy only weights whose group is flagged in `subset`.
pub fn defvert_copy_subset(dst: &mut MDeformVert, src: &MDeformVert, subset: &[bool]) {
    dst.dw = src
        .dw
        .iter()
        .filter(|w| subset.get(w.def_nr as usize).copied().unwrap_or(false))
        .cloned()
        .collect();
}

/// Copy with group indices remapped through `flip_map` (entries
/// outside the map or mapped to -1 keep their original index).
pub fn defvert_mirror_subset(dst: &mut MDeformVert, src: &MDeformVert, flip_map: &[i32]) {
    dst.dw = src
        .dw
        .iter()
        .map(|w| {
            let mapped = flip_map.get(w.def_nr as usize).copied().unwrap_or(-1);
            MDeformWeight::new(if mapped >= 0 { mapped } else { w.def_nr }, w.weight)
        })
        .collect();
}

/// Copy the weight of one group from `src` into `dst`.
pub fn defvert_copy_index(dst: &mut MDeformVert, src: &MDeformVert, defgroup: i32) {
    let weight = defvert_find_weight(src, defgroup);
    let i = defvert_ensure_index(dst, defgroup);
    dst.dw[i].weight = weight;
}

/// Make `dst` hold the same groups as `src` (weights of surviving
/// groups preserved, new groups zero unless `use_ensure` copies).
pub fn defvert_sync(dst: &mut MDeformVert, src: &MDeformVert, use_ensure: bool) {
    let old: HashMap<i32, f32> = dst.dw.iter().map(|w| (w.def_nr, w.weight)).collect();
    dst.dw = src
        .dw
        .iter()
        .map(|w| {
            let weight = if use_ensure {
                w.weight
            } else {
                old.get(&w.def_nr).copied().unwrap_or(0.0)
            };
            MDeformWeight::new(w.def_nr, weight)
        })
        .collect();
}

pub fn defvert_sync_mapped(dst: &mut MDeformVert, src: &MDeformVert, map: &[i32]) {
    let old: HashMap<i32, f32> = dst.dw.iter().map(|w| (w.def_nr, w.weight)).collect();
    dst.dw = src
        .dw
        .iter()
        .filter_map(|w| {
            let mapped = map.get(w.def_nr as usize).copied().unwrap_or(-1);
            if mapped < 0 {
                None
            } else {
                Some(MDeformWeight::new(
                    mapped,
                    old.get(&mapped).copied().unwrap_or(0.0),
                ))
            }
        })
        .collect();
}

/// Remap group indices; weights mapping to -1 (or out of range) drop.
pub fn defvert_remap(dvert: &mut MDeformVert, map: &[i32]) {
    dvert.dw.retain_mut(|w| match map.get(w.def_nr as usize) {
        Some(&mapped) if mapped >= 0 => {
            w.def_nr = mapped;
            true
        }
        _ => false,
    });
    // Merge duplicates created by the remap, keeping the max weight.
    let mut merged: Vec<MDeformWeight> = Vec::new();
    for w in dvert.dw.drain(..) {
        match merged.iter_mut().find(|m| m.def_nr == w.def_nr) {
            Some(m) => m.weight = m.weight.max(w.weight),
            None => merged.push(w),
        }
    }
    dvert.dw = merged;
}

pub fn defvert_flip(dvert: &mut MDeformVert, flip_map: &[i32]) {
    for w in &mut dvert.dw {
        if let Some(&mapped) = flip_map.get(w.def_nr as usize) {
            if mapped >= 0 {
                w.def_nr = mapped;
            }
        }
    }
}

/// Flip and average each pair so mirrored weights stay proportional.
pub fn defvert_flip_merged(dvert: &mut MDeformVert, flip_map: &[i32]) {
    let original = dvert.dw.clone();
    for w in &original {
        if let Some(&mapped) = flip_map.get(w.def_nr as usize) {
            if mapped >= 0 {
                let i = defvert_ensure_index(dvert, mapped);
                let j = defvert_ensure_index(dvert, w.def_nr);
                let avg = 0.5 * (dvert.dw[i].weight + dvert.dw[j].weight);
                dvert.dw[i].weight = avg;
                dvert.dw[j].weight = avg;
            }
        }
    }
}

/// Number of groups present on both vertices.
pub fn defvert_find_shared(a: &MDeformVert, b: &MDeformVert) -> usize {
    a.dw.iter().filter(|w| defvert_find_index(b, w.def_nr).is_some()).count()
}

pub fn defvert_is_weight_zero(dvert: &MDeformVert, defgroup_tot: usize) -> bool {
    let _ = defgroup_tot;
    dvert.dw.iter().all(|w| w.weight == 0.0)
}

/// Sum of weights of selected groups.
pub fn defvert_total_selected_weight(dvert: &MDeformVert, selected: &[bool]) -> f32 {
    dvert
        .dw
        .iter()
        .filter(|w| selected.get(w.def_nr as usize).copied().unwrap_or(false))
        .map(|w| w.weight)
        .sum()
}

/// Collective weight for multipaint: selected groups combined as
/// `1 - prod(1 - w)`.
pub fn defvert_multipaint_collective_weight(dvert: &MDeformVert, selected: &[bool]) -> f32 {
    let mut rest = 1.0f32;
    for w in &dvert.dw {
        if selected.get(w.def_nr as usize).copied().unwrap_or(false) {
            rest *= 1.0 - w.weight.clamp(0.0, 1.0);
        }
    }
    1.0 - rest
}

/// Weight a group should take so locked groups keep theirs and the
/// total stays 1, given the other unlocked total.
pub fn defvert_calc_lock_relative_weight(
    weight: f32,
    locked_weight: f32,
    unlocked_weight: f32,
) -> f32 {
    let available = (1.0 - locked_weight).max(0.0);
    if unlocked_weight <= 0.0 {
        return available.min(weight);
    }
    (weight / unlocked_weight * available).clamp(0.0, 1.0)
}

pub fn defvert_lock_relative_weight(
    dvert: &MDeformVert,
    defgroup: i32,
    locked: &[bool],
) -> f32 {
    let mut locked_total = 0.0;
    let mut unlocked_total = 0.0;
    for w in &dvert.dw {
        if locked.get(w.def_nr as usize).copied().unwrap_or(false) {
            locked_total += w.weight;
        } else {
            unlocked_total += w.weight;
        }
    }
    defvert_calc_lock_relative_weight(
        defvert_find_weight(dvert, defgroup),
        locked_total,
        unlocked_total,
    )
}

// ---- normalisation ----------------------------------------------------------

fn flag(flags: &[bool], def_nr: i32, default: bool) -> bool {
    if flags.is_empty() {
        default
    } else {
        flags.get(def_nr as usize).copied().unwrap_or(default)
    }
}

/// Normalise so included weights sum to 1. Empty flag slices mean
/// "all included / none locked / none soft-locked". Hard-locked
/// weights never move; soft-locked weights move only when regular
/// weights cannot absorb the slack. A single included unlocked
/// group is set to 1 even from zero (historical special case).
pub fn defvert_normalize_ex(
    dvert: &mut MDeformVert,
    subset_flags: &[bool],
    lock_flags: &[bool],
    soft_lock_flags: &[bool],
) {
    if dvert.dw.is_empty() {
        return;
    }
    if dvert.dw.len() == 1 {
        let w = &mut dvert.dw[0];
        if !flag(subset_flags, w.def_nr, true) {
            return;
        }
        if !flag(lock_flags, w.def_nr, false) {
            w.weight = 1.0;
        }
        return;
    }
    let (mut locked, mut soft, mut regular) = (0.0f32, 0.0f32, 0.0f32);
    let mut soft_count = 0usize;
    for w in &dvert.dw {
        if !flag(subset_flags, w.def_nr, true) {
            continue;
        }
        if flag(lock_flags, w.def_nr, false) {
            locked += w.weight;
        } else if flag(soft_lock_flags, w.def_nr, false) {
            soft += w.weight;
            soft_count += 1;
        } else {
            regular += w.weight;
        }
    }
    let available = (1.0 - locked).max(0.0);
    if regular <= 0.0 && soft <= 0.0 {
        if soft_count == 0 {
            return;
        }
        let each = available / soft_count as f32;
        for w in &mut dvert.dw {
            if flag(subset_flags, w.def_nr, true)
                && !flag(lock_flags, w.def_nr, false)
                && flag(soft_lock_flags, w.def_nr, false)
            {
                w.weight = each;
            }
        }
        return;
    }
    let (soft_scale, regular_scale) = if soft >= available || regular <= 0.0 {
        (available / soft, 0.0)
    } else {
        (1.0, (available - soft) / regular)
    };
    for w in &mut dvert.dw {
        if !flag(subset_flags, w.def_nr, true) || flag(lock_flags, w.def_nr, false) {
            continue;
        }
        w.weight *= if flag(soft_lock_flags, w.def_nr, false) {
            soft_scale
        } else {
            regular_scale
        };
        w.weight = w.weight.clamp(0.0, 1.0);
    }
}

pub fn defvert_normalize(dvert: &mut MDeformVert) {
    defvert_normalize_ex(dvert, &[], &[], &[]);
}
pub fn defvert_normalize_subset(dvert: &mut MDeformVert, subset_flags: &[bool]) {
    defvert_normalize_ex(dvert, subset_flags, &[], &[]);
}
pub fn defvert_normalize_lock_map(
    dvert: &mut MDeformVert,
    subset_flags: &[bool],
    lock_flags: &[bool],
) {
    defvert_normalize_ex(dvert, subset_flags, lock_flags, &[]);
}

// ---- arrays -----------------------------------------------------------------

pub fn defvert_array_copy(src: &[MDeformVert]) -> Vec<MDeformVert> {
    src.to_vec()
}
pub fn defvert_array_free_elems(dverts: &mut [MDeformVert]) {
    for d in dverts {
        d.dw.clear();
        d.dw.shrink_to_fit();
    }
}

/// Remove one group index from every vertex, shifting higher
/// indices down by one.
pub fn remove_defgroup_index(dverts: &mut [MDeformVert], defgroup_index: i32) {
    for d in dverts {
        d.dw.retain(|w| w.def_nr != defgroup_index);
        for w in &mut d.dw {
            if w.def_nr > defgroup_index {
                w.def_nr -= 1;
            }
        }
    }
}

// ---- extraction -------------------------------------------------------------

pub fn defvert_extract_vgroup_to_vertweights(
    dverts: &[MDeformVert],
    defgroup: i32,
) -> Vec<f32> {
    dverts.iter().map(|d| defvert_find_weight(d, defgroup)).collect()
}

fn average_of(dverts: &[MDeformVert], verts: &[usize], defgroup: i32) -> f32 {
    if verts.is_empty() {
        return 0.0;
    }
    verts
        .iter()
        .map(|&v| dverts.get(v).map_or(0.0, |d| defvert_find_weight(d, defgroup)))
        .sum::<f32>()
        / verts.len() as f32
}

pub fn defvert_extract_vgroup_to_edgeweights(
    dverts: &[MDeformVert],
    edges: &[(usize, usize)],
    defgroup: i32,
) -> Vec<f32> {
    edges.iter().map(|&(a, b)| average_of(dverts, &[a, b], defgroup)).collect()
}

/// Loop weight = weight of the loop's vertex.
pub fn defvert_extract_vgroup_to_loopweights(
    dverts: &[MDeformVert],
    corner_verts: &[usize],
    defgroup: i32,
) -> Vec<f32> {
    corner_verts
        .iter()
        .map(|&v| dverts.get(v).map_or(0.0, |d| defvert_find_weight(d, defgroup)))
        .collect()
}

/// Face weight = average over the face's corner vertices.
pub fn defvert_extract_vgroup_to_faceweights(
    dverts: &[MDeformVert],
    faces: &[Vec<usize>],
    defgroup: i32,
) -> Vec<f32> {
    faces.iter().map(|f| average_of(dverts, f, defgroup)).collect()
}

// ---- colour ramp ------------------------------------------------------------

/// Weight-paint colour: blue -> cyan -> green -> yellow -> red,
/// darkening toward the low end. Out-of-range gives magenta.
pub fn defvert_weight_to_rgb(weight: f32) -> [f32; 3] {
    let blend = weight / 2.0 + 0.5;
    if weight <= 0.25 {
        [0.0, blend * weight * 4.0, blend]
    } else if weight <= 0.5 {
        [0.0, blend, blend * (1.0 - (weight - 0.25) * 4.0)]
    } else if weight <= 0.75 {
        [blend * ((weight - 0.5) * 4.0), blend, 0.0]
    } else if weight <= 1.0 {
        [blend, blend * (1.0 - (weight - 0.75) * 4.0), 0.0]
    } else {
        [1.0, 0.0, 1.0]
    }
}

// ---- accessor / gather / mix ------------------------------------------------

/// Mutable view of one group's weights across vertices (the
/// VArrayImpl_For_VertexWeights counterpart).
pub struct VertexWeights<'a> {
    dverts: &'a mut [MDeformVert],
    defgroup_index: i32,
}
impl<'a> VertexWeights<'a> {
    pub fn new(dverts: &'a mut [MDeformVert], defgroup_index: i32) -> Self {
        Self { dverts, defgroup_index }
    }
    pub fn len(&self) -> usize {
        self.dverts.len()
    }
    pub fn is_empty(&self) -> bool {
        self.dverts.is_empty()
    }
    pub fn get(&self, index: usize) -> f32 {
        self.dverts
            .get(index)
            .map_or(0.0, |d| defvert_find_weight(d, self.defgroup_index))
    }
    pub fn set(&mut self, index: usize, weight: f32) {
        if let Some(d) = self.dverts.get_mut(index) {
            if weight == 0.0 {
                if let Some(i) = defvert_find_index(d, self.defgroup_index) {
                    d.dw.remove(i);
                }
            } else {
                let i = defvert_ensure_index(d, self.defgroup_index);
                d.dw[i].weight = weight;
            }
        }
    }
    pub fn to_vec(&self) -> Vec<f32> {
        (0..self.len()).map(|i| self.get(i)).collect()
    }
}

pub fn varray_for_deform_verts(dverts: &[MDeformVert], defgroup_index: i32) -> Vec<f32> {
    defvert_extract_vgroup_to_vertweights(dverts, defgroup_index)
}

pub fn gather_deform_verts(src: &[MDeformVert], indices: &[usize]) -> Vec<MDeformVert> {
    indices
        .iter()
        .map(|&i| src.get(i).cloned().unwrap_or_default())
        .collect()
}

pub fn gather_deform_verts_masked(
    src: &[MDeformVert],
    indices: &[usize],
    mask: &[bool],
) -> Vec<MDeformVert> {
    indices
        .iter()
        .enumerate()
        .filter(|(n, _)| mask.get(*n).copied().unwrap_or(false))
        .map(|(_, &i)| src.get(i).cloned().unwrap_or_default())
        .collect()
}

/// Weighted blend of source vertices' weights (weights need not sum
/// to 1; the result is the plain weighted sum per group).
pub fn mix_deform_verts(src: &[MDeformVert], weights: &[f32]) -> MDeformVert {
    let mut acc: HashMap<i32, f32> = HashMap::new();
    let mut order: Vec<i32> = Vec::new();
    for (i, d) in src.iter().enumerate() {
        let w = weights.get(i).copied().unwrap_or(0.0);
        if w == 0.0 {
            continue;
        }
        for dw in &d.dw {
            if !acc.contains_key(&dw.def_nr) {
                order.push(dw.def_nr);
            }
            *acc.entry(dw.def_nr).or_insert(0.0) += dw.weight * w;
        }
    }
    MDeformVert {
        dw: order
            .into_iter()
            .filter_map(|nr| {
                let weight = acc[&nr];
                if weight == 0.0 {
                    None
                } else {
                    Some(MDeformWeight::new(nr, weight))
                }
            })
            .collect(),
    }
}

// ---- data-transfer mapping for vertex groups --------------------------------

#[derive(Clone, Debug, PartialEq)]
pub struct VGroupTransferItem {
    pub src_index: i32,
    pub dst_index: i32,
    pub mix_mode: i32,
    pub mix_factor: f32,
}

/// Pair source groups to destination groups by name (or by index
/// when `fromlayers`/`tolayers` select a single layer), optionally
/// creating missing destination groups and deleting destination
/// groups with no source counterpart. Returns the pairings.
#[allow(clippy::too_many_arguments)]
pub fn data_transfer_layersmapping_vgroups(
    mix_mode: i32,
    mix_factor: f32,
    use_create: bool,
    use_delete: bool,
    ob_src: &DefGroupOwner,
    ob_dst: &mut DefGroupOwner,
    fromlayers: i32,
    tolayers: i32,
) -> Vec<VGroupTransferItem> {
    let mut items = Vec::new();
    if fromlayers >= 0 {
        // Single named/indexed layer transfer.
        if (fromlayers as usize) < ob_src.groups.len() {
            let name = ob_src.groups[fromlayers as usize].name.clone();
            let dst = if tolayers >= 0 && (tolayers as usize) < ob_dst.groups.len() {
                tolayers
            } else {
                match ob_dst.name_index(&name) {
                    i if i >= 0 => i,
                    _ if use_create => ob_dst.defgroup_new(&name) as i32,
                    _ => -1,
                }
            };
            if dst >= 0 {
                items.push(VGroupTransferItem {
                    src_index: fromlayers,
                    dst_index: dst,
                    mix_mode,
                    mix_factor,
                });
            }
        }
        return items;
    }
    let src_names: Vec<String> = ob_src.groups.iter().map(|g| g.name.clone()).collect();
    for (src_index, name) in src_names.iter().enumerate() {
        let dst = match ob_dst.name_index(name) {
            i if i >= 0 => i,
            _ if use_create => ob_dst.defgroup_new(name) as i32,
            _ => continue,
        };
        items.push(VGroupTransferItem {
            src_index: src_index as i32,
            dst_index: dst,
            mix_mode,
            mix_factor,
        });
    }
    if use_delete {
        let keep: Vec<bool> = ob_dst
            .groups
            .iter()
            .map(|g| src_names.contains(&g.name))
            .collect();
        let mut idx = 0;
        ob_dst.groups.retain(|_| {
            let k = keep[idx];
            idx += 1;
            k
        });
        ob_dst.active_index_set(ob_dst.active_index.min(ob_dst.groups.len() as i32));
    }
    items
}

/// Interpolate one destination vertex's group weight from weighted
/// source vertices, then mix with its current value.
pub fn vgroups_datatransfer_interp(
    dst: &mut MDeformVert,
    sources: &[MDeformVert],
    weights: &[f32],
    item: &VGroupTransferItem,
) {
    let mut src_value = 0.0f32;
    for (i, s) in sources.iter().enumerate() {
        src_value += defvert_find_weight(s, item.src_index)
            * weights.get(i).copied().unwrap_or(0.0);
    }
    let dst_value = defvert_find_weight(dst, item.dst_index);
    let mixed = match item.mix_mode {
        16 => (dst_value + src_value) * 0.5, // MIX
        17 => dst_value + src_value,         // ADD
        18 => dst_value - src_value,         // SUB
        19 => dst_value * src_value,         // MUL
        1 if dst_value < item.mix_factor => dst_value,
        2 if dst_value > item.mix_factor => dst_value,
        1 | 2 => src_value,
        _ => src_value,
    };
    let value = if matches!(item.mix_mode, 1 | 2) {
        mixed
    } else {
        dst_value + (mixed - dst_value) * item.mix_factor
    };
    let i = defvert_ensure_index(dst, item.dst_index);
    dst.dw[i].weight = value.clamp(0.0, 1.0);
}

#[cfg(test)]
mod tests {
    use super::*;
    fn vert(pairs: &[(i32, f32)]) -> MDeformVert {
        MDeformVert { dw: pairs.iter().map(|&(n, w)| MDeformWeight::new(n, w)).collect() }
    }
    #[test]
    fn normalize_basic_and_locked() {
        let mut v = vert(&[(0, 0.25), (1, 0.25)]);
        defvert_normalize(&mut v);
        assert_eq!(v.dw[0].weight, 0.5);
        let mut v = vert(&[(0, 0.25), (1, 0.25)]);
        defvert_normalize_ex(&mut v, &[], &[true, false], &[]);
        assert_eq!(v.dw[1].weight, 0.75);
    }
    #[test]
    fn unique_names_and_flip() {
        let mut ob = DefGroupOwner::default();
        ob.defgroup_new("Arm.L");
        ob.defgroup_new("Arm.L");
        ob.defgroup_new("Arm.R");
        assert_eq!(ob.groups[1].name, "Arm.L.001");
        assert_eq!(defgroup_flip_map(&ob.groups, false), vec![2, -1, 0]);
    }
    #[test]
    fn mix_and_extract() {
        let src = vec![vert(&[(0, 1.0)]), vert(&[(0, 0.0), (1, 1.0)])];
        let mixed = mix_deform_verts(&src, &[0.5, 0.5]);
        assert_eq!(defvert_find_weight(&mixed, 0), 0.5);
        assert_eq!(defvert_extract_vgroup_to_edgeweights(&src, &[(0, 1)], 1), vec![0.5]);
    }
    #[test]
    fn weight_rgb_endpoints() {
        assert_eq!(defvert_weight_to_rgb(2.0), [1.0, 0.0, 1.0]);
        assert_eq!(defvert_weight_to_rgb(1.0), [1.0, 0.0, 0.0]);
    }
}
