//! Precomputes GGX directional-albedo tables by Monte Carlo sampling
//! the microfacet BSDF and printing a C array. Kernel BSDF sampling,
//! Sobol-Burley sequences and TBB parallelism are stand-in traits /
//! sequential evaluation; term definitions and table layout are exact.

pub const ORIGINAL_PATH: &str = "intern/cycles/app/cycles_precompute.cpp";
pub const ORIGINAL_LINES: u32 = 322;
pub const STATUS: &str = "written-partial: kernel microfacet sampling, Sobol-Burley sequence and TBB parallel_for are stand-ins";

pub const GGX_E_RES_ROUGH: usize = 32;
pub const GGX_E_RES_MU: usize = 32;
pub const GGX_GLASS_E_RES_ROUGH: usize = 32;
pub const GGX_GLASS_E_RES_MU: usize = 32;
pub const GGX_GLASS_E_RES_IOR: usize = 32;
pub const GGX_GEN_SCHLICK_S_RES_ROUGH: usize = 32;
pub const GGX_GEN_SCHLICK_S_RES_MU: usize = 32;
pub const GGX_GEN_SCHLICK_S_RES_IOR: usize = 32;
pub const GGX_GEN_SCHLICK_IOR_S_RES_ROUGH: usize = 32;
pub const GGX_GEN_SCHLICK_IOR_S_RES_MU: usize = 32;
pub const GGX_GEN_SCHLICK_IOR_S_RES_IOR: usize = 32;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float3 { pub x: f32, pub y: f32, pub z: f32 }

/// Microfacet closure setup shared by all three evaluators: unit
/// weight, normal +Z, tangent +X, alpha = roughness^2.
#[derive(Clone, Copy, Debug)]
pub struct MicrofacetBsdf {
    pub weight: Float3,
    pub sample_weight: f32,
    pub normal: Float3,
    pub tangent: Float3,
    pub alpha_x: f32,
    pub alpha_y: f32,
    pub ior: f32,
    pub glass: bool,
    pub fresnel: Option<GeneralizedSchlick>,
}

#[derive(Clone, Copy, Debug)]
pub struct GeneralizedSchlick {
    pub tint: [Float3; 2],
    pub f0: Float3,
    pub f90: Float3,
    pub exponent: f32,
}

pub struct SampleResult {
    pub eval: Float3,
    pub omega_in: Float3,
    pub pdf: f32,
    pub sampled_roughness: [f32; 2],
    pub sampled_eta: f32,
}

/// Kernel `bsdf_microfacet_ggx_sample` stand-in.
pub trait GgxSampler {
    fn sample(&mut self, bsdf: &MicrofacetBsdf, incoming: Float3,
              rand: Float3) -> SampleResult;
}

fn make_bsdf(rough: f32, ior: f32, glass: bool) -> MicrofacetBsdf {
    MicrofacetBsdf {
        weight: Float3 { x: 1.0, y: 1.0, z: 1.0 }, sample_weight: 1.0,
        normal: Float3 { x: 0.0, y: 0.0, z: 1.0 },
        tangent: Float3 { x: 1.0, y: 0.0, z: 0.0 },
        alpha_x: rough * rough, alpha_y: rough * rough,
        ior, glass, fresnel: None,
    }
}

fn incoming(mu: f32) -> Float3 {
    Float3 { x: (1.0 - mu * mu).max(0.0).sqrt(), y: 0.0, z: mu }
}

pub fn precompute_ggx_e(sampler: &mut dyn GgxSampler, rough: f32, mu: f32,
                        rand: Float3) -> f32 {
    let bsdf = make_bsdf(rough, 1.0, false);
    let result = sampler.sample(&bsdf, incoming(mu), rand);
    if result.pdf != 0.0 {
        (result.eval.x + result.eval.y + result.eval.z) / 3.0 / result.pdf
    } else { 0.0 }
}

