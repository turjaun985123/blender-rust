//! Rust equivalent of upstream `intern/cycles/util/math_dual.h` (write-only conversion).
pub const ORIGINAL_PATH: &str = "intern/cycles/util/math_dual.h";
pub const ORIGINAL_LINES: u32 = 442;
pub const STATUS: &str = "written";

use std::ops::{Add,Div,DivAssign,Mul,Neg,Sub};
/// Value plus derivatives with respect to two parameters. Components are
/// stored as arrays: Dual1=[x], Dual2=[x,y], Dual3=[x,y,z],
/// Dual4/DualQuaternion=[w,x,y,z] ordering for the quaternion case.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Dual<const N:usize>{pub val:[f32;N],pub dx:[f32;N],pub dy:[f32;N]}
pub type Dual1=Dual<1>; pub type Dual2=Dual<2>;
pub type Dual3=Dual<3>; pub type Dual4=Dual<4>;
pub type DualQuaternion=Dual<4>;
impl<const N:usize> Dual<N>{
 pub fn constant(val:[f32;N])->Self{Self{val,dx:[0.0;N],dy:[0.0;N]}}
 pub fn zero()->Self{Self::constant([0.0;N])}
 pub fn component(self,i:usize)->Dual1{Dual1{val:[self.val[i]],dx:[self.dx[i]],dy:[self.dy[i]]}}
 fn zip(self,o:Self,f:impl Fn(f32,f32)->f32)->Self{Self{
  val:std::array::from_fn(|i|f(self.val[i],o.val[i])),
  dx:std::array::from_fn(|i|f(self.dx[i],o.dx[i])),
  dy:std::array::from_fn(|i|f(self.dy[i],o.dy[i]))}}
 pub fn map_val(self,f:impl Fn(f32)->f32)->Self{
  Self{val:self.val.map(f),dx:[0.0;N],dy:[0.0;N]}}}
pub fn make_zero<const N:usize>()->Dual<N>{Dual::zero()}
pub fn is_zero<const N:usize>(a:Dual<N>)->bool{a.val.iter().all(|v|*v==0.0)}
impl<const N:usize> Add for Dual<N>{type Output=Self;
 fn add(self,o:Self)->Self{self.zip(o,|a,b|a+b)}}
impl<const N:usize> Sub for Dual<N>{type Output=Self;
 fn sub(self,o:Self)->Self{self.zip(o,|a,b|a-b)}}
impl<const N:usize> Neg for Dual<N>{type Output=Self;
 fn neg(self)->Self{Self{val:self.val.map(|v|-v),dx:self.dx.map(|v|-v),dy:self.dy.map(|v|-v)}}}
impl<const N:usize> Mul for Dual<N>{type Output=Self;
 fn mul(self,o:Self)->Self{Self{
  val:std::array::from_fn(|i|self.val[i]*o.val[i]),
  dx:std::array::from_fn(|i|self.val[i]*o.dx[i]+self.dx[i]*o.val[i]),
  dy:std::array::from_fn(|i|self.val[i]*o.dy[i]+self.dy[i]*o.val[i])}}}
impl<const N:usize> Mul<f32> for Dual<N>{type Output=Self;
 fn mul(self,b:f32)->Self{Self{val:self.val.map(|v|v*b),
  dx:self.dx.map(|v|v*b),dy:self.dy.map(|v|v*b)}}}
impl<const N:usize> Mul<Dual<N>> for f32{type Output=Dual<N>;
 fn mul(self,b:Dual<N>)->Dual<N>{b*self}}
impl<const N:usize> Div<f32> for Dual<N>{type Output=Self;
 fn div(self,b:f32)->Self{self*(1.0/b)}}
impl<const N:usize> Div for Dual<N>{type Output=Self;
 fn div(self,o:Self)->Self{let q:Vec<f32>=(0..N).map(|i|self.val[i]/o.val[i]).collect();
  Self{val:std::array::from_fn(|i|q[i]),
   dx:std::array::from_fn(|i|(self.dx[i]-q[i]*o.dx[i])/o.val[i]),
   dy:std::array::from_fn(|i|(self.dy[i]-q[i]*o.dy[i])/o.val[i])}}}
