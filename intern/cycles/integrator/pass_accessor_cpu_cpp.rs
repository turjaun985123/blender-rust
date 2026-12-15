//! Rust port of `intern/cycles/integrator/pass_accessor_cpu.cpp`: CPU
//! film-convert kernel dispatch over image rows (float and half-rgba
//! destinations), one accessor per pass family.
pub const ORIGINAL_PATH: &str = "intern/cycles/integrator/pass_accessor_cpu.cpp";
pub const ORIGINAL_LINES: u32 = 127;
pub const STATUS: &str = "written-partial: CPU film-convert kernels are hooks; row dispatch/stride arithmetic is a CPU mirror";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BufferParams {
    pub window_x: i32, pub window_y: i32,
    pub window_width: i32, pub window_height: i32,
    pub stride: i32, pub pass_stride: i32,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Destination {
    pub num_components: i32,
    pub pixel_stride: i32, // 0 = num_components
    pub offset: usize,     // pixels
    pub pixel_offset: usize,
    pub stride: i32,       // rows, half destination; 0 = window width
    pub has_float: bool,
    pub has_half_rgba: bool,
}
impl Destination {
    pub fn effective_pixel_stride(&self) -> i32 {
        if self.pixel_stride != 0 { self.pixel_stride } else { self.num_components }
    }
}

/// Pass families with CPU accessors, grouped as in the original macro list.
pub const FLOAT_PASSES: &[&str] =
    &["depth", "mist", "volume_majorant", "sample_count", "float"];
pub const FLOAT3_PASSES: &[&str] =
    &["light_path", "shadow_catcher", "rgbe", "float3"];
pub const FLOAT4_PASSES: &[&str] = &[
    "motion", "cryptomatte", "shadow_catcher_matte_with_shadow",
    "combined", "float4",
];
pub fn all_passes() -> Vec<&'static str> {
    FLOAT_PASSES.iter().chain(FLOAT3_PASSES).chain(FLOAT4_PASSES).copied().collect()
}
pub fn float_kernel(pass: &str) -> String { format!("film_convert_{pass}") }
pub fn half_kernel(pass: &str) -> String { format!("film_convert_half_rgba_{pass}") }

/// Row work item for the float processor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RowJob {
    pub y: i32,
    pub buffer_offset: usize, // float index of row start in render buffer
    pub dest_offset: usize,   // float index of row start in destination
    pub width: i32,
    pub pass_stride: i64,
    pub pixel_stride: i32,
}

/// Float row dispatch: window offset into the buffer, destination rows
/// packed by window width. Custom destination stride is unsupported.
pub fn float_row_jobs(params: &BufferParams, dest: &Destination) -> Vec<RowJob> {
    debug_assert_eq!(dest.stride, 0);
    let pass_stride = params.pass_stride as i64;
    let row_stride = (params.stride as i64) * pass_stride;
    let window_data = (params.window_x as i64) * pass_stride
        + (params.window_y as i64) * row_stride;
    let pixel_stride = dest.effective_pixel_stride();
    (0..params.window_height.max(0)).map(|y| RowJob {
        y,
        buffer_offset: (window_data + (y as i64) * row_stride).max(0) as usize,
        dest_offset: dest.pixel_offset
            + ((y as usize) * (params.window_width.max(0) as usize) + dest.offset)
                * (pixel_stride.max(0) as usize),
        width: params.window_width,
        pass_stride,
        pixel_stride,
    }).collect()
}

/// Half-rgba row dispatch: destination stride defaults to window width.
pub fn half_row_jobs(params: &BufferParams, dest: &Destination) -> Vec<RowJob> {
    let pass_stride = params.pass_stride as i64;
    let row_stride = (params.stride as i64) * pass_stride;
    let window_data = (params.window_x as i64) * pass_stride
        + (params.window_y as i64) * row_stride;
    let dest_stride = if dest.stride != 0 { dest.stride } else { params.window_width };
    (0..params.window_height.max(0)).map(|y| RowJob {
        y,
        buffer_offset: (window_data + (y as i64) * row_stride).max(0) as usize,
        dest_offset: dest.offset + (y as usize) * (dest_stride.max(0) as usize),
        width: params.window_width,
        pass_stride,
        pixel_stride: 1, // half4 pixels
    }).collect()
}

#[derive(Clone, Debug, Default)]
pub struct PassAccessorCpu {
    pub launches: Vec<String>,
}
impl PassAccessorCpu {
    pub fn new() -> Self { Self::default() }

    /// Run one pass accessor: float kernel when a float destination is
    /// present, half kernel when a half-rgba destination is present.
    /// `run_row` stands in for the per-row kernel invocation.
    pub fn get_pass(&mut self, pass: &str, params: &BufferParams,
                    dest: &Destination,
                    run_row: &mut dyn FnMut(&str, &RowJob)) {
        if dest.has_float {
            let kernel = float_kernel(pass);
            for job in float_row_jobs(params, dest) {
                self.launches.push(kernel.clone());
                run_row(&kernel, &job);
            }
        }
        if dest.has_half_rgba {
            let kernel = half_kernel(pass);
            for job in half_row_jobs(params, dest) {
                self.launches.push(kernel.clone());
                run_row(&kernel, &job);
            }
        }
    }
    // Named accessors mirroring the macro-generated methods.
    pub fn get_pass_depth(&mut self, p: &BufferParams, d: &Destination,
                          r: &mut dyn FnMut(&str, &RowJob)) {
        self.get_pass("depth", p, d, r);
    }
    pub fn get_pass_combined(&mut self, p: &BufferParams, d: &Destination,
                             r: &mut dyn FnMut(&str, &RowJob)) {
        self.get_pass("combined", p, d, r);
    }
    pub fn get_pass_light_path(&mut self, p: &BufferParams, d: &Destination,
                               r: &mut dyn FnMut(&str, &RowJob)) {
        self.get_pass("light_path", p, d, r);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn params() -> BufferParams {
        BufferParams { window_x: 2, window_y: 1, window_width: 4,
                       window_height: 2, stride: 8, pass_stride: 16 }
    }
    #[test]
    fn row_offsets() {
        let dest = Destination { num_components: 4, pixel_stride: 0, offset: 0,
                                 pixel_offset: 0, stride: 0,
                                 has_float: true, has_half_rgba: false };
        let jobs = float_row_jobs(&params(), &dest);
        assert_eq!(jobs.len(), 2);
        // window origin: 2*16 + 1*8*16 = 160
        assert_eq!(jobs[0].buffer_offset, 160);
        assert_eq!(jobs[1].buffer_offset, 160 + 128);
        assert_eq!(jobs[1].dest_offset, 16); // one packed row of 4 RGBA
        let half_dest = Destination { stride: 6, has_float: false,
                                      has_half_rgba: true, ..dest };
        let jobs = half_row_jobs(&params(), &half_dest);
        assert_eq!(jobs[1].dest_offset, 6);
    }
    #[test]
    fn accessor_dispatch_both_destinations() {
        let mut cpu = PassAccessorCpu::new();
        let dest = Destination { num_components: 4, pixel_stride: 0, offset: 0,
                                 pixel_offset: 0, stride: 0,
                                 has_float: true, has_half_rgba: true };
        let mut rows = 0;
        cpu.get_pass_combined(&params(), &dest, &mut |_, _| rows += 1);
        assert_eq!(rows, 4); // 2 rows x 2 kernels
        assert!(cpu.launches.iter().any(|l| l == "film_convert_combined"));
        assert!(cpu.launches.iter().any(|l| l == "film_convert_half_rgba_combined"));
        assert_eq!(all_passes().len(), 14);
    }
}
