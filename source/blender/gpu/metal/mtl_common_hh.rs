//! Rust mirror of `source/blender/gpu/metal/mtl_common.hh`.
//! Backend logic over stand-in handles; native calls are recorded as Action enums.
//! Original wording/code not copied; behaviour re-expressed in Rust.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/metal/mtl_common.hh";
pub const ORIGINAL_LINES: u32 = 22;
pub const STATUS: &str = "written";

pub const MTL_FRAME_AVERAGE_COUNT:usize=15;
pub const MTL_MAX_DRAWABLES:usize=3;
pub const MTL_FORCE_WAIT_IDLE:bool=false;
pub const MTL_NUM_SAFE_FRAMES:usize=MTL_MAX_DRAWABLES+1;
pub const MTL_DEBUG_SHADER_ATTRIBUTES:bool=false;
pub struct RollingAverage{
    values:[f64;
    MTL_FRAME_AVERAGE_COUNT],index:usize,count:usize}
impl Default for RollingAverage{
    fn default()->Self{
        Self{
            values:[0.0;
            MTL_FRAME_AVERAGE_COUNT],index:0,count:0}
    }
}
impl RollingAverage{
    pub fn push(&mut self,v:f64){
        self.values[self.index]=v;
        self.index=(self.index+1)%MTL_FRAME_AVERAGE_COUNT;
        self.count=(self.count+1).min(MTL_FRAME_AVERAGE_COUNT);
    }
    pub fn average(&self)->f64{
        if self.count==0{
            0.0}
        else{
            self.values[..self.count].iter().sum::<f64>()/self.count as f64}
    }
}
pub struct SafeFrameRing{
    pub frame:usize}
impl SafeFrameRing{
    pub fn advance(&mut self)->usize{
        self.frame=(self.frame+1)%MTL_NUM_SAFE_FRAMES;
        self.frame}
}
#[cfg(test)] mod tests{
    use super::*;
    #[test]fn constants(){
        assert_eq!(MTL_NUM_SAFE_FRAMES,4);
    }
}
