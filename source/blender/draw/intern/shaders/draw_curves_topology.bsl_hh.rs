//! Rust equivalent of upstream `source/blender/draw/intern/shaders/draw_curves_topology.bsl.hh` (write-only conversion).

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/shaders/draw_curves_topology.bsl.hh";
pub const ORIGINAL_LINES: u32 = 105;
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
pub const STAGE:ShaderStage=ShaderStage::Compute;
pub const BINDINGS:&[Binding]=&[
    Binding{slot:0,kind:"storage",name:"evaluated_offsets_buf",access:Access::Read},
    Binding{slot:1,kind:"storage",name:"curves_cyclic_buf",access:Access::Read},
    Binding{slot:2,kind:"storage",name:"indirection_buf",access:Access::Write},
];
pub const PUSH_CONSTANTS:&[&str]=&[
    "curves_start","curves_count","is_ribbon_topology","use_cyclic"];
pub const PIPELINE:Pipeline=Pipeline{name:"draw_curves_topology",
    stages:&[ShaderStage::Compute],local_size:Some([CURVES_PER_THREADGROUP,1,1])};
pub const SHADER_SOURCE:&str=r#"
// One thread per curve writes the indirection entries: curve id at the
// start, negative segment offsets after it, a cyclic-pivot offset for the
// closing segment of cyclic curves, and INT_MAX restarts.
"#;
#[derive(Clone,Debug,Default)]
pub struct Topology{
    pub evaluated_offsets_buf:Vec<i32>,
    pub curves_cyclic_buf:Vec<u32>,
    pub indirection_buf:Vec<i32>,
    pub curves_start:i32,pub curves_count:i32,
    pub is_ribbon_topology:bool,pub use_cyclic:bool,
}
pub fn load_bool(buf:&[u32],index:usize)->bool{
    // Packed bytes, little-endian within each word.
    let word=buf[index/4];
    (word>>((index%4)*8))&0xff!=0
}
impl Topology{
    pub fn eval_topology(&mut self,global_id:u32){
        if global_id>=self.curves_count as u32{return;}
        let curve_id=global_id+self.curves_start as u32;
        let is_curve_cyclic=self.use_cyclic
            && load_bool(&self.curves_cyclic_buf,curve_id as usize);
        let start=self.evaluated_offsets_buf[curve_id as usize];
        let end=self.evaluated_offsets_buf[curve_id as usize+1];
        let mut index_start=start;
        let mut num_segment=end-start;
        if self.use_cyclic{
            index_start+=curve_id as i32;
            num_segment+=1;
        }
        const CYCLIC_PIVOT:i32=i32::MAX/2;
        const END_OF_CURVE:i32=i32::MAX;
        let count=num_segment+if self.is_ribbon_topology{1}else{-1};
        index_start+=if self.is_ribbon_topology{curve_id as i32}
            else{-(curve_id as i32)};
        for i in 0..count{
            let value=if i==0{curve_id as i32}else{-i};
            let mut is_restart=false;
            let mut is_cyclic_last=false;
            if self.use_cyclic{
                if self.is_ribbon_topology{
                    is_cyclic_last=i==count-2;
                    is_restart=if is_curve_cyclic{i==count-1}else{i>=count-2};
                } else {
                    is_cyclic_last=i==count-1;
                    is_restart=!is_curve_cyclic && i==count-1;
                }
            } else if self.is_ribbon_topology{
                is_restart=i==count-1;
            }
            self.indirection_buf[(index_start+i) as usize]=if is_restart{
                END_OF_CURVE
            } else if is_cyclic_last{
                value-CYCLIC_PIVOT
            } else {value};
        }
    }
    pub fn dispatch(&mut self){
        for id in 0..self.curves_count as u32{self.eval_topology(id);}
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test] fn ribbon_indirection(){
        let mut t=Topology{evaluated_offsets_buf:vec![0,3],
            curves_cyclic_buf:vec![0],indirection_buf:vec![0;8],
            curves_start:0,curves_count:1,is_ribbon_topology:true,
            use_cyclic:false};
        t.dispatch();
        assert_eq!(&t.indirection_buf[..4],&[0,-1,-2,i32::MAX]);
    }
    #[test] fn cylinder_indirection(){
        let mut t=Topology{evaluated_offsets_buf:vec![0,3],
            curves_cyclic_buf:vec![0],indirection_buf:vec![0;8],
            curves_start:0,curves_count:1,is_ribbon_topology:false,
            use_cyclic:false};
        t.dispatch();
        assert_eq!(&t.indirection_buf[..2],&[0,-1]);
    }
}
