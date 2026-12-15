//! Rust equivalent of upstream OSL template `scripts/templates_osl/basic_camera.osl`.
pub const ORIGINAL_PATH: &str = "scripts/templates_osl/basic_camera.osl";
pub const ORIGINAL_LINES: u32 = 16;
pub const STATUS: &str = "written";


pub const SHADER_NAME: &str = "camera";
pub const DEFAULT_FOCAL_LENGTH: f32 = 90.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Inputs {
    pub focal_length: f32,
    /// Raster position supplied by the host.
    pub raster_position: [f32; 3],
    /// `cam:sensor_size` attribute supplied by the host.
    pub sensor_size: [f32; 3],
}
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

pub fn evaluate(input: Inputs) -> Outputs {
    let mut pcam = [
        input.raster_position[0] - 0.5,
        input.raster_position[1] - 0.5,
        input.raster_position[2] - 0.5,
    ];
    for i in 0..3 { pcam[i] *= input.sensor_size[i] / input.focal_length; }
    Outputs {
        position: [0.0, 0.0, 0.0],
        direction: normalize([pcam[0], pcam[1], 1.0]),
        throughput: [1.0, 1.0, 1.0],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn centre_ray_points_forward() {
        let out = evaluate(Inputs { focal_length: 90.0, raster_position: [0.5, 0.5, 0.5], sensor_size: [36.0, 24.0, 0.0] });
        assert_eq!(out.direction, [0.0, 0.0, 1.0]);
        assert_eq!(out.throughput, [1.0, 1.0, 1.0]);
    }
}
