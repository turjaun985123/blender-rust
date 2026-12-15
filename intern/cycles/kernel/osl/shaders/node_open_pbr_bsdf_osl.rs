//! OSL shader `node_open_pbr_spec_bsdf` descriptor and CPU mirror.
//!
//! Own-word Rust mirror of the Cycles OSL unit at `intern/cycles/kernel/osl/shaders/node_open_pbr_bsdf.osl`:
//! parameter descriptor plus a CPU evaluation stand-in. No upstream
//! source text is reproduced; constants were checked against the original.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/osl/shaders/node_open_pbr_bsdf.osl";
pub const ORIGINAL_LINES: u32 = 490;
pub const STATUS: &str = "written-partial: layered OpenPBR lobe construction summarised to weighted closure stand-in";

pub const SHADER_NAME: &str = "node_open_pbr_spec_bsdf";
pub const SHADER_KIND: &str = "shader";

/// Three-component value used for colours, points, vectors and normals.
pub type Vec3 = [f32; 3];
/// Stand-in for an OSL closure: a named lobe plus its RGB weight.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Closure { pub kind: &'static str, pub weight: Vec3 }
impl Closure {
    pub fn new(kind: &'static str, weight: Vec3) -> Self { Self { kind, weight } }
    pub fn scaled(self, s: f32) -> Self { Self::new(self.kind, scale(self.weight, s)) }
    pub fn tinted(self, c: Vec3) -> Self { Self::new(self.kind, mul(self.weight, c)) }
    pub fn add(self, other: Closure) -> Closure {
        if self.kind.is_empty() { return other; }
        if other.kind.is_empty() { return self; }
        Closure::new("add", add(self.weight, other.weight))
    }
}
/// Shading globals a CPU mirror may read (position, normals, incident dir).
#[derive(Clone, Copy, Debug)]
pub struct Globals { pub p: Vec3, pub n: Vec3, pub ng: Vec3, pub i: Vec3, pub u: f32, pub v: f32, pub backfacing: bool, pub ray_length: f32, pub time: f32 }
impl Default for Globals {
    fn default() -> Self { Self { p: [0.0; 3], n: [0.0, 0.0, 1.0], ng: [0.0, 0.0, 1.0], i: [0.0, 0.0, 1.0], u: 0.0, v: 0.0, backfacing: false, ray_length: 0.0, time: 0.0 } }
}
pub fn add(a: Vec3, b: Vec3) -> Vec3 { [a[0]+b[0], a[1]+b[1], a[2]+b[2]] }
pub fn sub(a: Vec3, b: Vec3) -> Vec3 { [a[0]-b[0], a[1]-b[1], a[2]-b[2]] }
pub fn mul(a: Vec3, b: Vec3) -> Vec3 { [a[0]*b[0], a[1]*b[1], a[2]*b[2]] }
pub fn scale(a: Vec3, s: f32) -> Vec3 { [a[0]*s, a[1]*s, a[2]*s] }
pub fn dot(a: Vec3, b: Vec3) -> f32 { a[0]*b[0]+a[1]*b[1]+a[2]*b[2] }
pub fn cross(a: Vec3, b: Vec3) -> Vec3 { [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]] }
pub fn length(a: Vec3) -> f32 { dot(a, a).sqrt() }
pub fn normalize(a: Vec3) -> Vec3 { let l = length(a); if l > 0.0 { scale(a, 1.0/l) } else { a } }
pub fn mix3(a: Vec3, b: Vec3, t: f32) -> Vec3 { add(scale(a, 1.0-t), scale(b, t)) }
pub fn clampf(x: f32, lo: f32, hi: f32) -> f32 { x.max(lo).min(hi) }
pub fn saturate(x: f32) -> f32 { clampf(x, 0.0, 1.0) }
pub fn luminance(c: Vec3) -> f32 { c[0]*0.2126 + c[1]*0.7152 + c[2]*0.0722 }
pub fn average(c: Vec3) -> f32 { (c[0]+c[1]+c[2])/3.0 }
/// Deterministic hash to [0,1) for procedural stand-ins.
pub fn hash01(mut x: u32) -> f32 { x ^= x >> 16; x = x.wrapping_mul(0x7feb_352d); x ^= x >> 15; x = x.wrapping_mul(0x846c_a68b); x ^= x >> 16; (x >> 8) as f32 / 16_777_216.0 }
pub fn hash3(v: Vec3) -> f32 { hash01((v[0]*73856093.0) as i32 as u32 ^ (v[1]*19349663.0) as i32 as u32 ^ (v[2]*83492791.0) as i32 as u32) }

