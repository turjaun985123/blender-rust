//! Mesh validation and repair: finds bad/duplicate edges and faces,
//! missing edges, invalid vertex groups, material indices, selection
//! history and non-finite attribute values, and fixes what it can by
//! removing invalid elements and regenerating edges.

use std::collections::{HashMap, HashSet};

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/mesh_validate.cc";
pub const ORIGINAL_LINES: usize = 1047;
pub const STATUS: &str = "written-partial: CustomData legacy layers (origindex/mdisps/grid paint) and depsgraph tagging modeled via generic attribute arrays; attribute storage is a plain typed list";

pub const ME_VSEL: i32 = 0;
pub const ME_ESEL: i32 = 1;
pub const ME_FSEL: i32 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttrDomain {
    Point,
    Edge,
    Face,
    Corner,
}

#[derive(Clone, Debug, PartialEq)]
pub enum AttrValues {
    Bool(Vec<bool>),
    /// Raw bytes so invalid bool storage (not 0/1) can be represented.
    BoolRaw(Vec<i8>),
    Int(Vec<i32>),
    Float(Vec<f32>),
    Float2(Vec<[f32; 2]>),
    Float3(Vec<[f32; 3]>),
    Float4(Vec<[f32; 4]>),
    /// Single repeated value (float payload).
    SingleFloat(f32),
}

impl AttrValues {
    pub fn len(&self) -> usize {
        match self {
            AttrValues::Bool(v) => v.len(),
            AttrValues::BoolRaw(v) => v.len(),
            AttrValues::Int(v) => v.len(),
            AttrValues::Float(v) => v.len(),
            AttrValues::Float2(v) => v.len(),
            AttrValues::Float3(v) => v.len(),
            AttrValues::Float4(v) => v.len(),
            AttrValues::SingleFloat(_) => 1,
        }
    }
    pub fn is_single(&self) -> bool {
        matches!(self, AttrValues::SingleFloat(_))
    }
    fn gather(&self, indices: &[usize]) -> AttrValues {
        match self {
            AttrValues::Bool(v) => {
                AttrValues::Bool(indices.iter().map(|&i| v[i]).collect())
            }
            AttrValues::BoolRaw(v) => {
                AttrValues::BoolRaw(indices.iter().map(|&i| v[i]).collect())
            }
            AttrValues::Int(v) => AttrValues::Int(indices.iter().map(|&i| v[i]).collect()),
            AttrValues::Float(v) => {
                AttrValues::Float(indices.iter().map(|&i| v[i]).collect())
            }
            AttrValues::Float2(v) => {
                AttrValues::Float2(indices.iter().map(|&i| v[i]).collect())
            }
            AttrValues::Float3(v) => {
                AttrValues::Float3(indices.iter().map(|&i| v[i]).collect())
            }
            AttrValues::Float4(v) => {
                AttrValues::Float4(indices.iter().map(|&i| v[i]).collect())
            }
            AttrValues::SingleFloat(f) => AttrValues::SingleFloat(*f),
        }
    }
    fn floats_per_item(&self) -> usize {
        match self {
            AttrValues::Float(_) | AttrValues::SingleFloat(_) => 1,
            AttrValues::Float2(_) => 2,
            AttrValues::Float3(_) => 3,
            AttrValues::Float4(_) => 4,
            _ => 0,
        }
    }
    fn item_floats(&self, index: usize) -> Vec<f32> {
        match self {
            AttrValues::Float(v) => vec![v[index]],
            AttrValues::Float2(v) => v[index].to_vec(),
            AttrValues::Float3(v) => v[index].to_vec(),
            AttrValues::Float4(v) => v[index].to_vec(),
            AttrValues::SingleFloat(f) => vec![*f],
            _ => Vec::new(),
        }
    }
    fn set_item_default(&mut self, index: usize) {
        match self {
            AttrValues::Float(v) => v[index] = 0.0,
            AttrValues::Float2(v) => v[index] = [0.0; 2],
            AttrValues::Float3(v) => v[index] = [0.0; 3],
            AttrValues::Float4(v) => v[index] = [0.0; 4],
            _ => {}
        }
    }
}

#[derive(Clone, Debug)]
pub struct Attribute {
    pub name: String,
    pub domain: AttrDomain,
    pub values: AttrValues,
}

