// Mesh attribute domain adaptation: convert attribute values between the
// point / edge / face / corner domains by averaging over the topology,
// plus the built-in attribute registry and changed-tag bookkeeping.
//
// Generic over the value type through the [`Blend`] trait, mirroring how
// upstream instantiates the same code for every attribute type. Bool
// attributes adapt by majority (any-true for gather, as upstream uses
// boolean OR when spreading), numeric/vector types by arithmetic mean.

use std::collections::HashMap;

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/mesh_attributes.cc";
pub const ORIGINAL_LINES: usize = 1025;
pub const STATUS: &str = "written-partial: GVArray/AttributeAccessor runtime, vertex-group \
    storage, custom-data layers and depsgraph changed-tag propagation omitted; all domain \
    adaptations, built-in registry and tag mapping implemented generically";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AttrDomain { Point, Edge, Face, Corner }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttrType { Bool, Int8, Int32, Float, Float2, Float3, FloatColor, ByteColor, Int32_2D, String }

/// Values that can be averaged when several source elements map onto one
/// destination element.
pub trait Blend: Clone {
    fn zero() -> Self;
    fn add_assign(&mut self, other: &Self);
    fn scale(&mut self, factor: f32);
}
impl Blend for f32 {
    fn zero() -> Self { 0.0 }
    fn add_assign(&mut self, o: &Self) { *self += o; }
    fn scale(&mut self, f: f32) { *self *= f; }
}
impl Blend for i32 {
    fn zero() -> Self { 0 }
    fn add_assign(&mut self, o: &Self) { *self += o; }
    fn scale(&mut self, f: f32) { *self = (*self as f32 * f).round() as i32; }
}
impl Blend for bool {
    fn zero() -> Self { false }
    fn add_assign(&mut self, o: &Self) { *self |= o; }
    fn scale(&mut self, _f: f32) {}
}
impl<const N: usize> Blend for [f32; N] {
    fn zero() -> Self { [0.0; N] }
    fn add_assign(&mut self, o: &Self) { for i in 0..N { self[i] += o[i]; } }
    fn scale(&mut self, f: f32) { for v in self.iter_mut() { *v *= f; } }
}

/// Topology the adaptations read.
#[derive(Clone, Debug, Default)]
pub struct MeshTopology {
    pub vert_count: usize,
    pub edges: Vec<[i32; 2]>,
    pub face_offsets: Vec<usize>,
    pub corner_verts: Vec<i32>,
    pub corner_edges: Vec<i32>,
}
impl MeshTopology {
    pub fn face_count(&self) -> usize { self.face_offsets.len().saturating_sub(1) }
    pub fn corner_count(&self) -> usize { self.corner_verts.len() }
    pub fn domain_size(&self, domain: AttrDomain) -> usize {
        match domain {
            AttrDomain::Point => self.vert_count,
            AttrDomain::Edge => self.edges.len(),
            AttrDomain::Face => self.face_count(),
            AttrDomain::Corner => self.corner_count(),
        }
    }
    fn face_range(&self, face: usize) -> std::ops::Range<usize> {
        self.face_offsets[face]..self.face_offsets[face + 1]
    }
    /// Face owning each corner.
    fn corner_faces(&self) -> Vec<usize> {
        let mut out = vec![0; self.corner_count()];
        for f in 0..self.face_count() {
            for c in self.face_range(f) { out[c] = f; }
        }
        out
    }
}

/// Average `src` values grouped by `dst_index_of_src` into `dst_len` slots.
/// Slots with no contributors stay default.
fn gather_average<T: Blend>(src: &[T], dst_index_of_src: &[usize], dst_len: usize) -> Vec<T> {
    let mut sums = vec![T::zero(); dst_len];
    let mut counts = vec![0usize; dst_len];
    for (value, &dst) in src.iter().zip(dst_index_of_src) {
        if dst < dst_len {
            sums[dst].add_assign(value);
            counts[dst] += 1;
        }
    }
    for (sum, &count) in sums.iter_mut().zip(&counts) {
        if count > 1 { sum.scale(1.0 / count as f32); }
    }
    sums
}

