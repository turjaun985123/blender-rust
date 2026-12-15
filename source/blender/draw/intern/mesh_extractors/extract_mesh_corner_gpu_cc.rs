//! Rust equivalent of upstream `source/blender/draw/intern/mesh_extractors/extract_mesh_corner_gpu.cc` (write-only conversion).

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/mesh_extractors/extract_mesh_corner_gpu.cc";
pub const ORIGINAL_LINES: u32 = 187;
pub const STATUS: &str = "written-partial: GPU gather/scatter dispatch is a CPU stand-in with identical batching";

use std::sync::Mutex;
pub const DRW_MESH_TO_CORNER_GROUP_SIZE: usize = 128;

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum MeshExtractType { BMesh, Mesh }
#[derive(Clone,Debug,Default)]
pub struct VertBuf { pub stride:usize, pub data:Vec<u8> }
impl VertBuf {
    pub fn from_i32s(v:&[i32])->Self{
        let mut data=Vec::with_capacity(v.len()*4);
        for x in v{data.extend_from_slice(&x.to_le_bytes());}
        Self{stride:4,data}
    }
    pub fn vertex_len(&self)->usize{if self.stride==0{0}else{self.data.len()/self.stride}}
    pub fn i32s(&self)->Vec<i32>{
        self.data.chunks_exact(4).map(|c|i32::from_le_bytes([c[0],c[1],c[2],c[3]])).collect()
    }
}
#[derive(Clone,Debug,Default)]
pub struct MeshRenderData {
    pub extract_type:Option<MeshExtractType>,
    pub corners_num:usize, pub verts_num:usize, pub edges_num:usize, pub faces_num:usize,
    pub corner_verts:Vec<i32>, pub corner_edges:Vec<i32>,
    pub face_offsets:Vec<i32>,
    /// BMesh faces as corner index lists, with per-corner vert/edge indices.
    pub bm_faces:Vec<Vec<usize>>, pub bm_corner_verts:Vec<i32>, pub bm_corner_edges:Vec<i32>,
    pub bm_totloop:usize,
}
#[derive(Clone,Debug,Default)]
pub struct MeshBufferCache {
    pub corner_verts:Option<VertBuf>, pub corner_edges:Option<VertBuf>,
    pub face_offsets:Option<VertBuf>,
}
fn bm_corner_indices_create(mr:&MeshRenderData, get:&dyn Fn(usize)->i32)->VertBuf{
    let mut data=vec![0i32;mr.bm_totloop];
    for face in &mr.bm_faces { for &loop_idx in face { data[loop_idx]=get(loop_idx); } }
    VertBuf::from_i32s(&data)
}
pub fn corner_verts_ensure<'a>(mr:&MeshRenderData, cache:&'a mut MeshBufferCache)->&'a VertBuf{
    if cache.corner_verts.is_none() {
        cache.corner_verts=Some(if mr.extract_type==Some(MeshExtractType::Mesh){
            VertBuf::from_i32s(&mr.corner_verts)
        } else {
            bm_corner_indices_create(mr,&|l|mr.bm_corner_verts[l])
        });
    }
    cache.corner_verts.as_ref().unwrap()
}
pub fn corner_edges_ensure<'a>(mr:&MeshRenderData, cache:&'a mut MeshBufferCache)->&'a VertBuf{
    if cache.corner_edges.is_none() {
        cache.corner_edges=Some(if mr.extract_type==Some(MeshExtractType::Mesh){
            VertBuf::from_i32s(&mr.corner_edges)
        } else {
            bm_corner_indices_create(mr,&|l|mr.bm_corner_edges[l])
        });
    }
    cache.corner_edges.as_ref().unwrap()
}
pub fn face_offsets_ensure<'a>(mr:&MeshRenderData, cache:&'a mut MeshBufferCache)->&'a VertBuf{
    if cache.face_offsets.is_none() {
        cache.face_offsets=Some(if mr.extract_type==Some(MeshExtractType::Mesh){
            VertBuf::from_i32s(&mr.face_offsets)
        } else {
            let mut data:Vec<i32>=mr.bm_faces.iter()
                .map(|f|f.first().copied().unwrap_or(0) as i32).collect();
            data.push(mr.bm_totloop as i32);
            VertBuf::from_i32s(&data)
        });
    }
    cache.face_offsets.as_ref().unwrap()
}
#[derive(Clone,Debug,Default)]
pub struct Dispatch{pub start:usize,pub count:usize,pub groups:usize,pub element_size:usize}
pub fn dispatch_batches(size:usize,max_work_group_count:usize)->Vec<Dispatch>{
    let max_batch=max_work_group_count.max(1)*DRW_MESH_TO_CORNER_GROUP_SIZE;
    let mut out=Vec::new(); let mut start=0;
    while start<size{
        let batch=(size-start).min(max_batch);
        out.push(Dispatch{start,count:batch,
            groups:batch.div_ceil(DRW_MESH_TO_CORNER_GROUP_SIZE),element_size:0});
        start+=batch;
    }
    out
}
fn element_size(src:&VertBuf,dst:&VertBuf)->usize{
    assert_eq!(src.stride,dst.stride); dst.stride
}
fn gather(src:&VertBuf, indices:&VertBuf, dst:&mut VertBuf, count:usize,
          max_wg:usize)->Vec<Dispatch>{
    let size=element_size(src,dst);
    static MUTEX: Mutex<()> = Mutex::new(());
    let _lock=MUTEX.lock().unwrap();
    let idx=indices.i32s();
    let batches=dispatch_batches(count,max_wg);
    for b in &batches{
        for i in b.start..b.start+b.count{
            let src_i=idx[i] as usize;
            dst.data[i*size..(i+1)*size]
                .copy_from_slice(&src.data[src_i*size..(src_i+1)*size]);
        }
    }
    batches.into_iter().map(|mut b|{b.element_size=size;b}).collect()
}
pub fn gather_vert_to_corner_gpu(mr:&MeshRenderData,cache:&mut MeshBufferCache,
                                 src:&VertBuf,dst:&mut VertBuf,max_wg:usize)->Vec<Dispatch>{
    if mr.corners_num==0{return Vec::new();}
    assert_eq!(src.vertex_len(),mr.verts_num);
    assert!(dst.vertex_len()>=mr.corners_num);
    let indices=corner_verts_ensure(mr,cache).clone();
    gather(src,&indices,dst,mr.corners_num,max_wg)
}
pub fn gather_edge_to_corner_gpu(mr:&MeshRenderData,cache:&mut MeshBufferCache,
                                 src:&VertBuf,dst:&mut VertBuf,max_wg:usize)->Vec<Dispatch>{
    if mr.corners_num==0{return Vec::new();}
    assert_eq!(src.vertex_len(),mr.edges_num);
    assert!(dst.vertex_len()>=mr.corners_num);
    let indices=corner_edges_ensure(mr,cache).clone();
    gather(src,&indices,dst,mr.corners_num,max_wg)
}
pub fn scatter_face_to_corner_gpu(mr:&MeshRenderData,cache:&mut MeshBufferCache,
                                  src:&VertBuf,dst:&mut VertBuf,max_wg:usize)->Vec<Dispatch>{
    if mr.corners_num==0{return Vec::new();}
    assert_eq!(src.vertex_len(),mr.faces_num);
    assert!(dst.vertex_len()>=mr.corners_num);
    let size=element_size(src,dst);
    let offsets=face_offsets_ensure(mr,cache).i32s();
    static MUTEX: Mutex<()> = Mutex::new(());
    let _lock=MUTEX.lock().unwrap();
    let batches=dispatch_batches(mr.faces_num,max_wg);
    for b in &batches{
        for face in b.start..b.start+b.count{
            let (s,e)=(offsets[face] as usize,offsets[face+1] as usize);
            for corner in s..e{
                dst.data[corner*size..(corner+1)*size]
                    .copy_from_slice(&src.data[face*size..(face+1)*size]);
            }
        }
    }
    batches.into_iter().map(|mut b|{b.element_size=size;b}).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn mr()->MeshRenderData{MeshRenderData{extract_type:Some(MeshExtractType::Mesh),
        corners_num:3,verts_num:2,edges_num:2,faces_num:1,
        corner_verts:vec![0,1,1],corner_edges:vec![0,1,0],face_offsets:vec![0,3],
        ..Default::default()}}
    #[test] fn gather_verts() {
        let m=mr(); let mut cache=MeshBufferCache::default();
        let src=VertBuf::from_i32s(&[10,20]);
        let mut dst=VertBuf{stride:4,data:vec![0;12]};
        gather_vert_to_corner_gpu(&m,&mut cache,&src,&mut dst,1024);
        assert_eq!(dst.i32s(),vec![10,20,20]);
    }
    #[test] fn scatter_faces() {
        let m=mr(); let mut cache=MeshBufferCache::default();
        let src=VertBuf::from_i32s(&[7]);
        let mut dst=VertBuf{stride:4,data:vec![0;12]};
        scatter_face_to_corner_gpu(&m,&mut cache,&src,&mut dst,1024);
        assert_eq!(dst.i32s(),vec![7,7,7]);
    }
}
