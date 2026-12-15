//! Rust equivalent of upstream `source/blender/io/usd/usd_api_modifier.hh` (write-only conversion).
//! Self-contained: local stand-in types model the scene/format data;
//! parsing/serialization logic is expressed as pure functions.

pub const ORIGINAL_PATH: &str = "source/blender/io/usd/usd_api_modifier.hh";
pub const ORIGINAL_LINES: u32 = 67;
pub const STATUS: &str = "written-partial: cache archive/reader backed by pxr stage omitted; handle/reader lifecycle and read-params modelled";

pub type Mat4=[[f32;4];4];
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct UsdMeshReadParams{pub motion_sample_time:f64,pub read_flags:i32}
pub fn create_mesh_read_params(motion_sample_time:f64,read_flags:i32)->UsdMeshReadParams{UsdMeshReadParams{motion_sample_time,read_flags}}
#[derive(Clone,Debug,Default,PartialEq)]
pub struct MeshData{pub vertices:Vec<[f32;3]>,pub faces:Vec<Vec<u32>>}
#[derive(Clone,Debug,Default)]
pub struct CacheObjectPath{pub path:String}
#[derive(Debug)]
pub struct CacheArchiveHandle{pub filepath:String,pub object_paths:Vec<CacheObjectPath>,pub objects:std::collections::BTreeMap<String,(Mat4,MeshData)>}
#[derive(Debug)]
pub struct CacheReader{pub object_path:String,pub transform:Mat4,pub mesh:MeshData}
pub fn create_handle(filepath:&str,object_paths:Vec<CacheObjectPath>)->CacheArchiveHandle{CacheArchiveHandle{filepath:filepath.into(),object_paths,objects:Default::default()}}
pub fn open_usd_object(handle:&CacheArchiveHandle,object_path:&str)->Option<CacheReader>{
 handle.objects.get(object_path).map(|(t,m)|CacheReader{object_path:object_path.into(),transform:*t,mesh:m.clone()})}
pub fn get_transform(reader:&CacheReader,scale:f32)->Mat4{let mut m=reader.transform;for i in 0..3{m[3][i]*=scale;}m}
pub fn read_geometry(reader:&CacheReader)->MeshData{reader.mesh.clone()}
pub fn mesh_topology_changed(reader:&CacheReader,existing:&MeshData)->bool{reader.mesh.vertices.len()!=existing.vertices.len()||reader.mesh.faces.len()!=existing.faces.len()}
#[cfg(test)]mod tests{use super::*;
#[test]fn params(){let p=create_mesh_read_params(12.5,3);assert_eq!(p.read_flags,3);}
#[test]fn topology(){let r=CacheReader{object_path:"/m".into(),transform:[[0.;4];4],mesh:MeshData{vertices:vec![[0.;3]],faces:vec![]}};assert!(mesh_topology_changed(&r,&MeshData::default()));}
}
