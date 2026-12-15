//! Rust port of upstream `source/blender/blenkernel/intern/volume_grid_fields.cc`.
//! Field contexts/inputs that expose voxel and tile coordinates to geometry
//! -nodes style field evaluation over a volume grid.
//!
//! Self-contained model: a field input is an enum, a context is voxel or
//! tile coordinates plus the index-to-world transform (affine, column-major
//! `[col][row]`), and values come back as a typed vector. The upstream
//! dynamic dispatch through `fn::FieldInput` becomes enum matching here;
//! unknown inputs fall through to the input's own context evaluation, which
//! for the inputs defined in this file means "no values".

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/volume_grid_fields.cc";
pub const ORIGINAL_LINES: u32 = 141;
pub const STATUS: &str = "written";

pub type Coord = [i32; 3];
pub type Mat4 = [[f64; 4]; 4];

pub const MAT4_IDENTITY: Mat4 = [
    [1.0, 0.0, 0.0, 0.0],
    [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0],
    [0.0, 0.0, 0.0, 1.0],
];

/// Axis-aligned voxel box, inclusive on both ends (OpenVDB `CoordBBox`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CoordBBox {
    pub min: Coord,
    pub max: Coord,
}

impl CoordBBox {
    pub fn new(min: Coord, max: Coord) -> Self {
        CoordBBox { min, max }
    }
    /// Cube of side `dim` starting at `origin`.
    pub fn create_cube(origin: Coord, dim: i32) -> Self {
        CoordBBox {
            min: origin,
            max: [origin[0] + dim - 1, origin[1] + dim - 1, origin[2] + dim - 1],
        }
    }
    pub fn dim(&self) -> Coord {
        [
            self.max[0] - self.min[0] + 1,
            self.max[1] - self.min[1] + 1,
            self.max[2] - self.min[2] + 1,
        ]
    }
    /// Centre as a fractional coordinate (upstream uses the box centre).
    pub fn center(&self) -> [f64; 3] {
        [
            (self.min[0] as f64 + self.max[0] as f64) * 0.5,
            (self.min[1] as f64 + self.max[1] as f64) * 0.5,
            (self.min[2] as f64 + self.max[2] as f64) * 0.5,
        ]
    }
    pub fn contains(&self, c: Coord) -> bool {
        (0..3).all(|i| c[i] >= self.min[i] && c[i] <= self.max[i])
    }
    pub fn volume(&self) -> i64 {
        let d = self.dim();
        d[0] as i64 * d[1] as i64 * d[2] as i64
    }
}

/// Which axis a coordinate/extent input reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Axis {
    X = 0,
    Y = 1,
    Z = 2,
}

impl Axis {
    pub fn as_int(&self) -> usize {
        *self as usize
    }
}

/// Transform voxel index space to world space.
#[derive(Debug, Clone, Copy)]
pub struct Transform {
    pub matrix: Mat4,
}

impl Default for Transform {
    fn default() -> Self {
        Transform {
            matrix: MAT4_IDENTITY,
        }
    }
}

impl Transform {
    pub fn from_voxel_size_and_origin(voxel_size: [f64; 3], origin: [f64; 3]) -> Self {
        let mut m = MAT4_IDENTITY;
        m[0][0] = voxel_size[0];
        m[1][1] = voxel_size[1];
        m[2][2] = voxel_size[2];
        m[3] = [origin[0], origin[1], origin[2], 1.0];
        Transform { matrix: m }
    }
    pub fn index_to_world(&self, index: [f64; 3]) -> [f32; 3] {
        let m = &self.matrix;
        let mut out = [0.0f32; 3];
        for row in 0..3 {
            out[row] =
                (m[0][row] * index[0] + m[1][row] * index[1] + m[2][row] * index[2] + m[3][row])
                    as f32;
        }
        out
    }
    pub fn voxel_size(&self) -> [f64; 3] {
        let m = &self.matrix;
        [0, 1, 2].map(|col| {
            (m[col][0] * m[col][0] + m[col][1] * m[col][1] + m[col][2] * m[col][2]).sqrt()
        })
    }
}