pub fn precompute_ggx_glass_e(sampler: &mut dyn GgxSampler, rough: f32,
                              mu: f32, eta: f32, rand: Float3) -> f32 {
    let bsdf = make_bsdf(rough, eta, true);
    let result = sampler.sample(&bsdf, incoming(mu), rand);
    if result.pdf != 0.0 {
        (result.eval.x + result.eval.y + result.eval.z) / 3.0 / result.pdf
    } else { 0.0 }
}

pub fn precompute_ggx_gen_schlick_s(sampler: &mut dyn GgxSampler, rough: f32,
    mu: f32, eta: f32, exponent: f32, rand: Float3) -> f32 {
    let mut bsdf = make_bsdf(rough, eta, false);
    // F0/F90 chosen so eval.x/eval.y is the interpolation factor:
    // the Fresnel factor is bounded by F0..F90.
    bsdf.fresnel = Some(GeneralizedSchlick {
        tint: [Float3 { x: 1.0, y: 1.0, z: 1.0 }; 2],
        f0: Float3 { x: 0.0, y: 1.0, z: 0.0 },
        f90: Float3 { x: 1.0, y: 1.0, z: 0.0 },
        exponent,
    });
    let result = sampler.sample(&bsdf, incoming(mu), rand);
    if result.pdf != 0.0 {
        (result.eval.x / result.eval.y).clamp(0.0, 1.0)
    } else { 0.0 }
}

pub fn ior_from_f0(f0: f32) -> f32 {
    let root = f0.sqrt();
    (1.0 + root) / (1.0 - root)
}

/// Covers IOR [1..inf], most precision in the common 1-2 range.
pub fn ior_parametrization(z: f32) -> f32 {
    let z2 = z * z;
    ior_from_f0(z2 * z2)
}

/// More resolution at grazing angles, where Fresnel matters most.
pub fn mu_parametrization(y: f32) -> f32 { y * y }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TermKind {
    GgxE, GgxEAvg, GgxGlassE, GgxGlassEAvg, GgxGlassInvE,
    GgxGlassInvEAvg, GgxGenSchlickIorS, GgxGenSchlickS,
}

#[derive(Clone, Copy, Debug)]
pub struct PrecomputeTerm {
    pub name: &'static str,
    pub kind: TermKind,
    pub samples: u32,
    pub nx: usize,
    pub ny: usize,
    pub nz: usize,
}

pub const TERMS: &[PrecomputeTerm] = &[
    PrecomputeTerm { name: "ggx_E", kind: TermKind::GgxE,
        samples: 1 << 23, nx: GGX_E_RES_ROUGH, ny: GGX_E_RES_MU, nz: 1 },
    PrecomputeTerm { name: "ggx_Eavg", kind: TermKind::GgxEAvg,
        samples: 1 << 26, nx: GGX_E_RES_ROUGH, ny: 1, nz: 1 },
    PrecomputeTerm { name: "ggx_glass_E", kind: TermKind::GgxGlassE,
        samples: 1 << 23, nx: GGX_GLASS_E_RES_ROUGH,
        ny: GGX_GLASS_E_RES_MU, nz: GGX_GLASS_E_RES_IOR },
    PrecomputeTerm { name: "ggx_glass_Eavg", kind: TermKind::GgxGlassEAvg,
        samples: 1 << 26, nx: GGX_GLASS_E_RES_ROUGH, ny: 1,
        nz: GGX_GLASS_E_RES_IOR },
    PrecomputeTerm { name: "ggx_glass_inv_E", kind: TermKind::GgxGlassInvE,
        samples: 1 << 23, nx: GGX_GLASS_E_RES_ROUGH,
        ny: GGX_GLASS_E_RES_MU, nz: GGX_GLASS_E_RES_IOR },
    PrecomputeTerm { name: "ggx_glass_inv_Eavg", kind: TermKind::GgxGlassInvEAvg,
        samples: 1 << 26, nx: GGX_GLASS_E_RES_ROUGH, ny: 1,
        nz: GGX_GLASS_E_RES_IOR },
    PrecomputeTerm { name: "ggx_gen_schlick_ior_s",
        kind: TermKind::GgxGenSchlickIorS, samples: 1 << 20,
        nx: GGX_GEN_SCHLICK_IOR_S_RES_ROUGH,
        ny: GGX_GEN_SCHLICK_IOR_S_RES_MU,
        nz: GGX_GEN_SCHLICK_IOR_S_RES_IOR },
    PrecomputeTerm { name: "ggx_gen_schlick_s",
        kind: TermKind::GgxGenSchlickS, samples: 1 << 20,
        nx: GGX_GEN_SCHLICK_S_RES_ROUGH, ny: GGX_GEN_SCHLICK_S_RES_MU,
        nz: GGX_GEN_SCHLICK_S_RES_IOR },
];