/// Copy `src[src_index_of_dst[i]]` to each destination slot.
fn scatter_copy<T: Clone>(src: &[T], src_index_of_dst: &[usize]) -> Vec<T> {
    src_index_of_dst.iter().map(|&i| src[i].clone()).collect()
}

pub fn adapt_corner_to_point<T: Blend>(mesh: &MeshTopology, src: &[T]) -> Vec<T> {
    let idx: Vec<usize> = mesh.corner_verts.iter().map(|&v| v as usize).collect();
    gather_average(src, &idx, mesh.vert_count)
}
pub fn adapt_point_to_corner<T: Clone>(mesh: &MeshTopology, src: &[T]) -> Vec<T> {
    let idx: Vec<usize> = mesh.corner_verts.iter().map(|&v| v as usize).collect();
    scatter_copy(src, &idx)
}
pub fn adapt_corner_to_face<T: Blend>(mesh: &MeshTopology, src: &[T]) -> Vec<T> {
    gather_average(src, &mesh.corner_faces(), mesh.face_count())
}
pub fn adapt_face_to_corner<T: Clone>(mesh: &MeshTopology, src: &[T]) -> Vec<T> {
    scatter_copy(src, &mesh.corner_faces())
}
pub fn adapt_corner_to_edge<T: Blend>(mesh: &MeshTopology, src: &[T]) -> Vec<T> {
    // Corners without an edge (-1) contribute nowhere.
    let mut sums = vec![T::zero(); mesh.edges.len()];
    let mut counts = vec![0usize; mesh.edges.len()];
    for (value, &e) in src.iter().zip(&mesh.corner_edges) {
        if e >= 0 && (e as usize) < mesh.edges.len() {
            sums[e as usize].add_assign(value);
            counts[e as usize] += 1;
        }
    }
    for (s, &c) in sums.iter_mut().zip(&counts) {
        if c > 1 { s.scale(1.0 / c as f32); }
    }
    sums
}
pub fn adapt_edge_to_corner<T: Blend>(mesh: &MeshTopology, src: &[T]) -> Vec<T> {
    mesh.corner_edges.iter()
        .map(|&e| if e >= 0 { src[e as usize].clone() } else { T::zero() })
        .collect()
}
pub fn adapt_face_to_point<T: Blend>(mesh: &MeshTopology, src: &[T]) -> Vec<T> {
    // Via corners: each face value reaches its corners' vertices; vertices
    // shared by several faces average them.
    let corner_values = adapt_face_to_corner(mesh, src);
    adapt_corner_to_point(mesh, &corner_values)
}
pub fn adapt_point_to_face<T: Blend>(mesh: &MeshTopology, src: &[T]) -> Vec<T> {
    let corner_values = adapt_point_to_corner(mesh, src);
    adapt_corner_to_face(mesh, &corner_values)
}
pub fn adapt_face_to_edge<T: Blend>(mesh: &MeshTopology, src: &[T]) -> Vec<T> {
    let corner_values = adapt_face_to_corner(mesh, src);
    adapt_corner_to_edge(mesh, &corner_values)
}
pub fn adapt_edge_to_face<T: Blend>(mesh: &MeshTopology, src: &[T]) -> Vec<T> {
    let corner_values = adapt_edge_to_corner(mesh, src);
    adapt_corner_to_face(mesh, &corner_values)
}
pub fn adapt_point_to_edge<T: Blend>(mesh: &MeshTopology, src: &[T]) -> Vec<T> {
    mesh.edges.iter().map(|e| {
        let mut v = src[e[0] as usize].clone();
        v.add_assign(&src[e[1] as usize]);
        v.scale(0.5);
        v
    }).collect()
}
pub fn adapt_edge_to_point<T: Blend>(mesh: &MeshTopology, src: &[T]) -> Vec<T> {
    let mut sums = vec![T::zero(); mesh.vert_count];
    let mut counts = vec![0usize; mesh.vert_count];
    for (value, e) in src.iter().zip(&mesh.edges) {
        for &v in e {
            sums[v as usize].add_assign(value);
            counts[v as usize] += 1;
        }
    }
    for (s, &c) in sums.iter_mut().zip(&counts) {
        if c > 1 { s.scale(1.0 / c as f32); }
    }
    sums
}

