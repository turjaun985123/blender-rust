//! Rust equivalent of upstream `source/blender/draw/intern/mesh_extractors/extract_mesh_vbo_edituv_stretch_angle.cc` (write-only conversion).

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/mesh_extractors/extract_mesh_vbo_edituv_stretch_angle.cc";
pub const ORIGINAL_LINES: u32 = 268;
pub const STATUS: &str = "written-partial: subdiv stretch-angle compute shader is a CPU stand-in";

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum MeshExtractType{BMesh,Mesh}
pub type Float2=[f32;2]; pub type Float3=[f32;3];
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct UvStretchAngle{pub angle:f32,pub uv_angles:[i16;2]}
#[derive(Clone,Debug,Default)]
pub struct VertBuf{pub attrs:Vec<(String,String)>,pub values:Vec<UvStretchAngle>,
                   pub subdiv_values:Vec<[f32;3]>,pub on_device:bool}
#[derive(Clone,Debug,Default)]
pub struct MeshRenderData{
    pub extract_type:Option<MeshExtractType>,pub corners_num:usize,
    pub face_offsets:Vec<i32>,pub corner_verts:Vec<i32>,
    pub vert_positions:Vec<Float3>,pub uv_map:Vec<Float2>,
    pub bm_faces:Vec<Vec<usize>>,pub bm_corner_uv:Vec<Float2>,
    pub bm_corner_co:Vec<Float3>,
}
#[derive(Clone,Debug,Default)]
pub struct SubdivCache{pub num_subdiv_loops:usize,pub num_subdiv_quads:usize}
#[derive(Clone,Debug,Default)]
pub struct MeshBatchCache{
    pub uv_layers:Vec<String>,pub active_uv_name:String,
    pub edit_uv:bool,pub has_pos:bool,pub has_uvs:bool,
    pub subdiv_positions:Vec<Float3>,pub subdiv_uvs:Vec<Float2>,
}

fn normalize2(v:Float2)->Float2{
    let l=(v[0]*v[0]+v[1]*v[1]).sqrt();
    if l==0.0{[0.0;2]}else{[v[0]/l,v[1]/l]}}
fn normalize3(v:Float3)->Float3{
    let l=(v[0]*v[0]+v[1]*v[1]+v[2]*v[2]).sqrt();
    if l==0.0{[0.0;3]}else{[v[0]/l,v[1]/l,v[2]/l]}}
pub fn compute_normalize_edge_vectors(auv:&mut [Float2;2],av:&mut [Float3;2],
                                      uv:Float2,uv_prev:Float2,co:Float3,co_prev:Float3){
    auv[0]=auv[1]; av[0]=av[1];
    auv[1]=normalize2([uv_prev[0]-uv[0],uv_prev[1]-uv[1]]);
    av[1]=normalize3([co_prev[0]-co[0],co_prev[1]-co[1],co_prev[2]-co[2]]);
}
pub fn v2_to_short_angle(v:Float2)->i16{
    (v[1].atan2(v[0])*(1.0/std::f32::consts::PI)*i16::MAX as f32) as i16}
pub fn angle_normalized_v3v3(a:Float3,b:Float3)->f32{
    (a[0]*b[0]+a[1]*b[1]+a[2]*b[2]).clamp(-1.0,1.0).acos()}