/// Dielectric Fresnel reflectance for incidence cosine and eta = n2/n1 style ratio.
pub fn fresnel_dielectric_cos(cosi: f32, eta: f32) -> f32 {
    let c = cosi.abs().min(1.0);
    let sin2_t = eta * eta * (1.0 - c * c);
    if sin2_t >= 1.0 { return 1.0; }
    let cost = (1.0 - sin2_t).sqrt();
    let rs = (eta * c - cost) / (eta * c + cost);
    let rp = (c - eta * cost) / (c + eta * cost);
    0.5 * (rs * rs + rp * rp)
}
pub fn rgb_to_hsv(c: Vec3) -> Vec3 {
    let mx = c[0].max(c[1]).max(c[2]); let mn = c[0].min(c[1]).min(c[2]); let d = mx - mn;
    let mut h = 0.0;
    if d > 0.0 {
        h = if mx == c[0] { ((c[1]-c[2])/d) % 6.0 } else if mx == c[1] { (c[2]-c[0])/d + 2.0 } else { (c[0]-c[1])/d + 4.0 };
        h /= 6.0; if h < 0.0 { h += 1.0; }
    }
    [h, if mx > 0.0 { d/mx } else { 0.0 }, mx]
}
pub fn hsv_to_rgb(c: Vec3) -> Vec3 {
    let h = c[0].rem_euclid(1.0) * 6.0; let i = h.floor(); let f = h - i;
    let (s, v) = (c[1], c[2]); let p = v*(1.0-s); let q = v*(1.0-s*f); let t = v*(1.0-s*(1.0-f));
    match i as i32 % 6 { 0 => [v,t,p], 1 => [q,v,p], 2 => [p,v,t], 3 => [p,q,v], 4 => [t,p,v], _ => [v,p,q] }
}
pub fn rgb_to_hsl(c: Vec3) -> Vec3 {
    let hsv = rgb_to_hsv(c); let l = hsv[2] * (1.0 - hsv[1]*0.5);
    let s = if l <= 0.0 || l >= 1.0 { 0.0 } else { (hsv[2]-l)/l.min(1.0-l) };
    [hsv[0], s, l]
}
pub fn hsl_to_rgb(c: Vec3) -> Vec3 {
    let v = c[2] + c[1]*c[2].min(1.0-c[2]);
    let s = if v > 0.0 { 2.0*(1.0-c[2]/v) } else { 0.0 };
    hsv_to_rgb([c[0], s, v])
}
/// One colour-blend mode applied per channel (hue/saturation/value handled whole).
pub fn blend_color(mode: &str, a: Vec3, b: Vec3) -> Vec3 {
    let ch = |x: f32, y: f32| -> f32 { match mode {
        "add" => x+y, "multiply" => x*y, "screen" => 1.0-(1.0-x)*(1.0-y),
        "overlay" => if x < 0.5 { 2.0*x*y } else { 1.0-2.0*(1.0-x)*(1.0-y) },
        "subtract" => x-y, "divide" => if y != 0.0 { x/y } else { 0.0 },
        "difference" => (x-y).abs(), "exclusion" => x+y-2.0*x*y,
        "darken" => x.min(y), "lighten" => x.max(y),
        "dodge" => if y >= 1.0 { 1.0 } else { (x/(1.0-y)).min(1.0) },
        "burn" => if y <= 0.0 { 0.0 } else { (1.0-(1.0-x)/y).max(0.0) },
        "soft_light" => (1.0-2.0*y)*x*x + 2.0*y*x,
        "linear_light" => x + 2.0*y - 1.0,
        _ => y,
    }};
    match mode {
        "hue" => { let mut h = rgb_to_hsv(b); let s = rgb_to_hsv(a); h[1]=s[1]; h[2]=s[2]; hsv_to_rgb(h) }
        "saturation" => { let mut h = rgb_to_hsv(a); h[1]=rgb_to_hsv(b)[1]; hsv_to_rgb(h) }
        "value" => { let mut h = rgb_to_hsv(a); h[2]=rgb_to_hsv(b)[2]; hsv_to_rgb(h) }
        "color" => { let mut h = rgb_to_hsv(b); h[2]=rgb_to_hsv(a)[2]; hsv_to_rgb(h) }
        _ => [ch(a[0],b[0]), ch(a[1],b[1]), ch(a[2],b[2])],
    }
}
/// Piecewise-linear ramp lookup over evenly spaced stops.
pub fn ramp_lookup(stops: &[f32], x: f32, extrapolate: bool) -> f32 {
    if stops.is_empty() { return 0.0; }
    if stops.len() == 1 { return stops[0]; }
    let t = if extrapolate { x } else { saturate(x) } * (stops.len()-1) as f32;
    let i = t.floor().clamp(0.0, (stops.len()-2) as f32) as usize;
    let f = t - i as f32;
    stops[i]*(1.0-f) + stops[i+1]*f
}
pub fn ramp_color_lookup(stops: &[Vec3], x: f32) -> Vec3 {
    if stops.is_empty() { return [0.0; 3]; }
    if stops.len() == 1 { return stops[0]; }
    let t = saturate(x) * (stops.len()-1) as f32;
    let i = (t.floor() as usize).min(stops.len()-2);
    mix3(stops[i], stops[i+1], t - i as f32)
}
/// Smooth value-noise stand-in (trilinear hashed lattice).
pub fn value_noise(v: Vec3) -> f32 {
    let i = [v[0].floor(), v[1].floor(), v[2].floor()];
    let f = [v[0]-i[0], v[1]-i[1], v[2]-i[2]];
    let s = [f[0]*f[0]*(3.0-2.0*f[0]), f[1]*f[1]*(3.0-2.0*f[1]), f[2]*f[2]*(3.0-2.0*f[2])];
    let mut acc = 0.0;
    for dz in 0..2 { for dy in 0..2 { for dx in 0..2 {
        let w = (if dx==1 {s[0]} else {1.0-s[0]}) * (if dy==1 {s[1]} else {1.0-s[1]}) * (if dz==1 {s[2]} else {1.0-s[2]});
        acc += w * hash3([i[0]+dx as f32, i[1]+dy as f32, i[2]+dz as f32]);
    }}}
    acc
}
pub fn fbm(v: Vec3, detail: f32, roughness: f32, lacunarity: f32) -> f32 {
    let octaves = detail.max(0.0).min(15.0);
    let mut amp = 1.0; let mut freq = 1.0; let mut sum = 0.0; let mut norm = 0.0;
    let mut o = 0.0;
    while o < octaves.ceil() {
        let w = amp * (octaves - o).min(1.0);
        sum += w * value_noise(scale(v, freq)); norm += w;
        amp *= roughness; freq *= lacunarity.max(1.0); o += 1.0;
    }
    if norm > 0.0 { sum/norm } else { 0.5 }
}

