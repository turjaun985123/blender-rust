//! Rust equivalent of upstream `source/blender/draw/intern/mesh_extractors/extract_mesh_vbo_skin_roots.cc` (write-only conversion).

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/mesh_extractors/extract_mesh_vbo_skin_roots.cc";
pub const ORIGINAL_LINES: u32 = 82;
pub const STATUS: &str = "written";

pub const ORIGINDEX_NONE:i32=-1;
pub type Float2=[f32;2]; pub type Float3=[f32;3];
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct SkinRootData{pub local_pos:Float3,pub size:f32}
#[derive(Clone,Debug,Default)]
pub struct VertBuf{pub attrs:Vec<String>,pub values:Vec<SkinRootData>}
#[derive(Clone,Debug,Default)]
pub struct MeshRenderData{
    pub verts_num:usize,pub vert_positions:Vec<Float3>,pub has_bmesh:bool,
    pub orig_index_vert:Option<Vec<i32>>,
    pub skin_radius:Vec<Float2>,pub skin_root:Vec<bool>,
    pub bm_vert_coords:Vec<Float3>,
    pub bm_skin_radius:Vec<Option<Float2>>,pub bm_skin_root:Vec<Option<bool>>,
}
pub fn extract_skin_roots_bmesh(mr:&MeshRenderData,out:&mut Vec<SkinRootData>){
    if mr.bm_skin_radius.iter().all(|r|r.is_none())
        || mr.bm_skin_root.iter().all(|r|r.is_none()){return;}
    for (vert,coord) in mr.bm_vert_coords.iter().enumerate(){
        if mr.bm_skin_root.get(vert).copied().flatten()==Some(true){
            if let Some(radius)=mr.bm_skin_radius.get(vert).copied().flatten(){
                out.push(SkinRootData{local_pos:*coord,
                    size:(radius[0]+radius[1])*0.5});
            }
        }
    }
}
pub fn extract_skin_roots_mesh(mr:&MeshRenderData,out:&mut Vec<SkinRootData>){
    if mr.skin_radius.is_empty() || mr.skin_root.is_empty(){return;}
    for vert in 0..mr.verts_num{
        let vert_orig=mr.orig_index_vert.as_ref()
            .map(|o|o[vert]).unwrap_or(ORIGINDEX_NONE);
        // Upstream: without an orig layer orig_index_get yields -1 and the
        // vertex is skipped; identity case is handled by caller supplying
        // an identity layer.
        if vert_orig==ORIGINDEX_NONE{continue;}
        if mr.skin_root[vert_orig as usize]{
            let radius=mr.skin_radius[vert_orig as usize];
            out.push(SkinRootData{local_pos:mr.vert_positions[vert],
                size:(radius[0]+radius[1])*0.5});
        }
    }
}
pub fn extract_skin_roots(mr:&MeshRenderData)->VertBuf{
    let mut roots=Vec::new();
    if mr.has_bmesh{extract_skin_roots_bmesh(mr,&mut roots);}
    else{extract_skin_roots_mesh(mr,&mut roots);}
    VertBuf{attrs:vec!["local_pos".into(),"size".into()],values:roots}
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test] fn mesh_roots(){
        let mr=MeshRenderData{verts_num:3,
            vert_positions:vec![[0.0;3],[1.0,0.0,0.0],[2.0,0.0,0.0]],
            orig_index_vert:Some(vec![0,1,2]),
            skin_radius:vec![[1.0,3.0],[0.0,0.0],[2.0,2.0]],
            skin_root:vec![true,false,true],..Default::default()};
        let vbo=extract_skin_roots(&mr);
        assert_eq!(vbo.values.len(),2);
        assert_eq!(vbo.values[0].size,2.0);
    }
    #[test] fn missing_layers_empty(){
        let mr=MeshRenderData{has_bmesh:true,bm_vert_coords:vec![[0.0;3]],
            ..Default::default()};
        assert!(extract_skin_roots(&mr).values.is_empty());
    }
}
