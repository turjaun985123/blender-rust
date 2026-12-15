//! Rust mirror of upstream `intern/cycles/scene/hair.cpp`.

pub const ORIGINAL_PATH: &str = "intern/cycles/scene/hair.cpp";
pub const ORIGINAL_LINES: u32 = 598;
pub const STATUS: &str = "written-partial: shader-eval device pass replaced by caller-supplied transparency values; parallel bounds sequential";

//! Hair implementation: curve bounds, motion interpolation, packing.
use std::collections::HashSet;
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float3 { pub x: f32, pub y: f32, pub z: f32 }
impl Float3 {
    pub fn new(x: f32, y: f32, z: f32) -> Self { Self { x, y, z } }
    pub fn add(self, o: Self) -> Self { Self::new(self.x+o.x, self.y+o.y, self.z+o.z) }
    pub fn sub(self, o: Self) -> Self { Self::new(self.x-o.x, self.y-o.y, self.z-o.z) }
    pub fn scale(self, s: f32) -> Self { Self::new(self.x*s, self.y*s, self.z*s) }
    pub fn dot(self, o: Self) -> f32 { self.x*o.x + self.y*o.y + self.z*o.z }
    pub fn cross(self, o: Self) -> Self {
        Self::new(self.y*o.z-self.z*o.y, self.z*o.x-self.x*o.z,
                  self.x*o.y-self.y*o.x) }
    pub fn lerp(self, o: Self, t: f32) -> Self {
        self.scale(1.0-t).add(o.scale(t)) }
    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite() && self.z.is_finite() }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float4 { pub x: f32, pub y: f32, pub z: f32, pub w: f32 }
