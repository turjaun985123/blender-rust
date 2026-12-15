// Dense-grid extraction, wireframe/selection geometry and density
// scaling for volume grids.
//
// Upstream these read an OpenVDB tree.  This self-contained version
// keeps the same algorithms over a sparse voxel map (`SparseGrid`):
// dense extraction in x-fastest layout, the texture-to-object matrix,
// bounding-box wireframe/points, cube selection surface grown by a
// small factor, and the object-space density scale.  Matrices are
// column-major `[[f32; 4]; 4]` (column, then row), as in Blender.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/volume_render.cc";
pub const ORIGINAL_LINES: usize = 478;
pub const STATUS: &str = "written-partial: OpenVDB tree access (copyToDense, node-depth bounding-box traversal, grid transform) replaced by a sparse voxel map plus caller-supplied boxes/transform; no memory-bandwidth threading";

use std::collections::HashMap;

/// Grid element kinds, values verified in `BKE_volume_enums.hh`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i8)]
pub enum VolumeGridType {
    Unknown = 0,
    Boolean = 1,
    Float = 2,
    Double = 3,
    Int = 4,
    Int64 = 5,
    Mask = 6,
    VectorFloat = 7,
    VectorDouble = 8,
    VectorInt = 9,
    Points = 10,
}

impl VolumeGridType {
    /// Channels per voxel (scalar 1, vector 3, points/unknown 0).
    pub fn channels_num(self) -> usize {
        match self {
            Self::Boolean | Self::Float | Self::Double | Self::Int | Self::Int64 | Self::Mask => 1,
            Self::VectorFloat | Self::VectorDouble | Self::VectorInt => 3,
            Self::Points | Self::Unknown => 0,
        }
    }
    pub fn is_vector(self) -> bool {
        self.channels_num() == 3
    }
}

/// Display wireframe kinds, verified in `DNA_volume_types.h`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum VolumeWireframeType {
    None = 0,
    Bounds = 1,
    Boxes = 2,
    Points = 3,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum VolumeWireframeDetail {
    Coarse = 0,
    Fine = 1,
}

/// Render space, verified in `DNA_volume_types.h`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum VolumeRenderSpace {
    Object = 0,
    World = 1,
}

pub type Coord = [i32; 3];
pub type Float3 = [f32; 3];
pub type Mat4 = [[f32; 4]; 4];

pub const IDENTITY_MAT4: Mat4 = [
    [1.0, 0.0, 0.0, 0.0],
    [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0],
    [0.0, 0.0, 0.0, 1.0],
];

/// Integer bounding box.  For dense extraction `max` is the inclusive
/// last active voxel; for wireframe boxes callers pass the already
/// grown box whose `max` is the exclusive far corner (upstream adds
/// one to the node box before taking corners/centers).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CoordBBox {
    pub min: Coord,
    pub max: Coord,
}

impl CoordBBox {
    pub fn new(min: Coord, max: Coord) -> Self {
        Self { min, max }
    }
    pub fn is_empty(&self) -> bool {
        (0..3).any(|axis| self.max[axis] < self.min[axis])
    }
    /// Inclusive voxel count per axis.
    pub fn dim(&self) -> [i64; 3] {
        std::array::from_fn(|axis| i64::from(self.max[axis]) - i64::from(self.min[axis]) + 1)
    }
    pub fn volume(&self) -> i64 {
        if self.is_empty() {
            0
        } else {
            self.dim().iter().product()
        }
    }
    /// Grow `max` by one on every axis (exclusive far corner).
    pub fn grown_max(&self) -> Self {
        Self { min: self.min, max: std::array::from_fn(|axis| self.max[axis] + 1) }
    }
    /// Lexicographic corners: x varies slowest in bit order 4,2,1 as
    /// upstream corner enumeration (0=min corner, 7=max corner).
    pub fn corner_points(&self) -> [Coord; 8] {
        std::array::from_fn(|i| {
            [
                if i & 4 != 0 { self.max[0] } else { self.min[0] },
                if i & 2 != 0 { self.max[1] } else { self.min[1] },
                if i & 1 != 0 { self.max[2] } else { self.min[2] },
            ]
        })
    }
    pub fn center(&self) -> [f64; 3] {
        std::array::from_fn(|axis| (f64::from(self.min[axis]) + f64::from(self.max[axis])) * 0.5)
    }
}

