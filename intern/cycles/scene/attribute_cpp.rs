//! Rust mirror of upstream `intern/cycles/scene/attribute.cpp`.

pub const ORIGINAL_PATH: &str = "intern/cycles/scene/attribute.cpp";
pub const ORIGINAL_LINES: u32 = 1360;
pub const STATUS: &str = "written-partial: implicit-sharing ownership and voxel ImageHandle storage as byte buffers";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum AttrKernelDataType { #[default] Float = 0, Float2 = 1, Float3 = 2, Float4 = 3,
    Uchar4 = 4, Normal = 5, Quaternion = 6, SphericalHarmonicsRest = 7 }
pub const ATTR_KERNEL_DATA_TYPE_NUM: i32 = 8;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum AttributePrimitive { #[default] Geometry = 0, Subd = 1 }
pub const ATTR_PRIM_TYPES: i32 = 2;
pub const ATTR_ELEMENT_NONE: u32 = 0;
pub const ATTR_ELEMENT_OBJECT: u32 = 1 << 0;
pub const ATTR_ELEMENT_MESH: u32 = 1 << 1;
pub const ATTR_ELEMENT_FACE: u32 = 1 << 2;
pub const ATTR_ELEMENT_VERTEX: u32 = 1 << 3;
pub const ATTR_ELEMENT_CORNER: u32 = 1 << 4;
pub const ATTR_ELEMENT_CURVE: u32 = 1 << 5;
pub const ATTR_ELEMENT_CURVE_KEY: u32 = 1 << 6;
pub const ATTR_ELEMENT_VOXEL: u32 = 1 << 7;
pub const ATTR_ELEMENT_IS_MOTION: u32 = 1 << 8;
pub const ATTR_ELEMENT_IS_NORMAL: u32 = 1 << 9;
pub const ATTR_ELEMENT_IS_BYTE: u32 = 1 << 10;
pub const ATTR_ELEMENT_VERTEX_NORMAL: u32 = ATTR_ELEMENT_VERTEX | ATTR_ELEMENT_IS_NORMAL;
pub const ATTR_ELEMENT_CORNER_BYTE: u32 = ATTR_ELEMENT_CORNER | ATTR_ELEMENT_IS_BYTE;
pub const ATTR_ELEMENT_CORNER_NORMAL: u32 = ATTR_ELEMENT_CORNER | ATTR_ELEMENT_IS_NORMAL;
pub const ATTR_ELEMENT_CURVE_KEY_NORMAL: u32 = ATTR_ELEMENT_CURVE_KEY | ATTR_ELEMENT_IS_NORMAL;
pub const ATTR_SUBDIVIDE_SMOOTH_FVAR: u32 = 1 << 0;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum AttributeStandard { #[default] None = 0, Position, Radius, VertexNormal, CornerNormal,
    Uv, UvTangent, UvTangentSign, UvTangentUndisplaced, UvTangentSignUndisplaced, VertexColor,
    Generated, GeneratedTransform, PositionUndeformed, PositionUndisplaced, NormalUndisplaced,
    Particle, CurveIntercept, CurveLength, CurveRandom, PointRandom, PtexFaceId, PtexUv,
    VolumeDensity, VolumeColor, VolumeFlame, VolumeHeat, VolumeTemperature, VolumeVelocity,
    VolumeVelocityX, VolumeVelocityY, VolumeVelocityZ, Pointiness, RandomPerIsland,
    ShadowTransparency, GsplatRadianceBase, GsplatRadianceSphericalHarmonicsRest,
    GsplatRadiance, GsplatRotation, GsplatScale }
pub const ATTR_STD_NUM: i32 = 40;
pub const ATTR_STD_NOT_FOUND: i32 = -0x7FFF_FFFF;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TypeDesc { #[default] Float, Color, Point, Vector, Normal, Matrix, Float2, Float4,
    Rgba, Quaternion, PackedSphericalHarmonicsRest }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AttributeBuffer { pub data: Vec<u8>, pub shared: bool }
#[derive(Clone, Debug, PartialEq)]
pub struct Attribute {
    pub name: String, pub std: AttributeStandard, pub ty: TypeDesc,
    pub center: AttributeBuffer, pub motion: Vec<AttributeBuffer>,
    pub size: usize, pub element: u32, pub flags: u32, pub modified: bool,
}
impl Attribute {
    pub fn has_motion(&self) -> bool { !self.motion.is_empty() }
    pub fn num_motion_steps(&self) -> usize {
        if self.has_motion() { self.motion.len() + 1 } else { 1 }
    }
    pub fn time_step_to_attr_step(&self, step: i32, num_time_steps: i32) -> i32 {
        let center = (num_time_steps - 1) / 2;
        if step == center { 0 } else if step < center { step + 1 } else { step }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GeometryCounts {
    pub num_vertices: usize, pub num_triangles: usize, pub num_corners: usize,
    pub num_curves: usize, pub num_curve_keys: usize, pub num_points: usize,
    pub motion_steps: u32, pub is_mesh: bool, pub is_hair: bool,
    pub is_pointcloud: bool, pub is_volume: bool,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AttributeRequest {
    pub name: String, pub std: AttributeStandard, pub ty: TypeDesc,
    pub desc_element: u32, pub desc_offset: i32,
}

pub const ATTRIBUTE_BUFFER_PADDING: usize = 16;
pub fn attribute_alloc_bytes(element_size: usize, size: usize) -> usize {
    element_size * size + ATTRIBUTE_BUFFER_PADDING
}
impl Attribute {
    pub fn new(name: &str, ty: TypeDesc, element: u32, size: usize) -> Self {
        let mut a = Self { name: name.to_string(), std: AttributeStandard::None, ty,
            center: AttributeBuffer::default(), motion: Vec::new(), size, element,
            flags: 0, modified: true };
        a.resize(size);
        a
    }
    pub fn from_shared(name: &str, ty: TypeDesc, element: u32, data: Vec<u8>, size: usize) -> Self {
        Self { name: name.to_string(), std: AttributeStandard::None, ty,
            center: AttributeBuffer { data, shared: true }, motion: Vec::new(), size,
            element, flags: 0, modified: true }
    }
    pub fn set(&mut self, name: &str, ty: TypeDesc, element: u32) {
        self.name = name.to_string(); self.ty = ty; self.element = element;
        self.std = Self::name_standard(name);
    }
    pub fn data_sizeof(&self) -> usize {
        if self.element & ATTR_ELEMENT_VOXEL != 0 { return 16; } // ImageHandle stand-in
        if self.element & ATTR_ELEMENT_IS_BYTE != 0 { return 4; }
        if self.element & ATTR_ELEMENT_IS_NORMAL != 0 { return 8; } // packed_normal
        match self.ty {
            TypeDesc::Float => 4, TypeDesc::Float2 => 8, TypeDesc::Matrix => 48,
            TypeDesc::Float4 | TypeDesc::Rgba | TypeDesc::Quaternion => 16,
            TypeDesc::PackedSphericalHarmonicsRest => 32,
            _ => 12,
        }
    }
    pub fn element_size(counts: &GeometryCounts, element: u32) -> usize {
        let base = element & !(ATTR_ELEMENT_IS_MOTION | ATTR_ELEMENT_IS_NORMAL | ATTR_ELEMENT_IS_BYTE);
        match base {
            ATTR_ELEMENT_OBJECT | ATTR_ELEMENT_MESH | ATTR_ELEMENT_VOXEL => 1,
            ATTR_ELEMENT_VERTEX => if counts.is_pointcloud { counts.num_points } else { counts.num_vertices },
            ATTR_ELEMENT_FACE => counts.num_triangles,
            ATTR_ELEMENT_CORNER => counts.num_corners,
            ATTR_ELEMENT_CURVE => counts.num_curves,
            ATTR_ELEMENT_CURVE_KEY => counts.num_curve_keys,
            _ => 0,
        }
    }
    pub fn buffer_size(&self, counts: &GeometryCounts) -> usize {
        Self::element_size(counts, self.element) * self.data_sizeof()
    }
    pub fn resize(&mut self, num_elements: usize) {
        let bytes = attribute_alloc_bytes(self.data_sizeof(), num_elements);
        let copy = self.center.data.len().min(bytes);
        let mut data = vec![0u8; bytes];
        data[..copy].copy_from_slice(&self.center.data[..copy]);
        self.center = AttributeBuffer { data, shared: false };
        for m in &mut self.motion {
            let copy = m.data.len().min(bytes);
            let mut d = vec![0u8; bytes];
            d[..copy].copy_from_slice(&m.data[..copy]);
            *m = AttributeBuffer { data: d, shared: false };
        }
        self.size = num_elements;
        self.modified = true;
    }
    pub fn resize_for_geometry(&mut self, counts: &GeometryCounts) {
        self.resize(Self::element_size(counts, self.element));
    }
    pub fn add_motion(&mut self, counts: &GeometryCounts) {
        if counts.motion_steps <= 1 { return; }
        let want = (counts.motion_steps - 1) as usize;
        let bytes = attribute_alloc_bytes(self.data_sizeof(), self.size);
        while self.motion.len() < want {
            self.motion.push(AttributeBuffer { data: vec![0u8; bytes], shared: false });
        }
        self.motion.truncate(want);
        self.modified = true;
    }
    pub fn remove_motion(&mut self) { self.motion.clear(); self.modified = true; }
    pub fn set_motion_step_shared(&mut self, step: usize, data: Vec<u8>, new_size: usize) {
        if step == 0 { self.center = AttributeBuffer { data, shared: true }; }
        else if let Some(m) = self.motion.get_mut(step - 1) {
            *m = AttributeBuffer { data, shared: true };
        }
        self.size = new_size;
        self.modified = true;
    }
    pub fn take_motion_from(&mut self, other: &mut Attribute) {
        self.motion = std::mem::take(&mut other.motion);
        self.modified = true;
        other.modified = true;
    }
    pub fn data(&self, step: usize) -> &[u8] {
        if step == 0 || !self.has_motion() { &self.center.data }
        else { self.motion.get(step - 1).map(|m| m.data.as_slice()).unwrap_or(&[]) }
    }
    pub fn data_at_time_step(&self, step: i32, num_time_steps: i32) -> &[u8] {
        self.data(self.time_step_to_attr_step(step, num_time_steps).max(0) as usize)
    }
    pub fn data_for_write(&mut self, step: usize) -> &mut [u8] {
        self.modified = true;
        let buf = if step == 0 || !self.has_motion() { &mut self.center }
                  else { &mut self.motion[step - 1] };
        if buf.shared { buf.data = buf.data.clone(); buf.shared = false; }
        &mut buf.data
    }
    pub fn set_data_from(&mut self, other: Attribute) {
        let same = self.ty == other.ty && self.element == other.element && self.size == other.size;
        self.center = other.center;
        self.motion = other.motion;
        self.flags = other.flags;
        if !same { self.ty = other.ty; self.element = other.element; self.size = other.size; }
        self.modified = true;
    }
    pub fn free_data(&mut self) {
        self.center = AttributeBuffer::default();
        self.motion.clear();
        self.size = 0;
    }
    pub fn same_storage(a: TypeDesc, b: TypeDesc) -> bool {
        a == b || (matches!(a, TypeDesc::Color | TypeDesc::Point | TypeDesc::Vector | TypeDesc::Normal)
                   && matches!(b, TypeDesc::Color | TypeDesc::Point | TypeDesc::Vector | TypeDesc::Normal))
    }
    pub fn zero_data(&self, dst: &mut [u8]) {
        for b in dst.iter_mut().take(self.data_sizeof()) { *b = 0; }
    }
    pub fn standard_name(std: AttributeStandard) -> &'static str {
        use AttributeStandard as S;
        match std {
            S::Position => "P", S::Radius => "radius",
            S::VertexNormal | S::CornerNormal => "N", S::Uv => "uv",
            S::Generated => "generated", S::GeneratedTransform => "generated_transform",
            S::UvTangent => "tangent", S::UvTangentSign => "tangent_sign",
            S::UvTangentUndisplaced => "undisplaced_tangent",
            S::UvTangentSignUndisplaced => "undisplaced_tangent_sign",
            S::VertexColor => "vertex_color", S::PositionUndeformed => "undeformed",
            S::PositionUndisplaced => "undisplaced", S::NormalUndisplaced => "undisplaced_N",
            S::Particle => "particle", S::CurveIntercept => "curve_intercept",
            S::CurveLength => "curve_length", S::CurveRandom => "curve_random",
            S::PointRandom => "point_random", S::PtexFaceId => "ptex_face_id",
            S::PtexUv => "ptex_uv", S::VolumeDensity => "density", S::VolumeColor => "color",
            S::VolumeFlame => "flame", S::VolumeHeat => "heat",
            S::VolumeTemperature => "temperature", S::VolumeVelocity => "velocity",
            S::VolumeVelocityX => "velocity_x", S::VolumeVelocityY => "velocity_y",
            S::VolumeVelocityZ => "velocity_z", S::Pointiness => "pointiness",
            S::RandomPerIsland => "random_per_island",
            S::ShadowTransparency => "shadow_transparency",
            S::GsplatRadianceBase => "radiance:base",
            S::GsplatRadianceSphericalHarmonicsRest => "radiance:sh",
            S::GsplatRadiance => "radiance", S::GsplatScale => "scale",
            S::GsplatRotation => "rotation", S::None => "",
        }
    }
    pub fn name_standard(name: &str) -> AttributeStandard {
        if name.is_empty() { return AttributeStandard::None; }
        // First match wins, mirroring the upstream linear scan (so "N" is vertex normal).
        for i in 0..ATTR_STD_NUM {
            let std = std_from_i32(i);
            if Self::standard_name(std) == name { return std; }
        }
        AttributeStandard::None
    }
    pub fn name_volume_standard(name: &str) -> AttributeStandard {
        use AttributeStandard as S;
        for std in [S::VolumeDensity, S::VolumeColor, S::VolumeFlame, S::VolumeHeat,
                    S::VolumeTemperature, S::VolumeVelocity, S::VolumeVelocityX,
                    S::VolumeVelocityY, S::VolumeVelocityZ] {
            if Self::standard_name(std) == name { return std; }
        }
        AttributeStandard::None
    }
    pub fn osl_name_std(std: AttributeStandard) -> String {
        format!("geom:{}", Self::standard_name(std))
    }
    pub fn osl_name(name: &str) -> String {
        let std = Self::name_standard(name);
        if std != AttributeStandard::None { Self::osl_name_std(std) } else { name.to_string() }
    }
    pub fn kernel_type(attr: &Attribute) -> AttrKernelDataType {
        if attr.element & ATTR_ELEMENT_IS_BYTE != 0 { return AttrKernelDataType::Uchar4; }
        if attr.element & ATTR_ELEMENT_IS_NORMAL != 0 { return AttrKernelDataType::Normal; }
        match attr.ty {
            TypeDesc::Float => AttrKernelDataType::Float,
            TypeDesc::Float2 => AttrKernelDataType::Float2,
            TypeDesc::Float4 | TypeDesc::Rgba | TypeDesc::Matrix => AttrKernelDataType::Float4,
            TypeDesc::Quaternion => AttrKernelDataType::Quaternion,
            TypeDesc::PackedSphericalHarmonicsRest => AttrKernelDataType::SphericalHarmonicsRest,
            _ => AttrKernelDataType::Float3,
        }
    }
    pub fn get_uv_tiles(&self, counts: &GeometryCounts) -> std::collections::BTreeSet<i32> {
        let mut tiles = std::collections::BTreeSet::new();
        if self.ty != TypeDesc::Float2 { return tiles; }
        let num = Self::element_size(counts, self.element);
        for i in 0..num {
            let (Some(u), Some(v)) = (read_f32(&self.center.data, i * 8),
                                      read_f32(&self.center.data, i * 8 + 4)) else { break };
            let (mut x, mut y) = (u as i32, v as i32);
            if x < 0 || y < 0 || x >= 10 { continue; }
            if x > 0 && u < x as f32 + 1e-6 { x -= 1; }
            if y > 0 && v < y as f32 + 1e-6 { y -= 1; }
            tiles.insert(1001 + 10 * y + x);
        }
        tiles
    }
    pub fn matches_standard(&self, counts: &GeometryCounts, std: AttributeStandard) -> bool {
        standard_type_element(counts, std)
            .map(|(ty, el)| Self::same_storage(self.ty, ty) && self.element == el)
            .unwrap_or(false)
    }
}
fn read_f32(data: &[u8], off: usize) -> Option<f32> {
    data.get(off..off + 4).map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}
fn std_from_i32(i: i32) -> AttributeStandard {
    use AttributeStandard as S;
    const ALL: [S; 40] = [S::None, S::Position, S::Radius, S::VertexNormal, S::CornerNormal,
        S::Uv, S::UvTangent, S::UvTangentSign, S::UvTangentUndisplaced,
        S::UvTangentSignUndisplaced, S::VertexColor, S::Generated, S::GeneratedTransform,
        S::PositionUndeformed, S::PositionUndisplaced, S::NormalUndisplaced, S::Particle,
        S::CurveIntercept, S::CurveLength, S::CurveRandom, S::PointRandom, S::PtexFaceId,
        S::PtexUv, S::VolumeDensity, S::VolumeColor, S::VolumeFlame, S::VolumeHeat,
        S::VolumeTemperature, S::VolumeVelocity, S::VolumeVelocityX, S::VolumeVelocityY,
        S::VolumeVelocityZ, S::Pointiness, S::RandomPerIsland, S::ShadowTransparency,
        S::GsplatRadianceBase, S::GsplatRadianceSphericalHarmonicsRest, S::GsplatRadiance,
        S::GsplatRotation, S::GsplatScale];
    ALL.get(i.max(0) as usize).copied().unwrap_or(S::None)
}
pub fn standard_type_element(counts: &GeometryCounts, std: AttributeStandard)
    -> Option<(TypeDesc, u32)> {
    use AttributeStandard as S;
    let (ty, el) = if counts.is_mesh {
        match std {
            S::Position | S::Generated | S::PositionUndeformed | S::PositionUndisplaced =>
                (TypeDesc::Point, ATTR_ELEMENT_VERTEX),
            S::VertexNormal | S::NormalUndisplaced => (TypeDesc::Normal, ATTR_ELEMENT_VERTEX_NORMAL),
            S::Uv | S::PtexUv => (TypeDesc::Float2, ATTR_ELEMENT_CORNER),
            S::UvTangent | S::UvTangentUndisplaced => (TypeDesc::Vector, ATTR_ELEMENT_CORNER),
            S::UvTangentSign | S::UvTangentSignUndisplaced => (TypeDesc::Float, ATTR_ELEMENT_CORNER),
            S::VertexColor => (TypeDesc::Float4, ATTR_ELEMENT_CORNER_BYTE),
            S::CornerNormal => (TypeDesc::Normal, ATTR_ELEMENT_CORNER_NORMAL),
            S::PtexFaceId | S::RandomPerIsland => (TypeDesc::Float, ATTR_ELEMENT_FACE),
            S::GeneratedTransform => (TypeDesc::Matrix, ATTR_ELEMENT_OBJECT),
            S::Pointiness => (TypeDesc::Float, ATTR_ELEMENT_VERTEX),
            _ => return None,
        }
    } else if counts.is_pointcloud {
        match std {
            S::Position | S::Generated => (TypeDesc::Point, ATTR_ELEMENT_VERTEX),
            S::Radius | S::PointRandom => (TypeDesc::Float, ATTR_ELEMENT_VERTEX),
            S::Uv => (TypeDesc::Float2, ATTR_ELEMENT_VERTEX),
            S::GeneratedTransform => (TypeDesc::Matrix, ATTR_ELEMENT_OBJECT),
            S::GsplatRadianceBase => (TypeDesc::Float4, ATTR_ELEMENT_VERTEX),
            S::GsplatRadianceSphericalHarmonicsRest =>
                (TypeDesc::PackedSphericalHarmonicsRest, ATTR_ELEMENT_VERTEX),
            S::GsplatRadiance => (TypeDesc::Float4, ATTR_ELEMENT_VERTEX),
            S::GsplatScale => (TypeDesc::Float4, ATTR_ELEMENT_VERTEX),
            S::GsplatRotation => (TypeDesc::Quaternion, ATTR_ELEMENT_VERTEX),
            _ => return None,
        }
    } else if counts.is_volume {
        match std {
            S::Position => (TypeDesc::Point, ATTR_ELEMENT_VERTEX),
            S::VertexNormal => (TypeDesc::Normal, ATTR_ELEMENT_VERTEX_NORMAL),
            S::CornerNormal => (TypeDesc::Normal, ATTR_ELEMENT_CORNER_NORMAL),
            S::VolumeDensity | S::VolumeFlame | S::VolumeHeat | S::VolumeTemperature
            | S::VolumeVelocityX | S::VolumeVelocityY | S::VolumeVelocityZ =>
                (TypeDesc::Float, ATTR_ELEMENT_VOXEL),
            S::VolumeColor | S::VolumeVelocity => (TypeDesc::Color, ATTR_ELEMENT_VOXEL),
            S::GeneratedTransform => (TypeDesc::Matrix, ATTR_ELEMENT_OBJECT),
            _ => return None,
        }
    } else if counts.is_hair {
        match std {
            S::Position | S::Generated => (TypeDesc::Point, ATTR_ELEMENT_CURVE_KEY),
            S::Radius | S::CurveIntercept => (TypeDesc::Float, ATTR_ELEMENT_CURVE_KEY),
            S::VertexNormal => (TypeDesc::Normal, ATTR_ELEMENT_CURVE_KEY_NORMAL),
            S::Uv => (TypeDesc::Float2, ATTR_ELEMENT_CURVE),
            S::CurveLength | S::CurveRandom => (TypeDesc::Float, ATTR_ELEMENT_CURVE),
            S::GeneratedTransform => (TypeDesc::Matrix, ATTR_ELEMENT_OBJECT),
            S::Pointiness | S::RandomPerIsland | S::ShadowTransparency =>
                (TypeDesc::Float, ATTR_ELEMENT_CURVE),
            _ => return None,
        }
    } else { return None };
    Some((ty, el))
}
#[derive(Clone, Debug, PartialEq)]
pub struct AttributeSet {
    pub modified_flag: u32, pub prim: AttributePrimitive, pub attributes: Vec<Attribute>,
    pub counts: GeometryCounts,
}
impl AttributeSet {
    pub fn new(prim: AttributePrimitive, counts: GeometryCounts) -> Self {
        Self { modified_flag: !0, prim, attributes: Vec::new(), counts }
    }
    fn tag_modified(&mut self, attr: &Attribute) {
        self.modified_flag |= 1u32 << (Attribute::kernel_type(attr) as u32);
    }
    pub fn modified(&self, kernel_type: AttrKernelDataType) -> bool {
        self.modified_flag & (1u32 << (kernel_type as u32)) != 0
    }
    pub fn clear_modified(&mut self) {
        self.modified_flag = 0;
        for a in &mut self.attributes { a.modified = false; }
    }
    pub fn find(&self, name: &str) -> Option<usize> {
        self.attributes.iter().position(|a| a.name == name)
    }
    pub fn find_std(&self, std: AttributeStandard) -> Option<usize> {
        if std == AttributeStandard::None { return None; }
        self.attributes.iter().position(|a| a.std == std)
    }
    pub fn add(&mut self, name: &str, ty: TypeDesc, element: u32) -> usize {
        if let Some(i) = self.find(name) {
            let a = &mut self.attributes[i];
            if a.ty != ty || a.element != element {
                *a = Attribute::new(name, ty, element,
                                    Attribute::element_size(&self.counts, element));
            }
            return i;
        }
        let size = Attribute::element_size(&self.counts, element);
        self.attributes.push(Attribute::new(name, ty, element, size));
        let i = self.attributes.len() - 1;
        let attr = self.attributes[i].clone();
        self.tag_modified(&attr);
        i
    }
    pub fn add_shared(&mut self, name: &str, ty: TypeDesc, element: u32,
                      data: Vec<u8>, size: usize) -> usize {
        self.remove_name(name);
        self.attributes.push(Attribute::from_shared(name, ty, element, data, size));
        self.attributes.len() - 1
    }
    pub fn add_from(&mut self, other: Attribute) -> usize {
        self.remove_name(&other.name.clone());
        self.attributes.push(other);
        self.attributes.len() - 1
    }
    pub fn add_standard(&mut self, std: AttributeStandard, name: &str) -> Option<usize> {
        let (ty, element) = standard_type_element(&self.counts, std)?;
        let name = if name.is_empty() { Attribute::standard_name(std) } else { name };
        let i = self.add(name, ty, element);
        self.attributes[i].std = std;
        Some(i)
    }
    pub fn copy(&mut self, attr: &Attribute) -> usize {
        self.remove_name(&attr.name.clone());
        self.attributes.push(attr.clone());
        self.attributes.len() - 1
    }
    pub fn find_matching(&self, other: &Attribute) -> Option<usize> {
        self.attributes.iter().position(|a| a.name == other.name
            && Attribute::same_storage(a.ty, other.ty) && a.element == other.element)
    }
    pub fn find_request(&self, req: &AttributeRequest) -> Option<usize> {
        if !req.name.is_empty() {
            if let Some(i) = self.find(&req.name) { return Some(i); }
        }
        self.find_std(req.std)
    }
    pub fn remove_name(&mut self, name: &str) {
        if let Some(i) = self.find(name) { self.attributes.remove(i); }
    }
    pub fn remove_std(&mut self, std: AttributeStandard) {
        if let Some(i) = self.find_std(std) { self.attributes.remove(i); }
    }
    pub fn remove_index(&mut self, i: usize) {
        if i < self.attributes.len() { self.attributes.remove(i); }
    }
    pub fn resize(&mut self) {
        let counts = self.counts;
        for a in &mut self.attributes { a.resize_for_geometry(&counts); }
    }
    pub fn clear(&mut self, preserve_voxel_data: bool) {
        if preserve_voxel_data {
            self.attributes.retain(|a| a.element & ATTR_ELEMENT_VOXEL != 0);
        } else { self.attributes.clear(); }
    }
    pub fn update(&mut self, mut new_attributes: AttributeSet) {
        let mut kept = Vec::new();
        for mut new_attr in new_attributes.attributes.drain(..) {
            if let Some(i) = self.find_matching(&new_attr) {
                let old = self.attributes.remove(i);
                if old.center.data == new_attr.center.data {
                    kept.push(old);
                    continue;
                }
            }
            kept.push(new_attr);
        }
        self.attributes = kept;
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AttributeRequestSet { pub requests: Vec<AttributeRequest> }
impl AttributeRequestSet {
    pub fn add_name(&mut self, name: &str) {
        if !self.find_name(name) {
            self.requests.push(AttributeRequest { name: name.to_string(), ..Default::default() });
        }
    }
    pub fn add_std(&mut self, std: AttributeStandard) {
        if !self.find_std(std) {
            self.requests.push(AttributeRequest { std, ..Default::default() });
        }
    }
    pub fn add_name_or_standard(&mut self, name: &str) {
        let std = Attribute::name_standard(name);
        if std != AttributeStandard::None {
            if !self.find_std(std) {
                self.requests.push(AttributeRequest { name: name.to_string(), std,
                                                      ..Default::default() });
            }
        } else { self.add_name(name); }
    }
    pub fn add_set(&mut self, other: &AttributeRequestSet) {
        for r in &other.requests {
            if r.std != AttributeStandard::None { self.add_std(r.std); }
            else { self.add_name(&r.name); }
        }
    }
    pub fn find_name(&self, name: &str) -> bool { self.requests.iter().any(|r| r.name == name) }
    pub fn find_std(&self, std: AttributeStandard) -> bool {
        self.requests.iter().any(|r| r.std == std && std != AttributeStandard::None)
    }
    pub fn size(&self) -> usize { self.requests.len() }
    pub fn clear(&mut self) { self.requests.clear(); }
    pub fn modified(&self, other: &AttributeRequestSet) -> bool {
        self.requests.len() != other.requests.len()
            || self.requests.iter().zip(&other.requests)
                .any(|(a, b)| a.name != b.name || a.std != b.std)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn standard_names_and_set() {
        assert_eq!(Attribute::standard_name(AttributeStandard::Position), "P");
        assert_eq!(Attribute::name_standard("N"), AttributeStandard::VertexNormal);
        assert_eq!(Attribute::name_volume_standard("density"), AttributeStandard::VolumeDensity);
        assert_eq!(Attribute::osl_name("uv"), "geom:uv");
        let counts = GeometryCounts { num_vertices: 3, num_corners: 3, is_mesh: true,
                                      ..Default::default() };
        let mut set = AttributeSet::new(AttributePrimitive::Geometry, counts);
        let i = set.add_standard(AttributeStandard::Position, "").unwrap();
        assert_eq!(set.attributes[i].size, 3);
        assert!(set.modified(AttrKernelDataType::Float3));
        let mut reqs = AttributeRequestSet::default();
        reqs.add_name_or_standard("uv");
        reqs.add_name_or_standard("uv");
        assert_eq!(reqs.size(), 1);
    }
    #[test] fn motion_steps() {
        let mut a = Attribute::new("P", TypeDesc::Point, ATTR_ELEMENT_VERTEX, 2);
        let counts = GeometryCounts { motion_steps: 3, ..Default::default() };
        a.add_motion(&counts);
        assert_eq!(a.num_motion_steps(), 3);
        assert_eq!(a.time_step_to_attr_step(0, 3), 1);
        assert_eq!(a.time_step_to_attr_step(1, 3), 0);
        assert_eq!(a.time_step_to_attr_step(2, 3), 2);
    }
}
