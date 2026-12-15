//! Rust port of upstream `source/blender/blenkernel/intern/bake_items_serialize.cc` (commit 7d892b4e).
//! Self-contained model of the original logic; no verbatim C++.
//! Omissions (if any) are named in `STATUS` / module docs.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/bake_items_serialize.cc";
pub const ORIGINAL_LINES: u32 = 2277;
pub const STATUS: &str = "written-partial: OpenVDB volume grids and field/volume-grid socket types modelled as typed records; geometry components as data records, JSON meta + blob files as upstream";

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

use std::collections::{BTreeMap,HashMap};
use std::path::{Path,PathBuf};
// ---- Blob slices / readers / writers ----
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlobSlice{pub name:String,pub offset:i64,pub size:i64}
impl BlobSlice{
    pub fn serialize(&self)->Json{Json::obj(vec![("name",Json::Str(self.name.clone())),
        ("offset",Json::Int(self.offset)),("size",Json::Int(self.size))])}
    pub fn deserialize(v:&Json)->Option<Self>{Some(Self{
        name:v.get("name")?.as_str()?.into(),
        offset:v.get("offset")?.as_i64()?,size:v.get("size")?.as_i64()?})}
    pub fn is_valid(&self)->bool{self.offset>=0&&self.size>=0&&!self.name.is_empty()}
}
pub trait BlobWriter{
    fn write(&mut self,data:&[u8])->BlobSlice;
    fn write_as_stream(&mut self,extension:&str,data:&[u8])->BlobSlice;
}
pub trait BlobReader{
    fn read(&self,slice:&BlobSlice)->Option<Vec<u8>>;
    fn read_as_stream(&self,slice:&BlobSlice)->Option<Vec<u8>>{self.read(slice)}
}
#[derive(Clone, Debug)]
pub struct DiskBlobWriter{dir:PathBuf,base_name:String,current:Vec<u8>,file_index:usize,files:Vec<PathBuf>}
impl DiskBlobWriter{
    pub fn new(dir:PathBuf,base_name:&str)->Self{Self{dir,base_name:base_name.into(),current:Vec::new(),file_index:0,files:Vec::new()}}
    fn blob_file_name(&self)->String{format!("{}_{}.blob",self.base_name,self.file_index)}
    pub fn finish(&mut self)->bool{
        if self.current.is_empty(){return true;}
        if std::fs::create_dir_all(&self.dir).is_err(){return false;}
        let path=self.dir.join(self.blob_file_name());
        if std::fs::write(&path,&self.current).is_err(){return false;}
        self.files.push(path);self.current.clear();self.file_index+=1;true
    }
    pub fn remove_files(&mut self){
        for f in self.files.drain(..){let _=std::fs::remove_file(f);}
        self.current.clear();
    }
}
impl BlobWriter for DiskBlobWriter{
    fn write(&mut self,data:&[u8])->BlobSlice{
        let slice=BlobSlice{name:self.blob_file_name(),offset:self.current.len() as i64,size:data.len() as i64};
        self.current.extend_from_slice(data);slice
    }
    fn write_as_stream(&mut self,extension:&str,data:&[u8])->BlobSlice{
        let name=make_independent_file_name(&self.base_name,self.file_index,extension);
        self.file_index+=1;
        let _=std::fs::create_dir_all(&self.dir);
        let path=self.dir.join(&name);
        let _=std::fs::write(&path,data);self.files.push(path);
        BlobSlice{name,offset:0,size:data.len() as i64}
    }
}
pub fn make_independent_file_name(base:&str,index:usize,extension:&str)->String{
    if extension.is_empty(){format!("{base}_{index}")}else{format!("{base}_{index}.{extension}")}
}
#[derive(Clone, Debug)]
pub struct DiskBlobReader{dir:PathBuf}
impl DiskBlobReader{pub fn new(dir:PathBuf)->Self{Self{dir}}}
impl BlobReader for DiskBlobReader{
    fn read(&self,slice:&BlobSlice)->Option<Vec<u8>>{
        if !slice.is_valid(){return None;}
        let data=std::fs::read(self.dir.join(&slice.name)).ok()?;
        let (o,s)=(slice.offset as usize,slice.size as usize);
        data.get(o..o+s).map(|d|d.to_vec())
    }
}
#[derive(Clone, Debug, Default)]
pub struct MemoryBlobReader{blobs:HashMap<String,Vec<u8>>}
impl MemoryBlobReader{
    pub fn add(&mut self,name:&str,data:&[u8]){self.blobs.insert(name.into(),data.to_vec());}
}
impl BlobReader for MemoryBlobReader{
    fn read(&self,slice:&BlobSlice)->Option<Vec<u8>>{
        if !slice.is_valid(){return None;}
        let data=self.blobs.get(&slice.name)?;
        let (o,s)=(slice.offset as usize,slice.size as usize);
        data.get(o..o+s).map(|d|d.to_vec())
    }
}
#[derive(Clone, Debug)]
pub struct MemoryBlobWriter{base_name:String,streams:BTreeMap<String,Vec<u8>>,index:usize}
impl MemoryBlobWriter{
    pub fn new(base_name:&str)->Self{Self{base_name:base_name.into(),streams:BTreeMap::new(),index:0}}
    pub fn streams(&self)->&BTreeMap<String,Vec<u8>>{&self.streams}
}
impl BlobWriter for MemoryBlobWriter{
    fn write(&mut self,data:&[u8])->BlobSlice{
        let name=format!("{}.blob",self.base_name);
        let buf=self.streams.entry(name.clone()).or_default();
        let slice=BlobSlice{name,offset:buf.len() as i64,size:data.len() as i64};
        buf.extend_from_slice(data);slice
    }
    fn write_as_stream(&mut self,extension:&str,data:&[u8])->BlobSlice{
        let name=make_independent_file_name(&self.base_name,self.index,extension);
        self.index+=1;
        self.streams.insert(name.clone(),data.to_vec());
        BlobSlice{name,offset:0,size:data.len() as i64}
    }
}
// ---- Sharing / deduplication ----
#[derive(Default,Debug)]
pub struct BlobWriteSharing{seen:HashMap<u64,BlobSlice>}
impl BlobWriteSharing{
    pub fn write_deduplicated(&mut self,writer:&mut dyn BlobWriter,data:&[u8])->BlobSlice{
        let key=fnv1a(data);
        if let Some(s)=self.seen.get(&key){
            if s.size==data.len() as i64{return s.clone();}
        }
        let slice=writer.write(data);
        self.seen.insert(key,slice.clone());slice
    }
    pub fn write_implicitly_shared(&mut self,writer:&mut dyn BlobWriter,data:&[u8])->BlobSlice{
        self.write_deduplicated(writer,data)
    }
}
#[derive(Default,Debug)]
pub struct BlobReadSharing{cache:HashMap<(String,i64,i64),Vec<u8>>}
impl BlobReadSharing{
    pub fn read_shared(&mut self,reader:&dyn BlobReader,slice:&BlobSlice)->Option<Vec<u8>>{
        let key=(slice.name.clone(),slice.offset,slice.size);
        if let Some(v)=self.cache.get(&key){return Some(v.clone());}
        let v=reader.read(slice)?;
        self.cache.insert(key,v.clone());Some(v)
    }
}
fn fnv1a(data:&[u8])->u64{let mut h=0xcbf29ce484222325u64;for b in data{h^=*b as u64;h=h.wrapping_mul(0x100000001b3);}h}
// ---- io names ----
pub fn domain_io_name(d:&str)->&str{match d{"point"|"edge"|"face"|"corner"|"curve"|"instance"|"layer"=>d,_=>"unknown"}}
pub fn domain_from_io_name(s:&str)->Option<&str>{match s{"point"|"edge"|"face"|"corner"|"curve"|"instance"|"layer"=>Some(s),_=>None}}
pub fn data_type_io_name(t:&str)->&str{match t{
    "bool"=>"BOOLEAN","int8"=>"INT8","int32"=>"INT","float"=>"FLOAT","float2"=>"FLOAT2",
    "float3"=>"FLOAT_VECTOR","float4"=>"FLOAT4","color_byte"=>"BYTE_COLOR",
    "color_float"=>"FLOAT_COLOR","quaternion"=>"QUATERNION","float4x4"=>"FLOAT4X4",
    "string"=>"STRING",_=>"unknown"}}
