//! Rust equivalent of upstream `source/blender/draw/intern/mesh_extractors/extract_mesh_vbo_attributes.cc` (write-only conversion).

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/mesh_extractors/extract_mesh_vbo_attributes.cc";
pub const ORIGINAL_LINES: u32 = 286;
pub const STATUS: &str = "written-partial: attribute type conversion table and subdiv interpolation are simplified stand-ins";

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum MeshExtractType{BMesh,Mesh}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum AttrDomain{Point,Edge,Face,Corner}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum AttrType{Bool,Int8,Int16,Int32,Float,Float2,Float3,Float4,
                  ColorByte,ColorFloat,Quat,Float4x4,String}
impl AttrType{
    pub fn component_len(&self)->usize{
        match self{AttrType::Float2=>2,AttrType::Float3=>3,
            AttrType::Float4|AttrType::ColorFloat|AttrType::Quat=>4,_=>1}}
    pub fn is_supported(&self)->bool{
        !matches!(self,AttrType::String|AttrType::Float4x4)}
}
#[derive(Clone,Debug,Default)]
pub struct VertFormat{pub name:String,pub aliases:Vec<String>,pub attr_type:Option<AttrType>,
                      pub deinterleaved:bool}
#[derive(Clone,Debug,Default)]
pub struct VertBuf{pub format:VertFormat,pub values:Vec<[f32;4]>,pub on_device:bool}
#[derive(Clone,Debug,Default)]
pub struct MeshRenderData{
    pub extract_type:Option<MeshExtractType>,
    pub verts_num:usize,pub edges_num:usize,pub faces_num:usize,pub corners_num:usize,
    pub corner_verts:Vec<i32>,pub corner_edges:Vec<i32>,pub face_offsets:Vec<i32>,
    pub active_color_name:Option<String>,pub default_color_name:Option<String>,
    pub attributes:Vec<Attribute>,
    pub bm_attributes:Vec<Attribute>,
}
#[derive(Clone,Debug)]
pub struct Attribute{
    pub name:String,pub domain:AttrDomain,pub attr_type:AttrType,
    pub values:Vec<[f32;4]>,pub single:Option<[f32;4]>,
}
#[derive(Clone,Debug,Default)]
pub struct MeshBufferCache{pub corner_verts:Option<Vec<i32>>,pub corner_edges:Option<Vec<i32>>}
#[derive(Clone,Debug,Default)]
pub struct SubdivCache{pub num_subdiv_loops:usize,pub coarse_corners_num:usize,
    pub subdiv_corner_source:Vec<i32>}

pub fn safe_attr_name(name:&str)->String{
    name.chars().map(|c|if c.is_ascii_alphanumeric()||c=='_'{c}else{'_'}).collect()}
pub fn attribute_vbo_format(mr:&MeshRenderData,name:&str,attr_type:AttrType)->VertFormat{
    let mut format=VertFormat{name:format!("a{}",safe_attr_name(name)),
        aliases:Vec::new(),attr_type:Some(attr_type),deinterleaved:true};
    if mr.active_color_name.as_deref()==Some(name){format.aliases.push("ac".into());}
    if mr.default_color_name.as_deref()==Some(name){format.aliases.push("c".into());}
    format
}
pub fn init_format_for_attribute(attr_type:AttrType,name:&str)->VertFormat{
    VertFormat{name:name.to_string(),aliases:Vec::new(),attr_type:Some(attr_type),
               deinterleaved:false}
}
fn vbo_create(format:VertFormat,size:usize)->VertBuf{
    VertBuf{format,values:vec![[0.0;4];size],on_device:false}}
