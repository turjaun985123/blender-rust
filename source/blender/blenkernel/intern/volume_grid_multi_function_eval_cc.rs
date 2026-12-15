//! Rust port of upstream `source/blender/blenkernel/intern/volume_grid_multi_function_eval.cc`.
//! Evaluate a multi-function (node math) over volume grids: inputs may be
//! single values, grids, or fields; output topology is the union of input
//! grid topologies; leaves, gathered voxels, tiles and the background are
//! processed in batches; unused outputs are skipped.
//!
//! Self-contained kernel: grids are sparse hash trees, the multi-function
//! is a closure over batched input columns, fields are closures over voxel
//! coordinates. Batch shapes mirror upstream (dense leaves, sparse voxel
//! gathers, one tile batch, one background call).

use std::collections::{HashMap, HashSet};

pub const ORIGINAL_PATH: &str =
    "source/blender/blenkernel/intern/volume_grid_multi_function_eval.cc";
pub const ORIGINAL_LINES: u32 = 554;
pub const STATUS: &str = "written-partial: OpenVDB tree is a sparse hash-tree kernel; mf::MultiFunction/fn::Field are closures over batched columns";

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

pub type Coord = [i32; 3];
pub type Mat4 = [[f32; 4]; 4];
pub const MAT4_IDENTITY: Mat4 = [
    [1.0, 0.0, 0.0, 0.0],
    [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0],
    [0.0, 0.0, 0.0, 1.0],
];

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum GridValue {
    Bool(bool),
    Float(f32),
    Double(f64),
    Int(i32),
    Int64(i64),
    Vec3f([f32; 3]),
    Vec3d([f64; 3]),
    Vec3i([i32; 3]),
}

