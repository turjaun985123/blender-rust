//! Mesh connectivity mapping: inverted index maps (vertex to faces,
//! edge to corners, ...), UV-vertex grouping, smooth groups and UV
//! islands built by flood-filling faces across non-boundary edges.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/mesh_mapping.cc";
pub const ORIGINAL_LINES: usize = 937;
pub const STATUS: &str = "written";

pub const ORIGINDEX_NONE: i32 = -1;
pub const STD_UV_CONNECT_LIMIT: f32 = 0.0001;

pub const MISLAND_TYPE_NONE: i16 = 0;
pub const MISLAND_TYPE_VERT: i16 = 1;
pub const MISLAND_TYPE_EDGE: i16 = 2;
pub const MISLAND_TYPE_POLY: i16 = 3;
pub const MISLAND_TYPE_LOOP: i16 = 4;

/// One entry of an element map: indices of related elements.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MeshElemMap {
    pub indices: Vec<i32>,
}

impl MeshElemMap {
    pub fn count(&self) -> usize {
        self.indices.len()
    }
}

/// Grouped indices with offsets (one more offset than groups).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GroupedSpan {
    pub offsets: Vec<i32>,
    pub indices: Vec<i32>,
}

impl GroupedSpan {
    pub fn group(&self, i: usize) -> &[i32] {
        &self.indices[self.offsets[i] as usize..self.offsets[i + 1] as usize]
    }
    pub fn groups_num(&self) -> usize {
        self.offsets.len().saturating_sub(1)
    }
    pub fn is_empty(&self) -> bool {
        self.offsets.len() <= 1
    }
}

fn reverse_offsets(values: &[i32], items_num: usize) -> Vec<i32> {
    let mut offsets = vec![0i32; items_num + 1];
    for &v in values {
        if v >= 0 && (v as usize) < items_num {
            offsets[v as usize + 1] += 1;
        }
    }
    for i in 0..items_num {
        offsets[i + 1] += offsets[i];
    }
    offsets
}

fn groups_from_values(values: &[i32], items_num: usize) -> GroupedSpan {
    let offsets = reverse_offsets(values, items_num);
    let mut indices = vec![0i32; offsets[items_num] as usize];
    let mut cursor = offsets.clone();
    for (item, &v) in values.iter().enumerate() {
        if v >= 0 && (v as usize) < items_num {
            indices[cursor[v as usize] as usize] = item as i32;
            cursor[v as usize] += 1;
        }
    }
    GroupedSpan { offsets, indices }
}

/// Vertex -> corner triangles using it.
pub fn mesh_vert_corner_tri_map_create(
    verts_num: usize,
    corner_tris: &[[i32; 3]],
    corner_verts: &[i32],
) -> Vec<MeshElemMap> {
    let mut map = vec![MeshElemMap::default(); verts_num];
    for (tri_i, tri) in corner_tris.iter().enumerate() {
        for &corner in tri {
            let vert = corner_verts[corner as usize];
            if vert >= 0 && (vert as usize) < verts_num {
                map[vert as usize].indices.push(tri_i as i32);
            }
        }
    }
    map
}

/// Source element -> final elements originating from it.
pub fn mesh_origindex_map_create(
    source_num: usize,
    final_origindex: &[i32],
) -> Vec<MeshElemMap> {
    let mut map = vec![MeshElemMap::default(); source_num];
    for (i, &orig) in final_origindex.iter().enumerate() {
        if orig != ORIGINDEX_NONE && orig >= 0 && (orig as usize) < source_num {
            map[orig as usize].indices.push(i as i32);
        }
    }
    map
}

/// Face -> its corner triangles.
pub fn mesh_origindex_map_create_corner_tri(
    face_offsets: &[i32],
    corner_tri_faces: &[i32],
) -> Vec<MeshElemMap> {
    let faces_num = face_offsets.len().saturating_sub(1);
    let mut map = vec![MeshElemMap::default(); faces_num];
    for (tri_i, &face) in corner_tri_faces.iter().enumerate() {
        if face >= 0 && (face as usize) < faces_num {
            map[face as usize].indices.push(tri_i as i32);
        }
    }
    map
}

