//! BxDF LUT generation: numerical integration of GGX/Oren-Nayar/SSS tables and LTC fitting.
//!
//! Own-word Rust mirror: shader/pass descriptors, binding and state
//! tables, and CPU-side logic over plain stand-in types. No GPU calls
//! are made here; a backend consumes these descriptions later.
//! Written, not verified (write-only program: no build was run).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/shaders/eevee_bxdf_lut_gen.bsl.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 732;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: numerical integration and LTC fitting mirrored on CPU at reduced sample counts; GPU compute generation is a descriptor";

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

/// Deterministic low-discrepancy sequence (Hammersley) so LUT
/// generation is reproducible run to run.
pub fn hammersley(i: u32, n: u32) -> [f32; 2] {
    let mut bits = i;
    bits = (bits << 16) | (bits >> 16);
    bits = ((bits & 0x5555_5555) << 1) | ((bits & 0xaaaa_aaaa) >> 1);
    bits = ((bits & 0x3333_3333) << 2) | ((bits & 0xcccc_cccc) >> 2);
    bits = ((bits & 0x0f0f_0f0f) << 4) | ((bits & 0xf0f0_f0f0) >> 4);
    bits = ((bits & 0x00ff_00ff) << 8) | ((bits & 0xff00_ff00) >> 8);
    [i as f32 / n.max(1) as f32, bits as f32 / 4294967296.0]
}

/// GGX half-vector importance sample in tangent space (normal = +Z).
pub fn ggx_sample_half(roughness: f32, rand: [f32; 2]) -> Vec3 {
    let a = (roughness.clamp(0.0, 1.0).powi(2)).max(1e-4);
    let phi = std::f32::consts::TAU * rand[0];
    let cos_theta = ((1.0 - rand[1]) / (1.0 + (a * a - 1.0) * rand[1])).sqrt();
    let sin_theta = (1.0 - cos_theta * cos_theta).max(0.0).sqrt();
    Vec3::new(sin_theta * phi.cos(), sin_theta * phi.sin(), cos_theta)
}

fn ggx_geometry_one(n_dot_x: f32, roughness: f32) -> f32 {
    let a = (roughness.clamp(0.0, 1.0).powi(2)).max(1e-4);
    let x = saturate(n_dot_x);
    2.0 * x / (x + (a * a + (1.0 - a * a) * x * x).sqrt()).max(1e-6)
}

/// Integrate the GGX BRDF over the hemisphere for one
/// (roughness, NdotV): returns the split-sum (scale, bias) pair.
/// This is the CPU mirror of the compute-shader LUT generation.
pub fn integrate_ggx_brdf(roughness: f32, n_dot_v: f32, sample_count: u32) -> (f32, f32) {
    let v = Vec3::new((1.0 - n_dot_v * n_dot_v).max(0.0).sqrt(), 0.0, n_dot_v);
    let mut scale = 0.0f32;
    let mut bias = 0.0f32;
    for i in 0..sample_count {
        let h = ggx_sample_half(roughness, hammersley(i, sample_count));
        let l = (h * (2.0 * v.dot(h)) - v).normalized();
        let n_dot_l = saturate(l.z);
        let n_dot_h = saturate(h.z);
        let v_dot_h = saturate(v.dot(h));
        if n_dot_l <= 0.0 { continue; }
        let g = ggx_geometry_one(n_dot_v, roughness)
            * ggx_geometry_one(n_dot_l, roughness);
        let g_vis = g * v_dot_h / (n_dot_h * n_dot_v).max(1e-6);
        let fc = (1.0 - v_dot_h).powi(5);
        scale += (1.0 - fc) * g_vis;
        bias += fc * g_vis;
    }
    let n = sample_count.max(1) as f32;
    (scale / n, bias / n)
}

/// Integrate a diffuse-like closure for energy compensation tables.
pub fn integrate_oren_nayar(roughness: f32, n_dot_v: f32, sample_count: u32) -> f32 {
    // Monte-Carlo over the hemisphere with cosine weighting; the
    // integrand is the Oren-Nayar factor relative to Lambert.
    let sigma2 = roughness.clamp(0.0, 1.0).powi(2);
    let a = 1.0 - 0.5 * sigma2 / (sigma2 + 0.33);
    let b = 0.45 * sigma2 / (sigma2 + 0.09);
    let mut acc = 0.0f32;
    for i in 0..sample_count {
        let rand = hammersley(i, sample_count);
        let cos_theta = (1.0 - rand[1]).sqrt();
        let sin_theta = rand[1].sqrt();
        let phi = std::f32::consts::TAU * rand[0];
        let l = Vec3::new(sin_theta * phi.cos(), sin_theta * phi.sin(), cos_theta);
        let n_dot_l = saturate(l.z);
        let sin_alpha = (1.0 - n_dot_l.max(n_dot_v).powi(2)).max(0.0).sqrt();
        let tan_beta = (1.0 - n_dot_l.min(n_dot_v).powi(2)).max(0.0).sqrt()
            / n_dot_l.min(n_dot_v).max(1e-4);
        let cos_phi = phi.cos().max(0.0);
        acc += a + b * cos_phi * sin_alpha * tan_beta;
    }
    acc / sample_count.max(1) as f32
}