impl GridValue {
    pub fn background_for(grid_type: VolumeGridType) -> GridValue {
        match grid_type {
            VolumeGridType::Boolean | VolumeGridType::Mask => GridValue::Bool(false),
            VolumeGridType::Double => GridValue::Double(0.0),
            VolumeGridType::Int => GridValue::Int(0),
            VolumeGridType::Int64 => GridValue::Int64(0),
            VolumeGridType::VectorFloat => GridValue::Vec3f([0.0; 3]),
            VolumeGridType::VectorDouble => GridValue::Vec3d([0.0; 3]),
            VolumeGridType::VectorInt => GridValue::Vec3i([0; 3]),
            _ => GridValue::Float(0.0),
        }
    }
    pub fn grid_type(&self) -> VolumeGridType {
        match self {
            GridValue::Bool(_) => VolumeGridType::Boolean,
            GridValue::Float(_) => VolumeGridType::Float,
            GridValue::Double(_) => VolumeGridType::Double,
            GridValue::Int(_) => VolumeGridType::Int,
            GridValue::Int64(_) => VolumeGridType::Int64,
            GridValue::Vec3f(_) => VolumeGridType::VectorFloat,
            GridValue::Vec3d(_) => VolumeGridType::VectorDouble,
            GridValue::Vec3i(_) => VolumeGridType::VectorInt,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CoordBBox {
    pub min: Coord,
    pub max: Coord,
}

impl CoordBBox {
    pub fn create_cube(origin: Coord, dim: i32) -> Self {
        CoordBBox {
            min: origin,
            max: [origin[0] + dim - 1, origin[1] + dim - 1, origin[2] + dim - 1],
        }
    }
    pub fn contains(&self, c: Coord) -> bool {
        (0..3).all(|i| c[i] >= self.min[i] && c[i] <= self.max[i])
    }
    pub fn volume(&self) -> i64 {
        (0..3).map(|i| (self.max[i] - self.min[i] + 1) as i64).product()
    }
}

/// Sparse grid tree.
#[derive(Debug, Clone)]
pub struct Grid {
    pub name: String,
    pub grid_type: VolumeGridType,
    pub transform: Mat4,
    pub background: GridValue,
    pub voxels: HashMap<Coord, GridValue>,
    pub tiles: HashMap<CoordBBox, GridValue>,
}

impl Grid {
    pub fn new(name: impl Into<String>, grid_type: VolumeGridType) -> Self {
        Grid {
            name: name.into(),
            grid_type,
            transform: MAT4_IDENTITY,
            background: GridValue::background_for(grid_type),
            voxels: HashMap::new(),
            tiles: HashMap::new(),
        }
    }
    pub fn get_value(&self, coord: Coord) -> GridValue {
        if let Some(v) = self.voxels.get(&coord) {
            return *v;
        }
        for (bbox, v) in &self.tiles {
            if bbox.contains(coord) {
                return *v;
            }
        }
        self.background
    }
    pub fn is_active(&self, coord: Coord) -> bool {
        self.voxels.contains_key(&coord) || self.tiles.keys().any(|b| b.contains(coord))
    }
}

/// A field evaluated per voxel/tile batch: given coordinates (tile minima
/// for tiles, one infinite-tile coordinate for background) and whether the
/// batch is tiles, produce one value per coordinate.
pub type FieldFn<'a> = &'a mut dyn FnMut(&[Coord], bool, &Mat4) -> Vec<GridValue>;

/// One input to the multi-function.
pub enum InputVariant<'a> {
    Single(GridValue),
    Grid(&'a Grid),
    Field(FieldFn<'a>),
}

/// The multi-function: batched input columns -> output columns. Columns
/// for unused outputs may be empty.
pub type MultiFunction = dyn FnMut(&[Vec<GridValue>], usize) -> Vec<Vec<GridValue>>;

pub enum EvalResult {
    Success { output_grids: Vec<Option<Grid>> },
    Failure { error_message: String },
}

const LEAF_DIM: i32 = 8;
const LEAF_DENSE_THRESHOLD: usize = 64;
const VOXEL_BATCH_MIN: usize = 512;

fn leaf_origin(coord: Coord) -> Coord {
    [
        coord[0] & !(LEAF_DIM - 1),
        coord[1] & !(LEAF_DIM - 1),
        coord[2] & !(LEAF_DIM - 1),
    ]
}

/// Topology union of the input grids: active voxels and tiles.
struct Topology {
    voxels: HashSet<Coord>,
    tiles: HashSet<CoordBBox>,
}

fn topology_union(grids: &[&Grid]) -> Topology {
    let mut topology = Topology {
        voxels: HashSet::new(),
        tiles: HashSet::new(),
    };
    for grid in grids {
        topology.voxels.extend(grid.voxels.keys().copied());
        topology.tiles.extend(grid.tiles.keys().copied());
    }
    topology
}

/// Gather one input column for a voxel batch. Grid values at voxels the
/// grid does not have active fall back to its background (upstream fills
/// missing leaf values the same way).
fn gather_voxel_inputs(
    inputs: &mut [InputVariant],
    coords: &[Coord],
    transform: &Mat4,
) -> Vec<Vec<GridValue>> {
    inputs
        .iter_mut()
        .map(|input| match input {
            InputVariant::Single(value) => vec![*value; coords.len()],
            InputVariant::Grid(grid) => coords.iter().map(|c| grid.get_value(*c)).collect(),
            InputVariant::Field(field) => field(coords, false, transform),
        })
        .collect()
}

fn gather_tile_inputs(
    inputs: &mut [InputVariant],
    tiles: &[CoordBBox],
    transform: &Mat4,
) -> Vec<Vec<GridValue>> {
    let mins: Vec<Coord> = tiles.iter().map(|b| b.min).collect();
    inputs
        .iter_mut()
        .map(|input| match input {
            InputVariant::Single(value) => vec![*value; tiles.len()],
            InputVariant::Grid(grid) => mins.iter().map(|c| grid.get_value(*c)).collect(),
            InputVariant::Field(field) => field(&mins, true, transform),
        })
        .collect()
}

fn write_voxel_outputs(
    output_grids: &mut [Option<Grid>],
    output_columns: &[Vec<GridValue>],
    coords: &[Coord],
) {
    for (grid, column) in output_grids.iter_mut().zip(output_columns.iter()) {
        if let Some(grid) = grid {
            for (coord, value) in coords.iter().zip(column.iter()) {
                grid.voxels.insert(*coord, *value);
            }
        }
    }
}

fn write_tile_outputs(
    output_grids: &mut [Option<Grid>],
    output_columns: &[Vec<GridValue>],
    tiles: &[CoordBBox],
) {
    for (grid, column) in output_grids.iter_mut().zip(output_columns.iter()) {
        if let Some(grid) = grid {
            for (bbox, value) in tiles.iter().zip(column.iter()) {
                grid.tiles.insert(*bbox, *value);
            }
        }
    }
}

/// Process one dense leaf batch.
fn process_leaf_node(
    function: &mut MultiFunction,
    inputs: &mut [InputVariant],
    output_grids: &mut [Option<Grid>],
    transform: &Mat4,
    coords: &[Coord],
) {
    let columns = gather_voxel_inputs(inputs, coords, transform);
    let outputs = function(&columns, coords.len());
    write_voxel_outputs(output_grids, &outputs, coords);
}

/// Process a gathered batch of sparse voxels.
fn process_voxels(
    function: &mut MultiFunction,
    inputs: &mut [InputVariant],
    output_grids: &mut [Option<Grid>],
    transform: &Mat4,
    coords: &[Coord],
) {
    process_leaf_node(function, inputs, output_grids, transform, coords);
}

/// Process all active tiles in one batch.
fn process_tiles(
    function: &mut MultiFunction,
    inputs: &mut [InputVariant],
    output_grids: &mut [Option<Grid>],
    transform: &Mat4,
    tiles: &[CoordBBox],
) {
    let columns = gather_tile_inputs(inputs, tiles, transform);
    let outputs = function(&columns, tiles.len());
    write_tile_outputs(output_grids, &outputs, tiles);
}

/// Process the background value (single element, infinite tile context).
fn process_background(
    function: &mut MultiFunction,
    inputs: &mut [InputVariant],
    output_grids: &mut [Option<Grid>],
    transform: &Mat4,
) {
    let columns: Vec<Vec<GridValue>> = inputs
        .iter_mut()
        .map(|input| match input {
            InputVariant::Single(value) => vec![*value],
            InputVariant::Grid(grid) => vec![grid.background],
            InputVariant::Field(field) => field(&[[0, 0, 0]], true, transform),
        })
        .collect();
    let outputs = function(&columns, 1);
    for (grid, column) in output_grids.iter_mut().zip(outputs.iter()) {
        if let (Some(grid), Some(value)) = (grid, column.first()) {
            grid.background = *value;
        }
    }
}

/// Evaluate `function` over the input grids' topology. `output_types`
/// gives each output's grid type (`Unknown` = unsupported, as upstream's
/// cpp-type mapping failure); `output_usages` marks required outputs.
pub fn evaluate_multi_function_on_grid(
    function: &mut MultiFunction,
    inputs: &mut [InputVariant],
    output_types: &[VolumeGridType],
    output_usages: &[bool],
) -> EvalResult {
    assert_eq!(output_types.len(), output_usages.len());

    // All input grids must share a transform; at least one must exist.
    let mut transform: Option<Mat4> = None;
    let mut input_grids: Vec<&Grid> = Vec::new();
    for input in inputs.iter() {
        if let InputVariant::Grid(grid) = input {
            match transform {
                None => transform = Some(grid.transform),
                Some(existing) => {
                    if existing != grid.transform {
                        return EvalResult::Failure {
                            error_message: "Input grids have incompatible transforms"
                                .to_string(),
                        };
                    }
                }
            }
            input_grids.push(grid);
        }
    }
    let transform = match transform {
        Some(transform) => transform,
        None => {
            return EvalResult::Failure {
                error_message: "No input grid found that can determine the topology"
                    .to_string(),
            }
        }
    };

    let topology = topology_union(&input_grids);

    // Create output grids with the union topology.
    let mut output_grids: Vec<Option<Grid>> = Vec::new();
    for (i, grid_type) in output_types.iter().enumerate() {
        if !output_usages[i] {
            output_grids.push(None);
            continue;
        }
        if *grid_type == VolumeGridType::Unknown || *grid_type == VolumeGridType::Points {
            return EvalResult::Failure {
                error_message: "Grid type not supported".to_string(),
            };
        }
        let mut grid = Grid::new("", *grid_type);
        grid.transform = transform;
        let background = grid.background;
        for coord in &topology.voxels {
            grid.voxels.insert(*coord, background);
        }
        for bbox in &topology.tiles {
            grid.tiles.insert(*bbox, background);
        }
        output_grids.push(Some(grid));
    }

    // Topology traversal: dense leaves, gathered sparse voxels, tiles.
    let mut leaves: HashMap<Coord, Vec<Coord>> = HashMap::new();
    for coord in &topology.voxels {
        leaves.entry(leaf_origin(*coord)).or_default().push(*coord);
    }
    let mut origins: Vec<Coord> = leaves.keys().copied().collect();
    origins.sort();
    let mut gathered: Vec<Coord> = Vec::new();
    for origin in origins {
        let mut coords = leaves.remove(&origin).unwrap();
        coords.sort();
        if coords.len() > LEAF_DENSE_THRESHOLD {
            process_leaf_node(function, inputs, &mut output_grids, &transform, &coords);
        } else {
            gathered.extend(coords);
            if gathered.len() >= VOXEL_BATCH_MIN {
                process_voxels(function, inputs, &mut output_grids, &transform, &gathered);
                gathered.clear();
            }
        }
    }
    if !gathered.is_empty() {
        process_voxels(function, inputs, &mut output_grids, &transform, &gathered);
    }
    if !topology.tiles.is_empty() {
        let mut tiles: Vec<CoordBBox> = topology.tiles.iter().copied().collect();
        tiles.sort_by_key(|b| b.min);
        process_tiles(function, inputs, &mut output_grids, &transform, &tiles);
    }
    process_background(function, inputs, &mut output_grids, &transform);

    EvalResult::Success { output_grids }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn density_grid() -> Grid {
        let mut grid = Grid::new("density", VolumeGridType::Float);
        grid.background = GridValue::Float(0.5);
        grid.voxels.insert([0, 0, 0], GridValue::Float(1.0));
        grid.voxels.insert([1, 0, 0], GridValue::Float(2.0));
        grid.tiles
            .insert(CoordBBox::create_cube([8, 0, 0], 8), GridValue::Float(3.0));
        grid
    }

    #[test]
    fn grid_times_single_value() {
        let density = density_grid();
        let mut function = |columns: &[Vec<GridValue>], _n: usize| {
            let out: Vec<GridValue> = columns[0]
                .iter()
                .zip(columns[1].iter())
                .map(|(a, b)| match (a, b) {
                    (GridValue::Float(a), GridValue::Float(b)) => GridValue::Float(a * b),
                    _ => GridValue::Float(0.0),
                })
                .collect();
            vec![out]
        };
        let mut inputs = vec![
            InputVariant::Grid(&density),
            InputVariant::Single(GridValue::Float(10.0)),
        ];
        let result = evaluate_multi_function_on_grid(
            &mut function,
            &mut inputs,
            &[VolumeGridType::Float],
            &[true],
        );
        match result {
            EvalResult::Success { output_grids } => {
                let grid = output_grids[0].as_ref().unwrap();
                assert_eq!(grid.get_value([0, 0, 0]), GridValue::Float(10.0));
                assert_eq!(grid.get_value([1, 0, 0]), GridValue::Float(20.0));
                assert_eq!(grid.get_value([8, 0, 0]), GridValue::Float(30.0));
                // Background processed too: 0.5 * 10.
                assert_eq!(grid.background, GridValue::Float(5.0));
            }
            EvalResult::Failure { error_message } => panic!("{error_message}"),
        }
    }

    #[test]
    fn field_input_and_unused_output() {
        let density = density_grid();
        let mut field = |coords: &[Coord], _is_tile: bool, _t: &Mat4| {
            coords
                .iter()
                .map(|c| GridValue::Float(c[0] as f32))
                .collect::<Vec<_>>()
        };
        let mut function = |columns: &[Vec<GridValue>], _n: usize| {
            vec![columns[0].clone(), columns[1].clone()]
        };
        let mut inputs = vec![
            InputVariant::Grid(&density),
            InputVariant::Field(&mut field),
        ];
        let result = evaluate_multi_function_on_grid(
            &mut function,
            &mut inputs,
            &[VolumeGridType::Float, VolumeGridType::Float],
            &[false, true],
        );
        match result {
            EvalResult::Success { output_grids } => {
                assert!(output_grids[0].is_none());
                let grid = output_grids[1].as_ref().unwrap();
                assert_eq!(grid.get_value([1, 0, 0]), GridValue::Float(1.0));
            }
            EvalResult::Failure { error_message } => panic!("{error_message}"),
        }
    }

    #[test]
    fn failures() {
        let mut function = |columns: &[Vec<GridValue>], _n: usize| vec![columns[0].clone()];
        let mut inputs = vec![InputVariant::Single(GridValue::Float(1.0))];
        match evaluate_multi_function_on_grid(
            &mut function,
            &mut inputs,
            &[VolumeGridType::Float],
            &[true],
        ) {
            EvalResult::Failure { error_message } => {
                assert!(error_message.contains("No input grid"))
            }
            _ => panic!("expected failure"),
        }

        let a = density_grid();
        let mut b = density_grid();
        b.transform[3][0] = 5.0;
        let mut inputs = vec![InputVariant::Grid(&a), InputVariant::Grid(&b)];
        match evaluate_multi_function_on_grid(
            &mut function,
            &mut inputs,
            &[VolumeGridType::Float],
            &[true],
        ) {
            EvalResult::Failure { error_message } => {
                assert!(error_message.contains("incompatible transforms"))
            }
            _ => panic!("expected failure"),
        }
    }

    #[test]
    fn topology_union_of_two_grids() {
        let a = density_grid();
        let mut b = Grid::new("temperature", VolumeGridType::Float);
        b.voxels.insert([50, 0, 0], GridValue::Float(7.0));
        let mut function = |columns: &[Vec<GridValue>], _n: usize| {
            let out: Vec<GridValue> = columns[0]
                .iter()
                .zip(columns[1].iter())
                .map(|(x, y)| match (x, y) {
                    (GridValue::Float(x), GridValue::Float(y)) => GridValue::Float(x + y),
                    _ => GridValue::Float(0.0),
                })
                .collect();
            vec![out]
        };
        let mut inputs = vec![InputVariant::Grid(&a), InputVariant::Grid(&b)];
        match evaluate_multi_function_on_grid(
            &mut function,
            &mut inputs,
            &[VolumeGridType::Float],
            &[true],
        ) {
            EvalResult::Success { output_grids } => {
                let grid = output_grids[0].as_ref().unwrap();
                // b's voxel: a contributes background 0.5, b contributes 7.
                assert_eq!(grid.get_value([50, 0, 0]), GridValue::Float(7.5));
                // a's voxel: b contributes background 0.
                assert_eq!(grid.get_value([0, 0, 0]), GridValue::Float(1.0));
            }
            EvalResult::Failure { error_message } => panic!("{error_message}"),
        }
    }
}
