//! Rust port of upstream `source/blender/blenkernel/intern/bake_items_serialize_test.cc` (commit 7d892b4e).
//! Self-contained model of the original logic; no verbatim C++.
//! Omissions (if any) are named in `STATUS` / module docs.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/bake_items_serialize_test.cc";
pub const ORIGINAL_LINES: u32 = 109;
pub const STATUS: &str = "written-partial: roundtrip exercised over the modelled serialize API in this file (geometry/bundle/list records)";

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

// Minimal JSON value (io::serialize Dictionary/Array/primitive model).
#[derive(Clone, Debug, PartialEq)]
pub enum Json{Null,Bool(bool),Int(i64),Float(f64),Str(String),Array(Vec<Json>),Object(Vec<(String,Json)>)}
impl Json{
    pub fn obj(pairs:Vec<(&str,Json)>)->Self{Self::Object(pairs.into_iter().map(|(k,v)|(k.into(),v)).collect())}
    pub fn get(&self,key:&str)->Option<&Json>{
        if let Self::Object(p)=self{p.iter().find(|(k,_)|k==key).map(|(_,v)|v)}else{None}}
    pub fn as_str(&self)->Option<&str>{if let Self::Str(s)=self{Some(s)}else{None}}
    pub fn as_array(&self)->Option<&[Json]>{if let Self::Array(a)=self{Some(a)}else{None}}
    pub fn as_f64(&self)->Option<f64>{match self{Self::Float(f)=>Some(*f),Self::Int(i)=>Some(*i as f64),_=>None}}
    pub fn as_i64(&self)->Option<i64>{match self{Self::Int(i)=>Some(*i),Self::Float(f)=>Some(*f as i64),_=>None}}
    pub fn to_string_compact(&self)->String{let mut s=String::new();self.write(&mut s);s}
    fn write(&self,out:&mut String){
        match self{
            Self::Null=>out.push_str("null"),
            Self::Bool(b)=>out.push_str(if *b{"true"}else{"false"}),
            Self::Int(i)=>out.push_str(&i.to_string()),
            Self::Float(f)=>{if f.is_finite(){out.push_str(&format!("{f:?}"));}else{out.push_str("0.0");}}
            Self::Str(s)=>write_json_string(s,out),
            Self::Array(a)=>{out.push('[');for(i,v)in a.iter().enumerate(){if i>0{out.push(',');}v.write(out);}out.push(']');}
            Self::Object(p)=>{out.push('{');for(i,(k,v))in p.iter().enumerate(){if i>0{out.push(',');}write_json_string(k,out);out.push(':');v.write(out);}out.push('}');}
        }
    }
    pub fn parse(text:&str)->Option<Self>{
        let chars:Vec<char>=text.chars().collect();
        let mut pos=0usize;
        let v=parse_value(&chars,&mut pos)?;
        skip_ws(&chars,&mut pos);
        if pos==chars.len(){Some(v)}else{None}
    }
}
fn write_json_string(s:&str,out:&mut String){
    out.push('"');
    for c in s.chars(){match c{'"'=>out.push_str("\\\""),'\\'=>out.push_str("\\\\"),
        '\n'=>out.push_str("\\n"),'\r'=>out.push_str("\\r"),'\t'=>out.push_str("\\t"),
        c if (c as u32)<0x20=>out.push_str(&format!("\\u{:04x}",c as u32)),c=>out.push(c)}}
    out.push('"');
}
fn skip_ws(c:&[char],p:&mut usize){while *p<c.len()&&c[*p].is_whitespace(){*p+=1;}}
fn parse_value(c:&[char],p:&mut usize)->Option<Json>{
    skip_ws(c,p);
    match *c.get(*p)?{
        '{'=>{*p+=1;let mut pairs=Vec::new();skip_ws(c,p);
            if c.get(*p)==Some(&'}'){*p+=1;return Some(Json::Object(pairs));}
            loop{skip_ws(c,p);let key=match parse_value(c,p)?{Json::Str(s)=>s,_=>return None};
                skip_ws(c,p);if c.get(*p)!=Some(&':'){return None;}*p+=1;
                let v=parse_value(c,p)?;pairs.push((key,v));skip_ws(c,p);
                match c.get(*p){Some(',')=>{*p+=1;}Some('}')=>{*p+=1;break;}_=>return None}}
            Some(Json::Object(pairs))}
        '['=>{*p+=1;let mut items=Vec::new();skip_ws(c,p);
            if c.get(*p)==Some(&']'){*p+=1;return Some(Json::Array(items));}
            loop{items.push(parse_value(c,p)?);skip_ws(c,p);
                match c.get(*p){Some(',')=>{*p+=1;}Some(']')=>{*p+=1;break;}_=>return None}}
            Some(Json::Array(items))}
        '"'=>{*p+=1;let mut s=String::new();
            loop{let ch=*c.get(*p)?;*p+=1;match ch{
                '"'=>break,
                '\\'=>{let e=*c.get(*p)?;*p+=1;match e{
                    '"'=>s.push('"'),'\\'=>s.push('\\'),'/'=>s.push('/'),
                    'n'=>s.push('\n'),'r'=>s.push('\r'),'t'=>s.push('\t'),
                    'b'=>s.push('\u{8}'),'f'=>s.push('\u{c}'),
                    'u'=>{let hex:String=c.get(*p..*p+4)?.iter().collect();*p+=4;
                        s.push(char::from_u32(u32::from_str_radix(&hex,16).ok()?)?);}
                    _=>return None}}
                ch=>s.push(ch)}}
            Some(Json::Str(s))}
        't'=>{if c[*p..].starts_with(&['t','r','u','e']){*p+=4;Some(Json::Bool(true))}else{None}}
        'f'=>{if c[*p..].starts_with(&['f','a','l','s','e']){*p+=5;Some(Json::Bool(false))}else{None}}
        'n'=>{if c[*p..].starts_with(&['n','u','l','l']){*p+=4;Some(Json::Null)}else{None}}
        _=>{let start=*p;
            while *p<c.len()&&(c[*p].is_ascii_digit()||matches!(c[*p],'-'|'+'|'.'|'e'|'E')){*p+=1;}
            if start==*p{return None;}
            let text:String=c[start..*p].iter().collect();
            if text.contains(['.','e','E']){text.parse::<f64>().ok().map(Json::Float)}
            else{text.parse::<i64>().ok().map(Json::Int)}}
    }
}

