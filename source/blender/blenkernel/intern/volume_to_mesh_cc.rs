//! Converting a scalar volume grid to a triangle/quad mesh.
//!
//! Resolution handling (grid / voxel-amount / voxel-size), the
//! mesh-filling step with reversed winding, and edge derivation
//! follow the upstream structure.  The isosurface itself is a
//! marching-tetrahedra kernel over a dense scalar grid instead of
//! OpenVDB's adaptive dual contouring, so output is triangles only.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/volume_to_mesh.cc";
pub const ORIGINAL_LINES: usize = 215;
pub const STATUS: &str = "written-partial: OpenVDB volumeToMesh adaptive dual contouring (quads, adaptivity) replaced by marching tetrahedra (triangles only, adaptivity ignored); GridTransformer BoxSampler replaced by trilinear resampling of a dense grid";

use std::collections::HashSet;

pub type Float3 = [f32; 3];
pub type Mat4 = [[f32; 4]; 4];

pub const IDENTITY_MAT4: Mat4 = [
    [1.0, 0.0, 0.0, 0.0],
    [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0],
    [0.0, 0.0, 0.0, 1.0],
];

/// Resolution modes, values verified in `DNA_modifier_types.h`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum VolumeToMeshResolutionMode {
    Grid = 0,
    VoxelAmount = 1,
    VoxelSize = 2,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VolumeToMeshResolution {
    pub mode: VolumeToMeshResolutionMode,
    /// Voxel size in `VoxelSize` mode, voxel count along the longest
    /// extent in `VoxelAmount` mode; unused in `Grid` mode.
    pub setting: f32,
}

impl VolumeToMeshResolution {
    pub fn grid() -> Self {
        Self { mode: VolumeToMeshResolutionMode::Grid, setting: 0.0 }
    }
    pub fn voxel_size(size: f32) -> Self {
        Self { mode: VolumeToMeshResolutionMode::VoxelSize, setting: size }
    }
    pub fn voxel_amount(amount: f32) -> Self {
        Self { mode: VolumeToMeshResolutionMode::VoxelAmount, setting: amount }
    }
}

/// Dense scalar grid stand-in for an OpenVDB scalar grid.  Values are
/// x-fastest; `index_to_object` maps voxel indices to mesh space.
#[derive(Debug, Clone)]
pub struct ScalarGrid {
    pub dims: [usize; 3],
    pub values: Vec<f32>,
    pub voxel_size: Float3,
    pub index_to_object: Mat4,
    pub is_scalar: bool,
}

impl ScalarGrid {
    pub fn new(dims: [usize; 3], values: Vec<f32>) -> Self {
        Self {
            dims,
            values,
            voxel_size: [1.0; 3],
            index_to_object: IDENTITY_MAT4,
            is_scalar: true,
        }
    }
    fn value(&self, x: i64, y: i64, z: i64) -> f32 {
        if x < 0 || y < 0 || z < 0 {
            return 0.0;
        }
        let (x, y, z) = (x as usize, y as usize, z as usize);
        if x >= self.dims[0] || y >= self.dims[1] || z >= self.dims[2] {
            return 0.0;
        }
        self.values[(z * self.dims[1] + y) * self.dims[0] + x]
    }
    fn sample_trilinear(&self, point: [f32; 3]) -> f32 {
        let base: [i64; 3] = std::array::from_fn(|axis| point[axis].floor() as i64);
        let frac: [f32; 3] = std::array::from_fn(|axis| point[axis] - base[axis] as f32);
        let mut sum = 0.0;
        for dz in 0..2 {
            for dy in 0..2 {
                for dx in 0..2 {
                    let weight = [dx, dy, dz]
                        .iter()
                        .enumerate()
                        .map(|(axis, &step)| if step == 1 { frac[axis] } else { 1.0 - frac[axis] })
                        .product::<f32>();
                    sum += weight * self.value(base[0] + dx, base[1] + dy, base[2] + dz);
                }
            }
        }
        sum
    }
    /// World-space extents of the active region (whole dense grid).
    fn world_extents(&self) -> Float3 {
        std::array::from_fn(|axis| self.dims[axis] as f32 * self.voxel_size[axis])
    }
}