impl<const N:usize> DivAssign for Dual<N>{fn div_assign(&mut self,o:Self){*self=*self/o;}}
impl<const N:usize> Add<f32> for Dual<N>{type Output=Self;
 fn add(self,b:f32)->Self{let mut r=self;r.val=r.val.map(|v|v+b);r}}
impl<const N:usize> Sub<f32> for Dual<N>{type Output=Self;
 fn sub(self,b:f32)->Self{self+(-b)}}
pub fn chain_rule<const N:usize>(u:Dual<N>,f:[f32;N],dfdu:[f32;N])->Dual<N>{Dual{val:f,
 dx:std::array::from_fn(|i|dfdu[i]*u.dx[i]),
 dy:std::array::from_fn(|i|dfdu[i]*u.dy[i])}}
pub fn chain_rule2<const N:usize>(u:Dual<N>,v:Dual<N>,f:[f32;N],
 dfdu:[f32;N],dfdv:[f32;N])->Dual<N>{Dual{val:f,
 dx:std::array::from_fn(|i|dfdu[i]*u.dx[i]+dfdv[i]*v.dx[i]),
 dy:std::array::from_fn(|i|dfdu[i]*u.dy[i]+dfdv[i]*v.dy[i])}}
pub fn select3(mask:[bool;3],a:Dual3,b:Dual3)->Dual3{Dual{
 val:std::array::from_fn(|i|if mask[i]{a.val[i]}else{b.val[i]}),
 dx:std::array::from_fn(|i|if mask[i]{a.dx[i]}else{b.dx[i]}),
 dy:std::array::from_fn(|i|if mask[i]{a.dy[i]}else{b.dy[i]})}}
pub fn floor<const N:usize>(a:Dual<N>)->Dual<N>{a.map_val(|v|v.floor())}
pub fn ceil<const N:usize>(a:Dual<N>)->Dual<N>{a.map_val(|v|v.ceil())}
pub fn compatible_sign<const N:usize>(a:Dual<N>)->Dual<N>{
 a.map_val(|v|if v==0.0{0.0}else if v<0.0{-1.0}else{1.0})}
fn safe_fmod_s(a:f32,b:f32)->f32{if b!=0.0{a%b}else{0.0}}
pub fn safe_fmod(u:Dual3,v:Dual3)->Dual3{Dual{
 val:std::array::from_fn(|i|safe_fmod_s(u.val[i],v.val[i])),dx:u.dx,dy:u.dy}}
pub fn safe_floored_fmod(a:Dual3,b:Dual3)->Dual3{
 let mask=[b.val[0]==0.0,b.val[1]==0.0,b.val[2]==0.0];
 let fl=Dual3::constant(std::array::from_fn(|i|(a.val[i]/b.val[i]).floor()));
 select3(mask,Dual3::zero(),a-fl*b)}
pub fn safe_divide3(f:Dual3,g:Dual3)->Dual3{
 select3([g.val[0]==0.0,g.val[1]==0.0,g.val[2]==0.0],Dual3::zero(),f/g)}
pub fn wrap(value:Dual3,max:Dual3,min:Dual3)->Dual3{
 safe_floored_fmod(value-min,max-min)+min}
pub fn min3(a:Dual3,b:Dual3)->Dual3{
 select3([a.val[0]<b.val[0],a.val[1]<b.val[1],a.val[2]<b.val[2]],a,b)}
pub fn max3(a:Dual3,b:Dual3)->Dual3{
 select3([a.val[0]>b.val[0],a.val[1]>b.val[1],a.val[2]>b.val[2]],a,b)}
pub fn max1(a:Dual1,b:Dual1)->Dual1{if a.val[0]>b.val[0]{a}else{b}}
pub fn fabs3(a:Dual3)->Dual3{
 select3([a.val[0]>0.0,a.val[1]>0.0,a.val[2]>0.0],a,-a)}
pub fn average<const N:usize>(a:Dual<N>)->Dual1{Dual1{
 val:[a.val.iter().sum::<f32>()/N as f32],
 dx:[a.dx.iter().sum::<f32>()/N as f32],dy:[a.dy.iter().sum::<f32>()/N as f32]}}
pub fn reduce_add<const N:usize>(a:Dual<N>)->Dual1{Dual1{
 val:[a.val.iter().sum()],dx:[a.dx.iter().sum()],dy:[a.dy.iter().sum()]}}
