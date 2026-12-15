//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_data_transfer.h`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Data transfer between meshes (the Data Transfer modifier core):
//! mapping types, layer layout computation and nearest-element value
//! copying for vertex/edge/face/corner domains.
/// Omission: BVH nearest search (brute force here) and modifier stack.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_data_transfer.h";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 93;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

pub type Vec3 = [f32; 3];
fn dist2(a: Vec3, b: Vec3) -> f32 {
    (a[0]-b[0]).powi(2) + (a[1]-b[1]).powi(2) + (a[2]-b[2]).powi(2)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DataTransferDomain { Vertex, Edge, Face, Corner }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DataTransferMapping {
    NearestVertex, NearestEdgeVertex, NearestFaceVertex,
    EdgeInterpolated, FaceInterpolated, ProjectedFaceInterpolated,
    NearestFace, NearestEdge,
}
impl DataTransferMapping {
    pub fn domain(&self) -> DataTransferDomain {
        match self {
            Self::NearestVertex | Self::NearestEdgeVertex
                | Self::NearestFaceVertex => DataTransferDomain::Vertex,
            Self::EdgeInterpolated | Self::NearestEdge => DataTransferDomain::Edge,
            Self::FaceInterpolated | Self::ProjectedFaceInterpolated
                | Self::NearestFace => DataTransferDomain::Face,
        }
    }
}

/// One transferable data type (UVs, colors, vertex groups, custom...).
#[derive(Clone, Debug, PartialEq)]
pub struct DataTypeItem {
    pub name: String,
    pub domain: DataTransferDomain,
    pub layer_name: Option<String>,
    pub mix_mode: MixMode,
    pub mix_factor: f32,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MixMode { Replace, AboveThreshold, BelowThreshold, Mix, Add, Subtract, Multiply }

pub fn mix_value(dst: f32, src: f32, mode: MixMode, factor: f32) -> f32 {
    let mixed = match mode {
        MixMode::Replace => src,
        MixMode::Mix => dst + (src - dst) * factor,
        MixMode::Add => dst + src * factor,
        MixMode::Subtract => dst - src * factor,
        MixMode::Multiply => dst * (1.0 - factor + src * factor),
        MixMode::AboveThreshold => if src > factor { src } else { dst },
        MixMode::BelowThreshold => if src < factor { src } else { dst },
    };
    if mode == MixMode::Replace { dst + (mixed - dst) * factor } else { mixed }
}

/// Layout: group items by domain in transfer order (vertex, edge,
/// face, corner), returning (domain, item indices) runs.
pub fn data_transfer_layout(items: &[DataTypeItem])
    -> Vec<(DataTransferDomain, Vec<usize>)> {
    let mut out = Vec::new();
    for domain in [DataTransferDomain::Vertex, DataTransferDomain::Edge,
                   DataTransferDomain::Face, DataTransferDomain::Corner] {
        let indices: Vec<usize> = items.iter().enumerate()
            .filter(|(_, item)| item.domain == domain).map(|(i, _)| i).collect();
        if !indices.is_empty() { out.push((domain, indices)); }
    }
    out
}

/// Nearest source element for each destination position.
pub fn nearest_mapping(dst_positions: &[Vec3], src_positions: &[Vec3]) -> Vec<i32> {
    dst_positions.iter().map(|dst| {
        src_positions.iter().enumerate()
            .min_by(|a, b| dist2(*dst, *a.1).total_cmp(&dist2(*dst, *b.1)))
            .map(|(i, _)| i as i32).unwrap_or(-1)
    }).collect()
}

/// Transfer float values through a mapping with mix settings.
pub fn transfer_floats(dst: &mut [f32], src: &[f32], mapping: &[i32],
                       mode: MixMode, factor: f32) {
    for (i, src_index) in mapping.iter().enumerate() {
        if *src_index >= 0 {
            if let (Some(value), Some(slot)) =
                (src.get(*src_index as usize), dst.get_mut(i)) {
                *slot = mix_value(*slot, *value, mode, factor);
            }
        }
    }
}
pub fn transfer_vec3(dst: &mut [Vec3], src: &[Vec3], mapping: &[i32],
                     mode: MixMode, factor: f32) {
    for (i, src_index) in mapping.iter().enumerate() {
        if *src_index >= 0 {
            if let (Some(value), Some(slot)) =
                (src.get(*src_index as usize), dst.get_mut(i)) {
                for c in 0..3 { slot[c] = mix_value(slot[c], value[c], mode, factor); }
            }
        }
    }
}

/// Barycentric interpolation weights of a point in a triangle, for
/// face-interpolated mappings.
pub fn barycentric(p: Vec3, a: Vec3, b: Vec3, c: Vec3) -> [f32; 3] {
    let v0 = [b[0]-a[0], b[1]-a[1], b[2]-a[2]];
    let v1 = [c[0]-a[0], c[1]-a[1], c[2]-a[2]];
    let v2 = [p[0]-a[0], p[1]-a[1], p[2]-a[2]];
    let dot = |x: Vec3, y: Vec3| x[0]*y[0] + x[1]*y[1] + x[2]*y[2];
    let (d00, d01, d11) = (dot(v0, v0), dot(v0, v1), dot(v1, v1));
    let (d20, d21) = (dot(v2, v0), dot(v2, v1));
    let denom = d00 * d11 - d01 * d01;
    if denom.abs() < f32::EPSILON { return [1.0, 0.0, 0.0]; }
    let v = (d11 * d20 - d01 * d21) / denom;
    let w = (d00 * d21 - d01 * d20) / denom;
    [1.0 - v - w, v, w]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn transfer() {
        let mapping = nearest_mapping(&[[0.1,0.0,0.0],[9.0,0.0,0.0]],
                                      &[[0.0,0.0,0.0],[10.0,0.0,0.0]]);
        assert_eq!(mapping, vec![0, 1]);
        let mut dst = vec![0.0, 0.0];
        transfer_floats(&mut dst, &[2.0, 4.0], &mapping, MixMode::Replace, 0.5);
        assert_eq!(dst, vec![1.0, 2.0]);
        let bary = barycentric([0.25,0.25,0.0], [0.0,0.0,0.0], [1.0,0.0,0.0], [0.0,1.0,0.0]);
        assert!((bary[0] - 0.5).abs() < 1e-6);
        let items = vec![
            DataTypeItem { name: "uv".into(), domain: DataTransferDomain::Corner,
                           layer_name: None, mix_mode: MixMode::Replace, mix_factor: 1.0 },
            DataTypeItem { name: "vgroup".into(), domain: DataTransferDomain::Vertex,
                           layer_name: None, mix_mode: MixMode::Replace, mix_factor: 1.0 },
        ];
        assert_eq!(data_transfer_layout(&items)[0].0, DataTransferDomain::Vertex);
    }
}