/// Raw isosurface data in the shape the upstream OpenVDB call returns.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct OpenVdbMeshData {
    pub verts: Vec<Float3>,
    pub tris: Vec<[i32; 3]>,
    pub quads: Vec<[i32; 4]>,
}

impl OpenVdbMeshData {
    pub fn is_empty(&self) -> bool {
        self.verts.is_empty()
    }
}

#[derive(Debug, Clone, Default)]
pub struct VolumeToMeshDataResult {
    pub data: OpenVdbMeshData,
    pub error: String,
}

struct VolumeToMeshOp<'a> {
    grid: &'a ScalarGrid,
    resolution: VolumeToMeshResolution,
    threshold: f32,
    adaptivity: f32,
}

impl VolumeToMeshOp<'_> {
    fn compute_desired_voxel_size(&self) -> Option<f32> {
        match self.resolution.mode {
            VolumeToMeshResolutionMode::VoxelSize => Some(self.resolution.setting),
            VolumeToMeshResolutionMode::VoxelAmount => {
                let extents = self.grid.world_extents();
                let max_extent = extents.iter().copied().fold(0.0f32, f32::max);
                if max_extent == 0.0 || self.resolution.setting == 0.0 {
                    None
                } else {
                    Some(max_extent / self.resolution.setting)
                }
            }
            VolumeToMeshResolutionMode::Grid => None,
        }
    }

    fn compute_resolution_factor(&self) -> Option<f32> {
        let current = self.grid.voxel_size.iter().copied().fold(0.0f32, f32::max);
        let desired = self.compute_desired_voxel_size()?;
        if desired == 0.0 {
            None
        } else {
            Some(current / desired)
        }
    }

    /// Resample so voxel size scales by `1 / factor`, keeping the
    /// same world coverage (transform columns scaled accordingly).
    fn create_grid_with_changed_resolution(&self, factor: f32) -> ScalarGrid {
        debug_assert!(factor > 0.0);
        let dims: [usize; 3] = std::array::from_fn(|axis| {
            ((self.grid.dims[axis] as f32 * factor).round() as usize).max(1)
        });
        let mut values = Vec::with_capacity(dims[0] * dims[1] * dims[2]);
        for z in 0..dims[2] {
            for y in 0..dims[1] {
                for x in 0..dims[0] {
                    let source = [
                        (x as f32 + 0.5) / factor - 0.5,
                        (y as f32 + 0.5) / factor - 0.5,
                        (z as f32 + 0.5) / factor - 0.5,
                    ];
                    values.push(self.grid.sample_trilinear(source));
                }
            }
        }
        let mut index_to_object = self.grid.index_to_object;
        for col in 0..3 {
            for row in 0..4 {
                index_to_object[col][row] /= factor;
            }
        }
        ScalarGrid {
            dims,
            values,
            voxel_size: std::array::from_fn(|axis| self.grid.voxel_size[axis] / factor),
            index_to_object,
            is_scalar: true,
        }
    }

    fn generate(&self) -> Result<OpenVdbMeshData, String> {
        if !self.grid.is_scalar {
            return Ok(OpenVdbMeshData::default());
        }
        if self.grid.values.len() != self.grid.dims.iter().product::<usize>() {
            return Err("grid value count does not match dimensions".to_string());
        }
        let _ = self.adaptivity; // Named omission: no adaptive simplification.
        if self.resolution.mode == VolumeToMeshResolutionMode::Grid {
            return Ok(grid_to_mesh_data(self.grid, self.threshold));
        }
        match self.compute_resolution_factor() {
            Some(factor) if factor > 0.0 && factor.is_finite() => {
                let resampled = self.create_grid_with_changed_resolution(factor);
                Ok(grid_to_mesh_data(&resampled, self.threshold))
            }
            _ => Ok(OpenVdbMeshData::default()),
        }
    }
}

