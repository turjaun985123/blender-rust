//! Rust port of `extern/audaspace/src/util/RingBuffer.cpp`.
//! Third-party license: Apache-2.0 (Audaspace, Jorg Muller et al.). No verbatim upstream code.
//! Self-contained model of the public types/signatures and core logic.

pub const ORIGINAL_PATH: &str = "extern/audaspace/src/util/RingBuffer.cpp";
pub const ORIGINAL_LINES: u32 = 147;
pub const STATUS: &str = "written";

/// Byte ring buffer: read/write wrap around; getReadSize/getWriteSize
/// report contiguous readable/writable runs as upstream.
pub struct RingBuffer { data:Vec<u8>, read_pos:usize, write_pos:usize, size:usize }
impl RingBuffer {
    pub fn new(capacity:usize)->Self{ Self{data:vec![0;capacity.max(1)],read_pos:0,write_pos:0,size:0} }
    pub fn get_buffer(&self)->&[u8]{ &self.data }
    pub fn get_size(&self)->usize{ self.size }
    pub fn capacity(&self)->usize{ self.data.len() }
    pub fn get_read_size(&self)->usize{ self.size.min(self.data.len()-self.read_pos) }
    pub fn get_write_size(&self)->usize{ (self.data.len()-self.size).min(self.data.len()-self.write_pos) }
    pub fn write(&mut self,src:&[u8])->usize{
        let n=src.len().min(self.data.len()-self.size);
        for i in 0..n { let p=(self.write_pos+i)%self.data.len(); self.data[p]=src[i]; }
        self.write_pos=(self.write_pos+n)%self.data.len(); self.size+=n; n
    }
    pub fn read(&mut self,dst:&mut [u8])->usize{
        let n=dst.len().min(self.size);
        for i in 0..n { dst[i]=self.data[(self.read_pos+i)%self.data.len()]; }
        self.read_pos=(self.read_pos+n)%self.data.len(); self.size-=n; n
    }
    pub fn clear(&mut self){ self.read_pos=0; self.write_pos=0; self.size=0; }
    pub fn reset(&mut self){ self.clear(); }
    pub fn resize(&mut self,capacity:usize){
        let mut kept=vec![0u8;self.size]; let n=self.read(&mut kept); kept.truncate(n);
        self.data=vec![0;capacity.max(1)]; self.clear();
        let keep=kept.len().min(self.data.len()); self.write(&kept[..keep]);
    }
    pub fn assure_size(&mut self,capacity:usize){ if self.data.len()<capacity { self.resize(capacity); } }
}
#[cfg(test)] mod tests { use super::*;
 #[test] fn wrap(){ let mut r=RingBuffer::new(4); assert_eq!(r.write(&[1,2,3]),3);
   let mut b=[0u8;2]; assert_eq!(r.read(&mut b),2); assert_eq!(b,[1,2]);
   assert_eq!(r.write(&[4,5,6]),3); let mut c=[0u8;4]; assert_eq!(r.read(&mut c),4); assert_eq!(c,[3,4,5,6]); }
 #[test] fn full_and_resize(){ let mut r=RingBuffer::new(2); assert_eq!(r.write(&[1,2,3]),2);
   r.assure_size(8); assert_eq!(r.capacity(),8); assert_eq!(r.get_size(),2); r.clear(); assert_eq!(r.get_size(),0); } }
