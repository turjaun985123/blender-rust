//! Conversion of `source/blender/render/RE_texture.h`: legacy texture
//! evaluation entry points and TexResult. Procedural/image texture
//! sampling is a stand-in callback; the value-blend math (all MTEX modes)
//! and result handling are real.

pub const ORIGINAL_PATH: &str = "source/blender/render/RE_texture.h";
pub const ORIGINAL_LINES: u32 = 107;
pub const STATUS: &str =
    "written-partial: procedural/image texture node evaluation is a stand-in";

pub mod blend {
    pub const MTEX_BLEND: i32 = 0;
    pub const MTEX_MUL: i32 = 1;
    pub const MTEX_SCREEN: i32 = 2;
    pub const MTEX_OVERLAY: i32 = 3;
    pub const MTEX_SUB: i32 = 4;
    pub const MTEX_ADD: i32 = 5;
    pub const MTEX_DIV: i32 = 6;
    pub const MTEX_DIFF: i32 = 7;
    pub const MTEX_DARK: i32 = 8;
    pub const MTEX_LIGHT: i32 = 9;
    pub const MTEX_HUE: i32 = 10;
    pub const MTEX_SAT: i32 = 11;
    pub const MTEX_VAL: i32 = 12;
    pub const MTEX_COLOR: i32 = 13;
    pub const MTEX_SOFT_LIGHT: i32 = 14;
    pub const MTEX_LIN_LIGHT: i32 = 15;
}