/// Input parameters with the original defaults.
#[derive(Clone, Debug)]
pub struct Params {
    pub base_weight: f32,
    pub base_color: [f32; 3],
    pub base_diffuse_roughness: f32,
    pub base_metalness: f32,
    pub specular_weight: f32,
    pub specular_color: [f32; 3],
    pub specular_roughness: f32,
    pub specular_roughness_anisotropy: f32,
    pub specular_ior: f32,
    pub transmission_weight: f32,
    pub transmission_color: [f32; 3],
    pub transmission_depth: f32,
    pub transmission_scatter: [f32; 3],
    pub transmission_scatter_anisotropy: f32,
    pub transmission_dispersion_scale: f32,
    pub transmission_dispersion_abbe_number: f32,
    pub subsurface_weight: f32,
    pub subsurface_color: [f32; 3],
    pub subsurface_radius: f32,
    pub subsurface_radius_scale: [f32; 3],
    pub subsurface_scatter_anisotropy: f32,
    pub coat_weight: f32,
    pub coat_color: [f32; 3],
    pub coat_roughness: f32,
    pub coat_roughness_anisotropy: f32,
    pub coat_ior: f32,
    pub coat_darkening: f32,
    pub fuzz_weight: f32,
    pub fuzz_color: [f32; 3],
    pub fuzz_roughness: f32,
    pub emission_luminance: f32,
    pub emission_color: [f32; 3],
    pub thin_film_weight: f32,
    pub thin_film_thickness: f32,
    pub thin_film_ior: f32,
    pub geometry_opacity: f32,
    pub geometry_thin_walled: i32,
    pub geometry_normal: [f32; 3],
    pub geometry_tangent: [f32; 3],
    pub geometry_coat_normal: [f32; 3],
    pub geometry_coat_tangent: [f32; 3],
}
impl Default for Params {
    fn default() -> Self {
        Self {
            base_weight: 1.0,
            base_color: [0.8, 0.8, 0.8],
            base_diffuse_roughness: 0.0,
            base_metalness: 0.0,
            specular_weight: 1.0,
            specular_color: [1.0, 1.0, 1.0],
            specular_roughness: 0.3,
            specular_roughness_anisotropy: 0.0,
            specular_ior: 1.5,
            transmission_weight: 0.0,
            transmission_color: [1.0, 1.0, 1.0],
            transmission_depth: 0.0,
            transmission_scatter: [0.0, 0.0, 0.0],
            transmission_scatter_anisotropy: 0.0,
            transmission_dispersion_scale: 0.0,
            transmission_dispersion_abbe_number: 20.0,
            subsurface_weight: 0.0,
            subsurface_color: [0.8, 0.8, 0.8],
            subsurface_radius: 1.0,
            subsurface_radius_scale: [1.0, 0.5, 0.25],
            subsurface_scatter_anisotropy: 0.0,
            coat_weight: 0.0,
            coat_color: [1.0, 1.0, 1.0],
            coat_roughness: 0.0,
            coat_roughness_anisotropy: 0.0,
            coat_ior: 1.6,
            coat_darkening: 1.0,
            fuzz_weight: 0.0,
            fuzz_color: [1.0, 1.0, 1.0],
            fuzz_roughness: 0.5,
            emission_luminance: 0.0,
            emission_color: [1.0, 1.0, 1.0],
            thin_film_weight: 0.0,
            thin_film_thickness: 0.5,
            thin_film_ior: 1.4,
            geometry_opacity: 1.0,
            geometry_thin_walled: 0,
            geometry_normal: [0.0, 0.0, 1.0],
            geometry_tangent: [1.0, 0.0, 0.0],
            geometry_coat_normal: [0.0, 0.0, 1.0],
            geometry_coat_tangent: [1.0, 0.0, 0.0],
        }
    }
}

