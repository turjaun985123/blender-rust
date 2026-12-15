//! Deforming coarse vertices to the subdivision limit surface: collect
//! ptex coordinates per used vertex, evaluate limit points (plus averaged
//! displacement), and scatter back, leaving loose vertices untouched.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/subdiv_deform.cc";
pub const ORIGINAL_LINES: u32 = 116;
pub const STATUS: &str = "written-partial: OpenSubdiv limit/displacement evaluation is a caller-supplied kernel trait";

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PtexCoord {
    pub ptex_face_index: i32,
    pub u: f32,
    pub v: f32,
}

/// Ptex coordinate of a face corner (subdiv_mesh_layout): quads share one
/// ptex face with corner UVs, other faces get one ptex face per corner
/// with the corner at (1, 1) in the rotated frame used by CCG evaluation.
pub fn face_corner_ptex_coord(face_size: i32, face_ptex_offset: i32, corner: i32) -> PtexCoord {
    if face_size == 4 {
        // Corner positions in quad ptex space, matching rotate_grid_to_quad
        // at grid (1,1) for each corner.
        let (u, v) = match corner {
            0 => (0.0, 0.0),
            1 => (1.0, 0.0),
            2 => (1.0, 1.0),
            _ => (0.0, 1.0),
        };
        PtexCoord { ptex_face_index: face_ptex_offset, u, v }
    } else {
        PtexCoord { ptex_face_index: face_ptex_offset + corner, u: 0.0, v: 0.0 }
    }
}

pub fn face_find_corner_from_vert(face: (i32, i32), corner_verts: &[i32], vert: i32) -> i32 {
    (face.0..face.1).find(|&c| corner_verts[c as usize] == vert).unwrap_or(face.0)
}

fn face_vert_ptex_coord(face: (i32, i32), face_ptex_offset: i32,
                        corner_verts: &[i32], vert: i32) -> PtexCoord {
    let corner = face_find_corner_from_vert(face, corner_verts, vert);
    face_corner_ptex_coord(face.1 - face.0, face_ptex_offset, corner - face.0)
}

/// Limit-surface evaluation kernel (OpenSubdiv evaluator upstream).
pub trait LimitEvaluator {
    fn eval_limit_points(&self, coords: &[PtexCoord], out: &mut [[f32; 3]]);
    fn has_displacement(&self) -> bool { false }
    /// Averaged displacement per coordinate group given by offsets.
    fn eval_displacement_averaged(&self, _coords: &[PtexCoord], _offsets: &[i32],
                                  _out: &mut [[f32; 3]]) {}
}

pub struct CoarseMesh<'a> {
    pub face_offsets: &'a [i32],
    pub corner_verts: &'a [i32],
    /// Faces using each vertex.
    pub vert_to_face: &'a [Vec<i32>],
    pub face_ptex_offset: &'a [i32],
}

/// Deform `vert_positions` in place. Vertices not used by any face keep
/// their position. When evaluation is unavailable (`evaluator` is None)
/// and the mesh has faces, positions are left unchanged, as upstream.
pub fn deform_coarse_vertices<E: LimitEvaluator>(evaluator: Option<&E>, mesh: &CoarseMesh,
                                                 vert_positions: &mut [[f32; 3]]) {
    let faces_num = mesh.face_offsets.len().saturating_sub(1);
    let Some(evaluator) = evaluator else {
        let _ = faces_num;
        return;
    };
    let have_displacement = evaluator.has_displacement();
    let mut verts: Vec<i32> = Vec::new();
    let mut coords: Vec<PtexCoord> = Vec::new();
    let mut displacement_offsets: Vec<i32> = vec![0];
    let mut displacement_coords: Vec<PtexCoord> = Vec::new();

    for (vert, vert_faces) in mesh.vert_to_face.iter().enumerate() {
        if vert >= vert_positions.len() { break; }
        if vert_faces.is_empty() { continue; }
        let ptex_coord = |face: i32| {
            let range = (mesh.face_offsets[face as usize], mesh.face_offsets[face as usize + 1]);
            face_vert_ptex_coord(range, mesh.face_ptex_offset[face as usize],
                                 mesh.corner_verts, vert as i32)
        };
        verts.push(vert as i32);
        coords.push(ptex_coord(vert_faces[0]));
        if have_displacement {
            for &face in vert_faces {
                displacement_coords.push(ptex_coord(face));
            }
            displacement_offsets.push(displacement_coords.len() as i32);
        }
    }

    let mut positions = vec![[0.0f32; 3]; coords.len()];
    evaluator.eval_limit_points(&coords, &mut positions);
    if have_displacement {
        let mut displacement = vec![[0.0f32; 3]; coords.len()];
        evaluator.eval_displacement_averaged(&displacement_coords,
                                             &displacement_offsets, &mut displacement);
        for (pos, disp) in positions.iter_mut().zip(&displacement) {
            for i in 0..3 { pos[i] += disp[i]; }
        }
    }
    for (pos, &vert) in positions.iter().zip(&verts) {
        vert_positions[vert as usize] = *pos;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Identity;
    impl LimitEvaluator for Identity {
        fn eval_limit_points(&self, coords: &[PtexCoord], out: &mut [[f32; 3]]) {
            for (coord, pos) in coords.iter().zip(out.iter_mut()) {
                *pos = [coord.u, coord.v, coord.ptex_face_index as f32];
            }
        }
        fn has_displacement(&self) -> bool { true }
        fn eval_displacement_averaged(&self, coords: &[PtexCoord], offsets: &[i32],
                                      out: &mut [[f32; 3]]) {
            // Average of group sizes, as a stand-in displacement magnitude.
            for i in 0..out.len() {
                let count = offsets[i + 1] - offsets[i];
                out[i] = [0.0, 0.0, count as f32];
                let _ = coords;
            }
        }
    }
    #[test]
    fn deforms_used_verts_only() {
        // Quad 0-1-2-3 plus a loose vertex 4.
        let face_offsets = [0, 4];
        let corner_verts = [0, 1, 2, 3];
        let vert_to_face = vec![vec![0], vec![0], vec![0], vec![0], vec![]];
        let face_ptex_offset = [0, 1];
        let mesh = CoarseMesh { face_offsets: &face_offsets, corner_verts: &corner_verts,
                                vert_to_face: &vert_to_face, face_ptex_offset: &face_ptex_offset };
        let mut positions = [[9.0; 3]; 5];
        deform_coarse_vertices(Some(&Identity), &mesh, &mut positions);
        assert_eq!(positions[0], [0.0, 0.0, 1.0]); // corner 0 + displacement z=1
        assert_eq!(positions[2], [1.0, 1.0, 1.0]);
        assert_eq!(positions[4], [9.0; 3]); // loose vertex untouched
        // No evaluator: unchanged.
        let mut again = [[1.0; 3]; 5];
        deform_coarse_vertices::<Identity>(None, &mesh, &mut again);
        assert_eq!(again, [[1.0; 3]; 5]);
    }
}
