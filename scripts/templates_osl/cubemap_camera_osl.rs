//! Rust equivalent of upstream OSL template `scripts/templates_osl/cubemap_camera.osl`.
pub const ORIGINAL_PATH: &str = "scripts/templates_osl/cubemap_camera.osl";
pub const ORIGINAL_LINES: u32 = 42;
pub const STATUS: &str = "written";


pub const SHADER_NAME: &str = "camera";

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Outputs {
    pub position: [f32; 3],
    pub direction: [f32; 3],
    pub throughput: [f32; 3],
}

fn normalize(v: [f32; 3]) -> [f32; 3] {
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if len == 0.0 { v } else { [v[0] / len, v[1] / len, v[2] / len] }
}

/// Cubemap projection from the host raster position: a 4x3 face layout,
/// throughput zero outside the cross.
pub fn evaluate(raster_position: [f32; 3]) -> Outputs {
    let st = [raster_position[0] * 4.0, raster_position[1] * 3.0, 0.0];
    let s = st[0] % 1.0 - 0.5;
    let t = st[1] % 1.0 - 0.5;
    let s_face = st[0].floor() as i32;
    let t_face = st[1].floor() as i32;
    let mut out = Outputs { position: [0.0; 3], direction: [0.0; 3], throughput: [1.0; 3] };
    let dir = match (s_face, t_face) {
        (0, 1) => [-0.5, t, s],
        (1, 1) => [s, t, 0.5],
        (2, 1) => [0.5, t, -s],
        (3, 1) => [-s, t, -0.5],
        (1, 2) => [s, 0.5, -t],
        (1, 0) => [s, -0.5, t],
        _ => { out.throughput = [0.0; 3]; return out; }
    };
    out.direction = normalize(dir);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn front_centre_and_outside() {
        // Centre of the front face cell (1,1) in the 4x3 layout.
        let out = evaluate([1.5 / 4.0, 1.5 / 3.0, 0.0]);
        assert_eq!(out.direction, [0.0, 0.0, 1.0]);
        let outside = evaluate([0.0, 0.0, 0.0]);
        assert_eq!(outside.throughput, [0.0, 0.0, 0.0]);
    }
}