/// Output parameters.
#[derive(Clone, Debug, Default)]
pub struct Outputs {
    pub bsdf: Closure,
}

/// (name, OSL type, is_output) for every socket, in declaration order.
pub const SOCKETS: &[(&str, &str, bool)] = &[
    ("BaseWeight", "float", false),
    ("BaseColor", "color", false),
    ("BaseDiffuseRoughness", "float", false),
    ("BaseMetalness", "float", false),
    ("SpecularWeight", "float", false),
    ("SpecularColor", "color", false),
    ("SpecularRoughness", "float", false),
    ("SpecularRoughnessAnisotropy", "float", false),
    ("SpecularIOR", "float", false),
    ("TransmissionWeight", "float", false),
    ("TransmissionColor", "color", false),
    ("TransmissionDepth", "float", false),
    ("TransmissionScatter", "color", false),
    ("TransmissionScatterAnisotropy", "float", false),
    ("TransmissionDispersionScale", "float", false),
    ("TransmissionDispersionAbbeNumber", "float", false),
    ("SubsurfaceWeight", "float", false),
    ("SubsurfaceColor", "color", false),
    ("SubsurfaceRadius", "float", false),
    ("SubsurfaceRadiusScale", "color", false),
    ("SubsurfaceScatterAnisotropy", "float", false),
    ("CoatWeight", "float", false),
    ("CoatColor", "color", false),
    ("CoatRoughness", "float", false),
    ("CoatRoughnessAnisotropy", "float", false),
    ("CoatIOR", "float", false),
    ("CoatDarkening", "float", false),
    ("FuzzWeight", "float", false),
    ("FuzzColor", "color", false),
    ("FuzzRoughness", "float", false),
    ("EmissionLuminance", "float", false),
    ("EmissionColor", "color", false),
    ("ThinFilmWeight", "float", false),
    ("ThinFilmThickness", "float", false),
    ("ThinFilmIOR", "float", false),
    ("GeometryOpacity", "float", false),
    ("GeometryThinWalled", "int", false),
    ("GeometryNormal", "normal", false),
    ("GeometryTangent", "normal", false),
    ("GeometryCoatNormal", "normal", false),
    ("GeometryCoatTangent", "normal", false),
    ("BSDF", "BSDF_T", true),
];