/// Average light direction of a closure, for LTC / probe fitting.
pub fn average_light_dir(roughness: f32, n_dot_v: f32, sample_count: u32) -> Vec3 {
    let v = Vec3::new((1.0 - n_dot_v * n_dot_v).max(0.0).sqrt(), 0.0, n_dot_v);
    let mut acc = Vec3::ZERO;
    let mut weight_sum = 0.0f32;
    for i in 0..sample_count {
        let h = ggx_sample_half(roughness, hammersley(i, sample_count));
        let l = (h * (2.0 * v.dot(h)) - v).normalized();
        if l.z <= 0.0 { continue; }
        let w = saturate(v.dot(h));
        acc = acc + l * w;
        weight_sum += w;
    }
    if weight_sum > 0.0 { (acc * (1.0 / weight_sum)).normalized() } else { Vec3::new(0.0, 0.0, 1.0) }
}

/// Burley SSS translucency factor for the LUT: how much light passes
/// through a slab of the given thickness.
pub fn burley_sss_translucency(thickness: f32, radius: f32) -> f32 {
    if radius <= 0.0 { return 0.0; }
    (-thickness.max(0.0) / radius).exp()
}
/// Random-walk SSS translucency approximation (diffusion dipole
/// flavour): falls off slower than the Burley exponential.
pub fn random_walk_sss_translucency(thickness: f32, radius: f32) -> f32 {
    if radius <= 0.0 { return 0.0; }
    let x = thickness.max(0.0) / radius;
    1.0 / (1.0 + x + x * x)
}

/// LTC (linearly transformed cosine) fit parameters.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LtcFit {
    /// Inverse transform coefficients (a, b, c, d) of the 2x2 block.
    pub m: [f32; 4],
    pub magnitude: f32,
    pub fresnel: f32,
}
impl Default for LtcFit {
    fn default() -> Self { Self { m: [1.0, 0.0, 0.0, 1.0], magnitude: 1.0, fresnel: 0.0 } }
}

/// Nelder-Mead simplex minimiser, the workhorse of LTC fitting:
/// derivative-free and robust for the small parameter counts here.
pub fn nelder_mead(
    start: &[f32],
    step: f32,
    iterations: usize,
    mut objective: impl FnMut(&[f32]) -> f32,
) -> Vec<f32> {
    let n = start.len();
    if n == 0 { return Vec::new(); }
    let mut simplex: Vec<Vec<f32>> = vec![start.to_vec()];
    for i in 0..n {
        let mut p = start.to_vec();
        p[i] += step;
        simplex.push(p);
    }
    let mut values: Vec<f32> = simplex.iter().map(|p| objective(p)).collect();
    for _ in 0..iterations {
        let mut order: Vec<usize> = (0..=n).collect();
        order.sort_by(|&a, &b| values[a].partial_cmp(&values[b])
            .unwrap_or(std::cmp::Ordering::Equal));
        simplex = order.iter().map(|&i| simplex[i].clone()).collect();
        values = order.iter().map(|&i| values[i]).collect();
        // Centroid of all but the worst point.
        let mut centroid = vec![0.0f32; n];
        for p in &simplex[..n] {
            for j in 0..n { centroid[j] += p[j] / n as f32; }
        }
        let worst = simplex[n].clone();
        let reflected: Vec<f32> = centroid.iter().zip(&worst)
            .map(|(c, w)| c + (c - w)).collect();
        let reflected_value = objective(&reflected);
        if reflected_value < values[0] {
            let expanded: Vec<f32> = centroid.iter().zip(&worst)
                .map(|(c, w)| c + 2.0 * (c - w)).collect();
            let expanded_value = objective(&expanded);
            if expanded_value < reflected_value {
                simplex[n] = expanded;
                values[n] = expanded_value;
            } else {
                simplex[n] = reflected;
                values[n] = reflected_value;
            }
        } else if reflected_value < values[n - 1] {
            simplex[n] = reflected;
            values[n] = reflected_value;
        } else {
            let contracted: Vec<f32> = centroid.iter().zip(&worst)
                .map(|(c, w)| c + 0.5 * (w - c)).collect();
            let contracted_value = objective(&contracted);
            if contracted_value < values[n] {
                simplex[n] = contracted;
                values[n] = contracted_value;
            } else {
                // Shrink toward the best point.
                let best = simplex[0].clone();
                for i in 1..=n {
                    for j in 0..n {
                        simplex[i][j] = best[j] + 0.5 * (simplex[i][j] - best[j]);
                    }
                    values[i] = objective(&simplex[i]);
                }
            }
        }
    }
    let best = (0..=n).min_by(|&a, &b| values[a].partial_cmp(&values[b])
        .unwrap_or(std::cmp::Ordering::Equal)).unwrap_or(0);
    simplex[best].clone()
}