/// One stored voxel, already widened to the channel layout used by
/// dense extraction (scalar in slot 0, vectors in slots 0..3).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Voxel(pub [f32; 3]);

impl Voxel {
    pub fn scalar(value: f32) -> Self {
        Self([value, 0.0, 0.0])
    }
}

/// Sparse stand-in for an OpenVDB grid: only active voxels are stored,
/// everything else reads as the zero background.
#[derive(Debug, Clone)]
pub struct SparseGrid {
    pub grid_type: VolumeGridType,
    pub voxels: HashMap<Coord, Voxel>,
    /// Index-space to object-space transform (column-major).
    pub index_to_object: Mat4,
}

impl SparseGrid {
    pub fn new(grid_type: VolumeGridType) -> Self {
        Self { grid_type, voxels: HashMap::new(), index_to_object: IDENTITY_MAT4 }
    }
    pub fn set(&mut self, coord: Coord, voxel: Voxel) {
        self.voxels.insert(coord, voxel);
    }
    pub fn get(&self, coord: Coord) -> Voxel {
        self.voxels.get(&coord).copied().unwrap_or(Voxel([0.0; 3]))
    }
    pub fn active_bbox(&self) -> Option<CoordBBox> {
        let mut iter = self.voxels.keys();
        let first = *iter.next()?;
        let mut bbox = CoordBBox::new(first, first);
        for coord in iter {
            for axis in 0..3 {
                bbox.min[axis] = bbox.min[axis].min(coord[axis]);
                bbox.max[axis] = bbox.max[axis].max(coord[axis]);
            }
        }
        Some(bbox)
    }
    pub fn index_to_world(&self, index: [f64; 3]) -> Float3 {
        transform_point_f64(&self.index_to_object, index)
    }
}

pub fn transform_point(mat: &Mat4, point: Float3) -> Float3 {
    std::array::from_fn(|row| {
        mat[0][row] * point[0] + mat[1][row] * point[1] + mat[2][row] * point[2] + mat[3][row]
    })
}

fn transform_point_f64(mat: &Mat4, point: [f64; 3]) -> Float3 {
    std::array::from_fn(|row| {
        (f64::from(mat[0][row]) * point[0]
            + f64::from(mat[1][row]) * point[1]
            + f64::from(mat[2][row]) * point[2]
            + f64::from(mat[3][row])) as f32
    })
}

pub fn mul_mat4(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut out = [[0.0f32; 4]; 4];
    for col in 0..4 {
        for row in 0..4 {
            out[col][row] = (0..4).map(|k| a[k][row] * b[col][k]).sum();
        }
    }
    out
}

/// Dense float grid handed to the renderer; owns its voxel buffer, so
/// clearing is simply dropping / emptying it.
#[derive(Debug, Clone, PartialEq)]
pub struct DenseFloatVolumeGrid {
    pub grid_type: VolumeGridType,
    pub resolution: [i32; 3],
    pub texture_to_object: Mat4,
    pub channels: usize,
    pub voxels: Vec<f32>,
}

impl DenseFloatVolumeGrid {
    pub fn clear(&mut self) {
        self.voxels.clear();
        self.voxels.shrink_to_fit();
    }
}