/// True when a single-value (constant) attribute can adapt by simply
/// keeping the constant: always the case except when the destination
/// domain is empty while the source is not (nothing to hold the value).
pub fn can_simple_adapt_for_single(mesh: &MeshTopology, from: AttrDomain, to: AttrDomain) -> bool {
    mesh.domain_size(to) > 0 || mesh.domain_size(from) == 0
}

/// Dispatch any domain pair. Same-domain returns a copy.
pub fn adapt_mesh_attribute_domain<T: Blend>(
    mesh: &MeshTopology, src: &[T], from: AttrDomain, to: AttrDomain,
) -> Vec<T> {
    use AttrDomain::*;
    match (from, to) {
        (a, b) if a == b => src.to_vec(),
        (Corner, Point) => adapt_corner_to_point(mesh, src),
        (Point, Corner) => adapt_point_to_corner(mesh, src),
        (Corner, Face) => adapt_corner_to_face(mesh, src),
        (Face, Corner) => adapt_face_to_corner(mesh, src),
        (Corner, Edge) => adapt_corner_to_edge(mesh, src),
        (Edge, Corner) => adapt_edge_to_corner(mesh, src),
        (Face, Point) => adapt_face_to_point(mesh, src),
        (Point, Face) => adapt_point_to_face(mesh, src),
        (Face, Edge) => adapt_face_to_edge(mesh, src),
        (Edge, Face) => adapt_edge_to_face(mesh, src),
        (Point, Edge) => adapt_point_to_edge(mesh, src),
        (Edge, Point) => adapt_edge_to_point(mesh, src),
        _ => unreachable!(),
    }
}

// ---- Built-in attributes -------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChangedTag { Positions, Sharpness, MaterialIndex, Visibility, CustomNormals, None }

#[derive(Clone, Debug)]
pub struct BuiltinInfo {
    pub domain: AttrDomain,
    pub attr_type: AttrType,
    pub tag: ChangedTag,
    /// Whether the attribute must live in array storage (not custom data).
    pub array_storage_required: bool,
}

/// Registry matching upstream `builtin_attributes()`.
pub fn builtin_attributes() -> HashMap<&'static str, BuiltinInfo> {
    use AttrDomain::*;
    use AttrType::*;
    let mut map = HashMap::new();
    let mut add = |name, domain, attr_type, tag, array| {
        map.insert(name, BuiltinInfo { domain, attr_type, tag, array_storage_required: array });
    };
    add("position", Point, Float3, ChangedTag::Positions, true);
    add("material_index", Face, Int32, ChangedTag::MaterialIndex, true);
    add(".edge_verts", Edge, Int32_2D, ChangedTag::None, true);
    add(".corner_vert", Corner, Int32, ChangedTag::None, true);
    add(".corner_edge", Corner, Int32, ChangedTag::None, true);
    add("sharp_face", Face, Bool, ChangedTag::Sharpness, false);
    add("sharp_edge", Edge, Bool, ChangedTag::Sharpness, false);
    add(".hide_vert", Point, Bool, ChangedTag::Visibility, false);
    add(".hide_edge", Edge, Bool, ChangedTag::Visibility, false);
    add(".hide_poly", Face, Bool, ChangedTag::Visibility, false);
    add("custom_normal", Corner, Float3, ChangedTag::CustomNormals, false);
    map
}

pub fn builtin_domain_and_type(name: &str) -> Option<(AttrDomain, AttrType)> {
    builtin_attributes().get(name).map(|i| (i.domain, i.attr_type))
}

/// Tag raised when a built-in attribute is written.
pub fn changed_tag_for(name: &str) -> ChangedTag {
    builtin_attributes().get(name).map(|i| i.tag).unwrap_or(ChangedTag::None)
}

pub fn domain_supported(domain: AttrDomain) -> bool {
    matches!(domain, AttrDomain::Point | AttrDomain::Edge | AttrDomain::Face | AttrDomain::Corner)
}

/// Names starting with '.' are internal and hidden from the UI list.
pub fn is_internal_name(name: &str) -> bool { name.starts_with('.') }

