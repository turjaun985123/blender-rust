//! Sculpt color paint / smear / blur brushes over the active color attribute.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/sculpt_paint_color.cc";
pub const ORIGINAL_LINES: u32 = 1023;
pub const STATUS: &str = "written-partial: PBVH node iteration, brush factor/texture/automask evaluation, OCIO color management, gradient/jitter";

pub type Float4 = [f32; 4];
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AttrDomain { #[default] Point, Corner }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ColorType { #[default] Float, Byte }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlendMode { Mix, Add, Subtract, Multiply, Screen, Overlay, Difference,
    Darken, Lighten, Hue, Saturation, Value, Color }
fn srgb_to_linear(c: f32) -> f32 {
    if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
}
fn linear_to_srgb(c: f32) -> f32 {
    if c <= 0.0031308 { c * 12.92 } else { 1.055 * c.max(0.0).powf(1.0 / 2.4) - 0.055 }
}
pub fn byte_to_float(src: [u8; 4]) -> Float4 {
    [srgb_to_linear(src[0] as f32 / 255.0), srgb_to_linear(src[1] as f32 / 255.0),
     srgb_to_linear(src[2] as f32 / 255.0), src[3] as f32 / 255.0]
}
pub fn float_to_byte(src: Float4) -> [u8; 4] {
    let conv = |c: f32| (linear_to_srgb(c).clamp(0.0, 1.0) * 255.0).round() as u8;
    [conv(src[0]), conv(src[1]), conv(src[2]),
     (src[3].clamp(0.0, 1.0) * 255.0).round() as u8]
}
#[derive(Clone, Debug, PartialEq)]
pub enum ColorAttribute { Float(Vec<Float4>), Byte(Vec<[u8; 4]>) }
impl ColorAttribute {
    pub fn color_type(&self) -> ColorType {
        match self { Self::Float(_) => ColorType::Float, Self::Byte(_) => ColorType::Byte }
    }
    pub fn len(&self) -> usize {
        match self { Self::Float(v) => v.len(), Self::Byte(v) => v.len() }
    }
    pub fn is_empty(&self) -> bool { self.len() == 0 }
    pub fn get(&self, i: usize) -> Float4 {
        match self { Self::Float(v) => v.get(i).copied().unwrap_or([0.0; 4]),
                     Self::Byte(v) => v.get(i).copied().map(byte_to_float).unwrap_or([0.0; 4]) }
    }
    pub fn set(&mut self, i: usize, c: Float4) {
        match self { Self::Float(v) => { if let Some(d) = v.get_mut(i) { *d = c; } }
                     Self::Byte(v) => { if let Some(d) = v.get_mut(i) { *d = float_to_byte(c); } } }
    }
}
pub fn is_color_attribute(domain: AttrDomain, ty: Option<ColorType>) -> bool {
    matches!(domain, AttrDomain::Point | AttrDomain::Corner) && ty.is_some()
}
/// Faces as corner ranges; `vert_to_face_map[vert]` lists incident faces.
pub fn color_vert_get(faces: &[(usize, usize)], corner_verts: &[usize],
    vert_to_face_map: &[Vec<usize>], colors: &ColorAttribute,
    domain: AttrDomain, vert: usize) -> Float4 {
    if domain == AttrDomain::Corner {
        let Some(incident) = vert_to_face_map.get(vert) else { return [0.0; 4] };
        if incident.is_empty() { return [0.0; 4]; }
        let mut sum = [0.0f32; 4];
        for &face in incident {
            if let Some(&(start, len)) = faces.get(face) {
                for corner in start..start + len {
                    if corner_verts.get(corner) == Some(&vert) {
                        let c = colors.get(corner);
                        for ch in 0..4 { sum[ch] += c[ch]; }
                    }
                }
            }
        }
        let n = incident.len() as f32;
        [sum[0]/n, sum[1]/n, sum[2]/n, sum[3]/n]
    } else { colors.get(vert) }
}
pub fn color_corner_get(colors: &ColorAttribute, corner: usize) -> Float4 { colors.get(corner) }
pub fn color_vert_set(faces: &[(usize, usize)], corner_verts: &[usize],
    vert_to_face_map: &[Vec<usize>], domain: AttrDomain, vert: usize,
    color: Float4, colors: &mut ColorAttribute) {
    if domain == AttrDomain::Corner {
        if let Some(incident) = vert_to_face_map.get(vert) {
            for &face in incident {
                if let Some(&(start, len)) = faces.get(face) {
                    for corner in start..start + len {
                        if corner_verts.get(corner) == Some(&vert) { colors.set(corner, color); }
                    }
                }
            }
        }
    } else { colors.set(vert, color); }
}
pub fn swap_gathered_colors(indices: &[usize], colors: &mut ColorAttribute, gathered: &mut [Float4]) {
    for (i, &idx) in indices.iter().enumerate() {
        if let Some(g) = gathered.get_mut(i) {
            let old = colors.get(idx); colors.set(idx, *g); *g = old;
        }
    }
}
pub fn gather_colors(colors: &ColorAttribute, indices: &[usize], out: &mut [Float4]) {
    for (i, &idx) in indices.iter().enumerate() {
        if let Some(o) = out.get_mut(i) { *o = colors.get(idx); }
    }
}
pub fn gather_colors_vert(faces: &[(usize, usize)], corner_verts: &[usize],
    vert_to_face_map: &[Vec<usize>], colors: &ColorAttribute, domain: AttrDomain,
    verts: &[usize], out: &mut [Float4]) {
    for (i, &v) in verts.iter().enumerate() {
        if let Some(o) = out.get_mut(i) {
            *o = color_vert_get(faces, corner_verts, vert_to_face_map, colors, domain, v);
        }
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ColorPaintLocalData { pub opacity_factors: Vec<f32>, pub flow_factors: Vec<f32>,
    pub positions: Vec<[f32; 3]>, pub distances: Vec<f32>, pub colors: Vec<Float4>,
    pub new_colors: Vec<Float4>, pub mix_colors: Vec<Float4>,
    pub neighbor_offsets: Vec<i32>, pub neighbor_data: Vec<i32> }
fn interpolate(a: Float4, b: Float4, t: f32) -> Float4 {
    [a[0]+(b[0]-a[0])*t, a[1]+(b[1]-a[1])*t, a[2]+(b[2]-a[2])*t, a[3]+(b[3]-a[3])*t]
}
fn clamp4(c: Float4, lo: f32, hi: f32) -> Float4 {
    [c[0].clamp(lo,hi), c[1].clamp(lo,hi), c[2].clamp(lo,hi), c[3].clamp(lo,hi)]
}
/// Neighbor-averaged colors (smooth/blur kernel), averaged over `neighbors`.
pub fn neighbor_color_average(colors: &[Float4], neighbors: &[Vec<usize>]) -> Vec<Float4> {
    colors.iter().enumerate().map(|(i, c)| {
        let Some(ns) = neighbors.get(i) else { return *c };
        if ns.is_empty() { return *c; }
        let mut sum = [0.0f32; 4];
        for &n in ns { if let Some(nc) = colors.get(n) {
            for ch in 0..4 { sum[ch] += nc[ch]; } } }
        let k = ns.len() as f32;
        [sum[0]/k, sum[1]/k, sum[2]/k, sum[3]/k]
    }).collect()
}
pub fn do_color_smooth_task(verts: &[usize], factors: &[f32], strength: f32,
    neighbors: &[Vec<usize>], faces: &[(usize, usize)], corner_verts: &[usize],
    vert_to_face_map: &[Vec<usize>], domain: AttrDomain, colors: &mut ColorAttribute,
    tls: &mut ColorPaintLocalData) {
    tls.colors = verts.iter().map(|&v| color_vert_get(faces, corner_verts,
        vert_to_face_map, colors, domain, v)).collect();
    tls.new_colors = neighbor_color_average(&tls.colors, neighbors);
    for i in 0..verts.len() {
        let f = factors.get(i).copied().unwrap_or(0.0) * strength;
        tls.new_colors[i] = interpolate(tls.colors[i], tls.new_colors[i], f);
    }
    for (i, &v) in verts.iter().enumerate() {
        color_vert_set(faces, corner_verts, vert_to_face_map, domain, v,
                       tls.new_colors[i], colors);
    }
}
pub fn blend_color(dst: Float4, src: Float4, mode: BlendMode) -> Float4 {
    // Alpha of `src` is the blend weight, as in the IMB blend helpers.
    let w = src[3].clamp(0.0, 1.0);
    let mut out = dst;
    for ch in 0..3 {
        let (d, s) = (dst[ch], src[ch]);
        let blended = match mode {
            BlendMode::Mix | BlendMode::Hue | BlendMode::Saturation |
            BlendMode::Value | BlendMode::Color => s,
            BlendMode::Add => d + s, BlendMode::Subtract => d - s,
            BlendMode::Multiply => d * s,
            BlendMode::Screen => 1.0 - (1.0 - d) * (1.0 - s),
            BlendMode::Overlay => if d < 0.5 { 2.0*d*s } else { 1.0 - 2.0*(1.0-d)*(1.0-s) },
            BlendMode::Difference => (d - s).abs(),
            BlendMode::Darken => d.min(s), BlendMode::Lighten => d.max(s),
        };
        out[ch] = d + (blended - d) * w;
    }
    out[3] = dst[3] + (src[3] - dst[3]) * w;
    out
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PaintBrushSettings { pub strength: f32, pub alpha: f32, pub flow: f32,
    pub wet_mix: f32, pub wet_persistence: f32, pub wet_paint_radius_factor: f32,
    pub density: f32, pub blend: BlendMode, pub brush_color: Float4,
    pub secondary_color: Float4, pub invert: bool }
impl Default for PaintBrushSettings {
    fn default() -> Self { Self { strength: 1.0, alpha: 1.0, flow: 1.0, wet_mix: 0.0,
        wet_persistence: 0.0, wet_paint_radius_factor: 0.5, density: 1.0,
        blend: BlendMode::Mix, brush_color: [0.0,0.0,0.0,1.0],
        secondary_color: [1.0,1.0,1.0,1.0], invert: false } }
}
/// Density thinning: hash noise above density scales the flow factor down.
pub fn apply_density(flow_factors: &mut [f32], verts: &[usize], density: f32, seed: f32) {
    if density >= 1.0 { return; }
    for (i, f) in flow_factors.iter_mut().enumerate() {
        let v = verts.get(i).copied().unwrap_or(i) as f32;
        let mut h = (seed * 1000.0 * v).sin() * 43758.547;
        h -= h.floor();
        if h > density { *f *= density * h; }
    }
}
#[allow(clippy::too_many_arguments)]
pub fn do_paint_brush_task(verts: &[usize], flow_factors: &[f32], opacity_factors: &[f32],
    orig_colors: &[Float4], wet_mix_sampled_color: Float4, settings: &PaintBrushSettings,
    mix_colors: &mut [Float4], faces: &[(usize, usize)], corner_verts: &[usize],
    vert_to_face_map: &[Vec<usize>], domain: AttrDomain, colors: &mut ColorAttribute) {
    let brush_color = if settings.invert { settings.secondary_color }
                      else { settings.brush_color };
    for (i, &vert) in verts.iter().enumerate() {
        let flow = flow_factors.get(i).copied().unwrap_or(0.0);
        if flow == 0.0 { continue; }
        let mut daub = interpolate(brush_color, wet_mix_sampled_color, settings.wet_mix);
        for ch in 0..4 { daub[ch] *= flow * settings.flow; }
        let buffer = mix_colors.get_mut(vert).expect("mix color buffer sized to verts");
        *buffer = interpolate(*buffer, daub, daub[3].clamp(0.0, 1.0));
        let orig = orig_colors.get(i).copied()
            .unwrap_or_else(|| color_vert_get(faces, corner_verts, vert_to_face_map,
                                              colors, domain, vert));
        let paint_color = [buffer[0]*settings.alpha, buffer[1]*settings.alpha,
                           buffer[2]*settings.alpha, buffer[3]*settings.alpha];
        let mut new = blend_color(orig, paint_color, settings.blend);
        let opacity = opacity_factors.get(i).copied().unwrap_or(1.0);
        let buffer_color = [buffer[0]*opacity*settings.alpha,
            buffer[1]*opacity*settings.alpha, buffer[2]*opacity*settings.alpha,
            buffer[3]*opacity*settings.alpha];
        let test = blend_color(orig, buffer_color, settings.blend);
        let lo = test.iter().chain(orig.iter()).copied().fold(f32::MAX, f32::min);
        let hi = test.iter().chain(orig.iter()).copied().fold(f32::MIN, f32::max);
        new = clamp4(clamp4(new, lo, hi), 0.0, 1.0);
        color_vert_set(faces, corner_verts, vert_to_face_map, domain, vert, new, colors);
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SampleWetPaintData { pub tot_samples: i32, pub color: Float4 }
pub fn do_sample_wet_paint_task(verts: &[usize], factors: &[f32],
    faces: &[(usize, usize)], corner_verts: &[usize], vert_to_face_map: &[Vec<usize>],
    colors: &ColorAttribute, domain: AttrDomain, data: &mut SampleWetPaintData) {
    for (i, &vert) in verts.iter().enumerate() {
        let f = factors.get(i).copied().unwrap_or(0.0);
        if f > 0.0 {
            let c = color_vert_get(faces, corner_verts, vert_to_face_map, colors, domain, vert);
            for ch in 0..4 { data.color[ch] += c[ch] * f; }
            data.tot_samples += 1;
        }
    }
}
pub fn wet_color_finalize(data: &SampleWetPaintData, first_time: bool,
                          prev: &mut Float4, persistence: f32) -> Float4 {
    if data.tot_samples <= 0 || !data.color.iter().all(|c| c.is_finite()) { return [0.0; 4]; }
    let n = data.tot_samples as f32;
    let mut wet = clamp4([data.color[0]/n, data.color[1]/n, data.color[2]/n,
                          data.color[3]/n], 0.0, 1.0);
    if first_time { *prev = wet; }
    wet = interpolate(wet, *prev, persistence);
    *prev = clamp4(wet, 0.0, 1.0);
    wet
}
pub fn do_paint_brush(has_color_attribute: bool, wet_mix: f32) -> (bool, bool) {
    (has_color_attribute, has_color_attribute && wet_mix > 0.0)
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SmearDeformType { #[default] Drag, Pinch, Expand }
fn sub(a: [f32;3], b: [f32;3]) -> [f32;3] { [a[0]-b[0], a[1]-b[1], a[2]-b[2]] }
fn dot(a: [f32;3], b: [f32;3]) -> f32 { a[0]*b[0] + a[1]*b[1] + a[2]*b[2] }
fn normalize(v: [f32;3]) -> [f32;3] {
    let l = dot(v, v).sqrt();
    if l > 0.0 { [v[0]/l, v[1]/l, v[2]/l] } else { [0.0; 3] }
}
#[allow(clippy::too_many_arguments)]
pub fn do_smear_brush_task(verts: &[usize], factors: &[f32], strength: f32,
    positions: &[[f32;3]], normals: &[[f32;3]], neighbors: &[Vec<usize>],
    prev_colors: &[Float4], deform: SmearDeformType, brush_delta: [f32;3],
    location: [f32;3], faces: &[(usize, usize)], corner_verts: &[usize],
    vert_to_face_map: &[Vec<usize>], domain: AttrDomain, colors: &mut ColorAttribute) {
    for (i, &vert) in verts.iter().enumerate() {
        let factor = factors.get(i).copied().unwrap_or(0.0) * strength;
        if factor == 0.0 { continue; }
        let (Some(&pos), Some(&no)) = (positions.get(vert), normals.get(vert)) else { continue };
        let mut disp = match deform {
            SmearDeformType::Drag => brush_delta,
            SmearDeformType::Pinch => sub(location, pos),
            SmearDeformType::Expand => sub(pos, location),
        };
        let d = dot(disp, no);
        for a in 0..3 { disp[a] -= no[a] * d; }
        let disp_norm = normalize(disp);
        let mut accum = [0.0f32; 4];
        let mut totw = 0.0f32;
        if let Some(ns) = neighbors.get(vert) {
            for &neighbor in ns {
                let Some(&npos) = positions.get(neighbor) else { continue };
                let Some(nns) = neighbors.get(neighbor) else { continue };
                for &nn in nns {
                    if nn == vert { continue; }
                    let Some(&nnpos) = positions.get(nn) else { continue };
                    let mut vert_disp = sub(nnpos, pos);
                    let len_disp = dot(vert_disp, vert_disp).sqrt();
                    let mut w = 1.0 + (len_disp / strength - 1.0).abs();
                    let edge = dot(sub(nnpos, npos), sub(nnpos, npos)).sqrt();
                    w *= if edge > 0.0 { strength / edge } else { 1.0 };
                    let dd = dot(vert_disp, no);
                    for a in 0..3 { vert_disp[a] -= no[a] * dd; }
                    let vd_norm = normalize(vert_disp);
                    let facing = dot(disp_norm, vd_norm);
                    if facing >= 0.0 { continue; }
                    let interp = -facing;
                    w *= interp * interp;
                    if let Some(c) = prev_colors.get(nn) {
                        for ch in 0..4 { accum[ch] += c[ch] * w; }
                        totw += w;
                    }
                }
            }
        }
        if totw != 0.0 { for ch in 0..4 { accum[ch] /= totw; } }
        let prev = prev_colors.get(vert).copied().unwrap_or([0.0; 4]);
        let col = interpolate(prev, accum, factor);
        color_vert_set(faces, corner_verts, vert_to_face_map, domain, vert, col, colors);
    }
}
pub fn do_smear_brush(strength: f32) -> bool { strength != 0.0 }
pub fn do_blur_brush(verts: &[usize], factors: &[f32], strength: f32,
    neighbors: &[Vec<usize>], faces: &[(usize, usize)], corner_verts: &[usize],
    vert_to_face_map: &[Vec<usize>], domain: AttrDomain, colors: &mut ColorAttribute) {
    let mut tls = ColorPaintLocalData::default();
    do_color_smooth_task(verts, factors, strength, neighbors, faces, corner_verts,
                         vert_to_face_map, domain, colors, &mut tls);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn byte_round_trip_and_corner_average() {
        let c = byte_to_float([255, 0, 0, 255]);
        assert_eq!(c, [1.0, 0.0, 0.0, 1.0]);
        assert_eq!(float_to_byte(c), [255, 0, 0, 255]);
        let faces = [(0usize, 3usize), (3, 3)];
        let corner_verts = [0usize, 1, 2, 0, 2, 3];
        let vtf = vec![vec![0, 1], vec![0], vec![0, 1], vec![1]];
        let colors = ColorAttribute::Float(vec![
            [1.0,0.0,0.0,1.0],[0.0;4],[0.0;4],[0.0,1.0,0.0,1.0],[0.0;4],[0.0;4]]);
        assert_eq!(color_vert_get(&faces,&corner_verts,&vtf,&colors,AttrDomain::Corner,0),
                   [0.5,0.5,0.0,1.0]);
    }
    #[test] fn wet_and_blur() {
        let data = SampleWetPaintData { tot_samples: 2, color: [1.0,0.5,0.0,2.0] };
        let mut prev = [0.0;4];
        assert_eq!(wet_color_finalize(&data,true,&mut prev,0.0), [0.5,0.25,0.0,1.0]);
        assert!(!do_smear_brush(0.0));
        assert_eq!(PaintBrushSettings::default().wet_paint_radius_factor, 0.5);
    }
}
