//! Rust equivalent of upstream `intern/cycles/util/hash.h` (write-only conversion).
pub const ORIGINAL_PATH: &str = "intern/cycles/util/hash.h";
pub const ORIGINAL_LINES: u32 = 657;
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)] pub struct Int2{pub x:i32,pub y:i32}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)] pub struct Int3{pub x:i32,pub y:i32,pub z:i32}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)] pub struct Int4{pub x:i32,pub y:i32,pub z:i32,pub w:i32}
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct Float2{pub x:f32,pub y:f32}
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct Float3{pub x:f32,pub y:f32,pub z:f32}
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct Float4{pub x:f32,pub y:f32,pub z:f32,pub w:f32}
pub fn uint_to_float_excl(n:u32)->f32{n as f32*(1.0/4294967808.0)}
pub fn uint_to_float_incl(n:u32)->f32{n as f32*(1.0/u32::MAX as f32)}
const M:i32=1664525; const C:i32=1013904223;
fn wadd(a:i32,b:i32)->i32{a.wrapping_add(b)} fn wmul(a:i32,b:i32)->i32{a.wrapping_mul(b)}
pub fn hash_pcg2d_i(mut v:Int2)->Int2{v.x=wadd(wmul(v.x,M),C);v.y=wadd(wmul(v.y,M),C);
 v.x=wadd(v.x,wmul(v.y,M));v.y=wadd(v.y,wmul(v.x,M));v.x^=v.x>>16;v.y^=v.y>>16;
 v.x=wadd(v.x,wmul(v.y,M));v.y=wadd(v.y,wmul(v.x,M));Int2{x:v.x&0x7fff_ffff,y:v.y&0x7fff_ffff}}
pub fn hash_pcg3d_i(mut v:Int3)->Int3{v.x=wadd(wmul(v.x,M),C);v.y=wadd(wmul(v.y,M),C);v.z=wadd(wmul(v.z,M),C);
 v.x=wadd(v.x,wmul(v.y,v.z));v.y=wadd(v.y,wmul(v.z,v.x));v.z=wadd(v.z,wmul(v.x,v.y));
 v.x^=v.x>>16;v.y^=v.y>>16;v.z^=v.z>>16;
 v.x=wadd(v.x,wmul(v.y,v.z));v.y=wadd(v.y,wmul(v.z,v.x));v.z=wadd(v.z,wmul(v.x,v.y));
 Int3{x:v.x&0x7fff_ffff,y:v.y&0x7fff_ffff,z:v.z&0x7fff_ffff}}
pub fn hash_pcg4d_i(mut v:Int4)->Int4{v.x=wadd(wmul(v.x,M),C);v.y=wadd(wmul(v.y,M),C);v.z=wadd(wmul(v.z,M),C);v.w=wadd(wmul(v.w,M),C);
 v.x=wadd(v.x,wmul(v.y,v.w));v.y=wadd(v.y,wmul(v.z,v.x));v.z=wadd(v.z,wmul(v.x,v.y));v.w=wadd(v.w,wmul(v.y,v.z));
 v.x^=v.x>>16;v.y^=v.y>>16;v.z^=v.z>>16;v.w^=v.w>>16;
 v.x=wadd(v.x,wmul(v.y,v.w));v.y=wadd(v.y,wmul(v.z,v.x));v.z=wadd(v.z,wmul(v.x,v.y));v.w=wadd(v.w,wmul(v.y,v.z));
 Int4{x:v.x&0x7fff_ffff,y:v.y&0x7fff_ffff,z:v.z&0x7fff_ffff,w:v.w&0x7fff_ffff}}
