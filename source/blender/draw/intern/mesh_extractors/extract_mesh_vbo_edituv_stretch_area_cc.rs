//! Rust equivalent of upstream `source/blender/draw/intern/mesh_extractors/extract_mesh_vbo_edituv_stretch_area.cc` (write-only conversion).

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/mesh_extractors/extract_mesh_vbo_edituv_stretch_area.cc";
pub const ORIGINAL_LINES: u32 = 158;
pub const STATUS: &str = "written-partial: subdiv stretch-area compute shader is a CPU stand-in";

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum MeshExtractType{BMesh,Mesh}
pub type Float2=[f32;2]; pub type Float3=[f32;3];
#[derive(Clone,Debug,Default)]
pub struct VertBuf{pub name:String,pub values:Vec<f32>,pub on_device:bool}
#[derive(Clone,Debug,Default)]
pub struct MeshRenderData{
    pub extract_type:Option<MeshExtractType>,
    pub faces_num:usize,pub corners_num:usize,
    pub face_offsets:Vec<i32>,pub corner_verts:Vec<i32>,
    pub vert_positions:Vec<Float3>,pub uv_map:Vec<Float2>,
    pub bm_face_areas:Vec<f32>,pub bm_face_uv_areas:Vec<f32>,
    pub bm_face_corners:Vec<Vec<usize>>,
}
#[derive(Clone,Debug,Default)]
pub struct SubdivCache{pub num_subdiv_loops:usize,pub num_subdiv_quads:usize,
    pub subdiv_loop_face_index:Vec<i32>}

pub fn area_ratio_get(area:f32,uvarea:f32)->f32{
    if area>=f32::EPSILON && uvarea>=f32::EPSILON{uvarea/area}else{0.0}}
pub fn area_ratio_to_stretch(mut ratio:f32,tot_ratio:f32)->f32{
    ratio*=tot_ratio;
    if ratio>1.0{1.0/ratio}else{ratio}}
#[derive(Clone,Copy,Debug,Default)]
pub struct AreaInfo{pub tot_area:f32,pub tot_uv_area:f32}
impl std::ops::Add for AreaInfo{
    type Output=Self;
    fn add(self,o:Self)->Self{Self{tot_area:self.tot_area+o.tot_area,
        tot_uv_area:self.tot_uv_area+o.tot_uv_area}}}
pub fn face_area_calc(positions:&[Float3],verts:&[i32])->f32{
    if verts.len()<3{return 0.0;}
    let p0=positions[verts[0] as usize];
    let mut area=0.0;
    for i in 1..verts.len()-1{
        let a=positions[verts[i] as usize];
        let b=positions[verts[i+1] as usize];
        let u=[a[0]-p0[0],a[1]-p0[1],a[2]-p0[2]];
        let v=[b[0]-p0[0],b[1]-p0[1],b[2]-p0[2]];
        let c=[u[1]*v[2]-u[2]*v[1],u[2]*v[0]-u[0]*v[2],u[0]*v[1]-u[1]*v[0]];
        area+=0.5*(c[0]*c[0]+c[1]*c[1]+c[2]*c[2]).sqrt();
    }
    area
}
pub fn area_poly_v2(uvs:&[Float2])->f32{
    let mut sum=0.0;
    for i in 0..uvs.len(){
        let a=uvs[i]; let b=uvs[(i+1)%uvs.len()];
        sum+=a[0]*b[1]-b[0]*a[1];
    }
    (sum*0.5).abs()
}
pub fn compute_area_ratio(mr:&MeshRenderData,r_area_ratio:&mut [f32])->AreaInfo{
    let mut info=AreaInfo::default();
    if mr.extract_type==Some(MeshExtractType::BMesh){
        for face in 0..mr.bm_face_areas.len(){
            let area=mr.bm_face_areas[face];
            let uvarea=mr.bm_face_uv_areas[face];
            info.tot_area+=area; info.tot_uv_area+=uvarea;
            r_area_ratio[face]=area_ratio_get(area,uvarea);
        }
        return info;
    }
    for face in 0..mr.faces_num{
        let range=mr.face_offsets[face] as usize..mr.face_offsets[face+1] as usize;
        let verts=&mr.corner_verts[range.clone()];
        let area=face_area_calc(&mr.vert_positions,verts);
        let uvarea=area_poly_v2(&mr.uv_map[range]);
        info.tot_area+=area; info.tot_uv_area+=uvarea;
        r_area_ratio[face]=area_ratio_get(area,uvarea);
    }
    info
}
pub fn extract_edituv_stretch_area(mr:&MeshRenderData)->(VertBuf,f32,f32){
    let mut area_ratio=vec![0.0;mr.faces_num];
    let info=compute_area_ratio(mr,&mut area_ratio);
    let mut vbo=VertBuf{name:"ratio".into(),
        values:vec![0.0;mr.corners_num],on_device:false};
    if mr.extract_type==Some(MeshExtractType::BMesh){
        for (face,corners) in mr.bm_face_corners.iter().enumerate(){
            for &corner in corners{vbo.values[corner]=area_ratio[face];}
        }
    } else {
        for face in 0..mr.faces_num{
            let range=mr.face_offsets[face] as usize..mr.face_offsets[face+1] as usize;
            for corner in range{vbo.values[corner]=area_ratio[face];}
        }
    }
    (vbo,info.tot_area,info.tot_uv_area)
}
pub fn extract_edituv_stretch_area_subdiv(mr:&MeshRenderData,cache:&SubdivCache)
    -> (VertBuf,f32,f32){
    let mut coarse=vec![0.0;mr.faces_num];
    let info=compute_area_ratio(mr,&mut coarse);
    let mut vbo=VertBuf{name:"ratio".into(),
        values:vec![0.0;cache.num_subdiv_loops],on_device:true};
    for corner in 0..cache.num_subdiv_loops{
        let face=cache.subdiv_loop_face_index[corner] as usize;
        vbo.values[corner]=coarse[face];
    }
    (vbo,info.tot_area,info.tot_uv_area)
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test] fn unit_quad_ratio(){
        let mr=MeshRenderData{extract_type:Some(MeshExtractType::Mesh),
            faces_num:1,corners_num:4,face_offsets:vec![0,4],
            corner_verts:vec![0,1,2,3],
            vert_positions:vec![[0.0,0.0,0.0],[1.0,0.0,0.0],[1.0,1.0,0.0],[0.0,1.0,0.0]],
            uv_map:vec![[0.0,0.0],[0.5,0.0],[0.5,0.5],[0.0,0.5]],..Default::default()};
        let (vbo,tot,tot_uv)=extract_edituv_stretch_area(&mr);
        assert!((tot-1.0).abs()<1e-6 && (tot_uv-0.25).abs()<1e-6);
        assert!((vbo.values[0]-0.25).abs()<1e-6);
    }
    #[test] fn degenerate_ratio_zero(){
        assert_eq!(area_ratio_get(0.0,1.0),0.0);
        assert_eq!(area_ratio_to_stretch(2.0,1.0),0.5);
    }
}