fn transform_point(mat: &Mat4, point: Float3) -> Float3 {
    std::array::from_fn(|row| {
        mat[0][row] * point[0] + mat[1][row] * point[1] + mat[2][row] * point[2] + mat[3][row]
    })
}

/// Marching tetrahedra: each voxel cube is split into six tetrahedra
/// around the main diagonal; sign changes against `threshold` emit
/// interpolated triangles wound to face away from the solid side.
fn grid_to_mesh_data(grid: &ScalarGrid, threshold: f32) -> OpenVdbMeshData {
    // Cube corners in (x, y, z) bit order.
    let corners: [[i64; 3]; 8] = std::array::from_fn(|i| {
        [i64::from(i & 1 != 0), i64::from(i & 2 != 0), i64::from(i & 4 != 0)]
    });
    // Six tetrahedra sharing the 0-7 diagonal.
    let tets: [[usize; 4]; 6] = [
        [0, 1, 3, 7],
        [0, 1, 5, 7],
        [0, 4, 5, 7],
        [0, 4, 6, 7],
        [0, 2, 6, 7],
        [0, 2, 3, 7],
    ];
    let mut data = OpenVdbMeshData::default();
    // Pad by one background voxel so surfaces close at the border.
    for z in -1..grid.dims[2] as i64 {
        for y in -1..grid.dims[1] as i64 {
            for x in -1..grid.dims[0] as i64 {
                let positions: [Float3; 8] = std::array::from_fn(|i| {
                    transform_point(
                        &grid.index_to_object,
                        [
                            (x + corners[i][0]) as f32,
                            (y + corners[i][1]) as f32,
                            (z + corners[i][2]) as f32,
                        ],
                    )
                });
                let values: [f32; 8] = std::array::from_fn(|i| {
                    grid.value(x + corners[i][0], y + corners[i][1], z + corners[i][2])
                });
                for tet in tets {
                    emit_tet(&positions, &values, tet, threshold, &mut data);
                }
            }
        }
    }
    data
}

fn emit_tet(
    positions: &[Float3; 8],
    values: &[f32; 8],
    tet: [usize; 4],
    threshold: f32,
    data: &mut OpenVdbMeshData,
) {
    let inside: Vec<usize> = tet.iter().copied().filter(|&i| values[i] >= threshold).collect();
    let outside: Vec<usize> = tet.iter().copied().filter(|&i| values[i] < threshold).collect();
    if inside.is_empty() || outside.is_empty() {
        return;
    }
    let crossing = |a: usize, b: usize| -> Float3 {
        let denom = values[b] - values[a];
        let t = if denom == 0.0 { 0.5 } else { (threshold - values[a]) / denom };
        std::array::from_fn(|axis| positions[a][axis] + t * (positions[b][axis] - positions[a][axis]))
    };
    let mut push_tri = |points: [Float3; 3], solid_ref: Float3| {
        // Wind so the normal points away from the solid reference.
        let u = sub(points[1], points[0]);
        let v = sub(points[2], points[0]);
        let normal = cross(u, v);
        let to_solid = sub(solid_ref, points[0]);
        let ordered = if dot(normal, to_solid) > 0.0 {
            [points[0], points[2], points[1]]
        } else {
            points
        };
        let base = data.verts.len() as i32;
        data.verts.extend(ordered);
        data.tris.push([base, base + 1, base + 2]);
    };
    match inside.len() {
        1 => {
            let a = inside[0];
            push_tri(
                [crossing(a, outside[0]), crossing(a, outside[1]), crossing(a, outside[2])],
                positions[a],
            );
        }
        3 => {
            let a = outside[0];
            let solid = centroid([positions[inside[0]], positions[inside[1]], positions[inside[2]]]);
            push_tri(
                [crossing(a, inside[0]), crossing(a, inside[1]), crossing(a, inside[2])],
                solid,
            );
        }
        2 => {
            let (a, b) = (inside[0], inside[1]);
            let (c, d) = (outside[0], outside[1]);
            let solid = centroid([positions[a], positions[b], positions[a]]);
            let quad = [crossing(a, c), crossing(a, d), crossing(b, d), crossing(b, c)];
            push_tri([quad[0], quad[1], quad[2]], solid);
            push_tri([quad[0], quad[2], quad[3]], solid);
        }
        _ => unreachable!(),
    }
}

