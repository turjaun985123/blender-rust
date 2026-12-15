//! Rust equivalent of upstream `source/blender/draw/intern/mesh_extractors/extract_mesh_vbo_uv.cc` (write-only conversion).

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/mesh_extractors/extract_mesh_vbo_uv.cc";
pub const ORIGINAL_LINES: u32 = 178;
pub const STATUS: &str = "written-partial: subdiv UV extraction shader is a CPU stand-in";

pub const MAX_MTFACE:usize=8;
pub type Float2=[f32;2];
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum MeshExtractType{BMesh,Mesh}
#[derive(Clone,Debug,Default)]
pub struct VertFormat{pub attrs:Vec<(String,String,Vec<String>)>,pub deinterleaved:bool}
#[derive(Clone,Debug,Default)]
pub struct VertBuf{pub format:VertFormat,pub values:Vec<Float2>,pub on_device:bool}
#[derive(Clone,Debug,Default)]
pub struct MeshData{
    pub active_or_default_uv_name:String,pub default_uv_name:String,
    pub active_uv_name:String,pub stencil_uv_name:String,
    pub uv_maps:Vec<(String,Vec<Float2>)>,
    pub all_corner_float2_attrs:Vec<String>,
}
#[derive(Clone,Debug,Default)]
pub struct MeshRenderData{
    pub extract_type:Option<MeshExtractType>,pub corners_num:usize,
    pub is_edit_mode:bool,pub has_bmesh:bool,pub mesh:MeshData,
    pub bm_faces:Vec<Vec<usize>>,pub bm_totloop:usize,
    pub bm_uv_maps:Vec<(String,Vec<Float2>)>,
}
#[derive(Clone,Debug,Default)]
pub struct MeshBatchCache{pub uv_layers:Vec<String>,pub edit_uv:bool}
#[derive(Clone,Debug,Default)]
pub struct SubdivCache{pub num_subdiv_loops:usize,pub mesh:MeshData,
    pub subdiv_uvs:Vec<(String,Vec<Float2>)>}

pub fn safe_attr_name(name:&str)->String{
    name.chars().map(|c|if c.is_ascii_alphanumeric()||c=='_'{c}else{'_'}).collect()}
pub fn attribute_name_is_anonymous(name:&str)->bool{name.starts_with('.')}
pub fn mesh_extract_uv_format_init(format:&mut VertFormat,cache:&MeshBatchCache,
                                   mesh:&MeshData,is_edit_mode_uv:bool)->Vec<String>{
    format.deinterleaved=true;
    let mut uv_layers:Vec<String>=Vec::new();
    for name in cache.uv_layers.iter().take(MAX_MTFACE){
        if !uv_layers.contains(name){uv_layers.push(name.clone());}
    }
    if is_edit_mode_uv && cache.edit_uv
        && !attribute_name_is_anonymous(&mesh.default_uv_name)
        && !mesh.default_uv_name.is_empty()
        && !uv_layers.contains(&mesh.default_uv_name){
        uv_layers.push(mesh.default_uv_name.clone());
    }
    let stencil_name=if mesh.stencil_uv_name.is_empty(){
        mesh.active_uv_name.clone()}else{mesh.stencil_uv_name.clone()};
    for name in &uv_layers{
        let mut aliases=Vec::new();
        if *name==mesh.default_uv_name{aliases.push("a".into());}
        if *name==mesh.active_or_default_uv_name{
            aliases.push("au".into());
            aliases.push("pos".into());
        }
        if *name==stencil_name{aliases.push("mu".into());}
        format.attrs.push((format!("a{}",safe_attr_name(name)),
            "SFLOAT_32_32".into(),aliases));
    }
    if format.attrs.is_empty(){
        format.attrs.push(("dummy".into(),"SFLOAT_32_32".into(),Vec::new()));
    }
    uv_layers
}
pub fn extract_uv_maps(mr:&MeshRenderData,cache:&MeshBatchCache)->VertBuf{
    let mut format=VertFormat::default();
    let is_edit_uv=mr.extract_type==Some(MeshExtractType::BMesh)
        || (mr.is_edit_mode && !mr.has_bmesh);
    let uv_layers=mesh_extract_uv_format_init(&mut format,cache,&mr.mesh,is_edit_uv);
    let v_len=if uv_layers.is_empty(){1}else{mr.corners_num};
    let mut vbo=VertBuf{format,
        values:vec![[0.0;2];v_len*uv_layers.len().max(1)],on_device:false};
    if mr.extract_type==Some(MeshExtractType::BMesh){
        for (i,name) in uv_layers.iter().enumerate(){
            if let Some((_,data))=mr.bm_uv_maps.iter().find(|(n,_)|n==name){
                for face in &mr.bm_faces{
                    for &corner in face{
                        vbo.values[i*mr.bm_totloop+corner]=data[corner];
                    }
                }
            }
        }
    } else {
        for (i,name) in uv_layers.iter().enumerate(){
            let dst=&mut vbo.values[i*mr.corners_num..(i+1)*mr.corners_num];
            if let Some((_,data))=mr.mesh.uv_maps.iter().find(|(n,_)|n==name){
                dst.copy_from_slice(&data[..mr.corners_num]);
            } else {
                dst.fill([0.0;2]);
            }
        }
    }
    vbo
}
pub fn all_uv_map_attributes(mesh:&MeshData)->Vec<String>{
    mesh.all_corner_float2_attrs.clone()}
