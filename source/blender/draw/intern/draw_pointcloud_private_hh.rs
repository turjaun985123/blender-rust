//! Rust port of the point-cloud draw-cache accessor declarations.

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/draw_pointcloud_private.hh";
pub const ORIGINAL_LINES: u32 = 31;
pub const STATUS: &str = "written";

/// Point-cloud flavor. Gaussian splats are a subtype forwarded to
/// their own setup path.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PointCloudType {
    #[default]
    Points,
    GSplat,
}

/// Stand-in point cloud: identity, flavor, and point count are what
/// the draw setup branches on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PointCloud {
    pub id: u64,
    pub cloud_type: PointCloudType,
    pub totpoint: i32,
}

impl PointCloud {
    pub fn is_empty(&self) -> bool {
        self.totpoint == 0
    }
}

/// Stand-in vertex buffer handle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VertBuf {
    pub id: u64,
    pub vertex_len: u32,
}

/// Stand-in draw batch handle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Batch {
    pub id: u64,
    pub has_elements: bool,
}

/// One material attribute the shader wants bound.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GpuMaterialAttribute {
    pub name: String,
}

/// Stand-in GPU material: just its attribute list.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GpuMaterial {
    pub attributes: Vec<GpuMaterialAttribute>,
}

/// Cache accessors the point-cloud setup uses. Implemented by the
/// cache owner; declared here as a trait so the setup logic can be
/// written against plain records.
pub trait PointCloudCache {
    fn position_and_radius_get(&mut self, pointcloud: &PointCloud) -> Option<VertBuf>;
    fn surface_shaded_get(
        &mut self,
        pointcloud: &PointCloud,
        materials: &[Option<GpuMaterial>],
    ) -> Vec<Option<Batch>>;
    fn surface_get(&mut self, pointcloud: &PointCloud) -> Option<Batch>;
    fn evaluated_attribute(
        &mut self,
        pointcloud: &PointCloud,
        name: &str,
    ) -> Option<VertBuf>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_cloud_detection() {
        let cloud = PointCloud { id: 1, cloud_type: PointCloudType::Points, totpoint: 0 };
        assert!(cloud.is_empty());
        let cloud = PointCloud { totpoint: 5, ..cloud };
        assert!(!cloud.is_empty());
    }
}
