//! Port of upstream Blender `source/blender/draw/engines/workbench/workbench_effect_dof.cc` (commit 7d892b4e).
//! Self-contained stand-ins; GPU work is recorded as plans, not executed.
//! Write-only conversion: tests below are written, not run.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/workbench/workbench_effect_dof.cc";
pub const ORIGINAL_LINES: u32 = 275;
pub const STATUS: &str = "written-partial: GPU downsample/blur/resolve submissions recorded as plans";

//! Depth of field: CoC-aware downsample, gather blur with bokeh-shaped
//! kernel samples, median-ish second blur, composite. Half resolution.

pub const KERNEL_RADIUS: i32 = 3;
pub const SAMPLES_LEN: usize = ((KERNEL_RADIUS * 2 + 1) * (KERNEL_RADIUS * 2 + 1)) as usize; // 49
pub const SCALE_CAMERA: f32 = 0.001;

/// Map [-1..1] square coordinates to polar (r, theta) on the unit circle.
pub fn square_to_circle(x: f32, y: f32) -> (f32, f32) {
    let q = std::f32::consts::FRAC_PI_4;
    if x > -y {
        if x > y { (x, q * (y / x)) } else { (y, q * (2.0 - x / y)) }
    } else if x < y {
        (-x, q * (4.0 + y / x))
    } else if y != 0.0 {
        (-y, q * (6.0 - x / y))
    } else { (-y, 0.0) }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct CameraDofInput {
    pub fstop: f32,
    pub sensor_size: f32,
    pub focus_distance: f32,
    pub focal_len: f32,
    pub viewcamtexcofac_x: Option<f32>,
    pub clip_start: f32,
    pub clip_end: f32,
    pub blades: f32,
    pub rotation: f32,
    pub ratio: f32, // aperture_ratio; stored inverted
}

#[derive(Clone, Debug, PartialEq)]
pub struct DofPlan {
    pub passes: Vec<&'static str>,
    pub half_res: [i32; 2],
    pub dof_params: [f32; 3], // aperture_size, distance, invsensor_size
    pub near_far: [f32; 2],
    pub noise_offset: f32,
}

#[derive(Clone, Debug)]
pub struct DofPass {
    pub enabled: bool,
    pub offset: f32,
    pub samples: Vec<[f32; 4]>,
    pub aperture_size: f32,
    pub distance: f32,
    pub invsensor_size: f32,
    pub near: f32,
    pub far: f32,
    pub blades: f32,
    pub rotation: f32,
    pub ratio: f32,
    pub half_res: [i32; 2],
}
impl Default for DofPass {
    fn default() -> Self { Self { enabled: false, offset: 0.0, samples: Vec::new(),
        aperture_size: 0.0, distance: 0.0, invsensor_size: 0.0, near: 0.0, far: 0.0,
        blades: 0.0, rotation: 0.0, ratio: 0.0, half_res: [1, 1] } }
}

pub fn half_resolution(resolution: [i32; 2]) -> [i32; 2] {
    [(resolution[0] / 2).max(1), (resolution[1] / 2).max(1)]
}

impl DofPass {
    pub fn is_enabled(&self) -> bool { self.enabled }

    /// Concentric square rings mapped to a bokeh disk; only ring-boundary
    /// points are emitted, in radius order.
    pub fn setup_samples(&mut self) {
        self.samples.clear();
        for i in 0..=KERNEL_RADIUS {
            for j in -KERNEL_RADIUS..=KERNEL_RADIUS {
                for k in -KERNEL_RADIUS..=KERNEL_RADIUS {
                    if j.abs() > i || k.abs() > i { continue; }
                    if j.abs() < i && k.abs() < i { continue; }
                    let coord = [j as f32 / KERNEL_RADIUS as f32,
                                 k as f32 / KERNEL_RADIUS as f32];
                    let (mut r, mut theta) = square_to_circle(coord[0], coord[1]);
                    let z = r;
                    if self.blades > 1.0 {
                        let denom = theta - (2.0 * std::f32::consts::PI / self.blades)
                            * ((self.blades * theta + std::f32::consts::PI)
                               / (2.0 * std::f32::consts::PI)).floor();
                        r *= (std::f32::consts::PI / self.blades).cos() / denom.cos();
                    }
                    theta += self.rotation;
                    self.samples.push([r * theta.cos() * self.ratio, r * theta.sin(), z, 0.0]);
                }
            }
        }
    }

    pub fn init(&mut self, draw_dof: bool, sample: i32, samples_len: i32,
                resolution: [i32; 2], camera: &CameraDofInput) {
        self.enabled = draw_dof;
        if !self.enabled { return; }
        self.offset = sample as f32 / samples_len.max(1) as f32;
        self.half_res = half_resolution(resolution);
        let aperture = 0.5 * SCALE_CAMERA * camera.focal_len / camera.fstop;
        let focal_scaled = SCALE_CAMERA * camera.focal_len;
        let mut sensor_scaled = SCALE_CAMERA * camera.sensor_size;
        if let Some(fac) = camera.viewcamtexcofac_x { sensor_scaled *= fac; }
        self.aperture_size = aperture * (focal_scaled / (camera.focus_distance - focal_scaled)).abs();
        self.distance = -camera.focus_distance;
        self.invsensor_size = resolution[0] as f32 / sensor_scaled;
        self.near = -camera.clip_start;
        self.far = -camera.clip_end;
        let ratio = 1.0 / camera.ratio;
        if self.blades != camera.blades || self.rotation != camera.rotation || self.ratio != ratio {
            self.blades = camera.blades;
            self.rotation = camera.rotation;
            self.ratio = ratio;
            self.setup_samples();
        }
    }

    pub fn sync_plan(&self) -> Option<DofPlan> {
        if !self.enabled { return None; }
        Some(DofPlan {
            passes: vec!["Workbench.DoF.DownSample", "Workbench.DoF.DownSample2",
                         "Workbench.DoF.DownSample3", "Workbench.DoF.Blur",
                         "Workbench.DoF.Blur2", "Workbench.DoF.Resolve"],
            half_res: self.half_res,
            dof_params: [self.aperture_size, self.distance, self.invsensor_size],
            near_far: [self.near, self.far],
            noise_offset: self.offset,
        })
    }

    /// Submission order with mip levels for the downsample chain.
    pub fn draw_plan(&self, resolution: [i32; 2]) -> Option<Vec<(&'static str, Option<i32>)>> {
        if !self.enabled { return None; }
        let _ = half_resolution(resolution);
        Some(vec![("down", Some(0)), ("down2", Some(1)), ("down3", Some(2)),
                  ("blur", None), ("blur2", None), ("resolve", None)])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn circle_mapping() {
        let (r, t) = square_to_circle(1.0, 0.0);
        assert_eq!((r, t), (1.0, 0.0));
        let (r, _) = square_to_circle(0.0, 0.0);
        assert_eq!(r, 0.0);
    }
    #[test] fn samples_and_params() {
        let cam = CameraDofInput { fstop: 2.8, sensor_size: 36.0, focus_distance: 5.0,
            focal_len: 50.0, clip_start: 0.1, clip_end: 100.0,
            blades: 0.0, rotation: 0.0, ratio: 1.0, ..Default::default() };
        let mut dof = DofPass::default();
        dof.init(true, 1, 4, [1920, 1080], &cam);
        assert_eq!(dof.half_res, [960, 540]);
        assert_eq!(dof.offset, 0.25);
        assert_eq!(dof.distance, -5.0);
        assert_eq!(dof.samples.len(), SAMPLES_LEN);
        assert!(dof.sync_plan().is_some());
    }
}