/// Copy the active region into a dense x-fastest buffer.  Returns
/// `None` for an empty grid or when a bbox index magnitude exceeds
/// 2^30, where upstream dense extraction would overflow.
pub fn volume_grid_dense_floats(grid: &SparseGrid) -> Option<DenseFloatVolumeGrid> {
    let bbox = grid.active_bbox()?;
    let max_index = bbox
        .min
        .iter()
        .chain(bbox.max.iter())
        .map(|value| i64::from(*value).abs())
        .max()
        .unwrap_or(0);
    if max_index > (1 << 30) {
        return None;
    }
    let dim = bbox.dim();
    let resolution: [i32; 3] = std::array::from_fn(|axis| dim[axis] as i32);
    let channels = grid.grid_type.channels_num();
    let num_voxels = (dim[0] * dim[1] * dim[2]) as usize;
    let mut voxels = vec![0.0f32; channels * num_voxels];
    if channels > 0 {
        extract_dense_float_voxels(grid, &bbox, &mut voxels);
    }
    Some(DenseFloatVolumeGrid {
        grid_type: grid.grid_type,
        resolution,
        texture_to_object: create_texture_to_object_matrix(&grid.index_to_object, &bbox),
        channels,
        voxels,
    })
}

fn extract_dense_float_voxels(grid: &SparseGrid, bbox: &CoordBBox, out: &mut [f32]) {
    let dim = bbox.dim();
    let channels = grid.grid_type.channels_num();
    for z in 0..dim[2] {
        for y in 0..dim[1] {
            for x in 0..dim[0] {
                let coord = [
                    bbox.min[0] + x as i32,
                    bbox.min[1] + y as i32,
                    bbox.min[2] + z as i32,
                ];
                let voxel = grid.get(coord);
                let base = ((z * dim[1] + y) * dim[0] + x) as usize * channels;
                out[base..base + channels].copy_from_slice(&voxel.0[..channels]);
            }
        }
    }
}

/// Texture coordinates run 0..1 across the bbox; voxel centers sit at
/// half-integer index coordinates, hence the -0.5 shift.
pub fn create_texture_to_object_matrix(index_to_object: &Mat4, bbox: &CoordBBox) -> Mat4 {
    let dim = bbox.dim();
    let mut texture_to_index = IDENTITY_MAT4;
    for axis in 0..3 {
        texture_to_index[axis][axis] = dim[axis] as f32;
        texture_to_index[3][axis] = bbox.min[axis] as f32 - 0.5;
    }
    mul_mat4(index_to_object, &texture_to_index)
}

pub fn boxes_to_center_points(boxes: &[CoordBBox], grid: &SparseGrid) -> Vec<Float3> {
    boxes.iter().map(|bbox| grid.index_to_world(bbox.center())).collect()
}

pub fn boxes_to_corner_points(boxes: &[CoordBBox], grid: &SparseGrid) -> Vec<Float3> {
    let mut verts = Vec::with_capacity(boxes.len() * 8);
    for bbox in boxes {
        for corner in bbox.corner_points() {
            verts.push(grid.index_to_world(std::array::from_fn(|axis| f64::from(corner[axis]))));
        }
    }
    verts
}

const BOX_EDGES: [[usize; 2]; 12] = [
    [0, 1], [0, 2], [0, 4], [1, 3], [1, 5], [2, 3],
    [2, 6], [3, 7], [4, 5], [4, 6], [5, 7], [6, 7],
];

const BOX_TRIS: [[usize; 3]; 12] = [
    [0, 1, 4], [4, 1, 5], [0, 2, 1], [1, 2, 3], [1, 3, 5], [5, 3, 7],
    [6, 4, 5], [7, 5, 6], [2, 0, 4], [2, 4, 6], [3, 7, 2], [6, 2, 7],
];

pub fn boxes_to_edge_mesh(
    boxes: &[CoordBBox],
    grid: &SparseGrid,
    verts: &mut Vec<Float3>,
    edges: &mut Vec<[i32; 2]>,
) {
    let mut vert_offset = verts.len() as i32;
    verts.extend(boxes_to_corner_points(boxes, grid));
    for _ in boxes {
        for edge in BOX_EDGES {
            edges.push([vert_offset + edge[0] as i32, vert_offset + edge[1] as i32]);
        }
        vert_offset += 8;
    }
}

pub fn boxes_to_cube_mesh(
    boxes: &[CoordBBox],
    grid: &SparseGrid,
    verts: &mut Vec<Float3>,
    tris: &mut Vec<[i32; 3]>,
) {
    let mut vert_offset = verts.len() as i32;
    verts.extend(boxes_to_corner_points(boxes, grid));
    for _ in boxes {
        for tri in BOX_TRIS {
            tris.push(std::array::from_fn(|i| vert_offset + tri[i] as i32));
        }
        vert_offset += 8;
    }
}

