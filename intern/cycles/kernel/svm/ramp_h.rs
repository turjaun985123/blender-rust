//! Cycles SVM `ramp` node/kernel logic.
//! Rust conversion of upstream Cycles `svm/ramp.h` (kernel logic over
//! stand-in types where device/globals types are not yet ported).
#![allow(non_camel_case_types, non_snake_case, dead_code)]

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/svm/ramp.h";
pub const ORIGINAL_LINES: u32 = 156;
pub const STATUS: &str = "written";


pub type Float3 = [f32; 3];
pub fn add(a: Float3, b: Float3) -> Float3 { [a[0]+b[0], a[1]+b[1], a[2]+b[2]] }
pub fn sub(a: Float3, b: Float3) -> Float3 { [a[0]-b[0], a[1]-b[1], a[2]-b[2]] }
pub fn scale(a: Float3, s: f32) -> Float3 { [a[0]*s, a[1]*s, a[2]*s] }
pub fn dot(a: Float3, b: Float3) -> f32 { a[0]*b[0]+a[1]*b[1]+a[2]*b[2] }
pub fn cross(a: Float3, b: Float3) -> Float3 {
    [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]]
}
pub fn len(a: Float3) -> f32 { dot(a, a).sqrt() }
pub fn normalize(a: Float3) -> Float3 {
    let l = len(a); if l == 0.0 { [0.0; 3] } else { scale(a, 1.0 / l) }
}
pub fn clampf(x: f32, lo: f32, hi: f32) -> f32 { x.max(lo).min(hi) }
pub fn mixf(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }
pub fn mix3(a: Float3, b: Float3, t: f32) -> Float3 {
    [mixf(a[0],b[0],t), mixf(a[1],b[1],t), mixf(a[2],b[2],t)]
}

/// Ramp lookups over node-data words (float4 RGBA entries / float entries),
/// mirroring ramp_util semantics with the kernel-data fetch replaced by a
/// slice. Returns also the advanced node offset like the originals.
pub fn fetch_float(nodes: &[u32], offset: usize) -> f32 { f32::from_bits(nodes[offset]) }
pub fn float_ramp_lookup(nodes: &[u32], offset: usize, f_in: f32, interpolate: bool,
                         extrapolate: bool, table_size: usize) -> f32 {
    let mut f = f_in;
    if (f < 0.0 || f > 1.0) && extrapolate {
        let (t0, dy) = if f < 0.0 {
            f = -f; (fetch_float(nodes,offset), fetch_float(nodes,offset)-fetch_float(nodes,offset+1))
        } else {
            let t0 = fetch_float(nodes, offset+table_size-1);
            f -= 1.0; (t0, t0 - fetch_float(nodes, offset+table_size-2))
        };
        return t0 + dy * f * (table_size - 1) as f32;
    }
    f = clampf(if f.is_nan(){0.0}else{f}, 0.0, 1.0) * (table_size - 1) as f32;
    let i = (f as i32).clamp(0, table_size as i32 - 1) as usize;
    let t = f - i as f32;
    let a = fetch_float(nodes, offset + i);
    if interpolate && t > 0.0 { (1.0-t)*a + t*fetch_float(nodes, offset+i+1) } else { a }
}
fn fetch4(nodes: &[u32], offset: usize) -> [f32;4] {
    [fetch_float(nodes,offset), fetch_float(nodes,offset+1),
     fetch_float(nodes,offset+2), fetch_float(nodes,offset+3)]
}
pub fn rgb_ramp_lookup(nodes: &[u32], offset: usize, f_in: f32, interpolate: bool,
                       extrapolate: bool, table_size: usize) -> [f32;4] {
    let mut f = f_in;
    if (f < 0.0 || f > 1.0) && extrapolate {
        let (t0, dy) = if f < 0.0 {
            f = -f; let t0 = fetch4(nodes, offset);
            let b = fetch4(nodes, offset+4);
            (t0, [t0[0]-b[0],t0[1]-b[1],t0[2]-b[2],t0[3]-b[3]])
        } else {
            let t0 = fetch4(nodes, offset+(table_size-1)*4);
            let b = fetch4(nodes, offset+(table_size-2)*4);
            f -= 1.0; (t0, [t0[0]-b[0],t0[1]-b[1],t0[2]-b[2],t0[3]-b[3]])
        };
        let s = f * (table_size - 1) as f32;
        return [t0[0]+dy[0]*s, t0[1]+dy[1]*s, t0[2]+dy[2]*s, t0[3]+dy[3]*s];
    }
    f = clampf(if f.is_nan(){0.0}else{f}, 0.0, 1.0) * (table_size - 1) as f32;
    let i = (f as i32).clamp(0, table_size as i32 - 1) as usize;
    let t = f - i as f32;
    let a = fetch4(nodes, offset + i*4);
    if interpolate && t > 0.0 {
        let b = fetch4(nodes, offset + (i+1)*4);
        [(1.0-t)*a[0]+t*b[0], (1.0-t)*a[1]+t*b[1], (1.0-t)*a[2]+t*b[2], (1.0-t)*a[3]+t*b[3]]
    } else { a }
}
/// RGB ramp node: (color, alpha, next_offset).
pub fn svm_node_rgb_ramp(nodes: &[u32], offset: usize, fac: f32, interpolate: bool,
                         table_size: usize) -> (Float3, f32, usize) {
    let c = rgb_ramp_lookup(nodes, offset, fac, interpolate, false, table_size);
    ([c[0],c[1],c[2]], c[3], offset + table_size*4)
}
/// RGB curves node: per-channel lookup, blended by fac. (color, next_offset)
pub fn svm_node_curves(nodes: &[u32], offset: usize, fac: f32, color: Float3,
                       extrapolate: bool, table_size: usize) -> (Float3, usize) {
    let r = rgb_ramp_lookup(nodes, offset, color[0], true, extrapolate, table_size)[0];
    let g = rgb_ramp_lookup(nodes, offset, color[1], true, extrapolate, table_size)[1];
    let b = rgb_ramp_lookup(nodes, offset, color[2], true, extrapolate, table_size)[2];
    (mix3(color, [r,g,b], fac), offset + table_size*4)
}
/// Float curve node: (value, next_offset).
pub fn svm_node_curve(nodes: &[u32], offset: usize, fac: f32, value_in: f32,
                      extrapolate: bool, table_size: usize) -> (f32, usize) {
    let v = float_ramp_lookup(nodes, offset, value_in, true, extrapolate, table_size);
    (mixf(value_in, v, fac), offset + table_size)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn smoke() { let nodes=[0.0f32.to_bits(),1.0f32.to_bits()]; assert_eq!(float_ramp_lookup(&nodes,0,0.5,true,false,2),0.5); }
}
