//! Shape keys: key-block storage, interpolation weights, relative and
//! absolute evaluation, conversion to/from mesh, curve and lattice data,
//! reordering and dependency queries.

use std::collections::HashMap;

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/key.cc";
pub const ORIGINAL_LINES: u32 = 1959;
pub const STATUS: &str = "written-partial: blend IO/lib-linking, RNA path lookup, animation/dynoverride rename fixups, BMesh edit-mode data and mesh normal calculation omitted; evaluation, conversion, move/dependency logic implemented on local types";

pub const KEY_NORMAL: i8 = 0;
pub const KEY_RELATIVE: i8 = 1;
pub const KEY_DS_EXPAND: i16 = 1;
pub const KEY_LINEAR: i16 = 0;
pub const KEY_CARDINAL: i16 = 1;
pub const KEY_BSPLINE: i16 = 2;
pub const KEY_CATMULL_ROM: i16 = 3;
pub const KEYBLOCK_MUTE: i16 = 1 << 0;
pub const KEYBLOCK_SEL: i16 = 1 << 1;
pub const KEYBLOCK_LOCKED: i16 = 1 << 2;
pub const KEYBLOCK_LOCKED_SHAPE: i16 = 1 << 3;
pub const KEYELEM_FLOAT_LEN_COORD: usize = 3;
pub const KEYELEM_ELEM_SIZE_CURVE: usize = 3;
pub const KEYELEM_ELEM_LEN_BPOINT: usize = 2;
pub const KEYELEM_FLOAT_LEN_BPOINT: usize = KEYELEM_ELEM_LEN_BPOINT * KEYELEM_ELEM_SIZE_CURVE;
pub const KEYELEM_ELEM_LEN_BEZTRIPLE: usize = 4;
pub const KEYELEM_FLOAT_LEN_BEZTRIPLE: usize = KEYELEM_ELEM_LEN_BEZTRIPLE * KEYELEM_ELEM_SIZE_CURVE;

/// Owner data-block kind the key is attached to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyOwnerKind {
    Mesh,
    Curve,
    Lattice,
    Other,
}

#[derive(Clone, Debug, PartialEq)]
pub struct KeyBlock {
    pub name: String,
    pub pos: f32,
    pub curval: f32,
    pub ty: i16,
    pub relative: i16,
    pub flag: i16,
    pub uid: i32,
    pub vgroup: String,
    pub slidermin: f32,
    pub slidermax: f32,
    /// Flat element data; `totelem` elements of `Key::elemsize` bytes,
    /// stored here as floats (mesh/lattice: xyz per element; curve:
    /// 11 floats per BezTriple element group, 5 per BPoint).
    pub data: Vec<f32>,
    pub totelem: usize,
}

impl Default for KeyBlock {
    fn default() -> Self {
        Self {
            name: String::new(),
            pos: 0.0,
            curval: 0.0,
            ty: KEY_LINEAR,
            relative: 0,
            flag: 0,
            uid: 0,
            vgroup: String::new(),
            slidermin: 0.0,
            slidermax: 0.0,
            data: Vec::new(),
            totelem: 0,
        }
    }
}

