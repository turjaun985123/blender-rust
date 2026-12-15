//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_customdata.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! `CustomData`: the layered attribute container behind meshes — typed
//! named layers with flags, active/render color layers, masks, copying,
//! interpolation between elements and domain conversion helpers.
/// Omissions: BMesh loop/vert storage integration, blend IO, external
/// file layers and the C++ type registry (values are a typed enum).
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_customdata.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 717;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum CustomDataType {
    MVert = 0, MSticky = 1, MDeformVert = 2, MEdge = 3, MFace = 4,
    MTexPoly = 15, MLoopUv = 16, PropByteColor = 17, Tangent = 18,
    MPoly = 25, MLoop = 26, ShapeKey = 28, BWeight = 29, Crease = 30,
    PaintMask = 34, GridPaintMask = 35, FreestyleEdge = 37,
    FreestyleFace = 38, CustomLoopNormal = 41, SculptFaceSets = 42,
    PropFloat = 10, PropInt32 = 11, PropString = 12, PropColor = 47,
    PropBool = 50, PropQuaternion = 52, OrigIndex = 7, Normal = 8,
    Orco = 14,
}
impl CustomDataType {
    pub fn is_color(&self) -> bool {
        matches!(self, Self::PropByteColor | Self::PropColor)
    }
    pub fn is_uv(&self) -> bool { matches!(self, Self::MLoopUv) }
    pub fn default_name(&self) -> &'static str {
        match self {
            Self::MLoopUv => "UVMap",
            Self::PropByteColor | Self::PropColor => "Color",
            Self::PaintMask => "paint_mask",
            Self::SculptFaceSets => ".sculpt_face_set",
            Self::Crease => "crease_edge",
            Self::BWeight => "bevel_weight_edge",
            _ => "",
        }
    }
}
pub mod cd_flag {
    pub const NOCOPY: i32 = 1 << 0;
    pub const UNUSED: i32 = 1 << 1;
    pub const TEMPORARY: i32 = (1 << 2) | NOCOPY;
    pub const EXTERNAL: i32 = 1 << 3;
    pub const IN_MEMORY: i32 = 1 << 4;
    pub const COLOR_ACTIVE: i32 = 1 << 5;
    pub const COLOR_RENDER: i32 = 1 << 6;
    pub const RUNTIME_NOINTERP: i32 = 1 << 7;
}

#[derive(Clone, Debug, PartialEq)]
pub enum LayerData {
    Float(Vec<f32>),
    Int(Vec<i32>),
    Bool(Vec<bool>),
    Vec2(Vec<[f32; 2]>),
    Vec3(Vec<[f32; 3]>),
    Color(Vec<[f32; 4]>),
    ByteColor(Vec<[u8; 4]>),
    String(Vec<String>),
    Bytes(Vec<u8>),
}
impl LayerData {
    pub fn len(&self) -> usize {
        match self {
            Self::Float(v) => v.len(), Self::Int(v) => v.len(),
            Self::Bool(v) => v.len(), Self::Vec2(v) => v.len(),
            Self::Vec3(v) => v.len(), Self::Color(v) => v.len(),
            Self::ByteColor(v) => v.len(), Self::String(v) => v.len(),
            Self::Bytes(v) => v.len(),
        }
    }
    pub fn is_empty(&self) -> bool { self.len() == 0 }
    pub fn resize(&mut self, n: usize) {
        match self {
            Self::Float(v) => v.resize(n, 0.0),
            Self::Int(v) => v.resize(n, 0),
            Self::Bool(v) => v.resize(n, false),
            Self::Vec2(v) => v.resize(n, [0.0; 2]),
            Self::Vec3(v) => v.resize(n, [0.0; 3]),
            Self::Color(v) => v.resize(n, [0.0; 4]),
            Self::ByteColor(v) => v.resize(n, [0; 4]),
            Self::String(v) => v.resize_with(n, String::new),
            Self::Bytes(v) => v.resize(n, 0),
        }
    }
    /// Weighted blend of two elements into `dst` (subdivision /
    /// interpolation of attribute values).
    pub fn interp(&mut self, dst: usize, src: &Self, a: usize, b: usize, t: f32) {
        macro_rules! blend {
            ($dst:expr, $src:expr) => {
                if let (Some(x), Some(y)) = ($src.get(a), $src.get(b)) {
                    if let Some(slot) = $dst.get_mut(dst) {
                        *slot = blend_value(*x, *y, t);
                    }
                }
            };
        }
        match (self, src) {
            (Self::Float(d), Self::Float(s)) => blend!(d, s),
            (Self::Vec2(d), Self::Vec2(s)) => blend!(d, s),
            (Self::Vec3(d), Self::Vec3(s)) => blend!(d, s),
            (Self::Color(d), Self::Color(s)) => blend!(d, s),
            (Self::Int(d), Self::Int(s)) => {
                if let Some(slot) = d.get_mut(dst) {
                    *slot = if t < 0.5 { s[a] } else { s[b] };
                }
            }
            _ => {}
        }
    }
}
trait BlendValue: Copy { fn blend(self, other: Self, t: f32) -> Self; }
impl BlendValue for f32 {
    fn blend(self, other: Self, t: f32) -> Self { self + (other - self) * t }
}
impl<const N: usize> BlendValue for [f32; N] {
    fn blend(self, other: Self, t: f32) -> Self {
        let mut out = self;
        for i in 0..N { out[i] = self[i] + (other[i] - self[i]) * t; }
        out
    }
}
fn blend_value<T: BlendValue>(a: T, b: T, t: f32) -> T { a.blend(b, t) }

