//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_key.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Shape keys: key blocks, interpolation weights, evaluation, mesh/curve/lattice conversion helpers.
//! Omissions: DNA Key/KeyBlock and object data; blocks hold float3 data, evaluation is relative/absolute blending over block values.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_key.hh";
pub const ORIGINAL_LINES: u32 = 220;
pub const STATUS: &str = "written-partial";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyInterpolationType { Linear, Cardinal, CatmullRom, Bspline }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyType { Relative, Absolute }

#[derive(Clone, Debug, Default, PartialEq)]
pub struct KeyBlock {
    pub name: String,
    pub uid: i32,
    pub curval: f32,
    pub slider_min: f32,
    pub slider_max: f32,
    pub relative_key_index: i32,
    pub data: Vec<[f32; 3]>,
}
impl KeyBlock {
    pub fn new(name: impl Into<String>, totelem: usize) -> Self {
        Self { name: name.into(), slider_max: 1.0, data: vec![[0.0; 3]; totelem],
            ..Self::default() }
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Key {
    pub name: String,
    pub key_type: KeyType,
    pub totelem: usize,
    pub blocks: Vec<KeyBlock>,
    pub ctime: f32,
    next_uid: i32,
}
impl Default for KeyType {
    fn default() -> Self { Self::Relative }
}
impl Key {
    pub fn new(name: impl Into<String>, totelem: usize) -> Self {
        Self { name: name.into(), totelem, next_uid: 1, ..Self::default() }
    }
}

pub fn bke_key_add(name: &str, totelem: usize) -> Key { Key::new(name, totelem) }
pub fn bke_key_free_nolib(key: &mut Key) { key.blocks.clear(); }
pub fn bke_key_sort(key: &mut Key) {
    // Basis stays first; the rest sort by name (upstream sorts for UI lists).
    if key.blocks.len() > 1 {
        key.blocks[1..].sort_by(|a, b| a.name.cmp(&b.name));
    }
}
pub fn bke_keyblock_add<'a>(key: &'a mut Key, name: &str) -> &'a mut KeyBlock {
    let uid = key.next_uid;
    key.next_uid += 1;
    let mut block = KeyBlock::new(name, key.totelem);
    block.uid = uid;
    if key.blocks.is_empty() {
        block.name = if name.is_empty() { "Basis".into() } else { name.into() };
    }
    key.blocks.push(block);
    key.blocks.last_mut().unwrap()
}
pub fn bke_keyblock_add_ctime<'a>(key: &'a mut Key, name: &str, _do_force: bool) -> &'a mut KeyBlock {
    bke_keyblock_add(key, name)
}
pub fn bke_keyblock_duplicate(key: &mut Key, src_index: usize) -> Option<usize> {
    let mut copy = key.blocks.get(src_index)?.clone();
    copy.uid = key.next_uid;
    key.next_uid += 1;
    key.blocks.push(copy);
    Some(key.blocks.len() - 1)
}
pub fn bke_keyblock_find_by_index(key: &Key, index: usize) -> Option<&KeyBlock> {
    key.blocks.get(index)
}
pub fn bke_keyblock_find_name<'a>(key: &'a Key, name: &str) -> Option<&'a KeyBlock> {
    key.blocks.iter().find(|b| b.name == name)
}
pub fn bke_keyblock_find_uid(key: &Key, uid: i32) -> Option<&KeyBlock> {
    key.blocks.iter().find(|b| b.uid == uid)
}
pub fn bke_keyblock_copy_settings(dst: &mut KeyBlock, src: &KeyBlock) {
    dst.curval = src.curval;
    dst.slider_min = src.slider_min;
    dst.slider_max = src.slider_max;
    dst.relative_key_index = src.relative_key_index;
}
pub fn bke_keyblock_curval_rnapath_get(key: &Key, block: &KeyBlock) -> Option<String> {
    let _ = key;
    Some(format!("key_blocks[\"{}\"].value", block.name))
}
pub fn bke_keyblock_element_count(key: &Key) -> usize { key.totelem }
pub fn bke_keyblock_element_count_from_shape(key: &Key, shape_index: usize) -> usize {
    key.blocks.get(shape_index).map(|b| b.data.len()).unwrap_or(0)
}
pub fn bke_keyblock_element_calc_size(key: &Key) -> usize { key.totelem * 12 }
pub fn bke_key_idtype_support(id_type_name: &str) -> bool {
    matches!(id_type_name, "Mesh" | "Curve" | "Surface" | "Lattice" | "Curves")
}
pub fn bke_keyblock_is_basis(key: &Key, index: usize) -> bool {
    index == 0 && !key.blocks.is_empty()
}
pub fn bke_keyblock_move(key: &mut Key, org_index: usize, new_index: usize) -> bool {
    if org_index >= key.blocks.len() || new_index >= key.blocks.len() || org_index == 0 {
        return false;
    }
    let block = key.blocks.remove(org_index);
    key.blocks.insert(new_index.max(1), block);
    true
}
pub fn bke_keyblock_rename(key: &mut Key, index: usize, new_name: &str) {
    if let Some(block) = key.blocks.get_mut(index) { block.name = new_name.to_string(); }
}
/// Blocks that (transitively) depend on the given block via relative keys.
pub fn bke_keyblock_get_dependent_keys(key: &Key, index: usize) -> Option<Vec<bool>> {
    if index >= key.blocks.len() { return None; }
    let mut dependent = vec![false; key.blocks.len()];
    let mut changed = true;
    while changed {
        changed = false;
        for (i, block) in key.blocks.iter().enumerate() {
            let rel = block.relative_key_index as usize;
            if !dependent[i] && (rel == index || dependent.get(rel).copied().unwrap_or(false)) {
                if i != index { dependent[i] = true; changed = true; }
            }
        }
    }
    Some(dependent)
}
pub fn bke_keyblock_data_copy(block: &KeyBlock) -> Vec<[f32; 3]> { block.data.clone() }
pub fn bke_keyblock_data_get(key: &Key, out: &mut [[f32; 3]]) {
    if let Some(basis) = key.blocks.first() {
        for (dst, src) in out.iter_mut().zip(basis.data.iter()) { *dst = *src; }
    }
}
pub fn bke_keyblock_data_get_from_shape(key: &Key, out: &mut [[f32; 3]], shape_index: usize) {
    if let Some(block) = key.blocks.get(shape_index) {
        for (dst, src) in out.iter_mut().zip(block.data.iter()) { *dst = *src; }
    }
}
pub fn bke_keyblock_data_set(key: &mut Key, shape_index: usize, coords: &[[f32; 3]]) {
    if let Some(block) = key.blocks.get_mut(shape_index) {
        block.data = coords.to_vec();
    }
}
pub fn bke_keyblock_data_set_with_mat4(
    key: &mut Key, shape_index: usize, coords: &[[f32; 3]], transform: &[[f32; 4]; 4],
) {
    let transformed: Vec<[f32; 3]> = coords.iter().map(|p| {
        [p[0] * transform[0][0] + p[1] * transform[1][0] + p[2] * transform[2][0] + transform[3][0],
         p[0] * transform[0][1] + p[1] * transform[1][1] + p[2] * transform[2][1] + transform[3][1],
         p[0] * transform[0][2] + p[1] * transform[1][2] + p[2] * transform[2][2] + transform[3][2]]
    }).collect();
    bke_keyblock_data_set(key, shape_index, &transformed);
}
/// Convert block data to/from a flat lattice/mesh coordinate list.
pub fn bke_keyblock_convert_to_mesh(block: &KeyBlock, vert_positions: &mut [[f32; 3]]) {
    for (dst, src) in vert_positions.iter_mut().zip(block.data.iter()) { *dst = *src; }
}
pub fn bke_keyblock_update_from_mesh(block: &mut KeyBlock, vert_positions: &[[f32; 3]]) {
    block.data = vert_positions.to_vec();
}