pub fn sqrt1(u:Dual1)->Dual1{let f=u.val[0].sqrt();chain_rule(u,[f],[0.5/f])}
pub fn dot<const N:usize>(a:Dual<N>,b:Dual<N>)->Dual1{reduce_add(a*b)}
pub fn len_squared<const N:usize>(a:Dual<N>)->Dual1{dot(a,a)}
pub fn len<const N:usize>(a:Dual<N>)->Dual1{sqrt1(len_squared(a))}
pub fn distance<const N:usize>(a:Dual<N>,b:Dual<N>)->Dual1{len(a-b)}
fn cross3(a:[f32;3],b:[f32;3])->[f32;3]{
 [a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn cross(a:Dual3,b:Dual3)->Dual3{let d1=cross3(a.val,b.dx);let d2=cross3(a.dx,b.val);
 let e1=cross3(a.val,b.dy);let e2=cross3(a.dy,b.val);Dual{val:cross3(a.val,b.val),
 dx:[d1[0]+d2[0],d1[1]+d2[1],d1[2]+d2[2]],
 dy:[e1[0]+e2[0],e1[1]+e2[1],e1[2]+e2[2]]}}
pub fn inversesqrt1(u:Dual1)->Dual1{let f=if u.val[0]>0.0{1.0/u.val[0].sqrt()}else{0.0};
 let d=if u.val[0]!=0.0{-0.5*f/u.val[0]}else{0.0};chain_rule(u,[f],[d])}
pub fn normalize<const N:usize>(a:Dual<N>)->Dual<N>{
 let inv=inversesqrt1(len_squared(a));
 Dual{val:a.val.map(|v|v*inv.val[0]),
  dx:std::array::from_fn(|i|a.val[i]*inv.dx[0]+a.dx[i]*inv.val[0]),
  dy:std::array::from_fn(|i|a.val[i]*inv.dy[0]+a.dy[i]*inv.val[0])}}
pub fn safe_normalize<const N:usize>(a:Dual<N>)->Dual<N>{
 if is_zero(len_squared(a)){Dual::zero()}else{normalize(a)}}
pub fn atan2(y:Dual1,x:Dual1)->Dual1{
 let inv=1.0/(x.val[0]*x.val[0]+y.val[0]*y.val[0]);
 chain_rule2(x,y,[y.val[0].atan2(x.val[0])],[-y.val[0]*inv],[x.val[0]*inv])}
pub fn acos(u:Dual1)->Dual1{chain_rule(u,[u.val[0].acos()],
 [-(1.0/(1.0-u.val[0]*u.val[0]).sqrt())])}
pub fn safe_acos(u:Dual1)->Dual1{let d=if u.val[0].abs()>=1.0{0.0}
 else{-(1.0/(1.0-u.val[0]*u.val[0]).sqrt())};
 chain_rule(u,[u.val[0].clamp(-1.0,1.0).acos()],[d])}
pub fn reflect(incident:Dual3,unit_normal:Dual3)->Dual3{
 let d=dot(incident,unit_normal);
 incident-unit_normal*Dual3::constant([d.val[0]*2.0;3])
  -Dual3{val:[0.0;3],dx:unit_normal.val.map(|v|v*d.dx[0]*2.0),
         dy:unit_normal.val.map(|v|v*d.dy[0]*2.0)}}
pub fn refract(incident:Dual3,normal:Dual3,eta:Dual1)->Dual3{
 let ni=dot(incident,normal);
 let k=Dual1::constant([1.0])-eta*eta*(Dual1::constant([1.0])-ni*ni);
 if k.val[0]<0.0{return Dual3::zero();}
 let s=eta*ni+sqrt1(k);
 Dual{val:std::array::from_fn(|i|incident.val[i]*eta.val[0]-normal.val[i]*s.val[0]),
  dx:std::array::from_fn(|i|incident.val[i]*eta.dx[0]+incident.dx[i]*eta.val[0]
   -normal.val[i]*s.dx[0]-normal.dx[i]*s.val[0]),
  dy:std::array::from_fn(|i|incident.val[i]*eta.dy[0]+incident.dy[i]*eta.val[0]
   -normal.val[i]*s.dy[0]-normal.dy[i]*s.val[0])}}
pub fn faceforward(vector:Dual3,incident:Dual3,reference:Dual3)->Dual3{
 if dot(reference,incident).val[0]<0.0{vector}else{-vector}}
pub fn project(v:Dual3,v_proj:Dual3)->Dual3{let ls=dot(v_proj,v_proj);
 if ls.val[0]==0.0{return Dual3::zero();}
 let s=dot(v,v_proj)/ls;
 Dual{val:v_proj.val.map(|x|x*s.val[0]),
  dx:std::array::from_fn(|i|v_proj.val[i]*s.dx[0]+v_proj.dx[i]*s.val[0]),
  dy:std::array::from_fn(|i|v_proj.val[i]*s.dy[0]+v_proj.dy[i]*s.val[0])}}
pub fn sin<const N:usize>(x:Dual<N>)->Dual<N>{
 chain_rule(x,x.val.map(|v|v.sin()),x.val.map(|v|v.cos()))}
pub fn cos<const N:usize>(x:Dual<N>)->Dual<N>{
 chain_rule(x,x.val.map(|v|v.cos()),x.val.map(|v|-v.sin()))}
pub fn tan3(x:Dual3)->Dual3{chain_rule(x,x.val.map(|v|v.tan()),
 x.val.map(|v|{let c=v.cos();1.0/(c*c)}))}
pub fn safe_pow<const N:usize>(u:Dual<N>,v:Dual<N>)->Dual<N>{
 let p:Vec<f32>=(0..N).map(|i|{
  let(a,b)=(u.val[i],v.val[i]-1.0);
  if a<0.0&&b!=(b as i32) as f32{0.0}else{a.powf(b)}}).collect();
 let f:Vec<f32>=(0..N).map(|i|u.val[i]*p[i]).collect();
 chain_rule2(u,v,std::array::from_fn(|i|f[i]),
  std::array::from_fn(|i|v.val[i]*p[i]),
  std::array::from_fn(|i|f[i]*if u.val[i]>0.0{u.val[i].ln()}else{0.0}))}
pub fn map_to_tube(co:Dual3)->Dual2{
 let xy=Dual2{val:[co.val[0],co.val[1]],dx:[co.dx[0],co.dx[1]],dy:[co.dy[0],co.dy[1]]};
 let length=len(xy);
 if length.val[0]<=0.0{return Dual2::zero();}
 let u=(Dual1::constant([1.0])-atan2(co.component(0),co.component(1))
  /std::f32::consts::PI)*0.5;
 let v=(co.component(2)+1.0)*0.5;
 Dual2{val:[u.val[0],v.val[0]],dx:[u.dx[0],v.dx[0]],dy:[u.dy[0],v.dy[0]]}}
pub fn map_to_sphere(co:Dual3)->Dual2{let l=dot(co,co);
 if l.val[0]<=0.0{return Dual2::zero();}
 let u=if co.val[0]==0.0&&co.val[1]==0.0{Dual1::zero()}
  else{Dual1::constant([0.5])-atan2(co.component(0),co.component(1))
   *(1.0/(2.0*std::f32::consts::PI))};
 let v=Dual1::constant([1.0])
  -safe_acos(co.component(2)*inversesqrt1(l))*(1.0/std::f32::consts::PI);
 Dual2{val:[u.val[0],v.val[0]],dx:[u.dx[0],v.dx[0]],dy:[u.dy[0],v.dy[0]]}}
pub fn log3(a:Dual3)->Dual3{Dual{val:a.val.map(|v|v.ln()),
 dx:std::array::from_fn(|i|a.dx[i]/a.val[i]),
 dy:std::array::from_fn(|i|a.dy[i]/a.val[i])}}
#[cfg(test)] mod tests{use super::*;
 #[test] fn product_rule(){let x=Dual1{val:[3.0],dx:[1.0],dy:[0.0]};
  let y=x*x;assert_eq!(y.val,[9.0]);assert_eq!(y.dx,[6.0]);}
 #[test] fn normalize_unit(){let a=Dual3{val:[3.0,4.0,0.0],dx:[0.0;3],dy:[0.0;3]};
  assert!((len(normalize(a)).val[0]-1.0).abs()<1e-6);}}
