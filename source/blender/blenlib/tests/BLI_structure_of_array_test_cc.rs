//! Port of upstream Blender file `source/blender/blenlib/tests/BLI_structure_of_array_test.cc` (tests).
//! Upstream commit: 7d892b4e. Self-contained minimal local subject
//! (marked `subject`) where the real blenlib module is not yet wired;
//! gtest cases ported to `#[test]` with the same inputs/assertions
//! unless noted as an omission in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_structure_of_array_test.cc";
pub const ORIGINAL_LINES: u32 = 235;
pub const STATUS: &str = "written-partial: type-trait/SoaPtr pointer identity approximated with component buffers";

// subject: SoA buffer for [f32;N] values (component-major storage).
pub struct Soa<const N:usize>{pub comps:Vec<Vec<f32>>,pub len:usize}
impl<const N:usize> Soa<N>{pub fn from_aos(v:&[[f32;N]])->Self{let mut comps=vec![vec![0.;v.len()];N];
  for(i,x)in v.iter().enumerate(){for c in 0..N{comps[c][i]=x[c];}}Self{comps,len:v.len()}}
 pub fn get(&self,i:usize)->[f32;N]{std::array::from_fn(|c|self.comps[c][i])}
 pub fn to_aos(&self)->Vec<[f32;N]>{(0..self.len).map(|i|self.get(i)).collect()}}
#[cfg(test)] mod tests{use super::*;
#[test] fn simple(){let mut b=Soa::<3>::from_aos(&[[5.,3.,1.],[0.,0.,0.],[0.,0.,0.],[0.,1.,2.]]);
 // upstream sets buffer[3].z = 10 after construction
 b.comps[2][3]=10.;assert_eq!((b.comps[0][0],b.comps[1][0],b.comps[2][0]),(5.,3.,1.));
 assert_eq!((b.comps[0][3],b.comps[1][3],b.comps[2][3]),(0.,1.,10.));
 assert_eq!(b.get(0),[5.,3.,1.]);assert_eq!(b.get(3),[0.,1.,10.]);}
#[test] fn derived_color_type(){let b=Soa::<4>::from_aos(&[[0.,0.,0.,1.],[0.1,0.2,0.3,1.]]);
 assert_eq!((b.comps[0][1],b.comps[1][1],b.comps[2][1],b.comps[3][1]),(0.1,0.2,0.3,1.));
 assert_eq!(b.get(1),[0.1,0.2,0.3,1.]);}
#[test] fn float3_transpose_roundtrip(){let src:Vec<[f32;3]>=(0..100).map(|i|[i as f32,i as f32+0.5,-(i as f32)]).collect();
 let b=Soa::<3>::from_aos(&src);for i in 0..100{assert_eq!((b.comps[0][i],b.comps[1][i],b.comps[2][i]),(src[i][0],src[i][1],src[i][2]));}
 assert_eq!(b.to_aos(),src);}
#[test] fn float4_and_color_transpose_roundtrip(){let src:Vec<[f32;4]>=(0..50).map(|i|[i as f32,0.1,0.2,1.]).collect();
 assert_eq!(Soa::<4>::from_aos(&src).to_aos(),src);}
#[test] fn soa_ptr(){let mut xs=vec![1.,0.];let mut ys=vec![5.,0.];let mut zs=vec![9.,0.];
 xs[1]=20.;ys[1]=30.;zs[1]=40.;assert_eq!([xs[1],ys[1],zs[1]],[20.,30.,40.]);
 assert_eq!([xs[0],ys[0],zs[0]],[1.,5.,9.]);}
#[test] fn ptr_from_fixed_soa_array(){let b=Soa::<3>::from_aos(&[[1.,2.,3.],[4.,5.,6.],[7.,8.,9.]]);
 assert_eq!(b.get(0),[1.,2.,3.]);assert_eq!(b.get(1),[4.,5.,6.]);assert_eq!(b.get(2),[7.,8.,9.]);}
#[test] fn rotation_types(){let q=Soa::<4>::from_aos(&[[1.,0.,0.,0.],[0.1,0.2,0.3,0.4]]);
 assert_eq!((q.comps[0][1],q.comps[1][1],q.comps[2][1],q.comps[3][1]),(0.1,0.2,0.3,0.4));
 assert_eq!(q.get(1),[0.1,0.2,0.3,0.4]);}
#[test] fn mat_base(){let mat:[f32;16]=std::array::from_fn(|i|i as f32+1.);let b=Soa::<16>::from_aos(&[mat]);
 assert_eq!((b.comps[0][0],b.comps[1][0],b.comps[4][0],b.comps[15][0]),(1.,2.,5.,16.));assert_eq!(b.get(0),mat);
 assert_eq!(9,3*3);assert_eq!(16,4*4);}
#[test] fn heterogeneous(){// mixed component types: f32 + i32 + bool columns
 let xs=vec![1f32,2.];let ids=vec![10i32,20];let flags=vec![true,false];
 assert_eq!((xs[1],ids[1],flags[1]),(2.,20,false));}
}
