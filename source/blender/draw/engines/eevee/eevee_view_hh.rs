// View types: shading, main, capture and lookdev views and their pass order.
//
// Own-word Rust mirror: shader/pass descriptors, binding and state
// tables, and CPU-side logic over plain stand-in types. No GPU calls
// are made here; a backend consumes these descriptions later.
// Written, not verified (write-only program: no build was run).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/eevee_view.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 201;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: view/pass structure mirrored as descriptors; GPU view objects are not created";

/// Render extent in pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Extent { pub width: u32, pub height: u32 }
impl Extent {
    pub fn new(width: u32, height: u32) -> Self { Self { width, height } }
    pub fn pixel_count(&self) -> u64 { self.width as u64 * self.height as u64 }
    pub fn is_empty(&self) -> bool { self.width == 0 || self.height == 0 }
    /// Grow by an overscan fraction on every side (for reprojection
    /// and filter support at the frame edges). Upstream Film sync
    /// adds a scalar pixel count to both axes:
    /// overscan_pixels = ceil(max(0, overscan) * reduce_max(extent))
    /// (Film::overscan_pixels_get), render_extent += overscan * 2.
    pub fn with_overscan(&self, fraction: f32) -> Self {
        let overscan_pixels =
            (fraction.max(0.0) * self.width.max(self.height) as f32).ceil() as u32;
        Self::new(self.width + overscan_pixels * 2,
                  self.height + overscan_pixels * 2)
    }
    pub fn halved(&self) -> Self {
        Self::new((self.width / 2).max(1), (self.height / 2).max(1))
    }
}

/// Passes a shading view submits, in order. The order is load
/// bearing: depth prepass before shading, transparents after opaque,
/// post effects last.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShadingPass {
    Shadow, Prepass, Deferred, Raytrace, ForwardTransparent,
    Volume, PostFx, Film,
}
pub const SHADING_PASS_ORDER: &[ShadingPass] = &[
    ShadingPass::Shadow, ShadingPass::Prepass, ShadingPass::Deferred,
    ShadingPass::Raytrace, ShadingPass::ForwardTransparent,
    ShadingPass::Volume, ShadingPass::PostFx, ShadingPass::Film,
];

/// Features that decide which passes a view actually runs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ViewFeatures {
    pub has_shadows: bool,
    pub has_transparent: bool,
    pub has_volume: bool,
    pub has_raytracing: bool,
    pub has_postfx: bool,
}
impl ViewFeatures {
    pub fn active_passes(&self) -> Vec<ShadingPass> {
        SHADING_PASS_ORDER.iter().copied().filter(|p| match p {
            ShadingPass::Shadow => self.has_shadows,
            ShadingPass::ForwardTransparent => self.has_transparent,
            ShadingPass::Volume => self.has_volume,
            ShadingPass::Raytrace => self.has_raytracing,
            ShadingPass::PostFx => self.has_postfx,
            _ => true,
        }).collect()
    }
}

/// A view that shades the scene into render buffers.
#[derive(Clone, Debug, Default)]
pub struct ShadingView {
    pub extent: Extent,
    pub features: ViewFeatures,
    pub sample_index: u32,
    pub sample_count: u32,
}
impl ShadingView {
    pub fn init(&mut self, extent: Extent) { self.extent = extent; }
    pub fn render_plan(&self) -> Vec<ShadingPass> {
        if self.extent.is_empty() { Vec::new() } else { self.features.active_passes() }
    }
    pub fn is_last_sample(&self) -> bool {
        self.sample_count == 0 || self.sample_index + 1 >= self.sample_count
    }
}

/// The primary camera view.
#[derive(Clone, Debug, Default)]
pub struct MainView {
    pub shading: ShadingView,
    pub overscan: f32,
    pub is_panoramic: bool,
}
impl MainView {
    /// Panoramic cameras get no overscan: their projection already
    /// covers the full sphere and overscan would distort the seam.
    pub fn effective_overscan(&self) -> f32 {
        if self.is_panoramic { 0.0 } else { self.overscan }
    }
    pub fn render_extent(&self) -> Extent {
        self.shading.extent.with_overscan(self.effective_overscan())
    }
}

/// Off-screen view used to capture the world / probes into textures.
#[derive(Clone, Debug, Default)]
pub struct CaptureView {
    pub shading: ShadingView,
    pub face_count: u32,
}
impl CaptureView {
    pub fn world_plan(&self) -> Vec<&'static str> { vec!["world_capture"] }
    pub fn probe_plan(&self) -> Vec<&'static str> {
        (0..self.face_count).map(|_| "probe_face_capture").collect()
    }
}

/// Material-preview view with studio lighting instead of scene world.
#[derive(Clone, Debug, Default)]
pub struct LookdevView {
    pub shading: ShadingView,
    pub background_opacity: f32,
    pub background_blur: f32,
    pub use_scene_world: bool,
}
impl LookdevView {
    pub fn background_visible(&self) -> bool { self.background_opacity > 0.0 }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pass_order_and_filtering() {
        let f = ViewFeatures { has_shadows: true, ..ViewFeatures::default() };
        let passes = f.active_passes();
        assert_eq!(passes.first(), Some(&ShadingPass::Shadow));
        assert!(!passes.contains(&ShadingPass::Volume));
        assert_eq!(passes.last(), Some(&ShadingPass::Film));
    }
    #[test]
    fn panoramic_disables_overscan() {
        let mut v = MainView { overscan: 0.1, is_panoramic: true, ..MainView::default() };
        v.shading.extent = Extent::new(100, 100);
        assert_eq!(v.render_extent(), Extent::new(100, 100));
        v.is_panoramic = false;
        assert_eq!(v.render_extent(), Extent::new(120, 120));
        // Scalar overscan from the larger axis: ceil(0.1 * 100) = 10
        // pixels per side on both axes, not 10% of each axis.
        v.shading.extent = Extent::new(100, 50);
        assert_eq!(v.render_extent(), Extent::new(120, 70));
    }
}
