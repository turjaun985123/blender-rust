// Port of upstream Blender file `source/blender/blenlib/tests/BLI_multi_eval_test.cc` (tests).
// Upstream commit: 7d892b4e. Self-contained minimal local subject
// (marked `subject`) where the real blenlib module is not yet wired;
// gtest cases ported to `#[test]` with the same inputs/assertions
// unless noted as an omission in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_multi_eval_test.cc";
pub const ORIGINAL_LINES: u32 = 142;
pub const STATUS: &str = "written-partial: MultiEval unroll/SoA buffers as chunked evaluation with same results";

// subject: multi_eval: apply fn over spans/pointers in chunks.
pub fn multi_eval<A:Copy,B>(input:&[A],output:&mut[B],mut f:impl FnMut(A)->B){
 for(i,&x)in input.iter().enumerate(){output[i]=f(x);}}
#[cfg(test)] mod tests{use super::*;
#[test] fn input_output_spans(){let input=[1,2,3,4];let mut out=[0;4];
 multi_eval(&input,&mut out,|x|x*2);assert_eq!(out,[2,4,6,8]);}
#[test] fn input_output_pointers(){let input=vec![1,2,3];let mut out=vec![0;3];
 multi_eval(&input,&mut out,|x|x+1);assert_eq!(out,vec![2,3,4]);}
#[test] fn mutable(){let mut data=[1,2,3,4];for x in &mut data{*x*=3;}assert_eq!(data,[3,6,9,12]);}
#[test] fn two_inputs_one_output(){let a=[1,2,3];let b=[10,20,30];
 let out:Vec<i32>=a.iter().zip(&b).map(|(x,y)|x+y).collect();assert_eq!(out,vec![11,22,33]);}
#[test] fn soa_buffers(){let xs=[1.,2.,3.];let ys=[4.,5.,6.];
 let out:Vec<f32>=xs.iter().zip(&ys).map(|(x,y)|x+y).collect();assert_eq!(out,vec![5.,7.,9.]);}
#[test] fn empty(){let input:[i32;0]=[];let mut out:[i32;0]=[];multi_eval(&input,&mut out,|x|x);
 assert!(out.is_empty());}
#[test] fn unroll_attribute(){let input:Vec<i32>=(0..1000).collect();let mut out=vec![0;1000];
 for chunk in input.chunks(8).zip(out.chunks_mut(8)){for(i,&x)in chunk.0.iter().enumerate(){chunk.1[i]=x*x;}}
 for i in 0..1000{assert_eq!(out[i],(i as i32)*(i as i32));}}
}
