//! Reshape context construction and grid utilities: ptex/grid coordinate
//! conversion, grid allocation, storing original grids, and converting
//! grids between object space and tangent displacement via limit-surface
//! samples supplied by the caller (OpenSubdiv evaluation upstream).

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/multires_reshape_util.cc";
pub const ORIGINAL_LINES: usize = 881;
pub const STATUS: &str = "written-partial: OpenSubdiv subdiv creation and limit-point evaluation are caller callbacks; context init/validity, coordinate mapping, grid ensure/store and space-conversion loops are implemented";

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
fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn normalize(a: Vec3) -> Vec3 {
    let l = (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt();
    if l == 0.0 {
        [0.0; 3]
    } else {
        scale(a, 1.0 / l)
    }
}
fn neg(a: Vec3) -> Vec3 {
    scale(a, -1.0)
}

pub fn grid_size_from_level(level: i32) -> i32 {
    if level <= 0 {
        0
    } else {
        (1 << (level - 1)) + 1
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MDisps {
    pub disps: Vec<Vec3>,
    pub hidden: Vec<bool>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GridPaintMask {
    pub data: Vec<f32>,
    pub level: u32,
}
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
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ConstGridElement {
    pub displacement: Vec3,
    pub mask: f32,
}

/// Where a context was created from; decides level sources and whether
/// the subdiv surface is owned by the context.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContextSource {
    BaseMesh,
    Object,
    Ccg,
    Modifier,
    Subdiv,
}

#[derive(Clone, Debug, Default)]
pub struct ReshapeContext {
    pub source: Option<ContextSource>,
    pub need_free_subdiv: bool,
    pub has_subdiv: bool,
    pub base_positions: Vec<Vec3>,
    pub base_edges: Vec<[i32; 2]>,
    pub base_faces: Vec<(usize, usize)>,
    pub base_corner_verts: Vec<i32>,
    pub base_corner_edges: Vec<i32>,
    pub reshape_level: i32,
    pub top_level: i32,
    pub mdisps: Option<Vec<MDisps>>,
    pub grid_paint_masks: Option<Vec<GridPaintMask>>,
    pub orig_mdisps: Option<Vec<MDisps>>,
    pub orig_grid_paint_masks: Option<Vec<GridPaintMask>>,
    pub orig_grid_size: i32,
    pub ptex_start_grid_index: Vec<i32>,
    pub face_ptex_offset: Vec<i32>,
    pub cd_vert_crease: Vec<f32>,
    pub cd_edge_crease: Vec<f32>,
    pub has_basis_shape_key: bool,
}

impl ReshapeContext {
    pub fn reshape_grid_size(&self) -> i32 {
        grid_size_from_level(self.reshape_level)
    }
    pub fn top_grid_size(&self) -> i32 {
        grid_size_from_level(self.top_level)
    }
    pub fn num_grids(&self) -> usize {
        self.base_corner_verts.len()
    }
    /// Valid only while the displacement layer still exists.
    pub fn is_valid(&self) -> bool {
        self.mdisps.is_some()
    }
    pub fn free_original_grids(&mut self) {
        self.orig_mdisps = None;
        self.orig_grid_paint_masks = None;
        self.orig_grid_size = 0;
    }
    pub fn free(&mut self) {
        self.free_original_grids();
        if self.need_free_subdiv {
            self.has_subdiv = false;
        }
    }
    fn verify_or_free(&mut self) -> bool {
        let valid = self.is_valid();
        if !valid {
            self.free();
        }
        valid
    }

    fn init_lookup(&mut self, need_ptex_lookup: bool) {
        self.face_ptex_offset.clear();
        self.ptex_start_grid_index.clear();
        let mut ptex = 0i32;
        for &(start, count) in &self.base_faces {
            self.face_ptex_offset.push(ptex);
            if need_ptex_lookup {
                if count == 4 {
                    self.ptex_start_grid_index.push(start as i32);
                } else {
                    for c in 0..count {
                        self.ptex_start_grid_index.push((start + c) as i32);
                    }
                }
            }
            ptex += if count == 4 { 1 } else { count as i32 };
        }
    }

    /// Common tail of every create-from-* path. `subdiv_created` is the
    /// caller's OpenSubdiv result; without it creation fails.
    fn finish_create(
        &mut self,
        source: ContextSource,
        subdiv_created: bool,
        need_free_subdiv: bool,
        need_ptex_lookup: bool,
    ) -> bool {
        if !subdiv_created {
            return false;
        }
        self.source = Some(source);
        self.has_subdiv = true;
        self.need_free_subdiv = need_free_subdiv;
        self.init_lookup(need_ptex_lookup);
        self.verify_or_free()
    }

    /// From base mesh / object: reshape level is the display level,
    /// top level is the modifier total; subdiv is owned.
    pub fn create_from_object(
        &mut self,
        display_level: i32,
        totlvl: i32,
        subdiv_created: bool,
        from_base_mesh: bool,
    ) -> bool {
        self.reshape_level = display_level;
        self.top_level = totlvl;
        let source = if from_base_mesh {
            ContextSource::BaseMesh
        } else {
            ContextSource::Object
        };
        self.finish_create(source, subdiv_created, true, true)
    }

    /// From sculpt CCG: reshape level is the CCG level, subdiv is
    /// borrowed, ptex lookup only when smoothing must propagate details.
    pub fn create_from_ccg(&mut self, ccg_level: i32, top_level: i32) -> bool {
        self.reshape_level = ccg_level;
        self.top_level = top_level;
        let need_lookup = top_level != ccg_level;
        self.finish_create(ContextSource::Ccg, true, false, need_lookup)
    }

    /// From modifier/subdiv: reshape level is the modifier total, top
    /// level is the requested new total.
    pub fn create_from_modifier(
        &mut self,
        totlvl: i32,
        top_level: i32,
        subdiv_created: bool,
        subdiv_borrowed: bool,
    ) -> bool {
        self.reshape_level = totlvl;
        self.top_level = top_level;
        let source = if subdiv_borrowed {
            ContextSource::Subdiv
        } else {
            ContextSource::Modifier
        };
        self.finish_create(source, subdiv_created, !subdiv_borrowed, true)
    }

    pub fn grid_to_face_index(&self, grid_index: i32) -> Option<usize> {
        let g = usize::try_from(grid_index).ok()?;
        self.base_faces
            .iter()
            .position(|&(s, n)| g >= s && g < s + n)
    }
    pub fn grid_to_corner(&self, grid_index: i32) -> Option<i32> {
        let face = self.grid_to_face_index(grid_index)?;
        Some(grid_index - self.base_faces[face].0 as i32)
    }
    pub fn is_quad_face(&self, face_index: usize) -> bool {
        self.base_faces.get(face_index).map(|&(_, n)| n) == Some(4)
    }
    pub fn grid_to_ptex_index(&self, grid_index: i32) -> Option<i32> {
        let face = self.grid_to_face_index(grid_index)?;
        let corner = self.grid_to_corner(grid_index)?;
        Some(self.face_ptex_offset[face] + if self.is_quad_face(face) { 0 } else { corner })
    }

    pub fn grid_coord_to_ptex(&self, coord: &GridCoord) -> Option<PTexCoord> {
        let face = self.grid_to_face_index(coord.grid_index)?;
        let corner = self.grid_to_corner(coord.grid_index)?;
        // Grid uv -> corner ptex uv is an involution, so quad rotation
        // applies directly to the grid coordinate.
        let (u, v) = if self.is_quad_face(face) {
            rotate_grid_to_quad(corner, coord.u, coord.v)
        } else {
            (1.0 - coord.v, 1.0 - coord.u)
        };
        Some(PTexCoord {
            ptex_face_index: self.grid_to_ptex_index(coord.grid_index)?,
            u,
            v,
        })
    }

    pub fn ptex_coord_to_grid(&self, coord: &PTexCoord) -> Option<GridCoord> {
        let start_grid = *self.ptex_start_grid_index.get(coord.ptex_face_index as usize)?;
        let face = self.grid_to_face_index(start_grid)?;
        let (corner_delta, cu, cv) = if self.is_quad_face(face) {
            rotate_quad_to_corner(coord.u, coord.v)
        } else {
            (0, coord.u, coord.v)
        };
        Some(GridCoord {
            grid_index: start_grid + corner_delta,
            u: 1.0 - cv,
            v: 1.0 - cu,
        })
    }

    fn element_index(grid_size: i32, u: f32, v: f32) -> Option<usize> {
        if grid_size <= 1 {
            return None;
        }
        let x = (u * (grid_size - 1) as f32).round() as i32;
        let y = (v * (grid_size - 1) as f32).round() as i32;
        if x < 0 || y < 0 || x >= grid_size || y >= grid_size {
            return None;
        }
        Some((y * grid_size + x) as usize)
    }

    pub fn orig_grid_element(&self, coord: &GridCoord) -> ConstGridElement {
        let mut out = ConstGridElement::default();
        if let Some(grids) = &self.orig_mdisps {
            if let Some(i) = Self::element_index(self.orig_grid_size, coord.u, coord.v) {
                out.displacement = grids
                    .get(coord.grid_index as usize)
                    .and_then(|g| g.disps.get(i))
                    .copied()
                    .unwrap_or([0.0; 3]);
            }
        }
        if let Some(masks) = &self.orig_grid_paint_masks {
            if let Some(mask) = masks.get(coord.grid_index as usize) {
                let size = grid_size_from_level(mask.level as i32);
                if let Some(i) = Self::element_index(size, coord.u, coord.v) {
                    out.mask = mask.data.get(i).copied().unwrap_or(0.0);
                }
            }
        }
        out
    }

    /// Snapshot current grids as the originals (deep copy).
    pub fn store_original_grids(&mut self) {
        self.orig_mdisps = self.mdisps.clone();
        self.orig_grid_paint_masks = self.grid_paint_masks.clone();
        self.orig_grid_size = self
            .mdisps
            .as_ref()
            .and_then(|g| g.first())
            .map(|g| (g.disps.len() as f32).sqrt() as i32)
            .unwrap_or(0);
    }

    /// Run `f` for every grid coordinate at `level`, face by face.
    pub fn foreach_grid_coordinate(
        &self,
        level: i32,
        f: &mut dyn FnMut(&GridCoord),
    ) {
        let grid_size = grid_size_from_level(level);
        if grid_size <= 1 {
            return;
        }
        let inv = 1.0 / (grid_size - 1) as f32;
        for &(start, count) in &self.base_faces {
            for corner in 0..count {
                for y in 0..grid_size {
                    for x in 0..grid_size {
                        f(&GridCoord {
                            grid_index: (start + corner) as i32,
                            u: x as f32 * inv,
                            v: y as f32 * inv,
                        });
                    }
                }
            }
        }
    }
}

/// Quad ptex uv -> corner index and corner-local ptex uv.
pub fn rotate_quad_to_corner(quad_u: f32, quad_v: f32) -> (i32, f32, f32) {
    if quad_u <= 0.5 && quad_v <= 0.5 {
        (0, 2.0 * quad_u, 2.0 * quad_v)
    } else if quad_u > 0.5 && quad_v <= 0.5 {
        (1, 2.0 * quad_v, 2.0 * (1.0 - quad_u))
    } else if quad_u > 0.5 && quad_v > 0.5 {
        (2, 2.0 * (1.0 - quad_u), 2.0 * (1.0 - quad_v))
    } else {
        (3, 2.0 * (1.0 - quad_v), 2.0 * quad_u)
    }
}
/// Corner grid uv -> quad ptex uv.
pub fn rotate_grid_to_quad(corner: i32, grid_u: f32, grid_v: f32) -> (f32, f32) {
    match corner {
        0 => (0.5 - grid_v * 0.5, 0.5 - grid_u * 0.5),
        1 => (0.5 + grid_u * 0.5, 0.5 - grid_v * 0.5),
        2 => (0.5 + grid_v * 0.5, 0.5 + grid_u * 0.5),
        _ => (0.5 - grid_u * 0.5, 0.5 + grid_v * 0.5),
    }
}

/// Tangent frame for a face corner: quads rotate by corner, other faces
/// always use corner 0.
pub fn tangent_matrix_for_corner(
    is_quad: bool,
    corner: i32,
    dp_du: Vec3,
    dp_dv: Vec3,
) -> [Vec3; 3] {
    let c = if is_quad { corner } else { 0 };
    let (x, y) = match c {
        0 => (neg(dp_dv), neg(dp_du)),
        1 => (dp_du, neg(dp_dv)),
        2 => (dp_dv, dp_du),
        _ => (neg(dp_du), dp_dv),
    };
    [
        normalize(x),
        normalize(y),
        normalize(cross(dp_du, dp_dv)),
    ]
}

pub fn transform_direction(axes: &[Vec3; 3], d: Vec3) -> Vec3 {
    add(
        add(scale(axes[0], d[0]), scale(axes[1], d[1])),
        scale(axes[2], d[2]),
    )
}
/// Inverse of an orthonormal frame is its transpose.
pub fn inverse_transform_direction(axes: &[Vec3; 3], d: Vec3) -> Vec3 {
    let dot = |a: Vec3| a[0] * d[0] + a[1] * d[1] + a[2] * d[2];
    [dot(axes[0]), dot(axes[1]), dot(axes[2])]
}

/// Allocate/extend grids to `level` (existing larger grids are kept;
/// reallocated grids are zeroed, data at the old level is not preserved).
pub fn ensure_grids(
    mdisps: &mut [MDisps],
    masks: Option<&mut [GridPaintMask]>,
    level: i32,
) {
    let grid_size = grid_size_from_level(level);
    let area = (grid_size * grid_size).max(0) as usize;
    for grid in mdisps.iter_mut() {
        if grid.disps.len() < area {
            grid.disps = vec![[0.0; 3]; area];
        }
    }
    if let Some(masks) = masks {
        for mask in masks.iter_mut() {
            if (mask.level as i32) < level {
                mask.level = level.max(0) as u32;
                mask.data = vec![0.0; area];
            }
        }
    }
}

/// Limit-surface sample at a grid coordinate: point + tangent frame,
/// supplied by the subdiv evaluator.
pub type LimitSample<'a> = &'a dyn Fn(&GridCoord) -> (Vec3, [Vec3; 3]);

/// Convert destination grids from object-space positions to tangent
/// displacement against the limit surface.
pub fn object_grids_to_tangent_displacement(
    ctx: &mut ReshapeContext,
    limit: LimitSample<'_>,
) {
    let coords: Vec<GridCoord> = {
        let mut v = Vec::new();
        ctx.foreach_grid_coordinate(ctx.top_level, &mut |c| v.push(*c));
        v
    };
    let grid_size = ctx.top_grid_size();
    for coord in coords {
        let (p, axes) = limit(&coord);
        if let Some(i) = ReshapeContext::element_index(grid_size, coord.u, coord.v) {
            if let Some(slot) = ctx
                .mdisps
                .as_mut()
                .and_then(|g| g.get_mut(coord.grid_index as usize))
                .and_then(|g| g.disps.get_mut(i))
            {
                *slot = inverse_transform_direction(&axes, sub(*slot, p));
            }
        }
    }
}

/// Convert destination grids from tangent displacement to object-space
/// final coordinates (inverse of the above).
pub fn assign_final_coords_from_mdisps(ctx: &mut ReshapeContext, limit: LimitSample<'_>) {
    let coords: Vec<GridCoord> = {
        let mut v = Vec::new();
        ctx.foreach_grid_coordinate(ctx.top_level, &mut |c| v.push(*c));
        v
    };
    let grid_size = ctx.top_grid_size();
    for coord in coords {
        let (p, axes) = limit(&coord);
        if let Some(i) = ReshapeContext::element_index(grid_size, coord.u, coord.v) {
            if let Some(slot) = ctx
                .mdisps
                .as_mut()
                .and_then(|g| g.get_mut(coord.grid_index as usize))
                .and_then(|g| g.disps.get_mut(i))
            {
                *slot = add(p, transform_direction(&axes, *slot));
            }
        }
    }
}

/// Fill destination grids with final coordinates computed from the
/// *original* grids' tangent displacement (and masks).
pub fn assign_final_elements_from_orig_mdisps(
    ctx: &mut ReshapeContext,
    limit: LimitSample<'_>,
) {
    let coords: Vec<GridCoord> = {
        let mut v = Vec::new();
        ctx.foreach_grid_coordinate(ctx.top_level, &mut |c| v.push(*c));
        v
    };
    let grid_size = ctx.top_grid_size();
    for coord in coords {
        let (p, axes) = limit(&coord);
        let orig = ctx.orig_grid_element(&coord);
        if let Some(i) = ReshapeContext::element_index(grid_size, coord.u, coord.v) {
            if let Some(slot) = ctx
                .mdisps
                .as_mut()
                .and_then(|g| g.get_mut(coord.grid_index as usize))
                .and_then(|g| g.disps.get_mut(i))
            {
                *slot = add(p, transform_direction(&axes, orig.displacement));
            }
            if let Some(slot) = ctx
                .grid_paint_masks
                .as_mut()
                .and_then(|g| g.get_mut(coord.grid_index as usize))
                .and_then(|g| g.data.get_mut(i))
            {
                *slot = orig.mask;
            }
        }
    }
}

/// Boundary vertex enumeration for reshape-from-vertcos: base vertices
/// (subdiv index == base index) at every incident corner, plus edge
/// interior vertices. Ptex coords for edge interiors are interpolated
/// between the corner coords of the edge's endpoints in each face.
pub fn foreach_boundary_vert(
    ctx: &ReshapeContext,
    resolution: i32,
    edge_vert_start: &dyn Fn(usize) -> usize,
    f: &mut dyn FnMut(PTexCoord, i32, usize),
) {
    // Base vertices.
    for (face, &(start, count)) in ctx.base_faces.iter().enumerate() {
        for corner in 0..count {
            let vert = ctx.base_corner_verts[start + corner];
            let coord = GridCoord {
                grid_index: (start + corner) as i32,
                u: 1.0,
                v: 1.0,
            };
            if let Some(ptex) = ctx.grid_coord_to_ptex(&coord) {
                let _ = face;
                f(ptex, vert, vert.max(0) as usize);
            }
        }
    }
    // Edge interior vertices.
    if resolution <= 2 {
        return;
    }
    for (edge, &[v0, v1]) in ctx.base_edges.iter().enumerate() {
        for (face, &(start, count)) in ctx.base_faces.iter().enumerate() {
            for corner in 0..count {
                let cv = ctx.base_corner_verts[start + corner];
                let nv = ctx.base_corner_verts[start + (corner + 1) % count];
                if !((cv == v0 && nv == v1) || (cv == v1 && nv == v0)) {
                    continue;
                }
                let flip = cv == v1;
                let _ = face;
                for i in 0..(resolution - 2) {
                    let t = (i + 1) as f32 / (resolution - 1) as f32;
                    let t = if flip { 1.0 - t } else { t };
                    // Along the edge from this corner: grid u runs
                    // 1 -> 0 at v = 1 in the corner's grid.
                    let coord = GridCoord {
                        grid_index: (start + corner) as i32,
                        u: 1.0 - t,
                        v: 1.0,
                    };
                    if let Some(ptex) = ctx.grid_coord_to_ptex(&coord) {
                        f(ptex, -1, edge_vert_start(edge) + i as usize);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ctx() -> ReshapeContext {
        let mut c = ReshapeContext {
            base_faces: vec![(0, 4)],
            base_corner_verts: vec![0, 1, 2, 3],
            base_edges: vec![[0, 1], [1, 2], [2, 3], [3, 0]],
            mdisps: Some(vec![MDisps {
                disps: vec![[0.0; 3]; 9],
                hidden: vec![],
            }; 4]),
            ..Default::default()
        };
        assert!(c.create_from_ccg(1, 2));
        c
    }
    #[test]
    fn ptex_round_trip() {
        let c = ctx();
        for corner in 0..4 {
            let g = GridCoord {
                grid_index: corner,
                u: 0.25,
                v: 0.75,
            };
            let p = c.grid_coord_to_ptex(&g).unwrap();
            let back = c.ptex_coord_to_grid(&p).unwrap();
            assert_eq!(back.grid_index, corner);
            assert!((back.u - 0.25).abs() < 1e-6 && (back.v - 0.75).abs() < 1e-6);
        }
    }
    #[test]
    fn tangent_round_trip() {
        let mut c = ctx();
        if let Some(grids) = &mut c.mdisps {
            for g in grids.iter_mut() {
                for d in g.disps.iter_mut() {
                    *d = [1.0, 2.0, 3.0];
                }
            }
        }
        let limit = |_: &GridCoord| {
            (
                [10.0, 0.0, 0.0],
                [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            )
        };
        assign_final_coords_from_mdisps(&mut c, &limit);
        assert_eq!(c.mdisps.as_ref().unwrap()[0].disps[0], [11.0, 2.0, 3.0]);
        object_grids_to_tangent_displacement(&mut c, &limit);
        assert_eq!(c.mdisps.as_ref().unwrap()[0].disps[0], [1.0, 2.0, 3.0]);
    }
    #[test]
    fn ensure_and_store() {
        let mut grids = vec![MDisps::default(); 2];
        let mut masks = vec![GridPaintMask::default(); 2];
        ensure_grids(&mut grids, Some(&mut masks), 3);
        assert_eq!(grids[0].disps.len(), 25);
        assert_eq!(masks[0].level, 3);
    }
}
