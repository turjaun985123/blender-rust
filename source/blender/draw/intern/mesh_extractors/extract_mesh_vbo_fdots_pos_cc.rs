//! Rust equivalent of upstream `source/blender/draw/intern/mesh_extractors/extract_mesh_vbo_fdots_pos.cc` (write-only conversion).

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/mesh_extractors/extract_mesh_vbo_fdots_pos.cc";
pub const ORIGINAL_LINES: u32 = 108;
pub const STATUS: &str = "written-partial: subdiv face-dot buffer build on device is a CPU stand-in";

pub type Float3=[f32;3];
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum MeshExtractType{BMesh,Mesh}
#[derive(Clone,Debug,Default)]
pub struct VertBuf{pub name:String,pub attr_type:String,pub values:Vec<Float3>,
                   pub on_device:bool}
#[derive(Clone,Debug,Default)]
pub struct IndexBuf{pub indices:Vec<u32>,pub on_device:bool}
#[derive(Clone,Debug,Default)]
pub struct MeshRenderData{
    pub extract_type:Option<MeshExtractType>,
    pub corners_num:usize,pub loose_indices_num:usize,pub faces_num:usize,
    pub vert_positions:Vec<Float3>,pub face_offsets:Vec<i32>,pub corner_verts:Vec<i32>,
    pub use_subsurf_fdots:bool,pub facedot_tags:Vec<bool>,
    pub bm_faces:Vec<Vec<usize>>,pub bm_corner_co:Vec<Float3>,
}
#[derive(Clone,Debug,Default)]
pub struct SubdivCache{pub num_coarse_faces:usize,
    pub coarse_face_centers:Vec<Float3>,pub coarse_face_normals:Vec<Float3>}
pub fn get_fdots_pos_format()->(String,String){("pos".into(),"SFLOAT_32_32_32".into())}
pub fn face_center_calc(positions:&[Float3],verts:&[i32])->Float3{
    let mut center=[0.0;3];
    for &v in verts{for i in 0..3{center[i]+=positions[v as usize][i];}}
    if !verts.is_empty(){for c in &mut center{*c/=verts.len() as f32;}}
    center
}
pub fn extract_face_dot_positions_mesh(mr:&MeshRenderData,out:&mut [Float3]){
    for face in 0..mr.faces_num{
        let range=mr.face_offsets[face] as usize..mr.face_offsets[face+1] as usize;
        if mr.use_subsurf_fdots{
            let found=range.clone().find(|&c|mr.facedot_tags
                .get(mr.corner_verts[c] as usize).copied().unwrap_or(false));
            out[face]=match found{
                Some(corner)=>mr.vert_positions[mr.corner_verts[corner] as usize],
                None=>[0.0;3],
            };
        } else {
            out[face]=face_center_calc(&mr.vert_positions,&mr.corner_verts[range]);
        }
    }
}
pub fn extract_face_dot_positions_bmesh(mr:&MeshRenderData,out:&mut [Float3]){
    for (face,corners) in mr.bm_faces.iter().enumerate(){
        let mut center=[0.0;3];
        for &corner in corners{
            for i in 0..3{center[i]+=mr.bm_corner_co[corner][i];}
        }
        if !corners.is_empty(){for c in &mut center{*c/=corners.len() as f32;}}
        out[face]=center;
    }
}
pub fn extract_face_dots_position(mr:&MeshRenderData)->VertBuf{
    let (name,attr_type)=get_fdots_pos_format();
    // Upstream allocates corners+loose (oversized); face values come first.
    let mut vbo=VertBuf{name,attr_type,
        values:vec![[0.0;3];mr.corners_num+mr.loose_indices_num],on_device:false};
    if mr.extract_type==Some(MeshExtractType::Mesh){
        extract_face_dot_positions_mesh(mr,&mut vbo.values);
    } else {
        extract_face_dot_positions_bmesh(mr,&mut vbo.values);
    }
    vbo
}
pub fn extract_face_dots_subdiv(cache:&SubdivCache,want_normals:bool,use_hq:bool)
    -> (VertBuf,Option<VertBuf>,IndexBuf){
    let (name,attr_type)=get_fdots_pos_format();
    let pos=VertBuf{name,attr_type,values:cache.coarse_face_centers.clone(),
                    on_device:true};
    let nor=if want_normals{
        Some(VertBuf{name:"norAndFlag".into(),
            attr_type:if use_hq{"SNORM_16_16_16_16"}else{"SNORM_10_10_10_2"}.into(),
            values:cache.coarse_face_normals.clone(),on_device:true})
    } else {None};
    let fdots=IndexBuf{indices:(0..cache.num_coarse_faces as u32).collect(),
                       on_device:true};
    (pos,nor,fdots)
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test] fn face_center(){
        let mr=MeshRenderData{extract_type:Some(MeshExtractType::Mesh),
            corners_num:4,faces_num:1,face_offsets:vec![0,4],
            corner_verts:vec![0,1,2,3],
            vert_positions:vec![[0.0,0.0,0.0],[2.0,0.0,0.0],[2.0,2.0,0.0],[0.0,2.0,0.0]],
            ..Default::default()};
        assert_eq!(extract_face_dots_position(&mr).values[0],[1.0,1.0,0.0]);
    }
    #[test] fn subsurf_tagged_vert(){
        let mr=MeshRenderData{extract_type:Some(MeshExtractType::Mesh),
            corners_num:3,faces_num:1,face_offsets:vec![0,3],
            corner_verts:vec![0,1,2],use_subsurf_fdots:true,
            facedot_tags:vec![false,true,false],
            vert_positions:vec![[0.0;3],[5.0,0.0,0.0],[0.0;3]],..Default::default()};
        assert_eq!(extract_face_dots_position(&mr).values[0],[5.0,0.0,0.0]);
    }
}
