//! Rust mirror of upstream `intern/cycles/kernel/util/ies.h`.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/util/ies.h";
pub const ORIGINAL_LINES: u32 = 145;
pub const STATUS: &str = "written";

pub fn cubic_interp(a: f32, b: f32, c: f32, d: f32, t: f32) -> f32 {
    let t2 = t * t; let t3 = t2 * t;
    0.5 * ((2.0 * b) + (-a + c) * t + (2.0 * a - 5.0 * b + 4.0 * c - d) * t2
           + (-a + 3.0 * b - 3.0 * c + d) * t3)
}
fn inverse_lerp(a: f32, b: f32, v: f32) -> f32 { if b == a { 0.0 } else { (v - a) / (b - a) } }
/// Packed IES table access over a flat float slice (stand-in for kernel `ies` array).
pub fn interpolate_ies_vertical(table: &[f32], ofs: usize, wrap_vlow: bool, wrap_vhigh: bool,
                                v: usize, v_num: usize, v_frac: f32, h: usize) -> f32 {
    let at = |vv: usize| table.get(ofs + h * v_num + vv).copied().unwrap_or(0.0);
    let (c, b) = (at(v + 1), at(v));
    let a = if v > 0 { at(v - 1) } else if wrap_vlow { at(1) } else { b };
    let d = if v + 2 < v_num { at(v + 2) } else if wrap_vhigh && v_num >= 2 { at(v_num - 2) } else { c };
    cubic_interp(a, b, c, d, v_frac)
}
pub fn kernel_ies_interp(table: &[f32], slot: usize, h_angle: f32, v_angle: f32) -> f32 {
    let Some(&slot_val) = table.get(slot) else { return 100.0 };
    let ofs0 = slot_val.to_bits() as i32;
    if ofs0 == -1 || ofs0 < 0 { return 100.0; }
    let mut ofs = ofs0 as usize;
    let h_num = table.get(ofs).map(|v| v.to_bits() as i32).unwrap_or(0);
    let v_num = table.get(ofs + 1).map(|v| v.to_bits() as i32).unwrap_or(0);
    if h_num < 2 || v_num < 2 { return 0.0; }
    let (h_num, v_num) = (h_num as usize, v_num as usize);
    ofs += 2;
    let angle_h = |h: usize| table.get(ofs + h).copied().unwrap_or(0.0);
    let angle_v = |v: usize| table.get(ofs + h_num + v).copied().unwrap_or(0.0);
    let (v_low, v_high) = (angle_v(0), angle_v(v_num - 1));
    let (h_low, h_high) = (angle_h(0), angle_h(h_num - 1));
    if v_angle < v_low || v_angle >= v_high || h_angle < h_low || h_angle >= h_high { return 0.0; }
    let wrap_h = h_low < 1e-7 && h_high > std::f32::consts::TAU - 1e-7;
    let wrap_vlow = v_low < 1e-7;
    let wrap_vhigh = v_high > std::f32::consts::PI - 1e-7;
    let mut h_i = 0usize;
    while h_i + 1 < h_num - 1 && angle_h(h_i + 1) < h_angle { h_i += 1; }
    let mut v_i = 0usize;
    while v_i + 1 < v_num - 1 && angle_v(v_i + 1) < v_angle { v_i += 1; }
    let h_frac = inverse_lerp(angle_h(h_i), angle_h(h_i + 1), h_angle);
    let v_frac = inverse_lerp(angle_v(v_i), angle_v(v_i + 1), v_angle);
    let data_ofs = ofs + h_num + v_num;
    let vert = |h: usize| interpolate_ies_vertical(table, data_ofs, wrap_vlow, wrap_vhigh, v_i, v_num, v_frac, h);
    let (b, c) = (vert(h_i), vert(h_i + 1));
    let a = if h_i > 0 { vert(h_i - 1) } else if wrap_h { vert(h_num - 2) } else { b };
    // Note: upstream falls back to `b` (not `c`) for the last point.
    let d = if h_i + 2 < h_num { vert(h_i + 2) } else if wrap_h { vert(1) } else { b };
    cubic_interp(a, b, c, d, h_frac).max(0.0)
}
#[cfg(test)]
mod tests {
    use super::*;
    fn table() -> Vec<f32> {
        // slot0 -> offset 1; h_num=2, v_num=2; h angles, v angles, intensities h-major.
        let mut t = vec![f32::from_bits(1), f32::from_bits(2), f32::from_bits(2)];
        t.extend([0.0, std::f32::consts::PI, 0.0, std::f32::consts::FRAC_PI_2]);
        t.extend([1.0, 2.0, 3.0, 4.0]);
        t
    }
    #[test] fn interp_and_missing() {
        let t = table();
        assert!(kernel_ies_interp(&t, 0, 0.01, 0.01) > 0.0);
        assert_eq!(kernel_ies_interp(&t, 0, 9.0, 0.0), 0.0);
        assert_eq!(kernel_ies_interp(&[f32::from_bits((-1i32) as u32)], 0, 0.0, 0.0), 100.0);
    }
}