/// Values produced for one field input; `Empty` mirrors upstream returning
/// no values (the evaluator then uses the input's default).
#[derive(Debug, Clone, PartialEq)]
pub enum FieldValues {
    Empty,
    Float3(Vec<[f32; 3]>),
    Int(Vec<i32>),
    Bool(Vec<bool>),
}

/// A field input that can be evaluated in a voxel/tile context.
#[derive(Debug, Clone, PartialEq)]
pub enum FieldInput {
    /// Named attribute; only `"position"` is provided by these contexts.
    Attribute(String),
    /// Element index: deliberately unsupported here (returns no values).
    Index,
    VoxelCoordinate(Axis),
    VoxelExtent(Axis),
    IsTile,
}

impl FieldInput {
    pub fn name(&self) -> &str {
        match self {
            FieldInput::Attribute(n) => n,
            FieldInput::Index => "Index",
            FieldInput::VoxelCoordinate(_) => "Voxel Coordinate",
            FieldInput::VoxelExtent(_) => "Voxel Extent",
            FieldInput::IsTile => "Is Tile",
        }
    }
}

/// Context over individual active voxels.
#[derive(Debug, Clone)]
pub struct VoxelFieldContext {
    pub transform: Transform,
    pub voxels: Vec<Coord>,
}

impl VoxelFieldContext {
    pub fn new(transform: Transform, voxels: Vec<Coord>) -> Self {
        VoxelFieldContext { transform, voxels }
    }
    pub fn voxels(&self) -> &[Coord] {
        &self.voxels
    }
    /// `mask` selects which entries to fill; `None` means all. The result
    /// is sized to the mask's array size like upstream `min_array_size`,
    /// here simply the voxel count with unselected entries defaulted.
    pub fn get_values_for_input(&self, input: &FieldInput, mask: Option<&[bool]>) -> FieldValues {
        let selected = |i: usize| mask.map_or(true, |m| m.get(i).copied().unwrap_or(false));
        match input {
            FieldInput::Attribute(name) if name == "position" => {
                let positions = self
                    .voxels
                    .iter()
                    .enumerate()
                    .map(|(i, v)| {
                        if selected(i) {
                            self.transform
                                .index_to_world([v[0] as f64, v[1] as f64, v[2] as f64])
                        } else {
                            [0.0; 3]
                        }
                    })
                    .collect();
                FieldValues::Float3(positions)
            }
            FieldInput::Index => FieldValues::Empty,
            other => other.get_values_for_context(&FieldContext::Voxels(self), mask),
        }
    }
}

/// Context over active tiles (each tile is a whole box of voxels sharing
/// one value).
#[derive(Debug, Clone)]
pub struct TilesFieldContext {
    pub transform: Transform,
    pub tiles: Vec<CoordBBox>,
}

impl TilesFieldContext {
    pub fn new(transform: Transform, tiles: Vec<CoordBBox>) -> Self {
        TilesFieldContext { transform, tiles }
    }
    pub fn tiles(&self) -> &[CoordBBox] {
        &self.tiles
    }
    pub fn get_values_for_input(&self, input: &FieldInput, mask: Option<&[bool]>) -> FieldValues {
        let selected = |i: usize| mask.map_or(true, |m| m.get(i).copied().unwrap_or(false));
        match input {
            FieldInput::Attribute(name) if name == "position" => {
                let positions = self
                    .tiles
                    .iter()
                    .enumerate()
                    .map(|(i, t)| {
                        if selected(i) {
                            self.transform.index_to_world(t.center())
                        } else {
                            [0.0; 3]
                        }
                    })
                    .collect();
                FieldValues::Float3(positions)
            }
            FieldInput::Index => FieldValues::Empty,
            other => other.get_values_for_context(&FieldContext::Tiles(self), mask),
        }
    }
}

