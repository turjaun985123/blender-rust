// Assign final object-space coordinates into displacement grids from a
// flat array of subdivided vertex positions (reshape from object /
// deform modifier). Boundary vertices are shared between grids, so edge
// and corner elements are written into every grid that touches them.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/multires_reshape_vertcos.cc";
pub const ORIGINAL_LINES: usize = 131;
pub const STATUS: &str = "written-partial: subdiv mesh-layout construction (boundary/inner vertex enumeration and ptex coords) is caller-supplied input; grid assignment with edge/corner fan-out and vertex-count validation are implemented";

pub type Vec3 = [f32; 3];

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GridCoord {
    pub grid_index: i32,
    pub u: f32,
    pub v: f32,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PTexCoord {
    pub ptex_face_index: i32,
    pub u: f32,
    pub v: f32,
}

/// One subdivided vertex to assign: its ptex coordinate and its index
/// into the positions array.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VertAssignment {
    pub ptex: PTexCoord,
    pub subdiv_vert_index: usize,
}

/// Destination state plus the topology needed to fan boundary writes out
/// to neighbouring corner grids.
pub struct AssignContext<'a> {
    /// (start corner, corner count) per base face.
    pub base_faces: &'a [(usize, usize)],
    /// Ptex -> grid conversion (from the reshape context conversion).
    pub ptex_to_grid: &'a dyn Fn(&PTexCoord) -> Option<GridCoord>,
    pub grid_to_face: &'a dyn Fn(i32) -> Option<usize>,
    /// Destination displacement grids, one per corner.
    pub displacements: &'a mut [Vec<Vec3>],
    pub grid_size: usize,
}

fn element_index(grid_size: usize, u: f32, v: f32) -> Option<usize> {
    if grid_size <= 1 {
        return None;
    }
    let max = (grid_size - 1) as f32;
    let x = (u * max).round().clamp(0.0, max) as usize;
    let y = (v * max).round().clamp(0.0, max) as usize;
    Some(y * grid_size + x)
}

fn assign_grid_coord(ctx: &mut AssignContext<'_>, coord: &GridCoord, value: Vec3) {
    if let Some(i) = element_index(ctx.grid_size, coord.u, coord.v) {
        if let Some(grid) = ctx.displacements.get_mut(coord.grid_index as usize) {
            if let Some(slot) = grid.get_mut(i) {
                *slot = value;
            }
        }
    }
}

/// Assign one vertex, fanning out to adjacent corner grids when it lies
/// on a grid edge (u == 0 or v == 0) or at the shared corner (0,0),
/// where every corner grid of the face receives it.
pub fn assign_ptex_coord_from_vert(
    ctx: &mut AssignContext<'_>,
    ptex: &PTexCoord,
    value: Vec3,
) -> bool {
    let Some(grid_coord) = (ctx.ptex_to_grid)(ptex) else {
        return false;
    };
    let Some(face_index) = (ctx.grid_to_face)(grid_coord.grid_index) else {
        return false;
    };
    let (start_grid_index, num_corners) = ctx.base_faces[face_index];
    let corner = grid_coord.grid_index - start_grid_index as i32;

    if grid_coord.u == 0.0 && grid_coord.v == 0.0 {
        for c in 0..num_corners {
            let mut cc = grid_coord;
            cc.grid_index = (start_grid_index + c) as i32;
            assign_grid_coord(ctx, &cc, value);
        }
        return true;
    }
    assign_grid_coord(ctx, &grid_coord, value);
    if grid_coord.u == 0.0 {
        let prev = GridCoord {
            grid_index: start_grid_index as i32
                + (corner + num_corners as i32 - 1) % num_corners as i32,
            u: grid_coord.v,
            v: 0.0,
        };
        assign_grid_coord(ctx, &prev, value);
    }
    if grid_coord.v == 0.0 {
        let next = GridCoord {
            grid_index: start_grid_index as i32 + (corner + 1) % num_corners as i32,
            u: 0.0,
            v: grid_coord.u,
        };
        assign_grid_coord(ctx, &next, value);
    }
    true
}

/// Assign all subdivided positions. `expected_verts_num` is the layout's
/// vertex count; a mismatch aborts before writing anything.
pub fn assign_final_coords_from_vertcos(
    ctx: &mut AssignContext<'_>,
    positions: &[Vec3],
    expected_verts_num: usize,
    assignments: &[VertAssignment],
) -> bool {
    if positions.len() != expected_verts_num {
        return false;
    }
    for a in assignments {
        let Some(&value) = positions.get(a.subdiv_vert_index) else {
            return false;
        };
        if !assign_ptex_coord_from_vert(ctx, &a.ptex, value) {
            return false;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn corner_fans_out_to_all_grids() {
        let faces = [(0usize, 4usize)];
        let mut disps = vec![vec![[0.0; 3]; 4]; 4];
        let mut ctx = AssignContext {
            base_faces: &faces,
            ptex_to_grid: &|_| {
                Some(GridCoord {
                    grid_index: 0,
                    u: 0.0,
                    v: 0.0,
                })
            },
            grid_to_face: &|_| Some(0),
            displacements: &mut disps,
            grid_size: 2,
        };
        let positions = vec![[1.0, 2.0, 3.0]];
        let assignments = [VertAssignment {
            ptex: PTexCoord::default(),
            subdiv_vert_index: 0,
        }];
        assert!(assign_final_coords_from_vertcos(&mut ctx, &positions, 1, &assignments));
        assert!(ctx.displacements.iter().all(|g| g[0] == [1.0, 2.0, 3.0]));
        // Count mismatch aborts.
        assert!(!assign_final_coords_from_vertcos(&mut ctx, &positions, 2, &assignments));
    }
    #[test]
    fn edge_writes_neighbour_grid() {
        let faces = [(0usize, 4usize)];
        let mut disps = vec![vec![[0.0; 3]; 9]; 4];
        let mut ctx = AssignContext {
            base_faces: &faces,
            ptex_to_grid: &|_| {
                Some(GridCoord {
                    grid_index: 1,
                    u: 0.0,
                    v: 0.5,
                })
            },
            grid_to_face: &|_| Some(0),
            displacements: &mut disps,
            grid_size: 3,
        };
        assert!(assign_ptex_coord_from_vert(&mut ctx, &PTexCoord::default(), [5.0; 3]));
        assert_eq!(disps[1][3], [5.0; 3]); // (x=0,y=1)
        assert_eq!(disps[0][1], [5.0; 3]); // prev grid (x=1,y=0)
    }
}
