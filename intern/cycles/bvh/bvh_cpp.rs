//! BVH layout naming, best-layout selection and backend factory dispatch.
//! Own-word mirror; concrete backends are represented by a kind tag plus
//! the parameters/geometry/object counts they were created with.
pub const ORIGINAL_PATH: &str = "intern/cycles/bvh/bvh.cpp";
pub const ORIGINAL_LINES: u32 = 150;
pub const STATUS: &str = "written";

/// Layouts are single bits so they can be masked together; ordering is by
/// width/preference, which the fallback selection relies on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u32)]
pub enum BvhLayout {
    #[default] None = 0,
    Bvh2 = 1 << 0, Embree = 1 << 1, Optix = 1 << 2, Metal = 1 << 3,
    Hiprt = 1 << 4, EmbreeGpu = 1 << 5,
    MultiOptix = 1 << 6, MultiMetal = 1 << 7, MultiHiprt = 1 << 8,
    MultiEmbreeGpu = 1 << 9, MultiOptixEmbree = 1 << 10,
    MultiMetalEmbree = 1 << 11, MultiHiprtEmbree = 1 << 12,
    MultiEmbreeGpuEmbree = 1 << 13,
    All = (1 << 14) - 1,
}
pub type BvhLayoutMask = u32;
impl BvhLayout {
    pub fn mask(self) -> BvhLayoutMask { self as u32 }
    pub fn from_bit(bit: u32) -> Option<Self> {
        Some(match 1u32.checked_shl(bit)? {
            1 => Self::Bvh2, 2 => Self::Embree, 4 => Self::Optix, 8 => Self::Metal,
            16 => Self::Hiprt, 32 => Self::EmbreeGpu, 64 => Self::MultiOptix,
            128 => Self::MultiMetal, 256 => Self::MultiHiprt, 512 => Self::MultiEmbreeGpu,
            1024 => Self::MultiOptixEmbree, 2048 => Self::MultiMetalEmbree,
            4096 => Self::MultiHiprtEmbree, 8192 => Self::MultiEmbreeGpuEmbree,
            _ => return None,
        })
    }
    pub fn is_multi(self) -> bool {
        matches!(self, Self::MultiOptix | Self::MultiMetal | Self::MultiHiprt
            | Self::MultiEmbreeGpu | Self::MultiOptixEmbree | Self::MultiMetalEmbree
            | Self::MultiHiprtEmbree | Self::MultiEmbreeGpuEmbree)
    }
}
pub fn bvh_layout_name(layout: BvhLayout) -> &'static str {
    match layout {
        BvhLayout::None => "NONE", BvhLayout::Bvh2 => "BVH2",
        BvhLayout::Embree => "EMBREE", BvhLayout::Optix => "OPTIX",
        BvhLayout::Metal => "METAL", BvhLayout::Hiprt => "HIPRT",
        BvhLayout::EmbreeGpu => "EMBREEGPU", BvhLayout::All => "ALL",
        m if m.is_multi() => "MULTI",
        _ => "",
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BvhParams {
    pub bvh_layout: BvhLayout,
    pub use_spatial_split: bool,
    pub use_unaligned_nodes: bool,
    pub max_leaf_size: usize,
}
impl BvhParams {
    /// Pick the requested layout when supported; otherwise the widest
    /// supported layout narrower than the request, or simply the widest
    /// supported one when none is narrower.
    pub fn best_bvh_layout(requested: BvhLayout, supported: BvhLayoutMask) -> BvhLayout {
        let req = requested.mask();
        if supported & req != 0 { return requested; }
        let mut allowed = supported & req.wrapping_sub(1);
        if allowed == 0 { allowed = supported; }
        // Highest set bit = widest allowed layout.
        let bit = 31 - allowed.leading_zeros();
        BvhLayout::from_bit(bit).unwrap_or(BvhLayout::None)
    }
}

/// Which backend a created BVH runs on, and whether it needs the device.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BvhBackend { Bvh2, Embree, Optix, Metal, Hiprt, Multi }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BackendSupport {
    pub embree: bool, pub optix: bool, pub metal: bool, pub hiprt: bool,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Bvh {
    pub params: BvhParams,
    pub backend: BvhBackend,
    pub num_geometry: usize,
    pub num_objects: usize,
    pub uses_device: bool,
}
impl Bvh {
    pub fn new(params: BvhParams, backend: BvhBackend, num_geometry: usize,
               num_objects: usize, uses_device: bool) -> Self {
        Self { params, backend, num_geometry, num_objects, uses_device }
    }
    /// Factory: multi layouts always exist; vendor layouts only when the
    /// corresponding support was compiled in; none/all are invalid here.
    pub fn create(params: BvhParams, num_geometry: usize, num_objects: usize,
                  has_device: bool, support: BackendSupport) -> Option<Bvh> {
        let (backend, uses_device) = match params.bvh_layout {
            BvhLayout::Bvh2 => (BvhBackend::Bvh2, false),
            BvhLayout::Embree | BvhLayout::EmbreeGpu if support.embree =>
                (BvhBackend::Embree, false),
            BvhLayout::Optix if support.optix => (BvhBackend::Optix, has_device),
            BvhLayout::Metal if support.metal => (BvhBackend::Metal, has_device),
            BvhLayout::Hiprt if support.hiprt => (BvhBackend::Hiprt, has_device),
            m if m.is_multi() => (BvhBackend::Multi, false),
            _ => return None,
        };
        Some(Bvh::new(params, backend, num_geometry, num_objects, uses_device))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn names_and_multi() {
        assert_eq!(bvh_layout_name(BvhLayout::MultiOptixEmbree), "MULTI");
        assert_eq!(bvh_layout_name(BvhLayout::Bvh2), "BVH2");
    }
    #[test] fn best_layout_fallbacks() {
        let sup = BvhLayout::Bvh2.mask() | BvhLayout::Embree.mask();
        assert_eq!(BvhParams::best_bvh_layout(BvhLayout::Embree, sup), BvhLayout::Embree);
        assert_eq!(BvhParams::best_bvh_layout(BvhLayout::Optix, sup), BvhLayout::Embree);
        assert_eq!(BvhParams::best_bvh_layout(BvhLayout::Bvh2,
            BvhLayout::Metal.mask()), BvhLayout::Metal);
    }
    #[test] fn factory_gates_vendor_backends() {
        let p = BvhParams { bvh_layout: BvhLayout::Optix, ..Default::default() };
        assert!(Bvh::create(p, 1, 1, true, BackendSupport::default()).is_none());
        let s = BackendSupport { optix: true, ..Default::default() };
        assert_eq!(Bvh::create(p, 1, 1, true, s).unwrap().backend, BvhBackend::Optix);
    }
}
