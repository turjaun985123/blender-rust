//! Rust conversion of upstream Blender file `source/blender/geometry/tests/GEO_interpolate_curves_test.cc` (write-only batch GEO1).
//! Self-contained: local stand-in types replace BKE/DNA/BLI dependencies.

pub const ORIGINAL_PATH: &str = "source/blender/geometry/tests/GEO_interpolate_curves_test.cc";
pub const ORIGINAL_LINES: u32 = 291;
pub const STATUS: &str = "written";


#[derive(Clone,Debug,Default,PartialEq)]
pub struct CurvesGeometry{pub offsets:Vec<i32>,pub cyclic:Vec<bool>,pub test_index:Vec<i32>,
 pub positions:Vec<[f32;3]>}
impl CurvesGeometry{
 pub fn new(offsets:&[i32],cyclic:&[bool])->Self{
  assert!(!offsets.is_empty()&&cyclic.len()==offsets.len()-1);
  let points=*offsets.last().unwrap() as usize;
  Self{offsets:offsets.to_vec(),cyclic:cyclic.to_vec(),
   test_index:(0..points as i32).collect(),positions:vec![[0.0;3];points]}}
 pub fn points_num(&self)->usize{self.test_index.len()}
 pub fn curves_num(&self)->usize{self.cyclic.len()}
 pub fn points_by_curve(&self,curve:usize)->std::ops::Range<usize>{
  self.offsets[curve] as usize..self.offsets[curve+1] as usize}}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum TestCurveShape{Zero,Circle,Eight,Helix}
pub fn create_test_shape(shape:TestCurveShape,positions:&mut[[f32;3]]){
 let n=positions.len();
 for i in 0..n{
  positions[i]=match shape{
   TestCurveShape::Zero=>[0.0;3],
   TestCurveShape::Circle=>{let a=2.0*std::f32::consts::PI*i as f32/n as f32;[a.cos(),a.sin(),0.0]}
   TestCurveShape::Eight=>{let a=2.0*std::f32::consts::PI*i as f32/n as f32;[a.cos(),(2.0*a).sin(),0.0]}
   TestCurveShape::Helix=>{let factor=3.0*i as f32/(n-1) as f32;
    let a=2.0*std::f32::consts::PI*factor;[a.cos(),a.sin(),0.3*factor]}};}}
pub fn create_test_curves(offsets:&[i32],cyclic:&[bool],shape:TestCurveShape)->CurvesGeometry{
 let mut curves=CurvesGeometry::new(offsets,cyclic);
 for curve in 0..curves.curves_num(){
  let range=curves.points_by_curve(curve);
  create_test_shape(shape,&mut curves.positions[range]);}
 curves}
fn dist(a:[f32;3],b:[f32;3])->f32{
 ((a[0]-b[0]).powi(2)+(a[1]-b[1]).powi(2)+(a[2]-b[2]).powi(2)).sqrt()}
/// Resample one curve by arc length into `indices`/`factors` (segment start
/// index within the curve and interpolation factor along that segment).
pub fn sample_curve_padded(curves:&CurvesGeometry,curve_index:usize,cyclic:bool,reverse:bool,
 indices:&mut[i32],factors:&mut[f32]){
 let range=curves.points_by_curve(curve_index);
 let src_len=range.end-range.start;
 let dst_len=indices.len();
 if dst_len==0||src_len==0{return;}
 let order:Vec<usize>=if reverse{(0..src_len).rev().collect()}else{(0..src_len).collect()};
 let pos=|local:usize|curves.positions[range.start+local];
 let seg_count=if cyclic{src_len}else{src_len-1};
 let mut lengths=Vec::new();let mut total=0.0f32;
 for s in 0..seg_count{
  let a=order[s];let b=order[(s+1)%src_len];
  let l=dist(pos(a),pos(b));lengths.push(l);total+=l;}
 if total<=0.0{
  for k in 0..dst_len{indices[k]=order[(k*src_len/dst_len).min(src_len-1)] as i32;factors[k]=0.0;}
  return;}
 for k in 0..dst_len{
  let fraction=if cyclic{k as f32/dst_len as f32}
   else if dst_len==1{0.0}else{k as f32/(dst_len-1) as f32};
  let target=fraction*total;
  let mut accumulated=0.0f32;let mut placed=false;
  for s in 0..seg_count{
   if target<accumulated+lengths[s]||s+1==seg_count{
    if !cyclic&&k+1==dst_len{indices[k]=order[src_len-1] as i32;factors[k]=0.0;}
    else{indices[k]=order[s] as i32;
     factors[k]=if lengths[s]>0.0{(target-accumulated)/lengths[s]}else{0.0};}
    placed=true;break;}
   accumulated+=lengths[s];}
  if !placed{indices[k]=order[src_len-1] as i32;factors[k]=0.0;}}}