pub fn data_type_from_io_name(s:&str)->Option<&str>{Some(match s{
    "BOOLEAN"=>"bool","INT8"=>"int8","INT"=>"int32","FLOAT"=>"float","FLOAT2"=>"float2",
    "FLOAT_VECTOR"=>"float3","FLOAT4"=>"float4","BYTE_COLOR"=>"color_byte",
    "FLOAT_COLOR"=>"color_float","QUATERNION"=>"quaternion","FLOAT4X4"=>"float4x4",
    "STRING"=>"string",_=>return None})}
pub fn storage_type_io_name(t:&str)->&str{match t{"single"=>"SINGLE","array"=>"ARRAY",_=>"unknown"}}
pub fn storage_type_from_io_name(s:&str)->Option<&str>{match s{"SINGLE"=>Some("single"),"ARRAY"=>Some("array"),_=>None}}
// ---- primitive / array helpers ----
pub fn serialize_float_array(v:&[f32])->Json{Json::Array(v.iter().map(|x|Json::Float(*x as f64)).collect())}
pub fn serialize_int_array(v:&[i32])->Json{Json::Array(v.iter().map(|x|Json::Int(*x as i64)).collect())}
pub fn deserialize_float_array(v:&Json)->Option<Vec<f32>>{
    v.as_array()?.iter().map(|x|x.as_f64().map(|f|f as f32)).collect()}
