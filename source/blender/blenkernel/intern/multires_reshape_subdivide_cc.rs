//! First multires level creation: linear (object-space) grids built from
//! face centers and edge midpoints, then converted to tangent displacement
//! by the reshape machinery.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/multires_reshape_subdivide.cc";
pub const ORIGINAL_LINES: usize = 90;
pub const STATUS: &str = "written-partial: sculpt-session rebuild, CustomData layer creation and tangent-displacement conversion are caller stages; linear grid construction and the level-1 decision flow are implemented";

pub type Vec3 = [f32; 3];
fn mid(a: Vec3, b: Vec3) -> Vec3 {
    [
        0.5 * (a[0] + b[0]),
        0.5 * (a[1] + b[1]),
        0.5 * (a[2] + b[2]),
    ]
}

/// Face center as the average of its corner vertex positions.
pub fn face_center(positions: &[Vec3], corner_verts: &[i32]) -> Vec3 {
    let mut c = [0.0f32; 3];
    for &v in corner_verts {
        let p = positions[v as usize];
        c = [c[0] + p[0], c[1] + p[1], c[2] + p[2]];
    }
    if corner_verts.is_empty() {
        return c;
    }
    let s = 1.0 / corner_verts.len() as f32;
    [c[0] * s, c[1] * s, c[2] * s]
}

/// Build level-1 object-space grids: per corner a 2x2 grid of
/// [face center, midpoint to next vert, midpoint to prev vert, the vert].
/// That ordering matches grid (u, v) running from face interior (0,0) to
/// the corner vertex (1,1).
pub fn create_object_space_linear_grids(
    positions: &[Vec3],
    faces: &[(usize, usize)],
    corner_verts: &[i32],
) -> Vec<[Vec3; 4]> {
    let mut grids = vec![[[0.0; 3]; 4]; corner_verts.len()];
    for &(start, count) in faces {
        if count == 0 {
            continue;
        }
        let center = face_center(positions, &corner_verts[start..start + count]);
        for l in 0..count {
            let loop_index = start + l;
            let prev = if l > 0 { loop_index - 1 } else { start + count - 1 };
            let next = if l + 1 < count { loop_index + 1 } else { start };
            let vert = positions[corner_verts[loop_index] as usize];
            grids[loop_index] = [
                center,
                mid(vert, positions[corner_verts[next] as usize]),
                mid(vert, positions[corner_verts[prev] as usize]),
                vert,
            ];
        }
    }
    grids
}

/// Decision flow for creating tangent-displacement linear grids when
/// subdividing: returns the new top level and whether object-space linear
/// grids must be seeded first (only when going from no multires to
/// level 1; higher levels already have grids to propagate).
pub fn plan_tangent_linear_grids(totlvl: i32, has_mdisps: bool) -> (i32, bool) {
    let new_top_level = totlvl + 1;
    (new_top_level, new_top_level == 1 && !has_mdisps || new_top_level == 1)
}

/// Full stage sequence with caller-provided effects, in upstream order:
/// ensure the mdisps layer, seed linear grids at level 1, bump the total
/// level, then convert object-space grids to tangent displacement.
/// Returns false when the conversion context could not be created.
pub fn create_tangent_displacement_linear_grids(
    totlvl: &mut i32,
    has_mdisps: bool,
    ensure_grids_level1: &mut dyn FnMut(),
    seed_linear_grids: &mut dyn FnMut(),
    set_tot_level: &mut dyn FnMut(i32),
    convert_to_tangent: &mut dyn FnMut(i32) -> bool,
) -> bool {
    let (new_top_level, seed) = plan_tangent_linear_grids(*totlvl, has_mdisps);
    if seed {
        ensure_grids_level1();
        seed_linear_grids();
    }
    set_tot_level(new_top_level);
    *totlvl = new_top_level;
    convert_to_tangent(new_top_level)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn linear_grid_of_quad_corner() {
        let pos = vec![
            [0.0, 0.0, 0.0],
            [2.0, 0.0, 0.0],
            [2.0, 2.0, 0.0],
            [0.0, 2.0, 0.0],
        ];
        let grids = create_object_space_linear_grids(&pos, &[(0, 4)], &[0, 1, 2, 3]);
        assert_eq!(grids[0][0], [1.0, 1.0, 0.0]); // face center
        assert_eq!(grids[0][1], [1.0, 0.0, 0.0]); // midpoint to next
        assert_eq!(grids[0][2], [0.0, 1.0, 0.0]); // midpoint to prev
        assert_eq!(grids[0][3], [0.0, 0.0, 0.0]); // corner vert
    }
    #[test]
    fn plan_seeds_only_first_level() {
        assert_eq!(plan_tangent_linear_grids(0, false), (1, true));
        assert_eq!(plan_tangent_linear_grids(3, true), (4, false));
    }
}
