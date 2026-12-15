//! Rust port of upstream Blender file `intern/cycles/integrator/work_tile_scheduler.cpp` (Cycles integrator/kernel).
//! Self-contained: device/scene types are local stand-ins; logic follows the original in own words.

pub const ORIGINAL_PATH: &str = "intern/cycles/integrator/work_tile_scheduler.cpp";
pub const ORIGINAL_LINES: u32 = 139;
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct TileSize { pub width:i32, pub height:i32, pub num_samples:i32 }
#[derive(Clone,Copy,Debug,Default)]
pub struct BufferParams { pub full_x:i32, pub full_y:i32, pub width:i32, pub height:i32,
    pub offset:i32, pub stride:i32 }
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct KernelWorkTile { pub x:i32, pub y:i32, pub w:i32, pub h:i32,
    pub start_sample:i32, pub num_samples:i32, pub sample_offset:i32,
    pub offset:i32, pub stride:i32 }
fn divide_up(a:i32,b:i32)->i32{ if b==0{0}else{(a+b-1)/b} }
fn round_down_pow2(x:u32)->u32{ if x==0{0}else{1<<(31-x.leading_zeros())} }
fn round_up_pow2(x:u32)->u32{ if x<=1{1}else{1<<(32-(x-1).leading_zeros())} }
/// Local copy of the tile-size heuristic (tile.cpp) so this file is standalone.
pub fn tile_calculate_best_size(accel_rt:bool,image:(i32,i32),num_samples:i32,
        max_states:i32,scrambling:f32)->TileSize{
    if max_states==1 { return TileSize{width:1,height:1,num_samples:1}; }
    if max_states as i64>=image.0 as i64*image.1 as i64*num_samples as i64 {
        return TileSize{width:image.0,height:image.1,num_samples}; }
    let mut t=TileSize::default(); let per=max_states/num_samples.max(1);
    if scrambling<0.9 && accel_rt {
        t.width=image.0.min(max_states);
        t.height=image.1.min((max_states/t.width.max(1)).max(1));
    } else if per!=0 { let s=round_down_pow2((per as f64).sqrt().round() as u32) as i32;
        t.width=s; t.height=s; } else { t.width=1; t.height=1; }
    if num_samples==1 { t.num_samples=1; } else {
        t.num_samples=(round_up_pow2(((num_samples/2) as f64).sqrt().round() as u32) as i32)
            .min(num_samples).min(max_states/(t.width*t.height).max(1)); }
    t }
#[derive(Debug,Default)]
pub struct WorkTileScheduler { pub accelerated_rt:bool, pub max_num_path_states:i32,
    pub image_full_offset_px:(i32,i32), pub image_size_px:(i32,i32),
    pub offset:i32, pub stride:i32, pub scrambling_distance:f32,
    pub sample_start:i32, pub samples_num:i32, pub sample_offset:i32,
    pub tile_size:TileSize, pub num_tiles_x:i32, pub num_tiles_y:i32,
    pub total_tiles_num:i32, pub num_tiles_per_sample_range:i32,
    pub next_work_index:i32, pub total_work_size:i32 }
impl WorkTileScheduler {
    pub fn new()->Self{ Self::default() }
    pub fn set_accelerated_rt(&mut self,v:bool){ self.accelerated_rt=v; }
    pub fn set_max_num_path_states(&mut self,v:i32){ self.max_num_path_states=v; }
    pub fn reset(&mut self,p:&BufferParams,sample_start:i32,samples_num:i32,
            sample_offset:i32,scrambling_distance:f32){
        self.image_full_offset_px=(p.full_x,p.full_y);
        self.image_size_px=(p.width,p.height);
        self.scrambling_distance=scrambling_distance;
        self.offset=p.offset; self.stride=p.stride;
        self.sample_start=sample_start; self.samples_num=samples_num;
        self.sample_offset=sample_offset; self.reset_scheduler_state(); }
    fn reset_scheduler_state(&mut self){
        self.tile_size=tile_calculate_best_size(self.accelerated_rt,self.image_size_px,
            self.samples_num,self.max_num_path_states,self.scrambling_distance);
        let states=self.tile_size.width*self.tile_size.height*self.tile_size.num_samples;
        if states==0 { self.num_tiles_x=0; self.num_tiles_y=0;
            self.num_tiles_per_sample_range=0; }
        else { self.num_tiles_x=divide_up(self.image_size_px.0,self.tile_size.width);
            self.num_tiles_y=divide_up(self.image_size_px.1,self.tile_size.height);
            self.num_tiles_per_sample_range=
                divide_up(self.samples_num,self.tile_size.num_samples); }
        self.total_tiles_num=self.num_tiles_x*self.num_tiles_y;
        self.next_work_index=0;
        self.total_work_size=self.total_tiles_num*self.num_tiles_per_sample_range; }
    /// Next tile, or None when exhausted / when it exceeds `max_work_size`
    /// (in which case it stays queued for a later caller).
    pub fn get_work(&mut self,max_work_size:i32)->Option<KernelWorkTile>{
        debug_assert_ne!(self.max_num_path_states,0);
        let work_index=self.next_work_index; self.next_work_index+=1;
        if work_index>=self.total_work_size { return None; }
        let sample_range_index=work_index%self.num_tiles_per_sample_range;
        let start_sample=sample_range_index*self.tile_size.num_samples;
        let tile_index=work_index/self.num_tiles_per_sample_range;
        let tile_y=tile_index/self.num_tiles_x;
        let tile_x=tile_index-tile_y*self.num_tiles_x;
        let mut t=KernelWorkTile{ x:tile_x*self.tile_size.width,
            y:tile_y*self.tile_size.height, w:self.tile_size.width,
            h:self.tile_size.height,
            start_sample:self.sample_start+start_sample,
            num_samples:self.tile_size.num_samples.min(self.samples_num-start_sample),
            sample_offset:self.sample_offset, offset:self.offset, stride:self.stride };
        t.w=t.w.min(self.image_size_px.0-t.x); t.h=t.h.min(self.image_size_px.1-t.y);
        t.x+=self.image_full_offset_px.0; t.y+=self.image_full_offset_px.1;
        let size=t.w*t.h*t.num_samples; debug_assert!(size>0);
        if max_work_size!=0 && size>max_work_size {
            self.next_work_index-=1; return None; }
        Some(t) }
}
#[cfg(test)] mod tests { use super::*;
  #[test] fn covers_image_and_samples(){ let mut s=WorkTileScheduler::new();
    s.set_max_num_path_states(256);
    s.reset(&BufferParams{width:32,height:32,stride:32,..Default::default()},0,16,0,1.0);
    let mut total=0i64; while let Some(t)=s.get_work(0){
        total+=t.w as i64*t.h as i64*t.num_samples as i64; }
    assert_eq!(total,32*32*16); }
  #[test] fn max_work_size_defers(){ let mut s=WorkTileScheduler::new();
    s.set_max_num_path_states(4096);
    s.reset(&BufferParams{width:64,height:64,stride:64,..Default::default()},0,4,0,1.0);
    assert!(s.get_work(1).is_none()); assert!(s.get_work(0).is_some()); } }