/// Wireframe geometry for one grid.  `boxes` are the node bounding
/// boxes for the requested detail (coarse = shallower tree level);
/// upstream derives them from the OpenVDB tree, here the caller does.
pub fn volume_grid_wireframe(
    wireframe_type: VolumeWireframeType,
    detail: VolumeWireframeDetail,
    grid: &SparseGrid,
    boxes: &[CoordBBox],
) -> (Vec<Float3>, Vec<[i32; 2]>) {
    let _ = detail; // Detail only selects which boxes the caller built.
    let mut verts = Vec::new();
    let mut edges = Vec::new();
    match wireframe_type {
        VolumeWireframeType::None => {}
        VolumeWireframeType::Bounds => {
            if let Some(bbox) = grid.active_bbox() {
                boxes_to_edge_mesh(&[bbox.grown_max()], grid, &mut verts, &mut edges);
            }
        }
        VolumeWireframeType::Points => {
            verts = boxes_to_center_points(boxes, grid);
        }
        VolumeWireframeType::Boxes => {
            boxes_to_edge_mesh(boxes, grid, &mut verts, &mut edges);
        }
    }
    (verts, edges)
}

/// Push every vertex away from its triangle neighbours, lengthening
/// edges; averaged over the triangles touching the vertex.
pub fn grow_triangles(verts: &mut [Float3], tris: &[[i32; 3]], factor: f32) {
    let mut offsets = vec![[0.0f32; 3]; verts.len()];
    let mut weights = vec![0.0f32; verts.len()];
    for tri in tris {
        for corner in 0..3 {
            let index = tri[corner] as usize;
            let other_a = verts[tri[(corner + 1) % 3] as usize];
            let other_b = verts[tri[(corner + 2) % 3] as usize];
            for axis in 0..3 {
                offsets[index][axis] +=
                    factor * (2.0 * verts[index][axis] - other_a[axis] - other_b[axis]);
            }
            weights[index] += 1.0;
        }
    }
    for (index, vert) in verts.iter_mut().enumerate() {
        if weights[index] > 0.0 {
            for axis in 0..3 {
                vert[axis] += offsets[index][axis] / weights[index];
            }
        }
    }
}

/// Cube surface over the coarse boxes, slightly grown so the selection
/// outline does not z-fight the volume bounds.
pub fn volume_grid_selection_surface(
    grid: &SparseGrid,
    coarse_boxes: &[CoordBBox],
) -> (Vec<Float3>, Vec<[i32; 3]>) {
    let mut verts = Vec::new();
    let mut tris = Vec::new();
    boxes_to_cube_mesh(coarse_boxes, grid, &mut verts, &mut tris);
    grow_triangles(&mut verts, &tris, 0.01);
    (verts, tris)
}

