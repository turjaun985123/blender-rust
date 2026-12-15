//! Rust port of upstream Blender file `source/blender/blenkernel/intern/geometry_compare.cc` (commit 7d892b4e).
//! Self-contained: geometries are reduced to topology arrays plus named
//! attributes (per-element scalar components), which is all the comparison
//! algorithm reads. Attribute iteration order is insertion order.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/geometry_compare.cc";
pub const ORIGINAL_LINES: u32 = 1231;
pub const STATUS: &str = "written";
use std::collections::BTreeSet;
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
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
        GeoMismatch::PointAttributes =>
            "Some values of the point attributes are different",
        GeoMismatch::EdgeAttributes =>
            "Some values of the edge attributes are different",
        GeoMismatch::CornerAttributes =>
            "Some values of the corner attributes are different",
        GeoMismatch::FaceAttributes =>
            "Some values of the face attributes are different",
        GeoMismatch::CurveAttributes =>
            "Some values of the curve attributes are different",
        GeoMismatch::LayerAttributes =>
            "Some values of the layer attributes are different",
        GeoMismatch::EdgeTopology => "The edge topology is different",
        GeoMismatch::FaceTopology => "The face topology is different",
        GeoMismatch::CurveTopology => "The curve topology is different",
        GeoMismatch::Attributes => "The sets of attribute ids are different",
        GeoMismatch::AttributeTypes =>
            "Some attributes with the same name have different types",
        GeoMismatch::Indices =>
            "The geometries are the same up to a change of indices",
        GeoMismatch::NumLayers =>
            "The number of Grease Pencil layers is different",
        GeoMismatch::NumFrames =>
            "The number of Grease Pencil frames on some layer is different",
        GeoMismatch::LayerOrder => "The Grease Pencil layer order is different",
        GeoMismatch::Frames =>
            "The Grease Pencil keyframes on some layer are different",
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttrDomain { Point, Edge, Face, Corner, Curve, Instance, Layer }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttrType { Bool, Int8, Int16_2D, Int32, Int32_2D, ColorByte,
                    Float, Float2, Float3, Float4, ColorFloat, Quaternion,
                    Float4x4, String }
/// Per-element attribute values, already split into scalar components.
/// Integer-like types (bool/int/color-byte) are stored as i32.
#[derive(Clone, Debug, PartialEq)]
pub enum AttrValues { Float(Vec<Vec<f32>>), Int(Vec<Vec<i32>>), String(Vec<String>) }
#[derive(Clone, Debug, PartialEq)]
pub struct Attribute { pub name: String, pub domain: AttrDomain,
                       pub ty: AttrType, pub values: AttrValues }
