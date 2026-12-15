//! Pool of large pixel allocations: exact-size/alignment reuse, FIFO
//! eviction over a byte limit, minimum pooled size 8 MiB.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/intern/pixel_pool.cc";
pub const ORIGINAL_LINES: u32 = 201;
pub const STATUS: &str = "written-partial: aligned guarded allocation represented by Vec<u8> (alignment recorded, not enforced); implicit sharing via generation + explicit release";
use std::sync::{Mutex,OnceLock};
pub const MINIMUM_SIZE_FOR_POOL:usize=8*1024*1024;
#[derive(Debug)]
pub struct PixelPoolAllocation{
    pub data:Vec<u8>,pub generation:u64,pub alignment:usize,pub pooled:bool}
struct Entry{data:Vec<u8>,size:usize,alignment:usize}
#[derive(Default)]
struct Pool{entries:Vec<Entry>,bytes:usize,limit:usize}
impl Pool{
    fn trim(&mut self,max_unused:usize,evicted:&mut Vec<Entry>){
        while self.bytes>max_unused{
            let e=self.entries.remove(0);
            self.bytes-=e.size; evicted.push(e); } }
    fn release(&mut self,entry:Entry){
        let mut evicted=Vec::new();
        if entry.size<=self.limit{
            self.bytes+=entry.size; self.entries.push(entry);
            let limit=self.limit; self.trim(limit,&mut evicted);
        } else { evicted.push(entry); }
        drop(evicted); }
}
fn pool()->&'static Mutex<Pool>{
    static POOL:OnceLock<Mutex<Pool>>=OnceLock::new();
    POOL.get_or_init(||Mutex::new(Pool::default())) }
static NEXT_GEN:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(1);

pub fn pixel_pool_allocate(size:usize,alignment:usize,
    mut initialize_pixels:bool,use_pool:bool)->PixelPoolAllocation{
    let mut data:Option<Vec<u8>>=None;
    let mut pooled=false;
    if use_pool&&size>=MINIMUM_SIZE_FOR_POOL{
        let mut cache=pool().lock().unwrap();
        pooled=size<=cache.limit;
        if pooled{
            // Prefer most recently returned compatible storage.
            if let Some(i)=cache.entries.iter().rposition(
                |e|e.size==size&&e.alignment==alignment){
                let e=cache.entries.remove(i);
                cache.bytes-=size; data=Some(e.data); } } }
    let mut data=match data{
        Some(d)=>d,
        None=>{ if alignment==0{initialize_pixels=false;}
            vec![0u8;size] } };
    if initialize_pixels{data.iter_mut().for_each(|b|*b=0);}
    PixelPoolAllocation{data,
        generation:NEXT_GEN.fetch_add(1,std::sync::atomic::Ordering::Relaxed),
        alignment,pooled} }
/// Return an allocation's storage (upstream: sharing-info destructor).
pub fn pixel_pool_release(alloc:PixelPoolAllocation){
    if alloc.pooled{
        let size=alloc.data.len();
        pool().lock().unwrap().release(
            Entry{data:alloc.data,size,alignment:alloc.alignment});
    } }
pub fn pixel_pool_unused_bytes_get()->usize{pool().lock().unwrap().bytes}
pub fn pixel_pool_set_limit(limit:usize){
    let mut cache=pool().lock().unwrap();
    cache.limit=limit;
    let mut evicted=Vec::new();
    cache.trim(limit,&mut evicted);
    if limit==0{cache.entries.clear();cache.entries.shrink_to_fit();}
    drop(cache); drop(evicted); }
pub fn pixel_pool_trim(max_unused_bytes:usize){
    let mut cache=pool().lock().unwrap();
    let mut evicted=Vec::new();
    cache.trim(max_unused_bytes,&mut evicted);
    drop(cache); drop(evicted); }
pub fn pixel_pool_clear(){
    let mut cache=pool().lock().unwrap();
    let evicted=std::mem::take(&mut cache.entries);
    cache.bytes=0; drop(cache); drop(evicted); }
#[cfg(test)] mod tests { use super::*;
    #[test] fn pool_reuse(){
        pixel_pool_clear(); pixel_pool_set_limit(64*1024*1024);
        let a=pixel_pool_allocate(MINIMUM_SIZE_FOR_POOL,0,true,true);
        assert!(a.pooled);
        let gen=a.generation;
        pixel_pool_release(a);
        assert_eq!(pixel_pool_unused_bytes_get(),MINIMUM_SIZE_FOR_POOL);
        let b=pixel_pool_allocate(MINIMUM_SIZE_FOR_POOL,0,false,true);
        assert_ne!(b.generation,gen);
        assert_eq!(pixel_pool_unused_bytes_get(),0);
        pixel_pool_release(b);
        pixel_pool_set_limit(0);
        assert_eq!(pixel_pool_unused_bytes_get(),0);
        let small=pixel_pool_allocate(16,0,true,true);
        assert!(!small.pooled); } }
