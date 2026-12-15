//! Rust equivalent of upstream `source/blender/draw/intern/mesh_extractors/extract_mesh_vbo_edge_fac.cc` (write-only conversion).

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/mesh_extractors/extract_mesh_vbo_edge_fac.cc";
pub const ORIGINAL_LINES: u32 = 212;
pub const STATUS: &str = "written-partial: subdiv edge-factor compute shader is a CPU stand-in";

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum MeshExtractType{BMesh,Mesh}
pub type Float3=[f32;3];
#[derive(Clone,Debug,Default)]
pub struct VertBuf{pub name:String,pub values:Vec<f32>,pub on_device:bool}
#[derive(Clone,Debug,Default)]
pub struct MeshRenderData{
    pub extract_type:Option<MeshExtractType>,
    pub edges_num:usize,pub corners_num:usize,pub loose_indices_num:usize,
    pub faces_num:usize,pub loose_edges_num:usize,
    pub face_offsets:Vec<i32>,pub corner_edges:Vec<i32>,pub face_normals:Vec<Float3>,
    pub optimal_display_edges:Vec<bool>,
    pub bm_faces:Vec<BmFace>,
}
#[derive(Clone,Debug,Default)]
pub struct BmFace{pub corners:Vec<usize>,pub normal:Float3,
    pub loop_edge_manifold:Vec<bool>,pub loop_other_face_normal:Vec<Float3>}
#[derive(Clone,Debug,Default)]
pub struct SubdivCache{
    pub num_subdiv_loops:usize,pub num_subdiv_edges:usize,
    pub subdiv_loop_subdiv_edge_index:Vec<i32>,
    pub subdiv_face_normals:Vec<Float3>,pub edges_draw_flag:Vec<bool>,
    pub loose_edges_num:usize,
}
#[derive(Clone,Copy,Debug,Default)]
pub struct MEdgeDataPrev{pub corner_a:i32,pub data:i32}