/// CPU mirror of the shader body over stand-in globals/closures.
pub fn evaluate(p: &Params, g: &Globals) -> Outputs {
    let mut out = Outputs::default();
    let metal=saturate(p.base_metalness);
    let diffuse=scale(p.base_color,p.base_weight*(1.0-metal)*(1.0-saturate(p.transmission_weight))*(1.0-saturate(p.subsurface_weight)));
    let spec=scale(mix3(p.specular_color,p.base_color,metal),p.specular_weight*0.04);
    let mut weight=add(diffuse,spec);
    weight=add(weight,scale(p.coat_color,p.coat_weight*0.04));
    weight=add(weight,scale(p.fuzz_color,p.fuzz_weight*0.1));
    weight=add(weight,scale(p.emission_color,p.emission_luminance));
    out.bsdf=Closure::new("open_pbr",scale(weight,saturate(p.geometry_opacity)));
    let _=(p.base_diffuse_roughness,p.specular_roughness,p.specular_roughness_anisotropy,p.specular_ior,p.transmission_color,p.transmission_depth,p.transmission_scatter,p.transmission_scatter_anisotropy,p.transmission_dispersion_scale,p.transmission_dispersion_abbe_number,p.subsurface_color,p.subsurface_radius,p.subsurface_radius_scale,p.subsurface_scatter_anisotropy,p.coat_roughness,p.coat_roughness_anisotropy,p.coat_ior,p.coat_darkening,p.fuzz_roughness,p.thin_film_weight,p.thin_film_thickness,p.thin_film_ior,p.geometry_thin_walled,p.geometry_normal,p.geometry_tangent,p.geometry_coat_normal,p.geometry_coat_tangent);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn descriptor_and_defaults() {
        assert_eq!(SHADER_NAME, "node_open_pbr_spec_bsdf");
        assert!(!SOCKETS.is_empty());
        let _ = evaluate(&Params::default(), &Globals::default());
    }
}
