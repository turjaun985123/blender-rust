// Multires unsubdivide ("rebuild subdivisions"): find a coarser base
// mesh inside an all-quad subdivided mesh by tagging face-center
// vertices via diagonal flood fill, dissolve centers and edge midpoints,
// then extract object-space grids by walking the original mesh lattice.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/multires_unsubdivide.cc";
pub const ORIGINAL_LINES: usize = 1361;
pub const STATUS: &str = "written-partial: BMesh dissolve operators and CustomData index layers are replaced by direct graph construction on an owned mesh; pole/diagonal tagging, validity, base-mesh building, lattice grid extraction and rebuild level bookkeeping are implemented";

pub type Vec3 = [f32; 3];
use std::collections::{HashMap, HashSet, VecDeque};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mesh {
    pub positions: Vec<Vec3>,
    pub faces: Vec<Vec<i32>>,
}
impl Mesh {
    pub fn corners_num(&self) -> usize {
        self.faces.iter().map(|f| f.len()).sum()
    }
    fn edge_set(&self) -> HashSet<(i32, i32)> {
        let mut set = HashSet::new();
        for face in &self.faces {
            for i in 0..face.len() {
                let a = face[i];
                let b = face[(i + 1) % face.len()];
                set.insert((a.min(b), a.max(b)));
            }
        }
        set
    }
    fn vert_faces(&self) -> Vec<Vec<usize>> {
        let mut out = vec![Vec::new(); self.positions.len()];
        for (fi, face) in self.faces.iter().enumerate() {
            for &v in face {
                if let Some(list) = out.get_mut(v as usize) {
                    list.push(fi);
                }
            }
        }
        out
    }
    fn vert_neighbors(&self) -> Vec<Vec<i32>> {
        let mut out: Vec<HashSet<i32>> = vec![HashSet::new(); self.positions.len()];
        for face in &self.faces {
            for i in 0..face.len() {
                let a = face[i];
                let b = face[(i + 1) % face.len()];
                if let Some(s) = out.get_mut(a as usize) {
                    s.insert(b);
                }
                if let Some(s) = out.get_mut(b as usize) {
                    s.insert(a);
                }
            }
        }
        out.into_iter()
            .map(|s| {
                let mut v: Vec<i32> = s.into_iter().collect();
                v.sort_unstable();
                v
            })
            .collect()
    }
    /// Boundary vertex: some incident edge belongs to only one face.
    fn boundary_verts(&self) -> Vec<bool> {
        let mut edge_face_count: HashMap<(i32, i32), usize> = HashMap::new();
        for face in &self.faces {
            for i in 0..face.len() {
                let a = face[i];
                let b = face[(i + 1) % face.len()];
                *edge_face_count.entry((a.min(b), a.max(b))).or_insert(0) += 1;
            }
        }
        let mut out = vec![false; self.positions.len()];
        for ((a, b), &count) in &edge_face_count {
            if count == 1 {
                out[*a as usize] = true;
                out[*b as usize] = true;
            }
        }
        out
    }
}

pub fn is_vertex_pole_three(mesh: &Mesh, v: usize) -> bool {
    !mesh.boundary_verts()[v] && mesh.vert_neighbors()[v].len() == 3
}
pub fn is_vertex_pole(mesh: &Mesh, v: usize) -> bool {
    let degree = mesh.vert_neighbors()[v].len();
    !mesh.boundary_verts()[v] && (degree == 3 || degree > 4)
}

/// First pole in a disconnected element, preferring 3-poles.
pub fn find_any_pole(mesh: &Mesh, elem_id: &[i32], elem: i32) -> Option<usize> {
    let boundary = mesh.boundary_verts();
    let neighbors = mesh.vert_neighbors();
    let mut pole = None;
    for v in 0..mesh.positions.len() {
        if elem_id.get(v) != Some(&elem) || boundary[v] {
            continue;
        }
        if neighbors[v].len() == 3 {
            return Some(v);
        }
        if neighbors[v].len() > 4 {
            pole = Some(v);
        }
    }
    pole
}

