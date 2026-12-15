//! Randomize-vertices operator (`TRANSFORM_OT_vertex_random`).
//! Mirrors `object_random.cc`: displace edit-mode transverts by a seeded
//! random unit vector scaled by `offset * t`, `t` blending random vs
//! constant magnitude via `uniform`, optionally slerping toward normals.
//! Extra objects in multi-object edit mode are seeded by name hash so the
//! result does not depend on object order.

pub const ORIGINAL_PATH: &str = "source/blender/editors/object/object_random.cc";
pub const ORIGINAL_LINES: u32 = 180;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3(pub [f32; 3]);
impl Vec3 {
    pub fn dot(self, o: Self) -> f32 { self.0.iter().zip(o.0).map(|(a, b)| a * b).sum() }
    pub fn len(self) -> f32 { self.dot(self).sqrt() }
    pub fn normalized(self) -> Self {
        let l = self.len();
        if l > 0.0 { Self([self.0[0] / l, self.0[1] / l, self.0[2] / l]) } else { self }
    }
    pub fn neg(self) -> Self { Self([-self.0[0], -self.0[1], -self.0[2]]) }
    pub fn add_scaled(self, o: Self, s: f32) -> Self {
        Self([self.0[0] + o.0[0] * s, self.0[1] + o.0[1] * s, self.0[2] + o.0[2] * s])
    }
    pub fn slerp(self, o: Self, t: f32) -> Self {
        let (a, b) = (self.normalized(), o.normalized());
        let d = a.dot(b).clamp(-1.0, 1.0);
        if d > 0.9995 { return a.add_scaled(b.add_scaled(a, -1.0), t).normalized(); }
        let theta = d.acos();
        let sin = theta.sin();
        if sin.abs() < 1e-6 { return a; }
        let (wa, wb) = (((1.0 - t) * theta).sin() / sin, (t * theta).sin() / sin);
        Self([a.0[0] * wa + b.0[0] * wb, a.0[1] * wa + b.0[1] * wb, a.0[2] * wa + b.0[2] * wb])
    }
}

/// Deterministic RNG stand-in for `RandomNumberGenerator` (xorshift32).
#[derive(Clone, Debug)]
pub struct Rng(u32);
impl Rng {
    pub fn new(seed: u32) -> Self { Self(if seed == 0 { 0x9e37_79b9 } else { seed }) }
    pub fn next_u32(&mut self) -> u32 {
        let mut x = self.0;
        x ^= x << 13; x ^= x >> 17; x ^= x << 5;
        self.0 = x; x
    }
    pub fn get_float(&mut self) -> f32 { (self.next_u32() >> 8) as f32 / (1u32 << 24) as f32 }
    pub fn get_unit_float3(&mut self) -> Vec3 {
        let z = self.get_float() * 2.0 - 1.0;
        let phi = self.get_float() * std::f32::consts::TAU;
        let r = (1.0 - z * z).max(0.0).sqrt();
        Vec3([r * phi.cos(), r * phi.sin(), z])
    }
}

pub const TX_VERT_USE_NORMAL: u32 = 1 << 0;

#[derive(Clone, Copy, Debug)]
pub struct TransVert { pub loc: Vec3, pub normal: Vec3, pub flag: u32 }

pub fn object_rand_transverts(
    tvs: &mut [TransVert], offset: f32, uniform: f32, normal_factor: f32, seed: u32,
) -> bool {
    if tvs.is_empty() { return false; }
    let use_normal = normal_factor != 0.0;
    let mut rng = Rng::new(seed);
    for tv in tvs.iter_mut() {
        let t = (uniform + (1.0 - uniform) * rng.get_float()).max(0.0);
        let mut vec = rng.get_unit_float3();
        if use_normal && tv.flag & TX_VERT_USE_NORMAL != 0 {
            // Avoid >90-degree rotation when aligning with the normal.
            let no = if vec.dot(tv.normal) < 0.0 { tv.normal.neg() } else { tv.normal };
            vec = vec.slerp(no, normal_factor);
        }
        tv.loc = tv.loc.add_scaled(vec, offset * t);
    }
    true
}

#[derive(Clone, Debug)]
pub struct EditObject {
    pub name: String,
    pub transverts: Vec<TransVert>,
    pub shape_key_locked: bool,
    pub notified_transform: bool,
}