/// Blend one texture value over the previous value. `fact` is texture
/// strength, `facg` the button strength (negative flips the mix).
pub fn texture_value_blend(tex: f32, out: f32, fact_in: f32, facg_in: f32,
                           blendtype: i32) -> f32 {
    let flip = facg_in < 0.0;
    let facg = facg_in.abs();
    let mut fact = fact_in * facg;
    let mut facm = 1.0 - fact;
    if flip { std::mem::swap(&mut fact, &mut facm); }
    match blendtype {
        blend::MTEX_MUL => { facm = 1.0 - facg; (facm + fact * tex) * out }
        blend::MTEX_SCREEN => {
            facm = 1.0 - facg;
            1.0 - (facm + fact * (1.0 - tex)) * (1.0 - out)
        }
        blend::MTEX_OVERLAY => {
            facm = 1.0 - facg;
            if out < 0.5 { out * (facm + 2.0 * fact * tex) }
            else { 1.0 - (facm + 2.0 * fact * (1.0 - tex)) * (1.0 - out) }
        }
        blend::MTEX_SUB => -fact * tex + out,
        blend::MTEX_ADD => fact * tex + out,
        blend::MTEX_DIV => if tex != 0.0 { facm * out + fact * out / tex } else { 0.0 },
        blend::MTEX_DIFF => facm * out + fact * (tex - out).abs(),
        blend::MTEX_DARK => out.min(tex) * fact + out * facm,
        blend::MTEX_LIGHT => out.max(tex) * fact + out * facm,
        blend::MTEX_SOFT_LIGHT => {
            facm = 1.0 - facg;
            let soft = if tex < 0.5 {
                out - (1.0 - 2.0 * tex) * out * (1.0 - out)
            } else {
                out + (2.0 * tex - 1.0) * (out.sqrt() - out)
            };
            facm * out + fact * soft
        }
        blend::MTEX_LIN_LIGHT => {
            facm = 1.0 - facg;
            facm * out + fact * (out + 2.0 * tex - 1.0)
        }
        // Hue/sat/val/color need RGB; value path falls back to blend.
        _ => fact * tex + facm * out,
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TexResult {
    pub tin: f32,
    pub trgba: [f32; 4],
    /// Boolean stored as int: true = use alpha, false = alpha is 1.
    pub talpha: i32,
}
impl Default for TexResult {
    fn default() -> Self { TexResult { tin: 0.0, trgba: [0.0; 4], talpha: 0 } }
}
impl TexResult {
    pub fn set_color(&mut self, rgba: [f32; 4], use_alpha: bool) {
        self.trgba = rgba;
        self.tin = (rgba[0] + rgba[1] + rgba[2]) / 3.0;
        self.talpha = use_alpha as i32;
    }
    pub fn alpha(&self) -> f32 {
        if self.talpha != 0 { self.trgba[3] } else { 1.0 }
    }
}

#[derive(Clone, Debug, Default)]
pub struct TexStandIn {
    pub has_nodes: bool,
    pub use_colorband: bool,
    /// Constant colour the stand-in sampler returns.
    pub sample_rgba: [f32; 4],
    pub sample_has_color: bool,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct MTexStandIn {
    pub blendtype: i32,
    pub colfac: f32,
    pub texflag: i32,
}

/// multitex_ext: nodes allowed. Returns 1 when colour was written.
/// Callers must check the return before trusting trgba.
pub fn multitex_ext(tex: &TexStandIn, _texvec: [f32; 3], result: &mut TexResult,
                    _thread: i16, _scene_color_manage: bool,
                    skip_load_image: bool) -> i32 {
    if skip_load_image && !tex.has_nodes { return 0; }
    if !tex.sample_has_color { return 0; }
    result.set_color(tex.sample_rgba, true);
    1
}
/// multitex_ext_safe: nodes disabled (cannot run during rendering).
pub fn multitex_ext_safe(tex: &TexStandIn, texvec: [f32; 3],
                         result: &mut TexResult, scene_color_manage: bool,
                         skip_load_image: bool) -> i32 {
    if tex.has_nodes {
        // Node tree execution is unavailable; sample the base texture.
        let mut base = tex.clone();
        base.has_nodes = false;
        return multitex_ext(&base, texvec, result, 0, scene_color_manage, skip_load_image);
    }
    multitex_ext(tex, texvec, result, 0, scene_color_manage, skip_load_image)
}
/// multitex_nodes: internal node usage, selects an output socket.
pub fn multitex_nodes(tex: &TexStandIn, texvec: [f32; 3], result: &mut TexResult,
                      thread: i16, which_output: i16, _mtex: Option<&MTexStandIn>) -> i32 {
    let _ = which_output;
    multitex_ext(tex, texvec, result, thread, false, false)
}

/// RE_texture_evaluate: true when the texture has colour.
pub fn texture_evaluate(mtex: &MTexStandIn, tex: &TexStandIn, vec: [f32; 3],
                        _thread: i32, skip_load_image: bool,
                        _texnode_preview: bool) -> Option<(f32, [f32; 4])> {
    let mut result = TexResult::default();
    if multitex_ext(tex, vec, &mut result, 0, false, skip_load_image) == 0 {
        return None;
    }
    let mut rgba = result.trgba;
    for c in 0..3 {
        rgba[c] = texture_value_blend(rgba[c], 0.0, 1.0, mtex.colfac, mtex.blendtype);
    }
    Some((result.tin, rgba))
}

/// Global texture RNG lifecycle (RE_texture_rng_init/exit): a simple
/// deterministic generator seeded on init, cleared on exit.
#[derive(Default)]
pub struct TextureRng { state: Option<u64> }
impl TextureRng {
    pub fn init(&mut self) { self.state = Some(0x9E37_79B9_7F4A_7C15); }
    pub fn exit(&mut self) { self.state = None; }
    pub fn next_f32(&mut self) -> Option<f32> {
        let s = self.state.as_mut()?;
        *s ^= *s << 13; *s ^= *s >> 7; *s ^= *s << 17;
        Some((*s >> 40) as f32 / (1u64 << 24) as f32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn blend_modes() {
        assert_eq!(texture_value_blend(1.0, 0.0, 1.0, 1.0, blend::MTEX_BLEND), 1.0);
        assert_eq!(texture_value_blend(0.5, 0.5, 1.0, 1.0, blend::MTEX_MUL), 0.25);
        assert_eq!(texture_value_blend(0.25, 1.0, 1.0, 1.0, blend::MTEX_SUB), 0.75);
        assert_eq!(texture_value_blend(0.0, 1.0, 1.0, 1.0, blend::MTEX_DIV), 0.0);
        assert_eq!(texture_value_blend(0.2, 0.8, 1.0, 1.0, blend::MTEX_DARK), 0.2);
        // Negative facg flips fact/facm.
        assert_eq!(texture_value_blend(1.0, 0.0, 0.25, -1.0, blend::MTEX_BLEND), 0.75);
    }
    #[test]
    fn evaluate_reports_no_color() {
        let tex = TexStandIn::default();
        assert!(texture_evaluate(&MTexStandIn::default(), &tex, [0.0; 3], 0, false, false).is_none());
        let tex = TexStandIn { sample_rgba: [1.0, 0.0, 0.0, 1.0],
                               sample_has_color: true, ..Default::default() };
        let (tin, rgba) = texture_evaluate(
            &MTexStandIn { colfac: 1.0, ..Default::default() },
            &tex, [0.0; 3], 0, false, false).unwrap();
        assert!((tin - 1.0 / 3.0).abs() < 1e-6 && rgba[0] == 1.0);
    }
    #[test]
    fn rng_lifecycle() {
        let mut rng = TextureRng::default();
        assert!(rng.next_f32().is_none());
        rng.init();
        let v = rng.next_f32().unwrap();
        assert!((0.0..1.0).contains(&v));
        rng.exit();
        assert!(rng.next_f32().is_none());
    }
}
