//! Bridge port of `source/blender/python/bmesh/bmesh_py_types_meshdata.cc`.
//! Python-facing logic over owned stand-ins; no copied upstream code.

pub const ORIGINAL_PATH: &str = "source/blender/python/bmesh/bmesh_py_types_meshdata.cc";
pub const ORIGINAL_LINES: u32 = 869;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/PyTypeObject allocation, refcounting, GC, module init) and live BMesh kernel calls not implemented; bridge logic over stand-ins only";


use std::collections::BTreeMap;
#[derive(Clone,Debug,PartialEq,Eq)] pub enum DataError{InvalidMesh,WrongLength{expected:usize,got:usize},NotFound,ReadOnly}
impl std::fmt::Display for DataError{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{write!(f,"{:?}",self)}}
impl std::error::Error for DataError{}
// ---- BMLoopUV -------------------------------------------------------------
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct LoopUv{pub uv:[f32;2],pub pin_uv:bool,pub has_pin_layer:bool}
impl LoopUv{
    pub fn uv_get(&self)->[f32;2]{self.uv}
    pub fn uv_set(&mut self,v:&[f32])->Result<(),DataError>{
        if v.len()!=2{return Err(DataError::WrongLength{expected:2,got:v.len()});}
        self.uv=[v[0],v[1]];Ok(())
    }
    fn pin_ok(&self)->Result<(),DataError>{if self.has_pin_layer{Ok(())}else{Err(DataError::NotFound)}}
    pub fn pin_uv_get(&self)->Result<bool,DataError>{self.pin_ok()?;Ok(self.pin_uv)}
    pub fn pin_uv_set(&mut self,v:bool)->Result<(),DataError>{self.pin_ok()?;self.pin_uv=v;Ok(())}
    /// Assign from a Python sequence (uv only; pin untouched).
    pub fn assign(&mut self,v:&[f32])->Result<(),DataError>{self.uv_set(v)}
}
// ---- BMVertSkin -----------------------------------------------------------
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct VertSkin{pub radius:[f32;2],pub use_root:bool,pub use_loose:bool,pub has_skin_layer:bool}
impl VertSkin{
    pub fn radius_get(&self)->[f32;2]{self.radius}
    pub fn radius_set(&mut self,v:&[f32])->Result<(),DataError>{
        if v.len()!=2{return Err(DataError::WrongLength{expected:2,got:v.len()});}
        self.radius=[v[0],v[1]];Ok(())
    }
    fn flag_ok(&self)->Result<(),DataError>{if self.has_skin_layer{Ok(())}else{Err(DataError::NotFound)}}
    pub fn use_root_get(&self)->Result<bool,DataError>{self.flag_ok()?;Ok(self.use_root)}
    pub fn use_root_set(&mut self,v:bool)->Result<(),DataError>{self.flag_ok()?;self.use_root=v;Ok(())}
    pub fn use_loose_get(&self)->Result<bool,DataError>{self.flag_ok()?;Ok(self.use_loose)}
    pub fn use_loose_set(&mut self,v:bool)->Result<(),DataError>{self.flag_ok()?;self.use_loose=v;Ok(())}
}
// ---- BMLoopColor (mathutils-style color sequence) -------------------------
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct LoopColor{pub channels:[u8;4]}
impl LoopColor{
    pub fn to_float(&self)->[f32;4]{self.channels.map(|c|c as f32/255.0)}
    pub fn from_float(v:&[f32])->Result<Self,DataError>{
        if v.len()!=4{return Err(DataError::WrongLength{expected:4,got:v.len()});}
        Ok(Self{channels:[0,1,2,3].map(|i|(v[i].clamp(0.0,1.0)*255.0).round() as u8)})
    }
    pub fn get_index(&self,i:isize)->Result<f32,DataError>{
        let idx=norm_index(i,4)?;Ok(self.channels[idx] as f32/255.0)
    }
    pub fn set_index(&mut self,i:isize,v:f32)->Result<(),DataError>{
        let idx=norm_index(i,4)?;self.channels[idx]=(v.clamp(0.0,1.0)*255.0).round() as u8;Ok(())
    }
    pub fn assign(&mut self,v:&[f32])->Result<(),DataError>{*self=Self::from_float(v)?;Ok(())}
}
fn norm_index(i:isize,n:isize)->Result<usize,DataError>{
    let j=if i<0{i+n}else{i};
    if j<0||j>=n{Err(DataError::NotFound)}else{Ok(j as usize)}
}
// ---- BMDeformVert (group-index -> weight mapping) -------------------------
#[derive(Clone,Debug,Default,PartialEq)]
pub struct DeformVert{pub weights:BTreeMap<u32,f32>}
impl DeformVert{
    pub fn len(&self)->usize{self.weights.len()}
    pub fn is_empty(&self)->bool{self.weights.is_empty()}
    pub fn subscript(&self,group:u32)->Result<f32,DataError>{self.weights.get(&group).copied().ok_or(DataError::NotFound)}
    /// Setting a zero weight removes the entry, matching deform semantics.
    pub fn ass_subscript(&mut self,group:u32,weight:f32){
        if weight==0.0{self.weights.remove(&group);}else{self.weights.insert(group,weight);}
    }
    pub fn contains(&self,group:u32)->bool{self.weights.contains_key(&group)}
    pub fn keys(&self)->Vec<u32>{self.weights.keys().copied().collect()}
    pub fn values(&self)->Vec<f32>{self.weights.values().copied().collect()}
    pub fn items(&self)->Vec<(u32,f32)>{self.weights.iter().map(|(k,v)|(*k,*v)).collect()}
    pub fn get(&self,group:u32,default:f32)->f32{self.weights.get(&group).copied().unwrap_or(default)}
    pub fn clear(&mut self){self.weights.clear();}
    /// Assign from mapping pairs; later duplicates win.
    pub fn assign(&mut self,pairs:&[(u32,f32)]){self.clear();for (g,w) in pairs{self.ass_subscript(*g,*w);}}
    pub fn total_weight(&self)->f32{self.weights.values().sum()}
    /// Scale so weights sum to 1 (no-op when total is zero).
    pub fn normalize(&mut self){let t=self.total_weight();if t!=0.0{for w in self.weights.values_mut(){*w/=t;}}}
}
pub const TYPE_NAMES:[&str;3]=["BMLoopUV","BMVertSkin","BMDeformVert"];
pub fn bpy_bm_init_types_meshdata()->Vec<&'static str>{TYPE_NAMES.to_vec()}
#[cfg(test)] mod tests{use super::*;
#[test]fn uv_and_skin(){let mut uv=LoopUv{uv:[0.0,0.0],pin_uv:false,has_pin_layer:false};
uv.uv_set(&[0.5,0.25]).unwrap();assert_eq!(uv.uv_get(),[0.5,0.25]);assert!(uv.pin_uv_get().is_err());
let mut sk=VertSkin{radius:[1.0,1.0],use_root:false,use_loose:false,has_skin_layer:true};
sk.use_root_set(true).unwrap();assert!(sk.use_root_get().unwrap());}
#[test]fn color_and_deform(){let mut c=LoopColor::from_float(&[1.0,0.0,0.5,1.0]).unwrap();
assert_eq!(c.channels[2],128);c.set_index(-1,0.0).unwrap();assert_eq!(c.channels[3],0);
let mut d=DeformVert::default();d.ass_subscript(2,0.5);d.ass_subscript(1,0.5);d.ass_subscript(2,0.0);
assert_eq!(d.keys(),vec![1]);assert_eq!(d.get(9,0.25),0.25);}}
