//! Freestyle stroke: CurveIterators header.
//! Self-contained Rust port (stand-ins for cross-file types).

pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/stroke/CurveIterators.h";
pub const ORIGINAL_LINES: u32 = 290;
pub const STATUS: &str = "written";


#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct CurvePoint{pub point:(f32,f32),pub curvilinear_abscissa:f32,pub attribute:f32}
impl CurvePoint{pub fn new(x:f32,y:f32)->Self{Self{point:(x,y),curvilinear_abscissa:0.0,attribute:0.0}}}
pub fn with_abscissas(points:&[(f32,f32)])->Vec<CurvePoint>{let mut acc=0.0;points.iter().enumerate().map(|(i,p)|{if i>0{acc+=((p.0-points[i-1].0).powi(2)+(p.1-points[i-1].1).powi(2)).sqrt();}CurvePoint{point:*p,curvilinear_abscissa:acc,attribute:0.0}}).collect()}

#[derive(Clone,Debug,PartialEq)] pub struct CurvePointIterator{pub points:Vec<CurvePoint>,pub index:usize,pub step:f32}
impl Default for CurvePointIterator{fn default()->Self{Self{points:vec![],index:0,step:0.0}}}
impl CurvePointIterator{pub fn new(points:Vec<CurvePoint>,step:f32)->Self{Self{points,index:0,step}}
 pub fn copy(&self)->Self{self.clone()} pub fn get_exact_type_name(&self)->&'static str{"CurvePointIterator"}
 pub fn is_begin(&self)->bool{self.index==0} pub fn is_end(&self)->bool{self.index>=self.points.len()}
 pub fn current(&self)->Option<&CurvePoint>{self.points.get(self.index)}
 pub fn current_mut(&mut self)->Option<&mut CurvePoint>{self.points.get_mut(self.index)}
 pub fn increment(&mut self)->i32{if self.is_end(){-1}else if self.step<=0.0{self.index+=1;0}else{let target=self.points[self.index].curvilinear_abscissa+self.step;while self.index<self.points.len()&&self.points[self.index].curvilinear_abscissa<target{self.index+=1;}0}}
 pub fn decrement(&mut self)->i32{if self.index==0{-1}else{self.index-=1;0}}
 pub fn t(&self)->f32{self.index as f32} pub fn u(&self)->f32{self.current().map(|p|p.curvilinear_abscissa).unwrap_or(0.0)}
}
impl Iterator for CurvePointIterator{type Item=CurvePoint; fn next(&mut self)->Option<Self::Item>{let cur=self.current().copied();if cur.is_some(){self.increment();}cur}}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn behaviour() { let pts=with_abscissas(&[(0.0,0.0),(3.0,4.0)]); let mut it=CurvePointIterator::new(pts,0.0); assert_eq!(it.get_exact_type_name(),"CurvePointIterator"); assert_eq!(it.next().unwrap().point,(0.0,0.0)); assert_eq!(it.u(),5.0); }
}