impl KeyBlock {
    pub fn coords(&self) -> Vec<[f32; 3]> {
        self.data.chunks_exact(3).take(self.totelem).map(|c| [c[0], c[1], c[2]]).collect()
    }
    pub fn set_coords(&mut self, coords: &[[f32; 3]]) {
        self.totelem = coords.len();
        self.data = coords.iter().flat_map(|c| c.iter().copied()).collect();
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Key {
    pub blocks: Vec<KeyBlock>,
    /// Index of the reference (basis) block; upstream keeps a pointer,
    /// conventionally the first block.
    pub refkey: usize,
    pub elemsize: usize,
    pub elemstr: [i8; 3],
    pub owner: KeyOwnerKind,
    pub flag: i16,
    pub ty: i8,
    pub ctime: f32,
    pub uidgen: i32,
}

impl Key {
    pub fn totkey(&self) -> usize {
        self.blocks.len()
    }
}

pub fn bke_key_idtype_support(kind: KeyOwnerKind) -> bool {
    matches!(kind, KeyOwnerKind::Mesh | KeyOwnerKind::Curve | KeyOwnerKind::Lattice)
}

pub fn bke_key_add(owner: KeyOwnerKind) -> Key {
    // Element layout descriptors mirror the legacy elemstr encoding.
    let (elemstr, elemsize) = match owner {
        KeyOwnerKind::Mesh | KeyOwnerKind::Lattice => {
            ([KEYELEM_FLOAT_LEN_COORD as i8, 0, 0], 3 * std::mem::size_of::<f32>())
        }
        KeyOwnerKind::Curve => {
            ([KEYELEM_ELEM_SIZE_CURVE as i8, 1, 0], 3 * std::mem::size_of::<f32>())
        }
        KeyOwnerKind::Other => ([0, 0, 0], 0),
    };
    Key {
        blocks: Vec::new(),
        refkey: 0,
        elemsize,
        elemstr,
        owner,
        flag: 0,
        ty: KEY_NORMAL,
        ctime: 0.0,
        uidgen: 1,
    }
}

pub fn bke_key_free_nolib(key: &mut Key) {
    key.blocks.clear();
}

/// Move the first out-of-order block to its sorted position (one pass, as
/// upstream) and reset the reference key to the first block.
pub fn bke_key_sort(key: &mut Key) {
    if let Some(i) = (0..key.blocks.len().saturating_sub(1))
        .find(|&i| key.blocks[i].pos > key.blocks[i + 1].pos)
    {
        let block = key.blocks.remove(i + 1);
        let insert_at = key
            .blocks
            .iter()
            .position(|b| b.pos > block.pos)
            .unwrap_or(key.blocks.len());
        key.blocks.insert(insert_at, block);
    }
    key.refkey = 0;
}

fn hermite_weights(t: f32, fc: f32) -> [f32; 4] {
    let (t2, t3) = (t * t, t * t * t);
    [
        -fc * t3 + 2.0 * fc * t2 - fc * t,
        (2.0 - fc) * t3 + (fc - 3.0) * t2 + 1.0,
        (fc - 2.0) * t3 + (3.0 - 2.0 * fc) * t2 + fc * t,
        fc * t3 - fc * t2,
    ]
}

pub fn key_curve_position_weights(t: f32, ty: i16) -> [f32; 4] {
    match ty {
        KEY_CARDINAL => hermite_weights(t, 0.71),
        KEY_CATMULL_ROM => hermite_weights(t, 0.5),
        KEY_BSPLINE => {
            let (t2, t3) = (t * t, t * t * t);
            [
                -0.16666666 * t3 + 0.5 * t2 - 0.5 * t + 0.16666666,
                0.5 * t3 - t2 + 0.66666666,
                -0.5 * t3 + 0.5 * t2 + 0.5 * t + 0.16666666,
                0.16666666 * t3,
            ]
        }
        _ => [0.0, 1.0 - t, t, 0.0],
    }
}

pub fn key_curve_tangent_weights(t: f32, ty: i16) -> [f32; 4] {
    let t2 = t * t;
    let hermite = |fc: f32| {
        [
            -3.0 * fc * t2 + 4.0 * fc * t - fc,
            3.0 * (2.0 - fc) * t2 + 2.0 * (fc - 3.0) * t,
            3.0 * (fc - 2.0) * t2 + 2.0 * (3.0 - 2.0 * fc) * t + fc,
            3.0 * fc * t2 - 2.0 * fc * t,
        ]
    };
    match ty {
        KEY_CARDINAL => hermite(0.71),
        KEY_CATMULL_ROM => hermite(0.5),
        KEY_BSPLINE => [-0.5 * t2 + t - 0.5, 1.5 * t2 - 2.0 * t, -1.5 * t2 + t + 0.5, 0.5 * t2],
        _ => [0.0, -1.0, 1.0, 0.0],
    }
}

pub fn key_curve_normal_weights(t: f32, ty: i16) -> [f32; 4] {
    let hermite = |fc: f32| {
        [
            -6.0 * fc * t + 4.0 * fc,
            6.0 * (2.0 - fc) * t + 2.0 * (fc - 3.0),
            6.0 * (fc - 2.0) * t + 2.0 * (3.0 - 2.0 * fc),
            6.0 * fc * t - 2.0 * fc,
        ]
    };
    match ty {
        KEY_CARDINAL => hermite(0.71),
        KEY_CATMULL_ROM => hermite(0.5),
        KEY_BSPLINE => [-t + 1.0, 3.0 * t - 2.0, -3.0 * t + 1.0, t],
        _ => [0.0; 4],
    }
}

/// Result of selecting keys for absolute evaluation: four block indices and
/// their weights, or a plain copy of block `indices[2]`.
pub struct AbsoluteEval {
    pub indices: [usize; 4],
    pub weights: [f32; 4],
    pub simple_copy: bool,
}

pub fn get_keys_for_absolute_eval(eval_time: f32, key: &Key) -> AbsoluteEval {
    let blocks = &key.blocks;
    let first = 0usize;
    let last = blocks.len() - 1;
    let mut eval_time = eval_time.clamp(blocks[first].pos, blocks[last].pos);
    let mut idx = [first; 4];
    let mut pos = [blocks[first].pos; 4];
    if blocks.len() == 1 {
        return AbsoluteEval { indices: idx, weights: pos, simple_copy: true };
    }
    idx[2] = 1;
    pos[2] = blocks[1].pos;
    idx[3] = if blocks.len() > 2 { 2 } else { 1 };
    pos[3] = blocks[idx[3]].pos;
    let mut iter = idx[3];
    while pos[2] < eval_time {
        if iter + 1 >= blocks.len() {
            if pos[2] == pos[3] {
                break;
            }
        } else {
            iter += 1;
        }
        pos[0] = pos[1];
        idx[0] = idx[1];
        pos[1] = pos[2];
        idx[1] = idx[2];
        pos[2] = pos[3];
        idx[2] = idx[3];
        pos[3] = blocks[iter].pos;
        idx[3] = iter;
    }
    let bspline = blocks[idx[1]].ty == KEY_BSPLINE || blocks[idx[2]].ty == KEY_BSPLINE;
    if !bspline {
        if eval_time <= pos[1] {
            pos[2] = pos[1];
            idx[2] = idx[1];
            return AbsoluteEval { indices: idx, weights: pos, simple_copy: true };
        }
        if eval_time >= pos[2] {
            return AbsoluteEval { indices: idx, weights: pos, simple_copy: true };
        }
    } else if eval_time > pos[2] {
        eval_time = pos[2];
        idx[3] = idx[2];
        pos[3] = pos[2];
    }
    let delta_pos = pos[2] - pos[1];
    let delta = if delta_pos == 0.0 {
        if !bspline {
            return AbsoluteEval { indices: idx, weights: pos, simple_copy: true };
        }
        0.0
    } else {
        (eval_time - pos[1]) / delta_pos
    };
    let mut weights = key_curve_position_weights(delta, blocks[idx[1]].ty);
    if blocks[idx[1]].ty != blocks[idx[2]].ty {
        let other = key_curve_position_weights(delta, blocks[idx[2]].ty);
        for i in 0..4 {
            weights[i] += (other[i] - weights[i]) * delta;
        }
    }
    AbsoluteEval { indices: idx, weights, simple_copy: false }
}

fn copy_key_float3(vertex_count: usize, source: &KeyBlock, out: &mut [[f32; 3]]) {
    if vertex_count == 0 || source.totelem == 0 {
        return;
    }
    let coords = source.coords();
    if vertex_count == source.totelem {
        out[..vertex_count].copy_from_slice(&coords[..vertex_count]);
    } else {
        // Legacy partial data: resample by stepping through the source.
        let step = source.totelem as f32 / vertex_count as f32;
        for i in 0..vertex_count {
            out[i] = coords[(step * i as f32) as usize];
        }
    }
}

fn copy_key_float3_weighted(
    vertex_count: usize,
    key: &Key,
    source: &KeyBlock,
    weights: Option<&[f32]>,
    out: &mut [[f32; 3]],
) {
    let Some(weights) = weights else {
        copy_key_float3(vertex_count, source, out);
        return;
    };
    if vertex_count != source.totelem {
        return;
    }
    let reference = key.blocks[key.refkey].coords();
    let source_coords = source.coords();
    for i in 0..vertex_count {
        out[i] = reference[i];
        if weights[i] != 0.0 {
            for axis in 0..3 {
                out[i][axis] += weights[i] * (source_coords[i][axis] - reference[i][axis]);
            }
        }
    }
}

pub fn key_evaluate_relative(
    key: &Key,
    vertex_count: usize,
    keys_to_process: Option<&[bool]>,
    per_block_weights: Option<&[Option<Vec<f32>>]>,
) -> Vec<[f32; 3]> {
    let mut out = vec![[0.0; 3]; vertex_count];
    copy_key_float3(vertex_count, &key.blocks[key.refkey], &mut out);
    for (index, kb) in key.blocks.iter().enumerate() {
        if index == key.refkey {
            continue;
        }
        if keys_to_process.is_some_and(|mask| !mask[index]) {
            continue;
        }
        if kb.flag & KEYBLOCK_MUTE != 0 || kb.totelem != vertex_count || kb.curval == 0.0 {
            continue;
        }
        let Some(reference) = key.blocks.get(kb.relative as usize) else {
            continue;
        };
        let weights = per_block_weights.and_then(|all| all[index].as_deref());
        let from = kb.coords();
        let reffrom = reference.coords();
        for i in 0..vertex_count {
            let weight = weights.map_or(kb.curval, |w| w[i] * kb.curval);
            for axis in 0..3 {
                out[i][axis] += weight * (from[i][axis] - reffrom[i][axis]);
            }
        }
    }
    out
}

pub fn key_evaluate_absolute(
    key: &Key,
    vertex_count: usize,
    eval: &AbsoluteEval,
) -> Vec<[f32; 3]> {
    let sources: Vec<Vec<[f32; 3]>> =
        eval.indices.iter().map(|&i| key.blocks[i].coords()).collect();
    let steps: Vec<f32> = eval
        .indices
        .iter()
        .map(|&i| key.blocks[i].totelem as f32 / vertex_count as f32)
        .collect();
    (0..vertex_count)
        .map(|i| {
            let mut out = [0.0; 3];
            for k in 0..4 {
                let src = sources[k][(i as f32 * steps[k]) as usize];
                for axis in 0..3 {
                    out[axis] += eval.weights[k] * src[axis];
                }
            }
            out
        })
        .collect()
}

/// Vertex-group weights for one block, with caching by group name.
#[derive(Default)]
pub struct WeightsArrayCache {
    pub by_group: HashMap<String, Option<Vec<f32>>>,
}

pub fn get_weights_array(
    cache: &mut WeightsArrayCache,
    vgroup: &str,
    group_weights: &HashMap<String, Vec<f32>>,
) -> Option<Vec<f32>> {
    if vgroup.is_empty() {
        return None;
    }
    cache
        .by_group
        .entry(vgroup.to_string())
        .or_insert_with(|| group_weights.get(vgroup).cloned())
        .clone()
}

pub struct EvaluateOptions<'a> {
    pub vertex_count: usize,
    pub keys_to_process: Option<&'a [bool]>,
    pub group_weights: &'a HashMap<String, Vec<f32>>,
    /// Shape-lock: copy this block (0-based) instead of blending.
    pub locked_shape: Option<usize>,
    pub use_vgroups: bool,
}

/// Evaluate the key for `vertex_count` elements. Returns `None` when there
/// is nothing to interpolate.
pub fn bke_key_evaluate(key: &Key, opts: &EvaluateOptions) -> Option<Vec<[f32; 3]>> {
    if key.blocks.is_empty() || opts.vertex_count == 0 {
        return None;
    }
    if let Some(locked) = opts.locked_shape {
        let mut index = locked;
        if index >= key.blocks.len() {
            index = 0;
        }
        if key.blocks[index].flag & KEYBLOCK_MUTE != 0 {
            index = key.refkey;
        }
        let kb = &key.blocks[index];
        let mut cache = WeightsArrayCache::default();
        let weights = if opts.use_vgroups {
            get_weights_array(&mut cache, &kb.vgroup, opts.group_weights)
        } else {
            None
        };
        let mut out = vec![[0.0; 3]; opts.vertex_count];
        copy_key_float3_weighted(opts.vertex_count, key, kb, weights.as_deref(), &mut out);
        return Some(out);
    }
    if key.ty == KEY_RELATIVE {
        let per_block: Vec<Option<Vec<f32>>> = if opts.use_vgroups {
            let mut cache = WeightsArrayCache::default();
            key.blocks
                .iter()
                .map(|kb| get_weights_array(&mut cache, &kb.vgroup, opts.group_weights))
                .collect()
        } else {
            vec![None; key.blocks.len()]
        };
        Some(key_evaluate_relative(
            key,
            opts.vertex_count,
            opts.keys_to_process,
            Some(&per_block),
        ))
    } else {
        let eval = get_keys_for_absolute_eval(key.ctime / 100.0, key);
        if eval.simple_copy {
            let mut out = vec![[0.0; 3]; opts.vertex_count];
            copy_key_float3(opts.vertex_count, &key.blocks[eval.indices[2]], &mut out);
            Some(out)
        } else {
            Some(key_evaluate_absolute(key, opts.vertex_count, &eval))
        }
    }
}

pub fn bke_keyblock_element_count_from_shape(key: &Key, shape_index: i32) -> usize {
    key.blocks
        .iter()
        .enumerate()
        .filter(|(i, _)| shape_index == -1 || shape_index == *i as i32)
        .map(|(_, kb)| kb.totelem)
        .sum()
}
pub fn bke_keyblock_element_count(key: &Key) -> usize {
    bke_keyblock_element_count_from_shape(key, -1)
}
pub fn bke_keyblock_element_calc_size_from_shape(key: &Key, shape_index: i32) -> usize {
    bke_keyblock_element_count_from_shape(key, shape_index) * key.elemsize
}
pub fn bke_keyblock_element_calc_size(key: &Key) -> usize {
    bke_keyblock_element_calc_size_from_shape(key, -1)
}

pub fn bke_keyblock_data_get_from_shape(key: &Key, shape_index: i32) -> Vec<f32> {
    let mut out = Vec::new();
    for (i, kb) in key.blocks.iter().enumerate() {
        if shape_index == -1 || shape_index == i as i32 {
            out.extend_from_slice(&kb.data[..kb.totelem * (key.elemsize / 4)]);
        }
    }
    out
}

pub fn bke_keyblock_data_set(key: &mut Key, shape_index: i32, data: &[f32]) {
    let floats_per_elem = key.elemsize / 4;
    let mut offset = 0;
    for (i, kb) in key.blocks.iter_mut().enumerate() {
        if shape_index == -1 || shape_index == i as i32 {
            let len = kb.totelem * floats_per_elem;
            kb.data[..len].copy_from_slice(&data[offset..offset + len]);
            offset += len;
        }
    }
}

pub fn mul_m4_v3(mat: &[[f32; 4]; 4], co: [f32; 3]) -> [f32; 3] {
    let mut out = [0.0; 3];
    for row in 0..3 {
        out[row] = mat[0][row] * co[0] + mat[1][row] * co[1] + mat[2][row] * co[2] + mat[3][row];
    }
    out
}

pub fn bke_keyblock_data_set_with_mat4(
    key: &mut Key,
    shape_index: i32,
    coords: &[[f32; 3]],
    transform: &[[f32; 4]; 4],
) {
    if key.elemsize != 3 * std::mem::size_of::<f32>() {
        return;
    }
    let mut offset = 0;
    for (i, kb) in key.blocks.iter_mut().enumerate() {
        if shape_index == -1 || shape_index == i as i32 {
            let transformed: Vec<[f32; 3]> = coords[offset..offset + kb.totelem]
                .iter()
                .map(|&co| mul_m4_v3(transform, co))
                .collect();
            kb.set_coords(&transformed);
            offset += transformed.len();
        }
    }
}

fn unique_name(blocks: &[KeyBlock], desired: &str, skip: Option<usize>) -> String {
    let taken = |name: &str| {
        blocks.iter().enumerate().any(|(i, b)| Some(i) != skip && b.name == name)
    };
    if !taken(desired) {
        return desired.to_string();
    }
    // Strip an existing numeric suffix before numbering, like BLI_uniquename.
    let base = match desired.rfind('.') {
        Some(dot) if desired[dot + 1..].chars().all(|c| c.is_ascii_digit()) && dot + 1 < desired.len() => {
            &desired[..dot]
        }
        _ => desired,
    };
    for n in 1.. {
        let candidate = format!("{base}.{n:03}");
        if !taken(&candidate) {
            return candidate;
        }
    }
    unreachable!()
}

pub fn bke_keyblock_add(key: &mut Key, name: Option<&str>) -> usize {
    let curpos = key.blocks.last().map_or(-0.1, |kb| kb.pos);
    let tot = key.blocks.len() + 1;
    let desired = match name {
        Some(name) => name.to_string(),
        None if tot == 1 => "Basis".to_string(),
        None => format!("Key {}", tot - 1),
    };
    let name = unique_name(&key.blocks, &desired, None);
    let uid = key.uidgen;
    key.uidgen += 1;
    key.blocks.push(KeyBlock {
        name,
        pos: curpos + 0.1,
        ty: KEY_LINEAR,
        uid,
        slidermin: 0.0,
        slidermax: 1.0,
        ..KeyBlock::default()
    });
    if key.blocks.len() == 1 {
        key.refkey = 0;
    }
    key.blocks.len() - 1
}

pub fn bke_keyblock_copy_settings(dst: &mut KeyBlock, src: &KeyBlock) {
    dst.pos = src.pos;
    dst.curval = src.curval;
    dst.ty = src.ty;
    dst.relative = src.relative;
    dst.vgroup = src.vgroup.clone();
    dst.slidermin = src.slidermin;
    dst.slidermax = src.slidermax;
}

pub fn bke_keyblock_duplicate(key: &mut Key, src_index: usize) -> usize {
    let src = key.blocks[src_index].clone();
    let dst_index = bke_keyblock_add(key, Some(&src.name));
    let mut dst = key.blocks.remove(dst_index);
    dst.totelem = src.totelem;
    dst.data = src.data.clone();
    dst.flag = src.flag;
    bke_keyblock_copy_settings(&mut dst, &src);
    key.blocks.insert(src_index + 1, dst);
    src_index + 1
}

pub fn bke_keyblock_add_ctime(key: &mut Key, name: Option<&str>, do_force: bool) -> usize {
    let index = bke_keyblock_add(key, name);
    let cpos = key.ctime / 100.0;
    if !do_force && key.ty != KEY_RELATIVE {
        if key.blocks.iter().any(|kb| (kb.pos - cpos).abs() < 1e-3) {
            return index;
        }
    }
    if do_force || key.ty != KEY_RELATIVE {
        key.blocks[index].pos = cpos;
        bke_key_sort(key);
        // Sorting may have moved the new block; find it by uid.
        let uid = key.blocks.iter().map(|b| b.uid).max().unwrap_or(0);
        return key.blocks.iter().position(|b| b.uid == uid).unwrap_or(index);
    }
    index
}

pub fn bke_keyblock_find_by_index(key: &Key, index: i32) -> Option<usize> {
    if index < 0 || index as usize >= key.blocks.len() {
        None
    } else {
        Some(index as usize)
    }
}
pub fn bke_keyblock_find_name(key: &Key, name: &str) -> Option<usize> {
    key.blocks.iter().position(|kb| kb.name == name)
}
pub fn bke_keyblock_find_uid(key: &Key, uid: i32) -> Option<usize> {
    key.blocks.iter().position(|kb| kb.uid == uid)
}

/// RNA path of the block's value property, in the usual quoted form.
pub fn bke_keyblock_curval_rnapath_get(key: &Key, index: usize) -> Option<String> {
    let kb = key.blocks.get(index)?;
    Some(format!("key_blocks[\"{}\"].value", kb.name.replace('\\', "\\\\").replace('"', "\\\"")))
}

pub fn bke_keyblock_rename(key: &mut Key, index: usize, new_name: &str) -> String {
    let old = key.blocks[index].name.clone();
    let unique = unique_name(&key.blocks, new_name, Some(index));
    key.blocks[index].name = unique;
    old
}

// --- Conversions -----------------------------------------------------------

pub fn bke_keyblock_update_from_coords(kb: &mut KeyBlock, coords: &[[f32; 3]]) {
    debug_assert_eq!(kb.totelem, coords.len());
    kb.set_coords(coords);
}
pub fn bke_keyblock_convert_from_coords(kb: &mut KeyBlock, coords: &[[f32; 3]]) {
    if coords.is_empty() {
        return;
    }
    kb.set_coords(coords);
}
pub fn bke_keyblock_convert_to_coords(kb: &KeyBlock, out: &mut [[f32; 3]]) {
    let coords = kb.coords();
    let n = kb.totelem.min(out.len());
    out[..n].copy_from_slice(&coords[..n]);
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct BezTriple {
    pub vec: [[f32; 3]; 3],
    pub tilt: f32,
    pub radius: f32,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CurveBPoint {
    pub vec: [f32; 3],
    pub tilt: f32,
    pub radius: f32,
}
#[derive(Clone, Debug, PartialEq)]
pub enum Nurb {
    Bezier(Vec<BezTriple>),
    Points { pntsu: usize, pntsv: usize, points: Vec<CurveBPoint> },
}

pub fn bke_keyblock_curve_element_count(nurbs: &[Nurb]) -> usize {
    nurbs
        .iter()
        .map(|nu| match nu {
            Nurb::Bezier(bezt) => KEYELEM_ELEM_LEN_BEZTRIPLE * bezt.len(),
            Nurb::Points { pntsu, pntsv, .. } => KEYELEM_ELEM_LEN_BPOINT * pntsu * pntsv,
        })
        .sum()
}

pub fn bke_keyblock_update_from_curve(kb: &mut KeyBlock, nurbs: &[Nurb]) {
    let mut data = Vec::new();
    for nu in nurbs {
        match nu {
            Nurb::Bezier(bezt) => {
                for point in bezt {
                    for handle in &point.vec {
                        data.extend_from_slice(handle);
                    }
                    data.push(point.tilt);
                    data.push(point.radius);
                    data.push(0.0); // padding to 12 floats per element group
                }
            }
            Nurb::Points { points, .. } => {
                for point in points {
                    data.extend_from_slice(&point.vec);
                    data.push(point.tilt);
                    data.push(point.radius);
                    data.push(0.0);
                }
            }
        }
    }
    kb.data = data;
    kb.totelem = bke_keyblock_curve_element_count(nurbs);
}

pub fn bke_keyblock_convert_from_curve(kb: &mut KeyBlock, nurbs: &[Nurb]) {
    if bke_keyblock_curve_element_count(nurbs) == 0 {
        return;
    }
    bke_keyblock_update_from_curve(kb, nurbs);
}

pub fn bke_keyblock_convert_to_curve(kb: &KeyBlock, nurbs: &mut [Nurb]) {
    let mut offset = 0usize;
    let mut remaining = kb.totelem as i64;
    for nu in nurbs {
        match nu {
            Nurb::Bezier(bezt) => {
                for point in bezt.iter_mut() {
                    remaining -= KEYELEM_ELEM_LEN_BEZTRIPLE as i64;
                    if remaining < 0 {
                        return;
                    }
                    for handle in &mut point.vec {
                        handle.copy_from_slice(&kb.data[offset..offset + 3]);
                        offset += 3;
                    }
                    point.tilt = kb.data[offset];
                    point.radius = kb.data[offset + 1];
                    offset += KEYELEM_FLOAT_LEN_BEZTRIPLE - 9;
                }
            }
            Nurb::Points { points, .. } => {
                for point in points.iter_mut() {
                    remaining -= KEYELEM_ELEM_LEN_BPOINT as i64;
                    if remaining < 0 {
                        return;
                    }
                    point.vec.copy_from_slice(&kb.data[offset..offset + 3]);
                    point.tilt = kb.data[offset + 3];
                    point.radius = kb.data[offset + 4];
                    offset += KEYELEM_FLOAT_LEN_BPOINT;
                }
            }
        }
    }
}

pub fn bke_keyblock_curve_data_transform(
    nurbs: &[Nurb],
    mat: &[[f32; 4]; 4],
    src: &[f32],
) -> Vec<f32> {
    let mut dst = src.to_vec();
    let mut offset = 0;
    for nu in nurbs {
        match nu {
            Nurb::Bezier(bezt) => {
                for _ in bezt {
                    for i in 0..3 {
                        let co = [src[offset + i * 3], src[offset + i * 3 + 1], src[offset + i * 3 + 2]];
                        let out = mul_m4_v3(mat, co);
                        dst[offset + i * 3..offset + i * 3 + 3].copy_from_slice(&out);
                    }
                    offset += KEYELEM_FLOAT_LEN_BEZTRIPLE;
                }
            }
            Nurb::Points { points, .. } => {
                for _ in points {
                    let co = [src[offset], src[offset + 1], src[offset + 2]];
                    let out = mul_m4_v3(mat, co);
                    dst[offset..offset + 3].copy_from_slice(&out);
                    offset += KEYELEM_FLOAT_LEN_BPOINT;
                }
            }
        }
    }
    dst
}

// --- Reordering / dependencies ---------------------------------------------

/// Move a block, swapping absolute positions along the way and fixing
/// relative indices plus the active shape number. Returns the new active
/// index (0-based) when the move happened.
pub fn bke_keyblock_move(
    key: &mut Key,
    org_index: i32,
    new_index: i32,
    active_index: i32,
) -> Option<i32> {
    let totkey = key.blocks.len() as i32;
    if totkey == 0 {
        return None;
    }
    let org = if org_index < 0 { active_index } else { org_index }.clamp(0, totkey - 1);
    let new = new_index.clamp(0, totkey - 1);
    if org == new {
        return None;
    }
    // Positions travel with the slots, not the blocks.
    let positions: Vec<f32> = key.blocks.iter().map(|b| b.pos).collect();
    let block = key.blocks.remove(org as usize);
    key.blocks.insert(new as usize, block);
    for (kb, pos) in key.blocks.iter_mut().zip(positions) {
        kb.pos = pos;
    }
    for kb in &mut key.blocks {
        let rel = kb.relative as i32;
        kb.relative = if rel == org {
            new
        } else if rel < org && rel >= new {
            rel + 1
        } else if rel > org && rel <= new {
            rel - 1
        } else {
            rel
        } as i16;
    }
    key.refkey = 0;
    let active = if active_index == org {
        new
    } else if active_index < org && active_index >= new {
        active_index + 1
    } else if active_index > org && active_index <= new {
        active_index - 1
    } else {
        active_index
    };
    Some(active)
}

pub fn bke_keyblock_is_basis(key: &Key, index: usize) -> bool {
    key.ty == KEY_RELATIVE
        && key.blocks.iter().enumerate().any(|(i, kb)| i != index && kb.relative as usize == index)
}

pub fn bke_keyblock_get_dependent_keys(key: &Key, index: usize) -> Option<Vec<bool>> {
    if key.ty != KEY_RELATIVE || index >= key.blocks.len() {
        return None;
    }
    let count = key.blocks.len();
    let mut marked = vec![false; count];
    marked[index] = true;
    let mut found = false;
    loop {
        let mut updated = false;
        for (i, kb) in key.blocks.iter().enumerate() {
            let rel = kb.relative as usize;
            if !marked[i] && kb.relative >= 0 && rel < count && marked[rel] {
                marked[i] = true;
                updated = true;
                found = true;
            }
        }
        if !updated {
            break;
        }
    }
    if !found {
        return None;
    }
    marked[index] = false;
    Some(marked)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mesh_key() -> (Key, Vec<[f32; 3]>) {
        let verts = vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]];
        let mut key = bke_key_add(KeyOwnerKind::Mesh);
        key.ty = KEY_RELATIVE;
        let base = bke_keyblock_add(&mut key, Some("base"));
        bke_keyblock_convert_from_coords(&mut key.blocks[base], &verts);
        (key, verts)
    }

    fn evaluate(key: &Key) -> Vec<[f32; 3]> {
        bke_key_evaluate(
            key,
            &EvaluateOptions {
                vertex_count: 4,
                keys_to_process: None,
                group_weights: &HashMap::new(),
                locked_shape: None,
                use_vgroups: true,
            },
        )
        .unwrap()
    }

    #[test]
    fn weights_sum_and_endpoints() {
        for ty in [KEY_LINEAR, KEY_CARDINAL, KEY_BSPLINE, KEY_CATMULL_ROM] {
            let w = key_curve_position_weights(0.37, ty);
            assert!((w.iter().sum::<f32>() - 1.0).abs() < 1e-5, "type {ty}");
        }
        assert_eq!(key_curve_position_weights(0.0, KEY_LINEAR), [0.0, 1.0, 0.0, 0.0]);
        assert_eq!(key_curve_tangent_weights(0.5, KEY_LINEAR), [0.0, -1.0, 1.0, 0.0]);
        assert_eq!(key_curve_normal_weights(0.5, KEY_LINEAR), [0.0; 4]);
    }

    #[test]
    fn relative_evaluation() {
        let (mut key, verts) = mesh_key();
        assert_eq!(key.elemsize, 12);
        assert_eq!(key.refkey, 0);
        let one = bke_keyblock_add(&mut key, Some("one"));
        bke_keyblock_convert_from_coords(&mut key.blocks[one], &verts);
        key.blocks[one].data[0..3].copy_from_slice(&[1.0, 1.0, 1.0]);
        key.blocks[one].curval = 1.0;
        assert_eq!(evaluate(&key)[0], [1.0, 1.0, 1.0]);
        key.blocks[one].curval = 0.5;
        assert_eq!(evaluate(&key)[0], [0.5, 0.5, 0.5]);
        key.blocks[one].flag |= KEYBLOCK_MUTE;
        assert_eq!(evaluate(&key), verts);
    }

    #[test]
    fn absolute_evaluation() {
        let (mut key, verts) = mesh_key();
        key.ty = KEY_NORMAL;
        let one = bke_keyblock_add(&mut key, Some("one"));
        key.blocks[one].pos = 1.0;
        bke_keyblock_convert_from_coords(&mut key.blocks[one], &verts);
        key.blocks[one].data[3..6].copy_from_slice(&[1.0, 1.0, 1.0]);
        key.ctime = 50.0;
        assert_eq!(evaluate(&key)[1], [1.0, 0.5, 0.5]);
        key.ctime = 100.0;
        assert_eq!(evaluate(&key)[1], [1.0, 1.0, 1.0]);
        key.ctime = 0.0;
        assert_eq!(evaluate(&key), verts);
    }

    #[test]
    fn add_names_uids_and_sort() {
        let mut key = bke_key_add(KeyOwnerKind::Mesh);
        let a = bke_keyblock_add(&mut key, None);
        let b = bke_keyblock_add(&mut key, None);
        let c = bke_keyblock_add(&mut key, Some("Basis"));
        assert_eq!(key.blocks[a].name, "Basis");
        assert_eq!(key.blocks[b].name, "Key 1");
        assert_eq!(key.blocks[c].name, "Basis.001");
        assert_eq!(key.blocks[c].uid, 3);
        key.blocks[b].pos = -5.0;
        bke_key_sort(&mut key);
        assert_eq!(key.blocks[0].name, "Key 1");
        assert_eq!(bke_keyblock_find_name(&key, "Basis"), Some(1));
        assert_eq!(bke_keyblock_element_count(&key), 0);
    }

    #[test]
    fn move_fixes_relative_and_active() {
        let (mut key, verts) = mesh_key();
        for name in ["one", "two"] {
            let i = bke_keyblock_add(&mut key, Some(name));
            bke_keyblock_convert_from_coords(&mut key.blocks[i], &verts);
        }
        key.blocks[2].relative = 1;
        let active = bke_keyblock_move(&mut key, 1, 2, 1).unwrap();
        assert_eq!(active, 2);
        assert_eq!(key.blocks[2].name, "one");
        assert_eq!(key.blocks[1].relative, 2);
        assert!(bke_keyblock_is_basis(&key, 2));
        assert_eq!(bke_keyblock_get_dependent_keys(&key, 2), Some(vec![false, true, false]));
        assert_eq!(bke_keyblock_move(&mut key, 1, 1, 1), None);
    }

    #[test]
    fn curve_conversion_round_trip() {
        let nurbs = vec![Nurb::Bezier(vec![BezTriple {
            vec: [[0.0; 3], [1.0, 0.0, 0.0], [2.0, 0.0, 0.0]],
            tilt: 0.5,
            radius: 2.0,
        }])];
        assert_eq!(bke_keyblock_curve_element_count(&nurbs), 4);
        let mut kb = KeyBlock::default();
        bke_keyblock_convert_from_curve(&mut kb, &nurbs);
        assert_eq!(kb.totelem, 4);
        let mut back = vec![Nurb::Bezier(vec![BezTriple::default()])];
        bke_keyblock_convert_to_curve(&kb, &mut back);
        assert_eq!(back, nurbs);
    }
}
