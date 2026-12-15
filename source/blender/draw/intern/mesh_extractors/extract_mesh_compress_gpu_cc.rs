//! Rust equivalent of upstream `source/blender/draw/intern/mesh_extractors/extract_mesh_compress_gpu.cc` (write-only conversion).

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/mesh_extractors/extract_mesh_compress_gpu.cc";
pub const ORIGINAL_LINES: u32 = 59;
pub const STATUS: &str = "written-partial: GPU compute dispatch is a CPU stand-in with identical batching";

use std::sync::Mutex;
pub const DRW_MESH_COMPRESS_GROUP_SIZE: usize = 128;
pub const GPU_BARRIER_VERTEX_ATTRIB_ARRAY: u32 = 1;
pub const GPU_BARRIER_SHADER_STORAGE: u32 = 2;

#[derive(Clone,Debug,Default)]
pub struct VertBuf { pub stride:usize, pub data:Vec<u8> }
impl VertBuf {
    pub fn vertex_len(&self)->usize{ if self.stride==0{0}else{self.data.len()/self.stride} }
}
#[derive(Clone,Debug,Default)]
pub struct Dispatch { pub start:usize, pub count:usize, pub groups:usize, pub use_hq:bool }
pub fn dispatch_batches(size:usize, max_work_group_count:usize)->Vec<Dispatch>{
    let max_batch=max_work_group_count.max(1)*DRW_MESH_COMPRESS_GROUP_SIZE;
    let mut out=Vec::new(); let mut start=0;
    while start<size {
        let batch=(size-start).min(max_batch);
        out.push(Dispatch{start,count:batch,
            groups:batch.div_ceil(DRW_MESH_COMPRESS_GROUP_SIZE),use_hq:false});
        start+=batch;
    }
    out
}
fn pack_snorm(v:f32,bits:u32)->i32{
    let max=((1i32<<(bits-1))-1) as f32;
    (v.clamp(-1.0,1.0)*max).round() as i32
}
/// Compress float3 normals: stride 8 = 4x i16 (HQ), stride 4 = 10/10/10/2 packed.
pub fn mesh_compress_normals(src:&VertBuf, dst:&mut VertBuf, max_work_group_count:usize)
    -> Vec<Dispatch> {
    assert_eq!(src.vertex_len(),dst.vertex_len());
    let count=src.vertex_len();
    if count==0 { return Vec::new(); }
    let use_hq=dst.stride==8;
    static MUTEX: Mutex<()> = Mutex::new(());
    let _lock=MUTEX.lock().unwrap();
    let batches=dispatch_batches(count,max_work_group_count);
    for batch in &batches {
        for i in batch.start..batch.start+batch.count {
            let s=&src.data[i*src.stride..];
            let n=[0,1,2].map(|k|{
                let b=[s[k*4],s[k*4+1],s[k*4+2],s[k*4+3]];
                f32::from_le_bytes(b)
            });
            let len=(n[0]*n[0]+n[1]*n[1]+n[2]*n[2]).sqrt();
            let n=if len>0.0{[n[0]/len,n[1]/len,n[2]/len]}else{[0.0;3]};
            if use_hq {
                for k in 0..3 {
                    let v=pack_snorm(n[k],16) as i16;
                    dst.data[i*8+k*2..i*8+k*2+2].copy_from_slice(&v.to_le_bytes());
                }
                dst.data[i*8+6..i*8+8].copy_from_slice(&0i16.to_le_bytes());
            } else {
                let packed=((pack_snorm(n[0],10) as u32)&0x3ff)
                    |(((pack_snorm(n[1],10) as u32)&0x3ff)<<10)
                    |(((pack_snorm(n[2],10) as u32)&0x3ff)<<20);
                dst.data[i*4..i*4+4].copy_from_slice(&packed.to_le_bytes());
            }
        }
    }
    let _barrier=GPU_BARRIER_VERTEX_ATTRIB_ARRAY|GPU_BARRIER_SHADER_STORAGE;
    batches.into_iter().map(|mut b|{b.use_hq=use_hq;b}).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn batches_respect_limit() {
        let b=dispatch_batches(300,1);
        assert_eq!(b.iter().map(|x|x.count).sum::<usize>(),300);
        assert!(b.iter().all(|x|x.count<=128));
    }
    #[test] fn hq_pack() {
        let mut src=VertBuf{stride:12,data:vec![0;12]};
        src.data[0..4].copy_from_slice(&1.0f32.to_le_bytes());
        let mut dst=VertBuf{stride:8,data:vec![0;8]};
        let d=mesh_compress_normals(&src,&mut dst,1024);
        assert!(d[0].use_hq);
        assert_eq!(i16::from_le_bytes([dst.data[0],dst.data[1]]),i16::MAX);
    }
    #[test] fn empty_noop() {
        let src=VertBuf{stride:12,data:vec![]};
        let mut dst=VertBuf{stride:4,data:vec![]};
        assert!(mesh_compress_normals(&src,&mut dst,1).is_empty());
    }
}
