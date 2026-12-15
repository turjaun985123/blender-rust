//! Rust equivalent of upstream OSL template `scripts/templates_osl/advanced_camera.osl`.
pub const ORIGINAL_PATH: &str = "scripts/templates_osl/advanced_camera.osl";
pub const ORIGINAL_LINES: u32 = 78;
pub const STATUS: &str = "written";


pub const SHADER_NAME: &str = "camera";

/// Newton-solve the radial distortion model; returns the stretch factor,
/// or -1 when iteration diverges or does not converge in 50 steps.
pub fn invert_distortion_model(x: f32, y: f32, k1: f32, k2: f32, k3: f32) -> f32 {
    let u = (x * x + y * y).sqrt();
    let mut d = u;
    for _ in 0..50 {
        let d2 = d * d;
        let f = u - d * (1.0 + d2 * (k1 + d2 * (k2 + d2 * k3)));
        let fp = -(1.0 + d2 * (3.0 * k1 + d2 * (5.0 * k2 + d2 * 7.0 * k3)));
        let diff = f / fp;
        d -= diff;
        if diff.abs() < 1e-7 { return d / u; }
        if d > 100.0 { return -1.0; }
    }
    -1.0
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Inputs {
    pub focal_length: f32,
    pub do_distortion: bool,
    pub do_swirl: bool,
    pub do_dof: bool,
    pub distortion_k1: f32,
    pub distortion_k2: f32,
    pub distortion_k3: f32,
    pub swirl_scale: f32,
    pub swirl_amplitude: f32,
    pub swirl_w: f32,
    /// Host-supplied raster position.
    pub raster_position: [f32; 3],
    /// Host `cam:sensor_size` attribute.
    pub sensor_size: [f32; 3],
    /// Host `cam:focal_distance` attribute (DOF only).
    pub focal_distance: f32,
    /// Host `cam:aperture_position` attribute (DOF only).
    pub aperture_position: [f32; 3],
}
impl Default for Inputs {
    fn default() -> Self {
        Self {
            focal_length: 50.0, do_distortion: false, do_swirl: false, do_dof: false,
            distortion_k1: -0.2, distortion_k2: 0.0, distortion_k3: 0.0,
            swirl_scale: 100.0, swirl_amplitude: 0.01, swirl_w: 0.0,
            raster_position: [0.5, 0.5, 0.0], sensor_size: [36.0, 24.0, 0.0],
            focal_distance: 0.0, aperture_position: [0.0; 3],
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Outputs {
    pub position: [f32; 3],
    pub direction: [f32; 3],
    pub throughput: [f32; 3],
}

/// Host noise used by the swirl example.
pub trait HostNoise {
    fn perlin(&self, point: [f32; 3], w: f32) -> [f32; 3];
}
pub struct NoNoise;
impl HostNoise for NoNoise {
    fn perlin(&self, _point: [f32; 3], _w: f32) -> [f32; 3] { [0.0; 3] }
}

fn normalize(v: [f32; 3]) -> [f32; 3] {
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if len == 0.0 { v } else { [v[0] / len, v[1] / len, v[2] / len] }
}

pub fn evaluate(input: Inputs, noise: &dyn HostNoise) -> Outputs {
    let mut out = Outputs { position: [0.0; 3], direction: [0.0; 3], throughput: [1.0; 3] };
    let mut pcam = [
        input.raster_position[0] - 0.5,
        input.raster_position[1] - 0.5,
        input.raster_position[2] - 0.5,
    ];
    if input.do_distortion {
        let distort = invert_distortion_model(pcam[0], pcam[1], input.distortion_k1, input.distortion_k2, input.distortion_k3);
        if distort < 0.0 {
            out.throughput = [0.0; 3];
            return out;
        }
        for c in pcam.iter_mut() { *c *= distort; }
    }
    for i in 0..3 { pcam[i] = pcam[i] * input.sensor_size[i] / input.focal_length; }
    if input.do_swirl {
        let scaled = [pcam[0] * input.swirl_scale, pcam[1] * input.swirl_scale, pcam[2] * input.swirl_scale];
        let n = noise.perlin(scaled, input.swirl_w);
        for i in 0..3 { pcam[i] += input.swirl_amplitude * n[i]; }
    }
    out.direction = normalize([pcam[0], pcam[1], 1.0]);
    if input.do_dof {
        out.position = input.aperture_position;
        for c in out.position.iter_mut() { *c *= input.focal_length * 1e-3; }
        let pfocus = [
            out.direction[0] * input.focal_distance / out.direction[2],
            out.direction[1] * input.focal_distance / out.direction[2],
            out.direction[2] * input.focal_distance / out.direction[2],
        ];
        out.direction = normalize([
            pfocus[0] - out.position[0],
            pfocus[1] - out.position[1],
            pfocus[2] - out.position[2],
        ]);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn no_distortion_is_identity_stretch() {
        assert!((invert_distortion_model(0.3, 0.4, 0.0, 0.0, 0.0) - 1.0).abs() < 1e-5);
    }
    #[test]
    fn centre_ray_forward() {
        let out = evaluate(Inputs::default(), &NoNoise);
        assert_eq!(out.direction, [0.0, 0.0, 1.0]);
    }
}