/// Corner -> face index for every corner.
pub fn build_corner_to_face_map(face_offsets: &[i32]) -> Vec<i32> {
    let corners = face_offsets.last().copied().unwrap_or(0).max(0) as usize;
    let mut map = vec![-1i32; corners];
    for face in 0..face_offsets.len().saturating_sub(1) {
        for corner in face_offsets[face]..face_offsets[face + 1] {
            if corner >= 0 && (corner as usize) < corners {
                map[corner as usize] = face as i32;
            }
        }
    }
    map
}

pub fn build_vert_to_edge_map(edges: &[[i32; 2]], verts_num: usize) -> GroupedSpan {
    let flat: Vec<i32> = edges.iter().flat_map(|e| [e[0], e[1]]).collect();
    let offsets = reverse_offsets(&flat, verts_num);
    let mut indices = vec![0i32; offsets[verts_num] as usize];
    let mut cursor = offsets.clone();
    for (pos, &v) in flat.iter().enumerate() {
        if v >= 0 && (v as usize) < verts_num {
            indices[cursor[v as usize] as usize] = (pos / 2) as i32;
            cursor[v as usize] += 1;
        }
    }
    GroupedSpan { offsets, indices }
}

pub fn build_vert_to_face_indices(
    face_offsets: &[i32],
    corner_verts: &[i32],
    offsets: &[i32],
) -> Vec<i32> {
    let corner_to_face = build_corner_to_face_map(face_offsets);
    let mut indices = vec![0i32; corner_verts.len()];
    let mut cursor = offsets.to_vec();
    for (corner, &vert) in corner_verts.iter().enumerate() {
        if vert >= 0 && (vert as usize) + 1 < offsets.len() {
            indices[cursor[vert as usize] as usize] = corner_to_face[corner];
            cursor[vert as usize] += 1;
        }
    }
    indices
}

pub fn build_vert_to_face_map(
    face_offsets: &[i32],
    corner_verts: &[i32],
    verts_num: usize,
) -> GroupedSpan {
    let offsets = reverse_offsets(corner_verts, verts_num);
    let indices = build_vert_to_face_indices(face_offsets, corner_verts, &offsets);
    GroupedSpan { offsets, indices }
}

pub fn build_vert_to_corner_indices(corner_verts: &[i32], offsets: &[i32]) -> Vec<i32> {
    let verts_num = offsets.len().saturating_sub(1);
    groups_from_values(corner_verts, verts_num).indices
}

pub fn build_vert_to_corner_map(corner_verts: &[i32], verts_num: usize) -> GroupedSpan {
    groups_from_values(corner_verts, verts_num)
}

pub fn build_edge_to_corner_map(corner_edges: &[i32], edges_num: usize) -> GroupedSpan {
    groups_from_values(corner_edges, edges_num)
}

pub fn build_edge_to_face_map(
    face_offsets: &[i32],
    corner_edges: &[i32],
    edges_num: usize,
) -> GroupedSpan {
    let offsets = reverse_offsets(corner_edges, edges_num);
    let corner_to_face = build_corner_to_face_map(face_offsets);
    let mut indices = vec![0i32; corner_edges.len()];
    let mut cursor = offsets.clone();
    for (corner, &edge) in corner_edges.iter().enumerate() {
        if edge >= 0 && (edge as usize) < edges_num {
            indices[cursor[edge as usize] as usize] = corner_to_face[corner];
            cursor[edge as usize] += 1;
        }
    }
    GroupedSpan { offsets, indices }
}

/* UV vertices ------------------------------------------------------- */

fn cross_poly_v2(uvs: &[[f32; 2]]) -> f32 {
    let mut sum = 0.0f32;
    if uvs.is_empty() {
        return 0.0;
    }
    let mut prev = uvs[uvs.len() - 1];
    for &curr in uvs {
        sum += (curr[0] - prev[0]) * (curr[1] + prev[1]);
        prev = curr;
    }
    sum
}

/// Per-corner flag: does the corner's face wind clockwise in UV space?
pub fn calc_corner_uv_winding(face_offsets: &[i32], uv_map: &[[f32; 2]]) -> Vec<bool> {
    let corners = face_offsets.last().copied().unwrap_or(0).max(0) as usize;
    let mut winding = vec![false; corners];
    for face in 0..face_offsets.len().saturating_sub(1) {
        let range = face_offsets[face] as usize..face_offsets[face + 1] as usize;
        let w = cross_poly_v2(&uv_map[range.clone()]) < 0.0;
        for corner in range {
            winding[corner] = w;
        }
    }
    winding
}

