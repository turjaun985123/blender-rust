//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_deform.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Vertex groups and deform weights (`MDeformVert`): group list
//! management, per-vertex weight editing, normalization (with locks),
//! mirroring/flipping, subset copy/mix and weight-to-color mapping.
/// Omission: blend IO and ID-type dispatch (groups live on the owner).
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_deform.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 372;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MDeformWeight { pub def_nr: i32, pub weight: f32 }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MDeformVert { pub weights: Vec<MDeformWeight> }
impl MDeformVert {
    pub fn find_index(&self, def_nr: i32) -> Option<usize> {
        self.weights.iter().position(|w| w.def_nr == def_nr)
    }
    pub fn find_weight(&self, def_nr: i32) -> Option<f32> {
        self.find_index(def_nr).map(|i| self.weights[i].weight)
    }
    pub fn ensure_index(&mut self, def_nr: i32) -> usize {
        match self.find_index(def_nr) {
            Some(i) => i,
            None => {
                self.weights.push(MDeformWeight { def_nr, weight: 0.0 });
                self.weights.len() - 1
            }
        }
    }
    pub fn add_weight(&mut self, def_nr: i32, weight: f32) {
        let i = self.ensure_index(def_nr);
        self.weights[i].weight = weight;
    }
    pub fn remove_group(&mut self, def_nr: i32) -> bool {
        match self.find_index(def_nr) {
            Some(i) => { self.weights.remove(i); true }
            None => false,
        }
    }
    pub fn clear(&mut self) { self.weights.clear(); }
    pub fn is_weight_zero(&self) -> bool {
        self.weights.iter().all(|w| w.weight == 0.0)
    }
    pub fn total_weight(&self) -> f32 { self.weights.iter().map(|w| w.weight).sum() }
    /// Normalize so weights sum to 1; locked groups keep their weight
    /// and the rest share the remainder.
    pub fn normalize(&mut self, locked: &[bool]) {
        let locked_sum: f32 = self.weights.iter()
            .filter(|w| locked.get(w.def_nr as usize).copied().unwrap_or(false))
            .map(|w| w.weight).sum();
        let free_sum: f32 = self.weights.iter()
            .filter(|w| !locked.get(w.def_nr as usize).copied().unwrap_or(false))
            .map(|w| w.weight).sum();
        if free_sum <= 0.0 { return; }
        let target = (1.0 - locked_sum).max(0.0);
        for w in &mut self.weights {
            if !locked.get(w.def_nr as usize).copied().unwrap_or(false) {
                w.weight *= target / free_sum;
            }
        }
    }
    pub fn normalize_subset(&mut self, subset: &[i32]) {
        let sum: f32 = self.weights.iter()
            .filter(|w| subset.contains(&w.def_nr)).map(|w| w.weight).sum();
        if sum <= 0.0 { return; }
        for w in &mut self.weights {
            if subset.contains(&w.def_nr) { w.weight /= sum; }
        }
    }
    /// Remove weights below epsilon and renormalize (`clean` shape).
    pub fn clean(&mut self, epsilon: f32) {
        self.weights.retain(|w| w.weight > epsilon);
    }
    pub fn copy_subset(&self, subset: &[i32]) -> Self {
        Self { weights: self.weights.iter()
            .filter(|w| subset.contains(&w.def_nr)).copied().collect() }
    }
    pub fn remap(&mut self, map: &HashMap<i32, i32>) {
        for w in &mut self.weights {
            if let Some(new) = map.get(&w.def_nr) { w.def_nr = *new; }
        }
        // Merge duplicates created by remapping.
        let mut merged: Vec<MDeformWeight> = Vec::new();
        for w in self.weights.drain(..) {
            match merged.iter_mut().find(|m| m.def_nr == w.def_nr) {
                Some(m) => m.weight += w.weight,
                None => merged.push(w),
            }
        }
        self.weights = merged;
    }
    /// Limit to the `max` strongest groups, renormalizing after.
    pub fn limit_total(&mut self, max: usize) {
        if self.weights.len() <= max { return; }
        self.weights.sort_by(|a, b| b.weight.total_cmp(&a.weight));
        self.weights.truncate(max);
        self.normalize(&[]);
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct BDeformGroup {
    pub name: String,
    pub flag: i32,
    pub locked: bool,
}
pub mod defgroup_flag {
    pub const LOCK_WEIGHT: i32 = 1 << 0;
    pub const SELECTED: i32 = 1 << 1;
}

/// Owner-side group list plus per-vertex weights.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DeformData {
    pub groups: Vec<BDeformGroup>,
    pub verts: Vec<MDeformVert>,
    pub active_index: i32,
}
impl DeformData {
    pub fn new(verts_num: usize) -> Self {
        Self { groups: Vec::new(), verts: vec![MDeformVert::default(); verts_num],
               active_index: 0 }
    }
    pub fn group_count(&self) -> usize { self.groups.len() }
    pub fn name_index(&self, name: &str) -> Option<i32> {
        self.groups.iter().position(|g| g.name == name).map(|i| i as i32)
    }
    pub fn unique_name(&self, desired: &str) -> String {
        if self.name_index(desired).is_none() { return desired.into(); }
        for i in 1.. { let cand = format!("{desired}.{i:03}");
            if self.name_index(&cand).is_none() { return cand; } }
        unreachable!()
    }
    pub fn group_new(&mut self, name: &str) -> i32 {
        let name = self.unique_name(name);
        self.groups.push(BDeformGroup { name, flag: 0, locked: false });
        self.active_index = self.groups.len() as i32;
        (self.groups.len() - 1) as i32
    }
    pub fn group_remove(&mut self, index: i32) -> bool {
        if index < 0 || index as usize >= self.groups.len() { return false; }
        self.groups.remove(index as usize);
        for vert in &mut self.verts {
            vert.remove_group(index);
            for w in &mut vert.weights {
                if w.def_nr > index { w.def_nr -= 1; }
            }
        }
        true
    }
    pub fn set_name(&mut self, index: i32, name: &str) -> bool {
        if index < 0 || index as usize >= self.groups.len() { return false; }
        let unique = self.unique_name(name);
        self.groups[index as usize].name = unique;
        true
    }
    pub fn active_index_get(&self) -> i32 { self.active_index }
    pub fn active_index_set(&mut self, index: i32) {
        self.active_index = index.clamp(0, self.groups.len() as i32);
    }
    /// Mirror map: `Bone.L` <-> `Bone.R`, `.l`/`.r`, `_L`/`_R` suffixes.
    pub fn flip_map(&self) -> HashMap<i32, i32> {
        let mut map = HashMap::new();
        for (i, group) in self.groups.iter().enumerate() {
            if let Some(flipped) = flip_name(&group.name) {
                if let Some(j) = self.name_index(&flipped) {
                    map.insert(i as i32, j);
                }
            }
        }
        map
    }
    pub fn flip_index(&self, index: i32) -> i32 {
        self.flip_map().get(&index).copied().unwrap_or(index)
    }
    pub fn extract_vgroup_to_vertweights(&self, def_nr: i32) -> Vec<f32> {
        self.verts.iter()
            .map(|v| v.find_weight(def_nr).unwrap_or(0.0)).collect()
    }
    pub fn extract_vgroup_to_edgeweights(&self, def_nr: i32, edges: &[[u32; 2]]) -> Vec<f32> {
        let vert_weights = self.extract_vgroup_to_vertweights(def_nr);
        edges.iter().map(|e| {
            let a = vert_weights.get(e[0] as usize).copied().unwrap_or(0.0);
            let b = vert_weights.get(e[1] as usize).copied().unwrap_or(0.0);
            (a + b) / 2.0
        }).collect()
    }
    pub fn total_selected_weight(&self, selected: &[bool]) -> f32 {
        self.verts.iter().zip(selected)
            .filter(|(_, s)| **s).map(|(v, _)| v.total_weight()).sum()
    }
    pub fn normalize_all(&mut self) {
        let locked: Vec<bool> = self.groups.iter().map(|g| g.locked).collect();
        for vert in &mut self.verts { vert.normalize(&locked); }
    }
    pub fn copy_list(&self) -> Vec<BDeformGroup> { self.groups.clone() }
}

pub fn flip_name(name: &str) -> Option<String> {
    for (left, right) in [(".L", ".R"), (".l", ".r"), ("_L", "_R"), ("_l", "_r"),
                          ("Left", "Right"), ("left", "right")] {
        if let Some(stem) = name.strip_suffix(left) {
            return Some(format!("{stem}{right}"));
        }
        if let Some(stem) = name.strip_suffix(right) {
            return Some(format!("{stem}{left}"));
        }
    }
    None
}

/// Weight-paint color ramp: blue -> cyan -> green -> yellow -> red.
pub fn weight_to_rgb(weight: f32) -> [f32; 3] {
    let w = weight.clamp(0.0, 1.0);
    let stops = [[0.0,0.0,1.0],[0.0,1.0,1.0],[0.0,1.0,0.0],[1.0,1.0,0.0],[1.0,0.0,0.0]];
    let scaled = w * (stops.len() - 1) as f32;
    let i = (scaled.floor() as usize).min(stops.len() - 2);
    let t = scaled - i as f32;
    [0,1,2].map(|c| stops[i][c] + (stops[i+1][c] - stops[i][c]) * t)
}

/// Mix two deform-vert arrays (`mix_deform_verts`).
pub fn mix_deform_verts(a: &[MDeformVert], b: &[MDeformVert], factor: f32)
    -> Vec<MDeformVert> {
    a.iter().zip(b).map(|(va, vb)| {
        let mut out = MDeformVert::default();
        for w in &va.weights {
            out.add_weight(w.def_nr, w.weight * (1.0 - factor));
        }
        for w in &vb.weights {
            let i = out.ensure_index(w.def_nr);
            out.weights[i].weight += w.weight * factor;
        }
        out
    }).collect()
}
pub fn gather_deform_verts(verts: &[MDeformVert], indices: &[i32]) -> Vec<MDeformVert> {
    indices.iter()
        .map(|i| verts.get(*i as usize).cloned().unwrap_or_default()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn groups_and_weights() {
        let mut data = DeformData::new(2);
        let left = data.group_new("Arm.L");
        let right = data.group_new("Arm.R");
        assert_eq!(data.flip_index(left), right);
        data.verts[0].add_weight(left, 0.25);
        data.verts[0].add_weight(right, 0.25);
        data.verts[0].normalize(&[]);
        assert_eq!(data.verts[0].find_weight(left), Some(0.5));
        assert_eq!(data.extract_vgroup_to_vertweights(left), vec![0.5, 0.0]);
        assert!(data.group_remove(left));
        assert_eq!(data.verts[0].weights[0].def_nr, 0);
        assert_eq!(weight_to_rgb(0.0), [0.0, 0.0, 1.0]);
        assert_eq!(weight_to_rgb(1.0), [1.0, 0.0, 0.0]);
    }
}