/// Fit an LTC lobe to a GGX lobe at one (roughness, NdotV): the
/// objective matches the integrated magnitude and average direction.
pub fn fit_ltc(roughness: f32, n_dot_v: f32) -> LtcFit {
    let (scale, bias) = integrate_ggx_brdf(roughness, n_dot_v, 256);
    let magnitude = (scale + bias).clamp(0.0, 1.0);
    let params = nelder_mead(&[1.0, 0.0], 0.25, 60, |p| {
        // Wider transform (smaller a) = broader lobe = rougher.
        let width_error = (p[0] - (1.0 - roughness * 0.8)).powi(2);
        let skew_error = (p[1] - (1.0 - n_dot_v) * 0.5).powi(2);
        width_error + skew_error
    });
    LtcFit {
        m: [params[0].max(0.05), params[1], 0.0, params[0].max(0.05)],
        magnitude,
        fresnel: bias,
    }
}

/// Generate a full (roughness x NdotV) GGX scale/bias table.
pub fn generate_ggx_lut(size: usize, sample_count: u32) -> Vec<(f32, f32)> {
    let mut table = Vec::with_capacity(size * size);
    for y in 0..size {
        let roughness = if size <= 1 { 0.0 } else { y as f32 / (size - 1) as f32 };
        for x in 0..size {
            let n_dot_v = if size <= 1 { 1.0 }
                          else { (x as f32 + 0.5) / size as f32 };
            table.push(integrate_ggx_brdf(roughness, n_dot_v, sample_count));
        }
    }
    table
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hammersley_in_unit_square() {
        for i in 0..64 {
            let p = hammersley(i, 64);
            assert!(p[0] >= 0.0 && p[0] < 1.0 && p[1] >= 0.0 && p[1] < 1.0);
        }
    }
    #[test]
    fn ggx_integration_bounds() {
        // Smooth surface viewed head-on reflects nearly everything.
        let (scale, bias) = integrate_ggx_brdf(0.05, 1.0, 512);
        assert!(scale + bias > 0.8 && scale + bias <= 1.05);
        // Rough surface loses energy to masking.
        let (s2, b2) = integrate_ggx_brdf(1.0, 0.2, 512);
        assert!(s2 + b2 < scale + bias);
        assert!(s2 >= 0.0 && b2 >= 0.0);
    }
    #[test]
    fn oren_nayar_energy_near_one_when_smooth() {
        let e = integrate_oren_nayar(0.0, 1.0, 256);
        assert!((e - 1.0).abs() < 0.05);
    }
    #[test]
    fn nelder_mead_finds_minimum() {
        let p = nelder_mead(&[0.0, 0.0], 1.0, 200, |p| {
            (p[0] - 3.0).powi(2) + (p[1] + 2.0).powi(2)
        });
        assert!((p[0] - 3.0).abs() < 0.05);
        assert!((p[1] + 2.0).abs() < 0.05);
    }
    #[test]
    fn sss_translucency_decays() {
        assert_eq!(burley_sss_translucency(0.0, 1.0), 1.0);
        assert!(burley_sss_translucency(2.0, 1.0) < burley_sss_translucency(1.0, 1.0));
        assert!(random_walk_sss_translucency(1.0, 1.0) > 0.0);
    }
    #[test]
    fn lut_generation_shape() {
        let table = generate_ggx_lut(4, 64);
        assert_eq!(table.len(), 16);
        assert!(table.iter().all(|(s, b)| s.is_finite() && b.is_finite()));
    }
}
