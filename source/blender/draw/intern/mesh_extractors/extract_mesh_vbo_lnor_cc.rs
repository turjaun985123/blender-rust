//! Rust equivalent of upstream `source/blender/draw/intern/mesh_extractors/extract_mesh_vbo_lnor.cc` (write-only conversion).

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/mesh_extractors/extract_mesh_vbo_lnor.cc";
pub const ORIGINAL_LINES: u32 = 281;
pub const STATUS: &str = "written-partial: subdiv normal accumulation/interpolation shaders are CPU stand-ins";

pub type Float3=[f32;3];
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum MeshExtractType{BMesh,Mesh}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum MeshNormalDomain{Point,Face,Corner}
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct PackedNormal{pub xyz:[i32;3],pub w:i32,pub hq:bool}
pub fn convert_normal(n:Float3,use_hq:bool)->PackedNormal{
    let bits=if use_hq{16}else{10};
    let max=((1i32<<(bits-1))-1) as f32;
    PackedNormal{xyz:[0,1,2].map(|i|(n[i].clamp(-1.0,1.0)*max).round() as i32),
        w:0,hq:use_hq}
}
pub fn convert_normals(normals:&[Float3],use_hq:bool,out:&mut [PackedNormal]){
    for (dst,&n) in out.iter_mut().zip(normals){*dst=convert_normal(n,use_hq);}
}
#[derive(Clone,Debug,Default)]
pub struct VertFormat{pub name:String,pub aliases:Vec<String>,pub attr_type:String}
pub fn get_normals_format(use_hq:bool)->VertFormat{
    VertFormat{name:"nor".into(),aliases:vec!["lnor".into(),"vnor".into()],
        attr_type:if use_hq{"SNORM_16_16_16_16"}else{"SNORM_10_10_10_2"}.into()}
}
#[derive(Clone,Debug,Default)]
pub struct VertBuf{pub format:VertFormat,pub values:Vec<PackedNormal>,pub on_device:bool}
#[derive(Clone,Debug,Default)]
pub struct MeshRenderData{
    pub extract_type:Option<MeshExtractType>,
    pub verts_num:usize,pub faces_num:usize,pub corners_num:usize,
    pub loose_indices_num:usize,
    pub normals_domain:Option<MeshNormalDomain>,
    pub use_simplify_normals:bool,
    pub vert_normals:Vec<Float3>,pub vert_normals_true:Vec<Float3>,
    pub face_normals:Vec<Float3>,pub corner_normals:Vec<Float3>,
    pub face_offsets:Vec<i32>,pub corner_verts:Vec<i32>,pub sharp_faces:Vec<bool>,
    pub bm_vert_normals:Vec<Float3>,pub bm_face_normals:Vec<Float3>,
    pub bm_loop_normals:Vec<Float3>,pub bm_free_corner_normals:Vec<Float3>,
    pub bm_free_normal_offset_corner:i32,
    pub bm_faces:Vec<BmFace>,
}
#[derive(Clone,Debug,Default)]
pub struct BmFace{pub corners:Vec<usize>,pub smooth:bool,pub normal:Float3,
                  pub corner_vert_normals:Vec<Float3>}
#[derive(Clone,Debug,Default)]
pub struct SubdivCache{
    pub num_subdiv_loops:usize,pub num_subdiv_verts:usize,pub full_vbo_size:usize,
    pub use_custom_loop_normals:bool,pub coarse_corner_normals:Vec<Float3>,
    pub subdiv_corner_vert:Vec<i32>,pub subdiv_corner_normal:Vec<Float3>,
    pub subdiv_vert_normal:Vec<Float3>,pub subdiv_face_smooth:Vec<bool>,
}

pub fn get_vert_normals(mr:&MeshRenderData)->&[Float3]{
    if mr.use_simplify_normals{&mr.vert_normals_true}else{&mr.vert_normals}}
