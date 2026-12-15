//! Rust equivalent of upstream `intern/cycles/util/math_spherical_harmonics.h` (write-only conversion).
pub const ORIGINAL_PATH: &str = "intern/cycles/util/math_spherical_harmonics.h";
pub const ORIGINAL_LINES: u32 = 177;
pub const STATUS: &str = "written";

use std::ops::{Add,Mul};
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct Float3{pub x:f32,pub y:f32,pub z:f32}
impl Add for Float3{type Output=Self;fn add(self,o:Self)->Self{
 Self{x:self.x+o.x,y:self.y+o.y,z:self.z+o.z}}}
impl Mul<f32> for Float3{type Output=Self;fn mul(self,s:f32)->Self{
 Self{x:self.x*s,y:self.y*s,z:self.z*s}}}
impl Mul<Float3> for f32{type Output=Float3;fn mul(self,v:Float3)->Float3{v*self}}
pub fn spherical_harmonics_polynomial_form<const L:i32,const M:i32>(v:Float3)->f32{
 match(L,M){
  (0,0)=>0.282094792,
  (1,-1)=>-0.488602512*v.y,(1,0)=>0.488602512*v.z,(1,1)=>-0.488602512*v.x,
  (2,-2)=>1.092548431*(v.x*v.y),(2,-1)=>-1.092548431*(v.y*v.z),
  (2,0)=>0.315391565*(3.0*v.z*v.z-1.0),(2,1)=>-1.092548431*(v.x*v.z),
  (2,2)=>0.546274215*(v.x*v.x-v.y*v.y),
  (3,-3)=>-0.590043589*v.y*(3.0*v.x*v.x-v.y*v.y),
  (3,-2)=>2.890611442*(v.y*v.x*v.z),
  (3,-1)=>-0.457045799*v.y*(-1.0+5.0*v.z*v.z),
  (3,0)=>0.373176332*v.z*(5.0*v.z*v.z-3.0),
  (3,1)=>-0.457045799*v.x*(-1.0+5.0*v.z*v.z),
  (3,2)=>1.445305721*v.z*(v.x*v.x-v.y*v.y),
  (3,3)=>-0.5900435899*v.x*(v.x*v.x-3.0*v.y*v.y),
  _=>0.0}}
pub fn evaluate_band_l0(dir:Float3,m0:Float3)->Float3{
 spherical_harmonics_polynomial_form::<0,0>(dir)*m0}
pub fn evaluate_band_l1(dir:Float3,mn1:Float3,m0:Float3,mp1:Float3)->Float3{
 spherical_harmonics_polynomial_form::<1,-1>(dir)*mn1
 +spherical_harmonics_polynomial_form::<1,0>(dir)*m0
 +spherical_harmonics_polynomial_form::<1,1>(dir)*mp1}
pub fn evaluate_band_l2(dir:Float3,mn2:Float3,mn1:Float3,m0:Float3,
 mp1:Float3,mp2:Float3)->Float3{
 spherical_harmonics_polynomial_form::<2,-2>(dir)*mn2
 +spherical_harmonics_polynomial_form::<2,-1>(dir)*mn1
 +spherical_harmonics_polynomial_form::<2,0>(dir)*m0
 +spherical_harmonics_polynomial_form::<2,1>(dir)*mp1
 +spherical_harmonics_polynomial_form::<2,2>(dir)*mp2}
pub fn evaluate_band_l3(dir:Float3,m:[Float3;7])->Float3{
 spherical_harmonics_polynomial_form::<3,-3>(dir)*m[0]
 +spherical_harmonics_polynomial_form::<3,-2>(dir)*m[1]
 +spherical_harmonics_polynomial_form::<3,-1>(dir)*m[2]
 +spherical_harmonics_polynomial_form::<3,0>(dir)*m[3]
 +spherical_harmonics_polynomial_form::<3,1>(dir)*m[4]
 +spherical_harmonics_polynomial_form::<3,2>(dir)*m[5]
 +spherical_harmonics_polynomial_form::<3,3>(dir)*m[6]}
/// Coefficients for bands L1..L3 in (band, m ascending) order: 3+5+7 entries.
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct PackedSphericalHarmonicsRest{pub coeffs:[Float3;15]}
pub fn spherical_harmonics_evaluate_rest(
 packed:&PackedSphericalHarmonicsRest,dir:Float3)->Float3{let c=&packed.coeffs;
 evaluate_band_l1(dir,c[0],c[1],c[2])
 +evaluate_band_l2(dir,c[3],c[4],c[5],c[6],c[7])
 +evaluate_band_l3(dir,[c[8],c[9],c[10],c[11],c[12],c[13],c[14]])}
#[cfg(test)] mod tests{use super::*;
 #[test] fn basis_values(){let z=Float3{x:0.0,y:0.0,z:1.0};
  assert!((spherical_harmonics_polynomial_form::<0,0>(z)-0.282094792).abs()<1e-9);
  assert!((spherical_harmonics_polynomial_form::<1,0>(z)-0.488602512).abs()<1e-9);
  let packed=PackedSphericalHarmonicsRest::default();
  assert_eq!(spherical_harmonics_evaluate_rest(&packed,z),Float3::default());}}