/// Either context, for inputs that handle both.
pub enum FieldContext<'a> {
    Voxels(&'a VoxelFieldContext),
    Tiles(&'a TilesFieldContext),
    /// Some other context these inputs do not understand.
    Other,
}

impl FieldInput {
    /// The per-input evaluation upstream calls `get_values_for_context`.
    pub fn get_values_for_context(
        &self,
        context: &FieldContext,
        mask: Option<&[bool]>,
    ) -> FieldValues {
        let selected = |i: usize| mask.map_or(true, |m| m.get(i).copied().unwrap_or(false));
        match (self, context) {
            (FieldInput::VoxelCoordinate(axis), FieldContext::Voxels(ctx)) => {
                FieldValues::Int(
                    ctx.voxels
                        .iter()
                        .enumerate()
                        .map(|(i, v)| if selected(i) { v[axis.as_int()] } else { 0 })
                        .collect(),
                )
            }
            (FieldInput::VoxelCoordinate(axis), FieldContext::Tiles(ctx)) => FieldValues::Int(
                ctx.tiles
                    .iter()
                    .enumerate()
                    .map(|(i, t)| if selected(i) { t.min[axis.as_int()] } else { 0 })
                    .collect(),
            ),
            (FieldInput::VoxelExtent(_), FieldContext::Voxels(ctx)) => {
                FieldValues::Int(vec![1; ctx.voxels.len()])
            }
            (FieldInput::VoxelExtent(axis), FieldContext::Tiles(ctx)) => FieldValues::Int(
                ctx.tiles
                    .iter()
                    .enumerate()
                    .map(|(i, t)| if selected(i) { t.dim()[axis.as_int()] } else { 0 })
                    .collect(),
            ),
            (FieldInput::IsTile, FieldContext::Voxels(ctx)) => {
                FieldValues::Bool(vec![false; ctx.voxels.len()])
            }
            (FieldInput::IsTile, FieldContext::Tiles(ctx)) => {
                FieldValues::Bool(vec![true; ctx.tiles.len()])
            }
            _ => FieldValues::Empty,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn voxel_positions_and_coordinates() {
        let ctx = VoxelFieldContext::new(
            Transform::from_voxel_size_and_origin([0.5, 0.5, 0.5], [1.0, 0.0, 0.0]),
            vec![[0, 0, 0], [2, 4, 6]],
        );
        match ctx.get_values_for_input(&FieldInput::Attribute("position".into()), None) {
            FieldValues::Float3(p) => {
                assert_eq!(p[0], [1.0, 0.0, 0.0]);
                assert_eq!(p[1], [2.0, 2.0, 3.0]);
            }
            other => panic!("unexpected {other:?}"),
        }
        assert_eq!(
            ctx.get_values_for_input(&FieldInput::VoxelCoordinate(Axis::Z), None),
            FieldValues::Int(vec![0, 6])
        );
        assert_eq!(
            ctx.get_values_for_input(&FieldInput::VoxelExtent(Axis::X), None),
            FieldValues::Int(vec![1, 1])
        );
        assert_eq!(
            ctx.get_values_for_input(&FieldInput::IsTile, None),
            FieldValues::Bool(vec![false, false])
        );
        assert_eq!(
            ctx.get_values_for_input(&FieldInput::Index, None),
            FieldValues::Empty
        );
        assert_eq!(
            ctx.get_values_for_input(&FieldInput::Attribute("density".into()), None),
            FieldValues::Empty
        );
    }

    #[test]
    fn tile_positions_use_centre() {
        let ctx = TilesFieldContext::new(
            Transform::default(),
            vec![CoordBBox::create_cube([0, 0, 0], 8), CoordBBox::new([8, 0, 0], [15, 3, 3])],
        );
        match ctx.get_values_for_input(&FieldInput::Attribute("position".into()), None) {
            FieldValues::Float3(p) => assert_eq!(p[0], [3.5, 3.5, 3.5]),
            other => panic!("unexpected {other:?}"),
        }
        assert_eq!(
            ctx.get_values_for_input(&FieldInput::VoxelCoordinate(Axis::X), None),
            FieldValues::Int(vec![0, 8])
        );
        assert_eq!(
            ctx.get_values_for_input(&FieldInput::VoxelExtent(Axis::Y), None),
            FieldValues::Int(vec![8, 4])
        );
        assert_eq!(
            ctx.get_values_for_input(&FieldInput::IsTile, None),
            FieldValues::Bool(vec![true, true])
        );
    }
}
