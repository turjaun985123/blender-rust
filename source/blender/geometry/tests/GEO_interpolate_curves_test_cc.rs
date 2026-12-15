// Rust conversion of upstream Blender file `source/blender/geometry/tests/GEO_interpolate_curves_test.cc` (write-only batch GEO1).
// Self-contained: local stand-in types replace BKE/DNA/BLI dependencies.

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
/// Port of upstream `intern/interpolate_curves.cc`: this is *padded*
/// sampling, not plain arc-length resampling. When the destination has at
/// least as many points as the source, every source point keeps a sample
/// (factor 0) and the excess samples are distributed over the segments in
/// proportion to segment length (rounded); when it is shorter, samples are
/// placed equidistantly in sample-index space via `ceil` segment ranges.
fn build_point_to_sample_map(positions:&[[f32;3]],cyclic:bool,samples_num:usize)->Vec<f32>{
 let n=positions.len();
 let mut sample_by_point=vec![0.0f32;n+1];
 for i in 1..n{sample_by_point[i]=sample_by_point[i-1]+dist(positions[i-1],positions[i]);}
 sample_by_point[n]=if cyclic{sample_by_point[n-1]+dist(positions[n-1],positions[0])}
  else{sample_by_point[n-1]};
 // Zero-length source: uniform mapping by index as a fallback.
 if sample_by_point[n]<=1e-4{
  for(i,v)in sample_by_point.iter_mut().enumerate(){*v=i as f32;}}
 let total_length=sample_by_point[n];
 let length_to_sample_count=if total_length==0.0{0.0}
  else{samples_num as f32/total_length};
 for v in &mut sample_by_point{*v*=length_to_sample_count;}
 sample_by_point}
fn assign_samples_to_segments(num_dst_points:usize,positions:&[[f32;3]],cyclic:bool)
 ->Vec<usize>{
 let n=positions.len();
 debug_assert!(num_dst_points>=n);
 let num_free_samples=num_dst_points-n;
 let sample_by_point=build_point_to_sample_map(positions,cyclic,num_free_samples);
 let mut dst_sample_offsets=vec![0usize;n+1];
 let mut samples_start=0i32;
 for src_point_i in 0..n{
  dst_sample_offsets[src_point_i]=samples_start as usize;
  // Rounding distributes the free samples equally over all segments.
  let free_samples=sample_by_point[src_point_i+1].round() as i32
   -sample_by_point[src_point_i].round() as i32;
  samples_start+=1+free_samples;}
 // Also assigns any remaining samples in case of rounding error.
 dst_sample_offsets[n]=num_dst_points;
 dst_sample_offsets}
fn sample_positions_padded(positions:&[[f32;3]],cyclic:bool,
 indices:&mut[i32],factors:&mut[f32]){
 let num_dst_points=indices.len();
 debug_assert_eq!(factors.len(),num_dst_points);
 if num_dst_points==0{return;}
 if num_dst_points==1{indices[0]=0;factors[0]=0.0;return;}
 if positions.is_empty(){return;}
 if positions.len()==1{indices.fill(0);factors.fill(0.0);return;}
 if num_dst_points>=positions.len(){
  let dst_sample_offsets=assign_samples_to_segments(num_dst_points,positions,cyclic);
  for src_point_i in 0..positions.len(){
   let samples=dst_sample_offsets[src_point_i]..dst_sample_offsets[src_point_i+1];
   let count=samples.end-samples.start;
   for(sample_i,sample)in samples.enumerate(){
    indices[sample]=src_point_i as i32;
    factors[sample]=sample_i as f32/count as f32;}}}
 else{
  let sample_by_point=build_point_to_sample_map(positions,cyclic,
   num_dst_points-if cyclic{0}else{1});
  for src_point_i in 0..positions.len(){
   let sample_start=sample_by_point[src_point_i];
   let sample_end=sample_by_point[src_point_i+1];
   for sample in (sample_start.ceil() as i32)..(sample_end.ceil() as i32){
    let sample=sample as usize;
    indices[sample]=src_point_i as i32;
    factors[sample]=if sample_end==sample_start{0.0}
     else{(sample as f32-sample_start)/(sample_end-sample_start)};}}
  if !cyclic{
   *indices.last_mut().unwrap()=positions.len() as i32-1;
   *factors.last_mut().unwrap()=0.0;}}}
/// Upstream `reverse_samples`: remap samples taken on the reversed curve
/// back into the original index space (factor `f` in segment `i` becomes
/// factor `1-f` in segment `points_num-2-i`; factor-0 samples land on the
/// mirrored point; the last/cyclic segment is handled first).
fn reverse_samples(points_num:usize,indices:&mut[i32],factors:&mut[f32]){
 let mut reverse_indices=Vec::with_capacity(indices.len());
 let mut reverse_factors=Vec::with_capacity(factors.len());
 for(&index,&factor)in indices.iter().zip(factors.iter()){
  if index>=points_num as i32-1&&factor>0.0{
   reverse_indices.push(points_num as i32-1);
   reverse_factors.push(1.0-factor);}}
 for(&index,&factor)in indices.iter().zip(factors.iter()){
  let is_last_segment=index>=points_num as i32-1;
  if factor>0.0{
   if is_last_segment{continue;}
   reverse_indices.push(points_num as i32-2-index);
   reverse_factors.push(1.0-factor);}
  else{
   reverse_indices.push(points_num as i32-1-index);
   reverse_factors.push(0.0);}}
 indices.copy_from_slice(&reverse_indices);
 factors.copy_from_slice(&reverse_factors);}