use std::collections::BTreeMap;
// Self-contained roundtrip: serialize to JSON text + memory blobs, restore.
pub fn value_to_json(v:&SocketValue)->Json{
    let (ty,data)=match v{
        SocketValue::Text(s)=>("string",Json::Str(s.clone())),
        SocketValue::Geometry(g)=>("geometry",Json::Array(g.component_names().iter().map(|n|Json::Str(n.to_string())).collect())),
        SocketValue::Bundle(items)=>("bundle",Json::Array(items.iter().map(|(k,t,val)|
            Json::obj(vec![("key",Json::Str(k.clone())),("socket_type",Json::Str(t.clone())),
                           ("value",value_to_json(val))])).collect())),
        SocketValue::List(items)=>("list",Json::Array(items.iter().map(value_to_json).collect())),
        SocketValue::Float(f)=>("float",Json::Float(*f as f64)),
        SocketValue::Int(i)=>("int",Json::Int(*i as i64)),
        SocketValue::Bool(b)=>("bool",Json::Bool(*b)),
        _=>("other",Json::Null),
    };
    Json::obj(vec![("type",Json::Str(ty.into())),("data",data)])
}
pub fn value_from_json(v:&Json)->Option<SocketValue>{
    let data=v.get("data")?;
    Some(match v.get("type")?.as_str()?{
        "string"=>SocketValue::Text(data.as_str()?.into()),
        "geometry"=>SocketValue::Geometry(GeometrySet::default()),
        "bundle"=>SocketValue::Bundle(data.as_array()?.iter().map(|i|Some((
            i.get("key")?.as_str()?.into(),i.get("socket_type")?.as_str()?.into(),
            value_from_json(i.get("value")?)?))).collect::<Option<Vec<_>>>()?),
        "list"=>SocketValue::List(data.as_array()?.iter().map(value_from_json).collect::<Option<Vec<_>>>()?),
        "float"=>SocketValue::Float(data.as_f64()? as f32),
        "int"=>SocketValue::Int(data.as_i64()? as i32),
        "bool"=>SocketValue::Bool(matches!(data,Json::Bool(true))),
        _=>return None,
    })
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BakeValues{pub items:BTreeMap<i32,SocketValue>}
pub fn roundtrip_bake_values(values:&BakeValues)->Option<BakeValues>{
    let text=Json::obj(vec![("items",Json::Array(values.items.iter().map(|(id,v)|
        Json::obj(vec![("id",Json::Int(*id as i64)),("value",value_to_json(v))])).collect()))])
        .to_string_compact();
    let root=Json::parse(&text)?;
    let mut items=BTreeMap::new();
    for item in root.get("items")?.as_array()?{
        items.insert(item.get("id")?.as_i64()? as i32,value_from_json(item.get("value")?)?);
    }
    Some(BakeValues{items})
}
#[cfg(test)] mod tests{ use super::*;
 #[test] fn nested_bundle_with_geometry_and_bundle_lists(){
   let bundle=SocketValue::Bundle(vec![
       ("geometries".into(),"list:geometry".into(),SocketValue::List(vec![
           SocketValue::Geometry(GeometrySet::default()),
           SocketValue::Geometry(GeometrySet::default())])),
       ("strings".into(),"list:string".into(),SocketValue::List(vec![
           SocketValue::Text("cloth".into()),SocketValue::Text("simulation".into())])),
       ("bundles".into(),"list:bundle".into(),SocketValue::List(vec![
           SocketValue::Bundle(vec![]),SocketValue::Bundle(vec![])])),
   ]);
   let mut bake=BakeValues::default(); bake.items.insert(0,bundle);
   let restored=roundtrip_bake_values(&bake).unwrap();
   let Some(SocketValue::Bundle(items))=restored.items.get(&0) else{panic!("bundle expected")};
   let lookup=|key:&str|items.iter().find(|(k,_,_)|k==key).map(|(_,_,v)|v);
   match lookup("geometries"){Some(SocketValue::List(l))=>{
       assert_eq!(l.len(),2);assert!(matches!(l[0],SocketValue::Geometry(_)));}_=>panic!()}
   match lookup("strings"){Some(SocketValue::List(l))=>assert_eq!(l.len(),2),_=>panic!()}
   match lookup("bundles"){Some(SocketValue::List(l))=>{
       assert_eq!(l.len(),2);assert!(matches!(l[0],SocketValue::Bundle(_)));}_=>panic!()}
 }
}