pub fn find_term(name: &str) -> Option<&'static PrecomputeTerm> {
    TERMS.iter().find(|t| t.name == name)
}

/// Per-term evaluation mapping (rough, y, z, rand) to a sample value.
/// Averaged terms integrate over mu with the 2*mu weight; the caller
/// supplies mu itself (random) when ny == 1.
pub fn evaluate(term: &PrecomputeTerm, sampler: &mut dyn GgxSampler,
                rough: f32, y: f32, z: f32, rand: Float3) -> f32 {
    match term.kind {
        TermKind::GgxE => precompute_ggx_e(sampler, rough, mu_parametrization(y), rand),
        TermKind::GgxEAvg => 2.0 * y * precompute_ggx_e(sampler, rough, y, rand),
        TermKind::GgxGlassE => precompute_ggx_glass_e(
            sampler, rough, mu_parametrization(y), ior_parametrization(z), rand),
        TermKind::GgxGlassEAvg => 2.0 * y * precompute_ggx_glass_e(
            sampler, rough, y, ior_parametrization(z), rand),
        TermKind::GgxGlassInvE => precompute_ggx_glass_e(
            sampler, rough, mu_parametrization(y), 1.0 / ior_parametrization(z), rand),
        TermKind::GgxGlassInvEAvg => 2.0 * y * precompute_ggx_glass_e(
            sampler, rough, y, 1.0 / ior_parametrization(z), rand),
        TermKind::GgxGenSchlickIorS => precompute_ggx_gen_schlick_s(
            sampler, rough, mu_parametrization(y), ior_parametrization(z), -1.0, rand),
        TermKind::GgxGenSchlickS => {
            // Remap 0..1 to 0..inf, with 0.5 mapping to 5 (the default).
            let exponent = 5.0 * ((1.0 - z) / z);
            precompute_ggx_gen_schlick_s(
                sampler, rough, mu_parametrization(y), 1.0, exponent, rand)
        }
    }
}

/// Sobol-Burley 4D sample stand-in: (x, y, z, w) for a sample index
/// and per-cell seed. `hash_uint2` seeds each table cell.
pub trait SobolBurley {
    fn sample_4d(&mut self, sample: u32, seed: u32) -> [f32; 4];
}

pub fn hash_uint2(x: u32, y: u32) -> u32 {
    // Stand-in for util/hash.h hash_uint2; only seed distinctness matters here.
    let mut h = x.wrapping_mul(0x9E3779B1) ^ y.wrapping_mul(0x85EBCA6B);
    h ^= h >> 13; h = h.wrapping_mul(0xC2B2AE35); h ^ (h >> 16)
}

