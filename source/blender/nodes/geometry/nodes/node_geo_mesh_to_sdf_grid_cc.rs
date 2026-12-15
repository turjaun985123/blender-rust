//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_mesh_to_sdf_grid.cc` (upstream 7d892b4e).
//! Mesh to SDF Grid: signed-distance grid from mesh surface.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_mesh_to_sdf_grid.cc";
pub const ORIGINAL_LINES: u32 = 73;
pub const STATUS: &str = "written-partial: OpenVDB SDF meshing replaced by exact point-triangle distance on stand-in grid";

pub const UI_NAMES: &[&str] = &["Mesh to SDF Grid"];
pub const UI_DESCRIPTION: &str = "Create a signed distance volume grid from a mesh";
pub const IDNAMES: &[&str] = &["GeometryNodeMeshToSDFGrid", "GeometryNodeMeshToSDFGrid"];
pub const ENUM_NAME_LEGACY: &[&str] = &["MESH_TO_SDF_GRID"];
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
];

pub const INPUTS: &[SocketDef] = &[
    SocketDef { name: "Mesh", identifier: "Mesh", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "Mesh whose inner volume is converted to a signed distance field grid" },
    SocketDef { name: "Voxel Size", identifier: "Voxel Size", socket_type: "Float", structure_type: "Single", default_value: "0.3f", min: "0.01f", max: "FLT_MAX", flags: "", description: "" },
    SocketDef { name: "Band Width", identifier: "Band Width", socket_type: "Int", structure_type: "Single", default_value: "3", min: "1", max: "100", flags: "", description: "Width of the active voxel surface, in voxels" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "SDF Grid", identifier: "SDF Grid", socket_type: "Float", structure_type: "Grid", default_value: "", min: "", max: "", flags: "", description: "" },
];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SdfGrid { pub dims: [usize;3], pub origin: [f32;3], pub voxel_size: f32, pub values: Vec<f32> }
fn sub(a:[f32;3],b:[f32;3])->[f32;3]{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
fn dot(a:[f32;3],b:[f32;3])->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
fn closest_on_segment(p:[f32;3],a:[f32;3],b:[f32;3])->[f32;3]{
    let ab=sub(b,a); let t=(dot(sub(p,a),ab)/dot(ab,ab).max(1e-12)).clamp(0.0,1.0);
    [a[0]+ab[0]*t,a[1]+ab[1]*t,a[2]+ab[2]*t] }
/// Distance from point to triangle (face projection if inside, else edges).
pub fn point_triangle_distance(p: [f32;3], t: [[f32;3];3]) -> f32 {
    let (a,b,c)=(t[0],t[1],t[2]);
    let (ab,ac,ap)=(sub(b,a),sub(c,a),sub(p,a));
    let (d1,d2,d3,d4)=(dot(ab,ap),dot(ac,ap),dot(ab,ab),dot(ab,ac));
    let d5=dot(ac,ac); let den=d3*d5-d4*d4;
    let mut best=f32::MAX;
    if den.abs()>1e-12 {
        let v=(d5*d1-d4*d2)/den; let w=(d3*d2-d4*d1)/den;
        if v>=0.0 && w>=0.0 && v+w<=1.0 {
            let q=[a[0]+ab[0]*v+ac[0]*w,a[1]+ab[1]*v+ac[1]*w,a[2]+ab[2]*v+ac[2]*w];
            best=dot(sub(p,q),sub(p,q)).sqrt();
        }
    }
    for (x,y) in [(a,b),(b,c),(c,a)] {
        let q=closest_on_segment(p,x,y);
        best=best.min(dot(sub(p,q),sub(p,q)).sqrt());
    }
    best
}
fn inside(p:[f32;3], tris:&[[[f32;3];3]])->bool{
    // +X ray parity in YZ projection (same test as density grid).
    let mut n=0;
    for t in tris { let (a,b,c)=(t[0],t[1],t[2]);
        let den=(b[1]-c[1])*(a[2]-c[2])+(c[2]-b[2])*(a[1]-c[1]);
        if den.abs()<1e-12 { continue; }
        let u=((b[1]-c[1])*(p[2]-c[2])+(c[2]-b[2])*(p[1]-c[1]))/den;
        let v=((c[1]-a[1])*(p[2]-c[2])+(a[2]-c[2])*(p[1]-c[1]))/den;
        if u>=0.0 && v>=0.0 && u+v<=1.0 && u*a[0]+v*b[0]+(1.0-u-v)*c[0] > p[0] { n+=1; } }
    n%2==1
}
/// Signed distance at voxel centres: negative inside, positive outside,
/// clamped to +/- band_width*voxel_size (the active band upstream).
pub fn execute(tris: &[[[f32;3];3]], voxel_size: f32, band_width: f32) -> SdfGrid {
    if tris.is_empty() || voxel_size <= 0.0 { return SdfGrid::default(); }
    let (mut lo, mut hi)=([f32::MAX;3],[f32::MIN;3]);
    for t in tris { for p in t { for k in 0..3 { lo[k]=lo[k].min(p[k]); hi[k]=hi[k].max(p[k]); } } }
    let pad=band_width.max(0.0)*voxel_size;
    for k in 0..3 { lo[k]-=pad; hi[k]+=pad; }
    let dims=[0,1,2].map(|k| (((hi[k]-lo[k])/voxel_size).ceil() as usize).max(1));
    let mut values=vec![0.0; dims[0]*dims[1]*dims[2]];
    for z in 0..dims[2] { for y in 0..dims[1] { for x in 0..dims[0] {
        let c=[lo[0]+(x as f32+0.5)*voxel_size, lo[1]+(y as f32+0.5)*voxel_size,
               lo[2]+(z as f32+0.5)*voxel_size];
        let d=tris.iter().map(|t| point_triangle_distance(c,*t)).fold(f32::MAX,f32::min);
        let signed=if inside(c,tris) { -d } else { d };
        values[(z*dims[1]+y)*dims[0]+x]=signed.clamp(-pad.max(voxel_size), pad.max(voxel_size));
    } } }
    SdfGrid { dims, origin: lo, voxel_size, values }
}

#[cfg(test)]
mod tests {
    use super::*;
#[test] fn distance_basics() {
        let tri=[[0.0,0.0,0.0],[1.0,0.0,0.0],[0.0,1.0,0.0]];
        assert!((point_triangle_distance([0.25,0.25,2.0],tri)-2.0).abs()<1e-6);
        assert!((point_triangle_distance([2.0,0.0,0.0],tri)-1.0).abs()<1e-6); }
    #[test] fn empty() { assert!(execute(&[],0.1,3.0).values.is_empty()); }
    #[test] fn tables() {
        assert_eq!(INPUTS.len(), 3);
        assert_eq!(OUTPUTS.len(), 1);
        assert!(!UI_NAMES.is_empty());
    }
}
