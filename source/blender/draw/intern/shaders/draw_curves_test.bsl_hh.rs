//! Rust equivalent of upstream `source/blender/draw/intern/shaders/draw_curves_test.bsl.hh` (write-only conversion).

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/shaders/draw_curves_test.bsl.hh";
pub const ORIGINAL_LINES: u32 = 40;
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

pub const BINDINGS:&[Binding]=&[
    Binding{slot:0,kind:"storage",name:"result_pos_buf",access:Access::Write},
    Binding{slot:1,kind:"storage",name:"result_indices_buf",access:Access::Write},
];
pub const PIPELINE:Pipeline=Pipeline{name:"draw_curves_test",
    stages:&[ShaderStage::Vertex,ShaderStage::Fragment],local_size:None};
pub const SHADER_SOURCE:&str=r#"
// Vertex stage writes decoded curve point data to storage buffers for
// test readback; fragment stage is empty. Position output is zero.
"#;
#[derive(Clone,Copy,Debug,Default)]
pub struct CurvePoint{pub p:[f32;3],pub point_id:i32,pub curve_id:i32,
    pub curve_segment:i32,pub azimuthal_offset:f32}
#[derive(Clone,Debug,Default)]
pub struct Test{pub result_pos_buf:Vec<f32>,pub result_indices_buf:Vec<[i32;4]>}
impl Test{
    pub fn vert(&mut self,pt:CurvePoint,vert_id:usize)->[f32;4]{
        self.result_pos_buf[vert_id]=pt.p[0];
        self.result_indices_buf[vert_id]=[
            pt.point_id,pt.curve_id,pt.curve_segment,pt.azimuthal_offset as i32];
        [0.0;4]
    }
    pub fn frag(&self){}
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test] fn vert_writes_results(){
        let mut t=Test{result_pos_buf:vec![0.0;2],
            result_indices_buf:vec![[0;4];2]};
        let out=t.vert(CurvePoint{p:[1.5,0.0,0.0],point_id:3,curve_id:1,
            curve_segment:2,azimuthal_offset:-1.0},1);
        assert_eq!(out,[0.0;4]);
        assert_eq!(t.result_pos_buf[1],1.5);
        assert_eq!(t.result_indices_buf[1],[3,1,2,-1]);
        t.frag();
    }
}