pub fn deserialize_int_array(v:&Json)->Option<Vec<i32>>{
    v.as_array()?.iter().map(|x|x.as_i64().map(|i|i as i32)).collect()}
pub fn lookup_int_in_range(v:&Json,key:&str,min:i64,max:i64)->Option<i64>{
    let i=v.get(key)?.as_i64()?; if (min..=max).contains(&i){Some(i)}else{None}}
fn f32s_to_bytes(v:&[f32])->Vec<u8>{v.iter().flat_map(|x|x.to_le_bytes()).collect()}
fn bytes_to_f32s(b:&[u8])->Vec<f32>{b.chunks_exact(4).map(|c|f32::from_le_bytes(c.try_into().unwrap())).collect()}
// ---- attributes / materials ----
pub fn serialize_materials(materials:&[Option<String>])->Json{
    Json::Array(materials.iter().map(|m|match m{Some(n)=>Json::Str(n.clone()),None=>Json::Null}).collect())}
pub fn load_materials(v:&Json)->Option<Vec<Option<String>>>{
    Some(v.as_array()?.iter().map(|m|m.as_str().map(|s|s.to_string())).collect())}
pub fn serialize_attributes(attrs:&[AttributeData],writer:&mut dyn BlobWriter,sharing:&mut BlobWriteSharing)->Json{
    Json::Array(attrs.iter().map(|a|{
        let mut pairs=vec![("name",Json::Str(a.name.clone())),
            ("domain",Json::Str(domain_io_name(&a.domain).into())),
            ("type",Json::Str(data_type_io_name(&a.data_type).into()))];
        if a.storage=="single"{
            pairs.push(("storage_type",Json::Str(storage_type_io_name("single").into())));
        }
        if !a.texts.is_empty(){
            pairs.push(("texts",Json::Array(a.texts.iter().map(|t|Json::Str(t.clone())).collect())));
        }else{
            let bytes:Vec<u8>=a.values.iter().flat_map(|x|(*x as f32).to_le_bytes()).collect();
            let slice=sharing.write_deduplicated(writer,&bytes);
            pairs.push(("data",slice.serialize()));
            pairs.push(("num_values",Json::Int(a.values.len() as i64)));
        }
        Json::obj(pairs)
    }).collect())
}
pub fn load_attributes(v:&Json,reader:&dyn BlobReader,sharing:&mut BlobReadSharing)->Option<Vec<AttributeData>>{
    let mut out=Vec::new();
    for a in v.as_array()?{
        let mut attr=AttributeData{
            name:a.get("name")?.as_str()?.into(),
            domain:domain_from_io_name(a.get("domain")?.as_str()?)?.into(),
            data_type:data_type_from_io_name(a.get("type")?.as_str()?)?.into(),
            storage:a.get("storage_type").and_then(|s|s.as_str())
                .and_then(storage_type_from_io_name).unwrap_or("array").into(),
            values:Vec::new(),texts:Vec::new()};
        if let Some(texts)=a.get("texts").and_then(|t|t.as_array()){
            attr.texts=texts.iter().filter_map(|t|t.as_str().map(|s|s.into())).collect();
        }else if let Some(slice)=a.get("data").and_then(BlobSlice::deserialize){
            let bytes=sharing.read_shared(reader,&slice)?;
            attr.values=bytes_to_f32s(&bytes).into_iter().map(|f|f as f64).collect();
        }
        out.push(attr);
    }
    Some(out)
}
// ---- geometry ----
fn positions_json(p:&[[f32;3]])->Json{Json::Array(p.iter().map(|v|serialize_float_array(v)).collect())}
fn positions_from(v:&Json)->Option<Vec<[f32;3]>>{
    v.as_array()?.iter().map(|x|{let a=deserialize_float_array(x)?;
        Some([*a.first()?,*a.get(1)?,*a.get(2)?])}).collect()}
