//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_attribute.h` (commit 7d892b4e).
//! Attribute owner abstraction and attribute list operations.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_attribute.h";
pub const ORIGINAL_LINES: u32 = 152;
pub const STATUS: &str = "written-partial: AttributeOwner owns a name/type/domain attribute list instead of pointing into Mesh/PointCloud/Curves/GreasePencil storage; BMesh layer creation reduced to list insertion";

/// Attribute domain (duplicated).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum AttrDomain { Point = 0, Edge = 1, Face = 2, Corner = 3, Curve = 4, Instance = 5, Layer = 6 }
/// Bitmask of attribute domains.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AttrDomainMask(pub u8);
impl AttrDomainMask {
    pub const POINT: Self = Self(1 << 0);
    pub const EDGE: Self = Self(1 << 1);
    pub const FACE: Self = Self(1 << 2);
    pub const CORNER: Self = Self(1 << 3);
    pub const CURVE: Self = Self(1 << 4);
    pub const GREASE_PENCIL_LAYER: Self = Self(1 << 6);
    pub const ALL: Self = Self((1 << 7) - 1);
    pub const COLOR: Self = Self(Self::POINT.0 | Self::CORNER.0);
    pub fn contains_domain(self, domain: AttrDomain) -> bool {
        self.0 & (1u8 << domain as i8) != 0
    }
}
impl std::ops::BitOr for AttrDomainMask {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl std::ops::BitAnd for AttrDomainMask {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
pub fn attr_domain_as_mask(domain: AttrDomain) -> AttrDomainMask {
    AttrDomainMask(1u8 << domain as i8)
}
/// Legacy CustomData type code (duplicated minimal form).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CustomDataType(pub i32);
impl CustomDataType {
    pub const FLOAT: Self = Self(25);
    pub const FLOAT2: Self = Self(28);
    pub const FLOAT3: Self = Self(29);
    pub const COLOR_BYTE: Self = Self(30);
    pub const COLOR_FLOAT: Self = Self(31);
}
/// CustomData layer mask: 0 means all types.
pub type CustomDataMask = u64;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AttributeInfo {
    pub name: String,
    pub data_type: CustomDataType,
    pub domain: AttrDomain,
    pub required: bool,
    pub is_color: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttributeOwnerType { Mesh, PointCloud, Curves, GreasePencil, GreasePencilDrawing }
/// Owns attributes of one geometry data-block (reduced to the list).
#[derive(Clone, Debug)]
pub struct AttributeOwner {
    pub owner_type: AttributeOwnerType,
    pub attributes: Vec<AttributeInfo>,
    pub domain_sizes: [i32; 7],
    pub active_index: i32,
    pub active_color_name: Option<String>,
    pub default_color_name: Option<String>,
    valid: bool,
}
impl Default for AttributeOwner {
    fn default() -> Self {
        Self { owner_type: AttributeOwnerType::Mesh, attributes: Vec::new(),
               domain_sizes: [0; 7], active_index: -1,
               active_color_name: None, default_color_name: None, valid: false }
    }
}
impl AttributeOwner {
    pub fn new(owner_type: AttributeOwnerType) -> Self {
        Self { owner_type, valid: true, ..Default::default() }
    }
    /// Owner from a data-block type code (`ME`, `PT`, `CU`/`CV`, `GP`).
    pub fn from_id_type(code: [u8; 2]) -> Self {
        let owner_type = match &code {
            b"ME" => AttributeOwnerType::Mesh,
            b"PT" => AttributeOwnerType::PointCloud,
            b"CU" | b"CV" => AttributeOwnerType::Curves,
            b"GP" => AttributeOwnerType::GreasePencil,
            _ => return Self::default(),
        };
        Self::new(owner_type)
    }
    pub fn owner_type(&self) -> AttributeOwnerType { self.owner_type }
    pub fn is_valid(&self) -> bool { self.valid }
    pub fn is_mesh(&self) -> bool { self.valid && self.owner_type == AttributeOwnerType::Mesh }
    pub fn is_pointcloud(&self) -> bool { self.valid && self.owner_type == AttributeOwnerType::PointCloud }
    pub fn is_curves(&self) -> bool { self.valid && self.owner_type == AttributeOwnerType::Curves }
    pub fn is_grease_pencil(&self) -> bool { self.valid && self.owner_type == AttributeOwnerType::GreasePencil }
    pub fn is_grease_pencil_drawing(&self) -> bool {
        self.valid && self.owner_type == AttributeOwnerType::GreasePencilDrawing
    }
}
#[derive(Clone, Debug, Default)]
pub struct ReportList { pub messages: Vec<String> }

fn type_matches(attr: &AttributeInfo, mask: CustomDataMask) -> bool {
    mask == 0 || mask & (1u64 << (attr.data_type.0.rem_euclid(64))) != 0
}
fn visible(attr: &AttributeInfo, domain_mask: AttrDomainMask, mask: CustomDataMask, include_anonymous: bool) -> bool {
    domain_mask.contains_domain(attr.domain)
        && type_matches(attr, mask)
        && (include_anonymous || !attr.name.starts_with(".a_"))
}
/// Create a new attribute (BMesh layer upstream); returns its index,
/// or `None` when the name is taken.
pub fn bke_attribute_new(
    owner: &mut AttributeOwner, name: &str, data_type: CustomDataType,
    domain: AttrDomain, reports: &mut ReportList,
) -> Option<usize> {
    if owner.attributes.iter().any(|a| a.name == name) {
        reports.messages.push(format!("Attribute already exists: {name}"));
        return None;
    }
    owner.attributes.push(AttributeInfo {
        name: name.to_owned(), data_type, domain, required: false,
        is_color: data_type == CustomDataType::COLOR_BYTE || data_type == CustomDataType::COLOR_FLOAT,
    });
    Some(owner.attributes.len() - 1)
}
pub fn bke_attribute_remove(owner: &mut AttributeOwner, name: &str, reports: &mut ReportList) -> bool {
    if bke_attribute_required(owner, name) {
        reports.messages.push(format!("Attribute is required: {name}"));
        return false;
    }
    let before = owner.attributes.len();
    owner.attributes.retain(|a| a.name != name);
    owner.attributes.len() != before
}
pub fn bke_attribute_domain(owner: &AttributeOwner, layer_index: usize) -> Option<AttrDomain> {
    owner.attributes.get(layer_index).map(|a| a.domain)
}
pub fn bke_attribute_domain_size(owner: &AttributeOwner, domain: i32) -> i32 {
    owner.domain_sizes.get(domain as usize).copied().unwrap_or(0)
}
pub fn bke_attribute_required(owner: &AttributeOwner, name: &str) -> bool {
    owner.attributes.iter().any(|a| a.name == name && a.required)
        || name == "position"
}
pub fn bke_attribute_rename(
    owner: &mut AttributeOwner, old_name: &str, new_name: &str, reports: &mut ReportList,
) -> bool {
    if owner.attributes.iter().any(|a| a.name == new_name) {
        reports.messages.push(format!("Attribute already exists: {new_name}"));
        return false;
    }
    match owner.attributes.iter_mut().find(|a| a.name == old_name) {
        Some(attr) => { attr.name = new_name.to_owned(); true }
        None => false,
    }
}
pub fn bke_attributes_length(
    owner: &AttributeOwner, domain_mask: AttrDomainMask, mask: CustomDataMask, include_anonymous: bool,
) -> i32 {
    owner.attributes.iter().filter(|a| visible(a, domain_mask, mask, include_anonymous)).count() as i32
}
pub fn bke_attributes_active_name_get(owner: &AttributeOwner) -> Option<&str> {
    owner.attributes.get(owner.active_index as usize).map(|a| a.name.as_str())
}
pub fn bke_attributes_active_set(owner: &mut AttributeOwner, name: &str) {
    owner.active_index = owner.attributes.iter().position(|a| a.name == name)
        .map(|i| i as i32).unwrap_or(-1);
}
pub fn bke_attributes_active_clear(owner: &mut AttributeOwner) { owner.active_index = -1; }
pub fn bke_attributes_active_index_p(owner: &mut AttributeOwner) -> &mut i32 { &mut owner.active_index }
pub fn bke_attributes_active_index_validate(owner: &mut AttributeOwner) {
    if owner.active_index >= owner.attributes.len() as i32 { owner.active_index = -1; }
}
pub fn bke_attribute_from_index(
    owner: &AttributeOwner, lookup_index: i32, domain_mask: AttrDomainMask,
    layer_mask: CustomDataMask, include_anonymous: bool,
) -> Option<&str> {
    owner.attributes.iter()
        .filter(|a| visible(a, domain_mask, layer_mask, include_anonymous))
        .nth(lookup_index as usize)
        .map(|a| a.name.as_str())
}
pub fn bke_attribute_to_index(
    owner: &AttributeOwner, name: &str, domain_mask: AttrDomainMask,
    layer_mask: CustomDataMask, include_anonymous: bool,
) -> i32 {
    owner.attributes.iter()
        .filter(|a| visible(a, domain_mask, layer_mask, include_anonymous))
        .position(|a| a.name == name)
        .map(|i| i as i32).unwrap_or(-1)
}
pub fn bke_id_attributes_active_color_name(owner: &AttributeOwner) -> Option<&str> {
    owner.active_color_name.as_deref()
}
pub fn bke_id_attributes_default_color_name(owner: &AttributeOwner) -> Option<&str> {
    owner.default_color_name.as_deref()
}
pub fn bke_id_attributes_active_color_set(owner: &mut AttributeOwner, name: Option<&str>) {
    owner.active_color_name = name.map(str::to_owned);
}
pub fn bke_id_attributes_active_color_clear(owner: &mut AttributeOwner) {
    owner.active_color_name = None;
}
pub fn bke_id_attributes_default_color_set(owner: &mut AttributeOwner, name: Option<&str>) {
    owner.default_color_name = name.map(str::to_owned);
}
pub fn bke_id_attributes_color_find(owner: &AttributeOwner, name: &str) -> bool {
    owner.attributes.iter().any(|a| a.name == name && a.is_color)
}
/// Unique variant of `name` not used by the owner (`name`, `name.001`, ...).
pub fn bke_attribute_calc_unique_name(owner: &AttributeOwner, name: &str) -> String {
    if !owner.attributes.iter().any(|a| a.name == name) { return name.to_owned(); }
    for i in 1..1000 {
        let candidate = format!("{name}.{i:03}");
        if !owner.attributes.iter().any(|a| a.name == candidate) { return candidate; }
    }
    format!("{name}.999")
}
/// Name of the pin layer for a UV map (`.uvmap_pin` suffix upstream
/// convention is `<name>` with pin flag; here `<name>.pin`).
pub fn bke_uv_map_pin_name_get(uv_map_name: &str) -> String {
    format!("{uv_map_name}.pin")
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn owner_operations() {
        let mut owner = AttributeOwner::from_id_type(*b"ME");
        assert!(owner.is_valid() && owner.is_mesh());
        let mut reports = ReportList::default();
        bke_attribute_new(&mut owner, "uv", CustomDataType::FLOAT2, AttrDomain::Corner, &mut reports);
        bke_attribute_new(&mut owner, ".a_hash", CustomDataType::FLOAT, AttrDomain::Point, &mut reports);
        assert_eq!(bke_attributes_length(&owner, AttrDomainMask::ALL, 0, true), 2);
        assert_eq!(bke_attributes_length(&owner, AttrDomainMask::ALL, 0, false), 1);
        assert_eq!(bke_attribute_to_index(&owner, "uv", AttrDomainMask::ALL, 0, true), 0);
        assert_eq!(bke_attribute_calc_unique_name(&owner, "uv"), "uv.001");
        bke_attributes_active_set(&mut owner, "uv");
        assert_eq!(bke_attributes_active_name_get(&owner), Some("uv"));
        assert!(bke_attribute_rename(&mut owner, "uv", "UVMap", &mut reports));
        assert!(AttrDomainMask::COLOR.contains_domain(AttrDomain::Corner));
    }
}