pub fn edituv_get_edituv_stretch_angle(auv:[Float2;2],av:[Float3;2])->UvStretchAngle{
    UvStretchAngle{
        uv_angles:[v2_to_short_angle(auv[0]),v2_to_short_angle(auv[1])],
        angle:angle_normalized_v3v3(av[0],av[1])*(1.0/std::f32::consts::PI),
    }
}
fn extract_face(corners:&[usize],uv_of:&dyn Fn(usize)->Float2,
                co_of:&dyn Fn(usize)->Float3,out:&mut [UvStretchAngle]){
    let n=corners.len();
    if n==0{return;}
    let mut auv=[[0.0;2];2]; let mut av=[[0.0;3];2];
    let mut last_auv=[0.0;2]; let mut last_av=[0.0;3];
    for i in 0..n{
        let corner=corners[i];
        let next=corners[(i+1)%n];
        if i==0{
            let last=corners[n-1];
            compute_normalize_edge_vectors(&mut auv,&mut av,
                uv_of(last),uv_of(corner),co_of(last),co_of(corner));
            last_auv=auv[1]; last_av=av[1];
        }
        if i+1==n{
            auv[0]=auv[1]; av[0]=av[1];
            auv[1]=last_auv; av[1]=last_av;
        } else {
            compute_normalize_edge_vectors(&mut auv,&mut av,
                uv_of(corner),uv_of(next),co_of(corner),co_of(next));
        }
        out[corner]=edituv_get_edituv_stretch_angle(auv,av);
    }
}
pub fn extract_uv_stretch_angle_mesh(mr:&MeshRenderData,out:&mut [UvStretchAngle]){
    for face in 0..mr.face_offsets.len()-1{
        let range=mr.face_offsets[face] as usize..mr.face_offsets[face+1] as usize;
        let corners:Vec<usize>=range.collect();
        extract_face(&corners,&|c|mr.uv_map[c],
            &|c|mr.vert_positions[mr.corner_verts[c] as usize],out);
    }
}
pub fn extract_uv_stretch_angle_bmesh(mr:&MeshRenderData,out:&mut [UvStretchAngle]){
    for corners in &mr.bm_faces{
        extract_face(corners,&|c|mr.bm_corner_uv[c],&|c|mr.bm_corner_co[c],out);
    }
}
pub fn stretch_angle_format(subdiv:bool)->Vec<(String,String)>{
    vec![("angle".into(),"SFLOAT_32".into()),
         ("uv_angles".into(),if subdiv{"SFLOAT_32_32"}else{"SNORM_16_16"}.into())]
}
pub fn extract_edituv_stretch_angle(mr:&MeshRenderData)->VertBuf{
    let mut vbo=VertBuf{attrs:stretch_angle_format(false),
        values:vec![UvStretchAngle::default();mr.corners_num],
        subdiv_values:Vec::new(),on_device:false};
    if mr.extract_type==Some(MeshExtractType::BMesh){
        extract_uv_stretch_angle_bmesh(mr,&mut vbo.values);
    } else {
        extract_uv_stretch_angle_mesh(mr,&mut vbo.values);
    }
    vbo
}
pub fn extract_edituv_stretch_angle_subdiv(mr:&MeshRenderData,cache:&SubdivCache,
                                           batch:&MeshBatchCache)->VertBuf{
    // Resolve the active UV layer offset in the packed UV buffer.
    let mut uv_layers=batch.uv_layers.clone();
    if mr.extract_type==Some(MeshExtractType::BMesh) && batch.edit_uv
        && !batch.active_uv_name.is_empty()
        && !uv_layers.contains(&batch.active_uv_name){
        uv_layers.push(batch.active_uv_name.clone());
    }
    let layer_index=uv_layers.iter().position(|n|n==&batch.active_uv_name).unwrap_or(0);
    let uvs_offset=layer_index*cache.num_subdiv_loops;
    let mut values=vec![UvStretchAngle::default();cache.num_subdiv_loops];
    for q in 0..cache.num_subdiv_quads{
        let corners:Vec<usize>=(q*4..q*4+4).collect();
        extract_face(&corners,
            &|c|batch.subdiv_uvs.get(uvs_offset+c).copied().unwrap_or([0.0;2]),
            &|c|batch.subdiv_positions.get(c).copied().unwrap_or([0.0;3]),
            &mut values);
    }
    VertBuf{attrs:stretch_angle_format(true),values:Vec::new(),
        subdiv_values:values.iter().map(|v|[v.angle,
            v.uv_angles[0] as f32/i16::MAX as f32,
            v.uv_angles[1] as f32/i16::MAX as f32]).collect(),
        on_device:true}
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test] fn right_angle(){
        let mr=MeshRenderData{extract_type:Some(MeshExtractType::Mesh),corners_num:4,
            face_offsets:vec![0,4],corner_verts:vec![0,1,2,3],
            vert_positions:vec![[0.0,0.0,0.0],[1.0,0.0,0.0],[1.0,1.0,0.0],[0.0,1.0,0.0]],
            uv_map:vec![[0.0,0.0],[1.0,0.0],[1.0,1.0],[0.0,1.0]],..Default::default()};
        let vbo=extract_edituv_stretch_angle(&mr);
        assert!((vbo.values[0].angle-0.5).abs()<1e-5);
    }
    #[test] fn short_angle_range(){
        assert_eq!(v2_to_short_angle([1.0,0.0]),0);
        assert!(v2_to_short_angle([0.0,1.0])>16000);
    }
}