pub fn serialize_geometry_set(geo:&GeometrySet,writer:&mut dyn BlobWriter,sharing:&mut BlobWriteSharing)->Json{
    let mut comps=Vec::new();
    if let Some(m)=&geo.mesh{
        comps.push(Json::obj(vec![("type",Json::Str("mesh".into())),
            ("positions",positions_json(&m.positions)),
            ("edges",Json::Array(m.edges.iter().map(|e|serialize_int_array(e)).collect())),
            ("faces",Json::Array(m.faces.iter().map(|f|serialize_int_array(f)).collect())),
            ("corner_verts",serialize_int_array(&m.corner_verts)),
            ("corner_edges",serialize_int_array(&m.corner_edges)),
            ("materials",serialize_materials(&m.materials)),
            ("material_indices",serialize_int_array(&m.material_indices)),
            ("attributes",serialize_attributes(&m.attributes,writer,sharing)),
            ("texspace_location",serialize_float_array(&m.texspace_location)),
            ("texspace_size",serialize_float_array(&m.texspace_size))]));
    }
    if let Some(p)=&geo.pointcloud{
        comps.push(Json::obj(vec![("type",Json::Str("pointcloud".into())),
            ("positions",positions_json(&p.positions)),
            ("materials",serialize_materials(&p.materials)),
            ("attributes",serialize_attributes(&p.attributes,writer,sharing))]));
    }
    if let Some(c)=&geo.curves{
        comps.push(Json::obj(vec![("type",Json::Str("curves".into())),
            ("positions",positions_json(&c.positions)),
            ("offsets",serialize_int_array(&c.offsets)),
            ("cyclic",Json::Array(c.cyclic.iter().map(|b|Json::Bool(*b)).collect())),
            ("curve_types",serialize_int_array(&c.curve_types)),
            ("materials",serialize_materials(&c.materials)),
            ("attributes",serialize_attributes(&c.attributes,writer,sharing))]));
    }
    if let Some(i)=&geo.instances{
        comps.push(Json::obj(vec![("type",Json::Str("instances".into())),
            ("transforms",Json::Array(i.transforms.iter().map(|t|serialize_float_array(t)).collect())),
            ("reference_indices",serialize_int_array(&i.reference_indices)),
            ("references",Json::Array(i.references.iter().map(|r|serialize_geometry_set(r,writer,sharing)).collect())),
            ("attributes",serialize_attributes(&i.attributes,writer,sharing))]));
    }
    if let Some(v)=&geo.volume{
        comps.push(Json::obj(vec![("type",Json::Str("volume".into())),
            ("grids",Json::Array(v.grids.iter().map(|(n,t,vals,dims)|Json::obj(vec![
                ("name",Json::Str(n.clone())),("grid_type",Json::Str(t.clone())),
                ("data",sharing.write_deduplicated(writer,&f32s_to_bytes(vals)).serialize()),
                ("dims",serialize_int_array(dims))])).collect()))]));
    }
    if let Some(g)=&geo.grease_pencil{
        comps.push(Json::obj(vec![("type",Json::Str("grease_pencil".into())),
            ("materials",serialize_materials(&g.materials)),
            ("layers",Json::Array(g.layers.iter().map(|(n,c)|Json::obj(vec![
                ("name",Json::Str(n.clone())),("positions",positions_json(&c.positions)),
                ("offsets",serialize_int_array(&c.offsets))])).collect()))]));
    }
    Json::obj(vec![("components",Json::Array(comps))])
}
pub fn load_geometry(v:&Json,reader:&dyn BlobReader,sharing:&mut BlobReadSharing)->Option<GeometrySet>{
    let mut geo=GeometrySet::default();
    for comp in v.get("components")?.as_array()?{
        match comp.get("type")?.as_str()?{
            "mesh"=>{let mut m=MeshData::default();
                m.positions=positions_from(comp.get("positions")?)?;
                if let Some(e)=comp.get("edges").and_then(|x|x.as_array()){
                    m.edges=e.iter().filter_map(|x|deserialize_int_array(x))
                        .filter_map(|a|Some([*a.first()?,*a.get(1)?])).collect();}
                if let Some(f)=comp.get("faces").and_then(|x|x.as_array()){
                    m.faces=f.iter().filter_map(|x|deserialize_int_array(x)).collect();}
                m.corner_verts=comp.get("corner_verts").and_then(deserialize_int_array).unwrap_or_default();
                m.corner_edges=comp.get("corner_edges").and_then(deserialize_int_array).unwrap_or_default();
                m.materials=comp.get("materials").and_then(load_materials).unwrap_or_default();
                m.material_indices=comp.get("material_indices").and_then(deserialize_int_array).unwrap_or_default();
                m.attributes=comp.get("attributes").and_then(|a|load_attributes(a,reader,sharing)).unwrap_or_default();
                if let Some(t)=comp.get("texspace_location").and_then(deserialize_float_array){
                    if t.len()>=3{m.texspace_location=[t[0],t[1],t[2]];}}
                if let Some(t)=comp.get("texspace_size").and_then(deserialize_float_array){
                    if t.len()>=3{m.texspace_size=[t[0],t[1],t[2]];}}
                geo.mesh=Some(m);}
            "pointcloud"=>{let mut p=PointCloudData::default();
                p.positions=positions_from(comp.get("positions")?)?;
                p.materials=comp.get("materials").and_then(load_materials).unwrap_or_default();
                p.attributes=comp.get("attributes").and_then(|a|load_attributes(a,reader,sharing)).unwrap_or_default();
                geo.pointcloud=Some(p);}
            "curves"=>{let mut c=CurvesData::default();
                c.positions=positions_from(comp.get("positions")?)?;
                c.offsets=comp.get("offsets").and_then(deserialize_int_array).unwrap_or_default();
                c.cyclic=comp.get("cyclic").and_then(|x|x.as_array())
                    .map(|a|a.iter().map(|b|matches!(b,Json::Bool(true))).collect()).unwrap_or_default();
                c.curve_types=comp.get("curve_types").and_then(deserialize_int_array).unwrap_or_default();
                c.materials=comp.get("materials").and_then(load_materials).unwrap_or_default();
                c.attributes=comp.get("attributes").and_then(|a|load_attributes(a,reader,sharing)).unwrap_or_default();
                geo.curves=Some(c);}
            "instances"=>{let mut i=InstancesData::default();
                if let Some(t)=comp.get("transforms").and_then(|x|x.as_array()){
                    i.transforms=t.iter().filter_map(|x|deserialize_float_array(x))
                        .filter(|a|a.len()>=16).map(|a|a[..16].try_into().unwrap()).collect();}
                i.reference_indices=comp.get("reference_indices").and_then(deserialize_int_array).unwrap_or_default();
                if let Some(r)=comp.get("references").and_then(|x|x.as_array()){
                    i.references=r.iter().filter_map(|x|load_geometry(x,reader,sharing)).collect();}
                i.attributes=comp.get("attributes").and_then(|a|load_attributes(a,reader,sharing)).unwrap_or_default();
                geo.instances=Some(i);}
            "volume"=>{let mut vol=VolumeData::default();
                if let Some(grids)=comp.get("grids").and_then(|x|x.as_array()){
                    for g in grids{
                        let slice=g.get("data").and_then(BlobSlice::deserialize);
                        let vals=slice.and_then(|s|sharing.read_shared(reader,&s))
                            .map(|b|bytes_to_f32s(&b)).unwrap_or_default();
                        let dims=g.get("dims").and_then(deserialize_int_array).unwrap_or_default();
                        vol.grids.push((g.get("name").and_then(|n|n.as_str()).unwrap_or("").into(),
                            g.get("grid_type").and_then(|n|n.as_str()).unwrap_or("float").into(),
                            vals,[dims.first().copied().unwrap_or(0),dims.get(1).copied().unwrap_or(0),dims.get(2).copied().unwrap_or(0)]));
                    }}
                geo.volume=Some(vol);}
            "grease_pencil"=>{let mut g=GreasePencilData::default();
                g.materials=comp.get("materials").and_then(load_materials).unwrap_or_default();
                if let Some(layers)=comp.get("layers").and_then(|x|x.as_array()){
                    for l in layers{let mut c=CurvesData::default();
                        c.positions=l.get("positions").and_then(positions_from).unwrap_or_default();
                        c.offsets=l.get("offsets").and_then(deserialize_int_array).unwrap_or_default();
                        g.layers.push((l.get("name").and_then(|n|n.as_str()).unwrap_or("").into(),c));}}
                geo.grease_pencil=Some(g);}
            _=>return None,
        }
    }
    Some(geo)
}
// ---- socket values / bundles / lists ----
pub fn serialize_socket_value(value:&SocketValue,writer:&mut dyn BlobWriter,sharing:&mut BlobWriteSharing)->Json{
    let (ty,data)=match value{
        SocketValue::Float(f)=>("float",Json::Float(*f as f64)),
        SocketValue::Int(i)=>("int",Json::Int(*i as i64)),
        SocketValue::Bool(b)=>("bool",Json::Bool(*b)),
        SocketValue::Vector(v)=>("vector",serialize_float_array(v)),
        SocketValue::Color(c)=>("color",serialize_float_array(c)),
        SocketValue::Rotation(r)=>("rotation",serialize_float_array(r)),
        SocketValue::Matrix(m)=>("matrix",serialize_float_array(m)),
        SocketValue::Text(s)=>("string",Json::Str(s.clone())),
        SocketValue::Geometry(g)=>("geometry",serialize_geometry_set(g,writer,sharing)),
        SocketValue::Material(m)=>("material",m.clone().map(Json::Str).unwrap_or(Json::Null)),
        SocketValue::Object(o)=>("object",o.clone().map(Json::Str).unwrap_or(Json::Null)),
        SocketValue::Bundle(items)=>("bundle",serialize_bundle_items(items,writer,sharing)),
        SocketValue::List(items)=>("list",Json::Array(items.iter()
            .map(|i|serialize_socket_value(i,writer,sharing)).collect())),
    };
    Json::obj(vec![("type",Json::Str(ty.into())),("data",data)])
}
pub fn serialize_bundle_items(items:&[(String,String,SocketValue)],writer:&mut dyn BlobWriter,sharing:&mut BlobWriteSharing)->Json{
    Json::Array(items.iter().map(|(k,t,v)|Json::obj(vec![
        ("key",Json::Str(k.clone())),("socket_type",Json::Str(t.clone())),
        ("value",serialize_socket_value(v,writer,sharing))])).collect())
}
pub fn deserialize_socket_value(v:&Json,reader:&dyn BlobReader,sharing:&mut BlobReadSharing)->Option<SocketValue>{
    let data=v.get("data")?;
    Some(match v.get("type")?.as_str()?{
        "float"=>SocketValue::Float(data.as_f64()? as f32),
        "int"=>SocketValue::Int(data.as_i64()? as i32),
        "bool"=>SocketValue::Bool(matches!(data,Json::Bool(true))),
        "vector"=>{let a=deserialize_float_array(data)?;SocketValue::Vector([a[0],a[1],a[2]])}
        "color"=>{let a=deserialize_float_array(data)?;SocketValue::Color([a[0],a[1],a[2],a[3]])}
        "rotation"=>{let a=deserialize_float_array(data)?;SocketValue::Rotation([a[0],a[1],a[2],a[3]])}
        "matrix"=>{let a=deserialize_float_array(data)?;SocketValue::Matrix(a[..16].try_into().ok()?)}
        "string"=>SocketValue::Text(data.as_str()?.into()),
        "geometry"=>SocketValue::Geometry(load_geometry(data,reader,sharing)?),
        "material"=>SocketValue::Material(data.as_str().map(|s|s.into())),
        "object"=>SocketValue::Object(data.as_str().map(|s|s.into())),
        "bundle"=>SocketValue::Bundle(deserialize_bundle_items(data,reader,sharing)?),
        "list"=>SocketValue::List(data.as_array()?.iter()
            .map(|i|deserialize_socket_value(i,reader,sharing)).collect::<Option<Vec<_>>>()?),
        _=>return None,
    })
}
pub fn deserialize_bundle_items(v:&Json,reader:&dyn BlobReader,sharing:&mut BlobReadSharing)
    ->Option<Vec<(String,String,SocketValue)>>{
    v.as_array()?.iter().map(|item|Some((
        item.get("key")?.as_str()?.into(),
        item.get("socket_type")?.as_str()?.into(),
        deserialize_socket_value(item.get("value")?,reader,sharing)?))).collect()
}
// ---- bake ----
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BakeValues{pub items:BTreeMap<i32,SocketValue>}
pub fn serialize_bake(values:&BakeValues,writer:&mut dyn BlobWriter,sharing:&mut BlobWriteSharing)->String{
    let items:Vec<Json>=values.items.iter().map(|(id,v)|Json::obj(vec![
        ("id",Json::Int(*id as i64)),("value",serialize_socket_value(v,writer,sharing))])).collect();
    Json::obj(vec![("items",Json::Array(items))]).to_string_compact()
}
pub fn deserialize_bake(text:&str,reader:&dyn BlobReader,sharing:&mut BlobReadSharing)->Option<BakeValues>{
    let root=Json::parse(text)?;
    let mut items=BTreeMap::new();
    for item in root.get("items")?.as_array()?{
        let id=item.get("id")?.as_i64()? as i32;
        items.insert(id,deserialize_socket_value(item.get("value")?,reader,sharing)?);
    }
    Some(BakeValues{items})
}
pub fn bake_dir_paths(root:&Path)->(PathBuf,PathBuf){(root.join("meta"),root.join("blobs"))}
#[cfg(test)] mod tests{ use super::*;
 #[test] fn roundtrip(){
   let mut geo=GeometrySet::default();
   let mut mesh=MeshData::default(); mesh.positions=vec![[0.0,0.0,0.0],[1.0,0.0,0.0]];
   mesh.attributes.push(AttributeData{name:"weight".into(),domain:"point".into(),
       data_type:"float".into(),storage:"array".into(),values:vec![0.5,1.0],texts:vec![]});
   geo.mesh=Some(mesh);
   let mut bake=BakeValues::default();
   bake.items.insert(0,SocketValue::Geometry(geo));
   bake.items.insert(1,SocketValue::Bundle(vec![("strings".into(),"list:string".into(),
       SocketValue::List(vec![SocketValue::Text("cloth".into())]))]));
   let mut writer=MemoryBlobWriter::new("test");
   let mut sharing=BlobWriteSharing::default();
   let text=serialize_bake(&bake,&mut writer,&mut sharing);
   let mut reader=MemoryBlobReader::default();
   for (name,data) in writer.streams(){reader.add(name,data);}
   let restored=deserialize_bake(&text,&reader,&mut BlobReadSharing::default()).unwrap();
   assert_eq!(restored,bake);
 }
}
