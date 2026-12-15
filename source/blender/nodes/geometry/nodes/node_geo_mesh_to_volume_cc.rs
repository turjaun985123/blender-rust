//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_mesh_to_volume.cc` (upstream 7d892b4e).
//! Mesh to Volume: fog volume (density grid) from mesh interior.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_mesh_to_volume.cc";
pub const ORIGINAL_LINES: u32 = 167;
pub const STATUS: &str = "written-partial: OpenVDB volume replaced by voxel centre inside-test on stand-in grid";

pub const UI_NAMES: &[&str] = &["Mesh to Volume"];
pub const UI_DESCRIPTION: &str = "Create a fog volume with the shape of the input mesh's surface";
pub const IDNAMES: &[&str] = &["GeometryNodeMeshToVolume", "GeometryNodeMeshToVolume"];
pub const ENUM_NAME_LEGACY: &[&str] = &["MESH_TO_VOLUME"];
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
    PropertyDef { name: "resolution_mode", kind: "enum", default_value: "VOXEL_AMOUNT", items: "VOXEL_AMOUNT,VOXEL_SIZE" },
];

pub const INPUTS: &[SocketDef] = &[
    SocketDef { name: "Mesh", identifier: "Mesh", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "Mesh to convert the inner volume to a fog volume geometry" },
    SocketDef { name: "Density", identifier: "Density", socket_type: "Float", structure_type: "Single", default_value: "1.0f", min: "0.01f", max: "FLT_MAX", flags: "", description: "" },
    SocketDef { name: "Resolution Mode", identifier: "Resolution Mode", socket_type: "Menu", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "How the voxel size is specified" },
    SocketDef { name: "Voxel Size", identifier: "Voxel Size", socket_type: "Float", structure_type: "Single", default_value: "0.3f", min: "0.01f", max: "FLT_MAX", flags: "", description: "" },
    SocketDef { name: "Voxel Amount", identifier: "Voxel Amount", socket_type: "Float", structure_type: "Single", default_value: "64.0f", min: "0.0f", max: "FLT_MAX", flags: "", description: "" },
    SocketDef { name: "Interior Band Width", identifier: "Interior Band Width", socket_type: "Float", structure_type: "Single", default_value: "0.2f", min: "0.0001f", max: "FLT_MAX", flags: "", description: "Width of the gradient inside of the mesh" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Volume", identifier: "Volume", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "" },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum ResolutionMode { VoxelAmount, VoxelSize }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Volume { pub dims: [usize;3], pub origin: [f32;3], pub voxel_size: f32,
                    pub density: Vec<f32>, pub grid_name: &'static str }
/// Voxel size from amount: longest AABB side / amount (upstream uses the
/// bounding-box diagonal scale); explicit size used as-is.
pub fn voxel_size_for(mode: ResolutionMode, amount: i32, size: f32, extent: [f32;3]) -> f32 {
    match mode {
        ResolutionMode::VoxelSize => size,
        ResolutionMode::VoxelAmount => {
            let diag=(extent[0]*extent[0]+extent[1]*extent[1]+extent[2]*extent[2]).sqrt();
            if amount > 0 { diag / amount as f32 } else { 0.0 } }
    }
}
fn inside(p:[f32;3], tris:&[[[f32;3];3]])->bool{
    let mut n=0;
    for t in tris { let (a,b,c)=(t[0],t[1],t[2]);
        let den=(b[1]-c[1])*(a[2]-c[2])+(c[2]-b[2])*(a[1]-c[1]);
        if den.abs()<1e-12 { continue; }
        let u=((b[1]-c[1])*(p[2]-c[2])+(c[2]-b[2])*(p[1]-c[1]))/den;
        let v=((c[1]-a[1])*(p[2]-c[2])+(a[2]-c[2])*(p[1]-c[1]))/den;
        if u>=0.0 && v>=0.0 && u+v<=1.0 && u*a[0]+v*b[0]+(1.0-u-v)*c[0] > p[0] { n+=1; } }
    n%2==1
}
/// Interior voxels get `density` with an interior-band ramp; the grid is
/// named "density" upstream.
pub fn execute(tris: &[[[f32;3];3]], density: f32, mode: ResolutionMode,
               voxel_amount: i32, voxel_size: f32, interior_band: f32) -> Volume {
    if tris.is_empty() { return Volume { grid_name: "density", ..Default::default() }; }
    let (mut lo, mut hi)=([f32::MAX;3],[f32::MIN;3]);
    for t in tris { for p in t { for k in 0..3 { lo[k]=lo[k].min(p[k]); hi[k]=hi[k].max(p[k]); } } }
    let extent=[hi[0]-lo[0],hi[1]-lo[1],hi[2]-lo[2]];
    let vs=voxel_size_for(mode, voxel_amount, voxel_size, extent);
    if vs <= 0.0 { return Volume { grid_name: "density", ..Default::default() }; }
    let dims=[0,1,2].map(|k| ((extent[k]/vs).ceil() as usize).max(1));
    let mut values=vec![0.0; dims[0]*dims[1]*dims[2]];
    for z in 0..dims[2] { for y in 0..dims[1] { for x in 0..dims[0] {
        let c=[lo[0]+(x as f32+0.5)*vs, lo[1]+(y as f32+0.5)*vs, lo[2]+(z as f32+0.5)*vs];
        if inside(c,tris) {
            let depth=(0..3).map(|k| (c[k]-lo[k]).min(hi[k]-c[k])).fold(f32::MAX,f32::min);
            let ramp=if interior_band>0.0 { (depth/interior_band).clamp(0.0,1.0) } else { 1.0 };
            values[(z*dims[1]+y)*dims[0]+x]=density*ramp;
        }
    } } }
    Volume { dims, origin: lo, voxel_size: vs, density: values, grid_name: "density" }
}

#[cfg(test)]
mod tests {
    use super::*;
#[test] fn voxel_size_modes() {
        assert_eq!(voxel_size_for(ResolutionMode::VoxelSize, 64, 0.1, [1.0;3]), 0.1);
        let v=voxel_size_for(ResolutionMode::VoxelAmount, 10, 0.1, [3.0,4.0,0.0]);
        assert!((v-0.5).abs()<1e-6); }
    #[test] fn empty_mesh() { assert!(execute(&[],1.0,ResolutionMode::VoxelSize,64,0.1,0.0).density.is_empty()); }
    #[test] fn tables() {
        assert_eq!(INPUTS.len(), 6);
        assert_eq!(OUTPUTS.len(), 1);
        assert!(!UI_NAMES.is_empty());
    }
}