pub fn is_all_quads(mesh: &Mesh) -> bool {
    if mesh.faces.len() < 3 {
        return false;
    }
    if mesh.faces.iter().any(|f| f.len() != 4) {
        return false;
    }
    // No wire/loose vertices.
    let neighbors = mesh.vert_neighbors();
    neighbors.iter().all(|n| !n.is_empty())
}

/// Diagonal of a quad: same face, no shared edge.
fn diagonals_of(mesh: &Mesh, vert_faces: &[Vec<usize>], edges: &HashSet<(i32, i32)>, v: i32) -> Vec<i32> {
    let mut out = Vec::new();
    for &fi in &vert_faces[v as usize] {
        for &other in &mesh.faces[fi] {
            if other != v && !edges.contains(&(v.min(other), v.max(other))) {
                out.push(other);
            }
        }
    }
    out
}

/// Flood-tag face-center candidates: diagonals of the initial vertex,
/// then repeatedly diagonals-of-diagonals.
pub fn face_center_vertex_tag(mesh: &Mesh, initial: usize) -> Vec<bool> {
    let vert_faces = mesh.vert_faces();
    let edges = mesh.edge_set();
    let mut tagged = vec![false; mesh.positions.len()];
    let mut visited = vec![false; mesh.positions.len()];
    let mut queue: VecDeque<i32> = VecDeque::new();
    for d in diagonals_of(mesh, &vert_faces, &edges, initial as i32) {
        if !visited[d as usize] {
            visited[d as usize] = true;
            tagged[d as usize] = true;
            queue.push_back(d);
        }
    }
    while let Some(from) = queue.pop_front() {
        for diag in diagonals_of(mesh, &vert_faces, &edges, from) {
            for next in diagonals_of(mesh, &vert_faces, &edges, diag) {
                if !visited[next as usize] {
                    visited[next as usize] = true;
                    tagged[next as usize] = true;
                    queue.push_back(next);
                }
            }
        }
    }
    tagged
}

/// Valid solution: no tagged boundary vertex, no two tagged vertices in
/// one face, and every boundary vertex touches a tagged vertex.
pub fn is_center_vertex_tag_valid(
    mesh: &Mesh,
    tagged: &[bool],
    elem_id: &[i32],
    elem: i32,
) -> bool {
    let boundary = mesh.boundary_verts();
    let vert_faces = mesh.vert_faces();
    for v in 0..mesh.positions.len() {
        if elem_id.get(v) != Some(&elem) {
            continue;
        }
        let mut any_tagged_neighbor = false;
        for &fi in &vert_faces[v] {
            for &other in &mesh.faces[fi] {
                if other as usize != v && tagged[other as usize] {
                    any_tagged_neighbor = true;
                    if tagged[v] {
                        return false;
                    }
                }
            }
        }
        if tagged[v] && boundary[v] {
            return false;
        }
        if boundary[v] && !any_tagged_neighbor {
            return false;
        }
    }
    true
}

/// Connected-component id per vertex; returns (ids, component count).
pub fn init_elem_ids(mesh: &Mesh) -> (Vec<i32>, i32) {
    let neighbors = mesh.vert_neighbors();
    let mut ids = vec![-1i32; mesh.positions.len()];
    let mut current = 0i32;
    for start in 0..mesh.positions.len() {
        if ids[start] != -1 {
            continue;
        }
        let mut queue = VecDeque::from([start]);
        ids[start] = current;
        while let Some(v) = queue.pop_front() {
            for &n in &neighbors[v] {
                if ids[n as usize] == -1 {
                    ids[n as usize] = current;
                    queue.push_back(n as usize);
                }
            }
        }
        current += 1;
    }
    (ids, current)
}

