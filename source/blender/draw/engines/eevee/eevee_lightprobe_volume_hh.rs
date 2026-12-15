//! Rust mirror of `source/blender/draw/engines/eevee/eevee_lightprobe_volume.hh` (Eevee draw engine).
//!
//! CPU-mirror conversion: descriptors, tables and host-side logic over
//! stand-in types. No GPU objects are created here; where the original
//! dispatches GPU work, this file records the pass/resource descriptor
//! and the CPU-side state transitions around it.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/eevee_lightprobe_volume.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 279;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: GPU bake passes, surfel buffers and atlas textures omitted; bake/module descriptors, raster bases and state logic mirrored";

pub const IRRADIANCE_GRID_MAX: usize = 64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BufferDesc { pub name: &'static str, pub capacity: usize }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TextureDesc { pub name: &'static str }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PassDesc { pub name: &'static str }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ViewDesc { pub name: &'static str }

/// Signed Cartesian axes used by the three surfel raster views.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AxisSigned { XPos, XNeg, YPos, YNeg, ZPos, ZNeg }
impl AxisSigned {
    pub fn vector(self) -> [f32; 3] {
        match self {
            Self::XPos => [1.0, 0.0, 0.0], Self::XNeg => [-1.0, 0.0, 0.0],
            Self::YPos => [0.0, 1.0, 0.0], Self::YNeg => [0.0, -1.0, 0.0],
            Self::ZPos => [0.0, 0.0, 1.0], Self::ZNeg => [0.0, 0.0, -1.0],
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CartesianBasis { pub axes: [AxisSigned; 3] }

#[derive(Debug, Clone)]
pub struct IrradianceBake {
    pub surfels_buf: BufferDesc,
    pub capture_info_buf: BufferDesc,
    pub surfel_light_eval_ps: PassDesc,
    pub surfel_ray_build_ps: PassDesc,
    pub surfel_cluster_build_ps: PassDesc,
    pub surfel_light_propagate_ps: PassDesc,
    pub irradiance_capture_ps: PassDesc,
    pub irradiance_offset_ps: PassDesc,
    pub irradiance_bounds_ps: PassDesc,
    pub basis_x: CartesianBasis,
    pub basis_y: CartesianBasis,
    pub basis_z: CartesianBasis,
    pub view_x: ViewDesc, pub view_y: ViewDesc, pub view_z: ViewDesc,
    pub list_info_buf: BufferDesc,
    pub ray_view: ViewDesc,
    pub irradiance_l0_tx: TextureDesc,
    pub irradiance_l1_a_tx: TextureDesc,
    pub irradiance_l1_b_tx: TextureDesc,
    pub irradiance_l1_c_tx: TextureDesc,
    pub virtual_offset_tx: TextureDesc,
    pub cluster_list_tx: TextureDesc,
    pub validity_tx: TextureDesc,
    pub sample_index: u32,
    pub sample_total: u32,
    stop: bool,
}
impl Default for IrradianceBake {
    fn default() -> Self {
        use AxisSigned::*;
        let ps = |name| PassDesc { name };
        let tx = |name| TextureDesc { name };
        Self {
            surfels_buf: BufferDesc { name: "surfels_buf", capacity: 64 },
            capture_info_buf: BufferDesc { name: "capture_info_buf", capacity: 1 },
            surfel_light_eval_ps: ps("LightEval"),
            surfel_ray_build_ps: ps("RayBuild"),
            surfel_cluster_build_ps: ps("RayBuild"),
            surfel_light_propagate_ps: ps("LightPropagate"),
            irradiance_capture_ps: ps("IrradianceCapture"),
            irradiance_offset_ps: ps("IrradianceOffset"),
            irradiance_bounds_ps: ps("IrradianceBounds"),
            basis_x: CartesianBasis { axes: [ZPos, YPos, XNeg] },
            basis_y: CartesianBasis { axes: [XPos, ZPos, YNeg] },
            basis_z: CartesianBasis { axes: [YPos, XPos, ZNeg] },
            view_x: ViewDesc { name: "BakingViewX" },
            view_y: ViewDesc { name: "BakingViewY" },
            view_z: ViewDesc { name: "BakingViewZ" },
            list_info_buf: BufferDesc { name: "list_info_buf_", capacity: 1 },
            ray_view: ViewDesc { name: "RayProjectionView" },
            irradiance_l0_tx: tx("irradiance_L0_tx_"),
            irradiance_l1_a_tx: tx("irradiance_L1_a_tx_"),
            irradiance_l1_b_tx: tx("irradiance_L1_b_tx_"),
            irradiance_l1_c_tx: tx("irradiance_L1_c_tx_"),
            virtual_offset_tx: tx("virtual_offset_tx_"),
            cluster_list_tx: tx("cluster_list_tx_"),
            validity_tx: tx("validity_tx_"),
            sample_index: 0, sample_total: 1, stop: false,
        }
    }
}
impl IrradianceBake {
    pub fn init(&mut self, sample_total: u32) {
        self.sample_total = sample_total.max(1);
        self.sample_index = 0;
        self.stop = false;
    }
    pub fn should_break(&self) -> bool { self.stop }
    pub fn request_stop(&mut self) { self.stop = true; }
    pub fn progress(&self) -> f32 {
        self.sample_index as f32 / self.sample_total as f32
    }
    /// Ordered bake stages for one sample.
    pub fn stage_names(&self) -> [&'static str; 7] {
        [self.surfel_light_eval_ps.name, self.surfel_ray_build_ps.name,
         self.surfel_cluster_build_ps.name, self.surfel_light_propagate_ps.name,
         self.irradiance_capture_ps.name, self.irradiance_offset_ps.name,
         self.irradiance_bounds_ps.name]
    }
}

#[derive(Debug, Clone)]
pub struct VolumeProbeModule {
    pub bake: IrradianceBake,
    pub irradiance_atlas_tx: TextureDesc,
    pub grids_infos_buf: BufferDesc,
    pub bricks_infos_buf: BufferDesc,
    pub grid_upload_ps: PassDesc,
    pub debug_ps: PassDesc,
    pub display_grids_ps: PassDesc,
    pub grid_count: usize,
    pub brick_count: usize,
    pub atlas_extent: [u32; 2],
}
impl Default for VolumeProbeModule {
    fn default() -> Self {
        Self {
            bake: IrradianceBake::default(),
            irradiance_atlas_tx: TextureDesc { name: "irradiance_atlas_tx_" },
            grids_infos_buf: BufferDesc { name: "grids_infos_buf_",
                                          capacity: IRRADIANCE_GRID_MAX },
            bricks_infos_buf: BufferDesc { name: "bricks_infos_buf_", capacity: 16 },
            grid_upload_ps: PassDesc { name: "VolumeProbeModule.Upload" },
            debug_ps: PassDesc { name: "VolumeProbeModule.Debug" },
            display_grids_ps: PassDesc { name: "VolumeProbeModule.Display Grids" },
            grid_count: 0, brick_count: 0, atlas_extent: [0, 0],
        }
    }
}
impl VolumeProbeModule {
    pub fn init(&mut self) { self.grid_count = 0; self.brick_count = 0; }
    pub fn sync(&mut self, grid_count: usize, brick_count: usize) {
        self.grid_count = grid_count.min(IRRADIANCE_GRID_MAX);
        self.brick_count = brick_count;
        self.bricks_infos_buf.capacity = brick_count.next_power_of_two().max(16);
    }
    pub fn bind_resources(&self) -> [&'static str; 3] {
        [self.grids_infos_buf.name, self.bricks_infos_buf.name,
         self.irradiance_atlas_tx.name]
    }
    pub fn viewport_draw(&self) -> bool { self.grid_count > 0 }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bases_are_orthonormal() {
        let b = IrradianceBake::default();
        for basis in [b.basis_x, b.basis_y, b.basis_z] {
            let v: Vec<[f32; 3]> = basis.axes.iter().map(|a| a.vector()).collect();
            for i in 0..3 { for j in 0..3 {
                let d = v[i][0]*v[j][0] + v[i][1]*v[j][1] + v[i][2]*v[j][2];
                assert_eq!(d, if i == j { 1.0 } else { 0.0 });
            } }
        }
        assert_eq!(b.stage_names().len(), 7);
    }
}
