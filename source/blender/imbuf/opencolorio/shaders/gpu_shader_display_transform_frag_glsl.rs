// Rust equivalent of upstream `source/blender/imbuf/opencolorio/shaders/gpu_shader_display_transform_frag.glsl` (write-only conversion).
// Self-contained stand-ins replace Blender/FFmpeg/OpenColorIO/GPU types.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/opencolorio/shaders/gpu_shader_display_transform_frag.glsl";
pub const ORIGINAL_LINES: u32 = 230;
pub const STATUS: &str = "written-partial: OCIO to-scene-linear/to-display supplied as closures; texture sampling is caller data";

#[derive(Clone, Debug, Default)]
pub struct CurveMappingParams {
    pub mintable: [f32; 4], pub range: [f32; 4],
    pub ext_in_x: [f32; 4], pub ext_in_y: [f32; 4],
    pub ext_out_x: [f32; 4], pub ext_out_y: [f32; 4],
    pub first_x: [f32; 4], pub first_y: [f32; 4],
    pub last_x: [f32; 4], pub last_y: [f32; 4],
    pub black: [f32; 4], pub bwmul: [f32; 4],
    pub lut_size: i32, pub use_extend_extrapolate: bool,
    /// Interleaved RGBA LUT texels.
    pub lut: Vec<[f32; 4]>,
}
impl CurveMappingParams {
    fn read(&self, table: usize, index: usize) -> f32 {
        self.lut.get(index).map(|px| px[table]).unwrap_or(0.0) }
    fn calc_extend(&self, table: usize, x: f32, first: [f32; 2], last: [f32; 2]) -> f32 {
        if x <= first[0] {
            if !self.use_extend_extrapolate { return first[1]; }
            let fac = if self.ext_in_x[table] != 0.0 {
                (x - first[0]) / self.ext_in_x[table] } else { 10000.0 };
            first[1] + self.ext_in_y[table] * fac
        } else if x >= last[0] {
            if !self.use_extend_extrapolate { return last[1]; }
            let fac = if self.ext_out_x[table] != 0.0 {
                (x - last[0]) / self.ext_out_x[table] } else { -10000.0 };
            last[1] + self.ext_out_y[table] * fac
        } else { 0.0 }
    }
    pub fn evaluate(&self, table: usize, value: f32) -> f32 {
        let range = self.range[table];
        let cm_table = self.lut_size - 1;
        let fi = value * range;
        if fi < 0.0 || fi > cm_table as f32 {
            return self.calc_extend(table, value,
                [self.first_x[table], self.first_y[table]],
                [self.last_x[table], self.last_y[table]]);
        }
        let i = fi as i32;
        if i < 0 { return self.read(table, 0); }
        if i >= cm_table { return self.read(table, cm_table as usize); }
        let frac = fi - i as f32;
        let cm1 = self.read(table, i as usize);
        let cm2 = self.read(table, i as usize + 1);
        cm1 + (cm2 - cm1) * frac
    }
    pub fn evaluate_premul_rgb(&self, mut col: [f32; 4]) -> [f32; 4] {
        for i in 0..3 { col[i] = (col[i] - self.black[i]) * self.bwmul[i]; }
        [self.evaluate(0, col[0]), self.evaluate(1, col[1]),
         self.evaluate(2, col[2]), col[3]]
    }
}
/// iqint3 hash to [0, 1).
pub fn hash_iqint3_f(x: [u32; 2]) -> f32 {
    let q = [
        1103515245u32.wrapping_mul((x[0] >> 1) ^ x[1]),
        1103515245u32.wrapping_mul((x[1] >> 1) ^ x[0]),
    ];
    let n = 1103515245u32.wrapping_mul(q[0] ^ (q[1] >> 3));
    n as f32 * (1.0 / 4294967295.0)
}
pub fn dither_random_value(co: [u32; 2]) -> f32 {
    let mut v = hash_iqint3_f(co) * 2.0 - 1.0;
    v = v.signum() * (1.0 - (1.0 - v.abs()).sqrt());
    v
}
pub fn pixel_coord(uv: [f32; 2], size: [u32; 2]) -> [u32; 2] {
    [(uv[0] * size[0] as f32) as u32, (uv[1] * size[1] as f32) as u32] }