pub fn edge_factor_calc(a:Float3,b:Float3)->f32{
    let cosine=a[0]*b[0]+a[1]*b[1]+a[2]*b[2];
    let fac=(200.0*(cosine-1.0)+1.0).clamp(0.0,1.0);
    fac*(254.0/255.0)
}
pub fn extract_edge_factor_mesh(mr:&MeshRenderData,vbo_data:&mut [f32]){
    let mut edge_face_count=vec![0i8;mr.edges_num];
    let mut edge_data=vec![MEdgeDataPrev::default();mr.edges_num];
    for face in 0..mr.faces_num{
        let range=mr.face_offsets[face] as usize..mr.face_offsets[face+1] as usize;
        for corner in range{
            let edge=mr.corner_edges[corner] as usize;
            if !mr.optimal_display_edges.is_empty()
                && !mr.optimal_display_edges.get(edge).copied().unwrap_or(false){
                vbo_data[corner]=1.0;
                continue;
            }
            let face_count=edge_face_count[edge];
            vbo_data[corner]=0.0;
            if face_count<4{
                if face_count==0{
                    edge_data[edge].corner_a=corner as i32;
                    edge_data[edge].data=face as i32;
                } else if face_count==1{
                    let other_face=edge_data[edge].data as usize;
                    let factor=edge_factor_calc(mr.face_normals[other_face],
                                                mr.face_normals[face]);
                    vbo_data[edge_data[edge].corner_a as usize]=factor;
                    vbo_data[corner]=factor;
                    edge_data[edge].data=corner as i32;
                } else {
                    let corner_a=edge_data[edge].corner_a as usize;
                    let corner_b=edge_data[edge].data as usize;
                    vbo_data[corner_a]=0.0;
                    vbo_data[corner_b]=0.0;
                }
                edge_face_count[edge]+=1;
            }
        }
    }
}
pub fn extract_edge_factor_bmesh(mr:&MeshRenderData,vbo_data:&mut [f32]){
    for face in &mr.bm_faces{
        for (i,&corner) in face.corners.iter().enumerate(){
            vbo_data[corner]=if face.loop_edge_manifold[i]{
                edge_factor_calc(face.normal,face.loop_other_face_normal[i])
            } else {0.0};
        }
    }
}
pub fn extract_edge_factor(mr:&MeshRenderData)->VertBuf{
    let mut vbo=VertBuf{name:"wd".into(),
        values:vec![0.0;mr.corners_num+mr.loose_indices_num],on_device:false};
    if mr.extract_type==Some(MeshExtractType::Mesh){
        extract_edge_factor_mesh(mr,&mut vbo.values);
    } else {
        extract_edge_factor_bmesh(mr,&mut vbo.values);
    }
    for v in &mut vbo.values[mr.corners_num..]{*v=0.0;}
    vbo
}
pub fn build_poly_other_map_vbo(cache:&SubdivCache)->Vec<i32>{
    let mut data=vec![-1i32;cache.num_subdiv_loops];
    let mut edge_data=vec![MEdgeDataPrev::default();cache.num_subdiv_edges];
    let mut counts=vec![0i32;cache.num_subdiv_edges];
    for corner in 0..cache.num_subdiv_loops{
        let edge=cache.subdiv_loop_subdiv_edge_index[corner] as usize;
        let quad=(corner/4) as i32;
        let corner_count=counts[edge]; counts[edge]+=1;
        data[corner]=-1;
        if corner_count==0{
            edge_data[edge].corner_a=corner as i32;
            edge_data[edge].data=quad;
        } else if corner_count==1{
            let corner_a=edge_data[edge].corner_a as usize;
            let quad_a=edge_data[edge].data;
            data[corner_a]=quad;
            data[corner]=quad_a;
            edge_data[edge].data=corner as i32;
        } else if corner_count==2{
            data[edge_data[edge].corner_a as usize]=-1;
            data[edge_data[edge].data as usize]=-1;
        }
    }
    data
}
pub fn extract_edge_factor_subdiv(cache:&SubdivCache,mr:&MeshRenderData)->VertBuf{
    let loose_num=cache.loose_edges_num;
    let mut vbo=VertBuf{name:"wd".into(),
        values:vec![0.0;cache.num_subdiv_loops+loose_num*2],on_device:true};
    if mr.faces_num>0{
        let poly_other=build_poly_other_map_vbo(cache);
        for corner in 0..cache.num_subdiv_loops{
            let quad=corner/4;
            let other=poly_other[corner];
            let edge=cache.subdiv_loop_subdiv_edge_index[corner] as usize;
            let draw=cache.edges_draw_flag.get(edge).copied().unwrap_or(true);
            vbo.values[corner]=if !draw{1.0}
                else if other<0{0.0}
                else{edge_factor_calc(cache.subdiv_face_normals[quad],
                                      cache.subdiv_face_normals[other as usize])};
        }
    }
    for i in 0..loose_num{
        vbo.values[cache.num_subdiv_loops+i*2]=1.0;
        vbo.values[cache.num_subdiv_loops+i*2+1]=1.0;
    }
    vbo
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test] fn factor_same_normal_near_one(){
        assert!(edge_factor_calc([0.0,0.0,1.0],[0.0,0.0,1.0])>0.99);
        assert_eq!(edge_factor_calc([0.0,0.0,1.0],[0.0,1.0,0.0]),0.0);
    }
    #[test] fn shared_edge_factor(){
        let mr=MeshRenderData{extract_type:Some(MeshExtractType::Mesh),
            edges_num:7,corners_num:8,faces_num:2,
            face_offsets:vec![0,4,8],corner_edges:vec![0,1,2,3,1,4,5,6],
            face_normals:vec![[0.0,0.0,1.0],[0.0,0.0,1.0]],..Default::default()};
        let vbo=extract_edge_factor(&mr);
        assert!(vbo.values[1]>0.99 && vbo.values[4]>0.99);
    }
    #[test] fn poly_other_pairs(){
        let cache=SubdivCache{num_subdiv_loops:8,num_subdiv_edges:7,
            subdiv_loop_subdiv_edge_index:vec![0,1,2,3,1,4,5,6],..Default::default()};
        let map=build_poly_other_map_vbo(&cache);
        assert_eq!(map[1],1); assert_eq!(map[4],0);
    }
}