#[derive(Clone, Debug, PartialEq)]
pub struct CustomDataLayer {
    pub layer_type: CustomDataType,
    pub name: String,
    pub flag: i32,
    pub data: LayerData,
}
impl CustomDataLayer {
    pub fn is_temporary(&self) -> bool { self.flag & cd_flag::TEMPORARY != 0 }
    pub fn is_active_color(&self) -> bool { self.flag & cd_flag::COLOR_ACTIVE != 0 }
    pub fn is_render_color(&self) -> bool { self.flag & cd_flag::COLOR_RENDER != 0 }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CustomData {
    pub layers: Vec<CustomDataLayer>,
    pub totelem: usize,
}
impl CustomData {
    pub fn new(totelem: usize) -> Self { Self { layers: Vec::new(), totelem } }
    pub fn layer_index(&self, layer_type: CustomDataType, name: Option<&str>) -> Option<usize> {
        self.layers.iter().position(|l| l.layer_type == layer_type
            && name.map_or(true, |n| l.name == n))
    }
    pub fn get(&self, layer_type: CustomDataType, name: Option<&str>)
        -> Option<&CustomDataLayer> {
        self.layer_index(layer_type, name).map(|i| &self.layers[i])
    }
    pub fn get_mut(&mut self, layer_type: CustomDataType, name: Option<&str>)
        -> Option<&mut CustomDataLayer> {
        let i = self.layer_index(layer_type, name)?;
        Some(&mut self.layers[i])
    }
    pub fn has_layer(&self, layer_type: CustomDataType) -> bool {
        self.layer_index(layer_type, None).is_some()
    }
    pub fn add_layer(&mut self, layer_type: CustomDataType, name: &str,
                     mut data: LayerData) -> usize {
        data.resize(self.totelem);
        let name = if name.is_empty() {
            self.unique_name(layer_type.default_name())
        } else { self.unique_name(name) };
        self.layers.push(CustomDataLayer { layer_type, name, flag: 0, data });
        self.layers.len() - 1
    }
    fn unique_name(&self, desired: &str) -> String {
        if desired.is_empty() { return String::new(); }
        if !self.layers.iter().any(|l| l.name == desired) { return desired.into(); }
        for i in 1.. { let cand = format!("{desired}.{i:03}");
            if !self.layers.iter().any(|l| l.name == cand) { return cand; } }
        unreachable!()
    }
    pub fn free_layer(&mut self, index: usize) -> bool {
        if index < self.layers.len() { self.layers.remove(index); true } else { false }
    }
    pub fn free_layers(&mut self, layer_type: CustomDataType) {
        self.layers.retain(|l| l.layer_type != layer_type);
    }
    pub fn rename_layer(&mut self, index: usize, name: &str) -> bool {
        if index >= self.layers.len() { return false; }
        let unique = self.unique_name(name);
        self.layers[index].name = unique;
        true
    }
    pub fn set_active_color(&mut self, index: usize) {
        for (i, l) in self.layers.iter_mut().enumerate() {
            if l.layer_type.is_color() {
                if i == index { l.flag |= cd_flag::COLOR_ACTIVE; }
                else { l.flag &= !cd_flag::COLOR_ACTIVE; }
            }
        }
    }
    pub fn active_color_index(&self) -> Option<usize> {
        self.layers.iter().position(|l| l.is_active_color())
            .or_else(|| self.layers.iter().position(|l| l.layer_type.is_color()))
    }
    pub fn render_color_index(&self) -> Option<usize> {
        self.layers.iter().position(|l| l.is_render_color())
            .or_else(|| self.active_color_index())
    }
    /// Copy layers selected by `mask` (types to include); NOCOPY and
    /// TEMPORARY layers are skipped unless `mask` forces them.
    pub fn copy(&self, mask: &[CustomDataType]) -> Self {
        Self {
            totelem: self.totelem,
            layers: self.layers.iter()
                .filter(|l| mask.contains(&l.layer_type)
                    && l.flag & cd_flag::NOCOPY == 0)
                .cloned().collect(),
        }
    }
    pub fn realloc(&mut self, totelem: usize) {
        self.totelem = totelem;
        for l in &mut self.layers { l.data.resize(totelem); }
    }
    pub fn clear(&mut self) { self.layers.clear(); self.totelem = 0; }
    /// Remove temporary layers (after modifier evaluation).
    pub fn free_temporary(&mut self) {
        self.layers.retain(|l| !l.is_temporary());
    }
}

/// `CustomData_MeshMasks`: which layer types each domain keeps.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CustomDataMeshMasks {
    pub vmask: Vec<CustomDataType>,
    pub emask: Vec<CustomDataType>,
    pub fmask: Vec<CustomDataType>,
    pub pmask: Vec<CustomDataType>,
    pub lmask: Vec<CustomDataType>,
}
impl CustomDataMeshMasks {
    pub fn add(&mut self, layer_type: CustomDataType) {
        for mask in [&mut self.vmask, &mut self.emask, &mut self.fmask,
                     &mut self.pmask, &mut self.lmask] {
            if !mask.contains(&layer_type) { mask.push(layer_type); }
        }
    }
}