pub fn strhash(s: &str) -> u32 {
    let mut h = 0x811c_9dc5u32;
    for b in s.bytes() { h ^= b as u32; h = h.wrapping_mul(0x0100_0193); }
    h
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperatorStatus { Finished, Cancelled }

#[derive(Clone, Copy, Debug, Default)]
pub struct VertexRandomProps {
    pub offset: f32,
    pub uniform: f32,
    pub normal: f32,
    pub seed: i32,
}
impl VertexRandomProps {
    pub fn clamped(mut self) -> Self {
        self.uniform = self.uniform.clamp(0.0, 1.0);
        self.normal = self.normal.clamp(0.0, 1.0);
        self.seed = self.seed.clamp(0, 10000);
        self
    }
}

pub fn object_rand_verts_exec(objects: &mut [EditObject], props: VertexRandomProps) -> OperatorStatus {
    let props = props.clamped();
    let mut changed = false;
    for (index, ob) in objects.iter_mut().enumerate() {
        if ob.shape_key_locked || ob.transverts.is_empty() { continue; }
        if props.normal != 0.0 {
            for tv in &mut ob.transverts { tv.flag |= TX_VERT_USE_NORMAL; }
        }
        let seed = if index == 0 { props.seed as u32 }
            else { (props.seed as u32).wrapping_add(strhash(&ob.name)) };
        if object_rand_transverts(&mut ob.transverts, props.offset, props.uniform, props.normal, seed) {
            ob.notified_transform = true;
            changed = true;
        }
    }
    if changed { OperatorStatus::Finished } else { OperatorStatus::Cancelled }
}

#[derive(Clone, Copy, Debug)]
pub struct OperatorDef {
    pub idname: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub flags: &'static [&'static str],
    pub poll: &'static str,
    pub props: &'static [(&'static str, &'static str, &'static str)],
}
pub const TRANSFORM_OT_VERTEX_RANDOM: OperatorDef = OperatorDef {
    idname: "TRANSFORM_OT_vertex_random",
    name: "Randomize",
    description: "Randomize vertices",
    flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO"],
    poll: "ED_transverts_poll",
    props: &[
        ("offset", "Amount", "Distance to offset, soft -10..10"),
        ("uniform", "Uniform", "Increase for uniform offset distance, 0..1"),
        ("normal", "Normal", "Align offset direction to normals, 0..1"),
        ("seed", "Random Seed", "Seed for the random number generator, 0..10000"),
    ],
};

#[cfg(test)]
mod tests {
    use super::*;
    fn tv() -> TransVert { TransVert { loc: Vec3([0.0; 3]), normal: Vec3([0.0, 0.0, 1.0]), flag: 0 } }
    #[test]
    fn empty_fails_uniform_one_constant_magnitude() {
        assert!(!object_rand_transverts(&mut [], 1.0, 0.0, 0.0, 1));
        let mut v = vec![tv(), tv(), tv()];
        assert!(object_rand_transverts(&mut v, 2.0, 1.0, 0.0, 42));
        for t in &v { assert!((t.loc.len() - 2.0).abs() < 1e-5); }
    }
    #[test]
    fn deterministic_and_normal_alignment() {
        let (mut a, mut b) = (vec![tv(); 4], vec![tv(); 4]);
        object_rand_transverts(&mut a, 1.0, 0.5, 0.0, 7);
        object_rand_transverts(&mut b, 1.0, 0.5, 0.0, 7);
        assert_eq!(a[0].loc, b[0].loc);
        let mut c = vec![TransVert { flag: TX_VERT_USE_NORMAL, ..tv() }];
        object_rand_transverts(&mut c, 1.0, 1.0, 1.0, 7);
        assert!(c[0].loc.0[2].abs() > 0.99);
    }
    #[test]
    fn exec_skips_locked_and_empty() {
        let mut obs = vec![
            EditObject { name: "A".into(), transverts: vec![], shape_key_locked: false, notified_transform: false },
            EditObject { name: "B".into(), transverts: vec![tv()], shape_key_locked: true, notified_transform: false },
        ];
        let p = VertexRandomProps { offset: 1.0, uniform: 1.0, ..Default::default() };
        assert_eq!(object_rand_verts_exec(&mut obs, p), OperatorStatus::Cancelled);
        obs[1].shape_key_locked = false;
        assert_eq!(object_rand_verts_exec(&mut obs, p), OperatorStatus::Finished);
        assert!(obs[1].notified_transform);
    }
}