fn mix(mut a:u32,mut b:u32,mut c:u32)->(u32,u32,u32){
 a=a.wrapping_sub(c);a^=c.rotate_left(4);c=c.wrapping_add(b);
 b=b.wrapping_sub(a);b^=a.rotate_left(6);a=a.wrapping_add(c);
 c=c.wrapping_sub(b);c^=b.rotate_left(8);b=b.wrapping_add(a);
 a=a.wrapping_sub(c);a^=c.rotate_left(16);c=c.wrapping_add(b);
 b=b.wrapping_sub(a);b^=a.rotate_left(19);a=a.wrapping_add(c);
 c=c.wrapping_sub(b);c^=b.rotate_left(4);b=b.wrapping_add(a);(a,b,c)}
fn fin(mut a:u32,mut b:u32,mut c:u32)->u32{
 c^=b;c=c.wrapping_sub(b.rotate_left(14));a^=c;a=a.wrapping_sub(c.rotate_left(11));
 b^=a;b=b.wrapping_sub(a.rotate_left(25));c^=b;c=c.wrapping_sub(b.rotate_left(16));
 a^=c;a=a.wrapping_sub(c.rotate_left(4));b^=a;b=b.wrapping_sub(a.rotate_left(14));
 c^=b;c=c.wrapping_sub(b.rotate_left(24));c}
fn seed(n:u32)->u32{0xdead_beefu32.wrapping_add(n<<2).wrapping_add(13)}
pub fn hash_uint(kx:u32)->u32{let s=seed(1);fin(s.wrapping_add(kx),s,s)}
pub fn hash_uint2(kx:u32,ky:u32)->u32{let s=seed(2);fin(s.wrapping_add(kx),s.wrapping_add(ky),s)}
pub fn hash_uint3(kx:u32,ky:u32,kz:u32)->u32{let s=seed(3);fin(s.wrapping_add(kx),s.wrapping_add(ky),s.wrapping_add(kz))}
pub fn hash_uint4(kx:u32,ky:u32,kz:u32,kw:u32)->u32{let s=seed(4);
 let(a,b,c)=mix(s.wrapping_add(kx),s.wrapping_add(ky),s.wrapping_add(kz));fin(a.wrapping_add(kw),b,c)}
pub fn hash_uint_to_float(k:u32)->f32{uint_to_float_incl(hash_uint(k))}
pub fn hash_uint2_to_float(x:u32,y:u32)->f32{uint_to_float_incl(hash_uint2(x,y))}
pub fn hash_uint3_to_float(x:u32,y:u32,z:u32)->f32{uint_to_float_incl(hash_uint3(x,y,z))}
pub fn hash_uint4_to_float(x:u32,y:u32,z:u32,w:u32)->f32{uint_to_float_incl(hash_uint4(x,y,z,w))}
pub fn hash_float_to_float(k:f32)->f32{hash_uint_to_float(k.to_bits())}
pub fn hash_float2_to_float(k:Float2)->f32{hash_uint2_to_float(k.x.to_bits(),k.y.to_bits())}
pub fn hash_float3_to_float(k:Float3)->f32{hash_uint3_to_float(k.x.to_bits(),k.y.to_bits(),k.z.to_bits())}
pub fn hash_float4_to_float(k:Float4)->f32{hash_uint4_to_float(k.x.to_bits(),k.y.to_bits(),k.z.to_bits(),k.w.to_bits())}
const INV31:f32=1.0/0x7fff_ffffu32 as f32;
pub fn hash_int2_to_float2(k:Int2)->Float2{let h=hash_pcg2d_i(k);Float2{x:h.x as f32*INV31,y:h.y as f32*INV31}}
pub fn hash_int3_to_float3(k:Int3)->Float3{let h=hash_pcg3d_i(k);Float3{x:h.x as f32*INV31,y:h.y as f32*INV31,z:h.z as f32*INV31}}
pub fn hash_int4_to_float4(k:Int4)->Float4{let h=hash_pcg4d_i(k);Float4{x:h.x as f32*INV31,y:h.y as f32*INV31,z:h.z as f32*INV31,w:h.w as f32*INV31}}
pub fn hash_int2_to_float3(k:Int2)->Float3{hash_int3_to_float3(Int3{x:k.x,y:k.y,z:0})}
pub fn hash_int4_to_float3(k:Int4)->Float3{let f=hash_int4_to_float4(k);Float3{x:f.x,y:f.y,z:f.z}}
pub fn hash_float2_to_float2(k:Float2)->Float2{Float2{x:hash_float2_to_float(k),y:hash_float3_to_float(Float3{x:k.x,y:k.y,z:1.0})}}
pub fn hash_float3_to_float3(k:Float3)->Float3{Float3{x:hash_float3_to_float(k),
 y:hash_float4_to_float(Float4{x:k.x,y:k.y,z:k.z,w:1.0}),z:hash_float4_to_float(Float4{x:k.x,y:k.y,z:k.z,w:2.0})}}
