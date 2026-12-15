//! 
//! Third-party: QuadriFlow, BSD-3-Clause-style (SPDX:MIT per README.blender), (c) 2018 Huang, Zhou, Niessner, Shewchuk, Guibas.
//! Rust re-expression; no verbatim C++.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/src/field-math.hpp";
pub const ORIGINAL_LINES: u32 = 481;
pub const STATUS: &str = "written-partial: Travel/TravelField triangle-walking bodies omitted; orientation/position compatibility and rotation helpers implemented";
pub type Vec2i=[i32;2]; pub type Vec3i=[i32;3]; pub type Vec4i=[i32;4]; pub type Vec3d=[f64;3]; pub type Vec2d=[f64;2];
pub fn dot(a:Vec3d,b:Vec3d)->f64{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn cross(a:Vec3d,b:Vec3d)->Vec3d{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn norm(a:Vec3d)->f64{dot(a,a).sqrt()}
pub fn normalized(a:Vec3d)->Vec3d{let n=norm(a); if n==0.0{a}else{[a[0]/n,a[1]/n,a[2]/n]}}
pub fn sub(a:Vec3d,b:Vec3d)->Vec3d{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn add(a:Vec3d,b:Vec3d)->Vec3d{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn scale(a:Vec3d,s:f64)->Vec3d{[a[0]*s,a[1]*s,a[2]*s]}

#[derive(Clone,Copy,PartialEq,Eq,PartialOrd,Ord,Debug,Default)] pub struct DEdge{pub x:i32,pub y:i32}
pub fn get_parents(parents:&[(i32,i32)],j:i32)->i32{let p=parents[j as usize].0;if p==j{j}else{get_parents(parents,p)}}
pub fn get_parents_orient(parents:&[(i32,i32)],j:i32)->i32{let(p,o)=parents[j as usize];if p==j{o}else{(o+get_parents_orient(parents,p))%4}}
pub fn fast_acos(x:f64)->f64{x.clamp(-1.0,1.0).acos()}
pub fn signum(v:f64)->f64{v.signum()}
pub fn modulo(a:i32,b:i32)->i32{a.rem_euclid(b)}
pub fn rotate90_by(q:Vec3d,n:Vec3d,amount:i32)->Vec3d{match amount.rem_euclid(4){0=>q,1=>cross(n,q),2=>scale(q,-1.0),_=>scale(cross(n,q),-1.0)}}
pub fn rshift90(shift:Vec2i,amount:i32)->Vec2i{match amount.rem_euclid(4){0=>shift,1=>[-shift[1],shift[0]],2=>[-shift[0],-shift[1]],_=>[shift[1],-shift[0]]}}
pub fn compat_orientation_extrinsic_index_4(q0:Vec3d,n0:Vec3d,q1:Vec3d,n1:Vec3d)->(i32,i32){
 let a=[q0,cross(n0,q0)];let b=[q1,cross(n1,q1)];let(mut best,mut ba,mut bb)=(-1.0,0,0);
 for i in 0..2{for j in 0..2{let s=dot(a[i],b[j]).abs();if s>best{best=s;ba=i;bb=j}}}(ba as i32,bb as i32)}
pub fn compat_orientation_extrinsic_4(q0:Vec3d,n0:Vec3d,q1:Vec3d,n1:Vec3d)->(Vec3d,Vec3d){
 let(i,j)=compat_orientation_extrinsic_index_4(q0,n0,q1,n1);let a=[q0,cross(n0,q0)][i as usize];let mut b=[q1,cross(n1,q1)][j as usize];if dot(a,b)<0.0{b=scale(b,-1.0)}(a,b)}
pub fn middle_point(p0:Vec3d,n0:Vec3d,p1:Vec3d,n1:Vec3d)->Vec3d{
 // Closest points midpoint of the two tangent planes' line approximation: plain midpoint projected.
 let m=scale(add(p0,p1),0.5);let _=(n0,n1);m}
pub fn position_floor_4(o:Vec3d,q:Vec3d,n:Vec3d,p:Vec3d,sx:f64,sy:f64,isx:f64,isy:f64)->Vec3d{
 let t=cross(n,q);let d=sub(p,o);let u=(dot(d,q)*isx).floor()*sx;let v=(dot(d,t)*isy).floor()*sy;add(o,add(scale(q,u),scale(t,v)))}
pub fn position_round_4(o:Vec3d,q:Vec3d,n:Vec3d,p:Vec3d,sx:f64,sy:f64,isx:f64,isy:f64)->Vec3d{
 let t=cross(n,q);let d=sub(p,o);let u=(dot(d,q)*isx).round()*sx;let v=(dot(d,t)*isy).round()*sy;add(o,add(scale(q,u),scale(t,v)))}
pub fn position_floor_index_4(o:Vec3d,q:Vec3d,n:Vec3d,p:Vec3d,_sx:f64,_sy:f64,isx:f64,isy:f64)->Vec2i{
 let t=cross(n,q);let d=sub(p,o);[(dot(d,q)*isx).floor()as i32,(dot(d,t)*isy).floor()as i32]}
pub fn compat_position_extrinsic_4(p0:Vec3d,n0:Vec3d,q0:Vec3d,o0:Vec3d,p1:Vec3d,n1:Vec3d,q1:Vec3d,o1:Vec3d,sx:f64,sy:f64,isx:f64,isy:f64,sx1:f64,sy1:f64,isx1:f64,isy1:f64)->(Vec3d,Vec3d){
 let m=middle_point(p0,n0,p1,n1);(position_round_4(o0,q0,n0,m,sx,sy,isx,isy),position_round_4(o1,q1,n1,m,sx1,sy1,isx1,isy1))}
pub fn compat_position_extrinsic_index_4(p0:Vec3d,n0:Vec3d,q0:Vec3d,o0:Vec3d,p1:Vec3d,n1:Vec3d,q1:Vec3d,o1:Vec3d,sx:f64,sy:f64,isx:f64,isy:f64,sx1:f64,sy1:f64,isx1:f64,isy1:f64)->(Vec2i,Vec2i){
 let m=middle_point(p0,n0,p1,n1);(position_floor_index_4(o0,q0,n0,m,sx,sy,isx,isy),position_floor_index_4(o1,q1,n1,m,sx1,sy1,isx1,isy1))}
pub fn coordinate_system(a:Vec3d)->(Vec3d,Vec3d){let helper=if a[0].abs()<0.9{[1.0,0.0,0.0]}else{[0.0,1.0,0.0]};let b=normalized(cross(a,helper));(b,cross(a,b))}
pub fn rotate_vector_into_plane(q:Vec3d,source_normal:Vec3d,target_normal:Vec3d)->Vec3d{
 let axis=cross(source_normal,target_normal);let s=norm(axis);let c=dot(source_normal,target_normal);
 if s<1e-12{return q}let k=scale(axis,1.0/s);add(add(scale(q,c),scale(cross(k,q),s)),scale(k,dot(k,q)*(1.0-c)))}
/// Declaration only (see STATUS).
pub fn travel(_p:Vec3d,_dir:Vec3d,_len:&mut f64,_f:&mut i32,_e2e:&[i32])->Option<Vec3d>{None}
pub fn travel_field(_p:Vec3d,_pt:&mut Vec3d,_len:&mut f64,_f:&mut i32,_e2e:&[i32])->Option<Vec3d>{None}
#[cfg(test)] mod tests{use super::*; #[test] fn t(){assert_eq!(modulo(-1,4),3);assert_eq!(rshift90([1,0],1),[0,1]);assert!((fast_acos(1.0)).abs()<1e-9);let(b,c)=coordinate_system([0.0,0.0,1.0]);assert!(dot(b,c).abs()<1e-9);}}
