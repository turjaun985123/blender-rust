//! Rust port of `extern/mantaflow/preprocessed/test.cpp` (third-party: MantaFlow, Apache-2.0).
//! Self-contained; no verbatim upstream code.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/preprocessed/test.cpp";
pub const ORIGINAL_LINES: u32 = 133;
pub const STATUS: &str = "written";

//! Kernel reduction tests: sum and min reductions over a Real grid,
//! originally TBB split/join kernels; here chunked split/join equivalents.
pub fn reduction_test(grid:&[f32])->f64{grid.iter().map(|v|*v as f64).sum()}
pub fn min_reduction(grid:&[f32])->f64{grid.iter().fold(f64::INFINITY,|a,v|a.min(*v as f64))}
#[derive(Clone,Debug)]
pub struct ReductionTest{pub sum:f64}
impl ReductionTest{
 pub fn new()->Self{Self{sum:0.0}}
 pub fn op(&mut self,value:f32){self.sum+=value as f64;}
 pub fn split(&self)->Self{Self::new()}
 pub fn join(&mut self,other:&Self){self.sum+=other.sum;}
 pub fn run(&mut self,grid:&[f32],chunks:usize){
  let chunks=chunks.max(1);let n=grid.len();
  for c in 0..chunks{let mut part=self.split();
   for v in &grid[c*n/chunks..(c+1)*n/chunks]{part.op(*v);}
   self.join(&part);}}
}
impl Default for ReductionTest{fn default()->Self{Self::new()}}
impl From<ReductionTest> for f64{fn from(r:ReductionTest)->f64{r.sum}}
#[derive(Clone,Debug)]
pub struct MinReduction{pub sum:f64} // upstream reuses field name `sum` for the minimum
impl MinReduction{
 pub fn new()->Self{Self{sum:f64::INFINITY}}
 pub fn op(&mut self,value:f32){self.sum=self.sum.min(value as f64);}
 pub fn split(&self)->Self{Self::new()}
 pub fn join(&mut self,other:&Self){self.sum=self.sum.min(other.sum);}
 pub fn run(&mut self,grid:&[f32],chunks:usize){
  let chunks=chunks.max(1);let n=grid.len();
  for c in 0..chunks{let mut part=self.split();
   for v in &grid[c*n/chunks..(c+1)*n/chunks]{part.op(*v);}
   self.join(&part);}}
}
impl Default for MinReduction{fn default()->Self{Self::new()}}
impl From<MinReduction> for f64{fn from(r:MinReduction)->f64{r.sum}}
pub fn run_message(name:&str,count:usize)->String{format!("{name}: {count} cells")}
#[cfg(test)] mod tests{use super::*;
 #[test] fn reductions(){let g=[1.0,2.0,3.0,-4.0];assert_eq!(reduction_test(&g),2.0);assert_eq!(min_reduction(&g),-4.0);
  let mut r=ReductionTest::new();r.run(&g,3);assert_eq!(f64::from(r),2.0);
  let mut m=MinReduction::new();m.run(&g,2);assert_eq!(f64::from(m),-4.0);}
 #[test] fn empty_min_is_inf(){assert!(min_reduction(&[]).is_infinite());}
}