pub fn hash_float4_to_float4(k:Float4)->Float4{Float4{x:hash_float4_to_float(k),
 y:hash_float4_to_float(Float4{x:k.w,y:k.x,z:k.y,w:k.z}),z:hash_float4_to_float(Float4{x:k.z,y:k.w,z:k.x,w:k.y}),
 w:hash_float4_to_float(Float4{x:k.y,y:k.z,z:k.w,w:k.x})}}
pub fn hash_float_to_float3(k:f32)->Float3{Float3{x:hash_float_to_float(k),
 y:hash_float2_to_float(Float2{x:k,y:1.0}),z:hash_float2_to_float(Float2{x:k,y:2.0})}}
pub fn hash_float2_to_float3(k:Float2)->Float3{Float3{x:hash_float2_to_float(k),
 y:hash_float3_to_float(Float3{x:k.x,y:k.y,z:1.0}),z:hash_float3_to_float(Float3{x:k.x,y:k.y,z:2.0})}}
pub fn hash_float4_to_float3(k:Float4)->Float3{Float3{x:hash_float4_to_float(k),
 y:hash_float4_to_float(Float4{x:k.z,y:k.x,z:k.w,w:k.y}),z:hash_float4_to_float(Float4{x:k.w,y:k.z,z:k.y,w:k.x})}}
pub fn hash_float_to_float2(k:f32)->Float2{Float2{x:hash_float_to_float(k),y:hash_float2_to_float(Float2{x:k,y:1.0})}}
pub fn hash_float3_to_float2(k:Float3)->Float2{Float2{x:hash_float3_to_float(k),y:hash_float3_to_float(Float3{x:k.z,y:k.x,z:k.y})}}
pub fn hash_float4_to_float2(k:Float4)->Float2{Float2{x:hash_float4_to_float(k),
 y:hash_float4_to_float(Float4{x:k.z,y:k.x,z:k.w,w:k.y})}}
// Lane-wise (formerly SIMD) variants: each lane hashed independently.
pub fn hash_int4(kx:[i32;4])->[i32;4]{std::array::from_fn(|i|hash_uint(kx[i] as u32) as i32)}
pub fn hash_int4_2(kx:[i32;4],ky:[i32;4])->[i32;4]{std::array::from_fn(|i|hash_uint2(kx[i] as u32,ky[i] as u32) as i32)}
pub fn hash_int4_3(kx:[i32;4],ky:[i32;4],kz:[i32;4])->[i32;4]{std::array::from_fn(|i|hash_uint3(kx[i] as u32,ky[i] as u32,kz[i] as u32) as i32)}
pub fn hash_int4_4(kx:[i32;4],ky:[i32;4],kz:[i32;4],kw:[i32;4])->[i32;4]{std::array::from_fn(|i|hash_uint4(kx[i] as u32,ky[i] as u32,kz[i] as u32,kw[i] as u32) as i32)}
pub fn hash_int8(kx:[i32;8])->[i32;8]{std::array::from_fn(|i|hash_uint(kx[i] as u32) as i32)}
pub fn hash_int8_2(kx:[i32;8],ky:[i32;8])->[i32;8]{std::array::from_fn(|i|hash_uint2(kx[i] as u32,ky[i] as u32) as i32)}
pub fn hash_int8_3(kx:[i32;8],ky:[i32;8],kz:[i32;8])->[i32;8]{std::array::from_fn(|i|hash_uint3(kx[i] as u32,ky[i] as u32,kz[i] as u32) as i32)}
pub fn hash_int8_4(kx:[i32;8],ky:[i32;8],kz:[i32;8],kw:[i32;8])->[i32;8]{std::array::from_fn(|i|hash_uint4(kx[i] as u32,ky[i] as u32,kz[i] as u32,kw[i] as u32) as i32)}
pub fn hash_hp_uint(mut i:u32)->u32{i^=i>>16;i=i.wrapping_mul(0x21f0_aaad);i^=i>>15;
 i=i.wrapping_mul(0xd35a_2d97);i^=i>>15;i^0xe6fe_3beb}