/// Volume-grid type names for custom-data types (OpenVDB grids).
pub fn custom_data_type_to_volume_grid_type(layer_type: CustomDataType) -> Option<&'static str> {
    match layer_type {
        CustomDataType::PropFloat => Some("FloatGrid"),
        CustomDataType::PropBool => Some("BoolGrid"),
        CustomDataType::PropInt32 => Some("Int32Grid"),
        CustomDataType::PropColor => Some("Vec4SGrid"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn layers() {
        let mut cd = CustomData::new(3);
        let uv = cd.add_layer(CustomDataType::MLoopUv, "", LayerData::Vec2(vec![[0.0,0.0]; 3]));
        assert_eq!(cd.layers[uv].name, "UVMap");
        let col = cd.add_layer(CustomDataType::PropColor, "Color",
                               LayerData::Color(vec![[1.0,0.0,0.0,1.0]; 3]));
        cd.set_active_color(col);
        assert_eq!(cd.active_color_index(), Some(col));
        let copy = cd.copy(&[CustomDataType::MLoopUv]);
        assert_eq!(copy.layers.len(), 1);
        cd.realloc(5);
        assert_eq!(cd.layers[uv].data.len(), 5);
        let mut dst = LayerData::Float(vec![0.0]);
        dst.interp(0, &LayerData::Float(vec![0.0, 10.0]), 0, 1, 0.25);
        assert_eq!(dst, LayerData::Float(vec![2.5]));
    }
}