impl Float4 {
    pub fn from_packed(p: Float3, r: f32) -> Self {
        Self { x: p.x, y: p.y, z: p.z, w: r } }
    pub fn xyz(self) -> Float3 { Float3::new(self.x, self.y, self.z) }
    pub fn lerp(self, o: Self, t: f32) -> Self {
        Self { x: self.x+(o.x-self.x)*t, y: self.y+(o.y-self.y)*t,
               z: self.z+(o.z-self.z)*t, w: self.w+(o.w-self.w)*t } }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoundBox { pub min: Float3, pub max: Float3 }
impl Default for BoundBox { fn default() -> Self { Self::empty() } }
impl BoundBox {
    pub fn empty() -> Self {
        Self { min: Float3::new(f32::MAX, f32::MAX, f32::MAX),
               max: Float3::new(f32::MIN, f32::MIN, f32::MIN) } }
    pub fn valid(&self) -> bool {
        self.min.is_finite() && self.max.is_finite()
            && self.min.x <= self.max.x }
    pub fn grow_point(&mut self, p: Float3) {
        self.min = Float3::new(self.min.x.min(p.x), self.min.y.min(p.y),
                               self.min.z.min(p.z));
        self.max = Float3::new(self.max.x.max(p.x), self.max.y.max(p.y),
                               self.max.z.max(p.z));
    }
    pub fn grow_sphere(&mut self, c: Float3, r: f32) {
        self.grow_point(c.sub(Float3::new(r, r, r)));
        self.grow_point(c.add(Float3::new(r, r, r)));
    }
    pub fn grow_safe(&mut self, p: Float3, r: f32) {
        if p.is_finite() && r.is_finite() { self.grow_sphere(p, r); }
    }
    pub fn grow(&mut self, o: &BoundBox) {
        if o.valid() { self.grow_point(o.min); self.grow_point(o.max); } }
}
/// Row-major 4x3 transform stand-in (columns + translation).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transform { pub cols: [Float3; 3], pub trans: Float3 }
impl Default for Transform {
    fn default() -> Self {
        Self { cols: [Float3::new(1.0,0.0,0.0), Float3::new(0.0,1.0,0.0),
                      Float3::new(0.0,0.0,1.0)], trans: Float3::default() } }
}
impl Transform {
    pub fn point(&self, p: Float3) -> Float3 {
        self.cols[0].scale(p.x).add(self.cols[1].scale(p.y))
            .add(self.cols[2].scale(p.z)).add(self.trans) }
    pub fn direction(&self, d: Float3) -> Float3 {
        self.cols[0].scale(d.x).add(self.cols[1].scale(d.y))
            .add(self.cols[2].scale(d.z)) }
    pub fn uniform_scale(&self) -> f32 {
        self.cols[0].cross(self.cols[1]).dot(self.cols[2]).abs()
            .powf(1.0/3.0) }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Curve { pub first_key: i32, pub num_keys: i32 }
impl Curve {
    pub fn num_segments(&self) -> i32 { self.num_keys - 1 }
    /// Segment `k` bounds from packed keys + radii.
    pub fn bounds_grow(&self, k: i32, keys: &[Float3], radius: &[f32],
                       bounds: &mut BoundBox) {
        let i = (self.first_key + k) as usize;
        let mr = radius[i].max(radius[i+1]);
        bounds.grow_sphere(keys[i], mr);
        bounds.grow_sphere(keys[i+1], mr);
    }
    /// Segment bounds from float4 keys (w = radius), indices k..k+1.
    pub fn bounds_grow_float4(&self, keys: &[Float4], bounds: &mut BoundBox) {
        let mr = keys[1].w.max(keys[2].w);
        bounds.grow_sphere(keys[1].xyz(), mr);
        bounds.grow_sphere(keys[2].xyz(), mr);
    }
    /// Cardinal (4-key) segment bounds.
    pub fn bounds_grow_cardinal(&self, keys: &[Float4; 4],
                                bounds: &mut BoundBox) {
        self.bounds_grow_float4(keys, bounds);
    }
    /// Aligned-space segment bounds: endpoints transformed, radius kept.
    pub fn bounds_grow_aligned(&self, k: i32, keys: &[Float3],
        radius: &[f32], aligned: &Transform, bounds: &mut BoundBox) {
        let i = (self.first_key + k) as usize;
        let mr = radius[i].max(radius[i+1]);
        bounds.grow_sphere(aligned.point(keys[i]), mr);
        bounds.grow_sphere(aligned.point(keys[i+1]), mr);
    }
}
/// Motion attribute stand-in: per-step key arrays, step 0 = center.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MotionKeys {
    pub steps: Vec<Vec<Float3>>, pub radius_steps: Vec<Vec<f32>>,
}
impl MotionKeys {
    pub fn num_steps(&self) -> usize { self.steps.len() }
    pub fn has_motion(&self) -> bool { self.steps.len() > 1 }
}
fn step_and_t(num_steps: usize, time: f32) -> (usize, f32) {
    let max_step = (num_steps - 1) as f32;
    let step = ((time * max_step) as usize).min(num_steps - 2);
    (step, time * max_step - step as f32)
}
impl Curve {
    fn key_at(&self, motion: &MotionKeys, step: usize, k: usize) -> Float4 {
        let i = self.first_key as usize + k;
        let r = motion.radius_steps.get(step)
            .and_then(|s| s.get(i)).copied().unwrap_or(0.0);
        Float4::from_packed(motion.steps[step][i], r)
    }
    pub fn keys_for_step(&self, motion: &MotionKeys, step: usize,
                         k0: usize, k1: usize) -> [Float4; 2] {
        [self.key_at(motion, step, k0), self.key_at(motion, step, k1)] }
    pub fn cardinal_keys_for_step(&self, motion: &MotionKeys, step: usize,
        k0: usize, k1: usize, k2: usize, k3: usize) -> [Float4; 4] {
        [self.key_at(motion, step, k0), self.key_at(motion, step, k1),
         self.key_at(motion, step, k2), self.key_at(motion, step, k3)] }
    pub fn motion_keys(&self, motion: &MotionKeys, time: f32,
                       k0: usize, k1: usize) -> [Float4; 2] {
        if !motion.has_motion() {
            return self.keys_for_step(motion, 0, k0, k1); }
        let (step, t) = step_and_t(motion.num_steps(), time);
        let a = self.keys_for_step(motion, step, k0, k1);
        let b = self.keys_for_step(motion, step + 1, k0, k1);
        [a[0].lerp(b[0], t), a[1].lerp(b[1], t)]
    }
    pub fn cardinal_motion_keys(&self, motion: &MotionKeys, time: f32,
        k0: usize, k1: usize, k2: usize, k3: usize) -> [Float4; 4] {
        if !motion.has_motion() {
            return self.cardinal_keys_for_step(motion, 0, k0, k1, k2, k3); }
        let (step, t) = step_and_t(motion.num_steps(), time);
        let a = self.cardinal_keys_for_step(motion, step, k0, k1, k2, k3);
        let b = self.cardinal_keys_for_step(motion, step+1, k0, k1, k2, k3);
        [a[0].lerp(b[0], t), a[1].lerp(b[1], t),
         a[2].lerp(b[2], t), a[3].lerp(b[3], t)]
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum CurveShapeType { #[default] Ribbon = 0, Thick = 1, ThickLinear = 2 }
pub const PRIMITIVE_CURVE_THICK: u32 = 1 << 1;
pub const PRIMITIVE_CURVE_RIBBON: u32 = 1 << 2;
pub const PRIMITIVE_CURVE_THICK_LINEAR: u32 =
    PRIMITIVE_CURVE_THICK | PRIMITIVE_CURVE_RIBBON;
pub const PRIMITIVE_MOTION: u32 = 1 << 7;
pub const PRIMITIVE_NUM_BITS: u32 = 8;
pub fn pack_segment(prim_type: u32, segment: u32) -> u32 {
    (segment << PRIMITIVE_NUM_BITS) | prim_type }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KernelCurve {
    pub shader_id: i32, pub first_key: i32, pub num_keys: i32,
    pub prim_type: u32 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KernelCurveSegment { pub prim: i32, pub prim_type: u32 }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ShaderFacts {
    pub has_surface_transparent: bool, pub use_transparent_shadow: bool,
    pub need_update_shadow_transparency: bool, pub kernel_id: i32 }
/// `Hair` geometry record with builtin position/radius attributes.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Hair {
    pub name: String, pub curve_first_key: Vec<i32>,
    pub curve_shader: Vec<i32>, pub keys: Vec<Float3>,
    pub radius: Vec<f32>, pub motion: MotionKeys,
    pub curve_segment_offset: usize, pub curve_shape: CurveShapeType,
    pub bounds: BoundBox, pub prim_offset: i32,
    pub use_motion_blur: bool, pub used_shaders: Vec<ShaderFacts>,
    pub shadow_transparency: Option<Vec<f32>>,
    pub uv_tiles: HashSet<i32>,
}
impl Hair {
    pub fn new() -> Self { Self::default() }
    pub fn add_builtin_attributes(&mut self) {
        if self.motion.steps.is_empty() {
            self.motion.steps.push(self.keys.clone());
            self.motion.radius_steps.push(self.radius.clone());
        }
    }
    pub fn resize_curves(&mut self, num_curves: usize, num_keys: usize) {
        self.keys.resize(num_keys, Float3::default());
        self.radius.resize(num_keys, 0.0);
        self.curve_first_key.resize(num_curves, 0);
        self.curve_shader.resize(num_curves, 0);
        self.motion.steps = vec![self.keys.clone()];
        self.motion.radius_steps = vec![self.radius.clone()];
    }
    pub fn clear(&mut self, preserve_shaders: bool) {
        self.curve_first_key.clear(); self.curve_shader.clear();
        self.keys.clear(); self.radius.clear();
        self.motion = MotionKeys::default();
        if !preserve_shaders { self.used_shaders.clear(); }
        self.add_builtin_attributes();
    }
    pub fn num_keys(&self) -> usize { self.keys.len() }
    pub fn num_curves(&self) -> usize { self.curve_first_key.len() }
    pub fn num_segments(&self) -> usize {
        self.num_keys().saturating_sub(self.num_curves()) }
    pub fn is_traceable(&self) -> bool { self.num_segments() > 0 }
    pub fn get_curve(&self, i: usize) -> Curve {
        let first = self.curve_first_key[i];
        let next = if i + 1 < self.num_curves() {
            self.curve_first_key[i+1] } else { self.num_keys() as i32 };
        Curve { first_key: first, num_keys: next - first }
    }
    pub fn copy_center_to_motion_step(&mut self, motion_step: usize) {
        let attr_step = motion_step + 1;
        if attr_step < self.motion.steps.len() {
            self.motion.steps[attr_step] = self.keys.clone();
        }
        if attr_step < self.motion.radius_steps.len() {
            self.motion.radius_steps[attr_step] = self.radius.clone();
        }
    }
    pub fn get_uv_tiles(&self, tiles: &mut HashSet<i32>) {
        tiles.extend(self.uv_tiles.iter().copied()); }
    pub fn compute_bounds(&mut self) {
        let mut bnds = BoundBox::empty();
        if self.num_keys() > 0 {
            for i in 0..self.num_curves() {
                let curve = self.get_curve(i);
                for k in 0..curve.num_segments() {
                    curve.bounds_grow(k, &self.keys, &self.radius, &mut bnds);
                }
            }
            if self.use_motion_blur && self.motion.has_motion() {
                for step in self.motion.steps.iter().skip(1) {
                    for p in step { bnds.grow_point(*p); }
                }
            }
            if !bnds.valid() {
                bnds = BoundBox::empty();
                for i in 0..self.num_keys() {
                    bnds.grow_safe(self.keys[i], self.radius[i]);
                }
                if self.use_motion_blur && self.motion.has_motion() {
                    for step in self.motion.steps.iter().skip(1) {
                        for p in step { bnds.grow_safe(*p, 0.0); }
                    }
                }
            }
        }
        if !bnds.valid() { bnds.grow_point(Float3::default()); }
        self.bounds = bnds;
    }
    pub fn apply_transform(&mut self, tfm: &Transform, apply_to_motion: bool) {
        let scalar = tfm.uniform_scale();
        for i in 0..self.num_keys() {
            self.keys[i] = tfm.point(self.keys[i]);
            self.radius[i] *= scalar;
        }
        if apply_to_motion && self.motion.has_motion() {
            for step in self.motion.steps.iter_mut().skip(1) {
                for p in step.iter_mut() { *p = tfm.point(*p); }
            }
            for step in self.motion.radius_steps.iter_mut().skip(1) {
                for r in step.iter_mut() { *r *= scalar; }
            }
        }
    }
    pub fn primitive_type(&self) -> u32 {
        let base = match self.curve_shape {
            CurveShapeType::Ribbon => PRIMITIVE_CURVE_RIBBON,
            CurveShapeType::ThickLinear => PRIMITIVE_CURVE_THICK_LINEAR,
            CurveShapeType::Thick => PRIMITIVE_CURVE_THICK,
        };
        if self.use_motion_blur && self.motion.has_motion() {
            base | PRIMITIVE_MOTION } else { base }
    }
    pub fn pack_curves(&self, default_shader_id: i32)
        -> (Vec<KernelCurve>, Vec<KernelCurveSegment>) {
        let prim_type = self.primitive_type();
        let mut curves = Vec::with_capacity(self.num_curves());
        let mut segments = Vec::with_capacity(self.num_segments());
        for i in 0..self.num_curves() {
            let curve = self.get_curve(i);
            let shader_id = self.used_shaders
                .get(self.curve_shader[i].max(0) as usize)
                .map(|s| s.kernel_id).unwrap_or(default_shader_id);
            curves.push(KernelCurve { shader_id,
                first_key: curve.first_key, num_keys: curve.num_keys,
                prim_type });
            for k in 0..curve.num_segments() {
                segments.push(KernelCurveSegment {
                    prim: self.prim_offset + i as i32,
                    prim_type: pack_segment(prim_type, k as u32) });
            }
        }
        (curves, segments)
    }
    pub fn need_shadow_transparency(&self) -> bool {
        self.is_traceable() && self.used_shaders.iter().any(|s|
            s.has_surface_transparent && s.use_transparent_shadow)
    }
    pub fn need_update_shadow_transparency(&self) -> bool {
        self.shadow_transparency.is_none()
            || self.used_shaders.iter()
                .any(|s| s.need_update_shadow_transparency)
    }
    /// Returns whether the attribute changed; `values` replaces the
    /// device shader-eval output (one per key).
    pub fn update_shadow_transparency(&mut self, values: Option<&[f32]>)
        -> bool {
        if !self.need_shadow_transparency() {
            return self.shadow_transparency.take().is_some();
        }
        let Some(values) = values else { return false };
        let existed = self.shadow_transparency.is_some();
        let is_fully_opaque = values.iter().all(|v| *v <= 0.0);
        if is_fully_opaque {
            self.shadow_transparency = None;
            return existed;
        }
        self.shadow_transparency = Some(values.to_vec());
        true
    }
}
/// Shader-eval input records for curve transparency.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ShaderEvalInput {
    pub object: usize, pub prim: i32, pub u: f32, pub v: f32 }
pub fn fill_shader_input(hair: &Hair, object_index: usize)
    -> Vec<ShaderEvalInput> {
    let mut out = Vec::new();
    for i in 0..hair.num_curves() {
        let num_segments = hair.get_curve(i).num_segments();
        for j in 0..=num_segments {
            out.push(ShaderEvalInput { object: object_index,
                prim: hair.prim_offset + i as i32,
                u: if j < num_segments { 0.0 } else { 1.0 },
                v: if j < num_segments { j as f32 } else { (j-1) as f32 } });
        }
    }
    out
}
pub fn read_shader_output(output: &[f32]) -> (Vec<f32>, bool) {
    (output.to_vec(), output.iter().all(|v| *v <= 0.0)) }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn bounds_pack_motion() {
        let mut h = Hair::new();
        h.resize_curves(1, 3);
        h.curve_first_key[0] = 0;
        h.keys = vec![Float3::new(0.0,0.0,0.0), Float3::new(1.0,0.0,0.0),
                      Float3::new(2.0,0.0,0.0)];
        h.radius = vec![0.1, 0.2, 0.1];
        h.compute_bounds();
        assert!((h.bounds.min.x + 0.2).abs() < 1e-6);
        assert!((h.bounds.max.x - 2.2).abs() < 1e-6);
        let (curves, segs) = h.pack_curves(7);
        assert_eq!(curves[0].shader_id, 7);
        assert_eq!(segs.len(), 2);
        assert_eq!(segs[1].prim_type, pack_segment(PRIMITIVE_CURVE_RIBBON, 1));
        h.motion.steps = vec![h.keys.clone(),
            h.keys.iter().map(|p| p.add(Float3::new(0.0, 2.0, 0.0))).collect()];
        h.motion.radius_steps = vec![h.radius.clone(), h.radius.clone()];
        let mk = h.get_curve(0).motion_keys(&h.motion, 0.5, 0, 1);
        assert!((mk[0].y - 1.0).abs() < 1e-6);
    }
}