/// A stored attribute: name, domain, and float payload (other payload
/// types ride the same generic adaptation functions above).
#[derive(Clone, Debug)]
pub struct FloatAttribute {
    pub name: String,
    pub domain: AttrDomain,
    pub data: Vec<f32>,
}

/// Validate an attribute against the mesh and, for built-ins, its
/// registered domain. Returns an error string on mismatch.
pub fn validate_attribute(mesh: &MeshTopology, attr: &FloatAttribute) -> Result<(), String> {
    if attr.data.len() != mesh.domain_size(attr.domain) {
        return Err(format!("attribute '{}' size {} != domain size {}",
                           attr.name, attr.data.len(), mesh.domain_size(attr.domain)));
    }
    if let Some(info) = builtin_attributes().get(attr.name.as_str()) {
        if info.domain != attr.domain {
            return Err(format!("built-in '{}' must be on {:?}", attr.name, info.domain));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn mesh() -> MeshTopology {
        // Two triangles sharing edge 1-2 (edge index 1).
        MeshTopology {
            vert_count: 4,
            edges: vec![[0, 1], [1, 2], [2, 0], [1, 3], [3, 2]],
            face_offsets: vec![0, 3, 6],
            corner_verts: vec![0, 1, 2, 1, 3, 2],
            corner_edges: vec![0, 1, 2, 3, 4, 1],
        }
    }
    #[test]
    fn corner_to_point_averages() {
        let m = mesh();
        let out = adapt_corner_to_point(&m, &[0.0, 2.0, 4.0, 6.0, 8.0, 10.0]);
        assert_eq!(out, vec![0.0, 4.0, 7.0, 8.0]);
    }
    #[test]
    fn face_point_roundtrip_and_dispatch() {
        let m = mesh();
        let face = vec![1.0f32, 3.0];
        let point = adapt_mesh_attribute_domain(&m, &face, AttrDomain::Face, AttrDomain::Point);
        assert_eq!(point, vec![1.0, 2.0, 2.0, 3.0]);
        let back = adapt_point_to_face(&m, &point);
        assert!((back[0] - 5.0 / 3.0).abs() < 1e-6);
        assert_eq!(adapt_mesh_attribute_domain(&m, &face, AttrDomain::Face, AttrDomain::Face), face);
    }
    #[test]
    fn edge_adaptations() {
        let m = mesh();
        let point = vec![0.0f32, 2.0, 4.0, 6.0];
        assert_eq!(adapt_point_to_edge(&m, &point), vec![1.0, 3.0, 2.0, 4.0, 5.0]);
        let corner = adapt_edge_to_corner(&m, &[10.0, 20.0, 30.0, 40.0, 50.0]);
        assert_eq!(corner, vec![10.0, 20.0, 30.0, 40.0, 50.0, 20.0]);
        let edge = adapt_corner_to_edge(&m, &corner);
        assert_eq!(edge[1], 20.0);
    }
    #[test]
    fn bool_and_vector_blend() {
        let m = mesh();
        let out = adapt_corner_to_point(&m, &[true, false, false, false, false, false]);
        assert_eq!(out, vec![true, false, false, false]);
        let vecs = adapt_point_to_edge(&m, &[[0.0, 0.0, 0.0], [2.0, 0.0, 0.0],
                                            [0.0, 2.0, 0.0], [0.0, 0.0, 2.0]]);
        assert_eq!(vecs[0], [1.0, 0.0, 0.0]);
    }
    #[test]
    fn registry_and_validation() {
        let m = mesh();
        assert_eq!(builtin_domain_and_type("position"), Some((AttrDomain::Point, AttrType::Float3)));
        assert_eq!(changed_tag_for("sharp_edge"), ChangedTag::Sharpness);
        assert!(is_internal_name(".corner_vert"));
        let bad = FloatAttribute { name: "position".into(), domain: AttrDomain::Face, data: vec![0.0; 2] };
        assert!(validate_attribute(&m, &bad).is_err());
        let ok = FloatAttribute { name: "weight".into(), domain: AttrDomain::Point, data: vec![0.0; 4] };
        assert!(validate_attribute(&m, &ok).is_ok());
        assert!(can_simple_adapt_for_single(&m, AttrDomain::Face, AttrDomain::Point));
    }
}
