//! Rust port of `extern/bullet2/src/LinearMath/btVector3.h` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Original C/C++ body is not copied verbatim;
//! this is an independent safe-Rust reimplementation of its public
//! types/signatures and substantive logic (see STATUS for omissions).
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/LinearMath/btVector3.h";
pub const ORIGINAL_LINES: u32 = 1336;
pub const STATUS: &str = "written-partial: SIMD (SSE/NEON/VMX) specializations of each operation; scalar semantics implemented";

/// btVector3: 3 components in a 4-wide lane (w unused, kept zero).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BtVector3 { pub floats: [f32; 4] }
impl BtVector3 {
    pub const ZERO: Self = Self { floats: [0.;4] };
    pub fn new(x:f32,y:f32,z:f32) -> Self { Self { floats:[x,y,z,0.] } }
    pub fn splat(s:f32) -> Self { Self::new(s,s,s) }
    pub fn x(&self)->f32{self.floats[0]} pub fn y(&self)->f32{self.floats[1]}
    pub fn z(&self)->f32{self.floats[2]} pub fn w(&self)->f32{self.floats[3]}
    pub fn set_x(&mut self,v:f32){self.floats[0]=v;}
    pub fn set_y(&mut self,v:f32){self.floats[1]=v;}
    pub fn set_z(&mut self,v:f32){self.floats[2]=v;}
    pub fn set_w(&mut self,v:f32){self.floats[3]=v;}
    pub fn set_value(&mut self,x:f32,y:f32,z:f32){*self=Self::new(x,y,z);}
    pub fn set_zero(&mut self){*self=Self::ZERO;}
    pub fn is_zero(&self)->bool{self.floats[..3]==[0.,0.,0.]}
    pub fn dot(&self,o:&Self)->f32{
        self.floats[0]*o.floats[0]+self.floats[1]*o.floats[1]+self.floats[2]*o.floats[2]}
    pub fn length2(&self)->f32{self.dot(self)}
    pub fn length(&self)->f32{self.length2().sqrt()}
    pub fn norm(&self)->f32{self.length()}
    pub fn safe_norm(&self)->f32{let l=self.length(); if l>0.{l}else{0.}}
    pub fn normalized(&self)->Self{let l=self.length();
        if l>0.{*self*(1./l)}else{Self::ZERO}}
    pub fn normalize(&mut self)->f32{let l=self.length();
        if l>0.{*self=*self*(1./l);} l}
    pub fn distance2(&self,o:&Self)->f32{(*self-*o).length2()}
    pub fn distance(&self,o:&Self)->f32{(*self-*o).length()}
    pub fn cross(&self,o:&Self)->Self{Self::new(
        self.floats[1]*o.floats[2]-self.floats[2]*o.floats[1],
        self.floats[2]*o.floats[0]-self.floats[0]*o.floats[2],
        self.floats[0]*o.floats[1]-self.floats[1]*o.floats[0])}
    pub fn triple(&self,v1:&Self,v2:&Self)->f32{self.dot(&v1.cross(v2))}
    pub fn absolute(&self)->Self{Self::new(
        self.floats[0].abs(),self.floats[1].abs(),self.floats[2].abs())}
    pub fn min_axis(&self)->usize{let f=&self.floats;
        if f[0]<f[1]{if f[0]<f[2]{0}else{2}}else if f[1]<f[2]{1}else{2}}
    pub fn max_axis(&self)->usize{let f=&self.floats;
        if f[0]<f[1]{if f[1]<f[2]{2}else{1}}else if f[0]<f[2]{2}else{0}}
    pub fn furthest_axis(&self)->usize{self.absolute().max_axis()}
    pub fn closest_axis(&self)->usize{self.absolute().min_axis()}
    pub fn set_interpolate3(&mut self,v0:&Self,v1:&Self,rt:f32){
        let s=1.-rt; for i in 0..3{self.floats[i]=s*v0.floats[i]+rt*v1.floats[i];}}
    pub fn lerp(&self,o:&Self,t:f32)->Self{Self::new(
        self.floats[0]+(o.floats[0]-self.floats[0])*t,
        self.floats[1]+(o.floats[1]-self.floats[1])*t,
        self.floats[2]+(o.floats[2]-self.floats[2])*t)}
    pub fn component_mul(&self,o:&Self)->Self{Self::new(
        self.floats[0]*o.floats[0],self.floats[1]*o.floats[1],self.floats[2]*o.floats[2])}
    pub fn set_max(&mut self,o:&Self){for i in 0..4{
        if o.floats[i]>self.floats[i]{self.floats[i]=o.floats[i];}}}
    pub fn set_min(&mut self,o:&Self){for i in 0..4{
        if o.floats[i]<self.floats[i]{self.floats[i]=o.floats[i];}}}
    pub fn rotate(&self,axis:&Self,angle:f32)->Self{
        // Rodrigues' formula, as upstream btVector3::rotate.
        let a=axis.normalized(); let (s,c)=(angle.sin(),angle.cos());
        *self*c + a.cross(self)*s + a*(a.dot(self)*(1.-c))}
    pub fn angle(&self,o:&Self)->f32{
        let d=(self.length2()*o.length2()).sqrt();
        if d==0.{0.}else{(self.dot(o)/d).clamp(-1.,1.).acos()}}
    pub fn max_dot(&self,array:&[Self])->(usize,f32){
        let mut best=(0usize,f32::MIN);
        for (i,v) in array.iter().enumerate(){let d=self.dot(v);
            if d>best.1{best=(i,d);}} best}
    pub fn min_dot(&self,array:&[Self])->(usize,f32){
        let mut best=(0usize,f32::MAX);
        for (i,v) in array.iter().enumerate(){let d=self.dot(v);
            if d<best.1{best=(i,d);}} best}
    pub fn serialize_float(&self)->BtVector3FloatData{
        BtVector3FloatData{floats:self.floats}}
    pub fn serialize_double(&self)->BtVector3DoubleData{
        BtVector3DoubleData{floats:self.floats.map(|v|v as f64)}}
    pub fn de_serialize_float(d:&BtVector3FloatData)->Self{Self{floats:d.floats}}
    pub fn de_serialize_double(d:&BtVector3DoubleData)->Self{
        Self{floats:d.floats.map(|v|v as f32)}}
}
impl std::ops::Index<usize> for BtVector3 { type Output=f32;
    fn index(&self,i:usize)->&f32{&self.floats[i]} }