pub fn domain_size(mr:&MeshRenderData,domain:AttrDomain)->usize{
    match domain{AttrDomain::Point=>mr.verts_num,AttrDomain::Edge=>mr.edges_num,
        AttrDomain::Face=>mr.faces_num,AttrDomain::Corner=>mr.corners_num}
}
pub fn copy_to_corners_gpu(mr:&MeshRenderData,_cache:&mut MeshBufferCache,
                           domain:AttrDomain,src:&VertBuf,format:VertFormat)->VertBuf{
    let mut vbo=vbo_create(format,mr.corners_num);
    vbo.on_device=true;
    match domain{
        AttrDomain::Point=>{
            for (corner,&v) in mr.corner_verts.iter().enumerate(){
                vbo.values[corner]=src.values[v as usize];}
        }
        AttrDomain::Edge=>{
            for (corner,&e) in mr.corner_edges.iter().enumerate(){
                vbo.values[corner]=src.values[e as usize];}
        }
        AttrDomain::Face=>{
            for face in 0..mr.faces_num{
                let range=mr.face_offsets[face] as usize..mr.face_offsets[face+1] as usize;
                for corner in range{vbo.values[corner]=src.values[face];}
            }
        }
        AttrDomain::Corner=>unreachable!(),
    }
    vbo
}
fn convert_value(attr_type:AttrType,v:[f32;4])->[f32;4]{
    match attr_type{
        AttrType::ColorByte=>[v[0]/255.0,v[1]/255.0,v[2]/255.0,v[3]/255.0],
        AttrType::Bool=>[if v[0]!=0.0{1.0}else{0.0},0.0,0.0,0.0],
        _=>v,
    }
}
pub fn extract_attribute_data(mr:&MeshRenderData,cache:&mut MeshBufferCache,
                              attr:&Attribute,format:VertFormat)->Option<VertBuf>{
    if !attr.attr_type.is_supported(){return None;}
    if let Some(single)=attr.single{
        let mut vbo=vbo_create(format,mr.corners_num);
        let value=convert_value(attr.attr_type,single);
        for v in &mut vbo.values{*v=value;}
        return Some(vbo);
    }
    let mut src=vbo_create(format.clone(),domain_size(mr,attr.domain));
    for (dst,&value) in src.values.iter_mut().zip(attr.values.iter()){
        *dst=convert_value(attr.attr_type,value);
    }
    if attr.domain==AttrDomain::Corner{return Some(src);}
    Some(copy_to_corners_gpu(mr,cache,attr.domain,&src,format))
}
pub fn extract_attribute(mr:&MeshRenderData,cache:&mut MeshBufferCache,name:&str)
    -> Option<VertBuf>{
    let attr=if mr.extract_type==Some(MeshExtractType::BMesh){
        mr.bm_attributes.iter().find(|a|a.name==name)?
    } else {
        mr.attributes.iter().find(|a|a.name==name)?
    };
    let format=attribute_vbo_format(mr,name,attr.attr_type);
    extract_attribute_data(mr,cache,attr,format)
}
pub fn extract_attribute_subdiv(mr:&MeshRenderData,cache:&mut MeshBufferCache,
                                subdiv:&SubdivCache,name:&str)->Option<VertBuf>{
    assert_eq!(mr.corners_num,subdiv.coarse_corners_num);
    let attr=if mr.extract_type==Some(MeshExtractType::BMesh){
        mr.bm_attributes.iter().find(|a|a.name==name)?
    } else { mr.attributes.iter().find(|a|a.name==name)? };
    let coarse=extract_attribute_data(mr,cache,attr,
        init_format_for_attribute(attr.attr_type,"data"))?;
    let mut vbo=vbo_create(attribute_vbo_format(mr,name,attr.attr_type),
                           subdiv.num_subdiv_loops);
    vbo.on_device=true;
    // Interpolation stand-in: nearest coarse corner per subdiv corner.
    for (i,&src) in subdiv.subdiv_corner_source.iter().enumerate(){
        if src>=0{vbo.values[i]=coarse.values[src as usize];}
    }
    Some(vbo)
}
pub fn extract_attr_viewer(mr:&MeshRenderData,cache:&mut MeshBufferCache)->Option<VertBuf>{
    let format=init_format_for_attribute(AttrType::Float4,"attribute_value");
    if mr.corners_num==0{return Some(vbo_create(format,0));}
    // Edge-domain viewer data is interpolated to corners first upstream.
    let attr=mr.attributes.iter().find(|a|a.name==".viewer")?;
    if attr.domain==AttrDomain::Edge{
        if let Some(corner_attr)=mr.attributes.iter()
            .find(|a|a.name==".viewer" && a.domain==AttrDomain::Corner){
            return extract_attribute_data(mr,cache,corner_attr,format);
        }
    }
    extract_attribute_data(mr,cache,attr,format)
}
#[cfg(test)]
mod tests{
    use super::*;
    fn mr()->MeshRenderData{MeshRenderData{
        extract_type:Some(MeshExtractType::Mesh),
        verts_num:2,faces_num:1,corners_num:3,
        corner_verts:vec![0,1,1],face_offsets:vec![0,3],
        active_color_name:Some("Col".into()),
        attributes:vec![Attribute{name:"Col".into(),domain:AttrDomain::Point,
            attr_type:AttrType::ColorFloat,
            values:vec![[1.0,0.0,0.0,1.0],[0.0,1.0,0.0,1.0]],single:None}],
        ..Default::default()}}
    #[test] fn point_attr_gathered_with_alias(){
        let m=mr(); let mut cache=MeshBufferCache::default();
        let vbo=extract_attribute(&m,&mut cache,"Col").unwrap();
        assert_eq!(vbo.format.aliases,vec!["ac".to_string()]);
        assert_eq!(vbo.values[2],[0.0,1.0,0.0,1.0]);
    }
    #[test] fn missing_attr_none(){
        let m=mr(); let mut cache=MeshBufferCache::default();
        assert!(extract_attribute(&m,&mut cache,"nope").is_none());
    }
    #[test] fn single_fills_corners(){
        let mut m=mr();
        m.attributes[0].single=Some([0.5;4]);
        let mut cache=MeshBufferCache::default();
        let vbo=extract_attribute(&m,&mut cache,"Col").unwrap();
        assert!(vbo.values.iter().all(|v|*v==[0.5;4]));
    }
}
