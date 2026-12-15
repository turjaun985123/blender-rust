//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_curves.h`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! `Curves` ID-level API: creation, required-attribute queries,
/// material remapping and eval-copy / batch-cache dirty tagging.
/// Omission: depsgraph and GPU batch cache internals.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_curves.h";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 50;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CurvesAttribute {
    Position, Radius, Cyclic, CurveType, Resolution, Tilt, NormalMode,
    HandleTypeLeft, HandleTypeRight, HandlePositionLeft, HandlePositionRight,
    NurbsOrder, NurbsKnotsMode, MaterialIndex, Id, SurfaceUv,
}
impl CurvesAttribute {
    pub fn name(&self) -> &'static str {
        match self {
            Self::Position => "position", Self::Radius => "radius",
            Self::Cyclic => "cyclic", Self::CurveType => "curve_type",
            Self::Resolution => "resolution", Self::Tilt => "tilt",
            Self::NormalMode => "normal_mode",
            Self::HandleTypeLeft => "handle_type_left",
            Self::HandleTypeRight => "handle_type_right",
            Self::HandlePositionLeft => "handle_position_left",
            Self::HandlePositionRight => "handle_position_right",
            Self::NurbsOrder => "nurbs_order",
            Self::NurbsKnotsMode => "nurbs_knots_mode",
            Self::MaterialIndex => "material_index", Self::Id => "id",
            Self::SurfaceUv => "surface_uv_coordinate",
        }
    }
    pub fn from_name(name: &str) -> Option<Self> {
        use CurvesAttribute::*;
        [Position, Radius, Cyclic, CurveType, Resolution, Tilt, NormalMode,
         HandleTypeLeft, HandleTypeRight, HandlePositionLeft,
         HandlePositionRight, NurbsOrder, NurbsKnotsMode, MaterialIndex,
         Id, SurfaceUv].into_iter().find(|a| a.name() == name)
    }
    /// Attributes every Curves data-block must be able to provide.
    pub fn is_required(&self) -> bool {
        matches!(self, Self::Position | Self::Cyclic | Self::CurveType)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Curves {
    pub name: String,
    pub points_num: usize,
    pub curves_num: usize,
    pub material_indices: Vec<i32>,
    pub attributes: Vec<String>,
    pub batch_cache_dirty: bool,
    pub is_eval_copy: bool,
}
impl Curves {
    pub fn add(name: &str) -> Self {
        Self { name: name.into(), points_num: 0, curves_num: 0,
               material_indices: vec![0],
               attributes: vec!["position".into(), "cyclic".into(), "curve_type".into()],
               batch_cache_dirty: true, is_eval_copy: false }
    }
    pub fn attribute_required(&self, name: &str) -> bool {
        CurvesAttribute::from_name(name).map_or(false, |a| a.is_required())
            || self.attributes.iter().any(|a| a == name)
    }
    pub fn material_remap(&mut self, remap: &[i32]) {
        for index in &mut self.material_indices {
            if let Some(new) = remap.get(*index as usize) { *index = *new; }
        }
        self.batch_cache_dirty_tag();
    }
    pub fn copy_for_eval(&self) -> Self {
        Self { is_eval_copy: true, batch_cache_dirty: true, ..self.clone() }
    }
    pub fn data_update(&mut self, points_num: usize, curves_num: usize) {
        self.points_num = points_num;
        self.curves_num = curves_num;
        self.batch_cache_dirty_tag();
    }
    pub fn batch_cache_dirty_tag(&mut self) { self.batch_cache_dirty = true; }
    pub fn batch_cache_free(&mut self) { self.batch_cache_dirty = false; }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn curves_id() {
        let mut c = Curves::add("Hair");
        assert!(c.attribute_required("position"));
        assert!(!c.attribute_required("radius"));
        c.material_indices = vec![0, 1];
        c.material_remap(&[5, 6]);
        assert_eq!(c.material_indices, vec![5, 6]);
        assert!(c.copy_for_eval().is_eval_copy);
    }
}