pub fn uvs_connected(a: [f32; 2], b: [f32; 2]) -> bool {
    (a[0] - b[0]).abs() < STD_UV_CONNECT_LIMIT && (a[1] - b[1]).abs() < STD_UV_CONNECT_LIMIT
}

fn group_vert_corners_by_uv(
    vert_corners: &[i32],
    uv_map: &[[f32; 2]],
    corner_winding: &[bool],
    corner_uv_verts: &mut [i32],
) -> i32 {
    for &corner in vert_corners {
        corner_uv_verts[corner as usize] = -1;
    }
    let mut uv_verts_num = 0i32;
    for (i, &first) in vert_corners.iter().enumerate() {
        if corner_uv_verts[first as usize] != -1 {
            continue;
        }
        let uv_vert = uv_verts_num;
        uv_verts_num += 1;
        corner_uv_verts[first as usize] = uv_vert;
        for &corner in &vert_corners[i + 1..] {
            if corner_uv_verts[corner as usize] != -1 {
                continue;
            }
            if !uvs_connected(uv_map[first as usize], uv_map[corner as usize]) {
                continue;
            }
            if !corner_winding.is_empty()
                && corner_winding[first as usize] != corner_winding[corner as usize]
            {
                continue;
            }
            corner_uv_verts[corner as usize] = uv_vert;
        }
    }
    uv_verts_num
}

/// Assign each corner a UV-vertex index: corners of one vertex whose UVs
/// coincide (and optionally wind the same way) share an index.
/// Returns the total number of UV vertices.
pub fn calc_uv_verts(
    face_offsets: &[i32],
    corner_verts: &[i32],
    vert_to_corner: &GroupedSpan,
    uv_map: &[[f32; 2]],
    use_winding: bool,
    corner_uv_verts: &mut [i32],
) -> i32 {
    let winding = if use_winding {
        calc_corner_uv_winding(face_offsets, uv_map)
    } else {
        Vec::new()
    };
    let verts_num = vert_to_corner.groups_num();
    let mut counts = vec![0i32; verts_num + 1];
    for vert in 0..verts_num {
        counts[vert] = group_vert_corners_by_uv(
            vert_to_corner.group(vert),
            uv_map,
            &winding,
            corner_uv_verts,
        );
    }
    // Prefix-sum counts into per-vertex base offsets.
    let mut total = 0i32;
    for vert in 0..verts_num {
        let count = counts[vert];
        counts[vert] = total;
        total += count;
    }
    counts[verts_num] = total;
    for corner in 0..corner_verts.len() {
        corner_uv_verts[corner] += counts[corner_verts[corner] as usize];
    }
    total
}

/* Islands / smooth groups ------------------------------------------- */

pub struct IslandsResult {
    pub face_groups: Vec<i32>,
    pub tot_group: i32,
    pub edge_boundaries: Vec<bool>,
    pub num_edge_boundaries: i32,
}

fn exclude_boundary_bits(
    face_groups: &[i32],
    faces_from_item: &[i32],
    current_id: i32,
    overflowed_id: i32,
    mask: &mut i32,
) {
    for &face in faces_from_item {
        let bit = face_groups[face as usize];
        if bit != 0 && bit != current_id && bit != overflowed_id && (*mask & bit) == 0 {
            *mask |= bit;
        }
    }
}