/// Try pole first, then each vertex of the element's first face.
pub fn tag_disconnected_element(
    mesh: &Mesh,
    elem_id: &[i32],
    elem: i32,
    tagged: &mut [bool],
) -> bool {
    let mut candidates: Vec<usize> = Vec::new();
    if let Some(pole) = find_any_pole(mesh, elem_id, elem) {
        candidates.push(pole);
    }
    if let Some(face) = mesh
        .faces
        .iter()
        .find(|f| f.iter().any(|&v| elem_id[v as usize] == elem))
    {
        candidates.extend(face.iter().map(|&v| v as usize));
    }
    for candidate in candidates {
        let attempt = face_center_vertex_tag(mesh, candidate);
        // Merge into a trial copy restricted to this element.
        let mut trial = tagged.to_vec();
        for v in 0..mesh.positions.len() {
            if elem_id[v] == elem {
                trial[v] = attempt[v];
            }
        }
        if is_center_vertex_tag_valid(mesh, &trial, elem_id, elem) {
            tagged.copy_from_slice(&trial);
            return true;
        }
    }
    false
}

/// Build the one-level-down base mesh from center tags: base vertices are
/// those neither tagged nor edge-adjacent to a tagged center; each base
/// face is the quad of corner vertices around one tagged center, ordered
/// by walking its incident faces. Returns (base mesh, base->orig map).
pub fn build_base_mesh_from_tags(mesh: &Mesh, tagged: &[bool]) -> (Mesh, Vec<i32>) {
    let neighbors = mesh.vert_neighbors();
    let vert_faces = mesh.vert_faces();
    let edges = mesh.edge_set();
    let is_base_vert = |v: usize| {
        !tagged[v] && !neighbors[v].iter().any(|&n| tagged[n as usize])
    };
    let mut orig_to_base = vec![-1i32; mesh.positions.len()];
    let mut base_to_orig = Vec::new();
    let mut positions = Vec::new();
    for v in 0..mesh.positions.len() {
        if is_base_vert(v) {
            orig_to_base[v] = positions.len() as i32;
            base_to_orig.push(v as i32);
            positions.push(mesh.positions[v]);
        }
    }
    let mut faces = Vec::new();
    for center in 0..mesh.positions.len() {
        if !tagged[center] {
            continue;
        }
        // Corner verts are the diagonals of the center, one per incident
        // face; order them around the center by face adjacency.
        let mut corners: Vec<i32> = Vec::new();
        for &fi in &vert_faces[center] {
            for &other in &mesh.faces[fi] {
                if other as usize != center
                    && !edges.contains(&((center as i32).min(other), (center as i32).max(other)))
                    && is_base_vert(other as usize)
                    && !corners.contains(&other)
                {
                    corners.push(other);
                }
            }
        }
        if corners.len() != 4 {
            continue;
        }
        // Order corners around the center: consecutive base corners
        // share an edge-midpoint neighbour (a neighbour of both corners
        // that is itself adjacent to the center). They never share a
        // subdivided face -- each such face holds exactly one corner.
        let mut ordered = vec![corners[0]];
        let mut remaining: Vec<i32> = corners[1..].to_vec();
        while !remaining.is_empty() {
            let last = *ordered.last().unwrap();
            let pos = remaining.iter().position(|&c| {
                neighbors[last as usize].iter().any(|&mid| {
                    neighbors[center].contains(&mid)
                        && neighbors[c as usize].contains(&mid)
                })
            });
            match pos {
                Some(i) => ordered.push(remaining.remove(i)),
                None => break,
            }
        }
        if ordered.len() == 4 {
            faces.push(
                ordered
                    .iter()
                    .map(|&v| orig_to_base[v as usize])
                    .collect::<Vec<i32>>(),
            );
        }
    }
    (Mesh { positions, faces }, base_to_orig)
}

