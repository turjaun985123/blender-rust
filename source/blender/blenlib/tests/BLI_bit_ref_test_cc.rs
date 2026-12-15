//! Port of upstream Blender file `source/blender/blenlib/tests/BLI_bit_ref_test.cc` (tests).
//! Upstream commit: 7d892b4e. Self-contained minimal local subject
//! (marked `subject`) where the real blenlib module is not yet wired;
//! gtest cases ported to `#[test]` with the same inputs/assertions
//! unless noted as an omission in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_bit_ref_test.cc";
pub const ORIGINAL_LINES: u32 = 162;
pub const STATUS: &str = "written";

// subject: bit masks and BitRef over u64 words.
pub fn mask_first_n_bits(n:u32)->u64{if n>=64{u64::MAX}else{(1u64<<n)-1}}
pub fn mask_last_n_bits(n:u32)->u64{if n==0{0}else if n>=64{u64::MAX}else{u64::MAX<<(64-n)}}
pub fn mask_single_bit(n:u32)->u64{1u64<<n}
pub fn mask_range_bits(start:u32,n:u32)->u64{if n==0{0}else{mask_first_n_bits(n)<<start}}
pub fn int_containing_bit_index(bit:usize)->usize{bit/64}
pub struct BitRef<'a>{data:&'a u64,bit:u32}
impl BitRef<'_>{pub fn test(&self)->bool{self.data>>self.bit&1==1}}
pub struct MutableBitRef<'a>{data:&'a mut u64,bit:u32}
impl MutableBitRef<'_>{pub fn test(&self)->bool{*self.data>>self.bit&1==1}
 pub fn set(&mut self){*self.data|=1<<self.bit;}
 pub fn reset(&mut self){*self.data&=!(1<<self.bit);}
 pub fn set_branchless(&mut self,v:bool){let m=1u64<<self.bit;*self.data=(*self.data&!m)|if v{m}else{0};}}
#[cfg(test)] mod tests{use super::*;
#[test] fn mask_first_n_bits_t(){assert_eq!(mask_first_n_bits(0),0);assert_eq!(mask_first_n_bits(1),1);
 assert_eq!(mask_first_n_bits(5),0b11111);assert_eq!(mask_first_n_bits(63),u64::MAX>>1);
 assert_eq!(mask_first_n_bits(64),u64::MAX);}
#[test] fn mask_last_n_bits_t(){assert_eq!(mask_last_n_bits(0),0);
 assert_eq!(mask_last_n_bits(1),1<<63);assert_eq!(mask_last_n_bits(5),0b11111<<59);
 assert_eq!(mask_last_n_bits(63),u64::MAX<<1);assert_eq!(mask_last_n_bits(64),u64::MAX);}
#[test] fn mask_single_bit_t(){assert_eq!(mask_single_bit(0),1);assert_eq!(mask_single_bit(1),2);
 assert_eq!(mask_single_bit(5),32);assert_eq!(mask_single_bit(63),1<<63);}
#[test] fn int_containing_bit(){for(b,e)in[(0,0),(1,0),(63,0),(64,1),(65,1),(100,1),(127,1),(128,2)]
 {assert_eq!(int_containing_bit_index(b),e);}}
#[test] fn test_t(){let data=(1u64<<3)|(1<<7);
 for b in 0..8{assert_eq!(BitRef{data:&data,bit:b}.test(),b==3||b==7);}
 let mut d=data;for b in 0..8{assert_eq!(MutableBitRef{data:&mut d,bit:b}.test(),b==3||b==7);}}
#[test] fn set(){let mut data=0u64;for b in[0,1,4]{MutableBitRef{data:&mut data,bit:b}.set();}
 assert_eq!(data,(1<<0)|(1<<1)|(1<<4));
 MutableBitRef{data:&mut data,bit:1}.reset();MutableBitRef{data:&mut data,bit:5}.set();
 assert_eq!(data,(1<<0)|(1<<4)|(1<<5));}
#[test] fn reset(){let mut data=u64::MAX;for b in[0,2]{MutableBitRef{data:&mut data,bit:b}.reset();}
 assert_eq!(data,u64::MAX&!1&!(1<<2));}
#[test] fn set_branchless(){let mut data=0u64;
 MutableBitRef{data:&mut data,bit:0}.set_branchless(true);assert_eq!(data,1);
 MutableBitRef{data:&mut data,bit:0}.set_branchless(false);assert_eq!(data,0);
 MutableBitRef{data:&mut data,bit:4}.set_branchless(true);assert_eq!(data,16);
 MutableBitRef{data:&mut data,bit:3}.set_branchless(true);assert_eq!(data,24);}
#[test] fn cast(){let mut data=0u64;let r=MutableBitRef{data:&mut data,bit:0};
 assert!(!r.test());let mut r=r;r.set();assert!(r.test());}
#[test] fn mask_range_bits_t(){assert_eq!(mask_range_bits(0,0),0);assert_eq!(mask_range_bits(0,1),1);
 assert_eq!(mask_range_bits(0,5),0b11111);assert_eq!(mask_range_bits(64,0),0);
 assert_eq!(mask_range_bits(63,1),1<<63);assert_eq!(mask_range_bits(59,5),0b11111<<59);
 assert_eq!(mask_range_bits(8,3),0b111<<8);assert_eq!(mask_range_bits(0,64),u64::MAX);}
}
