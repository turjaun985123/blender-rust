//! Apply-base: move base-mesh vertices to where the multires displacement
//! puts them, then refit so subdivision lands back on the sculpted shape.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/multires_reshape_apply_base.cc";
pub const ORIGINAL_LINES: usize = 173;
pub const STATUS: &str = "written-partial: limit-surface evaluation (OpenSubdiv) and depsgraph deform re-evaluation are caller-supplied callbacks; mesh-coord update, refit heuristic and shape-key sync are implemented";

pub type Vec3 = [f32; 3];
fn add(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn scale(a: Vec3, s: f32) -> Vec3 {
    [a[0] * s, a[1] * s, a[2] * s]
}
fn dot(a: Vec3, b: Vec3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn normalize(a: Vec3) -> Vec3 {
    let l = dot(a, a).sqrt();
    if l == 0.0 {
        [0.0; 3]
    } else {
        scale(a, 1.0 / l)
    }
}

/// Signed distance from a plane through `center` with unit normal `no`.
pub fn v3_dist_from_plane(v: Vec3, center: Vec3, no: Vec3) -> f32 {
    dot(sub(v, center), no)
}

/// Newell normal of a polygon given by vertex positions in order.
pub fn face_normal_calc(positions: &[Vec3]) -> Vec3 {
    let mut n = [0.0f32; 3];
    for i in 0..positions.len() {
        let a = positions[i];
        let b = positions[(i + 1) % positions.len()];
        n = add(n, cross(a, b));
    }
    normalize(n)
}

/// Context slice this stage needs. `limit_at_corner` yields, per corner,
/// the limit-surface point and tangent frame at grid coordinate (1,1) —
/// i.e. at the base vertex itself; `orig_corner_displacement` is the
/// original tangent displacement stored at that same grid element.
pub struct ApplyBaseContext<'a> {
    pub base_positions: &'a mut [Vec3],
    pub base_faces: &'a [(usize, usize)],
    pub base_corner_verts: &'a [i32],
    pub basis_shape_key: Option<&'a mut [Vec3]>,
}

/// Set each base vertex to limit point + tangent-transformed displacement,
/// evaluated per corner (later corners of a shared vertex overwrite, as
/// upstream).
pub fn update_mesh_coords(
    ctx: &mut ApplyBaseContext<'_>,
    limit_at_corner: &dyn Fn(usize) -> (Vec3, [Vec3; 3]),
    orig_corner_displacement: &dyn Fn(usize) -> Vec3,
) {
    for (corner, &vert) in ctx.base_corner_verts.iter().enumerate() {
        let (p, axes) = limit_at_corner(corner);
        let d = orig_corner_displacement(corner);
        let mut world_d = [0.0f32; 3];
        for axis in 0..3 {
            world_d = add(world_d, scale(axes[axis], d[axis]));
        }
        if let Some(slot) = ctx.base_positions.get_mut(vert as usize) {
            *slot = add(p, world_d);
        }
    }
}

/// Heuristic refit: subdivision pulls a vertex toward the centroid of its
/// neighbours, so push each vertex away from the neighbour plane by the
/// same signed distance it currently sits from it. Vertices in no face are
/// left alone. Neighbour gathering double-counts shared face corners,
/// matching upstream behaviour.
pub fn refit_base_mesh(ctx: &mut ApplyBaseContext<'_>) {
    let orig: Vec<Vec3> = ctx.base_positions.to_vec();
    let mut vert_to_faces: Vec<Vec<usize>> = vec![Vec::new(); orig.len()];
    for (face, &(start, count)) in ctx.base_faces.iter().enumerate() {
        for corner in start..start + count {
            if let Some(&v) = ctx.base_corner_verts.get(corner) {
                if let Some(list) = vert_to_faces.get_mut(v as usize) {
                    if list.last() != Some(&face) {
                        list.push(face);
                    }
                }
            }
        }
    }
    for i in 0..orig.len() {
        if vert_to_faces[i].is_empty() {
            continue;
        }
        let mut center = [0.0f32; 3];
        let mut tot = 0usize;
        for &face in &vert_to_faces[i] {
            let (start, count) = ctx.base_faces[face];
            for corner in start..start + count {
                let v = ctx.base_corner_verts[corner] as usize;
                if v != i {
                    center = add(center, orig[v]);
                    tot += 1;
                }
            }
        }
        if tot == 0 {
            continue;
        }
        center = scale(center, 1.0 / tot as f32);
        let mut avg_no = [0.0f32; 3];
        for &face in &vert_to_faces[i] {
            let (start, count) = ctx.base_faces[face];
            let fake: Vec<Vec3> = (start..start + count)
                .map(|corner| {
                    let v = ctx.base_corner_verts[corner] as usize;
                    if v == i {
                        center
                    } else {
                        orig[v]
                    }
                })
                .collect();
            avg_no = add(avg_no, face_normal_calc(&fake));
        }
        let avg_no = normalize(avg_no);
        let dist = v3_dist_from_plane(ctx.base_positions[i], center, avg_no);
        ctx.base_positions[i] = add(ctx.base_positions[i], scale(avg_no, dist));
    }
}

/// Keep the basis shape key in sync with the moved base mesh.
pub fn update_shape_key(ctx: &mut ApplyBaseContext<'_>) {
    if let Some(basis) = ctx.basis_shape_key.as_deref_mut() {
        let n = basis.len().min(ctx.base_positions.len());
        basis[..n].copy_from_slice(&ctx.base_positions[..n]);
    }
}

/// Refine hooks: upstream re-evaluates the subdiv surface from the base
/// mesh, or from leading deform modifiers via the depsgraph. Here the
/// caller supplies that evaluation; these wrappers fix the call order and
/// which positions are handed over.
pub fn refine_from_base(ctx: &ApplyBaseContext<'_>, refine: &mut dyn FnMut(&[Vec3])) {
    refine(ctx.base_positions);
}
pub fn refine_from_deform(
    deformed_positions: &[Vec3],
    refine: &mut dyn FnMut(&[Vec3]),
) {
    refine(deformed_positions);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn plane_distance_and_normal() {
        assert_eq!(v3_dist_from_plane([0.0, 0.0, 3.0], [0.0; 3], [0.0, 0.0, 1.0]), 3.0);
        let n = face_normal_calc(&[[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]]);
        assert_eq!(n, [0.0, 0.0, 1.0]);
    }
    #[test]
    fn update_coords_and_refit_flat_quad() {
        let mut pos = vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]];
        let faces = [(0usize, 4usize)];
        let corners = [0, 1, 2, 3];
        let mut basis = vec![[9.0; 3]; 4];
        let mut ctx = ApplyBaseContext {
            base_positions: &mut pos,
            base_faces: &faces,
            base_corner_verts: &corners,
            basis_shape_key: Some(&mut basis),
        };
        let identity = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        update_mesh_coords(
            &mut ctx,
            &|c| (ctx_pos(c), identity),
            &|_| [0.0, 0.0, 0.5],
        );
        fn ctx_pos(c: usize) -> Vec3 {
            [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]][c]
        }
        assert!(ctx.base_positions.iter().all(|p| p[2] == 0.5));
        refit_base_mesh(&mut ctx);
        update_shape_key(&mut ctx);
        assert_eq!(basis, pos);
    }
}
