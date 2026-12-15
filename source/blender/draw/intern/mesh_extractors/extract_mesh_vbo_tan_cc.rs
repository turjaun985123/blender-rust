//! Rust equivalent of upstream `source/blender/draw/intern/mesh_extractors/extract_mesh_vbo_tan.cc` (write-only conversion).

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/mesh_extractors/extract_mesh_vbo_tan.cc";
pub const ORIGINAL_LINES: u32 = 240;
pub const STATUS: &str = "written-partial: tangent calculation kernels are caller-supplied stand-ins";

pub const MAX_MTFACE:usize=8;
pub type Float4=[f32;4];
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum MeshExtractType{BMesh,Mesh}
#[derive(Clone,Debug,Default)]
pub struct VertFormat{pub attrs:Vec<(String,String,Vec<String>)>,pub deinterleaved:bool}
impl VertFormat{
    pub fn attr_len(&self)->usize{self.attrs.len()}
}
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct PackedTangent{pub xyz:[i32;3],pub w:i32,pub hq:bool}
#[derive(Clone,Debug,Default)]
pub struct VertBuf{pub format:VertFormat,pub values:Vec<PackedTangent>,
                   pub float_values:Vec<Float4>,pub on_device:bool}
#[derive(Clone,Debug,Default)]
pub struct MeshRenderData{
    pub extract_type:Option<MeshExtractType>,pub corners_num:usize,
    pub active_uv_name:String,pub default_uv_name:String,
    /// Caller-computed tangents per UV layer name, plus orco tangents.
    pub uv_tangents:Vec<(String,Vec<Float4>)>,
    pub orco_tangents:Vec<Float4>,
}
#[derive(Clone,Debug,Default)]
pub struct MeshBatchCache{pub tan_layers:Vec<String>,pub tan_orco:bool}
#[derive(Clone,Debug,Default)]
pub struct SubdivCache{pub num_subdiv_loops:usize,
    pub subdiv_corner_source:Vec<i32>}

pub fn safe_attr_name(name:&str)->String{
    name.chars().map(|c|if c.is_ascii_alphanumeric()||c=='_'{c}else{'_'}).collect()}