fn sub(a: Float3, b: Float3) -> Float3 {
    std::array::from_fn(|axis| a[axis] - b[axis])
}
fn cross(a: Float3, b: Float3) -> Float3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn dot(a: Float3, b: Float3) -> f32 {
    a.iter().zip(b.iter()).map(|(x, y)| x * y).sum()
}
fn centroid(points: [Float3; 3]) -> Float3 {
    std::array::from_fn(|axis| points.iter().map(|p| p[axis]).sum::<f32>() / 3.0)
}

pub fn volume_to_mesh_data(
    grid: &ScalarGrid,
    resolution: VolumeToMeshResolution,
    threshold: f32,
    adaptivity: f32,
) -> VolumeToMeshDataResult {
    let op = VolumeToMeshOp { grid, resolution, threshold, adaptivity };
    match op.generate() {
        Ok(data) => VolumeToMeshDataResult { data, error: String::new() },
        Err(message) => VolumeToMeshDataResult {
            data: OpenVdbMeshData::default(),
            error: format!("OpenVDB error: {message}"),
        },
    }
}

/// Blender-style mesh arrays: face offsets into the corner list.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Mesh {
    pub vert_positions: Vec<Float3>,
    pub face_offsets: Vec<i32>,
    pub corner_verts: Vec<i32>,
    pub edges: Vec<[i32; 2]>,
    pub smooth: bool,
}

/// Write raw isosurface data into mesh arrays at the given offsets,
/// reversing each face's vertex order for correct normals.
#[allow(clippy::too_many_arguments)]
pub fn fill_mesh_from_openvdb_data(
    data: &OpenVdbMeshData,
    vert_offset: usize,
    face_offset: usize,
    loop_offset: usize,
    vert_positions: &mut [Float3],
    face_offsets: &mut [i32],
    corner_verts: &mut [i32],
) {
    vert_positions[vert_offset..vert_offset + data.verts.len()].copy_from_slice(&data.verts);
    for (i, tri) in data.tris.iter().enumerate() {
        face_offsets[face_offset + i] = (loop_offset + 3 * i) as i32;
        for j in 0..3 {
            corner_verts[loop_offset + 3 * i + j] = vert_offset as i32 + tri[2 - j];
        }
    }
    let quad_offset = face_offset + data.tris.len();
    let quad_loop_offset = loop_offset + data.tris.len() * 3;
    for (i, quad) in data.quads.iter().enumerate() {
        face_offsets[quad_offset + i] = (quad_loop_offset + 4 * i) as i32;
        for j in 0..4 {
            corner_verts[quad_loop_offset + 4 * i + j] = vert_offset as i32 + quad[3 - j];
        }
    }
}

fn mesh_calc_edges(mesh: &mut Mesh) {
    let mut seen = HashSet::new();
    let face_count = mesh.face_offsets.len();
    for face in 0..face_count {
        let start = mesh.face_offsets[face] as usize;
        let end = if face + 1 < face_count {
            mesh.face_offsets[face + 1] as usize
        } else {
            mesh.corner_verts.len()
        };
        for corner in start..end {
            let a = mesh.corner_verts[corner];
            let b = mesh.corner_verts[if corner + 1 == end { start } else { corner + 1 }];
            let edge = if a < b { [a, b] } else { [b, a] };
            if seen.insert(edge) {
                mesh.edges.push(edge);
            }
        }
    }
}

pub fn volume_to_mesh(
    grid: &ScalarGrid,
    resolution: VolumeToMeshResolution,
    threshold: f32,
    adaptivity: f32,
) -> Mesh {
    let data = volume_to_mesh_data(grid, resolution, threshold, adaptivity).data;
    let tot_loops = 3 * data.tris.len() + 4 * data.quads.len();
    let tot_faces = data.tris.len() + data.quads.len();
    let mut mesh = Mesh {
        vert_positions: vec![[0.0; 3]; data.verts.len()],
        face_offsets: vec![0; tot_faces],
        corner_verts: vec![0; tot_loops],
        edges: Vec::new(),
        smooth: false,
    };
    fill_mesh_from_openvdb_data(
        &data,
        0,
        0,
        0,
        &mut mesh.vert_positions,
        &mut mesh.face_offsets,
        &mut mesh.corner_verts,
    );
    mesh_calc_edges(&mut mesh);
    mesh.smooth = false;
    mesh
}