/// One unsubdivide level; `None` when no valid solution exists.
pub fn unsubdivide_single_level(mesh: &Mesh) -> Option<(Mesh, Vec<i32>)> {
    if !is_all_quads(mesh) {
        return None;
    }
    let (elem_id, tot_ids) = init_elem_ids(mesh);
    let mut tagged = vec![false; mesh.positions.len()];
    for elem in 0..tot_ids {
        if !tag_disconnected_element(mesh, &elem_id, elem, &mut tagged) {
            return None;
        }
    }
    Some(build_base_mesh_from_tags(mesh, &tagged))
}

/// Straight-through step: from `v` along edge to `w`, then the edge at
/// `w` sharing no face with the incoming edge. Returns next vertex.
pub fn edge_step(mesh: &Mesh, v: i32, w: i32) -> Option<i32> {
    let vert_faces = mesh.vert_faces();
    let neighbors = mesh.vert_neighbors();
    let incoming_faces: HashSet<usize> = vert_faces[v as usize]
        .iter()
        .copied()
        .filter(|&fi| mesh.faces[fi].contains(&w))
        .collect();
    for &candidate in &neighbors[w as usize] {
        if candidate == v {
            continue;
        }
        let shares = vert_faces[w as usize]
            .iter()
            .any(|fi| incoming_faces.contains(fi) && mesh.faces[*fi].contains(&candidate));
        if !shares {
            return Some(candidate);
        }
    }
    None
}