pub fn test_sample_curve(curves:&CurvesGeometry,curve_index:usize,reverse:bool,
 expected_indices:&[i32],expected_factors:&[f32])->Result<(),String>{
 let cyclic=curves.cyclic[curve_index];
 let mut indices=vec![-9999;expected_indices.len()];
 let mut factors=vec![-12345.6;expected_factors.len()];
 sample_curve_padded(curves,curve_index,cyclic,reverse,&mut indices,&mut factors);
 if indices!=expected_indices{return Err(format!("indices {indices:?} != {expected_indices:?}"));}
 for(i,(f,e))in factors.iter().zip(expected_factors).enumerate(){
  if (f-e).abs()>1e-4{return Err(format!("factor {i}: {f} != {e}"));}}
 Ok(())}
#[cfg(test)]mod tests{use super::*;
fn curves()->CurvesGeometry{create_test_curves(&[0,1,3,13,14,16,26],
 &[false,false,false,true,true,true],TestCurveShape::Eight)}
#[test]fn empty_output(){let c=create_test_curves(&[0,1,3],&[false,false],TestCurveShape::Eight);
 test_sample_curve(&c,0,false,&[],&[]).unwrap();test_sample_curve(&c,1,false,&[],&[]).unwrap();}
#[test]fn same_length(){let c=curves();
 test_sample_curve(&c,1,true,&[1,0],&[0.0,0.0]).unwrap();
 test_sample_curve(&c,2,false,&[0,1,2,3,4,5,6,7,8,9],&[0.0;10]).unwrap();
 test_sample_curve(&c,5,true,&[9,8,7,6,5,4,3,2,1,0],&[0.0;10]).unwrap();}
#[test]fn shorter(){let c=curves();
 test_sample_curve(&c,2,false,&[0,2,5,9],&[0.0,0.82178,0.88113,0.0]).unwrap();
 test_sample_curve(&c,2,true,&[9,5,2,0],&[0.0,0.88113,0.82178,0.0]).unwrap();
 test_sample_curve(&c,5,false,&[0,2,5,7],&[0.0,0.5,0.0,0.5]).unwrap();
 test_sample_curve(&c,5,true,&[9,6,4,1],&[0.0,0.50492,0.0,0.50492]).unwrap();}
#[test]fn longer(){let c=curves();
 test_sample_curve(&c,1,false,&[0,0,0,0,0,0,0,0,0,0,0,1],
  &[0.0,0.09091,0.18182,0.27273,0.36364,0.45455,0.54545,0.63636,0.72727,0.81818,0.90909,0.0]).unwrap();
 test_sample_curve(&c,2,false,&[0,1,2,2,3,4,5,6,6,7,8,9],
  &[0.0,0.0,0.0,0.5,0.0,0.0,0.0,0.0,0.5,0.0,0.0,0.0]).unwrap();
 test_sample_curve(&c,4,false,&[0,0,0,0,0,0,1,1,1,1,1,1],
  &[0.0,0.16667,0.33333,0.5,0.66667,0.83333,0.0,0.16667,0.33333,0.5,0.66667,0.83333]).unwrap();
 test_sample_curve(&c,5,true,&[9,8,7,6,6,5,4,3,2,1,1,0],
  &[0.0,0.0,0.0,0.5,0.0,0.0,0.0,0.0,0.0,0.0,0.5,0.0]).unwrap();}
#[test]fn zero_length(){let c=create_test_curves(&[0,10,20],&[false,true],TestCurveShape::Zero);
 test_sample_curve(&c,0,false,&[0,1,2,3,4,5,6,7,8,9],&[0.0;10]).unwrap();
 test_sample_curve(&c,1,false,&[0,1,2,3,4,5,6,7,8,9],&[0.0;10]).unwrap();}}