pub fn extract_uv_maps_subdiv(cache:&SubdivCache,batch:&MeshBatchCache)->VertBuf{
    let mut format=VertFormat::default();
    let uv_layers=mesh_extract_uv_format_init(&mut format,batch,&cache.mesh,false);
    let v_len=if uv_layers.is_empty(){1}else{cache.num_subdiv_loops};
    let mut vbo=VertBuf{format,
        values:vec![[0.0;2];v_len*uv_layers.len().max(1)],on_device:true};
    if uv_layers.is_empty(){return vbo;}
    let all_uv_maps=all_uv_map_attributes(&cache.mesh);
    for (pack_index,name) in uv_layers.iter().enumerate(){
        if !all_uv_maps.contains(name){continue;}
        if let Some((_,data))=cache.subdiv_uvs.iter().find(|(n,_)|n==name){
            let offset=cache.num_subdiv_loops*pack_index;
            vbo.values[offset..offset+cache.num_subdiv_loops]
                .copy_from_slice(&data[..cache.num_subdiv_loops]);
        }
    }
    vbo
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test] fn aliases_and_data(){
        let mr=MeshRenderData{extract_type:Some(MeshExtractType::Mesh),corners_num:2,
            mesh:MeshData{active_or_default_uv_name:"UVMap".into(),
                default_uv_name:"UVMap".into(),active_uv_name:"UVMap".into(),
                uv_maps:vec![("UVMap".into(),vec![[0.0,0.0],[1.0,1.0]])],
                ..Default::default()},..Default::default()};
        let cache=MeshBatchCache{uv_layers:vec!["UVMap".into()],edit_uv:false};
        let vbo=extract_uv_maps(&mr,&cache);
        assert_eq!(vbo.format.attrs[0].2,vec!["a".to_string(),"au".into(),"pos".into(),"mu".into()]);
        assert_eq!(vbo.values[1],[1.0,1.0]);
    }
    #[test] fn dummy_when_empty(){
        let mr=MeshRenderData{extract_type:Some(MeshExtractType::Mesh),corners_num:4,
            ..Default::default()};
        let vbo=extract_uv_maps(&mr,&MeshBatchCache::default());
        assert_eq!(vbo.format.attrs[0].0,"dummy");
        assert_eq!(vbo.values.len(),1);
    }
}