/// Walk `steps` lattice steps from `start` heading toward `next`
/// (first step is start->next, then straight through).
pub fn walk_lattice(mesh: &Mesh, start: i32, next: i32, steps: usize) -> Option<i32> {
    if steps == 0 {
        return Some(start);
    }
    let (mut prev, mut cur) = (start, next);
    for _ in 1..steps {
        let following = edge_step(mesh, prev, cur)?;
        prev = cur;
        cur = following;
    }
    Some(cur)
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct UnsubdivideGrid {
    pub grid_index: i32,
    pub grid_size: i32,
    pub grid_co: Vec<Vec3>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct UnsubdivideInfo {
    pub unsupported_grid_count: i32,
}

#[derive(Clone, Debug, Default)]
pub struct UnsubdivideContext {
    pub original_mesh: Option<Mesh>,
    pub num_original_levels: i32,
    pub base_mesh: Option<Mesh>,
    pub max_new_levels: i32,
    pub num_new_levels: i32,
    pub num_total_levels: i32,
    pub base_mesh_grids: Vec<UnsubdivideGrid>,
    pub base_to_orig_vmap: Vec<i32>,
}

impl UnsubdivideContext {
    pub fn init(original_mesh: Mesh, totlvl: i8, max_new_levels: i32) -> Self {
        Self {
            original_mesh: Some(original_mesh),
            num_original_levels: i32::from(totlvl),
            max_new_levels,
            ..Default::default()
        }
    }
    pub fn total_grid_size(&self) -> i32 {
        if self.num_total_levels <= 0 {
            0
        } else {
            (1 << (self.num_total_levels - 1)) + 1
        }
    }
}

/// Extract one corner grid by walking the original lattice: x toward the
/// next base corner, y toward the previous base corner. Grid element
/// (0,0) is the face-center side, (max,max) the corner vertex itself,
/// matching multires grid orientation.
pub fn extract_grid(
    original: &Mesh,
    base_to_orig: &[i32],
    base_face: &[i32],
    corner: usize,
    grid_size: usize,
) -> Option<Vec<Vec3>> {
    let n = base_face.len();
    let corner_vert = base_to_orig[base_face[corner] as usize];
    let next_vert = base_to_orig[base_face[(corner + 1) % n] as usize];
    let prev_vert = base_to_orig[base_face[(corner + n - 1) % n] as usize];
    if grid_size == 0 {
        return None;
    }
    // The corner grid spans half of each base edge: `steps` lattice
    // steps from the corner to the edge midpoint / face center, so the
    // neighbouring base corners are `2 * steps` straight steps away.
    let steps = grid_size - 1;
    if steps == 0 {
        return Some(vec![original.positions[corner_vert as usize]]);
    }
    let neighbors = original.vert_neighbors();
    let first_toward = |target: i32| -> Option<i32> {
        neighbors[corner_vert as usize]
            .iter()
            .copied()
            .find(|&nb| walk_lattice(original, corner_vert, nb, 2 * steps) == Some(target))
    };
    let toward_next = first_toward(next_vert)?;
    let toward_prev = first_toward(prev_vert)?;
    if toward_next == toward_prev {
        return None;
    }
    // Assign lattice coordinates (u toward next corner, v toward prev
    // corner) over the base face's subdivided patch by quad
    // parallelogram propagation: in a quad v0,v1,v2,v3 the coordinates
    // satisfy c0 + c2 == c1 + c3, so three known corners fix the
    // fourth. Seeding only the corner and its two axis neighbours
    // confines propagation to this base face (outside quads never
    // reach three known corners), and the [0, 2*steps] box rejects
    // any wrap-around assignment from poles elsewhere.
    let limit = (2 * steps) as i32;
    let mut coord: HashMap<i32, (i32, i32)> = HashMap::new();
    coord.insert(corner_vert, (0, 0));
    coord.insert(toward_next, (1, 0));
    coord.insert(toward_prev, (0, 1));
    loop {
        let mut changed = false;
        for face in &original.faces {
            if face.len() != 4 {
                continue;
            }
            let known: Vec<Option<(i32, i32)>> =
                face.iter().map(|v| coord.get(v).copied()).collect();
            if known.iter().filter(|k| k.is_some()).count() != 3 {
                continue;
            }
            let missing = known.iter().position(|k| k.is_none()).unwrap();
            let a = known[(missing + 1) % 4].unwrap();
            let b = known[(missing + 3) % 4].unwrap();
            let opp = known[(missing + 2) % 4].unwrap();
            let c = (a.0 + b.0 - opp.0, a.1 + b.1 - opp.1);
            if (0..=limit).contains(&c.0) && (0..=limit).contains(&c.1) {
                coord.insert(face[missing], c);
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    let mut by_coord: HashMap<(i32, i32), i32> = HashMap::new();
    for (vert, c) in coord {
        by_coord.entry(c).or_insert(vert);
    }
    // Grid (x, y) is offset (steps - x) toward next and (steps - y)
    // toward prev from the corner: (max, max) is the corner itself,
    // (0, 0) the face center.
    let mut grid = vec![[0.0; 3]; grid_size * grid_size];
    for y in 0..grid_size {
        for x in 0..grid_size {
            let c = ((steps - x) as i32, (steps - y) as i32);
            let vert = by_coord.get(&c)?;
            grid[y * grid_size + x] = original.positions[*vert as usize];
        }
    }
    Some(grid)
}

/// Unsubdivide as many levels as possible (up to the cap), then extract
/// grids at the total level. False when no level could be recovered.
pub fn unsubdivide_to_basemesh(
    ctx: &mut UnsubdivideContext,
    info: &mut UnsubdivideInfo,
) -> bool {
    let Some(original) = ctx.original_mesh.clone() else {
        return false;
    };
    let mut current = original.clone();
    // Map current-mesh vertex -> original vertex, composed per level.
    let mut current_to_orig: Vec<i32> = (0..current.positions.len() as i32).collect();
    ctx.num_new_levels = 0;
    let mut levels_left = ctx.max_new_levels;
    while levels_left > 0 {
        let Some((base, base_to_current)) = unsubdivide_single_level(&current) else {
            break;
        };
        current_to_orig = base_to_current
            .iter()
            .map(|&v| current_to_orig[v as usize])
            .collect();
        current = base;
        ctx.num_new_levels += 1;
        levels_left -= 1;
    }
    if ctx.num_new_levels == 0 {
        return false;
    }
    ctx.num_total_levels = ctx.num_new_levels + ctx.num_original_levels;
    ctx.base_to_orig_vmap = current_to_orig;
    // Extract grids. When original grids already existed, the caller has
    // converted them to object space in the original mesh positions, so
    // lattice extraction from positions remains the source here.
    let grid_size = ctx.total_grid_size().max(2) as usize;
    let mut grids = Vec::new();
    let mut grid_index = 0i32;
    for face in &current.faces {
        for corner in 0..face.len() {
            match extract_grid(&original, &ctx.base_to_orig_vmap, face, corner, grid_size) {
                Some(grid_co) => grids.push(UnsubdivideGrid {
                    grid_index,
                    grid_size: grid_size as i32,
                    grid_co,
                }),
                None => {
                    info.unsupported_grid_count += 1;
                    grids.push(UnsubdivideGrid {
                        grid_index,
                        grid_size: grid_size as i32,
                        grid_co: vec![[0.0; 3]; grid_size * grid_size],
                    });
                }
            }
            grid_index += 1;
        }
    }
    ctx.base_mesh_grids = grids;
    ctx.base_mesh = Some(current);
    true
}

/// Modifier level update after a successful rebuild; returns levels
/// rebuilt. Render level always rises; viewport/sculpt either reset to
/// the new base (0) or rise with the recovered levels.
pub fn rebuild_levels(
    lvl: &mut i8,
    sculptlvl: &mut i8,
    renderlvl: &mut i8,
    totlvl: &mut i8,
    num_new_levels: i32,
    num_total_levels: i32,
    switch_view_to_lower_level: bool,
) -> i32 {
    *totlvl = num_total_levels as i8;
    if switch_view_to_lower_level {
        *sculptlvl = 0;
        *lvl = 0;
    } else {
        *sculptlvl += num_new_levels as i8;
        *lvl += num_new_levels as i8;
    }
    *renderlvl += num_new_levels as i8;
    num_new_levels
}

pub fn report_if_needed(info: &UnsubdivideInfo) -> Option<String> {
    if info.unsupported_grid_count != 0 {
        Some(format!(
            "{} grid(s) with unexpected topology found, multi-res data will be incomplete",
            info.unsupported_grid_count
        ))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// 3x3-vertex single quad subdivided once: 4 quads, center vertex 4.
    fn subdivided_quad() -> Mesh {
        let mut positions = Vec::new();
        for y in 0..3 {
            for x in 0..3 {
                positions.push([x as f32, y as f32, 0.0]);
            }
        }
        // Four quads around center (1,1)=index 4; need >=3 faces total.
        let faces = vec![
            vec![0, 1, 4, 3],
            vec![1, 2, 5, 4],
            vec![4, 5, 8, 7],
            vec![3, 4, 7, 6],
        ];
        Mesh { positions, faces }
    }
    #[test]
    fn single_level_recovers_base_quad() {
        let mesh = subdivided_quad();
        let (base, map) = unsubdivide_single_level(&mesh).expect("solution");
        assert_eq!(base.positions.len(), 4);
        assert_eq!(base.faces.len(), 1);
        assert_eq!(map.len(), 4);
    }
    #[test]
    fn to_basemesh_extracts_grids() {
        let mut ctx = UnsubdivideContext::init(subdivided_quad(), 0, 4);
        let mut info = UnsubdivideInfo::default();
        assert!(unsubdivide_to_basemesh(&mut ctx, &mut info));
        assert_eq!(ctx.num_new_levels, 1);
        assert_eq!(ctx.base_mesh_grids.len(), 4);
        // Corner grid (1,1) element is a base corner position.
        let g = &ctx.base_mesh_grids[0];
        assert_eq!(g.grid_size, 2);
        assert!(g.grid_co.contains(&[1.0, 1.0, 0.0])); // center at (0,0)
    }
    #[test]
    fn non_quad_rejected() {
        let mesh = Mesh {
            positions: vec![[0.0; 3]; 3],
            faces: vec![vec![0, 1, 2]],
        };
        assert!(unsubdivide_single_level(&mesh).is_none());
    }
}
