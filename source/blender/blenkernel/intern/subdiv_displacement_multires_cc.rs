//! Multires displacement as a subdiv displacement evaluator: reads
//! per-corner displacement grids (MDisps), converts tangent-space
//! displacement to object space, and averages across grid boundaries
//! so neighbouring ptex faces agree on shared edges/corners.

pub const ORIGINAL_PATH: &str =
    "source/blender/blenkernel/intern/subdiv_displacement_multires.cc";
pub const ORIGINAL_LINES: u32 = 452;
pub const STATUS: &str = "written-partial: limit-surface derivative evaluation and external multires file read are injected trait/hook; CustomData CD_MDISPS lookup reduced to owned grids";

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}
impl Float3 {
    pub const ZERO: Self = Self { x: 0.0, y: 0.0, z: 0.0 };
    pub fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }
    pub fn cross(self, o: Self) -> Self {
        Self::new(
            self.y * o.z - self.z * o.y,
            self.z * o.x - self.x * o.z,
            self.x * o.y - self.y * o.x,
        )
    }
    pub fn normalized(self) -> Self {
        let len = (self.x * self.x + self.y * self.y + self.z * self.z).sqrt();
        if len == 0.0 {
            Self::ZERO
        } else {
            self * (1.0 / len)
        }
    }
}
impl std::ops::Add for Float3 {
    type Output = Self;
    fn add(self, o: Self) -> Self {
        Self::new(self.x + o.x, self.y + o.y, self.z + o.z)
    }
}
impl std::ops::AddAssign for Float3 {
    fn add_assign(&mut self, o: Self) {
        *self = *self + o;
    }
}
impl std::ops::Mul<f32> for Float3 {
    type Output = Self;
    fn mul(self, s: f32) -> Self {
        Self::new(self.x * s, self.y * s, self.z * s)
    }
}

/// Column-basis 3x3 (x/y/z axes), as Blender's float3x3.
#[derive(Clone, Copy, Debug)]
pub struct Float3x3 {
    pub x_axis: Float3,
    pub y_axis: Float3,
    pub z_axis: Float3,
}
impl Float3x3 {
    pub fn transform_direction(&self, v: Float3) -> Float3 {
        self.x_axis * v.x + self.y_axis * v.y + self.z_axis * v.z
    }
}

/// Tangent frame for a grid corner, from limit-surface derivatives.
/// Axis assignment per corner follows multires_inline.hh.
pub fn construct_tangent_matrix(d_p_du: Float3, d_p_dv: Float3, corner: i32) -> Float3x3 {
    let (x, y) = match corner {
        0 => (d_p_dv * -1.0, d_p_du * -1.0),
        1 => (d_p_du, d_p_dv * -1.0),
        2 => (d_p_dv, d_p_du),
        _ => {
            debug_assert_eq!(corner, 3);
            (d_p_du * -1.0, d_p_dv)
        }
    };
    Float3x3 {
        x_axis: x.normalized(),
        y_axis: y.normalized(),
        z_axis: d_p_du.cross(d_p_dv).normalized(),
    }
}

// --- subdiv_inline helpers (duplicated; self-contained file) ---
fn ptex_face_uv_to_grid_uv(u: f32, v: f32) -> (f32, f32) {
    (1.0 - v, 1.0 - u)
}
fn grid_uv_to_ptex_face_uv(u: f32, v: f32) -> (f32, f32) {
    (1.0 - v, 1.0 - u)
}
fn grid_size_from_level(level: i32) -> i32 {
    (1 << (level - 1)) + 1
}
fn rotate_quad_to_corner(u: f32, v: f32) -> (i32, f32, f32) {
    if u <= 0.5 && v <= 0.5 {
        (0, 2.0 * u, 2.0 * v)
    } else if u > 0.5 && v <= 0.5 {
        (1, 2.0 * v, 2.0 * (1.0 - u))
    } else if u > 0.5 && v > 0.5 {
        (2, 2.0 * (1.0 - u), 2.0 * (1.0 - v))
    } else {
        (3, 2.0 * (1.0 - v), 2.0 * u)
    }
}
fn rotate_grid_to_quad(corner: i32, gu: f32, gv: f32) -> (f32, f32) {
    match corner {
        0 => (0.5 - gv * 0.5, 0.5 - gu * 0.5),
        1 => (0.5 + gu * 0.5, 0.5 - gv * 0.5),
        2 => (0.5 + gv * 0.5, 0.5 + gu * 0.5),
        _ => (0.5 - gu * 0.5, 0.5 + gv * 0.5),
    }
}

/// One corner's displacement grid; `None` disps = empty grid.
#[derive(Clone, Debug, Default)]
pub struct MDisps {
    pub disps: Option<Vec<Float3>>,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct PolyCornerIndex {
    pub face_index: usize,
    pub corner: usize,
}

/// Which neighbouring grid(s) a boundary sample must average with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AverageWith {
    None,
    All,
    Prev,
    Next,
}

/// Limit-surface derivative provider (OpenSubdiv evaluator upstream).
pub trait LimitDerivatives {
    fn derivatives(&self, ptex_face_index: usize, u: f32, v: f32) -> (Float3, Float3);
}

