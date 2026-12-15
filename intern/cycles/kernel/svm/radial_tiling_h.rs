//! Cycles SVM `radial_tiling` node/kernel logic.
//! Rust conversion of upstream Cycles `svm/radial_tiling.h` (kernel logic over
//! stand-in types where device/globals types are not yet ported).
#![allow(non_camel_case_types, non_snake_case, dead_code)]

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/svm/radial_tiling.h";
pub const ORIGINAL_LINES: u32 = 65;
pub const STATUS: &str = "written-partial: shared rounded-polygon field approximated (see radial_tiling_shared)";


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

/// SVM wrapper over the shared radial-tiling calculation. Outputs are None
/// when the corresponding stack slot is invalid, matching the original's
/// feature-mask behaviour. Sides clamped to >= 2, roundness to [0,1].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NodeRadialTiling {
    pub normalize_r_gon_parameter: bool,
    pub want_segment_coordinates: bool, pub want_segment_id: bool,
    pub want_max_unit_parameter: bool, pub want_x_axis_bisector: bool,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RadialTilingOutput {
    pub segment_coordinates: Option<Float3>, pub segment_id: Option<f32>,
    pub max_unit_parameter: Option<f32>, pub x_axis_bisector: Option<f32>,
}
// Local copy of the shared field (modules are self-contained in this tree).
fn polygon_radius(theta: f32, sides: f32) -> f32 {
    let sector = std::f32::consts::TAU / sides;
    let a = theta.rem_euclid(sector) - sector * 0.5;
    (std::f32::consts::PI / sides).cos() / a.cos().max(1e-6)
}
fn out_variables(normalize: bool, sides: f32, roundness: f32, coord: [f32;2]) -> [f32;4] {
    let r = (coord[0]*coord[0]+coord[1]*coord[1]).sqrt();
    let theta = coord[1].atan2(coord[0]);
    let boundary = mixf(polygon_radius(theta, sides), 1.0, roundness);
    let sector = std::f32::consts::TAU / sides;
    let in_sector = theta.rem_euclid(sector) / sector;
    [if normalize { in_sector } else { in_sector * sector },
     if boundary > 0.0 { r / boundary } else { 0.0 },
     1.0 / (std::f32::consts::PI / sides).cos().max(1e-6),
     if (theta.rem_euclid(sector)-sector*0.5).abs() < sector*0.25 {1.0} else {0.0}]
}
fn segment_id(sides: f32, coord: [f32;2]) -> f32 {
    let sector = std::f32::consts::TAU / sides;
    let theta = coord[1].atan2(coord[0]);
    ((theta + sector*0.5).rem_euclid(std::f32::consts::TAU) / sector).floor()
}
pub fn svm_node_radial_tiling(node: &NodeRadialTiling, coord: Float3,
                              r_gon_sides: f32, r_gon_roundness: f32)
    -> RadialTilingOutput
{
    let sides = r_gon_sides.max(2.0);
    let roundness = clampf(r_gon_roundness, 0.0, 1.0);
    let mut out = RadialTilingOutput::default();
    if node.want_segment_coordinates || node.want_max_unit_parameter
        || node.want_x_axis_bisector {
        let v = out_variables(node.normalize_r_gon_parameter, sides, roundness,
                              [coord[0], coord[1]]);
        if node.want_segment_coordinates {
            out.segment_coordinates = Some([v[1], v[0], 0.0]);
        }
        if node.want_max_unit_parameter { out.max_unit_parameter = Some(v[2]); }
        if node.want_x_axis_bisector { out.x_axis_bisector = Some(v[3]); }
    }
    if node.want_segment_id {
        out.segment_id = Some(segment_id(sides, [coord[0], coord[1]]));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn smoke() { let n=NodeRadialTiling{normalize_r_gon_parameter:true,want_segment_coordinates:true,want_segment_id:true,want_max_unit_parameter:false,want_x_axis_bisector:false}; let o=svm_node_radial_tiling(&n,[1.0,0.0,0.0],4.0,0.0); assert_eq!(o.segment_id,Some(0.0)); }
}