/// Flood-fill faces into islands; `is_boundary(face, corner, edge,
/// edge_users)` decides whether crossing an edge leaves the island.
/// With `use_bitflags`, group ids are single bits chosen to differ from
/// neighbouring groups (smooth-group export format); overflowed groups
/// end up as 0.
#[allow(clippy::too_many_arguments)]
pub fn face_edge_loop_islands_calc<F>(
    edges_num: usize,
    verts_num: usize,
    face_offsets: &[i32],
    corner_edges: &[i32],
    corner_verts: &[i32],
    use_bitflags: bool,
    use_boundary_vertices_for_bitflags: bool,
    is_boundary: F,
    want_edge_boundaries: bool,
) -> IslandsResult
where
    F: Fn(i32, i32, i32, &[i32]) -> bool,
{
    let faces_num = face_offsets.len().saturating_sub(1);
    let mut result = IslandsResult {
        face_groups: vec![0; faces_num],
        tot_group: 0,
        edge_boundaries: if want_edge_boundaries {
            vec![false; edges_num]
        } else {
            Vec::new()
        },
        num_edge_boundaries: 0,
    };
    if faces_num == 0 {
        return result;
    }
    let edge_to_face = build_edge_to_face_map(face_offsets, corner_edges, edges_num);
    let vert_to_face = if use_bitflags && verts_num > 0 {
        build_vert_to_face_map(face_offsets, corner_verts, verts_num)
    } else {
        GroupedSpan::default()
    };

    const TEMP_ID: i32 = 3;
    const OVERFLOWED_ID: i32 = 5;
    let mut tot_group = 0i32;
    let mut overflow = false;
    let mut face_prev = 0usize;

    loop {
        let mut start = face_prev;
        while start < faces_num && result.face_groups[start] != 0 {
            start += 1;
        }
        if start == faces_num {
            break;
        }
        face_prev = start + 1;
        let group_id = if use_bitflags {
            TEMP_ID
        } else {
            tot_group += 1;
            tot_group
        };
        let mut bit_mask = 0i32;
        let mut stack: Vec<i32> = vec![start as i32];
        result.face_groups[start] = group_id;
        let mut cursor = 0usize;
        while cursor < stack.len() {
            let face = stack[cursor] as usize;
            cursor += 1;
            for corner in face_offsets[face]..face_offsets[face + 1] {
                let edge = corner_edges[corner as usize];
                if edge < 0 || (edge as usize) >= edges_num {
                    continue;
                }
                let users = edge_to_face.group(edge as usize);
                if !is_boundary(face as i32, corner, edge, users) {
                    for &other in users {
                        if result.face_groups[other as usize] == 0 {
                            result.face_groups[other as usize] = group_id;
                            stack.push(other);
                        }
                    }
                } else {
                    if want_edge_boundaries && !result.edge_boundaries[edge as usize] {
                        result.edge_boundaries[edge as usize] = true;
                        result.num_edge_boundaries += 1;
                    }
                    if use_bitflags {
                        exclude_boundary_bits(
                            &result.face_groups,
                            users,
                            group_id,
                            OVERFLOWED_ID,
                            &mut bit_mask,
                        );
                        if use_boundary_vertices_for_bitflags && !vert_to_face.is_empty() {
                            let vert = corner_verts[corner as usize];
                            if vert >= 0 && (vert as usize) < verts_num {
                                exclude_boundary_bits(
                                    &result.face_groups,
                                    vert_to_face.group(vert as usize),
                                    group_id,
                                    OVERFLOWED_ID,
                                    &mut bit_mask,
                                );
                            }
                        }
                    }
                }
            }
        }
        if use_bitflags {
            let mut gid_bit = 0i32;
            let mut final_id: i32 = 1;
            while (final_id & bit_mask) != 0 && gid_bit < 32 {
                gid_bit += 1;
                final_id <<= 1;
            }
            if gid_bit > 31 {
                final_id = OVERFLOWED_ID;
                overflow = true;
            }
            tot_group = tot_group.max(gid_bit);
            for &face in &stack {
                result.face_groups[face as usize] = final_id;
            }
        }
    }
    if use_bitflags {
        tot_group += 1;
    }
    if overflow {
        for group in result.face_groups.iter_mut() {
            if *group == OVERFLOWED_ID {
                *group = 0;
            }
        }
        tot_group += 1;
    }
    result.tot_group = tot_group;
    result
}

fn calc_smoothgroups(
    edges_num: usize,
    verts_num: usize,
    face_offsets: &[i32],
    corner_edges: &[i32],
    corner_verts: &[i32],
    sharp_edges: &[bool],
    sharp_faces: &[bool],
    use_bitflags: bool,
    use_boundary_vertices: bool,
) -> (Vec<i32>, i32) {
    let face_is_smooth = |i: i32| sharp_faces.is_empty() || !sharp_faces[i as usize];
    let result = face_edge_loop_islands_calc(
        edges_num,
        verts_num,
        face_offsets,
        corner_edges,
        corner_verts,
        use_bitflags,
        use_boundary_vertices,
        |face, _corner, edge, users| {
            let edge_sharp = !sharp_edges.is_empty() && sharp_edges[edge as usize];
            if face_is_smooth(face) && !edge_sharp && users.len() == 2 {
                let other = if face == users[0] { users[1] } else { users[0] };
                !face_is_smooth(other)
            } else {
                true
            }
        },
        false,
    );
    (result.face_groups, result.tot_group)
}

