//! CCG (Catmull-Clark grid) representation of a subdivision surface:
//! grid evaluation from ptex coordinates, normal recalculation, boundary
//! stitching/averaging, neighbor lookup, and coarse-mesh adjacency info.

use std::collections::HashSet;

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/subdiv_ccg.cc";
pub const ORIGINAL_LINES: u32 = 1606;
pub const STATUS: &str = "written-partial: OpenSubdiv topology refiner/evaluator replaced by explicit coarse topology and a limit-evaluation kernel trait; threading is serial";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CcgKey {
    pub level: i32,
    pub elem_size: i32,
    pub grid_size: i32,
    pub grid_area: i32,
    pub grid_bytes: i32,
    pub normal_offset: i32,
    pub mask_offset: i32,
    pub has_normals: bool,
    pub has_mask: bool,
}

pub fn grid_size_from_level(level: i32) -> i32 { (1 << (level - 1)) + 1 }
pub fn ccg_grid_xy_to_index(grid_size: i32, x: i32, y: i32) -> i32 { y * grid_size + x }
pub fn grid_range(grid_area: i32, grid: i32) -> std::ops::Range<i32> {
    grid * grid_area..(grid + 1) * grid_area
}
pub fn grid_xy_to_vert(key: &CcgKey, grid: i32, x: i32, y: i32) -> i32 {
    key.grid_area * grid + ccg_grid_xy_to_index(key.grid_size, x, y)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct SubdivCcgCoord {
    pub grid_index: i32,
    pub x: i16,
    pub y: i16,
}
impl SubdivCcgCoord {
    pub fn new(grid_index: i32, x: i32, y: i32) -> Self {
        Self { grid_index, x: x as i16, y: y as i16 }
    }
    pub fn from_index(key: &CcgKey, index: i32) -> Self {
        let grid_index = index / key.grid_area;
        let in_grid = index - grid_index * key.grid_area;
        Self::new(grid_index, in_grid % key.grid_size, in_grid / key.grid_size)
    }
    pub fn to_index(&self, key: &CcgKey) -> i32 {
        key.grid_area * self.grid_index
            + ccg_grid_xy_to_index(key.grid_size, self.x as i32, self.y as i32)
    }
}

#[derive(Clone, Debug, Default)]
pub struct SubdivCcgAdjacentEdge {
    /// Per adjacent face, boundary coords along the edge (2*grid_size).
    pub boundary_coords: Vec<Vec<SubdivCcgCoord>>,
}
#[derive(Clone, Debug, Default)]
pub struct SubdivCcgAdjacentVertex {
    pub corner_coords: Vec<SubdivCcgCoord>,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct SubdivToCcgSettings {
    pub resolution: i32,
    pub need_normal: bool,
    pub need_mask: bool,
}

/// Coarse topology the CCG is built from.
#[derive(Clone, Debug, Default)]
pub struct CoarseMesh {
    pub face_offsets: Vec<i32>,
    pub corner_verts: Vec<i32>,
    pub edges: Vec<(i32, i32)>,
    pub verts_num: i32,
}
impl CoarseMesh {
    pub fn faces_num(&self) -> usize { self.face_offsets.len().saturating_sub(1) }
    pub fn face_range(&self, face: usize) -> (i32, i32) {
        (self.face_offsets[face], self.face_offsets[face + 1])
    }
    pub fn face_ptex_offsets(&self) -> Vec<i32> {
        let mut offsets = Vec::with_capacity(self.faces_num() + 1);
        let mut offset = 0;
        for face in 0..self.faces_num() {
            offsets.push(offset);
            let size = self.face_offsets[face + 1] - self.face_offsets[face];
            offset += if size == 4 { 1 } else { size };
        }
        offsets.push(offset);
        offsets
    }
    /// Edge index for each face corner (edge from corner vert to next).
    fn face_edges(&self) -> Vec<Vec<i32>> {
        (0..self.faces_num()).map(|face| {
            let (start, end) = self.face_range(face);
            (start..end).map(|corner| {
                let v1 = self.corner_verts[corner as usize];
                let next = if corner + 1 == end { start } else { corner + 1 };
                let v2 = self.corner_verts[next as usize];
                self.edges.iter().position(|&e| e == (v1, v2) || e == (v2, v1))
                    .map(|i| i as i32).unwrap_or(-1)
            }).collect()
        }).collect()
    }
    fn vertex_edges(&self) -> Vec<Vec<i32>> {
        let mut result = vec![Vec::new(); self.verts_num.max(0) as usize];
        for (i, &(a, b)) in self.edges.iter().enumerate() {
            if (a as usize) < result.len() { result[a as usize].push(i as i32); }
            if (b as usize) < result.len() { result[b as usize].push(i as i32); }
        }
        result
    }
}

/// Limit-surface kernel (OpenSubdiv evaluator + displacement upstream).
pub trait LimitEvaluator {
    fn has_displacement(&self) -> bool { false }
    fn eval_limit_point(&self, ptex_face: i32, u: f32, v: f32) -> [f32; 3];
    fn eval_final_point(&self, ptex_face: i32, u: f32, v: f32) -> [f32; 3] {
        self.eval_limit_point(ptex_face, u, v)
    }
    fn eval_limit_point_and_normal(&self, ptex_face: i32, u: f32, v: f32)
        -> ([f32; 3], [f32; 3]) {
        (self.eval_limit_point(ptex_face, u, v), [0.0, 0.0, 1.0])
    }
}

pub trait MaskEvaluator {
    fn eval_mask(&self, ptex_face: i32, u: f32, v: f32) -> f32;
}

pub struct SubdivCcg {
    pub level: i32,
    pub grid_size: i32,
    pub grid_area: i32,
    pub grids_num: i32,
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub masks: Vec<f32>,
    pub faces: Vec<i32>,
    pub grid_to_face_map: Vec<i32>,
    pub adjacent_edges: Vec<SubdivCcgAdjacentEdge>,
    pub adjacent_verts: Vec<SubdivCcgAdjacentVertex>,
    pub grid_hidden: Vec<Vec<bool>>,
    pub dirty_coords: bool,
    pub dirty_hidden: bool,
    // Coarse topology retained for neighbor/adjacency queries.
    pub corner_verts: Vec<i32>,
    pub edges: Vec<(i32, i32)>,
    face_edges: Vec<Vec<i32>>,
    vertex_edges: Vec<Vec<i32>>,
    face_ptex_offset: Vec<i32>,
}

impl SubdivCcg {
    pub fn faces_num(&self) -> usize { self.faces.len().saturating_sub(1) }
    pub fn face_range(&self, face: usize) -> (i32, i32) {
        (self.faces[face], self.faces[face + 1])
    }
    pub fn grid_to_face_index(&self, grid_index: i32) -> i32 {
        self.grid_to_face_map[grid_index as usize]
    }
}

fn rotate_grid_to_quad(corner: i32, grid_u: f32, grid_v: f32) -> (f32, f32) {
    match corner {
        0 => (0.5 - grid_v * 0.5, 0.5 - grid_u * 0.5),
        1 => (0.5 + grid_u * 0.5, 0.5 - grid_v * 0.5),
        2 => (0.5 + grid_v * 0.5, 0.5 + grid_u * 0.5),
        _ => (0.5 - grid_u * 0.5, 0.5 + grid_v * 0.5),
    }
}

fn eval_grid_element<E: LimitEvaluator>(ccg: &mut SubdivCcg, evaluator: &E,
                                        mask: Option<&dyn MaskEvaluator>,
                                        ptex_face: i32, u: f32, v: f32, element: usize) {
    if evaluator.has_displacement() {
        ccg.positions[element] = evaluator.eval_final_point(ptex_face, u, v);
    } else if !ccg.normals.is_empty() {
        let (pos, normal) = evaluator.eval_limit_point_and_normal(ptex_face, u, v);
        ccg.positions[element] = pos;
        ccg.normals[element] = normal;
    } else {
        ccg.positions[element] = evaluator.eval_limit_point(ptex_face, u, v);
    }
    if !ccg.masks.is_empty() {
        ccg.masks[element] = mask.map(|m| m.eval_mask(ptex_face, u, v)).unwrap_or(0.0);
    }
}

fn init_faces_neighborhood(ccg: &mut SubdivCcg, mesh: &CoarseMesh) {
    let grid_size = ccg.grid_size;
    // Edge neighborhood.
    if !mesh.edges.is_empty() {
        ccg.adjacent_edges = vec![SubdivCcgAdjacentEdge::default(); mesh.edges.len()];
        for face in 0..mesh.faces_num() {
            let (start, end) = mesh.face_range(face);
            let num_grids = end - start;
            for corner in 0..num_grids {
                let vertex = mesh.corner_verts[(start + corner) as usize];
                let edge_index = ccg.face_edges[face][corner as usize];
                if edge_index < 0 { continue; }
                let edge_verts = mesh.edges[edge_index as usize];
                let flipped = edge_verts.0 != vertex;
                let current_grid = start + corner;
                let next_grid = start + (corner + 1) % num_grids;
                let mut boundary = Vec::with_capacity((grid_size * 2) as usize);
                if flipped {
                    for i in 0..grid_size {
                        boundary.push(SubdivCcgCoord::new(next_grid, grid_size - i - 1, grid_size - 1));
                    }
                    for i in 0..grid_size {
                        boundary.push(SubdivCcgCoord::new(current_grid, grid_size - 1, i));
                    }
                } else {
                    for i in 0..grid_size {
                        boundary.push(SubdivCcgCoord::new(current_grid, grid_size - 1, grid_size - i - 1));
                    }
                    for i in 0..grid_size {
                        boundary.push(SubdivCcgCoord::new(next_grid, i, grid_size - 1));
                    }
                }
                ccg.adjacent_edges[edge_index as usize].boundary_coords.push(boundary);
            }
        }
    }
    // Vertex neighborhood.
    if mesh.verts_num > 0 {
        ccg.adjacent_verts = vec![SubdivCcgAdjacentVertex::default(); mesh.verts_num as usize];
        for face in 0..mesh.faces_num() {
            let (start, end) = mesh.face_range(face);
            for corner in 0..(end - start) {
                let vertex = mesh.corner_verts[(start + corner) as usize];
                ccg.adjacent_verts[vertex as usize].corner_coords.push(
                    SubdivCcgCoord::new(start + corner, grid_size - 1, grid_size - 1));
            }
        }
    }
}

/// Create the CCG representation; `None` mirrors the no-OpenSubdiv /
/// evaluation-failure null return.
pub fn subdiv_to_ccg<E: LimitEvaluator>(settings: &SubdivToCcgSettings, mesh: &CoarseMesh,
                                        evaluator: &E,
                                        mask: Option<&dyn MaskEvaluator>) -> Option<SubdivCcg> {
    let level = (settings.resolution - 1).trailing_zeros() as i32;
    let grid_size = grid_size_from_level(level);
    let grid_area = grid_size * grid_size;
    let grids_num = mesh.corner_verts.len() as i32;
    let mut grid_to_face_map = vec![0; grids_num as usize];
    for face in 0..mesh.faces_num() {
        let (start, end) = mesh.face_range(face);
        for grid in start..end {
            grid_to_face_map[grid as usize] = face as i32;
        }
    }
    let mut ccg = SubdivCcg {
        level, grid_size, grid_area, grids_num,
        positions: Vec::new(), normals: Vec::new(), masks: Vec::new(),
        faces: mesh.face_offsets.clone(), grid_to_face_map,
        adjacent_edges: Vec::new(), adjacent_verts: Vec::new(),
        grid_hidden: Vec::new(), dirty_coords: false, dirty_hidden: false,
        corner_verts: mesh.corner_verts.clone(), edges: mesh.edges.clone(),
        face_edges: mesh.face_edges(), vertex_edges: mesh.vertex_edges(),
        face_ptex_offset: mesh.face_ptex_offsets(),
    };
    if grids_num == 0 {
        return Some(ccg);
    }
    let num_elements = (grids_num * grid_area) as usize;
    ccg.positions = vec![[0.0; 3]; num_elements];
    if settings.need_normal { ccg.normals = vec![[0.0; 3]; num_elements]; }
    if settings.need_mask { ccg.masks = vec![0.0; num_elements]; }
    init_faces_neighborhood(&mut ccg, mesh);

    // Evaluate grids: regular (quad) and special (non-quad) ptex mapping.
    let inv = 1.0 / (grid_size - 1) as f32;
    for face in 0..mesh.faces_num() {
        let (start, end) = mesh.face_range(face);
        let face_size = end - start;
        for corner in 0..face_size {
            let grid_index = start + corner;
            for y in 0..grid_size {
                for x in 0..grid_size {
                    let (ptex_face, u, v) = if face_size == 4 {
                        let (u, v) = rotate_grid_to_quad(
                            corner, x as f32 * inv, y as f32 * inv);
                        (ccg.face_ptex_offset[face], u, v)
                    } else {
                        (ccg.face_ptex_offset[face] + corner,
                         1.0 - y as f32 * inv, 1.0 - x as f32 * inv)
                    };
                    let element = (grid_index * grid_area
                        + ccg_grid_xy_to_index(grid_size, x, y)) as usize;
                    eval_grid_element(&mut ccg, evaluator, mask, ptex_face, u, v, element);
                }
            }
        }
    }
    if evaluator.has_displacement() {
        subdiv_ccg_recalc_normals(&mut ccg);
    }
    Some(ccg)
}

pub fn subdiv_ccg_key(level: i32) -> CcgKey {
    let grid_size = grid_size_from_level(level);
    CcgKey { level, elem_size: -1, grid_size, grid_area: grid_size * grid_size,
             grid_bytes: -1, normal_offset: -1, mask_offset: -1,
             has_normals: false, has_mask: false }
}
pub fn subdiv_ccg_key_top_level(ccg: &SubdivCcg) -> CcgKey { subdiv_ccg_key(ccg.level) }

// ---- Normals ----

fn normal_quad(v1: [f32; 3], v2: [f32; 3], v3: [f32; 3], v4: [f32; 3]) -> [f32; 3] {
    let n1 = [v1[0] - v3[0], v1[1] - v3[1], v1[2] - v3[2]];
    let n2 = [v2[0] - v4[0], v2[1] - v4[1], v2[2] - v4[2]];
    let n = [n1[1] * n2[2] - n1[2] * n2[1],
             n1[2] * n2[0] - n1[0] * n2[2],
             n1[0] * n2[1] - n1[1] * n2[0]];
    let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
    if len == 0.0 { [0.0; 3] } else { [n[0] / len, n[1] / len, n[2] / len] }
}

fn recalc_inner_grid_normals(ccg: &mut SubdivCcg, face_mask: &[i32]) {
    let grid_size = ccg.grid_size;
    let grid_area = ccg.grid_area;
    let gs1 = grid_size - 1;
    for &face in face_mask {
        let (start, end) = ccg.face_range(face as usize);
        for grid in start..end {
            let base = (grid * grid_area) as usize;
            let mut face_normals = vec![[0.0f32; 3]; (gs1 * gs1) as usize];
            for y in 0..gs1 {
                for x in 0..gs1 {
                    let at = |x: i32, y: i32| ccg.positions[base
                        + ccg_grid_xy_to_index(grid_size, x, y) as usize];
                    face_normals[(y * gs1 + x) as usize] = normal_quad(
                        at(x, y + 1), at(x + 1, y + 1), at(x + 1, y), at(x, y));
                }
            }
            for y in 0..grid_size {
                for x in 0..grid_size {
                    let mut acc = [0.0f32; 3];
                    let mut counter = 0;
                    let mut add = |acc: &mut [f32; 3], n: [f32; 3]| {
                        for c in 0..3 { acc[c] += n[c]; }
                    };
                    if x < gs1 && y < gs1 { add(&mut acc, face_normals[(y * gs1 + x) as usize]); counter += 1; }
                    if x >= 1 {
                        if y < gs1 { add(&mut acc, face_normals[(y * gs1 + x - 1) as usize]); counter += 1; }
                        if y >= 1 { add(&mut acc, face_normals[((y - 1) * gs1 + x - 1) as usize]); counter += 1; }
                    }
                    if y >= 1 && x < gs1 { add(&mut acc, face_normals[((y - 1) * gs1 + x) as usize]); counter += 1; }
                    let index = base + ccg_grid_xy_to_index(grid_size, x, y) as usize;
                    ccg.normals[index] = [acc[0] / counter as f32,
                                          acc[1] / counter as f32,
                                          acc[2] / counter as f32];
                }
            }
        }
        let key = subdiv_ccg_key_top_level(ccg);
        average_inner_face_grids(ccg, &key, (start, end));
    }
}

pub fn subdiv_ccg_recalc_normals(ccg: &mut SubdivCcg) {
    if ccg.normals.is_empty() { return; }
    let all: Vec<i32> = (0..ccg.faces_num() as i32).collect();
    recalc_inner_grid_normals(ccg, &all);
    subdiv_ccg_average_grids(ccg);
}

pub fn subdiv_ccg_update_normals(ccg: &mut SubdivCcg, face_mask: &[i32]) {
    if ccg.normals.is_empty() || face_mask.is_empty() { return; }
    recalc_inner_grid_normals(ccg, face_mask);
    let key = subdiv_ccg_key_top_level(ccg);
    average_faces_boundaries_and_corners(ccg, &key, face_mask);
}

// ---- Boundary averaging / stitching ----

#[derive(Clone, Copy, Default)]
struct GridElementAccumulator { co: [f32; 3], no: [f32; 3], mask: f32 }

impl GridElementAccumulator {
    fn add(&mut self, ccg: &SubdivCcg, elem: usize) {
        for c in 0..3 { self.co[c] += ccg.positions[elem][c]; }
        if !ccg.normals.is_empty() {
            for c in 0..3 { self.no[c] += ccg.normals[elem][c]; }
        }
        if !ccg.masks.is_empty() { self.mask += ccg.masks[elem]; }
    }
    fn mul(&mut self, f: f32) {
        for c in 0..3 { self.co[c] *= f; self.no[c] *= f; }
        self.mask *= f;
    }
    fn copy_to(&self, ccg: &mut SubdivCcg, destination: usize) {
        ccg.positions[destination] = self.co;
        if !ccg.normals.is_empty() { ccg.normals[destination] = self.no; }
        if !ccg.masks.is_empty() { ccg.masks[destination] = self.mask; }
    }
}

fn average_grid_element(ccg: &mut SubdivCcg, a: usize, b: usize) {
    let mut acc = GridElementAccumulator::default();
    acc.add(ccg, a);
    acc.add(ccg, b);
    acc.mul(0.5);
    acc.copy_to(ccg, a);
    acc.copy_to(ccg, b);
}

fn average_inner_face_grids(ccg: &mut SubdivCcg, key: &CcgKey, face: (i32, i32)) {
    let num_grids = face.1 - face.0;
    let grid_size = ccg.grid_size;
    let mut prev_grid = face.0 + num_grids - 1;
    for grid in face.0..face.1 {
        for i in 1..grid_size {
            let prev = grid_xy_to_vert(key, prev_grid, i, 0) as usize;
            let current = grid_xy_to_vert(key, grid, 0, i) as usize;
            average_grid_element(ccg, prev, current);
        }
        prev_grid = grid;
    }
    // Share the averaged face centre among all grids of the face.
    let mut center = GridElementAccumulator::default();
    for grid in face.0..face.1 {
        center.add(ccg, grid_xy_to_vert(key, grid, 0, 0) as usize);
    }
    center.mul(1.0 / num_grids as f32);
    for grid in face.0..face.1 {
        center.copy_to(ccg, grid_xy_to_vert(key, grid, 0, 0) as usize);
    }
}

fn average_grids_boundary(ccg: &mut SubdivCcg, key: &CcgKey, edge_index: usize) {
    let num_faces = ccg.adjacent_edges[edge_index].boundary_coords.len();
    if num_faces <= 1 { return; }
    let grid_size2 = (ccg.grid_size * 2) as usize;
    let mut accumulators = vec![GridElementAccumulator::default(); grid_size2];
    for face in 0..num_faces {
        for i in 1..grid_size2 - 1 {
            let elem = ccg.adjacent_edges[edge_index].boundary_coords[face][i].to_index(key) as usize;
            accumulators[i].add(ccg, elem);
        }
    }
    for acc in accumulators.iter_mut().take(grid_size2 - 1).skip(1) {
        acc.mul(1.0 / num_faces as f32);
    }
    for face in 0..num_faces {
        for i in 1..grid_size2 - 1 {
            let elem = ccg.adjacent_edges[edge_index].boundary_coords[face][i].to_index(key) as usize;
            accumulators[i].copy_to(ccg, elem);
        }
    }
}

fn average_grids_corners(ccg: &mut SubdivCcg, key: &CcgKey, vert_index: usize) {
    let coords = ccg.adjacent_verts[vert_index].corner_coords.clone();
    if coords.len() <= 1 { return; }
    let mut acc = GridElementAccumulator::default();
    for coord in &coords { acc.add(ccg, coord.to_index(key) as usize); }
    acc.mul(1.0 / coords.len() as f32);
    for coord in &coords { acc.copy_to(ccg, coord.to_index(key) as usize); }
}

fn average_boundaries(ccg: &mut SubdivCcg, key: &CcgKey, edge_mask: &[i32]) {
    for &edge in edge_mask {
        average_grids_boundary(ccg, key, edge as usize);
    }
}
fn average_corners(ccg: &mut SubdivCcg, key: &CcgKey, vert_mask: &[i32]) {
    for &vert in vert_mask {
        average_grids_corners(ccg, key, vert as usize);
    }
}
fn average_inner_faces(ccg: &mut SubdivCcg, key: &CcgKey, face_mask: &[i32]) {
    for &face in face_mask {
        let range = ccg.face_range(face as usize);
        average_inner_face_grids(ccg, key, range);
    }
}

pub fn subdiv_ccg_average_grids(ccg: &mut SubdivCcg) {
    let key = subdiv_ccg_key_top_level(ccg);
    let faces: Vec<i32> = (0..ccg.faces_num() as i32).collect();
    let edges: Vec<i32> = (0..ccg.adjacent_edges.len() as i32).collect();
    let verts: Vec<i32> = (0..ccg.adjacent_verts.len() as i32).collect();
    average_inner_faces(ccg, &key, &faces);
    average_boundaries(ccg, &key, &edges);
    average_corners(ccg, &key, &verts);
}

fn average_faces_boundaries_and_corners(ccg: &mut SubdivCcg, key: &CcgKey, face_mask: &[i32]) {
    if face_mask.len() == ccg.faces_num() {
        let edges: Vec<i32> = (0..ccg.adjacent_edges.len() as i32).collect();
        let verts: Vec<i32> = (0..ccg.adjacent_verts.len() as i32).collect();
        average_boundaries(ccg, key, &edges);
        average_corners(ccg, key, &verts);
        return;
    }
    let mut verts = HashSet::new();
    let mut edges = HashSet::new();
    for &face in face_mask {
        let (start, end) = ccg.face_range(face as usize);
        for corner in start..end {
            verts.insert(ccg.corner_verts[corner as usize]);
        }
        for &edge in &ccg.face_edges[face as usize] {
            if edge >= 0 { edges.insert(edge); }
        }
    }
    let mut verts: Vec<i32> = verts.into_iter().collect();
    let mut edges: Vec<i32> = edges.into_iter().collect();
    verts.sort_unstable();
    edges.sort_unstable();
    average_boundaries(ccg, key, &edges);
    average_corners(ccg, key, &verts);
}

pub fn subdiv_ccg_average_stitch_faces(ccg: &mut SubdivCcg, face_mask: &[i32]) {
    let key = subdiv_ccg_key_top_level(ccg);
    average_inner_faces(ccg, &key, face_mask);
    average_faces_boundaries_and_corners(ccg, &key, face_mask);
}

pub fn subdiv_ccg_topology_counters(ccg: &SubdivCcg) -> (i32, i32, i32, i32) {
    let num_grids = ccg.grids_num;
    let grid_size = ccg.grid_size;
    let num_edges_per_grid = 2 * grid_size * (grid_size - 1);
    let vertices = num_grids * grid_size * grid_size;
    let edges = num_grids * num_edges_per_grid;
    let faces = num_grids * (grid_size - 1) * (grid_size - 1);
    (vertices, edges, faces, faces * 4)
}

// ---- Neighbors ----

pub fn subdiv_ccg_print_coord(message: &str, coord: &SubdivCcgCoord) -> String {
    format!("{message}: grid index: {}, coord: ({}, {})", coord.grid_index, coord.x, coord.y)
}

pub fn subdiv_ccg_check_coord_valid(ccg: &SubdivCcg, coord: &SubdivCcgCoord) -> bool {
    coord.grid_index >= 0 && coord.grid_index < ccg.grids_num
        && coord.x >= 0 && (coord.x as i32) < ccg.grid_size
        && coord.y >= 0 && (coord.y as i32) < ccg.grid_size
}

#[derive(Clone, Debug, Default)]
pub struct SubdivCcgNeighbors {
    pub coords: Vec<SubdivCcgCoord>,
    pub num_duplicates: i32,
}
impl SubdivCcgNeighbors {
    pub fn unique(&self) -> &[SubdivCcgCoord] {
        &self.coords[..self.coords.len() - self.num_duplicates as usize]
    }
    pub fn duplicates(&self) -> &[SubdivCcgCoord] {
        &self.coords[self.coords.len() - self.num_duplicates as usize..]
    }
}

fn is_corner(ccg: &SubdivCcg, coord: &SubdivCcgCoord) -> bool {
    let gs1 = ccg.grid_size - 1;
    let (x, y) = (coord.x as i32, coord.y as i32);
    (x == 0 && y == 0) || (x == 0 && y == gs1) || (x == gs1 && y == gs1) || (x == gs1 && y == 0)
}
fn is_boundary(ccg: &SubdivCcg, coord: &SubdivCcgCoord) -> bool {
    let gs1 = ccg.grid_size - 1;
    coord.x == 0 || coord.y == 0 || coord.x as i32 == gs1 || coord.y as i32 == gs1
}
fn is_inner_edge(ccg: &SubdivCcg, coord: &SubdivCcgCoord) -> bool {
    let gs1 = ccg.grid_size - 1;
    if coord.x == 0 { return coord.y > 0 && (coord.y as i32) < gs1; }
    if coord.y == 0 { return coord.x > 0 && (coord.x as i32) < gs1; }
    false
}

fn step_inside(ccg: &SubdivCcg, coord: SubdivCcgCoord) -> SubdivCcgCoord {
    let mut result = coord;
    let gs1 = ccg.grid_size - 1;
    if result.x as i32 == gs1 { result.x -= 1; }
    else if result.y as i32 == gs1 { result.y -= 1; }
    else if result.x == 0 { result.x += 1; }
    else if result.y == 0 { result.y += 1; }
    result
}

fn next_grid_index(ccg: &SubdivCcg, coord: &SubdivCcgCoord) -> i32 {
    let face = ccg.face_range(ccg.grid_to_face_index(coord.grid_index) as usize);
    let mut next = coord.grid_index + 1 - face.0;
    if next == face.1 - face.0 { next = 0; }
    face.0 + next
}
fn prev_grid_index(ccg: &SubdivCcg, coord: &SubdivCcgCoord) -> i32 {
    let face = ccg.face_range(ccg.grid_to_face_index(coord.grid_index) as usize);
    let mut prev = coord.grid_index - 1 - face.0;
    if prev < 0 { prev = face.1 - face.0 - 1; }
    face.0 + prev
}

fn neighbors_corner_center(ccg: &SubdivCcg, coord: &SubdivCcgCoord,
                           include_duplicates: bool) -> SubdivCcgNeighbors {
    let face = ccg.face_range(ccg.grid_to_face_index(coord.grid_index) as usize);
    let num_grids = face.1 - face.0;
    let num_duplicates = if include_duplicates { num_grids - 1 } else { 0 };
    let mut coords = vec![SubdivCcgCoord::default(); (num_grids + num_duplicates) as usize];
    let mut duplicate_i = num_grids as usize;
    for i in 0..num_grids {
        let neighbor = SubdivCcgCoord::new(face.0 + i, 1, 0);
        coords[i as usize] = neighbor;
        if include_duplicates && neighbor.grid_index != coord.grid_index {
            coords[duplicate_i] = SubdivCcgCoord::new(neighbor.grid_index, 0, 0);
            duplicate_i += 1;
        }
    }
    SubdivCcgNeighbors { coords, num_duplicates }
}

fn adjacent_vertex_index(ccg: &SubdivCcg, coord: &SubdivCcgCoord) -> i32 {
    // The grid's corner vertex is the coarse vertex of that corner.
    ccg.corner_verts[coord.grid_index as usize]
}

fn neighbors_corner_vertex(ccg: &SubdivCcg, coord: &SubdivCcgCoord,
                           include_duplicates: bool) -> SubdivCcgNeighbors {
    let vertex = adjacent_vertex_index(ccg, coord);
    let vertex_edges = &ccg.vertex_edges[vertex as usize];
    let adjacent_vert = &ccg.adjacent_verts[vertex as usize];
    let num_faces = adjacent_vert.corner_coords.len() as i32;
    let num_duplicates = if include_duplicates { num_faces - 1 } else { 0 };
    let mut coords = vec![SubdivCcgCoord::default();
                           vertex_edges.len() + num_duplicates as usize];
    for (i, &edge_index) in vertex_edges.iter().enumerate() {
        let edge_verts = ccg.edges[edge_index as usize];
        let point_index = if edge_verts.0 == vertex {
            1
        } else {
            ccg.grid_size * 2 - 2
        };
        coords[i] = ccg.adjacent_edges[edge_index as usize].boundary_coords[0][point_index as usize];
    }
    if include_duplicates {
        let mut duplicate_i = vertex_edges.len();
        for &neighbor in &adjacent_vert.corner_coords {
            if neighbor.grid_index != coord.grid_index {
                coords[duplicate_i] = neighbor;
                duplicate_i += 1;
            }
        }
    }
    SubdivCcgNeighbors { coords, num_duplicates }
}

fn adjacent_edge_index(ccg: &SubdivCcg, coord: &SubdivCcgCoord) -> i32 {
    let face_index = ccg.grid_to_face_index(coord.grid_index);
    let face = ccg.face_range(face_index as usize);
    let face_grid = coord.grid_index - face.0;
    let face_edges = &ccg.face_edges[face_index as usize];
    if coord.x as i32 == ccg.grid_size - 1 {
        face_edges[face_grid as usize]
    } else {
        let prev = if face_grid == 0 { face.1 - face.0 - 1 } else { face_grid - 1 };
        face_edges[prev as usize]
    }
}

fn adjacent_edge_point_index(ccg: &SubdivCcg, coord: &SubdivCcgCoord, edge_index: i32) -> i32 {
    let vertex = adjacent_vertex_index(ccg, coord);
    let edge_verts = ccg.edges[edge_index as usize];
    let gs1 = ccg.grid_size - 1;
    let (mut point_index, directional_vertex) = if coord.x as i32 == gs1 {
        (ccg.grid_size - coord.y as i32 - 1, edge_verts.0)
    } else {
        (ccg.grid_size + coord.x as i32, edge_verts.1)
    };
    if vertex != directional_vertex {
        point_index = ccg.grid_size * 2 - point_index - 1;
    }
    point_index
}

fn neighbors_edge(ccg: &SubdivCcg, coord: &SubdivCcgCoord,
                  include_duplicates: bool) -> SubdivCcgNeighbors {
    let corner = is_corner(ccg, coord);
    let edge_index = adjacent_edge_index(ccg, coord);
    let adjacent_edge = &ccg.adjacent_edges[edge_index as usize];
    let num_faces = adjacent_edge.boundary_coords.len() as i32;
    let mut num_duplicates = 0;
    if include_duplicates {
        num_duplicates += num_faces - 1;
        if corner { num_duplicates += num_faces; }
    }
    let mut coords = vec![SubdivCcgCoord::default();
                           (num_faces + 2 + num_duplicates) as usize];
    let point_index = adjacent_edge_point_index(ccg, coord, edge_index);
    let point_duplicate = if point_index == ccg.grid_size {
        point_index - 1
    } else { point_index + 1 };
    let next_point = if point_index == ccg.grid_size - 1 { point_index + 2 } else { point_index + 1 };
    let prev_point = if point_index == ccg.grid_size { point_index - 2 } else { point_index - 1 };

    let mut duplicate_i = num_faces as usize;
    for i in 0..num_faces as usize {
        let boundary = &adjacent_edge.boundary_coords[i];
        let grid_coord = boundary[point_index as usize];
        coords[i + 2] = step_inside(ccg, grid_coord);
        if grid_coord.grid_index == coord.grid_index {
            coords[0] = boundary[prev_point as usize];
            coords[1] = boundary[next_point as usize];
        } else if include_duplicates {
            coords[duplicate_i + 2] = grid_coord;
            duplicate_i += 1;
        }
        if include_duplicates && corner {
            coords[duplicate_i + 2] = boundary[point_duplicate as usize];
            duplicate_i += 1;
        }
    }
    SubdivCcgNeighbors { coords, num_duplicates }
}

fn neighbors_boundary_inner(ccg: &SubdivCcg, coord: &SubdivCcgCoord,
                            include_duplicates: bool) -> SubdivCcgNeighbors {
    let num_duplicates = if include_duplicates { 1 } else { 0 };
    let mut coords = vec![SubdivCcgCoord::default(); 4 + num_duplicates as usize];
    let shifted = |dx: i32, dy: i32| SubdivCcgCoord::new(
        coord.grid_index, coord.x as i32 + dx, coord.y as i32 + dy);
    if coord.x == 0 {
        coords[0] = shifted(0, -1);
        coords[1] = shifted(0, 1);
        coords[2] = shifted(1, 0);
        coords[3] = SubdivCcgCoord::new(prev_grid_index(ccg, coord), coord.y as i32, 1);
        if include_duplicates {
            coords[4] = SubdivCcgCoord::new(coords[3].grid_index, coord.y as i32, 0);
        }
    } else {
        coords[0] = shifted(-1, 0);
        coords[1] = shifted(1, 0);
        coords[2] = shifted(0, 1);
        coords[3] = SubdivCcgCoord::new(next_grid_index(ccg, coord), 1, coord.x as i32);
        if include_duplicates {
            coords[4] = SubdivCcgCoord::new(coords[3].grid_index, 0, coord.x as i32);
        }
    }
    SubdivCcgNeighbors { coords, num_duplicates }
}

pub fn subdiv_ccg_neighbor_coords_get(ccg: &SubdivCcg, coord: &SubdivCcgCoord,
                                      include_duplicates: bool) -> SubdivCcgNeighbors {
    debug_assert!(subdiv_ccg_check_coord_valid(ccg, coord));
    if is_corner(ccg, coord) {
        if coord.x == 0 && coord.y == 0 {
            neighbors_corner_center(ccg, coord, include_duplicates)
        } else if coord.x as i32 == ccg.grid_size - 1 && coord.y as i32 == ccg.grid_size - 1 {
            neighbors_corner_vertex(ccg, coord, include_duplicates)
        } else {
            neighbors_edge(ccg, coord, include_duplicates)
        }
    } else if is_boundary(ccg, coord) {
        if is_inner_edge(ccg, coord) {
            neighbors_boundary_inner(ccg, coord, include_duplicates)
        } else {
            neighbors_edge(ccg, coord, include_duplicates)
        }
    } else {
        let coords = vec![
            SubdivCcgCoord::new(coord.grid_index, coord.x as i32, coord.y as i32 - 1),
            SubdivCcgCoord::new(coord.grid_index, coord.x as i32, coord.y as i32 + 1),
            SubdivCcgCoord::new(coord.grid_index, coord.x as i32 - 1, coord.y as i32),
            SubdivCcgCoord::new(coord.grid_index, coord.x as i32 + 1, coord.y as i32),
        ];
        SubdivCcgNeighbors { coords, num_duplicates: 0 }
    }
}

// ---- Coarse adjacency / boundary / hidden / limit positions ----

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SubdivCcgAdjacencyType { None, Vertex, Edge }

fn adjacent_vertices_from_edge(ccg: &SubdivCcg, coord: &SubdivCcgCoord,
                               corner_verts: &[i32]) -> (i32, i32) {
    let gs1 = ccg.grid_size - 1;
    let face = ccg.face_range(ccg.grid_to_face_index(coord.grid_index) as usize);
    let v1 = corner_verts[coord.grid_index as usize];
    let corner = (face.0..face.1)
        .find(|&c| corner_verts[c as usize] == v1).unwrap_or(face.0);
    let mut v2 = v1;
    if coord.x as i32 == gs1 {
        let next = if corner + 1 == face.1 { face.0 } else { corner + 1 };
        v2 = corner_verts[next as usize];
    }
    if coord.y as i32 == gs1 {
        let prev = if corner == face.0 { face.1 - 1 } else { corner - 1 };
        v2 = corner_verts[prev as usize];
    }
    (v1, v2)
}

pub fn subdiv_ccg_coarse_mesh_adjacency_info_get(
    ccg: &SubdivCcg, coord: &SubdivCcgCoord, corner_verts: &[i32])
    -> (SubdivCcgAdjacencyType, i32, i32)
{
    let gs1 = ccg.grid_size - 1;
    if is_corner(ccg, coord) {
        if coord.x == 0 && coord.y == 0 {
            return (SubdivCcgAdjacencyType::None, 0, 0);
        }
        if coord.x as i32 == gs1 && coord.y as i32 == gs1 {
            let v = corner_verts[coord.grid_index as usize];
            return (SubdivCcgAdjacencyType::Vertex, v, v);
        }
        let (v1, v2) = adjacent_vertices_from_edge(ccg, coord, corner_verts);
        return (SubdivCcgAdjacencyType::Edge, v1, v2);
    }
    if is_boundary(ccg, coord) && !is_inner_edge(ccg, coord) {
        let (v1, v2) = adjacent_vertices_from_edge(ccg, coord, corner_verts);
        return (SubdivCcgAdjacencyType::Edge, v1, v2);
    }
    (SubdivCcgAdjacencyType::None, 0, 0)
}

pub fn subdiv_ccg_coord_is_mesh_boundary(ccg: &SubdivCcg, coord: &SubdivCcgCoord,
                                         corner_verts: &[i32], boundary_verts: &[bool],
                                         boundary_edges: &HashSet<(i32, i32)>) -> bool {
    let (adjacency, v1, v2) =
        subdiv_ccg_coarse_mesh_adjacency_info_get(ccg, coord, corner_verts);
    match adjacency {
        SubdivCcgAdjacencyType::Vertex => boundary_verts[v1 as usize],
        SubdivCcgAdjacencyType::Edge =>
            boundary_edges.contains(&(v1.min(v2), v1.max(v2))),
        SubdivCcgAdjacencyType::None => false,
    }
}

pub fn subdiv_ccg_grid_hidden_ensure(ccg: &mut SubdivCcg) -> &mut Vec<Vec<bool>> {
    if ccg.grid_hidden.is_empty() {
        ccg.grid_hidden = vec![vec![false; ccg.grid_area as usize]; ccg.grids_num as usize];
    }
    &mut ccg.grid_hidden
}
pub fn subdiv_ccg_grid_hidden_free(ccg: &mut SubdivCcg) {
    ccg.grid_hidden.clear();
}

fn coord_to_ptex_coord(ccg: &SubdivCcg, coord: &SubdivCcgCoord) -> (i32, f32, f32) {
    let inv = 1.0 / (ccg.grid_size - 1) as f32;
    let grid_u = coord.x as f32 * inv;
    let grid_v = coord.y as f32 * inv;
    let face_index = ccg.grid_to_face_index(coord.grid_index);
    let face = ccg.face_range(face_index as usize);
    let corner = coord.grid_index - face.0;
    if face.1 - face.0 == 4 {
        let (u, v) = rotate_grid_to_quad(corner, grid_u, grid_v);
        (ccg.face_ptex_offset[face_index as usize], u, v)
    } else {
        (ccg.face_ptex_offset[face_index as usize] + corner, 1.0 - grid_v, 1.0 - grid_u)
    }
}

pub fn subdiv_ccg_eval_limit_positions<E: LimitEvaluator>(
    ccg: &SubdivCcg, evaluator: &E, key: &CcgKey, grid_index: i32,
    out: &mut [[f32; 3]]) {
    for y in 0..key.grid_size {
        for x in 0..key.grid_size {
            let coord = SubdivCcgCoord::new(grid_index, x, y);
            let (ptex_face, u, v) = coord_to_ptex_coord(ccg, &coord);
            out[ccg_grid_xy_to_index(key.grid_size, x, y) as usize] =
                evaluator.eval_limit_point(ptex_face, u, v);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Plane;
    impl LimitEvaluator for Plane {
        fn eval_limit_point(&self, _face: i32, u: f32, v: f32) -> [f32; 3] { [u, v, 0.0] }
        fn eval_limit_point_and_normal(&self, face: i32, u: f32, v: f32)
            -> ([f32; 3], [f32; 3]) {
            (self.eval_limit_point(face, u, v), [0.0, 0.0, 1.0])
        }
    }
    fn quad_mesh() -> CoarseMesh {
        CoarseMesh { face_offsets: vec![0, 4], corner_verts: vec![0, 1, 2, 3],
                     edges: vec![(0, 1), (1, 2), (2, 3), (3, 0)], verts_num: 4 }
    }
    fn make_ccg() -> SubdivCcg {
        // resolution 5 -> level 2 -> grid_size 3.
        let settings = SubdivToCcgSettings { resolution: 5, need_normal: true, need_mask: true };
        subdiv_to_ccg(&settings, &quad_mesh(), &Plane, None).unwrap()
    }
    #[test]
    fn creation_counters_and_key() {
        let ccg = make_ccg();
        assert_eq!(ccg.level, 2);
        assert_eq!(ccg.grid_size, 3);
        assert_eq!(ccg.grids_num, 4);
        assert_eq!(ccg.positions.len(), 36);
        assert_eq!(subdiv_ccg_topology_counters(&ccg), (36, 48, 16, 64));
        let key = subdiv_ccg_key_top_level(&ccg);
        assert_eq!(key.grid_area, 9);
        assert_eq!(key.elem_size, -1);
        assert!(subdiv_ccg_check_coord_valid(&ccg, &SubdivCcgCoord::new(3, 2, 2)));
        assert!(!subdiv_ccg_check_coord_valid(&ccg, &SubdivCcgCoord::new(4, 0, 0)));
    }
    #[test]
    fn averaging_stitches_face_centre() {
        let mut ccg = make_ccg();
        // Perturb each grid centre, then average: all centres must agree.
        let key = subdiv_ccg_key_top_level(&ccg);
        for grid in 0..4 {
            ccg.positions[grid_xy_to_vert(&key, grid, 0, 0) as usize] = [grid as f32, 0.0, 0.0];
        }
        subdiv_ccg_average_grids(&mut ccg);
        for grid in 0..4 {
            assert_eq!(ccg.positions[grid_xy_to_vert(&key, grid, 0, 0) as usize][0], 1.5);
        }
    }
    #[test]
    fn neighbors_inner_centre_and_boundary() {
        let ccg = make_ccg();
        let inner = subdiv_ccg_neighbor_coords_get(&ccg, &SubdivCcgCoord::new(0, 1, 1), false);
        assert_eq!(inner.coords.len(), 4);
        let centre = subdiv_ccg_neighbor_coords_get(&ccg, &SubdivCcgCoord::new(0, 0, 0), true);
        assert_eq!(centre.unique().len(), 4);
        assert_eq!(centre.duplicates().len(), 3);
        let boundary = subdiv_ccg_neighbor_coords_get(&ccg, &SubdivCcgCoord::new(0, 0, 1), true);
        assert_eq!(boundary.unique().len(), 4);
        assert_eq!(boundary.duplicates().len(), 1);
        for coord in &boundary.coords {
            assert!(subdiv_ccg_check_coord_valid(&ccg, coord));
        }
        // Coarse vertex corner: neighbours along its two edges.
        let vertex = subdiv_ccg_neighbor_coords_get(&ccg, &SubdivCcgCoord::new(0, 2, 2), false);
        assert_eq!(vertex.coords.len(), 2);
        for coord in &vertex.coords {
            assert!(subdiv_ccg_check_coord_valid(&ccg, coord));
        }
    }
    #[test]
    fn adjacency_boundary_and_hidden() {
        let mut ccg = make_ccg();
        let corner_verts = [0, 1, 2, 3];
        let (kind, v1, v2) = subdiv_ccg_coarse_mesh_adjacency_info_get(
            &ccg, &SubdivCcgCoord::new(0, 2, 2), &corner_verts);
        assert_eq!((kind, v1, v2), (SubdivCcgAdjacencyType::Vertex, 0, 0));
        let (kind, _, _) = subdiv_ccg_coarse_mesh_adjacency_info_get(
            &ccg, &SubdivCcgCoord::new(0, 0, 0), &corner_verts);
        assert_eq!(kind, SubdivCcgAdjacencyType::None);
        let boundary_verts = [true, false, false, false];
        let boundary_edges: HashSet<(i32, i32)> = [(0, 1)].into_iter().collect();
        assert!(subdiv_ccg_coord_is_mesh_boundary(
            &ccg, &SubdivCcgCoord::new(0, 2, 2), &corner_verts, &boundary_verts, &boundary_edges));
        assert_eq!(subdiv_ccg_grid_hidden_ensure(&mut ccg).len(), 4);
        subdiv_ccg_grid_hidden_free(&mut ccg);
        assert!(ccg.grid_hidden.is_empty());
        // Limit positions for one grid.
        let key = subdiv_ccg_key_top_level(&ccg);
        let mut out = vec![[0.0; 3]; 9];
        subdiv_ccg_eval_limit_positions(&ccg, &Plane, &key, 0, &mut out);
        assert_eq!(out[8], [0.0, 0.0, 0.0]); // grid (2,2) of corner 0 -> quad (0,0)
    }
    #[test]
    fn recalc_normals_runs_and_averages() {
        let mut ccg = make_ccg();
        subdiv_ccg_recalc_normals(&mut ccg);
        assert!(ccg.normals.iter().all(|n| n.iter().all(|c| c.is_finite())));
        subdiv_ccg_update_normals(&mut ccg, &[0]);
        subdiv_ccg_average_stitch_faces(&mut ccg, &[0]);
    }
}
