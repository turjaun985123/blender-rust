//! Rust equivalent of upstream `source/blender/draw/intern/shaders/draw_curves_length_intercept.bsl.hh` (write-only conversion).

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/shaders/draw_curves_length_intercept.bsl.hh";
pub const ORIGINAL_LINES: u32 = 69;
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ShaderStage{Vertex,Fragment,Compute,Library}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Access{Read,Write,ReadWrite}
#[derive(Clone,Debug)]
pub struct Binding{pub slot:i32,pub kind:&'static str,pub name:&'static str,
                   pub access:Access}
#[derive(Clone,Debug)]
pub struct Pipeline{pub name:&'static str,pub stages:&'static [ShaderStage],
                    pub local_size:Option<[u32;3]>}

pub const CURVES_PER_THREADGROUP:u32=64;
pub const EVALUATED_POINT_SLOT:i32=3;
pub const EVALUATED_POS_RAD_SLOT:i32=10;
pub const EVALUATED_TIME_SLOT:i32=8;
pub const CURVES_LENGTH_SLOT:i32=9;
pub const STAGE:ShaderStage=ShaderStage::Compute;
pub const BINDINGS:&[Binding]=&[
    Binding{slot:EVALUATED_POINT_SLOT,kind:"storage",
            name:"evaluated_points_by_curve_buf",access:Access::Read},
    Binding{slot:EVALUATED_POS_RAD_SLOT,kind:"storage",
            name:"evaluated_positions_radii_buf",access:Access::Read},
    Binding{slot:EVALUATED_TIME_SLOT,kind:"storage",
            name:"evaluated_time_buf",access:Access::ReadWrite},
    Binding{slot:CURVES_LENGTH_SLOT,kind:"storage",
            name:"curves_length_buf",access:Access::Write},
];
pub const PUSH_CONSTANTS:&[&str]=&["curves_start","curves_count","use_cyclic"];
pub const PIPELINE:Pipeline=Pipeline{name:"draw_curves_evaluate_length_intercept",
    stages:&[ShaderStage::Compute],local_size:Some([CURVES_PER_THREADGROUP,1,1])};
pub const SHADER_SOURCE:&str=r#"
// One thread per curve: accumulate segment lengths into the time buffer,
// normalize by total length, and store the total per curve.
"#;
pub type Float4=[f32;4];
#[derive(Clone,Debug,Default)]
pub struct EvalIntercept{
    pub evaluated_points_by_curve_buf:Vec<i32>,
    pub evaluated_positions_radii_buf:Vec<Float4>,
    pub evaluated_time_buf:Vec<f32>,
    pub curves_length_buf:Vec<f32>,
    pub curves_start:i32,pub curves_count:i32,pub use_cyclic:bool,
}
impl EvalIntercept{
    pub fn evaluate_length_and_time(&mut self,range:std::ops::Range<usize>,
                                    curve_index:usize){
        let mut distance_along=0.0f32;
        self.evaluated_time_buf[range.start]=0.0;
        for i in 1..range.len(){
            let p=range.start+i;
            let a=self.evaluated_positions_radii_buf[p];
            let b=self.evaluated_positions_radii_buf[p-1];
            distance_along+=((a[0]-b[0]).powi(2)+(a[1]-b[1]).powi(2)
                +(a[2]-b[2]).powi(2)).sqrt();
            self.evaluated_time_buf[p]=distance_along;
        }
        for i in 1..range.len(){
            self.evaluated_time_buf[range.start+i]/=distance_along;
        }
        self.curves_length_buf[curve_index]=distance_along;
    }
    pub fn eval_intercept(&mut self,global_id:u32){
        if global_id>=self.curves_count as u32{return;}
        let curve_index=global_id as i32+self.curves_start;
        let start=self.evaluated_points_by_curve_buf[curve_index as usize];
        let end=self.evaluated_points_by_curve_buf[curve_index as usize+1];
        let mut range=start as usize..end as usize;
        if self.use_cyclic{
            range=(range.start+curve_index as usize)
                ..(range.start+curve_index as usize+range.len()+1);
        }
        self.evaluate_length_and_time(range,curve_index as usize);
    }
    pub fn dispatch(&mut self){
        for id in 0..self.curves_count as u32{self.eval_intercept(id);}
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test] fn length_and_time(){
        let mut s=EvalIntercept{
            evaluated_points_by_curve_buf:vec![0,3],
            evaluated_positions_radii_buf:vec![
                [0.0,0.0,0.0,0.1],[3.0,0.0,0.0,0.1],[3.0,4.0,0.0,0.1]],
            evaluated_time_buf:vec![0.0;3],curves_length_buf:vec![0.0],
            curves_start:0,curves_count:1,use_cyclic:false};
        s.dispatch();
        assert_eq!(s.curves_length_buf[0],7.0);
        assert!((s.evaluated_time_buf[1]-3.0/7.0).abs()<1e-6);
        assert_eq!(s.evaluated_time_buf[2],1.0);
    }
}