/// Interpolation weights for absolute shape keys at parameter `t`.
pub fn key_curve_position_weights(t: f32, data: &mut [f32; 4], ty: KeyInterpolationType) {
    let t2 = t * t;
    let t3 = t2 * t;
    *data = match ty {
        KeyInterpolationType::Linear => [1.0 - t, t, 0.0, 0.0],
        KeyInterpolationType::Cardinal => [
            -0.5 * t3 + t2 - 0.5 * t,
            1.5 * t3 - 2.5 * t2 + 1.0,
            -1.5 * t3 + 2.0 * t2 + 0.5 * t,
            0.5 * t3 - 0.5 * t2,
        ],
        KeyInterpolationType::CatmullRom => [
            -0.5 * t3 + t2 - 0.5 * t,
            1.5 * t3 - 2.5 * t2 + 1.0,
            -1.5 * t3 + 2.0 * t2 + 0.5 * t,
            0.5 * t3 - 0.5 * t2,
        ],
        KeyInterpolationType::Bspline => [
            (1.0 - t).powi(3) / 6.0,
            (3.0 * t3 - 6.0 * t2 + 4.0) / 6.0,
            (-3.0 * t3 + 3.0 * t2 + 3.0 * t + 1.0) / 6.0,
            t3 / 6.0,
        ],
    };
}
pub fn key_curve_tangent_weights(t: f32, data: &mut [f32; 4], ty: KeyInterpolationType) {
    let eps = 1e-4;
    let (mut a, mut b) = ([0.0; 4], [0.0; 4]);
    key_curve_position_weights(t - eps, &mut a, ty);
    key_curve_position_weights(t + eps, &mut b, ty);
    for i in 0..4 { data[i] = (b[i] - a[i]) / (2.0 * eps); }
}
pub fn key_curve_normal_weights(t: f32, data: &mut [f32; 4], ty: KeyInterpolationType) {
    key_curve_tangent_weights(t, data, ty);
}

/// Evaluate relative shape keys: basis + sum of (block - relative) * value.
pub fn bke_key_evaluate_object(key: &Key) -> Vec<[f32; 3]> {
    let Some(basis) = key.blocks.first() else { return Vec::new() };
    let mut result = basis.data.clone();
    for block in key.blocks.iter().skip(1) {
        let rel = key.blocks.get(block.relative_key_index as usize).unwrap_or(basis);
        let value = block.curval.clamp(block.slider_min, block.slider_max);
        if value == 0.0 { continue; }
        for i in 0..result.len().min(block.data.len()).min(rel.data.len()) {
            for axis in 0..3 {
                result[i][axis] += (block.data[i][axis] - rel.data[i][axis]) * value;
            }
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn evaluate_relative() {
        let mut key = bke_key_add("Key", 1);
        bke_keyblock_add(&mut key, "Basis").data = vec![[0.0; 3]];
        let block = bke_keyblock_add(&mut key, "Smile");
        block.data = vec![[2.0, 0.0, 0.0]];
        block.curval = 0.5;
        assert_eq!(bke_key_evaluate_object(&key), vec![[1.0, 0.0, 0.0]]);
        let mut weights = [0.0; 4];
        key_curve_position_weights(0.5, &mut weights, KeyInterpolationType::Bspline);
        assert!((weights.iter().sum::<f32>() - 1.0).abs() < 1e-6);
    }
}
