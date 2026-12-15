//! Rust port of `extern/bullet2/src/LinearMath/btTransformUtil.h` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Original C/C++ body is not copied verbatim;
//! this is an independent safe-Rust reimplementation of its public
//! types/signatures and substantive logic (see STATUS for omissions).
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/LinearMath/btTransformUtil.h";
pub const ORIGINAL_LINES: u32 = 223;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BtVector3(pub [f32; 3]);
impl BtVector3 {
    pub const ZERO: Self = Self([0.0; 3]);
    pub fn new(x: f32, y: f32, z: f32) -> Self { Self([x, y, z]) }
    pub fn dot(self, o: Self) -> f32 { self.0[0]*o.0[0] + self.0[1]*o.0[1] + self.0[2]*o.0[2] }
    pub fn cross(self, o: Self) -> Self { Self([
        self.0[1]*o.0[2]-self.0[2]*o.0[1],
        self.0[2]*o.0[0]-self.0[0]*o.0[2],
        self.0[0]*o.0[1]-self.0[1]*o.0[0]]) }
    pub fn length2(self) -> f32 { self.dot(self) }
    pub fn length(self) -> f32 { self.length2().sqrt() }
    pub fn normalized(self) -> Self { let l=self.length(); if l>0.0 { self*(1.0/l) } else { Self::ZERO } }
}
impl std::ops::Add for BtVector3 { type Output=Self; fn add(self,o:Self)->Self{Self([self.0[0]+o.0[0],self.0[1]+o.0[1],self.0[2]+o.0[2]])} }
impl std::ops::Sub for BtVector3 { type Output=Self; fn sub(self,o:Self)->Self{Self([self.0[0]-o.0[0],self.0[1]-o.0[1],self.0[2]-o.0[2]])} }
impl std::ops::Neg for BtVector3 { type Output=Self; fn neg(self)->Self{Self([-self.0[0],-self.0[1],-self.0[2]])} }
impl std::ops::Mul<f32> for BtVector3 { type Output=Self; fn mul(self,s:f32)->Self{Self([self.0[0]*s,self.0[1]*s,self.0[2]*s])} }
impl std::ops::AddAssign for BtVector3 { fn add_assign(&mut self,o:Self){*self=*self+o;} }
impl std::ops::SubAssign for BtVector3 { fn sub_assign(&mut self,o:Self){*self=*self-o;} }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BtMatrix3x3(pub [BtVector3; 3]); // rows
impl BtMatrix3x3 {
    pub fn identity() -> Self { Self([BtVector3::new(1.,0.,0.),BtVector3::new(0.,1.,0.),BtVector3::new(0.,0.,1.)]) }
    pub fn zero() -> Self { Self([BtVector3::ZERO; 3]) }
    pub fn transpose(self) -> Self { Self([
        BtVector3::new(self.0[0].0[0],self.0[1].0[0],self.0[2].0[0]),
        BtVector3::new(self.0[0].0[1],self.0[1].0[1],self.0[2].0[1]),
        BtVector3::new(self.0[0].0[2],self.0[1].0[2],self.0[2].0[2])]) }
    pub fn mul_vec(self, v: BtVector3) -> BtVector3 {
        BtVector3::new(self.0[0].dot(v), self.0[1].dot(v), self.0[2].dot(v)) }
    pub fn mul_mat(self, o: Self) -> Self {
        let t=o.transpose(); Self([BtVector3::new(self.0[0].dot(t.0[0]),self.0[0].dot(t.0[1]),self.0[0].dot(t.0[2])),
            BtVector3::new(self.0[1].dot(t.0[0]),self.0[1].dot(t.0[1]),self.0[1].dot(t.0[2])),
            BtVector3::new(self.0[2].dot(t.0[0]),self.0[2].dot(t.0[1]),self.0[2].dot(t.0[2]))]) }
}
impl std::ops::Add for BtMatrix3x3 { type Output=Self; fn add(self,o:Self)->Self{Self([self.0[0]+o.0[0],self.0[1]+o.0[1],self.0[2]+o.0[2]])} }
impl std::ops::Sub for BtMatrix3x3 { type Output=Self; fn sub(self,o:Self)->Self{Self([self.0[0]-o.0[0],self.0[1]-o.0[1],self.0[2]-o.0[2]])} }
impl std::ops::AddAssign for BtMatrix3x3 { fn add_assign(&mut self,o:Self){*self=*self+o;} }
impl std::ops::SubAssign for BtMatrix3x3 { fn sub_assign(&mut self,o:Self){*self=*self-o;} }
pub fn outer_product(a: BtVector3, b: BtVector3) -> BtMatrix3x3 {
    BtMatrix3x3([b*a.0[0], b*a.0[1], b*a.0[2]]) }