/// Density must be rescaled by the object transform in object space:
/// the reciprocal length of the transformed unit diagonal direction.
pub fn volume_density_scale(space: VolumeRenderSpace, matrix: &Mat4) -> f32 {
    if space != VolumeRenderSpace::Object {
        return 1.0;
    }
    let unit = 1.0 / 3.0f32.sqrt();
    let direction = [unit, unit, unit];
    let transformed: Float3 = std::array::from_fn(|row| {
        matrix[0][row] * direction[0] + matrix[1][row] * direction[1] + matrix[2][row] * direction[2]
    });
    let length = transformed.iter().map(|v| v * v).sum::<f32>().sqrt();
    if length == 0.0 {
        1.0
    } else {
        1.0 / length
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_grid() -> SparseGrid {
        let mut grid = SparseGrid::new(VolumeGridType::Float);
        grid.set([0, 0, 0], Voxel::scalar(1.0));
        grid.set([1, 0, 0], Voxel::scalar(2.0));
        grid.set([0, 1, 1], Voxel::scalar(3.0));
        grid
    }

    #[test]
    fn dense_extraction_layout_and_matrix() {
        let dense = volume_grid_dense_floats(&sample_grid()).expect("dense grid");
        assert_eq!(dense.resolution, [2, 2, 2]);
        assert_eq!(dense.channels, 1);
        // x fastest, then y, then z; inactive voxels are background 0.
        assert_eq!(dense.voxels, vec![1.0, 2.0, 0.0, 0.0, 0.0, 0.0, 3.0, 0.0]);
        assert_eq!(dense.texture_to_object[0][0], 2.0);
        assert_eq!(dense.texture_to_object[3], [-0.5, -0.5, -0.5, 1.0]);
    }

    #[test]
    fn dense_rejects_empty_and_huge_indices() {
        assert!(volume_grid_dense_floats(&SparseGrid::new(VolumeGridType::Float)).is_none());
        // Upstream guard is max_bbox_index > (1 << 30): exactly 2^30
        // is allowed, one past it is rejected.
        let mut grid = SparseGrid::new(VolumeGridType::Float);
        grid.set([1 << 30, 0, 0], Voxel::scalar(1.0));
        assert_eq!(
            volume_grid_dense_floats(&grid).expect("boundary index").resolution,
            [1, 1, 1]
        );
        grid.set([(1 << 30) + 1, 0, 0], Voxel::scalar(1.0));
        assert!(volume_grid_dense_floats(&grid).is_none());
    }

    #[test]
    fn vector_grid_has_three_channels() {
        let mut grid = SparseGrid::new(VolumeGridType::VectorFloat);
        grid.set([0, 0, 0], Voxel([1.0, 2.0, 3.0]));
        let dense = volume_grid_dense_floats(&grid).expect("dense grid");
        assert_eq!(dense.channels, 3);
        assert_eq!(dense.voxels, vec![1.0, 2.0, 3.0]);
    }

    #[test]
    fn wireframe_modes() {
        let grid = sample_grid();
        let boxes = vec![CoordBBox::new([0, 0, 0], [2, 2, 2])];
        let (verts, edges) = volume_grid_wireframe(
            VolumeWireframeType::Boxes,
            VolumeWireframeDetail::Coarse,
            &grid,
            &boxes,
        );
        assert_eq!(verts.len(), 8);
        assert_eq!(edges.len(), 12);
        assert_eq!(verts[0], [0.0, 0.0, 0.0]);
        assert_eq!(verts[7], [2.0, 2.0, 2.0]);
        let (points, no_edges) = volume_grid_wireframe(
            VolumeWireframeType::Points,
            VolumeWireframeDetail::Fine,
            &grid,
            &boxes,
        );
        assert_eq!(points, vec![[1.0, 1.0, 1.0]]);
        assert!(no_edges.is_empty());
        let (none_verts, none_edges) = volume_grid_wireframe(
            VolumeWireframeType::None,
            VolumeWireframeDetail::Coarse,
            &grid,
            &boxes,
        );
        assert!(none_verts.is_empty() && none_edges.is_empty());
    }

    #[test]
    fn selection_surface_grows_cubes() {
        let grid = sample_grid();
        let boxes = vec![CoordBBox::new([0, 0, 0], [2, 2, 2])];
        let (verts, tris) = volume_grid_selection_surface(&grid, &boxes);
        assert_eq!(verts.len(), 8);
        assert_eq!(tris.len(), 12);
        // Corner 0 moved outward (negative) after growing.
        assert!(verts[0][0] < 0.0 && verts[0][1] < 0.0 && verts[0][2] < 0.0);
    }

    #[test]
    fn density_scale_object_vs_world() {
        let mut scaled = IDENTITY_MAT4;
        scaled[0][0] = 2.0;
        scaled[1][1] = 2.0;
        scaled[2][2] = 2.0;
        assert!((volume_density_scale(VolumeRenderSpace::Object, &scaled) - 0.5).abs() < 1e-6);
        assert_eq!(volume_density_scale(VolumeRenderSpace::World, &scaled), 1.0);
    }
}