pub fn mesh_calc_smoothgroups(
    edges_num: usize,
    face_offsets: &[i32],
    corner_edges: &[i32],
    sharp_edges: &[bool],
    sharp_faces: &[bool],
) -> (Vec<i32>, i32) {
    calc_smoothgroups(
        edges_num,
        0,
        face_offsets,
        corner_edges,
        &[],
        sharp_edges,
        sharp_faces,
        false,
        false,
    )
}

#[allow(clippy::too_many_arguments)]
pub fn mesh_calc_smoothgroups_bitflags(
    edges_num: usize,
    verts_num: usize,
    face_offsets: &[i32],
    corner_edges: &[i32],
    corner_verts: &[i32],
    sharp_edges: &[bool],
    sharp_faces: &[bool],
    use_boundary_vertices: bool,
) -> (Vec<i32>, i32) {
    calc_smoothgroups(
        edges_num,
        verts_num,
        face_offsets,
        corner_edges,
        corner_verts,
        sharp_edges,
        sharp_faces,
        true,
        use_boundary_vertices,
    )
}

/* Island store -------------------------------------------------------- */

#[derive(Clone, Debug, Default)]
pub struct MeshIslandStore {
    pub item_type: i16,
    pub items_to_islands: Vec<i32>,
    pub island_type: i16,
    pub islands: Vec<MeshElemMap>,
    pub innercut_type: i16,
    pub innercuts: Vec<MeshElemMap>,
}

impl MeshIslandStore {
    pub fn init(&mut self, item_type: i16, items_num: usize, island_type: i16, innercut_type: i16) {
        debug_assert!((MISLAND_TYPE_VERT..=MISLAND_TYPE_LOOP).contains(&item_type));
        debug_assert!((MISLAND_TYPE_VERT..=MISLAND_TYPE_LOOP).contains(&island_type));
        self.item_type = item_type;
        self.items_to_islands = vec![-1; items_num];
        self.island_type = island_type;
        self.islands.clear();
        self.innercut_type = innercut_type;
        self.innercuts.clear();
    }

    pub fn clear(&mut self) {
        self.item_type = MISLAND_TYPE_NONE;
        self.items_to_islands.clear();
        self.island_type = MISLAND_TYPE_NONE;
        self.islands.clear();
        self.innercut_type = MISLAND_TYPE_NONE;
        self.innercuts.clear();
    }

    pub fn free(&mut self) {
        self.clear();
    }

    pub fn add(
        &mut self,
        items_indices: &[i32],
        island_item_indices: &[i32],
        innercut_item_indices: &[i32],
    ) {
        let island_index = self.islands.len() as i32;
        for &item in items_indices {
            if item >= 0 && (item as usize) < self.items_to_islands.len() {
                self.items_to_islands[item as usize] = island_index;
            }
        }
        self.islands.push(MeshElemMap {
            indices: island_item_indices.to_vec(),
        });
        self.innercuts.push(MeshElemMap {
            indices: innercut_item_indices.to_vec(),
        });
    }

    pub fn islands_num(&self) -> usize {
        self.islands.len()
    }
}

