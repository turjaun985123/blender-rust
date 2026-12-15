//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_rasterize_points.cc` (upstream 7d892b4e).
//! Rasterize Points: weighted-sum volume grids splatted from points.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_rasterize_points.cc";
pub const ORIGINAL_LINES: u32 = 393;
pub const STATUS: &str = "written-partial: OpenVDB grid creation replaced by dense stand-in grids; dynamic item sockets as item list";

pub const UI_NAMES: &[&str] = &["Rasterize Points"];
pub const UI_DESCRIPTION: &str = "Create volume grids from points with a weighted sum";
pub const IDNAMES: &[&str] = &["GeometryNodeRasterizePoints", "GeometryNodeRasterizePoints"];
pub const NODE_CLASSES: &[&str] = &["NODE_CLASS_GEOMETRY"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SocketDef {
    pub name: &'static str,
    pub identifier: &'static str,
    pub socket_type: &'static str,
    pub structure_type: &'static str,
    pub default_value: &'static str,
    pub min: &'static str,
    pub max: &'static str,
    pub flags: &'static str,
    pub description: &'static str,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PropertyDef {
    pub name: &'static str,
    pub kind: &'static str,
    pub default_value: &'static str,
    pub items: &'static str,
}

pub const PROPERTIES: &[PropertyDef] = &[
    PropertyDef { name: "rasterize_items", kind: "dynamic_items", default_value: "", items: "name,type" },
];

pub const INPUTS: &[SocketDef] = &[
    SocketDef { name: "Points", identifier: "Points", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "" },
    SocketDef { name: "Grid Transform Mode", identifier: "Grid Transform Mode", socket_type: "Menu", structure_type: "Single", default_value: "GridTransformMode::VoxelSize", min: "", max: "", flags: "", description: "Method of defining the grid transform" },
    SocketDef { name: "Voxel Size", identifier: "Voxel Size", socket_type: "Float", structure_type: "Single", default_value: "0.3f", min: "0.01f", max: "", flags: "", description: "" },
    SocketDef { name: "Matrix", identifier: "Matrix", socket_type: "Matrix", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "" },
    SocketDef { name: "Kernel Type", identifier: "Kernel Type", socket_type: "Menu", structure_type: "Single", default_value: "geometry::KernelType::Linear", min: "", max: "", flags: "", description: "Kernel function for computing weights at each voxel" },
    SocketDef { name: "Position", identifier: "Position", socket_type: "Vector", structure_type: "Field", default_value: "", min: "", max: "", flags: "", description: "" },
    SocketDef { name: "<item>", identifier: "<item>", socket_type: "Dynamic:item", structure_type: "Dynamic", default_value: "", min: "", max: "", flags: "dynamic_item", description: "One socket per stored item" },
    SocketDef { name: "", identifier: "__extend__", socket_type: "Extend", structure_type: "Field", default_value: "", min: "", max: "", flags: "", description: "" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "<item>", identifier: "<item>", socket_type: "Dynamic:grid_item", structure_type: "Dynamic", default_value: "", min: "", max: "", flags: "dynamic_item", description: "One socket per stored item" },
    SocketDef { name: "", identifier: "__extend__", socket_type: "Extend", structure_type: "Field", default_value: "", min: "", max: "", flags: "align_with_previous", description: "" },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum TransformMode { VoxelSize, Matrix }
#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum Kernel { Constant, Linear, Quadratic, Cubic }
impl Kernel {
    /// Support radius in voxels.
    pub fn radius(self) -> f32 { match self {
        Kernel::Constant => 0.5, Kernel::Linear => 1.0,
        Kernel::Quadratic => 1.5, Kernel::Cubic => 2.0 } }
    /// B-spline kernel weight at distance t (in voxels).
    pub fn weight(self, t: f32) -> f32 {
        let t = t.abs();
        match self {
            Kernel::Constant => if t < 0.5 { 1.0 } else { 0.0 },
            Kernel::Linear => (1.0 - t).max(0.0),
            Kernel::Quadratic => if t < 0.5 { 0.75 - t*t }
                else if t < 1.5 { 0.5*(1.5-t)*(1.5-t) } else { 0.0 },
            Kernel::Cubic => if t < 1.0 { 2.0/3.0 - t*t + 0.5*t*t*t }
                else if t < 2.0 { let u = 2.0 - t; u*u*u/6.0 } else { 0.0 },
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct RasterItem { pub name: String, pub values: Vec<f32> }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Grid { pub name: String, pub dims: [usize;3], pub origin: [f32;3],
                  pub voxel_size: f32, pub values: Vec<f32> }
/// Each item becomes one grid: voxel value = sum over points of
/// item_value * product of per-axis kernel weights. Grid transform is a
/// uniform voxel size (Matrix mode stand-in: caller passes the matrix
/// scale as voxel_size and its translation as origin offset).
pub fn execute(positions: &[[f32;3]], items: &[RasterItem], voxel_size: f32,
               kernel: Kernel) -> Vec<Grid> {
    if positions.is_empty() || voxel_size <= 0.0 { return Vec::new(); }
    let (mut lo, mut hi) = ([f32::MAX;3], [f32::MIN;3]);
    for p in positions { for k in 0..3 { lo[k]=lo[k].min(p[k]); hi[k]=hi[k].max(p[k]); } }
    let pad = kernel.radius() * voxel_size;
    for k in 0..3 { lo[k] -= pad; hi[k] += pad; }
    let dims = [0,1,2].map(|k| (((hi[k]-lo[k])/voxel_size).ceil() as usize).max(1));
    items.iter().map(|item| {
        let mut values = vec![0.0; dims[0]*dims[1]*dims[2]];
        for z in 0..dims[2] { for y in 0..dims[1] { for x in 0..dims[0] {
            let c = [lo[0]+(x as f32+0.5)*voxel_size, lo[1]+(y as f32+0.5)*voxel_size,
                     lo[2]+(z as f32+0.5)*voxel_size];
            let mut sum = 0.0;
            for (i, p) in positions.iter().enumerate() {
                let w = (0..3).map(|k| kernel.weight((c[k]-p[k])/voxel_size)).product::<f32>();
                sum += w * item.values.get(i).copied().unwrap_or(0.0);
            }
            values[(z*dims[1]+y)*dims[0]+x] = sum;
        } } }
        Grid { name: item.name.clone(), dims, origin: lo, voxel_size, values }
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
#[test] fn kernel_weights() { assert_eq!(Kernel::Constant.weight(0.4),1.0);
        assert_eq!(Kernel::Linear.weight(0.5),0.5);
        assert!((Kernel::Cubic.weight(0.0)-2.0/3.0).abs()<1e-6);
        assert_eq!(Kernel::Quadratic.weight(2.0),0.0); }
    #[test] fn splat_one_point() { let g=execute(&[[0.0;3]],
        &[RasterItem{name:"density".into(),values:vec![3.0]}],1.0,Kernel::Constant);
        assert_eq!(g.len(),1); assert!(g[0].values.iter().any(|&v| v==3.0)); }
    #[test] fn tables() {
        assert_eq!(INPUTS.len(), 8);
        assert_eq!(OUTPUTS.len(), 2);
        assert!(!UI_NAMES.is_empty());
    }
}
