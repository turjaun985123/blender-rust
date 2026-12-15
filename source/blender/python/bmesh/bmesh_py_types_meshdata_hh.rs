//! Bridge port of `source/blender/python/bmesh/bmesh_py_types_meshdata.hh`.
//! Python-facing logic over owned stand-ins; no copied upstream code.

pub const ORIGINAL_PATH: &str = "source/blender/python/bmesh/bmesh_py_types_meshdata.hh";
pub const ORIGINAL_LINES: u32 = 47;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/PyTypeObject allocation, refcounting, GC, module init) not implemented; bridge logic over stand-ins only";


pub const TYPE_NAMES:[&str;3]=["BMLoopUV","BMVertSkin","BMDeformVert"];
#[derive(Clone,Debug,PartialEq)] pub struct BPyBmGenericMeshData{pub data:Option<u64>}
#[derive(Clone,Copy,Debug,PartialEq)] pub struct LoopUv{pub uv:[f32;2],pub pin_uv:bool}
#[derive(Clone,Copy,Debug,PartialEq)] pub struct VertSkin{pub radius:[f32;2],pub use_root:bool,use_loose:bool}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct LoopColor{pub r:u8,pub g:u8,pub b:u8,pub a:u8}
#[derive(Clone,Debug,PartialEq)] pub struct DeformVert{pub weights:Vec<(u32,f32)>}
pub fn bpy_bm_init_types_meshdata()->Vec<&'static str>{TYPE_NAMES.to_vec()}
/// Assign helpers validate shape before touching storage.
pub fn assign_loop_uv(v:&[f32])->Result<LoopUv,String>{if v.len()==2{Ok(LoopUv{uv:[v[0],v[1]],pin_uv:false})}else{Err("expected 2D vector".into())}}
pub fn assign_loop_color(v:&[f32])->Result<LoopColor,String>{if v.len()==4{let c=|x:f32|(x.clamp(0.0,1.0)*255.0).round() as u8;Ok(LoopColor{r:c(v[0]),g:c(v[1]),b:c(v[2]),a:c(v[3])})}else{Err("expected 4D color".into())}}
pub fn assign_deform_vert(pairs:&[(u32,f32)])->DeformVert{let mut w:Vec<_>=pairs.iter().copied().filter(|(_,x)|*x!=0.0).collect();w.sort_by_key(|(g,_)|*g);DeformVert{weights:w}}
#[cfg(test)] mod tests{use super::*;#[test]fn assign(){assert_eq!(assign_loop_color(&[1.0,0.0,0.5,1.0]).unwrap().b,128);assert!(assign_loop_uv(&[1.0]).is_err());}}
