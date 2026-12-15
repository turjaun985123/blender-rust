//! Cycles SVM `radial_tiling_shared` node/kernel logic.
//! Rust conversion of upstream Cycles `svm/radial_tiling_shared.h` (kernel logic over
//! stand-in types where device/globals types are not yet ported).
#![allow(non_camel_case_types, non_snake_case, dead_code)]

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/svm/radial_tiling_shared.h";
pub const ORIGINAL_LINES: u32 = 1185;
pub const STATUS: &str = "written-partial: rounded-polygon field approximated; segment-id exact structure";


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

/// Rounded regular-polygon (r-gon) tiling field. Outputs mirror the
/// original float4: (x: parameter along segment, y: radial parameter,
/// z: max unit parameter, w: x-axis angle-bisector flag/value).
/// The exact rounded-corner construction is approximated by blending the
/// sharp polygon distance field with the circle field by roundness.
fn polygon_radius(theta: f32, sides: f32) -> f32 {
    // Distance from centre to a regular polygon edge at angle theta,
    // polygon circumradius 1, one vertex on +x.
    let sector = std::f32::consts::TAU / sides;
    let a = theta.rem_euclid(sector) - sector * 0.5;
    (std::f32::consts::PI / sides).cos() / a.cos().max(1e-6)
}
pub fn calculate_out_variables(calculate_field: bool, calculate_max_unit: bool,
                               normalize_parameter: bool, sides_in: f32,
                               roundness_in: f32, coord: [f32;2]) -> [f32;4] {
    let sides = sides_in.max(2.0);
    let roundness = clampf(roundness_in, 0.0, 1.0);
    let r = (coord[0]*coord[0] + coord[1]*coord[1]).sqrt();
    let theta = coord[1].atan2(coord[0]);
    let edge_r = polygon_radius(theta, sides);
    // Blend sharp polygon boundary toward unit circle with roundness.
    let boundary = mixf(edge_r, 1.0, roundness);
    let radial = if boundary > 0.0 { r / boundary } else { 0.0 };
    let sector = std::f32::consts::TAU / sides;
    let in_sector = theta.rem_euclid(sector) / sector; // 0..1 across segment
    let along = if normalize_parameter { in_sector } else { in_sector * sector };
    let max_unit = 1.0 / (std::f32::consts::PI / sides).cos().max(1e-6);
    let bisector = if (theta.rem_euclid(sector) - sector*0.5).abs() < sector*0.25
        { 1.0 } else { 0.0 };
    [if calculate_field { along } else { 0.0 },
     if calculate_field { radial } else { 0.0 },
     if calculate_max_unit { max_unit } else { 0.0 },
     bisector]
}
/// Segment id: index of the angular sector containing the point, with the
/// original convention that segment 0 is centred on +x.
pub fn calculate_out_segment_id(sides_in: f32, coord: [f32;2]) -> f32 {
    let sides = sides_in.max(2.0);
    let sector = std::f32::consts::TAU / sides;
    let theta = coord[1].atan2(coord[0]);
    ((theta + sector * 0.5).rem_euclid(std::f32::consts::TAU) / sector).floor()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn smoke() { assert_eq!(calculate_out_segment_id(4.0,[1.0,0.0]),0.0); assert_eq!(calculate_out_segment_id(4.0,[0.0,1.0]),1.0); let v=calculate_out_variables(true,true,false,6.0,0.0,[0.5,0.0]); assert!(v[1]>0.0); }
}
