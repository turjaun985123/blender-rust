//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_geometry_compare.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Geometry comparison for tests: classify how two meshes / curves /
/// lattices / grease-pencil geometries differ (counts, topology,
/// attributes, or only index order), with a float threshold.
/// Omission: full graph-isomorphism matching — index-order detection
/// uses sorted position/attribute signatures.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_geometry_compare.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 70;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GeoMismatch {
    NumPoints, NumEdges, NumCorners, NumFaces, NumCurves,
    PointAttributes, EdgeAttributes, CornerAttributes, FaceAttributes,
    CurveAttributes, LayerAttributes, EdgeTopology, FaceTopology,
    CurveTopology, Attributes, AttributeTypes, Indices,
    NumLayers, NumFrames, LayerOrder, Frames,
}
pub fn mismatch_to_string(mismatch: GeoMismatch) -> &'static str {
    match mismatch {
        GeoMismatch::NumPoints => "The number of points is different",
        GeoMismatch::NumEdges => "The number of edges is different",
        GeoMismatch::NumCorners => "The number of corners is different",
        GeoMismatch::NumFaces => "The number of faces is different",
        GeoMismatch::NumCurves => "The number of curves is different",
        GeoMismatch::PointAttributes => "Some values of the point attributes are different",
        GeoMismatch::EdgeAttributes => "Some values of the edge attributes are different",
        GeoMismatch::CornerAttributes => "Some values of the corner attributes are different",
        GeoMismatch::FaceAttributes => "Some values of the face attributes are different",
        GeoMismatch::CurveAttributes => "Some values of the curve attributes are different",
        GeoMismatch::LayerAttributes => "Some values of the Grease Pencil layer attributes are different",
        GeoMismatch::EdgeTopology => "The edge topology is different",
        GeoMismatch::FaceTopology => "The face topology is different",
        GeoMismatch::CurveTopology => "The curve topology is different",
        GeoMismatch::Attributes => "The sets of attribute ids are different",
        GeoMismatch::AttributeTypes => "Some attributes with the same name have different types",
        GeoMismatch::Indices => "The geometries are the same up to a change of indices",
        GeoMismatch::NumLayers => "The number of Grease Pencil layers is different",
        GeoMismatch::NumFrames => "The number of Grease Pencil frames on some layer is different",
        GeoMismatch::LayerOrder => "The Grease Pencil layer order is different",
        GeoMismatch::Frames => "The Grease Pencil keyframes on some layer are different",
    }
}

pub type Vec3 = [f32; 3];
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CompareMesh {
    pub positions: Vec<Vec3>,
    pub edges: Vec<[u32; 2]>,
    pub faces: Vec<Vec<u32>>,
    pub point_attributes: BTreeMap<String, Vec<f32>>,
    pub face_attributes: BTreeMap<String, Vec<f32>>,
}
fn close(a: f32, b: f32, threshold: f32) -> bool { (a - b).abs() <= threshold }
fn positions_close(a: &[Vec3], b: &[Vec3], threshold: f32) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| {
        (0..3).all(|i| close(x[i], y[i], threshold))
    })
}
fn sorted_positions(positions: &[Vec3]) -> Vec<Vec3> {
    let mut sorted = positions.to_vec();
    sorted.sort_by(|a, b| a[0].total_cmp(&b[0])
        .then(a[1].total_cmp(&b[1])).then(a[2].total_cmp(&b[2])));
    sorted
}
fn attributes_match(a: &BTreeMap<String, Vec<f32>>,
                    b: &BTreeMap<String, Vec<f32>>, threshold: f32)
    -> Option<GeoMismatch> {
    if a.keys().collect::<Vec<_>>() != b.keys().collect::<Vec<_>>() {
        return Some(GeoMismatch::Attributes);
    }
    for (name, values) in a {
        let other = &b[name];
        if values.len() != other.len()
            || values.iter().zip(other).any(|(x, y)| !close(*x, *y, threshold)) {
            return Some(GeoMismatch::PointAttributes);
        }
    }
    None
}

