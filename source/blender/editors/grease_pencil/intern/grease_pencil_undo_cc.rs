//! Rust conversion of `source/blender/editors/grease_pencil/intern/grease_pencil_undo.cc` (upstream commit 7d892b4e).
//! Editor convention: definition tables plus substantive logic over
//! stand-ins; UI/RNA/depsgraph execution is recorded as actions.
pub const ORIGINAL_PATH: &str = "source/blender/editors/grease_pencil/intern/grease_pencil_undo.cc";
pub const ORIGINAL_LINES: u32 = 422;
pub const STATUS: &str = "written-partial: memfile chunk IO and ID remapping recorded as actions; geometry stored as owned snapshots rather than CurvesGeometry copies";

use std::collections::HashMap;
#[derive(Clone,Debug,Default,PartialEq)]pub struct DrawingGeometry{pub positions:Vec<[f32;3]>,pub curve_offsets:Vec<usize>,pub cyclic:Vec<bool>,pub material:Vec<i32>}
impl DrawingGeometry{pub fn points_num(&self)->usize{self.positions.len()}pub fn curves_num(&self)->usize{self.cyclic.len()}
 pub fn is_valid(&self)->bool{self.curve_offsets.first()==Some(&0)&&self.curve_offsets.last()==Some(&self.positions.len())&&self.curve_offsets.windows(2).all(|w|w[0]<=w[1])}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum StepEncodeStatus{Ok,NoData}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum StepDecodeStatus{Ok,NoData,Invalid}
#[derive(Clone,Debug,PartialEq)]
pub enum StepDrawingGeometryBase{Geometry(DrawingGeometry),Reference{object_id:u64,drawing_index:usize}}
impl StepDrawingGeometryBase{
 pub fn is_reference(&self)->bool{matches!(self,Self::Reference{..})}
 pub fn geometry(&self)->Option<&DrawingGeometry>{if let Self::Geometry(g)=self{Some(g)}else{None}}}
pub type StepDrawingGeometry=DrawingGeometry;
#[derive(Clone,Debug,PartialEq)]pub struct StepDrawingReference{pub object_id:u64,pub drawing_index:usize}
#[derive(Clone,Debug,Default)]
pub struct StepObject{pub object_id:u64,pub grease_pencil_id:u64,pub drawings:Vec<StepDrawingGeometryBase>,pub active_layer:Option<usize>,pub active_frame:i32}
impl StepObject{
 pub fn encode_from(&mut self,geometries:&[DrawingGeometry],use_reference:bool,ref_object:u64){
  self.drawings=geometries.iter().enumerate().map(|(i,g)|if use_reference{StepDrawingGeometryBase::Reference{object_id:ref_object,drawing_index:i}}else{StepDrawingGeometryBase::Geometry(g.clone())}).collect();}
 pub fn decode_into(&self,references:&HashMap<u64,Vec<DrawingGeometry>>)->Result<Vec<DrawingGeometry>,StepDecodeStatus>{
  let mut out=Vec::new();for d in &self.drawings{match d{
   StepDrawingGeometryBase::Geometry(g)=>{if !g.is_valid(){return Err(StepDecodeStatus::Invalid);}out.push(g.clone());}
   StepDrawingGeometryBase::Reference{object_id,drawing_index}=>{
     let g=references.get(object_id).and_then(|v|v.get(*drawing_index)).ok_or(StepDecodeStatus::NoData)?;
     out.push(g.clone());}}}Ok(out)}}
#[derive(Clone,Debug,Default)]
pub struct GreasePencilUndoStep{pub name:String,pub objects:Vec<StepObject>,pub is_applied:bool}
impl GreasePencilUndoStep{
 pub fn new(name:&str)->Self{Self{name:name.into(),objects:vec![],is_applied:false}}
 pub fn step_encode(&mut self,objects:Vec<StepObject>)->StepEncodeStatus{
  if objects.is_empty(){return StepEncodeStatus::NoData;}self.objects=objects;StepEncodeStatus::Ok}
 pub fn step_decode(&mut self,references:&HashMap<u64,Vec<DrawingGeometry>>)->(StepDecodeStatus,Vec<(u64,Vec<DrawingGeometry>)>,Vec<Action>){
  let mut out=Vec::new();for o in &self.objects{match o.decode_into(references){
   Ok(g)=>out.push((o.object_id,g)),Err(s)=>return (s,vec![],vec![])}}
  self.is_applied=true;(StepDecodeStatus::Ok,out,vec![Action::TagDepsgraph,Action::Notifier("NC_ID|NA_EDITED")])}
 pub fn step_free(&mut self){self.objects.clear();self.is_applied=false;}
 pub fn foreach_id_ref<F:FnMut(u64,&str)>(&self,mut f:F){
  for o in &self.objects{f(o.object_id,"object");f(o.grease_pencil_id,"grease_pencil");
   for d in &o.drawings{if let StepDrawingGeometryBase::Reference{object_id,..}=d{f(*object_id,"drawing_reference");}}}}
 pub fn remap_ids(&mut self,map:&HashMap<u64,u64>){
  for o in &mut self.objects{if let Some(&n)=map.get(&o.object_id){o.object_id=n;}
   if let Some(&n)=map.get(&o.grease_pencil_id){o.grease_pencil_id=n;}
   for d in &mut o.drawings{if let StepDrawingGeometryBase::Reference{object_id,..}=d{if let Some(&n)=map.get(object_id){*object_id=n;}}}}}
 pub fn memory_estimate(&self)->usize{self.objects.iter().flat_map(|o|&o.drawings).map(|d|match d{
   StepDrawingGeometryBase::Geometry(g)=>g.positions.len()*12+g.curve_offsets.len()*8+64,
   StepDrawingGeometryBase::Reference{..}=>16}).sum()}}
#[derive(Clone,Debug,PartialEq)]pub enum Action{TagDepsgraph,Notifier(&'static str),MemfileWrite,MemfileRead}
#[derive(Clone,Debug)]pub struct UndoTypeDef{pub name:&'static str,pub poll:&'static str,pub encode:&'static str,pub decode:&'static str,pub free:&'static str,pub foreach_id_ref:&'static str}
pub const ED_UNDOSYS_TYPE_GREASE_PENCIL:UndoTypeDef=UndoTypeDef{name:"Grease Pencil",poll:"grease_pencil_object_mode",encode:"step_encode",decode:"step_decode",free:"step_free",foreach_id_ref:"foreach_ID_ref"};
pub fn ed_undosys_type_grease_pencil()->&'static UndoTypeDef{&ED_UNDOSYS_TYPE_GREASE_PENCIL}
/// Encode to a flat byte buffer (stand-in for memfile chunks) and back.
pub fn encode_bytes(step:&GreasePencilUndoStep)->Vec<u8>{
 let mut b=Vec::new();b.extend_from_slice(&(step.objects.len()as u32).to_le_bytes());
 for o in &step.objects{b.extend_from_slice(&o.object_id.to_le_bytes());b.extend_from_slice(&o.grease_pencil_id.to_le_bytes());
  b.extend_from_slice(&(o.drawings.len()as u32).to_le_bytes());
  for d in &o.drawings{match d{
   StepDrawingGeometryBase::Geometry(g)=>{b.push(0);b.extend_from_slice(&(g.positions.len()as u32).to_le_bytes());
     for p in &g.positions{for v in p{b.extend_from_slice(&v.to_le_bytes());}}}
   StepDrawingGeometryBase::Reference{object_id,drawing_index}=>{b.push(1);b.extend_from_slice(&object_id.to_le_bytes());b.extend_from_slice(&(*drawing_index as u32).to_le_bytes());}}}}
 b}
pub fn decode_bytes(bytes:&[u8])->Result<GreasePencilUndoStep,StepDecodeStatus>{
 let mut cur=Cursor{bytes,pos:0};let n=cur.u32()?;let mut step=GreasePencilUndoStep::new("decoded");
 for _ in 0..n{let object_id=cur.u64()?;let grease_pencil_id=cur.u64()?;let dn=cur.u32()?;
  let mut drawings=Vec::new();
  for _ in 0..dn{match cur.u8()?{0=>{let pn=cur.u32()?;let mut positions=Vec::new();
      for _ in 0..pn{positions.push([cur.f32()?,cur.f32()?,cur.f32()?]);}
      drawings.push(StepDrawingGeometryBase::Geometry(DrawingGeometry{curve_offsets:vec![0,positions.len()],cyclic:vec![false],material:vec![0],positions}));}
    1=>{let object_id=cur.u64()?;let drawing_index=cur.u32()?as usize;drawings.push(StepDrawingGeometryBase::Reference{object_id,drawing_index});}
    _=>return Err(StepDecodeStatus::Invalid)}}
  step.objects.push(StepObject{object_id,grease_pencil_id,drawings,active_layer:None,active_frame:0});}
 Ok(step)}
struct Cursor<'a>{bytes:&'a[u8],pos:usize}
impl Cursor<'_>{fn take(&mut self,n:usize)->Result<&[u8],StepDecodeStatus>{let s=self.bytes.get(self.pos..self.pos+n).ok_or(StepDecodeStatus::Invalid)?;self.pos+=n;Ok(s)}
 fn u8(&mut self)->Result<u8,StepDecodeStatus>{Ok(self.take(1)?[0])}
 fn u32(&mut self)->Result<u32,StepDecodeStatus>{Ok(u32::from_le_bytes(self.take(4)?.try_into().unwrap()))}
 fn u64(&mut self)->Result<u64,StepDecodeStatus>{Ok(u64::from_le_bytes(self.take(8)?.try_into().unwrap()))}
 fn f32(&mut self)->Result<f32,StepDecodeStatus>{Ok(f32::from_le_bytes(self.take(4)?.try_into().unwrap()))}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn roundtrip(){let mut s=GreasePencilUndoStep::new("draw");
  let g=DrawingGeometry{positions:vec![[1.0,2.0,3.0]],curve_offsets:vec![0,1],cyclic:vec![false],material:vec![0]};
  s.step_encode(vec![StepObject{object_id:7,grease_pencil_id:8,drawings:vec![StepDrawingGeometryBase::Geometry(g)],active_layer:None,active_frame:1}]);
  let d=decode_bytes(&encode_bytes(&s)).unwrap();assert_eq!(d.objects[0].object_id,7);
  let mut ids=vec![];d.foreach_id_ref(|id,_|ids.push(id));assert_eq!(ids,vec![7,8]);}}
