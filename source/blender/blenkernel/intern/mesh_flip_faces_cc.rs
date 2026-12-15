//! Face winding flip: reverse selected faces in place, keeping the first
//! corner fixed so corner-domain data stays aligned with its vertex.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/mesh_flip_faces.cc";
pub const ORIGINAL_LINES: usize = 107;
pub const STATUS: &str = "written-partial: generic attribute storage and the four named CustomData corner layers (loop tangent, grid paint mask, origspace loop) are represented as caller-supplied typed corner slices via flip_corner_data/flip_custom_data_layers; MDisps grid flip is implemented on plain grids but not wired to a CustomData layer; parallel execution (grain 1024/512) is sequential here";

/// Minimal mesh view needed for flipping (duplicated neighbour type).
#[derive(Clone, Debug, Default)]
pub struct Mesh {
    /// Face corner ranges are `face_offsets[i]..face_offsets[i + 1]`.
    pub face_offsets: Vec<i32>,
    pub corner_verts: Vec<i32>,
    pub corner_edges: Vec<i32>,
    /// Set when winding changed, mirroring the upstream cache tag.
    pub face_winding_changed: bool,
}

impl Mesh {
    pub fn faces_num(&self) -> usize {
        self.face_offsets.len().saturating_sub(1)
    }
    pub fn face_range(&self, face: usize) -> std::ops::Range<usize> {
        self.face_offsets[face] as usize..self.face_offsets[face + 1] as usize
    }
}

/// Reverse the tail of each selected face in a corner-domain slice.
/// The first corner stays put; the rest reverse order.
pub fn flip_corner_data<T>(face_offsets: &[i32], selection: &[usize], data: &mut [T]) {
    for &face in selection {
        if face + 1 >= face_offsets.len() {
            continue;
        }
        let start = face_offsets[face] as usize;
        let end = face_offsets[face + 1] as usize;
        if end > start + 1 && end <= data.len() {
            data[start + 1..end].reverse();
        }
    }
}

/// Flip every layer in a stack of same-typed corner layers.
pub fn flip_custom_data_layers<T>(
    face_offsets: &[i32],
    selection: &[usize],
    layers: &mut [Vec<T>],
) {
    for layer in layers.iter_mut() {
        flip_corner_data(face_offsets, selection, layer);
    }
}

/// Multires displacement grid flip for one corner: transpose the square
/// grid, swap x/y of each displacement, optionally negate z (loop flip).
/// Mirrors `BKE_mesh_mdisp_flip` semantics used by the flip pass.
pub fn mdisp_flip(disps: &mut [[f32; 3]], use_loop_mdisp_flip: bool) {
    if disps.is_empty() {
        return;
    }
    let sides = (disps.len() as f64).sqrt() as usize;
    if sides * sides != disps.len() {
        return;
    }
    for x in 0..sides {
        for y in 0..x {
            let a = y * sides + x;
            let b = x * sides + y;
            disps.swap(a, b);
            disps[a].swap(0, 1);
            disps[b].swap(0, 1);
            if use_loop_mdisp_flip {
                disps[a][2] *= -1.0;
                disps[b][2] *= -1.0;
            }
        }
        let d = x * sides + x;
        disps[d].swap(0, 1);
        if use_loop_mdisp_flip {
            disps[d][2] *= -1.0;
        }
    }
}

/// Flip selected faces. Corner verts reverse around the fixed first
/// corner; corner edges shift with the convention that corner `i`'s edge
/// leads to corner `i + 1`, so edge slots `a - 1` and `b` swap.
/// `corner_attributes` are extra corner-domain arrays (UVs, colors, ...)
/// excluding `.corner_vert`/`.corner_edge`; `mdisp_grids` are per-corner
/// displacement grids flipped with the loop convention.
pub fn mesh_flip_faces(
    mesh: &mut Mesh,
    selection: &[usize],
    corner_attributes: &mut [&mut [f32]],
    mdisp_grids: &mut [Vec<[f32; 3]>],
) {
    if mesh.faces_num() == 0 || selection.is_empty() {
        return;
    }
    for &face in selection {
        if face >= mesh.faces_num() {
            continue;
        }
        let range = mesh.face_range(face);
        let size = range.end - range.start;
        for j in 0..size / 2 {
            let a = range.start + j + 1;
            let b = range.end - 1 - j;
            if a >= b {
                break;
            }
            mesh.corner_verts.swap(a, b);
            // Edge of corner a-1 leads into a; edge of b leads out of b.
            if a >= 1 && b < mesh.corner_edges.len() {
                mesh.corner_edges.swap(a - 1, b);
            }
        }
        // Displacement grids of this face's corners flip in place.
        for corner in range {
            if let Some(grid) = mdisp_grids.get_mut(corner) {
                mdisp_flip(grid, true);
            }
        }
    }
    let offsets = mesh.face_offsets.clone();
    for attr in corner_attributes.iter_mut() {
        flip_corner_data(&offsets, selection, attr);
    }
    mesh.face_winding_changed = true;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quad() -> Mesh {
        Mesh {
            face_offsets: vec![0, 4],
            corner_verts: vec![0, 1, 2, 3],
            corner_edges: vec![10, 11, 12, 13],
            face_winding_changed: false,
        }
    }

    #[test]
    fn quad_winding_reverses_around_first_corner() {
        let mut mesh = quad();
        let mut uv = [0.0f32, 1.0, 2.0, 3.0];
        mesh_flip_faces(&mut mesh, &[0], &mut [&mut uv], &mut []);
        assert_eq!(mesh.corner_verts, vec![0, 3, 2, 1]);
        assert_eq!(uv, [0.0, 3.0, 2.0, 1.0]);
        assert!(mesh.face_winding_changed);
        // Double flip restores the original order.
        mesh_flip_faces(&mut mesh, &[0], &mut [], &mut []);
        assert_eq!(mesh.corner_verts, vec![0, 1, 2, 3]);
        assert_eq!(mesh.corner_edges, vec![10, 11, 12, 13]);
    }

    #[test]
    fn empty_selection_is_noop() {
        let mut mesh = quad();
        mesh_flip_faces(&mut mesh, &[], &mut [], &mut []);
        assert_eq!(mesh.corner_verts, vec![0, 1, 2, 3]);
        assert!(!mesh.face_winding_changed);
    }

    #[test]
    fn mdisp_transpose_and_negate() {
        let mut grid = vec![[1.0, 2.0, 3.0], [4.0, 5.0, 6.0], [7.0, 8.0, 9.0], [10.0, 11.0, 12.0]];
        mdisp_flip(&mut grid, true);
        assert_eq!(grid[0], [2.0, 1.0, -3.0]);
        assert_eq!(grid[1], [8.0, 7.0, -9.0]);
        assert_eq!(grid[2], [5.0, 4.0, -6.0]);
        assert_eq!(grid[3], [11.0, 10.0, -12.0]);
    }
}
