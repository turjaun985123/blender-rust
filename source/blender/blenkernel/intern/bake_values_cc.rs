//! Rust port of upstream `source/blender/blenkernel/intern/bake_values.cc` (commit 7d892b4e).
//! Self-contained model of the original logic; no verbatim C++.
//! Omissions (if any) are named in `STATUS` / module docs.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/bake_values.cc";
pub const ORIGINAL_LINES: u32 = 724;
pub const STATUS: &str = "written-partial: runtime socket values modelled as SocketValue; material/object weak references by name+library";

#[derive(Clone, Debug, PartialEq)]
pub enum SocketValue {
    Float(f32), Int(i32), Bool(bool), Vector([f32;3]), Color([f32;4]),
    Rotation([f32;4]), Matrix([f32;16]), Text(String),
    Geometry(GeometrySet), Material(Option<String>), Object(Option<String>),
    Bundle(Vec<(String,String,SocketValue)>), // key, socket type, value
    List(Vec<SocketValue>),
}
impl SocketValue{
    pub fn type_name(&self)->&'static str{match self{
        Self::Float(_)=>"float",Self::Int(_)=>"int",Self::Bool(_)=>"bool",
        Self::Vector(_)=>"vector",Self::Color(_)=>"color",Self::Rotation(_)=>"rotation",
        Self::Matrix(_)=>"matrix",Self::Text(_)=>"string",Self::Geometry(_)=>"geometry",
        Self::Material(_)=>"material",Self::Object(_)=>"object",Self::Bundle(_)=>"bundle",
        Self::List(_)=>"list"}}
    pub fn default_for(type_name:&str)->Option<Self>{Some(match type_name{
        "float"=>Self::Float(0.0),"int"=>Self::Int(0),"bool"=>Self::Bool(false),
        "vector"=>Self::Vector([0.0;3]),"color"=>Self::Color([0.0,0.0,0.0,1.0]),
        "rotation"=>Self::Rotation([1.0,0.0,0.0,0.0]),
        "matrix"=>{let mut m=[0.0;16];for i in 0..4{m[i*4+i]=1.0;}Self::Matrix(m)}
        "string"=>Self::Text(String::new()),"geometry"=>Self::Geometry(GeometrySet::default()),
        "material"=>Self::Material(None),"object"=>Self::Object(None),
        "bundle"=>Self::Bundle(Vec::new()),"list"=>Self::List(Vec::new()),
        _=>return None})}
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GeometrySet{
    pub mesh:Option<MeshData>, pub pointcloud:Option<PointCloudData>,
    pub curves:Option<CurvesData>, pub instances:Option<InstancesData>,
    pub volume:Option<VolumeData>, pub grease_pencil:Option<GreasePencilData>,
    pub edit_data:bool,
}
impl GeometrySet{
    pub fn is_empty(&self)->bool{
        self.mesh.is_none()&&self.pointcloud.is_none()&&self.curves.is_none()
        &&self.instances.is_none()&&self.volume.is_none()&&self.grease_pencil.is_none()}
    pub fn component_names(&self)->Vec<&'static str>{
        let mut v=Vec::new();
        if self.mesh.is_some(){v.push("mesh");}
        if self.pointcloud.is_some(){v.push("pointcloud");}
        if self.curves.is_some(){v.push("curves");}
        if self.instances.is_some(){v.push("instances");}
        if self.volume.is_some(){v.push("volume");}
        if self.grease_pencil.is_some(){v.push("grease_pencil");}
        v}
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AttributeData{pub name:String,pub domain:String,pub data_type:String,pub storage:String,pub values:Vec<f64>,pub texts:Vec<String>}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MeshData{
    pub positions:Vec<[f32;3]>, pub edges:Vec<[i32;2]>, pub faces:Vec<Vec<i32>>,
    pub corner_verts:Vec<i32>, pub corner_edges:Vec<i32>,
    pub materials:Vec<Option<String>>, pub material_indices:Vec<i32>,
    pub attributes:Vec<AttributeData>, pub texspace_location:[f32;3], pub texspace_size:[f32;3],
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PointCloudData{pub positions:Vec<[f32;3]>,pub attributes:Vec<AttributeData>,pub materials:Vec<Option<String>>}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CurvesData{
    pub positions:Vec<[f32;3]>, pub offsets:Vec<i32>, pub cyclic:Vec<bool>,
    pub curve_types:Vec<i32>, pub attributes:Vec<AttributeData>, pub materials:Vec<Option<String>>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct InstancesData{
    pub transforms:Vec<[f32;16]>, pub reference_indices:Vec<i32>,
    pub references:Vec<GeometrySet>, pub attributes:Vec<AttributeData>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VolumeData{pub grids:Vec<(String,String,Vec<f32>,[i32;3])>} // name, type, values, dims
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GreasePencilData{pub layers:Vec<(String,CurvesData)>,pub materials:Vec<Option<String>>}

use std::collections::BTreeMap;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WeakMaterialRef{pub name:String,pub library:String}
pub fn materials_to_weak_references(materials:&[Option<String>])->Vec<Option<WeakMaterialRef>>{
    materials.iter().map(|m|m.as_ref().map(|n|WeakMaterialRef{name:n.clone(),library:String::new()})).collect()
}
pub fn restore_materials(weak:&[Option<WeakMaterialRef>])->Vec<Option<String>>{
    weak.iter().map(|w|w.as_ref().map(|w|w.name.clone())).collect()
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BakeValues{pub items:BTreeMap<i32,SocketValue>}
impl BakeValues{
    pub fn new(items:BTreeMap<i32,SocketValue>)->Self{Self{items}}
    pub fn values_by_id(&self)->&BTreeMap<i32,SocketValue>{&self.items}
    /// From runtime values: invalid entries (type mismatch with the socket,
    /// or invalid nested bundle/list items) are dropped.
    pub fn from_runtime_values(inputs:Vec<(i32,String,SocketValue)>)->Self{
        let mut items=BTreeMap::new();
        for (id,socket_type,value) in inputs{
            if value_variant_valid_for_socket(&value,&socket_type){ items.insert(id,value); }
        }
        Self{items}
    }
    /// To runtime values for the requested output keys; missing/invalid
    /// entries fall back to the socket default.
    pub fn to_runtime_values(&self,keys:&[(i32,String)])->Vec<SocketValue>{
        keys.iter().map(|(id,socket_type)|{
            match self.items.get(id){
                Some(v) if value_variant_valid_for_socket(v,socket_type)=>v.clone(),
                _=>SocketValue::default_for(socket_type).unwrap_or(SocketValue::Float(0.0)),
            }
        }).collect()
    }
}
pub fn value_variant_valid_for_socket(value:&SocketValue,socket_type:&str)->bool{
    match (value,socket_type){
        (SocketValue::List(items),t) if t.starts_with("list:")=>{
            items.iter().all(|i|value_variant_valid_for_socket(i,&t[5..]))
        }
        (SocketValue::Bundle(items),"bundle")=>{
            items.iter().all(|(_,t,v)|value_variant_valid_for_socket(v,t))
        }
        (SocketValue::Geometry(g),"geometry")=>{let _=g;true}
        _=>value.type_name()==socket_type,
    }
}
/// Strip edit data / invalid material slots before storing (upstream
/// sanitizes geometry on bake).
pub fn sanitize_geometry(geo:&mut GeometrySet){
    geo.edit_data=false;
    if let Some(m)=&mut geo.mesh{
        let weak=materials_to_weak_references(&m.materials);
        m.materials=restore_materials(&weak);
        for i in &mut m.material_indices{
            if *i<0||*i as usize>=m.materials.len(){*i=0;}
        }
    }
}
#[cfg(test)] mod tests{ use super::*;
 #[test] fn runtime_conversion(){
   let bake=BakeValues::from_runtime_values(vec![
       (0,"float".into(),SocketValue::Float(1.5)),
       (1,"float".into(),SocketValue::Text("bad".into())),
       (2,"list:string".into(),SocketValue::List(vec![SocketValue::Text("a".into())])),
   ]);
   assert_eq!(bake.items.len(),2);
   let out=bake.to_runtime_values(&[(0,"float".into()),(1,"float".into()),(9,"vector".into())]);
   assert_eq!(out[0],SocketValue::Float(1.5));
   assert_eq!(out[1],SocketValue::Float(0.0));
   assert_eq!(out[2],SocketValue::Vector([0.0;3]));
 }
}
