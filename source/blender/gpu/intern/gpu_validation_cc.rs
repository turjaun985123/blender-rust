//! Rust mirror of `source/blender/gpu/intern/gpu_validation.cc`.
//! Backend logic over stand-in handles; native calls are recorded as Action enums.
//! Original wording/code not copied; behaviour re-expressed in Rust.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/intern/gpu_validation.cc";
pub const ORIGINAL_LINES: u32 = 281;
pub const STATUS: &str = "written";

#[derive(Clone,Debug,Default)] pub struct ShaderInterface{
    pub ubo_slots:Vec<u32>,pub ssbo_slots:Vec<u32>,pub tlas_slots:Vec<u32>,pub texture_slots:Vec<u32>,pub image_slots:Vec<u32>}
#[derive(Clone,Debug,PartialEq)] pub struct LogEntry{
    pub category:&'static str,pub message:String}
fn check(cat:&'static str,required:&[u32],mask:u64,info:&str,log:&mut Vec<LogEntry>)->bool{
    let mut ok=true;
    for &slot in required{
        if slot>=64||mask>>slot&1==0{
            ok=false;
            log.push(LogEntry{
                category:"gpu.validation",message:format!("{info}: {cat} slot {slot} required by shader but not bound")});
        }
    }
    ok}
pub fn gpu_shader_validate_ubo_bindings(s:&ShaderInterface,m:u16,info:&str,log:&mut Vec<LogEntry>)->bool{
    check("ubo",&s.ubo_slots,m as u64,info,log)}
pub fn gpu_shader_validate_ssbo_bindings(s:&ShaderInterface,m:u16,info:&str,log:&mut Vec<LogEntry>)->bool{
    check("ssbo",&s.ssbo_slots,m as u64,info,log)}
pub fn gpu_shader_validate_tlas_bindings(s:&ShaderInterface,m:u16,info:&str,log:&mut Vec<LogEntry>)->bool{
    check("tlas",&s.tlas_slots,m as u64,info,log)}
pub fn gpu_shader_validate_texture_bindings(s:&ShaderInterface,m:u64,info:&str,log:&mut Vec<LogEntry>)->bool{
    check("texture",&s.texture_slots,m,info,log)}
pub fn gpu_shader_validate_image_bindings(s:&ShaderInterface,m:u8,info:&str,log:&mut Vec<LogEntry>)->bool{
    check("image",&s.image_slots,m as u64,info,log)}
pub fn gpu_validate_resources(s:&ShaderInterface,ssbo:u16,tex:u64,img:u8,ubo:u16,tlas:u16,info:&str,log:&mut Vec<LogEntry>)->bool{
    // Every category runs so all missing binds are logged, in SSBO/texture/image/UBO/TLAS order.
    let a=gpu_shader_validate_ssbo_bindings(s,ssbo,info,log);
    let b=gpu_shader_validate_texture_bindings(s,tex,info,log);
    let c=gpu_shader_validate_image_bindings(s,img,info,log);
    let d=gpu_shader_validate_ubo_bindings(s,ubo,info,log);
    let e=gpu_shader_validate_tlas_bindings(s,tlas,info,log);
    a&&b&&c&&d&&e}
#[derive(Clone,Copy,Debug)] pub struct Interval{
    pub start:u64,pub end:u64}
impl Interval{
    pub fn new(start:u64,size:u64)->Self{
        Self{
            start,end:start+size}
    }
    pub fn overlap(self,o:Self)->bool{
        self.start<o.end&&o.start<self.end}
    pub fn is_empty(self)->bool{
        self.end<=self.start}
}
pub fn validate_intervals(intervals:&[Interval])->bool{
    let mut v:Vec<_>=intervals.iter().copied().filter(|i|!i.is_empty()).collect();
    v.sort_by_key(|i|i.start);
    v.windows(2).all(|w|!w[0].overlap(w[1]))}
#[derive(Clone,Copy,Debug)] pub struct CopyRange{
    pub src_offset:u64,pub dst_offset:u64,pub size:u64}
fn validate_copy(dst_id:u64,src_id:u64,ranges:&[CopyRange],kind:&str,log:&mut Vec<LogEntry>)->bool{
    let dst:Vec<_>=ranges.iter().map(|r|Interval::new(r.dst_offset,r.size)).collect();
    if !validate_intervals(&dst){
        log.push(LogEntry{
            category:"gpu.validation",message:format!("{kind} copy destination ranges overlap")});
        return false;
    }
    if dst_id==src_id{
        let src:Vec<_>=ranges.iter().map(|r|Interval::new(r.src_offset,r.size)).collect();
        if src.iter().any(|s|dst.iter().any(|d|s.overlap(*d))){
            log.push(LogEntry{
                category:"gpu.validation",message:format!("{kind} copy source and destination ranges overlap in same buffer")});
            return false;
        }
    }
    true}
pub fn gpu_vertbuf_validate_non_overlapping_copy_ranges(d:u64,s:u64,r:&[CopyRange],log:&mut Vec<LogEntry>)->bool{
    validate_copy(d,s,r,"vertex buffer",log)}
pub fn gpu_indexbuf_validate_non_overlapping_copy_ranges(d:u64,s:u64,r:&[CopyRange],log:&mut Vec<LogEntry>)->bool{
    validate_copy(d,s,r,"index buffer",log)}
#[cfg(test)] mod tests{
    use super::*;
    #[test]fn logs_all_categories(){
        let s=ShaderInterface{
            ubo_slots:vec![1],texture_slots:vec![3],..Default::default()};
        let mut log=vec![];
        assert!(!gpu_validate_resources(&s,0,0,0,0,0,"Compute",&mut log));
        assert_eq!(log.len(),2);
    }
    #[test]fn same_buffer_src_dst(){
        let mut log=vec![];
        assert!(!gpu_vertbuf_validate_non_overlapping_copy_ranges(1,1,&[CopyRange{
            src_offset:0,dst_offset:4,size:8}],&mut log));
        assert!(gpu_vertbuf_validate_non_overlapping_copy_ranges(1,2,&[CopyRange{
            src_offset:0,dst_offset:4,size:8}],&mut log));
    }
}