pub fn volume_grid_to_mesh(grid: &ScalarGrid, threshold: f32, adaptivity: f32) -> Mesh {
    volume_to_mesh(grid, VolumeToMeshResolution::grid(), threshold, adaptivity)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn single_voxel_grid() -> ScalarGrid {
        ScalarGrid::new([1, 1, 1], vec![1.0])
    }

    #[test]
    fn single_voxel_produces_closed_surface() {
        let result = volume_to_mesh_data(
            &single_voxel_grid(),
            VolumeToMeshResolution::grid(),
            0.5,
            0.0,
        );
        assert!(result.error.is_empty());
        assert!(!result.data.is_empty());
        assert_eq!(result.data.verts.len(), result.data.tris.len() * 3);
        let mesh = volume_grid_to_mesh(&single_voxel_grid(), 0.5, 0.0);
        assert_eq!(mesh.face_offsets.len(), result.data.tris.len());
        assert_eq!(mesh.corner_verts.len(), result.data.tris.len() * 3);
        assert!(!mesh.edges.is_empty());
        assert!(!mesh.smooth);
    }

    #[test]
    fn empty_and_non_scalar_grids_produce_nothing() {
        let empty = ScalarGrid::new([2, 2, 2], vec![0.0; 8]);
        assert!(volume_grid_to_mesh(&empty, 0.5, 0.0).vert_positions.is_empty());
        let mut vector = single_voxel_grid();
        vector.is_scalar = false;
        assert!(volume_grid_to_mesh(&vector, 0.5, 0.0).vert_positions.is_empty());
    }

    #[test]
    fn fill_mesh_reverses_winding_and_offsets() {
        let data = OpenVdbMeshData {
            verts: vec![[0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [1.0, 1.0, 0.0]],
            tris: vec![[0, 1, 2]],
            quads: vec![[0, 1, 3, 2]],
        };
        let mut positions = vec![[9.0; 3]; 6];
        let mut offsets = vec![-1; 3];
        let mut corners = vec![-1; 9];
        fill_mesh_from_openvdb_data(&data, 2, 1, 2, &mut positions, &mut offsets, &mut corners);
        assert_eq!(positions[2], [0.0; 3]);
        assert_eq!(offsets, vec![-1, 2, 5]);
        assert_eq!(&corners[2..5], &[4, 3, 2]);
        assert_eq!(&corners[5..9], &[4, 5, 3, 2]);
    }

    #[test]
    fn resolution_factor_math() {
        let mut grid = ScalarGrid::new([10, 5, 5], vec![1.0; 250]);
        grid.voxel_size = [0.5, 0.5, 0.5];
        // Longest extent 5.0; 10 voxels along it -> size 0.5 -> factor 1.
        let op = VolumeToMeshOp {
            grid: &grid,
            resolution: VolumeToMeshResolution::voxel_amount(10.0),
            threshold: 0.5,
            adaptivity: 0.0,
        };
        assert_eq!(op.compute_desired_voxel_size(), Some(0.5));
        assert_eq!(op.compute_resolution_factor(), Some(1.0));
        let finer = VolumeToMeshOp {
            grid: &grid,
            resolution: VolumeToMeshResolution::voxel_size(0.25),
            threshold: 0.5,
            adaptivity: 0.0,
        };
        assert_eq!(finer.compute_resolution_factor(), Some(2.0));
        let resampled = finer.create_grid_with_changed_resolution(2.0);
        assert_eq!(resampled.dims, [20, 10, 10]);
        assert_eq!(resampled.voxel_size, [0.25; 3]);
    }
}
