//! BxDF dispatch: sampling/evaluating the active closure, probe rays.
//!
//! Own-word Rust mirror: shader/pass descriptors, binding and state
//! tables, and CPU-side logic over plain stand-in types. No GPU calls
//! are made here; a backend consumes these descriptions later.
//! Written, not verified (write-only program: no build was run).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/shaders/eevee_bxdf.bsl.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 199;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: closure dispatch and context amendment mirrored on CPU; GPU closure storage is a descriptor";

/// Small 3-vector stand-in shared by the CPU mirrors in this file.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 { pub x: f32, pub y: f32, pub z: f32 }
impl Vec3 {
    pub const ZERO: Self = Self { x: 0.0, y: 0.0, z: 0.0 };
    pub const ONE: Self = Self { x: 1.0, y: 1.0, z: 1.0 };
    pub fn new(x: f32, y: f32, z: f32) -> Self { Self { x, y, z } }
    pub fn splat(v: f32) -> Self { Self::new(v, v, v) }
    pub fn dot(self, o: Self) -> f32 { self.x*o.x + self.y*o.y + self.z*o.z }
    pub fn cross(self, o: Self) -> Self {
        Self::new(self.y*o.z-self.z*o.y, self.z*o.x-self.x*o.z, self.x*o.y-self.y*o.x)
    }
    pub fn length(self) -> f32 { self.dot(self).sqrt() }
    pub fn normalized(self) -> Self {
        let l = self.length();
        if l > 1e-8 { self * (1.0/l) } else { Self::ZERO }
    }
    pub fn map(self, f: impl Fn(f32)->f32) -> Self { Self::new(f(self.x), f(self.y), f(self.z)) }
    pub fn clamp(self, lo: f32, hi: f32) -> Self { self.map(|v| v.clamp(lo, hi)) }
    pub fn max_component(self) -> f32 { self.x.max(self.y).max(self.z) }
    pub fn is_finite(self) -> bool { self.x.is_finite() && self.y.is_finite() && self.z.is_finite() }
}
impl std::ops::Add for Vec3 { type Output=Self; fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)} }
impl std::ops::Sub for Vec3 { type Output=Self; fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)} }
impl std::ops::Mul<f32> for Vec3 { type Output=Self; fn mul(self,s:f32)->Self{Self::new(self.x*s,self.y*s,self.z*s)} }
impl std::ops::Mul<Vec3> for Vec3 { type Output=Self; fn mul(self,o:Self)->Self{Self::new(self.x*o.x,self.y*o.y,self.z*o.z)} }
impl std::ops::Neg for Vec3 { type Output=Self; fn neg(self)->Self{self*-1.0} }
pub fn saturate(v: f32) -> f32 { v.clamp(0.0, 1.0) }
pub fn mix(a: f32, b: f32, t: f32) -> f32 { a + (b-a)*t }

/// Closure families the dispatcher knows about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClosureKind {
    Diffuse, Translucent, MicrofacetReflect, MicrofacetRefract,
    ThinGlass, Sheen, Emission, Transparent,
}
impl ClosureKind {
    pub fn is_transmission(self) -> bool {
        matches!(self, Self::MicrofacetRefract | Self::ThinGlass | Self::Translucent)
    }
    pub fn is_emissive(self) -> bool { matches!(self, Self::Emission) }
}

/// One weighted closure in a material's closure list.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClosureEntry {
    pub kind: ClosureKind,
    pub weight: Vec3,
    pub roughness: f32,
    pub ior: f32,
}
impl ClosureEntry {
    pub fn new(kind: ClosureKind, weight: Vec3) -> Self {
        Self { kind, weight, roughness: 0.5, ior: 1.5 }
    }
    pub fn weight_luminance(&self) -> f32 {
        self.weight.x * 0.2126 + self.weight.y * 0.7152 + self.weight.z * 0.0722
    }
}

/// Evaluation context handed to closures.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LightEvalContext {
    pub position: Vec3,
    pub normal: Vec3,
    pub view_direction: Vec3,
    pub thickness: f32,
}
impl Default for LightEvalContext {
    fn default() -> Self {
        Self { position: Vec3::ZERO, normal: Vec3::new(0.0,0.0,1.0),
               view_direction: Vec3::new(0.0,0.0,1.0), thickness: 0.0 }
    }
}

/// Amend a context for a specific closure: transmission closures see
/// the un-flipped normal and the thickness; reflection closures see
/// a viewer-facing normal.
pub fn context_amend(ctx: &LightEvalContext, kind: ClosureKind) -> LightEvalContext {
    let mut out = *ctx;
    if kind.is_transmission() {
        out.thickness = ctx.thickness.max(0.0);
    } else {
        if out.normal.dot(out.view_direction) < 0.0 { out.normal = -out.normal; }
        out.thickness = 0.0;
    }
    out
}

/// Amend a sampled ray for tracing: clamp roughness so probe rays do
/// not alias, and offset the origin against self-intersection.
pub fn ray_amend(origin: Vec3, normal: Vec3, roughness: f32) -> (Vec3, f32) {
    (origin + normal.normalized() * 0.001, roughness.clamp(0.05, 1.0))
}