pub fn skew(v: BtVector3) -> BtMatrix3x3 { BtMatrix3x3([
    BtVector3::new(0.,-v.0[2],v.0[1]), BtVector3::new(v.0[2],0.,-v.0[0]),
    BtVector3::new(-v.0[1],v.0[0],0.)]) }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BtQuaternion { pub x: f32, pub y: f32, pub z: f32, pub w: f32 }
impl BtQuaternion {
    pub fn identity() -> Self { Self { x:0.,y:0.,z:0.,w:1. } }
    pub fn new(x:f32,y:f32,z:f32,w:f32) -> Self { Self{x,y,z,w} }
    pub fn from_axis_angle(axis: BtVector3, angle: f32) -> Self {
        let a = axis.normalized(); let s = (angle*0.5).sin();
        Self::new(a.0[0]*s, a.0[1]*s, a.0[2]*s, (angle*0.5).cos()) }
    pub fn length2(self) -> f32 { self.x*self.x+self.y*self.y+self.z*self.z+self.w*self.w }
    pub fn normalized(self) -> Self { let l=self.length2().sqrt();
        if l>0. { Self::new(self.x/l,self.y/l,self.z/l,self.w/l) } else { Self::identity() } }
    pub fn inverse(self) -> Self { Self::new(-self.x,-self.y,-self.z,self.w) }
    pub fn dot(self,o:Self)->f32{self.x*o.x+self.y*o.y+self.z*o.z+self.w*o.w}
    pub fn mul(self,o:Self)->Self{ Self::new(
        self.w*o.x+self.x*o.w+self.y*o.z-self.z*o.y,
        self.w*o.y-self.x*o.z+self.y*o.w+self.z*o.x,
        self.w*o.z+self.x*o.y-self.y*o.x+self.z*o.w,
        self.w*o.w-self.x*o.x-self.y*o.y-self.z*o.z) }
    pub fn rotate(self, v: BtVector3) -> BtVector3 {
        let qv = BtVector3::new(self.x,self.y,self.z);
        v + qv.cross(v)* (2.0*self.w) + qv.cross(qv.cross(v))*2.0 }
    pub fn angle(self) -> f32 { 2.0 * self.w.clamp(-1.,1.).acos() }
    pub fn axis(self) -> BtVector3 {
        let s = (1.0-self.w*self.w).max(0.).sqrt();
        if s < 1e-6 { BtVector3::new(1.,0.,0.) }
        else { BtVector3::new(self.x/s,self.y/s,self.z/s) } }
    pub fn slerp(self, o: Self, t: f32) -> Self {
        let mut o=o; let mut d=self.dot(o);
        if d<0. { o=Self::new(-o.x,-o.y,-o.z,-o.w); d=-d; }
        if d>0.9995 { return Self::new(self.x+(o.x-self.x)*t,self.y+(o.y-self.y)*t,
            self.z+(o.z-self.z)*t,self.w+(o.w-self.w)*t).normalized(); }
        let theta=d.clamp(-1.,1.).acos(); let s=theta.sin();
        let a=((1.-t)*theta).sin()/s; let b=(t*theta).sin()/s;
        Self::new(self.x*a+o.x*b,self.y*a+o.y*b,self.z*a+o.z*b,self.w*a+o.w*b) }
    pub fn to_matrix(self) -> BtMatrix3x3 {
        let q=self.normalized(); let (x,y,z,w)=(q.x,q.y,q.z,q.w);
        BtMatrix3x3([
            BtVector3::new(1.-2.*(y*y+z*z), 2.*(x*y-z*w), 2.*(x*z+y*w)),
            BtVector3::new(2.*(x*y+z*w), 1.-2.*(x*x+z*z), 2.*(y*z-x*w)),
            BtVector3::new(2.*(x*z-y*w), 2.*(y*z+x*w), 1.-2.*(x*x+y*y))]) }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BtTransform { pub basis: BtMatrix3x3, pub origin: BtVector3 }
impl BtTransform {
    pub fn identity() -> Self { Self { basis: BtMatrix3x3::identity(), origin: BtVector3::ZERO } }
    pub fn new(rot: BtQuaternion, origin: BtVector3) -> Self {
        Self { basis: rot.to_matrix(), origin } }
    pub fn from_basis_origin(basis: BtMatrix3x3, origin: BtVector3) -> Self { Self{basis,origin} }
    pub fn get_origin(&self) -> BtVector3 { self.origin }
    pub fn get_basis(&self) -> BtMatrix3x3 { self.basis }
    pub fn set_origin(&mut self, o: BtVector3) { self.origin=o; }
    pub fn set_basis(&mut self, b: BtMatrix3x3) { self.basis=b; }
    pub fn set_identity(&mut self) { *self=Self::identity(); }
    pub fn mul_point(&self, v: BtVector3) -> BtVector3 { self.basis.mul_vec(v)+self.origin }
    pub fn mul(&self, o: &Self) -> Self { Self {
        basis: self.basis.mul_mat(o.basis),
        origin: self.basis.mul_vec(o.origin)+self.origin } }
    pub fn inverse(&self) -> Self { let t=self.basis.transpose();
        Self { basis:t, origin: -(t.mul_vec(self.origin)) } }
    pub fn inverse_times(&self, o: &Self) -> Self { self.inverse().mul(o) }
    /// invXform: transform a point by the inverse.
    pub fn inv_xform(&self, v: BtVector3) -> BtVector3 {
        self.basis.transpose().mul_vec(v-self.origin) }
}

pub struct BtTransformUtil;
impl BtTransformUtil {
    /// Integrate linear/angular velocity over a timestep (upstream clamps
    /// angular motion to avoid flipping past pi in one step).
    pub fn integrate_transform(cur: &BtTransform, lin_vel: BtVector3, ang_vel: BtVector3,
                               time_step: f32) -> BtTransform {
        let mut predicted = *cur;
        predicted.origin = cur.origin + lin_vel * time_step;
        let ang_len = ang_vel.length();
        if ang_len * time_step > 0.0 {
            let max_angle = std::f32::consts::PI * 0.5;
            let angle = (ang_len * time_step).min(max_angle);
            let dq = BtQuaternion::from_axis_angle(ang_vel, angle);
            let q = quat_from_matrix(cur.basis);
            predicted.basis = dq.mul(q).normalized().to_matrix();
        }
        predicted
    }
    pub fn calculate_diff_axis_angle_quaternion(orn0: BtQuaternion, orn1: BtQuaternion)
        -> (BtVector3, f32) {
        let mut d = orn1.mul(orn0.inverse()).normalized();
        if d.w < 0.0 { d = BtQuaternion::new(-d.x,-d.y,-d.z,-d.w); }
        (d.axis(), d.angle())
    }
    pub fn calculate_velocity_quaternion(pos0: BtVector3, pos1: BtVector3,
        orn0: BtQuaternion, orn1: BtQuaternion, time_step: f32) -> (BtVector3, BtVector3) {
        if time_step == 0.0 { return (BtVector3::ZERO, BtVector3::ZERO); }
        let lin = (pos1 - pos0) * (1.0/time_step);
        let (axis, angle) = Self::calculate_diff_axis_angle_quaternion(orn0, orn1);
        (lin, axis * (angle/time_step))
    }
    pub fn calculate_velocity(t0: &BtTransform, t1: &BtTransform, time_step: f32)
        -> (BtVector3, BtVector3) {
        Self::calculate_velocity_quaternion(t0.origin, t1.origin,
            quat_from_matrix(t0.basis), quat_from_matrix(t1.basis), time_step)
    }
    pub fn calculate_diff_axis_angle(t0: &BtTransform, t1: &BtTransform) -> (BtVector3, f32) {
        Self::calculate_diff_axis_angle_quaternion(
            quat_from_matrix(t0.basis), quat_from_matrix(t1.basis))
    }
}
pub fn quat_from_matrix(m: BtMatrix3x3) -> BtQuaternion {
    let tr = m.0[0].0[0]+m.0[1].0[1]+m.0[2].0[2];
    if tr > 0.0 { let s=(tr+1.0).sqrt()*2.0;
        BtQuaternion::new((m.0[2].0[1]-m.0[1].0[2])/s,(m.0[0].0[2]-m.0[2].0[0])/s,
            (m.0[1].0[0]-m.0[0].0[1])/s,0.25*s).normalized()
    } else if m.0[0].0[0] > m.0[1].0[1] && m.0[0].0[0] > m.0[2].0[2] {
        let s=(1.0+m.0[0].0[0]-m.0[1].0[1]-m.0[2].0[2]).sqrt()*2.0;
        BtQuaternion::new(0.25*s,(m.0[0].0[1]+m.0[1].0[0])/s,(m.0[0].0[2]+m.0[2].0[0])/s,
            (m.0[2].0[1]-m.0[1].0[2])/s).normalized()
    } else if m.0[1].0[1] > m.0[2].0[2] {
        let s=(1.0+m.0[1].0[1]-m.0[0].0[0]-m.0[2].0[2]).sqrt()*2.0;
        BtQuaternion::new((m.0[0].0[1]+m.0[1].0[0])/s,0.25*s,(m.0[1].0[2]+m.0[2].0[1])/s,
            (m.0[0].0[2]-m.0[2].0[0])/s).normalized()
    } else { let s=(1.0+m.0[2].0[2]-m.0[0].0[0]-m.0[1].0[1]).sqrt()*2.0;
        BtQuaternion::new((m.0[0].0[2]+m.0[2].0[0])/s,(m.0[1].0[2]+m.0[2].0[1])/s,0.25*s,
            (m.0[1].0[0]-m.0[0].0[1])/s).normalized() }
}
/// Separating-distance helper over support points (btConvexSeparatingDistanceUtil
/// / btAabbSupport): tracks the closest feature pair along a direction.
#[derive(Clone, Copy, Debug)]
pub struct BtConvexSeparatingDistanceUtil {
    pub separating_distance: f32, pub closest_point_a: BtVector3,
    pub closest_point_b: BtVector3, pub separating_normal: BtVector3,
}
impl Default for BtConvexSeparatingDistanceUtil {
    fn default() -> Self { Self { separating_distance: f32::MAX,
        closest_point_a: BtVector3::ZERO, closest_point_b: BtVector3::ZERO,
        separating_normal: BtVector3::new(1.,0.,0.) } } }
impl BtConvexSeparatingDistanceUtil {
    pub fn update_separating_distance(&mut self, trans_a: &BtTransform, trans_b: &BtTransform,
        support_a: BtVector3, support_b: BtVector3, direction: BtVector3) -> bool {
        let pa = trans_a.mul_point(support_a);
        let pb = trans_b.mul_point(support_b);
        let dist = (pb - pa).dot(direction.normalized());
        if dist < self.separating_distance {
            self.separating_distance = dist;
            self.closest_point_a = pa; self.closest_point_b = pb;
            self.separating_normal = direction.normalized();
            true
        } else { false }
    }
    pub fn get_separating_distance(&self) -> f32 { self.separating_distance }
}
/// AABB support point in a direction.
pub fn bt_aabb_support(half_extents: BtVector3, dir: BtVector3) -> BtVector3 {
    BtVector3::new(
        if dir.0[0] >= 0. { half_extents.0[0] } else { -half_extents.0[0] },
        if dir.0[1] >= 0. { half_extents.0[1] } else { -half_extents.0[1] },
        if dir.0[2] >= 0. { half_extents.0[2] } else { -half_extents.0[2] })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn integrate_and_velocity() {
        let t = BtTransform::identity();
        let p = BtTransformUtil::integrate_transform(&t,
            BtVector3::new(1.,0.,0.), BtVector3::ZERO, 2.0);
        assert_eq!(p.origin, BtVector3::new(2.,0.,0.));
        let (lin, ang) = BtTransformUtil::calculate_velocity(&t, &p, 2.0);
        assert_eq!(lin, BtVector3::new(1.,0.,0.)); assert!(ang.length() < 1e-5);
    }
}