/// UV islands: faces grouped across non-seam edges, with inner cuts
/// (boundary edges used twice by one island) recorded per island.
pub fn mesh_calc_islands_loop_face_edgeseam(
    edges_num: usize,
    uv_seams: &[bool],
    face_offsets: &[i32],
    corner_edges: &[i32],
    store: &mut MeshIslandStore,
) -> bool {
    store.clear();
    store.init(
        MISLAND_TYPE_LOOP,
        corner_edges.len(),
        MISLAND_TYPE_POLY,
        MISLAND_TYPE_EDGE,
    );
    let result = face_edge_loop_islands_calc(
        edges_num,
        0,
        face_offsets,
        corner_edges,
        &[],
        false,
        false,
        |_face, _corner, edge, _users| {
            !uv_seams.is_empty() && uv_seams[edge as usize]
        },
        true,
    );
    if result.tot_group == 0 {
        return false;
    }
    let faces_num = face_offsets.len().saturating_sub(1);
    for group in 1..=result.tot_group {
        let mut face_indices = Vec::new();
        let mut loop_indices = Vec::new();
        let mut innercuts = Vec::new();
        let mut boundary_count = vec![0u8; edges_num];
        for face in 0..faces_num {
            if result.face_groups[face] != group {
                continue;
            }
            face_indices.push(face as i32);
            for corner in face_offsets[face]..face_offsets[face + 1] {
                loop_indices.push(corner);
                let edge = corner_edges[corner as usize];
                if edge >= 0
                    && (edge as usize) < edges_num
                    && result.edge_boundaries[edge as usize]
                    && boundary_count[edge as usize] < 2
                {
                    boundary_count[edge as usize] += 1;
                    if boundary_count[edge as usize] == 2 {
                        innercuts.push(edge);
                    }
                }
            }
        }
        store.add(&loop_indices, &face_indices, &innercuts);
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    // Two quads sharing edge 1: verts 0..5, faces (0,1,2,3) (1,4,5,2).
    fn two_quads() -> (Vec<i32>, Vec<i32>, Vec<i32>) {
        let offsets = vec![0, 4, 8];
        let corner_verts = vec![0, 1, 2, 3, 1, 4, 5, 2];
        // edges: 0:0-1 1:1-2 2:2-3 3:3-0 4:1-4 5:4-5 6:5-2
        let corner_edges = vec![0, 1, 2, 3, 4, 5, 6, 1];
        (offsets, corner_verts, corner_edges)
    }

    #[test]
    fn inverted_maps() {
        let (offsets, cv, ce) = two_quads();
        assert_eq!(build_corner_to_face_map(&offsets), vec![0, 0, 0, 0, 1, 1, 1, 1]);
        let v2f = build_vert_to_face_map(&offsets, &cv, 6);
        assert_eq!(v2f.group(1), &[0, 1]);
        let e2f = build_edge_to_face_map(&offsets, &ce, 7);
        assert_eq!(e2f.group(1), &[0, 1]);
        let v2c = build_vert_to_corner_map(&cv, 6);
        assert_eq!(v2c.group(2), &[2, 7]);
    }

    #[test]
    fn smoothgroups_split_on_sharp_edge() {
        let (offsets, _cv, ce) = two_quads();
        let (groups, total) = mesh_calc_smoothgroups(7, &offsets, &ce, &[], &[]);
        assert_eq!(total, 1);
        assert_eq!(groups, vec![1, 1]);
        let mut sharp = vec![false; 7];
        sharp[1] = true;
        let (groups, total) = mesh_calc_smoothgroups(7, &offsets, &ce, &sharp, &[]);
        assert_eq!(total, 2);
        assert_ne!(groups[0], groups[1]);
        let (bits, _) =
            mesh_calc_smoothgroups_bitflags(7, 6, &offsets, &ce, &_cv, &sharp, &[], true);
        assert_eq!(bits[0] & bits[1], 0);
        assert!(bits.iter().all(|b| b.count_ones() == 1));
    }

    #[test]
    fn uv_islands_and_uv_verts() {
        let (offsets, cv, ce) = two_quads();
        let mut seams = vec![false; 7];
        seams[1] = true;
        let mut store = MeshIslandStore::default();
        assert!(mesh_calc_islands_loop_face_edgeseam(7, &seams, &offsets, &ce, &mut store));
        assert_eq!(store.islands_num(), 2);
        assert_eq!(store.items_to_islands.len(), 8);

        let uv = vec![[0.0, 0.0]; 8];
        let v2c = build_vert_to_corner_map(&cv, 6);
        let mut uv_verts = vec![0; 8];
        let total = calc_uv_verts(&offsets, &cv, &v2c, &uv, false, &mut uv_verts);
        assert_eq!(total, 6);
        assert_eq!(uv_verts[1], uv_verts[4]);
    }

    #[test]
    fn origindex_maps() {
        let map = mesh_origindex_map_create(3, &[0, -1, 0, 2]);
        assert_eq!(map[0].indices, vec![0, 2]);
        assert_eq!(map[1].count(), 0);
        let tri_map = mesh_vert_corner_tri_map_create(3, &[[0, 1, 2]], &[0, 1, 2]);
        assert_eq!(tri_map[1].indices, vec![0]);
    }
}
