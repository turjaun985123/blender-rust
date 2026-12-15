// Rust equivalent of upstream `source/blender/draw/intern/mesh_extractors/extract_mesh_vbo_fdots_uv.cc` (write-only conversion).

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/mesh_extractors/extract_mesh_vbo_fdots_uv.cc";
pub const ORIGINAL_LINES: u32 = 88;
pub const STATUS: &str = "written";

pub type Float2=[f32;2];
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum MeshExtractType{BMesh,Mesh}
#[derive(Clone,Debug,Default)]
pub struct VertBuf{pub name:String,pub aliases:Vec<String>,pub values:Vec<Float2>}
#[derive(Clone,Debug,Default)]
pub struct MeshRenderData{
    pub extract_type:Option<MeshExtractType>,pub faces_num:usize,
    pub face_offsets:Vec<i32>,pub corner_verts:Vec<i32>,
    pub uv_map:Vec<Float2>,pub face_uv_average:Vec<Float2>,
    pub use_subsurf_fdots:bool,pub facedot_tags:Vec<bool>,
    pub bm_faces:Vec<Vec<usize>>,pub bm_corner_uv:Vec<Float2>,
}
pub fn extract_face_dots_uv_mesh(mr:&MeshRenderData,out:&mut [Float2]){
    if mr.use_subsurf_fdots{
        for face in 0..mr.faces_num{
            let mut range=mr.face_offsets[face] as usize..mr.face_offsets[face+1] as usize;
            let found=range.find(|&c|mr.facedot_tags
                .get(mr.corner_verts[c] as usize).copied().unwrap_or(false));
            out[face]=match found{Some(c)=>mr.uv_map[c],None=>[0.0;2]};
        }
    } else {
        // Face-domain attribute materialization (averaged upstream).
        out[..mr.faces_num].copy_from_slice(&mr.face_uv_average[..mr.faces_num]);
    }
}
pub fn extract_face_dots_uv_bmesh(mr:&MeshRenderData,out:&mut [Float2]){
    for (face,corners) in mr.bm_faces.iter().enumerate(){
        let mut sum=[0.0;2];
        for &corner in corners{
            sum[0]+=mr.bm_corner_uv[corner][0];
            sum[1]+=mr.bm_corner_uv[corner][1];
        }
        out[face]=[sum[0]/corners.len() as f32,sum[1]/corners.len() as f32];
    }
}
pub fn extract_face_dots_uv(mr:&MeshRenderData)->VertBuf{
    let mut vbo=VertBuf{name:"u".into(),
        aliases:vec!["au".into(),"pos".into()],
        values:vec![[0.0;2];mr.faces_num]};
    if mr.extract_type==Some(MeshExtractType::Mesh){
        extract_face_dots_uv_mesh(mr,&mut vbo.values);
    } else {
        extract_face_dots_uv_bmesh(mr,&mut vbo.values);
    }
    vbo
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test] fn bmesh_average(){
        let mr=MeshRenderData{extract_type:Some(MeshExtractType::BMesh),faces_num:1,
            bm_faces:vec![vec![0,1,2]],
            bm_corner_uv:vec![[0.0,0.0],[1.0,0.0],[0.5,1.0]],..Default::default()};
        let v=extract_face_dots_uv(&mr).values[0];
        assert!((v[0]-0.5).abs()<1e-6 && (v[1]-1.0/3.0).abs()<1e-6);
    }
    #[test] fn aliases(){
        let mr=MeshRenderData::default();
        assert_eq!(extract_face_dots_uv(&mr).aliases,vec!["au".to_string(),"pos".into()]);
    }
}