pub fn extract_tan_init_common(mr:&MeshRenderData,cache:&MeshBatchCache,
                               format:&mut VertFormat,gpu_attr_type:&str)
    -> Vec<Vec<Float4>>{
    format.deinterleaved=true;
    let mut tan_layers=cache.tan_layers.clone();
    let mut use_orco_tan=cache.tan_orco;
    if tan_layers.is_empty() && use_orco_tan && !mr.default_uv_name.is_empty(){
        tan_layers.push(mr.default_uv_name.clone());
        use_orco_tan=false;
    }
    if use_orco_tan{
        format.attrs.push((format!("t{}",safe_attr_name("orco")),
            gpu_attr_type.into(),vec!["t".into(),"at".into()]));
        return vec![mr.orco_tangents.clone()];
    }
    let mut uv_names=Vec::new();
    for name in tan_layers.iter().take(MAX_MTFACE){
        let mut aliases=Vec::new();
        if *name==mr.default_uv_name{aliases.push("t".into());}
        if *name==mr.active_uv_name{aliases.push("at".into());}
        format.attrs.push((format!("t{}",safe_attr_name(name)),
            gpu_attr_type.into(),aliases));
        uv_names.push(name.clone());
    }
    if uv_names.is_empty(){
        format.attrs.push(("dummy".into(),"SFLOAT_32".into(),Vec::new()));
        return Vec::new();
    }
    let results:Vec<Vec<Float4>>=uv_names.iter().map(|name|{
        mr.uv_tangents.iter().find(|(n,_)|n==name)
            .map(|(_,v)|v.clone()).unwrap_or_default()
    }).collect();
    if format.attr_len()==0{
        format.attrs.push(("dummy".into(),"SFLOAT_32".into(),Vec::new()));
    }
    results
}
fn pack_tangent(v:Float4,use_hq:bool)->PackedTangent{
    let bits=if use_hq{16}else{10};
    let max=((1i32<<(bits-1))-1) as f32;
    PackedTangent{
        xyz:[0,1,2].map(|i|(v[i].clamp(-1.0,1.0)*max).round() as i32),
        w:if use_hq{
            if v[3]>0.0{i16::MAX as i32}else{i16::MIN as i32}
        } else if v[3]>0.0{1}else{-2},
        hq:use_hq,
    }
}
pub fn extract_tangents(mr:&MeshRenderData,cache:&MeshBatchCache,use_hq:bool)->VertBuf{
    let gpu_attr_type=if use_hq{"SNORM_16_16_16_16"}else{"SNORM_10_10_10_2"};
    let mut format=VertFormat::default();
    let tangents=extract_tan_init_common(mr,cache,&mut format,gpu_attr_type);
    let mut values=Vec::with_capacity(tangents.len()*mr.corners_num);
    for layer in &tangents{
        for corner in 0..mr.corners_num{
            values.push(pack_tangent(layer[corner],use_hq));
        }
    }
    VertBuf{format,values,float_values:Vec::new(),on_device:false}
}
pub fn get_coarse_tan_format()->(String,String){("tan".into(),"SFLOAT_32_32_32_32".into())}
pub fn extract_tangents_subdiv(mr:&MeshRenderData,subdiv:&SubdivCache,
                               cache:&MeshBatchCache)->VertBuf{
    let mut format=VertFormat::default();
    let tangents=extract_tan_init_common(mr,cache,&mut format,"SFLOAT_32_32_32_32");
    let mut float_values=vec![[0.0;4];tangents.len()*subdiv.num_subdiv_loops];
    for (layer_index,layer) in tangents.iter().enumerate(){
        let dst_offset=subdiv.num_subdiv_loops*layer_index;
        for i in 0..subdiv.num_subdiv_loops{
            let src=subdiv.subdiv_corner_source.get(i).copied().unwrap_or(-1);
            if src>=0{
                let mut value=layer[src as usize];
                value[3]=if value[3]>0.0{1.0}else{-1.0};
                float_values[dst_offset+i]=value;
            }
        }
    }
    VertBuf{format,values:Vec::new(),float_values,on_device:true}
}
#[cfg(test)]
mod tests{
    use super::*;
    fn mr()->MeshRenderData{MeshRenderData{
        extract_type:Some(MeshExtractType::Mesh),corners_num:2,
        active_uv_name:"UVMap".into(),default_uv_name:"UVMap".into(),
        uv_tangents:vec![("UVMap".into(),vec![[1.0,0.0,0.0,1.0],[0.0,1.0,0.0,-1.0]])],
        ..Default::default()}}
    #[test] fn packed_sign(){
        let cache=MeshBatchCache{tan_layers:vec!["UVMap".into()],tan_orco:false};
        let vbo=extract_tangents(&mr(),&cache,false);
        assert_eq!(vbo.values[0].w,1);
        assert_eq!(vbo.values[1].w,-2);
        assert_eq!(vbo.format.attrs[0].2,vec!["t".to_string(),"at".into()]);
    }
    #[test] fn orco_fallback_to_default_uv(){
        let cache=MeshBatchCache{tan_layers:vec![],tan_orco:true};
        let vbo=extract_tangents(&mr(),&cache,true);
        assert_eq!(vbo.format.attrs[0].0,"tUVMap");
    }
    #[test] fn dummy_when_no_layers(){
        let mut m=mr(); m.default_uv_name.clear();
        let cache=MeshBatchCache::default();
        let vbo=extract_tangents(&m,&cache,false);
        assert_eq!(vbo.format.attrs[0].0,"dummy");
        assert!(vbo.values.is_empty());
    }
}
