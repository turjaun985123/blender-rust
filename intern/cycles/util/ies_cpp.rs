//! Rust equivalent of upstream `intern/cycles/util/ies.cpp` (write-only conversion).
pub const ORIGINAL_PATH: &str = "intern/cycles/util/ies.cpp";
pub const ORIGINAL_LINES: u32 = 409;
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
#[repr(i32)] pub enum IesType{TypeC=1,TypeB=2,TypeA=3}
impl IesType{pub fn from_i32(v:i32)->Option<Self>{match v{1=>Some(Self::TypeC),2=>Some(Self::TypeB),3=>Some(Self::TypeA),_=>None}}}
#[derive(Clone,Debug,Default)]
pub struct IesFile{pub v_angles:Vec<f32>,pub h_angles:Vec<f32>,
 pub intensity:Vec<Vec<f32>>,pub ies_type:Option<IesType>}

impl IesFile{
 pub fn load(&mut self,text:&str)->bool{self.clear();
  if !self.parse(text)||!self.process(){self.clear();return false;}true}
 pub fn clear(&mut self){self.intensity.clear();self.v_angles.clear();self.h_angles.clear();}
 pub fn packed_size(&self)->usize{if self.v_angles.is_empty()||self.h_angles.is_empty(){0}
  else{2+self.h_angles.len()+self.v_angles.len()+self.h_angles.len()*self.v_angles.len()}}
 pub fn pack(&self,data:&mut[f32]){if self.v_angles.is_empty()||self.h_angles.is_empty(){return;}
  let mut i=0;data[i]=f32::from_bits(self.h_angles.len() as u32);i+=1;
  data[i]=f32::from_bits(self.v_angles.len() as u32);i+=1;
  for v in self.h_angles.iter().chain(&self.v_angles){data[i]=*v;i+=1;}
  for row in &self.intensity{for v in row.iter().take(self.v_angles.len()){data[i]=*v;i+=1;}}}
 fn parse(&mut self,text:&str)->bool{
  if text.is_empty(){return false;}
  let cleaned=text.replace(','," ");
  let Some(start)=cleaned.find("\nTILT=")else{return false};
  let mut p=Parser{text:cleaned,pos:start,error:false};
  if p.rest().starts_with("\nTILT=INCLUDE"){p.pos+=13;p.get_double();
   let n=p.get_long();for _ in 0..2*n.max(0){p.get_double();}}
  else{match p.rest()[1..].find('\n'){Some(k)=>p.pos+=1+k,None=>return false}}
  if p.eof(){return false;} p.pos+=1;
  p.get_long();p.get_double();let mut factor=p.get_double();
  let vnum=p.get_long();let hnum=p.get_long();
  self.ies_type=IesType::from_i32(p.get_long() as i32);
  if self.ies_type.is_none()||vnum<0||hnum<0{return false;}
  p.get_long();p.get_double();p.get_double();p.get_double();
  factor*=p.get_double();factor*=p.get_double();p.get_double();
  factor*=0.0706650768394; // candela to watt factor for a D65-like spectrum
  self.v_angles=(0..vnum).map(|_|p.get_double() as f32).collect();
  self.h_angles=(0..hnum).map(|_|p.get_double() as f32).collect();
  self.intensity=(0..hnum).map(|_|(0..vnum).map(|_|(factor*p.get_double()) as f32).collect()).collect();
  !p.error}
 fn process(&mut self)->bool{
  if self.h_angles.is_empty()||self.v_angles.is_empty(){return false;}
  match self.ies_type{Some(IesType::TypeA)=>self.process_type_a(),
   Some(IesType::TypeB)=>self.process_type_b(),Some(IesType::TypeC)=>self.process_type_c(),
   None=>return false}
  let k=std::f32::consts::PI/180.0;
  self.v_angles.iter_mut().for_each(|a|*a*=k);
  self.h_angles.iter_mut().for_each(|a|*a*=k);true}
 fn process_type_b(&mut self){
  // Transpose so the horizontal polar axis becomes the usual one.
  let mut ni=vec![vec![0.0;self.h_angles.len()];self.v_angles.len()];
  for i in 0..self.v_angles.len(){for j in 0..self.h_angles.len(){ni[i][j]=self.intensity[j][i];}}
  self.intensity=ni;std::mem::swap(&mut self.h_angles,&mut self.v_angles);
  if close(self.h_angles[0],0.0){let h=self.h_angles.clone();let inten=self.intensity.clone();
   self.h_angles=(1..h.len()).rev().map(|i|90.0-h[i]).chain(h.iter().map(|a|90.0+a)).collect();
   self.intensity=(1..h.len()).rev().map(|i|inten[i].clone()).chain(inten).collect();}
  else{self.h_angles.iter_mut().for_each(|a|*a+=90.0);}
  if close(self.v_angles[0],0.0){let v=self.v_angles.clone();
   self.v_angles=(1..v.len()).rev().map(|i|90.0-v[i]).chain(v.iter().map(|a|90.0+a)).collect();
   for row in &mut self.intensity{let old=row.clone();
    *row=(1..v.len()).rev().map(|j|old[j]).chain(old).collect();}}
  else{self.v_angles.iter_mut().for_each(|a|*a+=90.0);}}
 fn process_type_a(&mut self){
  self.v_angles.iter_mut().for_each(|a|*a+=90.0);
  let h=self.h_angles.clone();let inten=self.intensity.clone();
  self.h_angles=(0..h.len()).rev().map(|i|180.0-h[i]).collect();
  self.intensity=(0..h.len()).rev().map(|i|inten[i].clone()).collect();
  if close(h[0],0.0){for i in 1..h.len(){self.h_angles.push(180.0+h[i]);
   self.intensity.push(inten[i].clone());}}}
 fn process_type_c(&mut self){
  if close(self.h_angles[0],90.0){self.h_angles.iter_mut().for_each(|a|*a-=90.0);}
  if self.h_angles.len()==1{self.h_angles[0]=0.0;self.h_angles.push(360.0);
   let r=self.intensity[0].clone();self.intensity.push(r);}
  if close(*self.h_angles.last().unwrap(),90.0){let n=self.h_angles.len();
   for i in (0..n-1).rev(){let a=180.0-self.h_angles[i];self.h_angles.push(a);
    let r=self.intensity[i].clone();self.intensity.push(r);}}
  if close(*self.h_angles.last().unwrap(),180.0){let n=self.h_angles.len();
   for i in (0..n-1).rev(){let a=360.0-self.h_angles[i];self.h_angles.push(a);
    let r=self.intensity[i].clone();self.intensity.push(r);}}
  if close(self.h_angles[0],0.0)&&!close(*self.h_angles.last().unwrap(),360.0){
   let n=self.h_angles.len();let last=self.h_angles[n-1]-self.h_angles[n-2];
   let first=self.h_angles[1]-self.h_angles[0];let gap=360.0-self.h_angles[n-1];
   if close(last,gap)||close(first,gap){self.h_angles.push(360.0);
    let r=self.intensity[0].clone();self.intensity.push(r);}}}}