pub struct MultiresDisplacementData<L> {
    pub limit: L,
    pub grid_size: i32,
    /// Face corner ranges: (start corner index, corner count) per face.
    pub faces: Vec<(usize, usize)>,
    /// Per-corner grids, indexed by corner index.
    pub mdisps: Vec<MDisps>,
    pub ptex_face_corner: Vec<PolyCornerIndex>,
    pub face_ptex_offset: Vec<usize>,
    pub is_initialized: bool,
    /// Hook for multiresModifier_ensure_external_read.
    pub ensure_external_read: Option<Box<dyn FnMut()>>,
}

pub fn count_num_ptex_faces(faces: &[(usize, usize)]) -> usize {
    faces
        .iter()
        .map(|&(_, n)| if n == 4 { 1 } else { n })
        .sum()
}

impl<L: LimitDerivatives> MultiresDisplacementData<L> {
    /// Build mapping tables. Returns None when there is no MDisps
    /// layer (dynamic-topology case), mirroring attach returning early.
    pub fn attach(
        limit: L,
        faces: Vec<(usize, usize)>,
        mdisps: Option<Vec<MDisps>>,
        totlvl: i32,
    ) -> Option<Self> {
        let mdisps = mdisps?;
        let mut ptex_face_corner = Vec::with_capacity(count_num_ptex_faces(&faces));
        let mut face_ptex_offset = Vec::with_capacity(faces.len() + 1);
        for (face_index, &(_, n)) in faces.iter().enumerate() {
            face_ptex_offset.push(ptex_face_corner.len());
            if n == 4 {
                ptex_face_corner.push(PolyCornerIndex {
                    face_index,
                    corner: 0,
                });
            } else {
                for corner in 0..n {
                    ptex_face_corner.push(PolyCornerIndex { face_index, corner });
                }
            }
        }
        face_ptex_offset.push(ptex_face_corner.len());
        Some(Self {
            limit,
            grid_size: grid_size_from_level(totlvl),
            faces,
            mdisps,
            ptex_face_corner,
            face_ptex_offset,
            is_initialized: false,
            ensure_external_read: None,
        })
    }

    pub fn initialize(&mut self) {
        if let Some(hook) = &mut self.ensure_external_read {
            hook();
        }
        self.is_initialized = true;
    }

    fn face_of(&self, ptex: usize) -> (PolyCornerIndex, usize, usize) {
        let fc = self.ptex_face_corner[ptex];
        let (start, n) = self.faces[fc.face_index];
        (fc, start, n)
    }

    /// Grid + grid UV for a ptex sample; also returns quad corner (0
    /// for non-quads).
    fn displacement_get_grid_and_coord(
        &self,
        ptex: usize,
        u: f32,
        v: f32,
    ) -> (usize, f32, f32, i32) {
        let (fc, start, n) = self.face_of(ptex);
        let start_grid = start + fc.corner;
        if n == 4 {
            let (corner, cu, cv) = rotate_quad_to_corner(u, v);
            let (gu, gv) = ptex_face_uv_to_grid_uv(cu, cv);
            (start_grid + corner as usize, gu, gv, corner)
        } else {
            let (gu, gv) = ptex_face_uv_to_grid_uv(u, v);
            (start_grid, gu, gv, 0)
        }
    }

    fn displacement_get_other_grid(&self, ptex: usize, corner: i32, delta: i32) -> usize {
        let (fc, start, n) = self.face_of(ptex);
        let effective = if n == 4 { corner as usize } else { fc.corner };
        let next = (effective as i32 + delta).rem_euclid(n as i32) as usize;
        start + next
    }

    fn read_grid(&self, grid: usize, gu: f32, gv: f32) -> (Float3, AverageWith) {
        read_displacement_grid(&self.mdisps[grid], self.grid_size, gu, gv)
    }

    fn average_read_object(
        &self,
        grid: usize,
        gu: f32,
        gv: f32,
        ptex: usize,
        corner_index: usize,
    ) -> Float3 {
        let (_, _, n) = self.face_of(ptex);
        let (u, v) = if n == 4 {
            rotate_grid_to_quad(corner_index as i32, gu, gv)
        } else {
            grid_uv_to_ptex_face_uv(gu, gv)
        };
        let quad_corner = if n == 4 { corner_index as i32 } else { 0 };
        let (d_p_du, d_p_dv) = self.limit.derivatives(ptex, u, v);
        let tangent = construct_tangent_matrix(d_p_du, d_p_dv, quad_corner);
        let (tangent_d, _) = self.read_grid(grid, gu, gv);
        tangent.transform_direction(tangent_d)
    }

    fn average_with_other(
        &self,
        ptex: usize,
        corner: i32,
        gu: f32,
        gv: f32,
        delta: i32,
        d: &mut Float3,
    ) {
        let other_grid = self.displacement_get_other_grid(ptex, corner, delta);
        let (fc, _, n) = self.face_of(ptex);
        let other_corner = (corner + delta).rem_euclid(n as i32) as usize;
        let other_ptex = if n == 4 {
            self.face_ptex_offset[fc.face_index]
        } else {
            self.face_ptex_offset[fc.face_index] + other_corner
        };
        let other_d = self.average_read_object(other_grid, gu, gv, other_ptex, other_corner);
        *d = (*d + other_d) * 0.5;
    }