pub fn apply_dither(mut col: [f32; 4], co: [u32; 2], dither: f32) -> [f32; 4] {
    let amount = dither_random_value(co) * 0.0033 * dither;
    for c in &mut col[..3] { *c += amount; }
    col
}
#[derive(Clone, Debug, PartialEq)]
pub struct DisplayParams {
    pub dither: f32, pub exponent: f32, pub opacity: f32,
    pub use_predivide: bool, pub do_overlay_merge: bool,
    pub use_hdr_display: bool, pub scene_linear_matrix: [[f32; 4]; 4],
    pub scene_linear_only: bool, pub output_premultiplied: bool,
}
impl Default for DisplayParams {
    fn default() -> Self { Self {
        dither: 0.0, exponent: 1.0, opacity: 1.0, use_predivide: false,
        do_overlay_merge: false, use_hdr_display: false,
        scene_linear_matrix: [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],
                              [0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]],
        scene_linear_only: false, output_premultiplied: false } }
}
fn signed_pow(v: f32, e: f32) -> f32 { v.signum() * v.abs().powf(e) }
/// Main fragment processing (OCIO_ProcessColor equivalent).
#[allow(clippy::too_many_arguments)]
pub fn process_color(
    mut col: [f32; 4], col_overlay: [f32; 4],
    params: &DisplayParams,
    curve_mapping: Option<&CurveMappingParams>,
    to_scene_linear: impl Fn([f32; 4]) -> [f32; 4],
    to_display: impl Fn([f32; 4]) -> [f32; 4],
    texel: [u32; 2],
) -> [f32; 4] {
    if let Some(cm) = curve_mapping {
        col = cm.evaluate_premul_rgb(col);
    }
    if params.use_predivide && col[3] > 0.0 && col[3] < 1.0 {
        let inv = 1.0 / col[3];
        for c in &mut col[..3] { *c *= inv; }
    }
    col = to_scene_linear(col);
    if !params.scene_linear_only {
        let m = &params.scene_linear_matrix;
        let mut out = [0.0f32; 4];
        for i in 0..4 {
            out[i] = m[i][0]*col[0] + m[i][1]*col[1] + m[i][2]*col[2] + m[i][3]*col[3];
        }
        col = to_display(out);
        if params.do_overlay_merge {
            for c in &mut col[..3] {
                *c = signed_pow(*c, params.exponent * 2.2); }
            if params.use_hdr_display {
                for i in 0..4 {
                    col[i] += (col[i].clamp(0.0, 1.0) - col[i]) * col_overlay[3];
                }
            }
            for i in 0..4 {
                col[i] = col[i] * (1.0 - col_overlay[3]) + col_overlay[i];
            }
            for c in &mut col[..3] { *c = signed_pow(*c, 1.0 / 2.2); }
        } else {
            for c in &mut col[..3] { *c = signed_pow(*c, params.exponent); }
        }
        if params.dither > 0.0 {
            col = apply_dither(col, texel, params.dither);
        }
    }
    col[3] *= params.opacity;
    if params.output_premultiplied
        && col[3] < 1.0
        && !(params.use_predivide && col[3] <= 0.0)
    {
        let alpha = col[3];
        for c in &mut col[..3] { *c *= alpha; }
    }
    col
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn identity_pipeline() {
        let params = DisplayParams::default();
        let out = process_color([0.2, 0.4, 0.6, 1.0], [0.0; 4], &params,
            None, |p| p, |p| p, [0, 0]);
        assert_eq!(out, [0.2, 0.4, 0.6, 1.0]);
    }
    #[test] fn predivide_and_opacity() {
        let mut params = DisplayParams::default();
        params.use_predivide = true;
        params.opacity = 0.5;
        let out = process_color([0.25, 0.25, 0.25, 0.5], [0.0; 4], &params,
            None, |p| p, |p| p, [3, 4]);
        assert_eq!(out, [0.5, 0.5, 0.5, 0.25]);
    }
    #[test] fn dither_range() {
        for x in 0..16 { for y in 0..16 {
            let v = dither_random_value([x, y]);
            assert!((-1.0..1.0).contains(&v));
        } }
    }
    #[test] fn curve_mapping_lut() {
        let mut cm = CurveMappingParams::default();
        cm.lut_size = 2;
        cm.range = [1.0; 4];
        cm.bwmul = [1.0; 4];
        cm.lut = vec![[0.0, 0.0, 0.0, 1.0], [1.0, 1.0, 1.0, 1.0]];
        cm.last_x = [1.0; 4];
        cm.last_y = [1.0; 4];
        let out = cm.evaluate_premul_rgb([0.5, 0.5, 0.5, 1.0]);
        assert_eq!(out, [0.5, 0.5, 0.5, 1.0]);
    }
}