fn close(a:f32,b:f32)->bool{(a-b).abs()<1e-4}
struct Parser{text:String,pos:usize,error:bool}
impl Parser{fn rest(&self)->&str{&self.text[self.pos.min(self.text.len())..]}
 fn eof(&self)->bool{self.pos>=self.text.len()}
 fn token(&mut self)->Option<String>{
  let start=self.pos+self.rest().len()-self.rest().trim_start().len();
  if start>=self.text.len(){self.error=true;return None;}
  let end=self.text[start..].find(|c:char|c.is_whitespace())
   .map(|k|start+k).unwrap_or(self.text.len());
  let tok=self.text[start..end].to_string();self.pos=end;Some(tok)}
 fn get_double(&mut self)->f64{match self.token().and_then(|t|t.parse().ok()){
  Some(v)=>v,None=>{self.error=true;0.0}}}
 fn get_long(&mut self)->i64{match self.token().and_then(|t|t.parse::<i64>().ok()
   .or_else(||t.parse::<f64>().ok().map(|v|v as i64))){
  Some(v)=>v,None=>{self.error=true;0}}}}
#[cfg(test)] mod tests{use super::*;
 const SAMPLE:&str="IESNA\nTILT=NONE\n1 1000 1.0 3 1 1 1 0 0 0\n1 1 10\n0 90 180\n0\n100 50 0\n";
 #[test] fn loads_type_c(){let mut f=IesFile::default();assert!(f.load(SAMPLE));
  assert_eq!(f.h_angles.len(),2);assert_eq!(f.packed_size(),2+2+3+6);
  let mut d=vec![0.0;f.packed_size()];f.pack(&mut d);
  assert_eq!(d[0].to_bits(),2);assert!((f.v_angles[2]-std::f32::consts::PI).abs()<1e-6);}
 #[test] fn rejects_garbage(){let mut f=IesFile::default();assert!(!f.load("hello"));}}
