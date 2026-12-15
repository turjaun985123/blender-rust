//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_object_deform.h`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Vertex-group (deform group) management on objects.
//! Omissions: DNA Object/MDeformVert storage; groups and per-vertex
//! weights are plain records, lock/mirror logic is ported.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_object_deform.h";
pub const ORIGINAL_LINES: u32 = 169;
pub const STATUS: &str = "written-partial";


#[derive(Clone, Debug, Default)]
pub struct BDeformGroup { pub name: String, pub flag: i32, pub locked: bool }
#[derive(Clone, Copy, Debug, Default)]
pub struct MDeformWeight { pub def_nr: u32, pub weight: f32 }
#[derive(Clone, Debug, Default)]
pub struct MDeformVert { pub dw: Vec<MDeformWeight> }
impl MDeformVert {
    pub fn weight_for(&self, group: u32) -> f32 {
        self.dw.iter().find(|w| w.def_nr == group).map(|w| w.weight).unwrap_or(0.0)
    }
    pub fn set_weight(&mut self, group: u32, weight: f32) {
        if weight == 0.0 { self.dw.retain(|w| w.def_nr != group); return; }
        match self.dw.iter_mut().find(|w| w.def_nr == group) {
            Some(w) => w.weight = weight,
            None => self.dw.push(MDeformWeight { def_nr: group, weight }),
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VGroupSelect { All, Selected, Unselected, Locked, Unlocked }
#[derive(Default)]
pub struct DefGroupData {
    pub groups: Vec<BDeformGroup>,
    pub verts: Vec<MDeformVert>,
    pub active_index: i32,
}
impl DefGroupData {
    pub fn defgroup_add(&mut self) -> usize { self.defgroup_add_name("Group") }
    pub fn defgroup_add_name(&mut self, name: &str) -> usize {
        // Unique-ify like Blender's ".001" suffixing.
        let mut candidate = name.to_string(); let mut n = 1;
        while self.groups.iter().any(|g| g.name == candidate) {
            candidate = format!("{name}.{n:03}"); n += 1;
        }
        self.groups.push(BDeformGroup { name: candidate, flag: 0, locked: false });
        self.active_index = self.groups.len() as i32 - 1;
        self.groups.len() - 1
    }
    pub fn defgroup_clear(&mut self, group: u32) {
        for v in &mut self.verts { v.set_weight(group, 0.0); }
    }
    pub fn defgroup_clear_all(&mut self) { for v in &mut self.verts { v.dw.clear(); } }
    pub fn defgroup_remove(&mut self, group: usize) {
        if group >= self.groups.len() { return; }
        self.groups.remove(group);
        for v in &mut self.verts {
            v.dw.retain(|w| w.def_nr as usize != group);
            for w in &mut v.dw { if w.def_nr as usize > group { w.def_nr -= 1; } }
        }
        if self.active_index as usize >= self.groups.len() && !self.groups.is_empty() {
            self.active_index = self.groups.len() as i32 - 1;
        }
    }
    pub fn defgroup_remove_all(&mut self) {
        self.groups.clear(); self.defgroup_clear_all(); self.active_index = -1;
    }
    /// old index -> new index (or -1), for remapping after reorder/removal.
    pub fn defgroup_index_map_create(&self, new_order: &[usize]) -> Vec<i32> {
        let mut map = vec![-1i32; self.groups.len()];
        for (new_i, old_i) in new_order.iter().enumerate() {
            if *old_i < map.len() { map[*old_i] = new_i as i32; }
        }
        map
    }
    pub fn defgroup_index_map_apply(&mut self, map: &[i32]) {
        for v in &mut self.verts {
            v.dw.retain(|w| map.get(w.def_nr as usize).copied().unwrap_or(-1) >= 0);
            for w in &mut v.dw { w.def_nr = map[w.def_nr as usize] as u32; }
        }
    }
    pub fn defgroup_subset(&self, subset: VGroupSelect, selected: &[bool]) -> Vec<bool> {
        self.groups.iter().enumerate().map(|(i, g)| match subset {
            VGroupSelect::All => true,
            VGroupSelect::Selected => selected.get(i).copied().unwrap_or(false),
            VGroupSelect::Unselected => !selected.get(i).copied().unwrap_or(false),
            VGroupSelect::Locked => g.locked,
            VGroupSelect::Unlocked => !g.locked,
        }).collect()
    }
    pub fn defgroup_lock_flags_get(&self) -> Vec<bool> { self.groups.iter().map(|g| g.locked).collect() }
    pub fn defgroup_validmap_get(&self) -> Vec<bool> {
        let mut valid = vec![false; self.groups.len()];
        for v in &self.verts { for w in &v.dw {
            if let Some(s) = valid.get_mut(w.def_nr as usize) { *s = true; }
        } }
        valid
    }
    pub fn defgroup_active_is_locked(&self) -> bool {
        self.groups.get(self.active_index.max(0) as usize).map(|g| g.locked).unwrap_or(false)
    }
    /// Split a valid-map into (locked, unlocked) maps.
    pub fn defgroup_split_locked_validmap(&self, valid: &[bool]) -> (Vec<bool>, Vec<bool>) {
        let mut locked = vec![false; valid.len()]; let mut unlocked = vec![false; valid.len()];
        for (i, v) in valid.iter().enumerate() {
            if *v {
                if self.groups.get(i).map(|g| g.locked).unwrap_or(false) { locked[i] = true; }
                else { unlocked[i] = true; }
            }
        }
        (locked, unlocked)
    }
    /// Mirror selection across `.L`/`.R` (and `_L`/`_R`) name suffixes.
    pub fn defgroup_mirror_selection(&self, selected: &mut [bool]) {
        let names: Vec<String> = self.groups.iter().map(|g| g.name.clone()).collect();
        for (i, name) in names.iter().enumerate() {
            if !selected.get(i).copied().unwrap_or(false) { continue; }
            for (a, b) in [(".L", ".R"), (".R", ".L"), ("_L", "_R"), ("_R", "_L")] {
                if let Some(stem) = name.strip_suffix(a) {
                    let mirror = format!("{stem}{b}");
                    if let Some(j) = names.iter().position(|n| *n == mirror) {
                        if let Some(s) = selected.get_mut(j) { *s = true; }
                    }
                }
            }
        }
    }
    pub fn defgroup_remap_update_users(&mut self, map: &[i32]) { self.defgroup_index_map_apply(map); }
}
#[cfg(test)]
mod tests { use super::*; #[test] fn groups() {
    let mut d = DefGroupData::default();
    let a = d.defgroup_add_name("Arm.L"); let b = d.defgroup_add_name("Arm.R");
    d.verts.push(MDeformVert::default());
    d.verts[0].set_weight(a as u32, 0.5);
    let mut sel = vec![true, false]; d.defgroup_mirror_selection(&mut sel);
    assert!(sel[b]);
    d.defgroup_remove(a);
    assert_eq!(d.groups.len(), 1); assert!(d.verts[0].dw.is_empty());
} }
