//! Bridge port of `source/blender/python/bmesh/bmesh_py_types_customdata.cc`.
//! Python-facing logic over owned stand-ins; no copied upstream code.

pub const ORIGINAL_PATH: &str = "source/blender/python/bmesh/bmesh_py_types_customdata.cc";
pub const ORIGINAL_LINES: u32 = 1521;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/PyTypeObject allocation, refcounting, GC, module init) and live BMesh kernel calls not implemented; bridge logic over stand-ins only";


#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash)] pub enum HType{Vert,Edge,Face,Loop}
impl HType{pub fn name(self)->&'static str{match self{HType::Vert=>"vert",HType::Edge=>"edge",HType::Face=>"face",HType::Loop=>"loop"}}}
#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash)]
pub enum LayerType{Deform,Float,Bool,Int,FloatVector,FloatColor,Color,String,Shape,Skin,Uv}
impl LayerType{
    pub fn py_name(self)->&'static str{match self{LayerType::Deform=>"deform",LayerType::Float=>"float",LayerType::Bool=>"bool",LayerType::Int=>"int",LayerType::FloatVector=>"float_vector",LayerType::FloatColor=>"float_color",LayerType::Color=>"color",LayerType::String=>"string",LayerType::Shape=>"shape",LayerType::Skin=>"skin",LayerType::Uv=>"uv"}}
    pub fn all()->[LayerType;11]{[LayerType::Deform,LayerType::Float,LayerType::Bool,LayerType::Int,LayerType::FloatVector,LayerType::FloatColor,LayerType::Color,LayerType::String,LayerType::Shape,LayerType::Skin,LayerType::Uv]}
    pub fn is_singleton(self)->bool{matches!(self,LayerType::Skin|LayerType::Shape)}
    pub fn valid_for(self,h:HType)->bool{match self{LayerType::Uv|LayerType::Color|LayerType::FloatColor=>h==HType::Loop,LayerType::Skin|LayerType::Shape|LayerType::Deform=>h==HType::Vert,_=>true}}
}
#[derive(Clone,Debug,PartialEq)]
pub enum LayerValue{Deform(Vec<(u32,f32)>),Float(f32),Bool(bool),Int(i32),FloatVector([f32;3]),FloatColor([f32;4]),Color([u8;4]),String(String),Shape([f32;3]),Skin{ radius:[f32;2],use_root:bool,use_loose:bool},Uv([f32;2])}
impl LayerValue{
    pub fn default_for(ty:LayerType)->Self{match ty{
        LayerType::Deform=>LayerValue::Deform(Vec::new()),LayerType::Float=>LayerValue::Float(0.0),
        LayerType::Bool=>LayerValue::Bool(false),LayerType::Int=>LayerType::Int(0),
        LayerType::FloatVector=>LayerValue::FloatVector([0.0;3]),LayerType::FloatColor=>LayerValue::FloatColor([0.0,0.0,0.0,1.0]),
        LayerType::Color=>LayerValue::Color([0,0,0,255]),LayerType::String=>LayerValue::String(String::new()),
        LayerType::Shape=>LayerValue::Shape([0.0;3]),
        LayerType::Skin=>LayerValue::Skin{radius:[0.0,0.0],use_root:false,use_loose:false},
        LayerType::Uv=>LayerValue::Uv([0.0,0.0])}}
    pub fn ty(&self)->LayerType{match self{LayerValue::Deform(_)=>LayerType::Deform,LayerValue::Float(_)=>LayerType::Float,LayerValue::Bool(_)=>LayerType::Bool,LayerValue::Int(_)=>LayerType::Int,LayerValue::FloatVector(_)=>LayerType::FloatVector,LayerValue::FloatColor(_)=>LayerType::FloatColor,LayerValue::Color(_)=>LayerType::Color,LayerValue::String(_)=>LayerType::String,LayerValue::Shape(_)=>LayerType::Shape,LayerValue::Skin{..}=>LayerType::Skin,LayerValue::Uv(_)=>LayerType::Uv}}
}
#[derive(Clone,Debug,PartialEq,Eq)]
pub enum LayerError{InvalidMesh,NotFound,DuplicateName,SingletonExists,WrongType,IndexOutOfRange,InvalidForElement}
impl std::fmt::Display for LayerError{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{write!(f,"{:?}",self)}}
impl std::error::Error for LayerError{}
#[derive(Clone,Debug,PartialEq)]
pub struct Layer{pub name:String,pub ty:LayerType,pub htype:HType,pub values:Vec<LayerValue>,pub active:bool}
/// All layers of one element kind (`bm.verts.layers` etc.).
#[derive(Clone,Debug,Default,PartialEq)]
pub struct LayerAccess{pub bm:Option<u64>,pub htype:HType,pub layers:Vec<Layer>,pub elem_count:usize}
impl Default for HType{fn default()->Self{HType::Vert}}
impl LayerAccess{
    pub fn new(bm:u64,htype:HType,elem_count:usize)->Self{Self{bm:Some(bm),htype,layers:Vec::new(),elem_count}}
    fn check(&self)->Result<(),LayerError>{if self.bm.is_some(){Ok(())}else{Err(LayerError::InvalidMesh)}}
    /// Collection view for one layer type (`layers.uv`, `layers.float`, ...).
    pub fn collection(&self,ty:LayerType)->Result<LayerCollection<'_>,LayerError>{
        self.check()?;
        if !ty.valid_for(self.htype){return Err(LayerError::InvalidForElement);}
        Ok(LayerCollection{access:self,ty})
    }
    pub fn collection_mut(&mut self,ty:LayerType)->Result<LayerCollectionMut<'_>,LayerError>{
        self.check()?;
        if !ty.valid_for(self.htype){return Err(LayerError::InvalidForElement);}
        Ok(LayerCollectionMut{access:self,ty})
    }
    fn indices_of(&self,ty:LayerType)->Vec<usize>{self.layers.iter().enumerate().filter(|(_,l)|l.ty==ty).map(|(i,_)|i).collect()}
}
pub struct LayerCollection<'a>{access:&'a LayerAccess,ty:LayerType}
impl<'a> LayerCollection<'a>{
    fn layers(&self)->Vec<&'a Layer>{self.access.layers.iter().filter(|l|l.ty==self.ty).collect()}
    pub fn len(&self)->usize{self.layers().len()}
    pub fn is_empty(&self)->bool{self.len()==0}
    pub fn is_singleton(&self)->bool{self.ty.is_singleton()}
    pub fn active(&self)->Option<&'a Layer>{self.layers().into_iter().find(|l|l.active).or_else(||self.layers().into_iter().next())}
    pub fn keys(&self)->Vec<String>{self.layers().iter().map(|l|l.name.clone()).collect()}
    pub fn values(&self)->Vec<LayerItem>{self.layers().iter().enumerate().map(|(i,l)|LayerItem{htype:l.htype,ty:l.ty,index:i,name:l.name.clone()}).collect()}
    pub fn items(&self)->Vec<(String,LayerItem)>{self.values().into_iter().map(|v|(v.name.clone(),v)).collect()}
    pub fn get(&self,name:&str)->Option<LayerItem>{self.values().into_iter().find(|v|v.name==name)}
    pub fn contains(&self,name:&str)->bool{self.get(name).is_some()}
    pub fn subscript_str(&self,name:&str)->Result<LayerItem,LayerError>{self.get(name).ok_or(LayerError::NotFound)}
    pub fn subscript_int(&self,index:isize)->Result<LayerItem,LayerError>{
        let vals=self.values();let n=vals.len() as isize;
        let i=if index<0{index+n}else{index};
        if i<0||i>=n{Err(LayerError::IndexOutOfRange)}else{Ok(vals[i as usize].clone())}
    }
    pub fn subscript_slice(&self,start:Option<isize>,stop:Option<isize>)->Vec<LayerItem>{
        let vals=self.values();let n=vals.len() as isize;
        let norm=|v:Option<isize>,d:isize|{let mut x=v.unwrap_or(d);if x<0{x+=n;}x.clamp(0,n)};
        let (a,b)=(norm(start,0),norm(stop,n));
        if a>=b{Vec::new()}else{vals[a as usize..b as usize].to_vec()}
    }
}
pub struct LayerCollectionMut<'a>{access:&'a mut LayerAccess,ty:LayerType}
impl<'a> LayerCollectionMut<'a>{
    /// `verify()` returns the active layer, creating a default one if none.
    pub fn verify(&mut self)->Result<LayerItem,LayerError>{
        if let Some(item)=self.access.collection(self.ty)?.active().map(|l|LayerItem{htype:l.htype,ty:l.ty,index:0,name:l.name.clone()}){
            let idx=self.access.indices_of(self.ty).into_iter().position(|i|self.access.layers[i].name==item.name).unwrap_or(0);
            return Ok(LayerItem{index:idx,..item});
        }
        self.new_layer(None)
    }
    pub fn new_layer(&mut self,name:Option<&str>)->Result<LayerItem,LayerError>{
        if self.ty.is_singleton()&&!self.access.indices_of(self.ty).is_empty(){return Err(LayerError::SingletonExists);}
        let base=name.unwrap_or_else(||self.ty.py_name());
        // Blender uniquifies names with .001-style suffixes.
        let mut candidate=base.to_string();let mut suffix=1;
        while self.access.layers.iter().any(|l|l.ty==self.ty&&l.name==candidate){
            candidate=format!("{}.{:03}",base,suffix);suffix+=1;
        }
        let first=self.access.indices_of(self.ty).is_empty();
        let values=vec![LayerValue::default_for(self.ty);self.access.elem_count];
        self.access.layers.push(Layer{name:candidate.clone(),ty:self.ty,htype:self.access.htype,values,active:first});
        let index=self.access.indices_of(self.ty).len()-1;
        Ok(LayerItem{htype:self.access.htype,ty:self.ty,index,name:candidate})
    }
    pub fn remove(&mut self,item:&LayerItem)->Result<(),LayerError>{
        let indices=self.access.indices_of(self.ty);
        let pos=*indices.get(item.index).ok_or(LayerError::IndexOutOfRange)?;
        let was_active=self.access.layers[pos].active;
        self.access.layers.remove(pos);
        if was_active{
            if let Some(&next)=self.access.indices_of(self.ty).first(){self.access.layers[next].active=true;}
        }
        Ok(())
    }
    pub fn set_active(&mut self,item:&LayerItem)->Result<(),LayerError>{
        let indices=self.access.indices_of(self.ty);
        let pos=*indices.get(item.index).ok_or(LayerError::IndexOutOfRange)?;
        for &i in &indices{self.access.layers[i].active=i==pos;}
        Ok(())
    }
}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct LayerItem{pub htype:HType,pub ty:LayerType,pub index:usize,pub name:String}
impl LayerItem{
    pub fn name_get(&self)->&str{&self.name}
    /// Element subscript: `vert[layer]` / `vert[layer] = value`.
    pub fn get_item<'a>(&self,access:&'a LayerAccess,elem:usize)->Result<&'a LayerValue,LayerError>{
        let layer=self.resolve(access)?;
        layer.values.get(elem).ok_or(LayerError::IndexOutOfRange)
    }
    pub fn set_item(&self,access:&mut LayerAccess,elem:usize,value:LayerValue)->Result<(),LayerError>{
        if value.ty()!=self.ty{return Err(LayerError::WrongType);}
        let indices=access.indices_of(self.ty);
        let pos=*indices.get(self.index).ok_or(LayerError::IndexOutOfRange)?;
        let slot=access.layers[pos].values.get_mut(elem).ok_or(LayerError::IndexOutOfRange)?;
        *slot=value;Ok(())
    }
    fn resolve<'a>(&self,access:&'a LayerAccess)->Result<&'a Layer,LayerError>{
        let indices=access.indices_of(self.ty);
        let pos=*indices.get(self.index).ok_or(LayerError::IndexOutOfRange)?;
        Ok(&access.layers[pos])
    }
    /// Copy another layer's values into this one (same type/shape required).
    pub fn copy_from(&self,access:&mut LayerAccess,other:&LayerItem)->Result<(),LayerError>{
        if other.ty!=self.ty{return Err(LayerError::WrongType);}
        let values=other.resolve(access)?.values.clone();
        let indices=access.indices_of(self.ty);
        let pos=*indices.get(self.index).ok_or(LayerError::IndexOutOfRange)?;
        if access.layers[pos].values.len()!=values.len(){return Err(LayerError::WrongType);}
        access.layers[pos].values=values;Ok(())
    }
}
pub const TYPE_NAMES:[&str;6]=["BMLayerAccessVert","BMLayerAccessEdge","BMLayerAccessFace","BMLayerAccessLoop","BMLayerCollection","BMLayerItem"];
pub fn bpy_bm_init_types_customdata()->Vec<&'static str>{TYPE_NAMES.to_vec()}
#[cfg(test)] mod tests{use super::*;
#[test]fn layers(){let mut acc=LayerAccess::new(1,HType::Loop,3);
let uv=acc.collection_mut(LayerType::Uv).unwrap().verify().unwrap();
let uv2=acc.collection_mut(LayerType::Uv).unwrap().new_layer(None).unwrap();
assert_eq!(uv.name,"uv");assert_eq!(uv2.name,"uv.001");
uv.set_item(&mut acc,1,LayerValue::Uv([0.5,0.5])).unwrap();
assert_eq!(uv.get_item(&acc,1).unwrap(),&LayerValue::Uv([0.5,0.5]));
assert!(uv.set_item(&mut acc,0,LayerValue::Float(1.0)).is_err());
assert_eq!(acc.collection(LayerType::Uv).unwrap().keys(),vec!["uv","uv.001"]);
assert!(acc.collection(LayerType::Skin).is_err());}
#[test]fn singleton(){let mut acc=LayerAccess::new(1,HType::Vert,1);
acc.collection_mut(LayerType::Skin).unwrap().new_layer(None).unwrap();
assert!(acc.collection_mut(LayerType::Skin).unwrap().new_layer(None).is_err());}}
