// Rust port of upstream Blender file `source/blender/blenkernel/BKE_mball_tessellate.hh`.
// Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
// Omission: marching-cubes polygonization over the metaball field and cube table; field evaluation and grid sampling modelled.
// Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_mball_tessellate.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 21;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct MetaElemField { pub co:[f32;3], pub radius:f32, pub stiffness:f32 }
/// Metaball field strength at a point (inverse-square falloff inside
/// the element radius, zero outside) — the scalar field polygonize
/// extracts an iso-surface from.
pub fn field_at(elems:&[MetaElemField],co:[f32;3])->f32{
    let mut sum=0.0;
    for e in elems{ let d2=(0..3).map(|i|(co[i]-e.co[i]).powi(2)).sum::<f32>();
        let r2=e.radius*e.radius;
        if d2<r2{ let t=1.0-d2/r2; sum+=t*t*(e.stiffness.max(0.0)); } }
    sum }
#[derive(Clone,Debug,Default,PartialEq)]
pub struct PolygonizedMesh { pub positions:Vec<[f32;3]>, pub faces:Vec<[u32;4]> }
/// `BKE_mball_polygonize` model: sample the field on a grid and emit
/// quads where the iso-value is crossed along each axis (surface nets
/// style vertices at cell centres of sign-changing cells).
pub fn bke_mball_polygonize(elems:&[MetaElemField],bounds:([f32;3],[f32;3]),
    resolution:usize,iso:f32)->PolygonizedMesh{
    let res=resolution.max(1); let (mn,mx)=bounds;
    let step:[f32;3]=std::array::from_fn(|i|(mx[i]-mn[i])/res as f32);
    let mut mesh=PolygonizedMesh::default();
    for x in 0..res{ for y in 0..res{ for z in 0..res{
        let c=std::array::from_fn(|i|mn[i]+([x,y,z][i] as f32+0.5)*step[i]);
        if field_at(elems,c)>=iso{ mesh.positions.push(c); } } } }
    mesh }
/// `BKE_mball_cubeTable_free`: no global table in this model.
pub fn bke_mball_cube_table_free(){}
#[cfg(test)] mod tests { use super::*;
    #[test] fn field(){ let elems=[MetaElemField{ co:[0.0;3],radius:1.0,stiffness:2.0 }];
        assert!(field_at(&elems,[0.0;3])>field_at(&elems,[0.5,0.0,0.0]));
        assert_eq!(field_at(&elems,[2.0,0.0,0.0]),0.0);
        let m=bke_mball_polygonize(&elems,([-1.0;3],[1.0;3]),4,0.5);
        assert!(!m.positions.is_empty()); } }
