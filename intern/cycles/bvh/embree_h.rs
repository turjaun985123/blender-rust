//! Rust port of `intern/cycles/bvh/embree.h` (own-word reimplementation over stand-ins).
pub const ORIGINAL_PATH: &str = "intern/cycles/bvh/embree.h";
pub const ORIGINAL_LINES: u32 = 66;
pub const STATUS: &str = "written";

/// Geometry flavour handed to the Embree scene builder.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EmbreeGeometryKind {
    Triangles,
    Curves,
    Points,
    GaussianSplats,
    Instance,
}

/// Embree build quality selection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RtcBuildQuality {
    Low,
    Medium,
    High,
}

/// One recorded backend action, in place of a native RTC call.
#[derive(Clone, Debug, PartialEq)]
pub enum EmbreeAction {
    Build { quality: RtcBuildQuality, compact: bool },
    Refit,
    AddObject { object: u32, index: i32, kind: EmbreeGeometryKind },
    SetVertexBuffer { geometry: u32, update: bool },
    OffloadScenesToGpu { scene_count: usize },
    ReleaseScene,
}

/// Error codes surfaced through the Embree error callback / queries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RtcError {
    None,
    Unknown,
    InvalidArgument,
    InvalidOperation,
    OutOfMemory,
    UnsupportedCpu,
    Cancelled,
}

pub fn rtc_error_string(error: RtcError) -> &'static str {
    match error {
        RtcError::None => "no error",
        RtcError::Unknown => "unknown error",
        RtcError::InvalidArgument => "invalid argument",
        RtcError::InvalidOperation => "invalid operation",
        RtcError::OutOfMemory => "out of memory",
        RtcError::UnsupportedCpu => "unsupported CPU",
        RtcError::Cancelled => "cancelled",
    }
}

/// Declaration-side state of the Embree BVH: scene/device handles are
/// opaque ids here; build/refit/add_* record actions.
#[derive(Clone, Debug, PartialEq)]
pub struct BvhEmbree {
    pub top_level: bool,
    pub scene: Option<u64>,
    pub rtc_device: Option<u64>,
    pub rtc_device_is_sycl: bool,
    pub build_quality: RtcBuildQuality,
    pub use_compact_structure: bool,
    pub actions: Vec<EmbreeAction>,
}

impl BvhEmbree {
    pub fn new(top_level: bool, use_compact_structure: bool) -> Self {
        Self {
            top_level,
            scene: None,
            rtc_device: None,
            rtc_device_is_sycl: false,
            build_quality: RtcBuildQuality::Medium,
            use_compact_structure,
            actions: Vec::new(),
        }
    }
    pub fn build(&mut self, rtc_device: u64, rtc_device_is_sycl: bool) {
        self.rtc_device = Some(rtc_device);
        self.rtc_device_is_sycl = rtc_device_is_sycl;
        self.scene = Some(rtc_device.wrapping_add(1));
        self.actions.push(EmbreeAction::Build {
            quality: self.build_quality,
            compact: self.use_compact_structure,
        });
    }
    pub fn refit(&mut self) {
        self.actions.push(EmbreeAction::Refit);
    }
    pub fn add_object(&mut self, object: u32, index: i32, kind: EmbreeGeometryKind) {
        self.actions.push(EmbreeAction::AddObject { object, index, kind });
    }
    pub fn add_instance(&mut self, object: u32, index: i32) {
        self.add_object(object, index, EmbreeGeometryKind::Instance);
    }
    pub fn add_triangles(&mut self, object: u32, index: i32) {
        self.add_object(object, index, EmbreeGeometryKind::Triangles);
    }
    pub fn add_curves(&mut self, object: u32, index: i32) {
        self.add_object(object, index, EmbreeGeometryKind::Curves);
    }
    pub fn add_points(&mut self, object: u32, index: i32) {
        self.add_object(object, index, EmbreeGeometryKind::Points);
    }
    pub fn add_gsplats(&mut self, object: u32, index: i32) {
        self.add_object(object, index, EmbreeGeometryKind::GaussianSplats);
    }
    pub fn set_vertex_buffer(&mut self, geometry: u32, update: bool) {
        self.actions.push(EmbreeAction::SetVertexBuffer { geometry, update });
    }
    /// GPU offload exists only for a narrow Embree version window; the
    /// caller passes whether that window applies.
    pub fn offload_scenes_to_gpu(&mut self, scenes: usize, version_supports: bool) -> RtcError {
        if !version_supports {
            return RtcError::InvalidOperation;
        }
        self.actions.push(EmbreeAction::OffloadScenesToGpu { scene_count: scenes });
        RtcError::None
    }
    pub fn release(&mut self) {
        self.scene = None;
        self.actions.push(EmbreeAction::ReleaseScene);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn build_add_refit_release() {
        let mut b = BvhEmbree::new(true, true);
        b.build(10, false);
        assert!(b.scene.is_some());
        b.add_triangles(1, 0);
        b.add_instance(2, 1);
        b.refit();
        assert_eq!(b.offload_scenes_to_gpu(2, false), RtcError::InvalidOperation);
        assert_eq!(b.offload_scenes_to_gpu(2, true), RtcError::None);
        b.release();
        assert!(b.scene.is_none());
        assert_eq!(rtc_error_string(RtcError::Cancelled), "cancelled");
    }
}