/// Compute one z-slice of a term table (nx * ny values, row-major).
/// `samples_override` lets tests use fewer than the production count.
pub fn compute_slice(term: &PrecomputeTerm, z_index: usize,
                     sampler: &mut dyn GgxSampler,
                     sobol: &mut dyn SobolBurley,
                     samples_override: Option<u32>) -> Vec<f32> {
    let (nx, ny, nz) = (term.nx, term.ny, term.nz);
    let samples = samples_override.unwrap_or(term.samples);
    let mut data = vec![0.0f32; nx * ny];
    for i in 0..nx * ny {
        let (y, x) = (i / nx, i % nx);
        let seed = hash_uint2(x as u32, y as u32);
        let mut sum = 0.0f64;
        for sample in 0..samples {
            let rand = sobol.sample_4d(sample, seed);
            let rough = if nx == 1 { 0.0 }
                else { (x as f32 / (nx - 1) as f32).clamp(1e-4, 1.0) };
            // Min 1e-2: mu parametrization squares it to 1e-4.
            let mu = if ny == 1 { rand[3] }
                else { (y as f32 / (ny - 1) as f32).clamp(1e-2, 1.0) };
            let ior = if nz == 1 { 0.0 }
                else { (z_index as f32 / (nz - 1) as f32).clamp(1e-4, 0.99) };
            let mut value = evaluate(term, sampler, rough, mu, ior,
                Float3 { x: rand[0], y: rand[1], z: rand[2] });
            if value.is_nan() { value = 0.0; }
            sum += f64::from(value);
        }
        data[y * nx + x] = (sum / f64::from(samples)) as f32;
        data[y * nx + x] = data[y * nx + x].clamp(0.0, 1.0);
    }
    data
}

/// Format the full table as the original prints it: a C array literal
/// named `table_<name>`, one row per y, blank line between z-slices.
pub fn format_table(term: &PrecomputeTerm, slices: &[Vec<f32>]) -> String {
    let mut out = format!("static const float table_{}[{}] = {{\n",
        term.name, term.nz * term.ny * term.nx);
    for (z, data) in slices.iter().enumerate() {
        for y in 0..term.ny {
            out.push_str("  ");
            for x in 0..term.nx {
                out.push_str(&format!("{:.6}f", data[y * term.nx + x]));
                if x + 1 < term.nx { out.push_str(", "); }
                else if y + 1 < term.ny || z + 1 < term.nz { out.push(','); }
            }
            out.push('\n');
        }
        if term.ny > 1 && z + 1 < term.nz { out.push('\n'); }
    }
    out.push_str("};\n");
    out
}

/// Entry point: unknown term name fails (exit code 1 in `main`).
pub fn cycles_precompute(name: &str, sampler: &mut dyn GgxSampler,
                         sobol: &mut dyn SobolBurley,
                         samples_override: Option<u32>) -> Option<String> {
    let term = find_term(name)?;
    let slices: Vec<Vec<f32>> = (0..term.nz)
        .map(|z| compute_slice(term, z, sampler, sobol, samples_override))
        .collect();
    Some(format_table(term, &slices))
}

pub fn main_exit_code(args: &[String]) -> i32 {
    if args.len() < 2 { 1 } else if find_term(&args[1]).is_some() { 0 } else { 1 }
}

#[cfg(test)]
mod tests {
    use super::*;
    struct ConstSampler;
    impl GgxSampler for ConstSampler {
        fn sample(&mut self, _b: &MicrofacetBsdf, _i: Float3, _r: Float3)
            -> SampleResult {
            SampleResult { eval: Float3 { x: 0.5, y: 1.0, z: 0.5 },
                omega_in: Float3::default(), pdf: 1.0,
                sampled_roughness: [0.0; 2], sampled_eta: 1.0 }
        }
    }
    struct ConstSobol;
    impl SobolBurley for ConstSobol {
        fn sample_4d(&mut self, _s: u32, _seed: u32) -> [f32; 4] {
            [0.5, 0.5, 0.5, 0.5]
        }
    }
    #[test]
    fn parametrizations() {
        assert!((ior_parametrization(0.0) - 1.0).abs() < 1e-6);
        assert!(ior_parametrization(0.5) > 1.0 && ior_parametrization(0.5) < 2.0);
        assert_eq!(mu_parametrization(0.5), 0.25);
    }
    #[test]
    fn term_table_and_format() {
        assert_eq!(TERMS.len(), 8);
        let out = cycles_precompute("ggx_Eavg", &mut ConstSampler,
            &mut ConstSobol, Some(4)).unwrap();
        assert!(out.starts_with("static const float table_ggx_Eavg[32] = {"));
        assert!(cycles_precompute("nope", &mut ConstSampler,
            &mut ConstSobol, Some(1)).is_none());
        assert_eq!(main_exit_code(&["prog".into()]), 1);
    }
}