pub fn extract_corner_normals_mesh(mr:&MeshRenderData,use_hq:bool,out:&mut [PackedNormal]){
    if !mr.corner_normals.is_empty(){
        convert_normals(&mr.corner_normals,use_hq,out);
        return;
    }
    let vert_normals=get_vert_normals(mr);
    for face in 0..mr.faces_num{
        let range=mr.face_offsets[face] as usize..mr.face_offsets[face+1] as usize;
        if mr.sharp_faces.get(face).copied().unwrap_or(false){
            let value=convert_normal(mr.face_normals[face],use_hq);
            for corner in range{out[corner]=value;}
        } else {
            for corner in range{
                out[corner]=convert_normal(
                    vert_normals[mr.corner_verts[corner] as usize],use_hq);
            }
        }
    }
}
pub fn extract_corner_normals_bmesh(mr:&MeshRenderData,use_hq:bool,out:&mut [PackedNormal]){
    if mr.bm_free_normal_offset_corner!=-1{
        convert_normals(&mr.bm_free_corner_normals,use_hq,out);
        return;
    }
    if !mr.bm_loop_normals.is_empty(){
        convert_normals(&mr.bm_loop_normals,use_hq,out);
        return;
    }
    for face in &mr.bm_faces{
        if !face.smooth{
            let value=convert_normal(face.normal,use_hq);
            for &corner in &face.corners{out[corner]=value;}
        } else {
            for (i,&corner) in face.corners.iter().enumerate(){
                out[corner]=convert_normal(face.corner_vert_normals[i],use_hq);
            }
        }
    }
}
pub fn extract_normals(mr:&MeshRenderData,use_hq:bool)->VertBuf{
    let is_mesh=mr.extract_type==Some(MeshExtractType::Mesh);
    let size=mr.corners_num+mr.loose_indices_num;
    let mut vbo=VertBuf{format:get_normals_format(use_hq),
        values:vec![PackedNormal{hq:use_hq,..Default::default()};size],
        on_device:false};
    match mr.normals_domain{
        Some(MeshNormalDomain::Point)=>{
            let mut vert_data=vec![PackedNormal::default();mr.verts_num];
            if is_mesh{convert_normals(get_vert_normals(mr),use_hq,&mut vert_data);}
            else{convert_normals(&mr.bm_vert_normals,use_hq,&mut vert_data);}
            for corner in 0..mr.corners_num{
                vbo.values[corner]=vert_data[mr.corner_verts[corner] as usize];
            }
            vbo.on_device=true;
        }
        Some(MeshNormalDomain::Face)=>{
            let mut face_data=vec![PackedNormal::default();mr.faces_num];
            if is_mesh{convert_normals(&mr.face_normals,use_hq,&mut face_data);}
            else{convert_normals(&mr.bm_face_normals,use_hq,&mut face_data);}
            for face in 0..mr.faces_num{
                let range=mr.face_offsets[face] as usize
                    ..mr.face_offsets[face+1] as usize;
                for corner in range{vbo.values[corner]=face_data[face];}
            }
            vbo.on_device=true;
        }
        Some(MeshNormalDomain::Corner)=>{
            let (corners,_loose)=vbo.values.split_at_mut(mr.corners_num);
            if is_mesh{extract_corner_normals_mesh(mr,use_hq,corners);}
            else{extract_corner_normals_bmesh(mr,use_hq,corners);}
        }
        None=>panic!("normals domain not set"),
    }
    // Loose geometry normals stay zeroed.
    vbo
}
pub fn update_loose_normals(cache:&SubdivCache,lnor:&mut VertBuf){
    for i in cache.num_subdiv_loops..cache.full_vbo_size{
        lnor.values[i]=PackedNormal::default();
    }
}
pub fn extract_normals_subdiv(mr:&MeshRenderData,cache:&SubdivCache,use_hq:bool)->VertBuf{
    let mut lnor=VertBuf{format:get_normals_format(use_hq),
        values:vec![PackedNormal{hq:use_hq,..Default::default()};cache.full_vbo_size],
        on_device:true};
    if cache.num_subdiv_loops==0{
        update_loose_normals(cache,&mut lnor);
        return lnor;
    }
    if cache.use_custom_loop_normals{
        // Compress then interpolate: stand-in maps each subdiv corner to
        // its precomputed interpolated normal.
        for corner in 0..cache.num_subdiv_loops{
            lnor.values[corner]=convert_normal(
                cache.subdiv_corner_normal[corner],use_hq);
        }
        update_loose_normals(cache,&mut lnor);
        return lnor;
    }
    let _=mr;
    for corner in 0..cache.num_subdiv_loops{
        let quad=corner/4;
        let smooth=cache.subdiv_face_smooth.get(quad).copied().unwrap_or(true);
        let normal=if smooth{
            let vert=cache.subdiv_corner_vert[corner] as usize;
            cache.subdiv_vert_normal[vert]
        } else {
            cache.subdiv_corner_normal[corner]
        };
        lnor.values[corner]=convert_normal(normal,use_hq);
    }
    update_loose_normals(cache,&mut lnor);
    lnor
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test] fn point_domain_gather(){
        let mr=MeshRenderData{extract_type:Some(MeshExtractType::Mesh),
            verts_num:2,corners_num:3,corner_verts:vec![0,1,1],
            normals_domain:Some(MeshNormalDomain::Point),
            vert_normals:vec![[1.0,0.0,0.0],[0.0,1.0,0.0]],..Default::default()};
        let vbo=extract_normals(&mr,false);
        assert_eq!(vbo.values[1],vbo.values[2]);
        assert!(vbo.on_device);
    }
    #[test] fn sharp_face_uses_face_normal(){
        let mr=MeshRenderData{extract_type:Some(MeshExtractType::Mesh),
            faces_num:1,corners_num:3,face_offsets:vec![0,3],
            corner_verts:vec![0,1,2],sharp_faces:vec![true],
            face_normals:vec![[0.0,0.0,1.0]],
            vert_normals:vec![[1.0,0.0,0.0];3],
            normals_domain:Some(MeshNormalDomain::Corner),..Default::default()};
        let vbo=extract_normals(&mr,true);
        assert_eq!(vbo.values[0].xyz[2],i16::MAX as i32);
    }
}