pub fn hash_hp_seeded_uint(i:u32,mut seed:u32)->u32{seed^=seed<<19;hash_hp_uint(i^seed)}
pub fn hash_hp_float(i:u32)->f32{uint_to_float_excl(hash_hp_uint(i))}
pub fn hash_hp_seeded_float(i:u32,seed:u32)->f32{uint_to_float_excl(hash_hp_seeded_uint(i,seed))}
pub fn hash_wang_seeded_uint(mut i:u32,seed:u32)->u32{i=(i^61)^seed;i=i.wrapping_add(i<<3);
 i^=i>>4;i.wrapping_mul(0x27d4_eb2d)}
pub fn hash_wang_seeded_float(i:u32,seed:u32)->f32{uint_to_float_excl(hash_wang_seeded_uint(i,seed))}
pub fn hash_shuffle_uint(mut i:u32,length:u32,seed:u32)->u32{
 i%=length;let mask=(1u32<<(32-(length-1).leading_zeros()))-1;
 loop{i^=seed;i=i.wrapping_mul(0xe170_893d);i^=seed>>16;i^=(i&mask)>>4;i^=seed>>8;
  i=i.wrapping_mul(0x0929_eb3f);i^=seed>>23;i^=(i&mask)>>1;i=i.wrapping_mul(1|seed>>27);
  i=i.wrapping_mul(0x6935_fa69);i^=(i&mask)>>11;i=i.wrapping_mul(0x74dc_b303);
  i^=(i&mask)>>2;i=i.wrapping_mul(0x9e50_1cc3);i^=(i&mask)>>2;i=i.wrapping_mul(0xc860_a3df);
  i&=mask;i^=i>>5;if i<length{return i;}}}
pub fn hash_iqnt2d(x:u32,y:u32)->u32{let qx=1103515245u32.wrapping_mul((x>>1)^y);
 let qy=1103515245u32.wrapping_mul((y>>1)^x);1103515245u32.wrapping_mul(qx^(qy>>3))}
pub fn hash_string(s:&str)->u32{s.bytes().fold(0u32,|i,c|i.wrapping_mul(37).wrapping_add(c as u32))}
#[cfg(test)] mod tests{use super::*;
 #[test] fn ranges(){assert_eq!(uint_to_float_excl(0),0.0);assert!(uint_to_float_excl(u32::MAX)<1.0);
  assert_eq!(uint_to_float_incl(u32::MAX),1.0);
  let f=hash_int3_to_float3(Int3{x:1,y:2,z:3});assert!((0.0..=1.0).contains(&f.x));}
 #[test] fn shuffle_is_permutation(){let mut v:Vec<u32>=(0..20).map(|i|hash_shuffle_uint(i,20,7)).collect();
  v.sort();assert_eq!(v,(0..20).collect::<Vec<_>>());}
 #[test] fn deterministic(){assert_eq!(hash_uint3(1,2,3),hash_uint3(1,2,3));assert_ne!(hash_hp_uint(0),0);}}
