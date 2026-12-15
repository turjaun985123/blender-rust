//! Internal data-transfer declarations: fake layer types and the
//! layer-mapping record shared by `data_transfer.cc`, `customdata.cc`
//! and `deform.cc`.
//!
//! Self-contained: the mapping record is expressed over owned byte
//! buffers / typed float slices instead of raw pointers and GVArrays.
//! Omissions: none for declarations; the three functions declared here
//! are implemented in their home files, and local stand-ins with the
//! same semantics are provided so this file is usable alone.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/data_transfer_intern.hh";
pub const ORIGINAL_LINES: u32 = 94;
pub const STATUS: &str = "written";

/// Custom-data type ids referenced by the fake types below.
pub mod cd {
    pub const MDEFORMVERT: i32 = 2;
    pub const PROP_FLOAT2: i32 = 49;
}

/// "Fake" layers: data that lives inside element structs (or is
/// otherwise not reachable through the usual layer system) but is
/// addressed as if it were a layer during transfer.
pub const CD_FAKE: i32 = 1 << 8;
pub const CD_FAKE_MDEFORMVERT: i32 = CD_FAKE | cd::MDEFORMVERT;
pub const CD_FAKE_SEAM: i32 = CD_FAKE | 100;
pub const CD_FAKE_UV: i32 = CD_FAKE | cd::PROP_FLOAT2;
pub const CD_FAKE_LNOR: i32 = CD_FAKE | 200;
pub const CD_FAKE_SHARP: i32 = CD_FAKE | 300;
pub const CD_FAKE_BWEIGHT: i32 = CD_FAKE | 400;
pub const CD_FAKE_CREASE: i32 = CD_FAKE | 500;
pub const CD_FAKE_FREESTYLE_EDGE: i32 = CD_FAKE | 600;
pub const CD_FAKE_FREESTYLE_FACE: i32 = CD_FAKE | 700;
pub const CD_FAKE_SKIN_RADIUS: i32 = CD_FAKE | 800;

pub fn is_fake_type(data_type: i32) -> bool {
    data_type & CD_FAKE != 0
}

/// Mix modes (`CDT_MIX_*`).
pub mod mix {
    pub const NOMIX: i32 = -1;
    pub const TRANSFER: i32 = 0;
    pub const REPLACE_ABOVE_THRESHOLD: i32 = 1;
    pub const REPLACE_BELOW_THRESHOLD: i32 = 2;
    pub const MIX: i32 = 16;
    pub const ADD: i32 = 17;
    pub const SUB: i32 = 18;
    pub const MUL: i32 = 19;
}

/// Interpolation callback: given source element indices and weights,
/// produce the destination element bytes. `interp_data` in the
/// original is captured by the closure here.
pub type CdDataTransferInterp =
    Box<dyn Fn(&[usize], &[f32], f32) -> Vec<u8> + Send + Sync>;

/// One source->destination layer pairing for a transfer.
#[derive(Default)]
pub struct CustomDataTransferLayerMap {
    pub data_type: i32,
    pub mix_mode: i32,
    pub mix_factor: f32,
    /// Per-destination-item weights replacing `mix_factor` when set.
    pub mix_weights: Option<Vec<f32>>,
    /// Source elements, each `elem_size` bytes (row-major).
    pub data_src: Vec<u8>,
    /// Destination elements, each `elem_size` bytes.
    pub data_dst: Vec<u8>,
    /// Index to affect in source (e.g. vertex-group index).
    pub data_src_n: i32,
    /// Index to affect in destination.
    pub data_dst_n: i32,
    pub elem_size: usize,
    /// Size of the sub-field actually transferred.
    pub data_size: usize,
    /// Offset of that sub-field inside each element.
    pub data_offset: usize,
    pub interp: Option<CdDataTransferInterp>,
}

impl CustomDataTransferLayerMap {
    pub fn new(data_type: i32, mix_mode: i32, mix_factor: f32) -> Self {
        Self { data_type, mix_mode, mix_factor, ..Default::default() }
    }
    pub fn src_count(&self) -> usize {
        if self.elem_size == 0 { 0 } else { self.data_src.len() / self.elem_size }
    }
    pub fn dst_count(&self) -> usize {
        if self.elem_size == 0 { 0 } else { self.data_dst.len() / self.elem_size }
    }
    pub fn mix_factor_for(&self, dst_index: usize) -> f32 {
        match &self.mix_weights {
            Some(w) => w.get(dst_index).copied().unwrap_or(self.mix_factor),
            None => self.mix_factor,
        }
    }
    /// Bytes of the transferred sub-field of source element `i`.
    pub fn src_field(&self, i: usize) -> Option<&[u8]> {
        let start = i.checked_mul(self.elem_size)?.checked_add(self.data_offset)?;
        self.data_src.get(start..start + self.data_size)
    }
    pub fn dst_field_mut(&mut self, i: usize) -> Option<&mut [u8]> {
        let start = i.checked_mul(self.elem_size)?.checked_add(self.data_offset)?;
        self.data_dst.get_mut(start..start + self.data_size)
    }
}

/// Forward-declared neighbours in the original header, kept as
/// minimal owned stand-ins so signatures below can name them.
#[derive(Clone, Debug, Default)]
pub struct CustomData {
    pub totlayer: i32,
    pub totelem: i32,
}
#[derive(Clone, Debug, Default)]
pub struct Object {
    pub name: String,
    pub defgroup_names: Vec<String>,
}
#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub verts_num: i32,
    pub edges_num: i32,
    pub faces_num: i32,
    pub corners_num: i32,
}