impl Attribute {
    pub fn float3(name: &str, domain: AttrDomain, values: Vec<[f32; 3]>) -> Self {
        Self { name: name.into(), domain, ty: AttrType::Float3,
               values: AttrValues::Float(values.iter().map(|v| v.to_vec()).collect()) } }
    pub fn int(name: &str, domain: AttrDomain, values: Vec<i32>) -> Self {
        Self { name: name.into(), domain, ty: AttrType::Int32,
               values: AttrValues::Int(values.iter().map(|v| vec![*v]).collect()) } }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MeshView {
    pub verts_num: usize, pub edges_num: usize,
    pub corners_num: usize, pub faces_num: usize,
    pub edges: Vec<[i32; 2]>, pub corner_verts: Vec<i32>,
    pub corner_edges: Vec<i32>, pub face_offsets: Vec<i32>,
    pub attributes: Vec<Attribute>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CurvesView {
    pub points_num: usize, pub curves_num: usize,
    pub offsets: Vec<i32>, pub attributes: Vec<Attribute>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LatticeView { pub pntsu: i32, pub pntsv: i32, pub pntsw: i32,
                         pub positions: Vec<[f32; 3]> }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GreasePencilLayerView {
    pub name: String,
    /// (frame key, drawing) pairs; keys need not be sorted on input.
    pub frames: Vec<(i32, Option<CurvesView>)>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GreasePencilView { pub layers: Vec<GreasePencilLayerView>,
                              pub attributes: Vec<Attribute> }

/// Sorting state for one domain of two geometries being matched up.
#[derive(Clone, Debug, PartialEq)]
pub struct IndexMapping {
    pub from_sorted1: Vec<i32>, pub from_sorted2: Vec<i32>,
    pub to_sorted1: Vec<i32>, pub to_sorted2: Vec<i32>,
    pub set_ids: Vec<i32>, pub set_sizes: Vec<i32>,
}
impl IndexMapping {
    pub fn new(domain_size: usize) -> Self {
        let identity: Vec<i32> = (0..domain_size as i32).collect();
        Self { from_sorted1: identity.clone(), from_sorted2: identity.clone(),
               to_sorted1: identity.clone(), to_sorted2: identity,
               set_ids: vec![0; domain_size],
               set_sizes: vec![domain_size as i32; domain_size] } }
    pub fn recalculate_inverse_maps(&mut self) {
        for (i, &m) in self.from_sorted1.iter().enumerate() {
            self.to_sorted1[m as usize] = i as i32; }
        for (i, &m) in self.from_sorted2.iter().enumerate() {
            self.to_sorted2[m as usize] = i as i32; } }
}
fn sort_indices<T: Copy>(indices: &mut [i32], values: &[T],
                         cmp: impl Fn(T, T) -> std::cmp::Ordering) {
    indices.sort_by(|&a, &b| cmp(values[a as usize], values[b as usize]));
}
fn sort_indices_with_id_maps(indices: &mut [i32], values: &[i32],
                             values_to_sorted: &[i32], set_ids: &[i32]) {
    indices.sort_by_key(|&i| set_ids[values_to_sorted[values[i as usize] as usize] as usize]);
}
fn sort_per_set<T: Copy>(set_sizes: &[i32], sorted1: &mut [i32], sorted2: &mut [i32],
                         values1: &[T], values2: &[T],
                         cmp: impl Fn(T, T) -> std::cmp::Ordering + Copy) {
    let mut i = 0;
    while i < set_sizes.len() {
        let set_size = set_sizes[i] as usize;
        if set_size > 1 {
            sort_indices(&mut sorted1[i..i + set_size], values1, cmp);
            sort_indices(&mut sorted2[i..i + set_size], values2, cmp);
        }
        i += set_size.max(1);
    }
}
#[allow(clippy::too_many_arguments)]
fn sort_per_set_with_id_maps(set_sizes: &[i32], values1: &[i32], values2: &[i32],
    values1_to_sorted: &[i32], values2_to_sorted: &[i32], value_set_ids: &[i32],
    sorted1: &mut [i32], sorted2: &mut [i32]) {
    let mut i = 0;
    while i < sorted1.len() {
        let set_size = set_sizes[i] as usize;
        if set_size > 1 {
            sort_indices_with_id_maps(&mut sorted1[i..i + set_size], values1,
                                      values1_to_sorted, value_set_ids);
            sort_indices_with_id_maps(&mut sorted2[i..i + set_size], values2,
                                      values2_to_sorted, value_set_ids);
        }
        i += set_size.max(1);
    }
}
/// Relative-threshold float difference (`compare_threshold_relative`).
pub fn values_different_float(value1: f32, value2: f32, threshold: f32) -> bool {
    let abs_diff = (value1 - value2).abs();
    if value2.abs() < 1.0 { abs_diff > threshold }
    else { abs_diff > threshold * value2.abs() }
}
/// Split sets by sorted values; false when the two sides do not line up.
/// `different(a, b, threshold)` decides value inequality.
fn update_set_ids<T: Copy>(set_ids: &mut [i32], values1: &[T], values2: &[T],
    sorted_to_values1: &[i32], sorted_to_values2: &[i32], threshold: f32,
    different: impl Fn(T, T, f32) -> bool) -> bool {
    let value_threshold = 5.0 * threshold; // sorting slack, as upstream
    if set_ids.is_empty() { return true; }
    let mut previous = values1[0];
    let mut set_id = 0i32;
    for i in 0..values1.len() {
        let value1 = values1[sorted_to_values1[i] as usize];
        let value2 = values2[sorted_to_values2[i] as usize];
        if different(value1, value2, value_threshold) { return false; }
        if (different(previous, value1, value_threshold)
            && different(previous, value2, value_threshold))
            || set_ids[i] == i as i32 {
            set_id = i as i32;
            previous = value1;
        }
        set_ids[i] = set_id;
    }
    true
}
#[allow(clippy::too_many_arguments)]
fn update_set_ids_with_id_maps(set_ids: &mut [i32], domain_to_values1: &[i32],
    domain_to_values2: &[i32], values1_to_sorted: &[i32], values2_to_sorted: &[i32],
    value_set_ids: &[i32], sorted_to_domain1: &[i32], sorted_to_domain2: &[i32]) -> bool {
    if set_ids.is_empty() { return true; }
    let value_id = |domain_to_values: &[i32], to_sorted: &[i32], sorted: &[i32], i: usize| {
        value_set_ids[to_sorted[domain_to_values[sorted[i] as usize] as usize] as usize] };
    let mut previous = value_id(domain_to_values1, values1_to_sorted, sorted_to_domain1, 0);
    let mut set_id = 0i32;
    for i in 0..sorted_to_domain1.len() {
        let id1 = value_id(domain_to_values1, values1_to_sorted, sorted_to_domain1, i);
        let id2 = value_id(domain_to_values2, values2_to_sorted, sorted_to_domain2, i);
        if id1 != id2 { return false; }
        if id1 != previous || set_ids[i] == i as i32 {
            set_id = i as i32;
            previous = id1;
        }
        set_ids[i] = set_id;
    }
    true
}
fn update_set_sizes(set_ids: &[i32], set_sizes: &mut [i32]) {
    let mut i = set_ids.len() as i32 - 1;
    while i >= 0 {
        let set_size = i - set_ids[i as usize] + 1;
        for k in (i - set_size + 1)..=i { set_sizes[k as usize] = set_size; }
        i -= set_size;
    }
}
type OrderedEdge = (i32, i32);
fn edges_from_vert_sets(edges: &[[i32; 2]], verts_to_sorted: &[i32],
                        vert_set_ids: &[i32]) -> Vec<OrderedEdge> {
    edges.iter().map(|e| {
        let a = vert_set_ids[verts_to_sorted[e[0] as usize] as usize];
        let b = vert_set_ids[verts_to_sorted[e[1] as usize] as usize];
        if a <= b { (a, b) } else { (b, a) } }).collect()
}
fn sort_edges(edges1: &[[i32; 2]], edges2: &[[i32; 2]],
              verts: &IndexMapping, edges: &mut IndexMapping) -> bool {
    let ordered1 = edges_from_vert_sets(edges1, &verts.to_sorted1, &verts.set_ids);
    let ordered2 = edges_from_vert_sets(edges2, &verts.to_sorted2, &verts.set_ids);
    sort_per_set(&edges.set_sizes.clone(), &mut edges.from_sorted1,
                 &mut edges.from_sorted2, &ordered1, &ordered2, |a, b| a.cmp(&b));
    let matched = update_set_ids(&mut edges.set_ids, &ordered1, &ordered2,
        &edges.from_sorted1.clone(), &edges.from_sorted2.clone(), 0.0,
        |a, b, _| a != b);
    if !matched { return false; }
    update_set_sizes(&edges.set_ids.clone(), &mut edges.set_sizes);
    true
}
fn sort_corners_based_on_domain(corner_domain1: &[i32], corner_domain2: &[i32],
                                domain: &IndexMapping,
                                corners: &mut IndexMapping) -> bool {
    sort_per_set_with_id_maps(&corners.set_sizes.clone(), corner_domain1, corner_domain2,
        &domain.to_sorted1, &domain.to_sorted2, &domain.set_ids,
        &mut corners.from_sorted1, &mut corners.from_sorted2);
    let line_up = update_set_ids_with_id_maps(&mut corners.set_ids,
        corner_domain1, corner_domain2, &domain.to_sorted1, &domain.to_sorted2,
        &domain.set_ids, &corners.from_sorted1.clone(), &corners.from_sorted2.clone());
    if !line_up { return false; }
    update_set_sizes(&corners.set_ids.clone(), &mut corners.set_sizes);
    true
}
fn calc_smallest_corner_ids(face_offsets: &[i32], corners_to_sorted: &[i32],
                            corner_set_ids: &[i32], faces_num: usize) -> Vec<i32> {
    (0..faces_num).map(|f| {
        let (s, e) = (face_offsets[f] as usize, face_offsets[f + 1] as usize);
        (s..e).map(|c| corner_set_ids[corners_to_sorted[c] as usize])
            .min().unwrap_or(0) }).collect()
}
fn sort_faces_based_on_corners(corners: &IndexMapping, face_offsets1: &[i32],
                               face_offsets2: &[i32],
                               faces: &mut IndexMapping) -> bool {
    let smallest1 = calc_smallest_corner_ids(face_offsets1, &corners.to_sorted1,
                                             &corners.set_ids, faces.from_sorted1.len());
    let smallest2 = calc_smallest_corner_ids(face_offsets2, &corners.to_sorted2,
                                             &corners.set_ids, faces.from_sorted2.len());
    sort_per_set(&faces.set_sizes.clone(), &mut faces.from_sorted1,
                 &mut faces.from_sorted2, &smallest1, &smallest2, |a, b| a.cmp(&b));
    let line_up = update_set_ids(&mut faces.set_ids, &smallest1, &smallest2,
        &faces.from_sorted1.clone(), &faces.from_sorted2.clone(), 0.0,
        |a, b, _| a != b);
    if !line_up { return false; }
    update_set_sizes(&faces.set_ids.clone(), &mut faces.set_sizes);
    true
}
/// Anonymous attributes and UV selection/pin layers are ignored upstream.
pub fn ignored_attribute(name: &str) -> bool {
    name.starts_with(".anonymous") || name.starts_with(".pn.")
        || matches!(name, ".uv_select_vert" | ".uv_select_edge" | ".uv_select_face")
}
fn attribute_names(attributes: &[Attribute]) -> BTreeSet<&str> {
    attributes.iter().map(|a| a.name.as_str())
        .filter(|n| !ignored_attribute(n)).collect()
}
pub fn verify_attributes_compatible(attributes1: &[Attribute],
                                    attributes2: &[Attribute])
    -> Option<GeoMismatch> {
    let names1 = attribute_names(attributes1);
    let names2 = attribute_names(attributes2);
    if names1 != names2 { return Some(GeoMismatch::Attributes); }
    for name in &names1 {
        let r1 = attributes1.iter().find(|a| &a.name == name);
        let r2 = attributes2.iter().find(|a| &a.name == name);
        if let (Some(r1), Some(r2)) = (r1, r2) {
            if r1.domain != r2.domain || r1.ty != r2.ty {
                return Some(GeoMismatch::AttributeTypes); } }
    }
    None
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AttributeComponents { pub is_float: bool, pub num: usize }
pub fn get_attribute_components(ty: AttrType) -> Option<AttributeComponents> {
    let (is_float, num) = match ty {
        AttrType::Bool | AttrType::Int8 | AttrType::Int32 => (false, 1),
        AttrType::Int16_2D | AttrType::Int32_2D => (false, 2),
        AttrType::ColorByte => (false, 4),
        AttrType::Float => (true, 1),
        AttrType::Float2 => (true, 2),
        AttrType::Float3 => (true, 3),
        AttrType::Float4 | AttrType::ColorFloat | AttrType::Quaternion => (true, 4),
        AttrType::Float4x4 => (true, 16),
        AttrType::String => return None,
    };
    Some(AttributeComponents { is_float, num })
}
fn gather_float_component(values: &[Vec<f32>], component: usize) -> Vec<f32> {
    values.iter().map(|v| v.get(component).copied().unwrap_or(0.0)).collect() }
fn gather_int_component(values: &[Vec<i32>], component: usize) -> Vec<i32> {
    values.iter().map(|v| v.get(component).copied().unwrap_or(0)).collect() }
fn sort_using_float_values(values1: &[f32], values2: &[f32], threshold: f32,
                           maps: &mut IndexMapping) -> bool {
    sort_per_set(&maps.set_sizes.clone(), &mut maps.from_sorted1,
                 &mut maps.from_sorted2, values1, values2,
                 |a, b| a.partial_cmp(&b).unwrap_or(std::cmp::Ordering::Equal));
    if !update_set_ids(&mut maps.set_ids, values1, values2,
                       &maps.from_sorted1.clone(), &maps.from_sorted2.clone(),
                       threshold, values_different_float) { return false; }
    update_set_sizes(&maps.set_ids.clone(), &mut maps.set_sizes);
    true
}
fn sort_using_int_values(values1: &[i32], values2: &[i32],
                         maps: &mut IndexMapping) -> bool {
    sort_per_set(&maps.set_sizes.clone(), &mut maps.from_sorted1,
                 &mut maps.from_sorted2, values1, values2, |a, b| a.cmp(&b));
    if !update_set_ids(&mut maps.set_ids, values1, values2,
                       &maps.from_sorted1.clone(), &maps.from_sorted2.clone(),
                       0.0, |a, b, _| a != b) { return false; }
    update_set_sizes(&maps.set_ids.clone(), &mut maps.set_sizes);
    true
}
fn attribute_mismatch_for_domain(domain: AttrDomain) -> GeoMismatch {
    match domain {
        AttrDomain::Point => GeoMismatch::PointAttributes,
        AttrDomain::Edge => GeoMismatch::EdgeAttributes,
        AttrDomain::Corner => GeoMismatch::CornerAttributes,
        AttrDomain::Face => GeoMismatch::FaceAttributes,
        AttrDomain::Curve => GeoMismatch::CurveAttributes,
        AttrDomain::Layer => GeoMismatch::LayerAttributes,
        _ => GeoMismatch::Attributes,
    }
}
fn sort_domain_using_attributes(attributes1: &[Attribute], attributes2: &[Attribute],
    domain: AttrDomain, excluded: &[&str], maps: &mut IndexMapping,
    threshold: f32) -> Option<GeoMismatch> {
    for attr1 in attributes1 {
        if excluded.contains(&attr1.name.as_str()) || ignored_attribute(&attr1.name) {
            continue; }
        if attr1.domain != domain { continue; }
        let Some(components) = get_attribute_components(attr1.ty) else { continue };
        let Some(attr2) = attributes2.iter().find(|a| a.name == attr1.name)
            else { continue };
        // One sort pass per scalar component, recomputing set ids each time.
        let ok = match (&attr1.values, &attr2.values) {
            (AttrValues::Float(v1), AttrValues::Float(v2)) => {
                (0..components.num).all(|c| sort_using_float_values(
                    &gather_float_component(v1, c), &gather_float_component(v2, c),
                    threshold, maps)) }
            (AttrValues::Int(v1), AttrValues::Int(v2)) => {
                (0..components.num).all(|c| sort_using_int_values(
                    &gather_int_component(v1, c), &gather_int_component(v2, c), maps)) }
            _ => true,
        };
        if !ok { return Some(attribute_mismatch_for_domain(domain)); }
    }
    None
}
/// Break remaining indistinguishable sets by picking a match, preferring
/// the same unsorted index.
fn make_set_sizes_one(indices: &mut IndexMapping) {
    for sorted_i in 0..indices.set_sizes.len() {
        if indices.set_sizes[sorted_i] == 1 { continue; }
        let set_start = indices.set_ids[sorted_i] as usize;
        let set_size = indices.set_sizes[sorted_i] as usize;
        let mut matched = sorted_i;
        for other in set_start..set_start + set_size {
            if indices.from_sorted1[sorted_i] == indices.from_sorted2[other] {
                matched = other; break; } }
        indices.from_sorted2.swap(sorted_i, matched);
        for other in set_start..set_start + set_size {
            indices.set_ids[other] = sorted_i as i32 + 1;
            indices.set_sizes[other] -= 1; }
        indices.set_ids[sorted_i] = sorted_i as i32;
        indices.set_sizes[sorted_i] = 1;
    }
}
fn all_set_sizes_one(set_sizes: &[i32]) -> bool {
    set_sizes.iter().all(|&s| s == 1) }
fn vert_to_edge_map(edges: &[[i32; 2]], verts_num: usize) -> Vec<Vec<i32>> {
    let mut map = vec![Vec::new(); verts_num];
    for (i, e) in edges.iter().enumerate() {
        if (e[0] as usize) < verts_num { map[e[0] as usize].push(i as i32); }
        if (e[1] as usize) < verts_num { map[e[1] as usize].push(i as i32); } }
    map
}
fn construct_vert_mapping(mesh1: &MeshView, mesh2: &MeshView,
                          verts: &mut IndexMapping, edges: &IndexMapping)
    -> Option<GeoMismatch> {
    if all_set_sizes_one(&verts.set_sizes) { return None; }
    let map1 = vert_to_edge_map(&mesh1.edges, mesh1.verts_num);
    let map2 = vert_to_edge_map(&mesh2.edges, mesh2.verts_num);
    for sorted_i in 0..verts.from_sorted1.len() {
        if verts.set_sizes[sorted_i] == 1 { continue; }
        let vert1 = verts.from_sorted1[sorted_i] as usize;
        let edges1 = &map1[vert1];
        let mut matching: Vec<usize> = Vec::new();
        for index_in_set in 0..verts.set_sizes[sorted_i] as usize {
            let vert2 = verts.from_sorted2
                [verts.set_ids[sorted_i] as usize + index_in_set] as usize;
            let edges2 = &map2[vert2];
            if edges1.len() != edges2.len() { continue; }
            let vert_matches = edges1.iter().all(|&e1| edges2.iter().any(|&e2|
                edges.set_ids[edges.to_sorted1[e1 as usize] as usize]
                    == edges.set_ids[edges.to_sorted2[e2 as usize] as usize]));
            if vert_matches { matching.push(index_in_set); }
        }
        if matching.is_empty() { return Some(GeoMismatch::EdgeTopology); }
        let mut index_in_set = matching[0];
        for &other in &matching {
            let other_sorted = verts.set_ids[sorted_i] as usize + other;
            if verts.from_sorted1[sorted_i] == verts.from_sorted2[other_sorted] {
                index_in_set = other; break; } }
        let set_start = verts.set_ids[sorted_i] as usize;
        let set_size = verts.set_sizes[sorted_i] as usize;
        verts.from_sorted2.swap(sorted_i, set_start + index_in_set);
        for other in set_start..set_start + set_size {
            verts.set_ids[other] = sorted_i as i32 + 1;
            verts.set_sizes[other] -= 1; }
        verts.set_ids[sorted_i] = sorted_i as i32;
        verts.set_sizes[sorted_i] = 1;
    }
    verts.recalculate_inverse_maps();
    None
}
pub fn compare_meshes(mesh1: &MeshView, mesh2: &MeshView, threshold: f32)
    -> Option<GeoMismatch> {
    if mesh1.verts_num != mesh2.verts_num { return Some(GeoMismatch::NumPoints); }
    if mesh1.edges_num != mesh2.edges_num { return Some(GeoMismatch::NumEdges); }
    if mesh1.corners_num != mesh2.corners_num { return Some(GeoMismatch::NumCorners); }
    if mesh1.faces_num != mesh2.faces_num { return Some(GeoMismatch::NumFaces); }
    if let Some(m) = verify_attributes_compatible(&mesh1.attributes, &mesh2.attributes) {
        return Some(m); }
    let mut verts = IndexMapping::new(mesh1.verts_num);
    if let Some(m) = sort_domain_using_attributes(&mesh1.attributes, &mesh2.attributes,
        AttrDomain::Point, &[], &mut verts, threshold) { return Some(m); }
    verts.recalculate_inverse_maps();
    let mut edges = IndexMapping::new(mesh1.edges_num);
    if !sort_edges(&mesh1.edges, &mesh2.edges, &verts, &mut edges) {
        return Some(GeoMismatch::EdgeTopology); }
    if let Some(m) = sort_domain_using_attributes(&mesh1.attributes, &mesh2.attributes,
        AttrDomain::Edge, &[".edge_verts"], &mut edges, threshold) { return Some(m); }
    edges.recalculate_inverse_maps();
    let mut corners = IndexMapping::new(mesh1.corners_num);
    if !sort_corners_based_on_domain(&mesh1.corner_verts, &mesh2.corner_verts,
                                     &verts, &mut corners) {
        return Some(GeoMismatch::FaceTopology); }
    if !sort_corners_based_on_domain(&mesh1.corner_edges, &mesh2.corner_edges,
                                     &edges, &mut corners) {
        return Some(GeoMismatch::FaceTopology); }
    if let Some(m) = sort_domain_using_attributes(&mesh1.attributes, &mesh2.attributes,
        AttrDomain::Corner, &[".corner_vert", ".corner_edge"], &mut corners,
        threshold) { return Some(m); }
    corners.recalculate_inverse_maps();
    let mut faces = IndexMapping::new(mesh1.faces_num);
    if !sort_faces_based_on_corners(&corners, &mesh1.face_offsets,
                                    &mesh2.face_offsets, &mut faces) {
        return Some(GeoMismatch::FaceTopology); }
    if let Some(m) = sort_domain_using_attributes(&mesh1.attributes, &mesh2.attributes,
        AttrDomain::Face, &[], &mut faces, threshold) { return Some(m); }
    if let Some(m) = construct_vert_mapping(mesh1, mesh2, &mut verts, &edges) {
        return Some(m); }
    // Double-check topology against the vertex mapping.
    if !sort_edges(&mesh1.edges, &mesh2.edges, &verts, &mut edges) {
        return Some(GeoMismatch::EdgeTopology); }
    make_set_sizes_one(&mut edges);
    edges.recalculate_inverse_maps();
    if !sort_corners_based_on_domain(&mesh1.corner_verts, &mesh2.corner_verts,
                                     &verts, &mut corners) {
        return Some(GeoMismatch::FaceTopology); }
    if !sort_corners_based_on_domain(&mesh1.corner_edges, &mesh2.corner_edges,
                                     &edges, &mut corners) {
        return Some(GeoMismatch::FaceTopology); }
    make_set_sizes_one(&mut corners);
    corners.recalculate_inverse_maps();
    if !sort_faces_based_on_corners(&corners, &mesh1.face_offsets,
                                    &mesh2.face_offsets, &mut faces) {
        return Some(GeoMismatch::FaceTopology); }
    make_set_sizes_one(&mut faces);
    // Isomorphic; equal only if indices also agree (edges exempt upstream).
    for maps in [&verts, &corners, &faces] {
        if maps.from_sorted1 != maps.from_sorted2 {
            return Some(GeoMismatch::Indices); } }
    None
}
fn sort_curves(offsets1: &[i32], offsets2: &[i32],
               curves: &mut IndexMapping) -> bool {
    let counts = |offsets: &[i32]| -> Vec<i32> {
        offsets.windows(2).map(|w| w[1] - w[0]).collect() };
    let (counts1, counts2) = (counts(offsets1), counts(offsets2));
    sort_per_set(&curves.set_sizes.clone(), &mut curves.from_sorted1,
                 &mut curves.from_sorted2, &counts1, &counts2, |a, b| a.cmp(&b));
    let matched = update_set_ids(&mut curves.set_ids, &counts1, &counts2,
        &curves.from_sorted1.clone(), &curves.from_sorted2.clone(), 0.0,
        |a, b, _| a != b);
    if !matched { return false; }
    update_set_sizes(&curves.set_ids.clone(), &mut curves.set_sizes);
    true
}
pub fn compare_curves(curves1: &CurvesView, curves2: &CurvesView, threshold: f32)
    -> Option<GeoMismatch> {
    if curves1.points_num != curves2.points_num {
        return Some(GeoMismatch::NumPoints); }
    if curves1.curves_num != curves2.curves_num {
        return Some(GeoMismatch::NumCurves); }
    if let Some(m) = verify_attributes_compatible(&curves1.attributes,
                                                  &curves2.attributes) {
        return Some(m); }
    let mut points = IndexMapping::new(curves1.points_num);
    if let Some(m) = sort_domain_using_attributes(&curves1.attributes,
        &curves2.attributes, AttrDomain::Point, &[], &mut points, threshold) {
        return Some(m); }
    let mut curves = IndexMapping::new(curves1.curves_num);
    if !sort_curves(&curves1.offsets, &curves2.offsets, &mut curves) {
        return Some(GeoMismatch::CurveTopology); }
    if let Some(m) = sort_domain_using_attributes(&curves1.attributes,
        &curves2.attributes, AttrDomain::Curve, &[], &mut curves, threshold) {
        return Some(m); }
    if points.from_sorted1 != points.from_sorted2
        || curves.from_sorted1 != curves.from_sorted2 {
        return Some(GeoMismatch::Indices); }
    None
}
pub fn compare_lattices(lattice1: &LatticeView, lattice2: &LatticeView,
                        threshold: f32) -> Option<GeoMismatch> {
    if lattice1.pntsu != lattice2.pntsu || lattice1.pntsv != lattice2.pntsv
        || lattice1.pntsw != lattice2.pntsw {
        return Some(GeoMismatch::NumPoints); }
    let num_points = (lattice1.pntsu * lattice1.pntsv * lattice1.pntsw).max(0) as usize;
    for i in 0..num_points {
        let (Some(co1), Some(co2)) = (lattice1.positions.get(i),
                                      lattice2.positions.get(i)) else { continue };
        for component in 0..3 {
            if values_different_float(co1[component], co2[component], threshold) {
                return Some(GeoMismatch::PointAttributes); } }
    }
    None
}
fn compare_grease_pencil_layer(gp1: &GreasePencilView, gp2: &GreasePencilView,
    layer1: &GreasePencilLayerView, layer2: &GreasePencilLayerView,
    threshold: f32) -> Option<GeoMismatch> {
    let _ = (gp1, gp2);
    if layer1.name != layer2.name { return Some(GeoMismatch::LayerOrder); }
    if layer1.frames.len() != layer2.frames.len() {
        return Some(GeoMismatch::NumFrames); }
    let mut keys1: Vec<i32> = layer1.frames.iter().map(|f| f.0).collect();
    let mut keys2: Vec<i32> = layer2.frames.iter().map(|f| f.0).collect();
    keys1.sort_unstable(); keys2.sort_unstable();
    if keys1 != keys2 { return Some(GeoMismatch::Frames); }
    for (key, frame1) in &layer1.frames {
        let frame2 = layer2.frames.iter().find(|f| f.0 == *key)
            .map(|f| &f.1);
        match (frame1, frame2) {
            (None, Some(None)) | (None, None) => continue,
            (Some(drawing1), Some(Some(drawing2))) => {
                if let Some(m) = compare_curves(drawing1, drawing2, threshold) {
                    return Some(m); } }
            _ => return Some(GeoMismatch::Frames),
        }
    }
    None
}
pub fn compare_grease_pencil(gp1: &GreasePencilView, gp2: &GreasePencilView,
                             threshold: f32) -> Option<GeoMismatch> {
    if gp1.layers.len() != gp2.layers.len() {
        return Some(GeoMismatch::NumLayers); }
    if let Some(m) = verify_attributes_compatible(&gp1.attributes, &gp2.attributes) {
        return Some(m); }
    let mut layers = IndexMapping::new(gp1.layers.len());
    if let Some(m) = sort_domain_using_attributes(&gp1.attributes, &gp2.attributes,
        AttrDomain::Layer, &[], &mut layers, threshold) { return Some(m); }
    if layers.from_sorted1 != layers.from_sorted2 {
        return Some(GeoMismatch::LayerOrder); }
    for i in 0..gp1.layers.len() {
        if let Some(m) = compare_grease_pencil_layer(
            gp1, gp2, &gp1.layers[i], &gp2.layers[i], threshold) {
            return Some(m); } }
    None
}
#[cfg(test)] mod tests { use super::*;
    fn tri(positions: Vec<[f32; 3]>) -> MeshView { MeshView {
        verts_num: 3, edges_num: 3, corners_num: 3, faces_num: 1,
        edges: vec![[0, 1], [1, 2], [2, 0]], corner_verts: vec![0, 1, 2],
        corner_edges: vec![0, 1, 2], face_offsets: vec![0, 3],
        attributes: vec![Attribute::float3("position", AttrDomain::Point, positions)] } }
    #[test] fn mesh_compare() {
        let a = tri(vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]]);
        assert_eq!(compare_meshes(&a, &a.clone(), 1e-5), None);
        let moved = tri(vec![[0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [0.0, 1.0, 0.0]]);
        assert_eq!(compare_meshes(&a, &moved, 1e-5),
                   Some(GeoMismatch::PointAttributes));
        assert_eq!(mismatch_to_string(GeoMismatch::Indices),
                   "The geometries are the same up to a change of indices");
        assert!(ignored_attribute(".uv_select_vert"));
        assert_eq!(get_attribute_components(AttrType::String), None); }
    #[test] fn curves_lattice_grease() {
        let curves = CurvesView { points_num: 2, curves_num: 1,
            offsets: vec![0, 2], attributes: vec![Attribute::float3(
                "position", AttrDomain::Point,
                vec![[0.0; 3], [1.0, 0.0, 0.0]])] };
        assert_eq!(compare_curves(&curves, &curves.clone(), 1e-5), None);
        let lattice = LatticeView { pntsu: 1, pntsv: 1, pntsw: 1,
                                    positions: vec![[0.0; 3]] };
        assert_eq!(compare_lattices(&lattice, &lattice.clone(), 1e-5), None);
        let gp = GreasePencilView { layers: vec![GreasePencilLayerView {
            name: "Lines".into(), frames: vec![(1, Some(curves))] }],
            attributes: Vec::new() };
        assert_eq!(compare_grease_pencil(&gp, &gp.clone(), 1e-5), None); } }