impl std::ops::IndexMut<usize> for BtVector3 {
    fn index_mut(&mut self,i:usize)->&mut f32{&mut self.floats[i]} }
impl std::ops::Add for BtVector3{type Output=Self;
    fn add(self,o:Self)->Self{Self::new(self[0]+o[0],self[1]+o[1],self[2]+o[2])}}
impl std::ops::Sub for BtVector3{type Output=Self;
    fn sub(self,o:Self)->Self{Self::new(self[0]-o[0],self[1]-o[1],self[2]-o[2])}}
impl std::ops::Neg for BtVector3{type Output=Self;
    fn neg(self)->Self{Self::new(-self[0],-self[1],-self[2])}}
impl std::ops::Mul<f32> for BtVector3{type Output=Self;
    fn mul(self,s:f32)->Self{Self::new(self[0]*s,self[1]*s,self[2]*s)}}
impl std::ops::Div<f32> for BtVector3{type Output=Self;
    fn div(self,s:f32)->Self{self*(1./s)}}
impl std::ops::AddAssign for BtVector3{fn add_assign(&mut self,o:Self){*self=*self+o;}}
impl std::ops::SubAssign for BtVector3{fn sub_assign(&mut self,o:Self){*self=*self-o;}}
impl std::ops::MulAssign<f32> for BtVector3{fn mul_assign(&mut self,s:f32){*self=*self*s;}}
impl std::ops::DivAssign<f32> for BtVector3{fn div_assign(&mut self,s:f32){*self=*self/s;}}
/// btVector4: all four lanes meaningful.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BtVector4 { pub floats: [f32; 4] }
impl BtVector4 {
    pub fn new(x:f32,y:f32,z:f32,w:f32)->Self{Self{floats:[x,y,z,w]}}
    pub fn from_vector3(v:BtVector3,w:f32)->Self{
        Self::new(v[0],v[1],v[2],w)}
    pub fn get_w(&self)->f32{self.floats[3]}
    pub fn absolute4(&self)->Self{Self{floats:self.floats.map(|v|v.abs())}}
    pub fn max_axis4(&self)->usize{let mut b=0;
        for i in 1..4{if self.floats[i]>self.floats[b]{b=i;}} b}
    pub fn min_axis4(&self)->usize{let mut b=0;
        for i in 1..4{if self.floats[i]<self.floats[b]{b=i;}} b}
    pub fn closest_axis4(&self)->usize{self.absolute4().min_axis4()}
    pub fn serialize(&self)->[f32;4]{self.floats}
    pub fn set_value(&mut self,x:f32,y:f32,z:f32,w:f32){*self=Self::new(x,y,z,w);}
}
#[derive(Clone,Copy,Debug,PartialEq)] pub struct BtVector3FloatData{pub floats:[f32;4]}
#[derive(Clone,Copy,Debug,PartialEq)] pub struct BtVector3DoubleData{pub floats:[f64;4]}
pub type BtVector3Data = BtVector3FloatData;
#[cfg(test)]
mod tests{use super::*;
    #[test] fn ops(){let a=BtVector3::new(1.,0.,0.);let b=BtVector3::new(0.,1.,0.);
        assert_eq!(a.cross(&b),BtVector3::new(0.,0.,1.));
        assert_eq!(a.dot(&b),0.); assert_eq!(a.max_axis(),0);
        assert!((a.angle(&b)-std::f32::consts::FRAC_PI_2).abs()<1e-6);
        assert_eq!(a.max_dot(&[b,a]).0,1);}}