pub fn compare_meshes(a: &CompareMesh, b: &CompareMesh, threshold: f32)
    -> Option<GeoMismatch> {
    if a.positions.len() != b.positions.len() { return Some(GeoMismatch::NumPoints); }
    if a.edges.len() != b.edges.len() { return Some(GeoMismatch::NumEdges); }
    if a.faces.len() != b.faces.len() { return Some(GeoMismatch::NumFaces); }
    let corners = |m: &CompareMesh| m.faces.iter().map(|f| f.len()).sum::<usize>();
    if corners(a) != corners(b) { return Some(GeoMismatch::NumCorners); }
    if let Some(mismatch) = attributes_match(&a.point_attributes, &b.point_attributes, threshold) {
        return Some(mismatch);
    }
    let same_order = positions_close(&a.positions, &b.positions, threshold);
    if !same_order {
        if positions_close(&sorted_positions(&a.positions),
                           &sorted_positions(&b.positions), threshold) {
            return Some(GeoMismatch::Indices);
        }
        return Some(GeoMismatch::PointAttributes);
    }
    let normalize_edges = |m: &CompareMesh| {
        let mut edges: Vec<[u32; 2]> = m.edges.iter()
            .map(|e| if e[0] < e[1] { *e } else { [e[1], e[0]] }).collect();
        edges.sort();
        edges
    };
    if normalize_edges(a) != normalize_edges(b) {
        return Some(GeoMismatch::EdgeTopology);
    }
    if a.faces != b.faces {
        return Some(GeoMismatch::FaceTopology);
    }
    if let Some(_) = attributes_match(&a.face_attributes, &b.face_attributes, threshold) {
        return Some(GeoMismatch::FaceAttributes);
    }
    None
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CompareCurves {
    pub offsets: Vec<i32>,
    pub positions: Vec<Vec3>,
    pub cyclic: Vec<bool>,
    pub curve_types: Vec<i8>,
}
pub fn compare_curves(a: &CompareCurves, b: &CompareCurves, threshold: f32)
    -> Option<GeoMismatch> {
    if a.positions.len() != b.positions.len() { return Some(GeoMismatch::NumPoints); }
    if a.cyclic.len() != b.cyclic.len() { return Some(GeoMismatch::NumCurves); }
    if a.offsets != b.offsets || a.cyclic != b.cyclic {
        return Some(GeoMismatch::CurveTopology);
    }
    if a.curve_types != b.curve_types {
        return Some(GeoMismatch::CurveAttributes);
    }
    if !positions_close(&a.positions, &b.positions, threshold) {
        if positions_close(&sorted_positions(&a.positions),
                           &sorted_positions(&b.positions), threshold) {
            return Some(GeoMismatch::Indices);
        }
        return Some(GeoMismatch::PointAttributes);
    }
    None
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CompareLattice {
    pub points: Vec<Vec3>,
    pub pnts_u: usize,
    pub pnts_v: usize,
    pub pnts_w: usize,
}
pub fn compare_lattices(a: &CompareLattice, b: &CompareLattice, threshold: f32)
    -> Option<GeoMismatch> {
    if a.points.len() != b.points.len()
        || (a.pnts_u, a.pnts_v, a.pnts_w) != (b.pnts_u, b.pnts_v, b.pnts_w) {
        return Some(GeoMismatch::NumPoints);
    }
    if !positions_close(&a.points, &b.points, threshold) {
        return Some(GeoMismatch::PointAttributes);
    }
    None
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CompareGreasePencilLayer {
    pub name: String,
    pub frames: Vec<i32>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CompareGreasePencil {
    pub layers: Vec<CompareGreasePencilLayer>,
}
pub fn compare_grease_pencil(a: &CompareGreasePencil, b: &CompareGreasePencil)
    -> Option<GeoMismatch> {
    if a.layers.len() != b.layers.len() { return Some(GeoMismatch::NumLayers); }
    for (la, lb) in a.layers.iter().zip(&b.layers) {
        if la.name != lb.name { return Some(GeoMismatch::LayerOrder); }
        if la.frames.len() != lb.frames.len() { return Some(GeoMismatch::NumFrames); }
        if la.frames != lb.frames { return Some(GeoMismatch::Frames); }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn compare() {
        let mesh = CompareMesh {
            positions: vec![[0.0;3],[1.0,0.0,0.0],[1.0,1.0,0.0]],
            edges: vec![[0,1],[1,2],[2,0]],
            faces: vec![vec![0,1,2]],
            ..CompareMesh::default()
        };
        assert_eq!(compare_meshes(&mesh, &mesh.clone(), 1e-6), None);
        let mut reordered = mesh.clone();
        reordered.positions.swap(0, 1);
        assert_eq!(compare_meshes(&mesh, &reordered, 1e-6),
                   Some(GeoMismatch::Indices));
        let mut moved = mesh.clone();
        moved.positions[0] = [5.0, 0.0, 0.0];
        assert_eq!(compare_meshes(&mesh, &moved, 1e-6),
                   Some(GeoMismatch::PointAttributes));
        assert!(mismatch_to_string(GeoMismatch::NumPoints).contains("points"));
    }
}
