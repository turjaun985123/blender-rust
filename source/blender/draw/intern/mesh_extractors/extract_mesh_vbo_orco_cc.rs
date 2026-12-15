//! Rust equivalent of upstream `source/blender/draw/intern/mesh_extractors/extract_mesh_vbo_orco.cc` (write-only conversion).

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/mesh_extractors/extract_mesh_vbo_orco.cc";
pub const ORIGINAL_LINES: u32 = 43;
pub const STATUS: &str = "written-partial: GPU corner gather is a CPU stand-in";

pub type Float3=[f32;3]; pub type Float4=[f32;4];
#[derive(Clone,Debug,Default)]
pub struct VertBuf{pub name:String,pub attr_type:String,pub values:Vec<Float4>,
                   pub on_device:bool}
#[derive(Clone,Debug,Default)]
pub struct MeshRenderData{pub verts_num:usize,pub corners_num:usize,
    pub corner_verts:Vec<i32>,pub orco_data:Vec<Float3>}
#[derive(Clone,Debug,Default)]
pub struct MeshBufferCache{pub corner_verts:Option<Vec<i32>>}
pub fn extract_orco(mr:&MeshRenderData,_cache:&mut MeshBufferCache)->VertBuf{
    // Fourth component distinguishes this from generic attributes upstream.
    let vert_values:Vec<Float4>=(0..mr.verts_num)
        .map(|v|{let o=mr.orco_data[v];[o[0],o[1],o[2],0.0]}).collect();
    let mut vbo=VertBuf{name:"orco".into(),attr_type:"SFLOAT_32_32_32_32".into(),
        values:vec![[0.0;4];mr.corners_num],on_device:true};
    for (corner,&vert) in mr.corner_verts.iter().enumerate(){
        vbo.values[corner]=vert_values[vert as usize];
    }
    vbo
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test] fn gather_with_zero_w(){
        let mr=MeshRenderData{verts_num:2,corners_num:3,corner_verts:vec![0,1,1],
            orco_data:vec![[0.0,0.0,0.0],[1.0,0.5,0.25]]};
        let mut cache=MeshBufferCache::default();
        let vbo=extract_orco(&mr,&mut cache);
        assert_eq!(vbo.values[2],[1.0,0.5,0.25,0.0]);
        assert!(vbo.on_device);
    }
}