/// Scalar mix used by every float-ish transfer. Threshold modes leave
/// the destination untouched on the wrong side of `mix_factor`;
/// otherwise the combined value is blended toward by `mix_factor`.
pub fn data_transfer_interp_float_do(
    mix_mode: i32,
    val_dst: f32,
    val_src: f32,
    mix_factor: f32,
) -> f32 {
    if (mix_mode == mix::REPLACE_ABOVE_THRESHOLD && val_dst < mix_factor)
        || (mix_mode == mix::REPLACE_BELOW_THRESHOLD && val_dst > mix_factor)
    {
        return val_dst;
    }
    let combined = match mix_mode {
        mix::REPLACE_ABOVE_THRESHOLD | mix::REPLACE_BELOW_THRESHOLD => return val_src,
        mix::MIX => (val_dst + val_src) * 0.5,
        mix::ADD => val_dst + val_src,
        mix::SUB => val_dst - val_src,
        mix::MUL => val_dst * val_src,
        _ => val_src,
    };
    val_dst + (combined - val_dst) * mix_factor
}

/// Append one mapping item (declaration counterpart; the full
/// generator lives in `data_transfer_cc.rs`).
#[allow(clippy::too_many_arguments)]
pub fn data_transfer_layersmapping_add_item(
    map: &mut Vec<CustomDataTransferLayerMap>,
    data_type: i32,
    mix_mode: i32,
    mix_factor: f32,
    mix_weights: Option<Vec<f32>>,
    data_src: Vec<u8>,
    data_dst: Vec<u8>,
    data_src_n: i32,
    data_dst_n: i32,
    elem_size: usize,
    data_size: usize,
    data_offset: usize,
    interp: Option<CdDataTransferInterp>,
) {
    map.push(CustomDataTransferLayerMap {
        data_type,
        mix_mode,
        mix_factor,
        mix_weights,
        data_src,
        data_dst,
        data_src_n,
        data_dst_n,
        elem_size,
        data_size,
        data_offset,
        interp,
    });
}

/// Vertex-group mapping declaration counterpart. Returns whether any
/// group pairing was produced. Full logic: `deform_cc.rs`.
pub fn data_transfer_layersmapping_vgroups(
    map: &mut Vec<CustomDataTransferLayerMap>,
    mix_mode: i32,
    mix_factor: f32,
    use_create: bool,
    ob_src: &Object,
    ob_dst: &mut Object,
) -> bool {
    let mut added = false;
    for (src_n, name) in ob_src.defgroup_names.iter().enumerate() {
        let dst_n = match ob_dst.defgroup_names.iter().position(|n| n == name) {
            Some(i) => i,
            None if use_create => {
                ob_dst.defgroup_names.push(name.clone());
                ob_dst.defgroup_names.len() - 1
            }
            None => continue,
        };
        let mut item = CustomDataTransferLayerMap::new(CD_FAKE_MDEFORMVERT, mix_mode, mix_factor);
        item.data_src_n = src_n as i32;
        item.data_dst_n = dst_n as i32;
        map.push(item);
        added = true;
    }
    added
}

/// Normal interpolation declaration counterpart (home:
/// `customdata_cc.rs`). Weighted sum, renormalised; a degenerate
/// sum keeps the destination normal.
pub fn customdata_data_transfer_interp_normal_normals(
    dst: [f32; 3],
    sources: &[[f32; 3]],
    weights: &[f32],
    mix_factor: f32,
) -> [f32; 3] {
    let mut acc = [0.0f32; 3];
    for (i, s) in sources.iter().enumerate() {
        let w = weights.get(i).copied().unwrap_or(1.0);
        for k in 0..3 {
            acc[k] += s[k] * w;
        }
    }
    let len = (acc[0] * acc[0] + acc[1] * acc[1] + acc[2] * acc[2]).sqrt();
    if len <= f32::EPSILON {
        return dst;
    }
    let src = [acc[0] / len, acc[1] / len, acc[2] / len];
    let mut out = [0.0f32; 3];
    for k in 0..3 {
        out[k] = dst[k] + (src[k] - dst[k]) * mix_factor;
    }
    let l = (out[0] * out[0] + out[1] * out[1] + out[2] * out[2]).sqrt();
    if l > f32::EPSILON {
        for v in &mut out {
            *v /= l;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fake_types() {
        assert!(is_fake_type(CD_FAKE_UV));
        assert!(!is_fake_type(cd::PROP_FLOAT2));
        assert_eq!(CD_FAKE_MDEFORMVERT, 258);
    }
    #[test]
    fn float_mix_modes() {
        assert_eq!(data_transfer_interp_float_do(mix::TRANSFER, 0.0, 2.0, 0.5), 1.0);
        assert_eq!(data_transfer_interp_float_do(mix::ADD, 1.0, 2.0, 1.0), 3.0);
        assert_eq!(
            data_transfer_interp_float_do(mix::REPLACE_ABOVE_THRESHOLD, 0.2, 9.0, 0.5),
            0.2
        );
        assert_eq!(
            data_transfer_interp_float_do(mix::REPLACE_ABOVE_THRESHOLD, 0.8, 9.0, 0.5),
            9.0
        );
    }
    #[test]
    fn vgroup_mapping_creates() {
        let src = Object { name: "s".into(), defgroup_names: vec!["a".into(), "b".into()] };
        let mut dst = Object { name: "d".into(), defgroup_names: vec!["b".into()] };
        let mut map = Vec::new();
        assert!(data_transfer_layersmapping_vgroups(&mut map, 0, 1.0, true, &src, &mut dst));
        assert_eq!(map.len(), 2);
        assert_eq!(dst.defgroup_names.len(), 2);
    }
}