/// Perceived roughness of a closure list: weight-averaged, used to
/// pick probe mip levels and ray cone widths.
pub fn perceived_roughness(closures: &[ClosureEntry]) -> f32 {
    let total: f32 = closures.iter().map(|c| c.weight_luminance()).sum();
    if total <= 0.0 { return 1.0; }
    closures.iter().map(|c| c.roughness * c.weight_luminance()).sum::<f32>() / total
}

/// Pick a closure to sample, proportionally to weight luminance.
/// Returns the index and the selection probability (for the PDF).
pub fn pick_closure(closures: &[ClosureEntry], rand: f32) -> Option<(usize, f32)> {
    let total: f32 = closures.iter().map(|c| c.weight_luminance()).sum();
    if total <= 0.0 || closures.is_empty() { return None; }
    let mut target = rand.clamp(0.0, 0.999_999) * total;
    for (i, c) in closures.iter().enumerate() {
        let w = c.weight_luminance();
        if target < w { return Some((i, w / total)); }
        target -= w;
    }
    let last = closures.len() - 1;
    Some((last, closures[last].weight_luminance() / total))
}

/// Cosine-weighted hemisphere direction (diffuse sampling mirror).
pub fn cosine_sample_hemisphere(normal: Vec3, rand: [f32; 2]) -> Vec3 {
    let r = rand[0].clamp(0.0, 1.0).sqrt();
    let phi = rand[1] * std::f32::consts::TAU;
    let local = Vec3::new(r * phi.cos(), r * phi.sin(),
                          (1.0 - rand[0].clamp(0.0, 1.0)).max(0.0).sqrt());
    let n = normal.normalized();
    let tangent = if n.z.abs() < 0.99 {
        Vec3::new(0.0, 0.0, 1.0).cross(n).normalized()
    } else {
        Vec3::new(0.0, 1.0, 0.0).cross(n).normalized()
    };
    let bitangent = n.cross(tangent);
    (tangent * local.x + bitangent * local.y + n * local.z).normalized()
}

/// Sample result of the dispatcher.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DispatchSample {
    pub closure_index: usize,
    pub direction: Vec3,
    pub weight: Vec3,
    pub pdf: f32,
}

/// Sample the closure list: pick a closure, then a direction. The
/// diffuse family uses cosine sampling; specular families reflect
/// (roughness perturbs the direction in the full GPU version).
pub fn sample_closures(
    closures: &[ClosureEntry],
    ctx: &LightEvalContext,
    rand: [f32; 3],
) -> Option<DispatchSample> {
    let (index, pick_pdf) = pick_closure(closures, rand[0])?;
    let entry = closures[index];
    let amended = context_amend(ctx, entry.kind);
    let direction = match entry.kind {
        ClosureKind::Diffuse | ClosureKind::Translucent | ClosureKind::Sheen =>
            cosine_sample_hemisphere(amended.normal, [rand[1], rand[2]]),
        _ => {
            let v = amended.view_direction.normalized();
            let n = amended.normal.normalized();
            (n * (2.0 * n.dot(v)) - v).normalized()
        }
    };
    let cos = saturate(amended.normal.dot(direction));
    let pdf = pick_pdf * (cos / std::f32::consts::PI).max(1e-6);
    Some(DispatchSample {
        closure_index: index,
        direction,
        weight: entry.weight,
        pdf,
    })
}

/// Evaluate the closure list toward a light direction (diffuse term
/// shown; specular terms live in their own modules).
pub fn eval_closures(closures: &[ClosureEntry], ctx: &LightEvalContext, light_dir: Vec3) -> Vec3 {
    let cos = saturate(ctx.normal.normalized().dot(light_dir.normalized()));
    let mut acc = Vec3::ZERO;
    for c in closures {
        if c.kind == ClosureKind::Diffuse {
            acc = acc + c.weight * (cos / std::f32::consts::PI);
        } else if c.kind == ClosureKind::Emission {
            acc = acc + c.weight;
        }
    }
    acc
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn picking_respects_weights() {
        let closures = [
            ClosureEntry::new(ClosureKind::Diffuse, Vec3::splat(0.75)),
            ClosureEntry::new(ClosureKind::Sheen, Vec3::splat(0.25)),
        ];
        assert_eq!(pick_closure(&closures, 0.5).unwrap().0, 0);
        assert_eq!(pick_closure(&closures, 0.9).unwrap().0, 1);
        assert!(pick_closure(&[], 0.5).is_none());
    }
    #[test]
    fn hemisphere_samples_face_normal() {
        let n = Vec3::new(0.0, 0.0, 1.0);
        for i in 0..16 {
            let d = cosine_sample_hemisphere(n, [i as f32 / 16.0, i as f32 / 7.0]);
            assert!(d.dot(n) >= 0.0);
            assert!((d.length() - 1.0).abs() < 1e-5);
        }
    }
    #[test]
    fn perceived_roughness_average() {
        let mut a = ClosureEntry::new(ClosureKind::Diffuse, Vec3::ONE);
        a.roughness = 1.0;
        let mut b = ClosureEntry::new(ClosureKind::MicrofacetReflect, Vec3::ONE);
        b.roughness = 0.0;
        assert!((perceived_roughness(&[a, b]) - 0.5).abs() < 1e-6);
        assert_eq!(perceived_roughness(&[]), 1.0);
    }
}