    fn average_displacement(
        &self,
        average_with: AverageWith,
        ptex: usize,
        corner: i32,
        gu: f32,
        gv: f32,
        d: &mut Float3,
    ) {
        match average_with {
            AverageWith::All => {
                let (_, _, n) = self.face_of(ptex);
                for delta in 1..n as i32 {
                    self.average_with_other(ptex, corner, 0.0, 0.0, delta, d);
                }
            }
            AverageWith::Prev => self.average_with_other(ptex, corner, gv, 0.0, -1, d),
            AverageWith::Next => self.average_with_other(ptex, corner, 0.0, gu, 1, d),
            AverageWith::None => {}
        }
    }

    fn displacement_get_face_corner(&self, ptex: usize, u: f32, v: f32) -> i32 {
        let (fc, _, n) = self.face_of(ptex);
        if n == 4 {
            rotate_quad_to_corner(u, v).0
        } else {
            fc.corner as i32
        }
    }

    /// Object-space displacement at a ptex sample.
    pub fn eval_displacement(
        &self,
        ptex: usize,
        u: f32,
        v: f32,
        d_p_du: Float3,
        d_p_dv: Float3,
    ) -> Float3 {
        debug_assert!(self.is_initialized);
        let (grid, gu, gv, corner_of_quad) = self.displacement_get_grid_and_coord(ptex, u, v);
        let (tangent_d, average_with) = self.read_grid(grid, gu, gv);
        let tangent = construct_tangent_matrix(d_p_du, d_p_dv, corner_of_quad);
        let mut d = tangent.transform_direction(tangent_d);
        let corner = self.displacement_get_face_corner(ptex, u, v);
        self.average_displacement(average_with, ptex, corner, gu, gv, &mut d);
        d
    }
}

/// Nearest grid sample; reports which boundary (if any) it sits on.
/// Note original checks x==0/y==0 only: far edges belong to the
/// neighbouring grid's near edge.
pub fn read_displacement_grid(
    grid: &MDisps,
    grid_size: i32,
    gu: f32,
    gv: f32,
) -> (Float3, AverageWith) {
    let Some(disps) = &grid.disps else {
        return (Float3::ZERO, AverageWith::None);
    };
    let x = (gu * (grid_size - 1) as f32).round() as i32;
    let y = (gv * (grid_size - 1) as f32).round() as i32;
    let d = disps[(y * grid_size + x) as usize];
    let avg = if x == 0 && y == 0 {
        AverageWith::All
    } else if x == 0 {
        AverageWith::Prev
    } else if y == 0 {
        AverageWith::Next
    } else {
        AverageWith::None
    };
    (d, avg)
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Flat;
    impl LimitDerivatives for Flat {
        fn derivatives(&self, _p: usize, _u: f32, _v: f32) -> (Float3, Float3) {
            (Float3::new(1.0, 0.0, 0.0), Float3::new(0.0, 1.0, 0.0))
        }
    }
    fn grid_with(value: Float3, size: usize) -> MDisps {
        MDisps {
            disps: Some(vec![value; size * size]),
        }
    }
    #[test]
    fn quad_displacement_and_averaging() {
        // One quad, level 2 -> grid_size 3. Corner grids differ in z.
        let faces = vec![(0, 4)];
        let mdisps = (0..4)
            .map(|i| grid_with(Float3::new(0.0, 0.0, i as f32), 3))
            .collect();
        let mut data = MultiresDisplacementData::attach(Flat, faces, Some(mdisps), 2).unwrap();
        data.initialize();
        // Centre of quad: corner 2 quadrant, interior sample, z=2.
        let d = data.eval_displacement(
            0,
            0.75,
            0.75,
            Float3::new(1.0, 0.0, 0.0),
            Float3::new(0.0, 1.0, 0.0),
        );
        assert!((d.z - 2.0).abs() < 1e-6, "{d:?}");
        assert_eq!(count_num_ptex_faces(&[(0, 4), (4, 3), (7, 5)]), 1 + 3 + 5);
    }
    #[test]
    fn empty_grid_and_no_layer() {
        let (d, avg) = read_displacement_grid(&MDisps::default(), 3, 0.0, 0.0);
        assert_eq!(d, Float3::ZERO);
        assert_eq!(avg, AverageWith::None);
        assert!(MultiresDisplacementData::attach(Flat, vec![(0, 4)], None, 1).is_none());
    }
    #[test]
    fn boundary_classification() {
        let g = grid_with(Float3::ZERO, 3);
        assert_eq!(read_displacement_grid(&g, 3, 0.0, 0.0).1, AverageWith::All);
        assert_eq!(read_displacement_grid(&g, 3, 0.0, 0.5).1, AverageWith::Prev);
        assert_eq!(read_displacement_grid(&g, 3, 0.5, 0.0).1, AverageWith::Next);
        assert_eq!(read_displacement_grid(&g, 3, 0.5, 0.5).1, AverageWith::None);
    }
}