#[derive(Clone, Debug, Default)]
pub struct DeformWeight {
    pub def_nr: u32,
    pub weight: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MSelect {
    pub sel_type: i32,
    pub index: i32,
}

/// Local mesh with everything validation inspects.
#[derive(Clone, Debug, Default)]
pub struct ValidateMesh {
    pub positions: Vec<[f32; 3]>,
    pub edges: Vec<[i32; 2]>,
    pub face_offsets: Vec<i32>,
    pub corner_verts: Vec<i32>,
    pub corner_edges: Vec<i32>,
    pub attributes: Vec<Attribute>,
    pub deform_verts: Vec<Vec<DeformWeight>>,
    pub vertex_group_names: Vec<String>,
    pub totcol: i32,
    pub mselect: Vec<MSelect>,
    /// Multires displacements per corner.
    pub mdisps: Vec<Vec<[f32; 3]>>,
    pub topology_changed: bool,
    pub depsgraph_tagged: bool,
}

impl ValidateMesh {
    pub fn verts_num(&self) -> usize {
        self.positions.len()
    }
    pub fn edges_num(&self) -> usize {
        self.edges.len()
    }
    pub fn faces_num(&self) -> usize {
        self.face_offsets.len().saturating_sub(1)
    }
    pub fn corners_num(&self) -> usize {
        self.corner_verts.len()
    }
    fn face_range(&self, face: usize) -> std::ops::Range<usize> {
        self.face_offsets[face] as usize..self.face_offsets[face + 1] as usize
    }
}

/// Collects error messages (sorted on finish) when verbose.
#[derive(Default)]
pub struct ErrorMessages {
    verbose: bool,
    pub messages: Vec<String>,
}

impl ErrorMessages {
    pub fn new(verbose: bool) -> Self {
        ErrorMessages { verbose, messages: Vec::new() }
    }
    pub fn add(&mut self, message: String) {
        if self.verbose {
            self.messages.push(message);
        }
    }
    pub fn finish(mut self) -> Vec<String> {
        self.messages.sort();
        self.messages
    }
}

pub fn print_error_with_indices(indices: &[usize], message: &str) -> String {
    let list: Vec<String> = indices.iter().map(|i| i.to_string()).collect();
    format!("{message} at indices: {}", list.join(", "))
}

type OrderedEdge = (i32, i32);
fn ordered_edge(a: i32, b: i32) -> OrderedEdge {
    if a < b {
        (a, b)
    } else {
        (b, a)
    }
}

fn find_edges_bad_verts(
    mesh: &ValidateMesh,
    errors: &mut ErrorMessages,
) -> HashSet<usize> {
    let mut bad = HashSet::new();
    for (i, edge) in mesh.edges.iter().enumerate() {
        if edge[0] == edge[1] {
            errors.add(format!("Edge {i} has equal vertex indices {}", edge[0]));
            bad.insert(i);
        } else if edge.iter().any(|&v| v < 0 || v as usize >= mesh.verts_num()) {
            errors.add(format!(
                "Edge {i} has out of range vertex ({}, {})",
                edge[0], edge[1]
            ));
            bad.insert(i);
        }
    }
    bad
}

/// Returns (duplicate edges, map of unique edge -> first index).
fn find_edges_duplicates(
    mesh: &ValidateMesh,
    valid: &HashSet<usize>,
    errors: &mut ErrorMessages,
) -> (HashSet<usize>, HashMap<OrderedEdge, usize>) {
    let mut unique: HashMap<OrderedEdge, usize> = HashMap::new();
    let mut duplicates = HashSet::new();
    let mut ordered: Vec<usize> = valid.iter().copied().collect();
    ordered.sort_unstable();
    for i in ordered {
        let edge = ordered_edge(mesh.edges[i][0], mesh.edges[i][1]);
        if let Some(&first) = unique.get(&edge) {
            errors.add(format!("Edge {i} is a duplicate of {first}"));
            duplicates.insert(i);
        } else {
            unique.insert(edge, i);
        }
    }
    (duplicates, unique)
}

fn find_faces_bad_offsets(
    mesh: &ValidateMesh,
    errors: &mut ErrorMessages,
) -> HashSet<usize> {
    let faces_num = mesh.faces_num();
    if faces_num == 0 {
        return HashSet::new();
    }
    if *mesh.face_offsets.last().unwrap() as usize != mesh.corners_num() {
        errors.add(format!(
            "Face offsets last value is {}, expected {}. Considering all faces invalid",
            mesh.face_offsets.last().unwrap(),
            mesh.corners_num()
        ));
        return (0..faces_num).collect();
    }
    if mesh.face_offsets[0] != 0 {
        errors.add("Faces offsets do not start at 0. Considering all faces invalid".into());
        return (0..faces_num).collect();
    }
    let mut bad = HashSet::new();
    let mut non_monotonic = false;
    for face in 0..faces_num {
        let start = mesh.face_offsets[face];
        let end = mesh.face_offsets[face + 1];
        if end < start {
            non_monotonic = true;
            continue;
        }
        if end - start < 3 {
            errors.add(format!("Face {face} has invalid size {}", end - start));
            bad.insert(face);
        }
    }
    if non_monotonic {
        errors.add(
            "Face offsets must be monotonically increasing. Considering all faces invalid"
                .into(),
        );
        return (0..faces_num).collect();
    }
    bad
}

fn find_faces_bad_verts(
    mesh: &ValidateMesh,
    valid: &HashSet<usize>,
    errors: &mut ErrorMessages,
) -> HashSet<usize> {
    let mut bad = HashSet::new();
    for &face in valid {
        for corner in mesh.face_range(face) {
            let vert = mesh.corner_verts[corner];
            if vert < 0 || vert as usize >= mesh.verts_num() {
                errors.add(format!("Face {face} has invalid vertex {vert}"));
                bad.insert(face);
                break;
            }
        }
    }
    bad
}

fn find_faces_duplicate_verts_in(
    mesh: &ValidateMesh,
    valid: &HashSet<usize>,
    errors: &mut ErrorMessages,
) -> HashSet<usize> {
    let mut bad = HashSet::new();
    for &face in valid {
        let mut seen = HashSet::new();
        for corner in mesh.face_range(face) {
            let vert = mesh.corner_verts[corner];
            if !seen.insert(vert) {
                errors.add(format!("Face {face} has duplicate vertex {vert}"));
                bad.insert(face);
                break;
            }
        }
    }
    bad
}

pub fn mesh_find_faces_duplicate_verts(mesh: &ValidateMesh) -> Vec<usize> {
    let valid: HashSet<usize> = (0..mesh.faces_num()).collect();
    let mut errors = ErrorMessages::new(false);
    let mut bad: Vec<usize> =
        find_faces_duplicate_verts_in(mesh, &valid, &mut errors).into_iter().collect();
    bad.sort_unstable();
    bad
}

fn find_faces_missing_edges(
    mesh: &ValidateMesh,
    valid: &HashSet<usize>,
    unique_edges: &HashMap<OrderedEdge, usize>,
    errors: &mut ErrorMessages,
) -> HashSet<usize> {
    let mut bad = HashSet::new();
    for &face in valid {
        let range = mesh.face_range(face);
        let size = range.len();
        for i in 0..size {
            let corner = range.start + i;
            let next = range.start + (i + 1) % size;
            let edge = ordered_edge(mesh.corner_verts[corner], mesh.corner_verts[next]);
            if !unique_edges.contains_key(&edge) {
                errors.add(format!(
                    "Face {face} has missing edge ({}, {})",
                    edge.0, edge.1
                ));
                bad.insert(face);
                break;
            }
        }
    }
    bad
}

fn find_faces_bad_edges(
    mesh: &ValidateMesh,
    valid: &HashSet<usize>,
    errors: &mut ErrorMessages,
) -> bool {
    let mut any_bad = false;
    for &face in valid {
        let range = mesh.face_range(face);
        let size = range.len();
        for i in 0..size {
            let corner = range.start + i;
            let next = range.start + (i + 1) % size;
            let edge_index = mesh.corner_edges[corner];
            if edge_index < 0 || edge_index as usize >= mesh.edges_num() {
                errors.add(format!(
                    "Corner {corner} has out of range edge index {edge_index}"
                ));
                any_bad = true;
                break;
            }
            let actual = ordered_edge(mesh.corner_verts[corner], mesh.corner_verts[next]);
            let stored = ordered_edge(
                mesh.edges[edge_index as usize][0],
                mesh.edges[edge_index as usize][1],
            );
            if actual != stored {
                errors.add(format!(
                    "Corner {corner} has incorrect edge index {edge_index}"
                ));
                any_bad = true;
                break;
            }
        }
    }
    any_bad
}

fn fill_corner_edges(mesh: &mut ValidateMesh, unique_edges: &HashMap<OrderedEdge, usize>) {
    for face in 0..mesh.faces_num() {
        let range = mesh.face_range(face);
        let size = range.len();
        for i in 0..size {
            let corner = range.start + i;
            let next = range.start + (i + 1) % size;
            let edge = ordered_edge(mesh.corner_verts[corner], mesh.corner_verts[next]);
            mesh.corner_edges[corner] =
                unique_edges.get(&edge).map(|&i| i as i32).unwrap_or(-1);
        }
    }
}

/// Canonical ordering of a face's verts for duplicate detection: start at
/// the smallest vert, walk towards the smaller neighbour.
fn ordered_face_verts(verts: &[i32]) -> Vec<i32> {
    let n = verts.len();
    let mut i_min = 0;
    for i in 1..n {
        if verts[i] < verts[i_min] {
            i_min = i;
        }
    }
    let prev = verts[(i_min + n - 1) % n];
    let next = verts[(i_min + 1) % n];
    let sign: isize = if next < prev { 1 } else { -1 };
    (0..n)
        .map(|i| {
            let index = (i_min as isize + i as isize * sign).rem_euclid(n as isize);
            verts[index as usize]
        })
        .collect()
}

/// Duplicate faces among `valid`; also fills originals when requested.
pub fn find_duplicate_faces(
    face_offsets: &[i32],
    corner_verts: &[i32],
    valid: &HashSet<usize>,
    originals: Option<&mut HashMap<usize, usize>>,
) -> HashSet<usize> {
    let mut faces: Vec<usize> = valid.iter().copied().collect();
    faces.sort_unstable();
    let mut by_key: HashMap<Vec<i32>, usize> = HashMap::new();
    let mut duplicates = HashSet::new();
    let mut originals = originals;
    for face in faces {
        let range = face_offsets[face] as usize..face_offsets[face + 1] as usize;
        let key = ordered_face_verts(&corner_verts[range]);
        if let Some(&original) = by_key.get(&key) {
            duplicates.insert(face);
            if let Some(map) = originals.as_deref_mut() {
                map.insert(face, original);
            }
        } else {
            by_key.insert(key, face);
        }
    }
    duplicates
}

fn remove_invalid_faces(mesh: &mut ValidateMesh, valid_faces: &[usize]) {
    let old_offsets = mesh.face_offsets.clone();
    let mut new_offsets = vec![0i32];
    let mut corner_map: Vec<usize> = Vec::new();
    for &face in valid_faces {
        let range = old_offsets[face] as usize..old_offsets[face + 1] as usize;
        corner_map.extend(range);
        new_offsets.push(corner_map.len() as i32);
    }
    for attr in mesh.attributes.iter_mut() {
        match attr.domain {
            AttrDomain::Face => {
                if !attr.values.is_single() {
                    attr.values = attr.values.gather(valid_faces);
                }
            }
            AttrDomain::Corner => {
                if !attr.values.is_single() {
                    attr.values = attr.values.gather(&corner_map);
                }
            }
            _ => {}
        }
    }
    if !mesh.mdisps.is_empty() {
        mesh.mdisps = corner_map.iter().map(|&c| mesh.mdisps[c].clone()).collect();
    }
    mesh.corner_verts = corner_map.iter().map(|&c| mesh.corner_verts[c]).collect();
    mesh.corner_edges = corner_map.iter().map(|&c| mesh.corner_edges[c]).collect();
    mesh.face_offsets = new_offsets;
    mesh.topology_changed = true;
}

fn remove_invalid_edges(mesh: &mut ValidateMesh, valid_edges: &[usize]) {
    for attr in mesh.attributes.iter_mut() {
        if attr.domain == AttrDomain::Edge && !attr.values.is_single() {
            attr.values = attr.values.gather(valid_edges);
        }
    }
    mesh.edges = valid_edges.iter().map(|&e| mesh.edges[e]).collect();
    mesh.topology_changed = true;
}

/// Regenerate the edge array from faces, preserving existing loose edges
/// when `keep_loose` and reusing existing edge order where possible.
pub fn mesh_calc_edges(mesh: &mut ValidateMesh, keep_loose: bool) {
    let mut map: HashMap<OrderedEdge, usize> = HashMap::new();
    let mut edges: Vec<[i32; 2]> = Vec::new();
    if keep_loose {
        for edge in &mesh.edges {
            let key = ordered_edge(edge[0], edge[1]);
            if !map.contains_key(&key) {
                map.insert(key, edges.len());
                edges.push(*edge);
            }
        }
    }
    for face in 0..mesh.faces_num() {
        let range = mesh.face_range(face);
        let size = range.len();
        for i in 0..size {
            let corner = range.start + i;
            let next = range.start + (i + 1) % size;
            let a = mesh.corner_verts[corner];
            let b = mesh.corner_verts[next];
            let key = ordered_edge(a, b);
            let index = *map.entry(key).or_insert_with(|| {
                edges.push([a, b]);
                edges.len() - 1
            });
            mesh.corner_edges[corner] = index as i32;
        }
    }
    mesh.edges = edges;
    mesh.topology_changed = true;
}

fn validate_vertex_groups(
    mesh: &ValidateMesh,
    verbose: bool,
    fix: Option<&mut ValidateMesh>,
    errors: &mut ErrorMessages,
) -> bool {
    if mesh.deform_verts.is_empty() {
        return true;
    }
    let groups_num = mesh.vertex_group_names.len();
    let mut replacements: Vec<(usize, Vec<DeformWeight>)> = Vec::new();
    for (vert, weights) in mesh.deform_verts.iter().enumerate() {
        let mut invalid = false;
        let mut fixed = Vec::new();
        for dw in weights {
            if dw.def_nr as usize >= groups_num {
                invalid = true;
                if verbose {
                    errors.add(format!(
                        "Vertex {vert} has invalid deform group {}",
                        dw.def_nr
                    ));
                }
                continue;
            }
            if !dw.weight.is_finite() {
                invalid = true;
                if verbose {
                    errors.add(format!(
                        "Vertex {vert} deform group {} has invalid weight {}",
                        dw.def_nr, dw.weight
                    ));
                }
                fixed.push(DeformWeight { def_nr: dw.def_nr, weight: 0.0 });
                continue;
            }
            if dw.weight < 0.0 || dw.weight > 1.0 {
                invalid = true;
                if verbose {
                    errors.add(format!(
                        "Vertex {vert} deform group {} has invalid weight {}",
                        dw.def_nr, dw.weight
                    ));
                }
                fixed.push(DeformWeight {
                    def_nr: dw.def_nr,
                    weight: dw.weight.clamp(0.0, 1.0),
                });
                continue;
            }
            fixed.push(dw.clone());
        }
        if invalid {
            replacements.push((vert, fixed));
        }
    }
    if replacements.is_empty() {
        return true;
    }
    if let Some(mesh_mut) = fix {
        for (vert, weights) in replacements {
            mesh_mut.deform_verts[vert] = weights;
        }
    }
    false
}

fn validate_material_indices(
    mesh: &ValidateMesh,
    only_check_negative: bool,
    verbose: bool,
    fix: Option<&mut ValidateMesh>,
    errors: &mut ErrorMessages,
) -> bool {
    let max_index = if only_check_negative {
        i32::MAX
    } else {
        mesh.totcol.max(1)
    };
    let Some(attr) = mesh
        .attributes
        .iter()
        .find(|a| a.name == "material_index" && a.domain == AttrDomain::Face)
    else {
        return true;
    };
    let AttrValues::Int(indices) = &attr.values else {
        return true;
    };
    let invalid: Vec<usize> = indices
        .iter()
        .enumerate()
        .filter(|(_, &index)| index < 0 || index >= max_index)
        .map(|(i, _)| i)
        .collect();
    if invalid.is_empty() {
        return true;
    }
    if verbose {
        for &face in &invalid {
            errors.add(format!(
                "Face {face} has invalid material index {}",
                indices[face]
            ));
        }
    }
    if let Some(mesh_mut) = fix {
        if let Some(attr) = mesh_mut
            .attributes
            .iter_mut()
            .find(|a| a.name == "material_index" && a.domain == AttrDomain::Face)
        {
            if let AttrValues::Int(values) = &mut attr.values {
                for &face in &invalid {
                    values[face] = 0;
                }
            }
        }
        mesh_mut.depsgraph_tagged = true;
    }
    false
}

fn find_invalid_selection_history(mesh: &ValidateMesh) -> Vec<usize> {
    mesh.mselect
        .iter()
        .enumerate()
        .filter(|(_, sel)| {
            let domain_size = match sel.sel_type {
                ME_VSEL => mesh.verts_num(),
                ME_ESEL => mesh.edges_num(),
                ME_FSEL => mesh.faces_num(),
                _ => 0,
            };
            sel.index < 0 || sel.index as usize >= domain_size
        })
        .map(|(i, _)| i)
        .collect()
}

fn validate_selection_history(
    mesh: &ValidateMesh,
    verbose: bool,
    fix: Option<&mut ValidateMesh>,
    errors: &mut ErrorMessages,
) -> bool {
    let invalid = find_invalid_selection_history(mesh);
    if invalid.is_empty() {
        return true;
    }
    if verbose {
        for &i in &invalid {
            errors.add(format!(
                "Selection element ({}, {}) has invalid index",
                mesh.mselect[i].sel_type, mesh.mselect[i].index
            ));
        }
    }
    if let Some(mesh_mut) = fix {
        let invalid_set: HashSet<usize> = invalid.iter().copied().collect();
        mesh_mut.mselect = mesh_mut
            .mselect
            .iter()
            .enumerate()
            .filter(|(i, _)| !invalid_set.contains(i))
            .map(|(_, sel)| *sel)
            .collect();
    }
    false
}

fn validate_generic_attributes(
    mesh: &ValidateMesh,
    verbose: bool,
    fix: Option<&mut ValidateMesh>,
    errors: &mut ErrorMessages,
) -> bool {
    let mut all_valid = true;
    let mut fix = fix;
    for (attr_index, attr) in mesh.attributes.iter().enumerate() {
        if attr.values.floats_per_item() > 0 && !attr.values.is_single() {
            let invalid: Vec<usize> = (0..attr.values.len())
                .filter(|&i| {
                    attr.values
                        .item_floats(i)
                        .iter()
                        .any(|v| !v.is_finite())
                })
                .collect();
            if !invalid.is_empty() {
                if verbose {
                    errors.add(print_error_with_indices(
                        &invalid,
                        &format!("Attribute {} has invalid values", attr.name),
                    ));
                }
                all_valid = false;
                if let Some(mesh_mut) = fix.as_deref_mut() {
                    for &i in &invalid {
                        mesh_mut.attributes[attr_index].values.set_item_default(i);
                    }
                }
            }
        } else if let AttrValues::BoolRaw(values) = &attr.values {
            let invalid: Vec<usize> = values
                .iter()
                .enumerate()
                .filter(|(_, &v)| v != 0 && v != 1)
                .map(|(i, _)| i)
                .collect();
            if !invalid.is_empty() {
                if verbose {
                    errors.add(print_error_with_indices(
                        &invalid,
                        &format!("Attribute {} has invalid values", attr.name),
                    ));
                }
                all_valid = false;
                if let Some(mesh_mut) = fix.as_deref_mut() {
                    if let AttrValues::BoolRaw(values) =
                        &mut mesh_mut.attributes[attr_index].values
                    {
                        for &i in &invalid {
                            values[i] = 1;
                        }
                    }
                }
            }
        }
    }
    all_valid
}

fn validate_mdisps(
    mesh: &ValidateMesh,
    verbose: bool,
    fix: Option<&mut ValidateMesh>,
    errors: &mut ErrorMessages,
) -> bool {
    if mesh.mdisps.is_empty() {
        return true;
    }
    let invalid: Vec<usize> = mesh
        .mdisps
        .iter()
        .enumerate()
        .filter(|(_, disps)| {
            disps
                .iter()
                .flat_map(|d| d.iter())
                .any(|v| !v.is_finite())
        })
        .map(|(i, _)| i)
        .collect();
    if invalid.is_empty() {
        return true;
    }
    if verbose {
        errors.add(print_error_with_indices(
            &invalid,
            "Multires displacement has invalid values",
        ));
    }
    if let Some(mesh_mut) = fix {
        for &i in &invalid {
            for disp in mesh_mut.mdisps[i].iter_mut() {
                for component in disp.iter_mut() {
                    if !component.is_finite() {
                        *component = 0.0;
                    }
                }
            }
        }
    }
    false
}

fn mesh_validate_impl(
    mesh: &ValidateMesh,
    verbose: bool,
    allow_missing_edges: bool,
    fix: Option<&mut ValidateMesh>,
) -> (bool, Vec<String>) {
    let mut errors = ErrorMessages::new(verbose);

    let mut valid_edges: HashSet<usize> = (0..mesh.edges_num()).collect();
    let bad = find_edges_bad_verts(mesh, &mut errors);
    valid_edges = valid_edges.difference(&bad).copied().collect();
    let (duplicates, unique_edges) = find_edges_duplicates(mesh, &valid_edges, &mut errors);
    valid_edges = valid_edges.difference(&duplicates).copied().collect();

    let mut valid_faces: HashSet<usize> = (0..mesh.faces_num()).collect();
    let bad = find_faces_bad_offsets(mesh, &mut errors);
    valid_faces = valid_faces.difference(&bad).copied().collect();
    let bad = find_faces_bad_verts(mesh, &valid_faces, &mut errors);
    valid_faces = valid_faces.difference(&bad).copied().collect();
    let bad = find_faces_duplicate_verts_in(mesh, &valid_faces, &mut errors);
    valid_faces = valid_faces.difference(&bad).copied().collect();
    let mut originals = HashMap::new();
    let duplicates = find_duplicate_faces(
        &mesh.face_offsets,
        &mesh.corner_verts,
        &valid_faces,
        if verbose { Some(&mut originals) } else { None },
    );
    if verbose {
        for &face in &duplicates {
            errors.add(format!(
                "Face {face} is a duplicate of {}",
                originals.get(&face).copied().unwrap_or(0)
            ));
        }
    }
    valid_faces = valid_faces.difference(&duplicates).copied().collect();

    let mut missing_errors = ErrorMessages::new(verbose && !allow_missing_edges);
    let faces_missing_edges =
        find_faces_missing_edges(mesh, &valid_faces, &unique_edges, &mut missing_errors);
    errors.messages.extend(missing_errors.messages);
    let valid_and_missing = valid_faces.clone();
    valid_faces = valid_faces.difference(&faces_missing_edges).copied().collect();

    let any_corner_edges_bad = !allow_missing_edges
        && find_faces_bad_edges(mesh, &valid_faces, &mut errors);

    let valid_faces_count = if allow_missing_edges {
        valid_and_missing.len()
    } else {
        valid_faces.len()
    };
    let mut valid = valid_edges.len() == mesh.edges_num()
        && valid_faces_count == mesh.faces_num()
        && !any_corner_edges_bad;

    let mut fix = fix;
    if let Some(mesh_mut) = fix.as_deref_mut() {
        if valid_and_missing.len() < mesh.faces_num() {
            let mut keep: Vec<usize> = valid_and_missing.iter().copied().collect();
            keep.sort_unstable();
            remove_invalid_faces(mesh_mut, &keep);
        }
        let any_edges_removed = valid_edges.len() < mesh.edges_num();
        if any_edges_removed {
            let mut keep: Vec<usize> = valid_edges.iter().copied().collect();
            keep.sort_unstable();
            remove_invalid_edges(mesh_mut, &keep);
        }
        if any_corner_edges_bad || any_edges_removed || !faces_missing_edges.is_empty() {
            mesh_calc_edges(mesh_mut, true);
        } else if allow_missing_edges {
            // Rebuild the unique-edge map against current edge indices.
            let unique: HashMap<OrderedEdge, usize> = mesh_mut
                .edges
                .iter()
                .enumerate()
                .map(|(i, e)| (ordered_edge(e[0], e[1]), i))
                .collect();
            fill_corner_edges(mesh_mut, &unique);
        }
    }

    // Remaining checks read the (possibly repaired) mesh.
    let current: &ValidateMesh = match &fix {
        Some(mesh_mut) => mesh_mut,
        None => mesh,
    };
    let snapshot = current.clone();
    valid &= validate_vertex_groups(
        &snapshot,
        verbose,
        fix.as_deref_mut(),
        &mut errors,
    );
    let snapshot = match &fix {
        Some(mesh_mut) => (*mesh_mut).clone(),
        None => mesh.clone(),
    };
    valid &= validate_material_indices(
        &snapshot,
        true,
        verbose,
        fix.as_deref_mut(),
        &mut errors,
    );
    let snapshot = match &fix {
        Some(mesh_mut) => (*mesh_mut).clone(),
        None => mesh.clone(),
    };
    valid &= validate_selection_history(
        &snapshot,
        verbose,
        fix.as_deref_mut(),
        &mut errors,
    );
    let snapshot = match &fix {
        Some(mesh_mut) => (*mesh_mut).clone(),
        None => mesh.clone(),
    };
    valid &= validate_generic_attributes(
        &snapshot,
        verbose,
        fix.as_deref_mut(),
        &mut errors,
    );
    let snapshot = match &fix {
        Some(mesh_mut) => (*mesh_mut).clone(),
        None => mesh.clone(),
    };
    valid &= validate_mdisps(&snapshot, verbose, fix.as_deref_mut(), &mut errors);

    if !valid {
        if let Some(mesh_mut) = fix.as_deref_mut() {
            mesh_mut.depsgraph_tagged = true;
        }
    }
    (valid, errors.finish())
}

/// Validate and repair in place. Returns true when the mesh was valid.
pub fn mesh_validate(mesh: &mut ValidateMesh, verbose: bool, allow_missing_edges: bool) -> bool {
    let snapshot = mesh.clone();
    mesh_validate_impl(&snapshot, verbose, allow_missing_edges, Some(mesh)).0
}

pub fn mesh_validate_with_messages(
    mesh: &mut ValidateMesh,
    verbose: bool,
    allow_missing_edges: bool,
) -> (bool, Vec<String>) {
    let snapshot = mesh.clone();
    mesh_validate_impl(&snapshot, verbose, allow_missing_edges, Some(mesh))
}

/// Check only, without repairing.
pub fn mesh_is_valid(mesh: &ValidateMesh, verbose: bool) -> bool {
    mesh_validate_impl(mesh, verbose, false, None).0
}

pub fn mesh_validate_material_indices(mesh: &mut ValidateMesh) -> bool {
    let snapshot = mesh.clone();
    let mut errors = ErrorMessages::new(false);
    validate_material_indices(&snapshot, false, false, Some(mesh), &mut errors)
}

pub fn mesh_validate_selection_history(mesh: &mut ValidateMesh) -> bool {
    let snapshot = mesh.clone();
    let mut errors = ErrorMessages::new(false);
    validate_selection_history(&snapshot, false, Some(mesh), &mut errors)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tri_mesh() -> ValidateMesh {
        ValidateMesh {
            positions: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
            edges: vec![[1, 2], [2, 0], [0, 1]],
            face_offsets: vec![0, 3],
            corner_verts: vec![0, 1, 2],
            corner_edges: vec![2, 0, 1],
            ..Default::default()
        }
    }

    #[test]
    fn valid_mesh_passes() {
        let mesh = tri_mesh();
        assert!(mesh_is_valid(&mesh, false));
    }

    #[test]
    fn duplicate_and_bad_edges_removed() {
        let mut mesh = tri_mesh();
        mesh.edges.push([0, 1]); // duplicate
        mesh.edges.push([2, 2]); // equal verts
        assert!(!mesh_validate(&mut mesh, false, false));
        assert_eq!(mesh.edges_num(), 3);
        assert!(mesh_is_valid(&mesh, false));
    }

    #[test]
    fn missing_edges_regenerated_when_allowed() {
        let mut mesh = tri_mesh();
        mesh.edges.clear();
        mesh.corner_edges = vec![-1, -1, -1];
        assert!(mesh_validate(&mut mesh, true, true));
        assert_eq!(mesh.edges_num(), 3);
        assert!(mesh_is_valid(&mesh, false));
    }

    #[test]
    fn duplicate_faces_removed() {
        let mut mesh = tri_mesh();
        mesh.face_offsets = vec![0, 3, 6];
        mesh.corner_verts = vec![0, 1, 2, 2, 1, 0];
        mesh.corner_edges = vec![2, 0, 1, 0, 2, 1];
        assert!(!mesh_validate(&mut mesh, false, false));
        assert_eq!(mesh.faces_num(), 1);
    }

    #[test]
    fn attribute_and_group_fixes() {
        let mut mesh = tri_mesh();
        mesh.vertex_group_names = vec!["g".into()];
        mesh.deform_verts = vec![
            vec![DeformWeight { def_nr: 5, weight: 0.5 }],
            vec![DeformWeight { def_nr: 0, weight: 2.0 }],
            vec![],
        ];
        mesh.attributes.push(Attribute {
            name: "material_index".into(),
            domain: AttrDomain::Face,
            values: AttrValues::Int(vec![-3]),
        });
        mesh.attributes.push(Attribute {
            name: "uv".into(),
            domain: AttrDomain::Corner,
            values: AttrValues::Float2(vec![[f32::NAN, 0.0], [0.0, 0.0], [1.0, 1.0]]),
        });
        mesh.mselect = vec![MSelect { sel_type: ME_VSEL, index: 99 }];
        assert!(!mesh_validate(&mut mesh, true, false));
        assert!(mesh.deform_verts[0].is_empty());
        assert_eq!(mesh.deform_verts[1][0].weight, 1.0);
        assert!(mesh.mselect.is_empty());
        assert!(mesh_is_valid(&mesh, false));
    }
}
