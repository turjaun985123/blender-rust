//! Rust equivalent of upstream `intern/cycles/util/ies.h` (write-only conversion).
pub const ORIGINAL_PATH: &str = "intern/cycles/util/ies.h";
pub const ORIGINAL_LINES: u32 = 43;
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
#[repr(i32)] pub enum IesType{TypeC=1,TypeB=2,TypeA=3}
impl IesType{pub fn from_i32(v:i32)->Option<Self>{match v{1=>Some(Self::TypeC),2=>Some(Self::TypeB),3=>Some(Self::TypeA),_=>None}}}
#[derive(Clone,Debug,Default)]
pub struct IesFile{pub v_angles:Vec<f32>,pub h_angles:Vec<f32>,
 pub intensity:Vec<Vec<f32>>,pub ies_type:Option<IesType>}

impl IesFile{pub fn new()->Self{Self::default()}
 pub fn clear(&mut self){self.intensity.clear();self.v_angles.clear();self.h_angles.clear();}
 pub fn packed_size(&self)->usize{if self.v_angles.is_empty()||self.h_angles.is_empty(){0}
  else{2+self.h_angles.len()+self.v_angles.len()+self.h_angles.len()*self.v_angles.len()}}}
#[cfg(test)] mod tests{use super::*;
 #[test] fn type_values(){assert_eq!(IesType::TypeA as i32,3);assert_eq!(IesType::TypeB as i32,2);
  assert_eq!(IesType::TypeC as i32,1);assert_eq!(IesFile::new().packed_size(),0);}}