pub fn sample_curve_padded(curves:&CurvesGeometry,curve_index:usize,cyclic:bool,reverse:bool,
 indices:&mut[i32],factors:&mut[f32]){
 let range=curves.points_by_curve(curve_index);
 let positions=&curves.positions[range];
 if reverse{
  let reverse_positions:Vec<[f32;3]>=positions.iter().rev().copied().collect();
  sample_positions_padded(&reverse_positions,cyclic,indices,factors);
  reverse_samples(positions.len(),indices,factors);}
 else{sample_positions_padded(positions,cyclic,indices,factors);}}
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
 test_sample_curve(&c,0,false,&[0],&[0.0]).unwrap();
 test_sample_curve(&c,0,true,&[0],&[0.0]).unwrap();
 test_sample_curve(&c,1,false,&[0,1],&[0.0,0.0]).unwrap();
 test_sample_curve(&c,1,true,&[1,0],&[0.0,0.0]).unwrap();
 test_sample_curve(&c,2,false,&[0,1,2,3,4,5,6,7,8,9],&[0.0;10]).unwrap();
 test_sample_curve(&c,2,true,&[9,8,7,6,5,4,3,2,1,0],&[0.0;10]).unwrap();
 test_sample_curve(&c,3,false,&[0],&[0.0]).unwrap();
 test_sample_curve(&c,3,true,&[0],&[0.0]).unwrap();
 test_sample_curve(&c,4,false,&[0,1],&[0.0,0.0]).unwrap();
 test_sample_curve(&c,4,true,&[1,0],&[0.0,0.0]).unwrap();
 test_sample_curve(&c,5,false,&[0,1,2,3,4,5,6,7,8,9],&[0.0;10]).unwrap();
 test_sample_curve(&c,5,true,&[9,8,7,6,5,4,3,2,1,0],&[0.0;10]).unwrap();}
#[test]fn shorter(){let c=curves();
 test_sample_curve(&c,1,false,&[0],&[0.0]).unwrap();
 test_sample_curve(&c,1,true,&[1],&[0.0]).unwrap();
 test_sample_curve(&c,2,false,&[0,2,5,9],&[0.0,0.82178,0.88113,0.0]).unwrap();
 test_sample_curve(&c,2,true,&[9,5,2,0],&[0.0,0.88113,0.82178,0.0]).unwrap();
 test_sample_curve(&c,4,false,&[0],&[0.0]).unwrap();
 test_sample_curve(&c,4,true,&[1],&[0.0]).unwrap();
 test_sample_curve(&c,5,false,&[0,2,5,7],&[0.0,0.5,0.0,0.5]).unwrap();
 test_sample_curve(&c,5,true,&[9,6,4,1],&[0.0,0.50492,0.0,0.50492]).unwrap();}
#[test]fn longer(){let c=curves();
 test_sample_curve(&c,1,false,&[0,0,0,0,0,0,0,0,0,0,0,1],
  &[0.0,0.09091,0.18182,0.27273,0.36364,0.45455,0.54545,0.63636,0.72727,0.81818,0.90909,0.0]).unwrap();
 test_sample_curve(&c,1,true,&[1,0,0,0,0,0,0,0,0,0,0,0],
  &[0.0,0.90909,0.81818,0.72727,0.63636,0.54545,0.45455,0.36364,0.27273,0.18182,0.09091,0.0]).unwrap();
 test_sample_curve(&c,2,false,&[0,1,2,2,3,4,5,6,6,7,8,9],
  &[0.0,0.0,0.0,0.5,0.0,0.0,0.0,0.0,0.5,0.0,0.0,0.0]).unwrap();
 test_sample_curve(&c,2,true,&[9,8,7,6,6,5,4,3,2,2,1,0],
  &[0.0,0.0,0.0,0.5,0.0,0.0,0.0,0.0,0.5,0.0,0.0,0.0]).unwrap();
 test_sample_curve(&c,4,false,&[0,0,0,0,0,0,1,1,1,1,1,1],
  &[0.0,0.16667,0.33333,0.5,0.66667,0.83333,0.0,0.16667,0.33333,0.5,0.66667,0.83333]).unwrap();
 test_sample_curve(&c,4,true,&[1,1,1,1,1,1,0,0,0,0,0,0],
  &[0.83333,0.66667,0.5,0.33333,0.16667,0.0,0.83333,0.66667,0.5,0.33333,0.16667,0.0]).unwrap();
 test_sample_curve(&c,5,false,&[0,1,2,2,3,4,5,6,7,7,8,9],
  &[0.0,0.0,0.0,0.5,0.0,0.0,0.0,0.0,0.0,0.5,0.0,0.0]).unwrap();
 test_sample_curve(&c,5,true,&[9,8,7,6,6,5,4,3,2,1,1,0],
  &[0.0,0.0,0.0,0.5,0.0,0.0,0.0,0.0,0.0,0.5,0.0,0.0]).unwrap();}
#[test]fn zero_length(){let c=create_test_curves(&[0,10,20],&[false,true],TestCurveShape::Zero);
 test_sample_curve(&c,0,false,&[0,1,2,3,4,5,6,7,8,9],&[0.0;10]).unwrap();
 test_sample_curve(&c,1,false,&[0,1,2,3,4,5,6,7,8,9],&[0.0;10]).unwrap();}}
