// RNA definitions and accessors for geometry attributes and attribute groups.
// Self-contained port: local stand-in types replace the real RNA runtime.

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_attribute.cc";
pub const ORIGINAL_LINES: usize = 2246;
pub const STATUS: &str = "written-partial: BMesh edit-mesh layers, real AttributeStorage/GList, depsgraph/notifier tagging, OCIO scene-linear conversion (sRGB transfer used) and required-attribute rules per owner are stand-ins";

/// One RNA struct definition registered by this file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StructDef { pub name: &'static str, pub base: &'static str }
/// One RNA property (or function/parameter) definition. Range, soft-range and
/// default keep the source expression text so constants such as FLT_MAX stay exact.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PropDef {
    pub struct_name: &'static str, pub kind: &'static str,
    pub identifier: &'static str, pub label: &'static str,
    pub description: &'static str, pub sdna: &'static str,
    pub range: &'static str, pub soft_range: &'static str,
    pub default_value: &'static str, pub update: &'static str,
    pub items: &'static str, pub struct_type: &'static str,
    pub funcs: &'static str, pub editable: bool,
}
/// One enum item; `icon` keeps the symbolic icon name ("" when none).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnumItem {
    pub value: i32, pub identifier: &'static str, pub icon: &'static str,
    pub name: &'static str, pub description: &'static str,
}
pub fn property(struct_name: &str, identifier: &str) -> Option<&'static PropDef> {
    PROPERTIES.iter().find(|p| p.struct_name == struct_name && p.identifier == identifier)
}
pub fn properties_of<'a>(struct_name: &'a str) -> impl Iterator<Item = &'static PropDef> + 'a {
    PROPERTIES.iter().filter(move |p| p.struct_name == struct_name)
}
pub fn enum_by_identifier<'a>(items: &'a [EnumItem], identifier: &str) -> Option<&'a EnumItem> {
    items.iter().find(|i| i.identifier == identifier)
}
pub fn enum_by_value<'a>(items: &'a [EnumItem], value: i32) -> Option<&'a EnumItem> {
    items.iter().find(|i| i.value == value)
}
/// Escape a name the way RNA path building does for quoted keys.
pub fn escape_path_name(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    for c in name.chars() {
        if c == '\\' || c == '"' { out.push('\\'); }
        out.push(c);
    }
    out
}

pub const STRUCTS: &[StructDef] = &[
    StructDef { name: "FloatAttribute", base: "Attribute" },
    StructDef { name: "FloatAttributeValue", base: "" },
    StructDef { name: "FloatVectorAttribute", base: "Attribute" },
    StructDef { name: "FloatVectorAttributeValue", base: "" },
    StructDef { name: "FloatColorAttribute", base: "Attribute" },
    StructDef { name: "FloatColorAttributeValue", base: "" },
    StructDef { name: "ByteColorAttribute", base: "Attribute" },
    StructDef { name: "ByteColorAttributeValue", base: "" },
    StructDef { name: "IntAttribute", base: "Attribute" },
    StructDef { name: "IntAttributeValue", base: "" },
    StructDef { name: "StringAttribute", base: "Attribute" },
    StructDef { name: "StringAttributeValue", base: "" },
    StructDef { name: "BoolAttribute", base: "Attribute" },
    StructDef { name: "BoolAttributeValue", base: "" },
    StructDef { name: "ByteIntAttribute", base: "Attribute" },
    StructDef { name: "ByteIntAttributeValue", base: "" },
    StructDef { name: "Short2Attribute", base: "Attribute" },
    StructDef { name: "Short2AttributeValue", base: "" },
    StructDef { name: "Int2Attribute", base: "Attribute" },
    StructDef { name: "Int2AttributeValue", base: "" },
    StructDef { name: "QuaternionAttribute", base: "Attribute" },
    StructDef { name: "QuaternionAttributeValue", base: "" },
    StructDef { name: "Float4x4Attribute", base: "Attribute" },
    StructDef { name: "Float4x4AttributeValue", base: "" },
    StructDef { name: "Float2Attribute", base: "Attribute" },
    StructDef { name: "Float2AttributeValue", base: "" },
    StructDef { name: "Float4Attribute", base: "Attribute" },
    StructDef { name: "Float4AttributeValue", base: "" },
    StructDef { name: "Attribute", base: "" },
    StructDef { name: "AttributeGroupMesh", base: "" },
    StructDef { name: "AttributeGroupPointCloud", base: "" },
    StructDef { name: "AttributeGroupCurves", base: "" },
    StructDef { name: "AttributeGroupGreasePencil", base: "" },
    StructDef { name: "AttributeGroupGreasePencilDrawing", base: "" },
];
pub const PROPERTIES: &[PropDef] = &[
    PropDef { struct_name: "FloatAttribute", kind: "collection", identifier: "data", label: "", description: "", sdna: "", range: "", soft_range: "", default_value: "", update: "rna_Attribute_update_data", items: "", struct_type: "FloatAttributeValue", funcs: "rna_Attribute_data_begin,rna_iterator_array_next,rna_iterator_array_end,rna_iterator_array_get,rna_Attribute_data_length,rna_Attribute_data_lookup_int", editable: true },
    PropDef { struct_name: "FloatAttributeValue", kind: "float", identifier: "value", label: "", description: "", sdna: "f", range: "", soft_range: "", default_value: "", update: "rna_Attribute_update_data", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "FloatVectorAttribute", kind: "collection", identifier: "data", label: "", description: "", sdna: "", range: "", soft_range: "", default_value: "", update: "rna_Attribute_update_data", items: "", struct_type: "FloatVectorAttributeValue", funcs: "rna_Attribute_data_begin,rna_iterator_array_next,rna_iterator_array_end,rna_iterator_array_get,rna_Attribute_data_length,rna_Attribute_data_lookup_int", editable: true },
    PropDef { struct_name: "FloatVectorAttributeValue", kind: "float_array", identifier: "vector", label: "Vector", description: "3D vector", sdna: "x", range: "", soft_range: "", default_value: "", update: "rna_Attribute_update_data", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "FloatColorAttribute", kind: "collection", identifier: "data", label: "", description: "", sdna: "", range: "", soft_range: "", default_value: "", update: "rna_Attribute_update_data", items: "", struct_type: "FloatColorAttributeValue", funcs: "rna_Attribute_data_begin,rna_iterator_array_next,rna_iterator_array_end,rna_iterator_array_get,rna_Attribute_data_length,rna_Attribute_data_lookup_int", editable: true },
    PropDef { struct_name: "FloatColorAttributeValue", kind: "float_array", identifier: "color", label: "Color", description: "RGBA color in scene linear color space", sdna: "color", range: "", soft_range: "", default_value: "", update: "rna_Attribute_update_data", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "FloatColorAttributeValue", kind: "float_array", identifier: "color_srgb", label: "Color", description: "RGBA color in sRGB color space", sdna: "color", range: "", soft_range: "", default_value: "", update: "rna_Attribute_update_data", items: "", struct_type: "", funcs: "rna_FloatColorAttributeValue_color_srgb_get,rna_FloatColorAttributeValue_color_srgb_set", editable: true },
    PropDef { struct_name: "ByteColorAttribute", kind: "collection", identifier: "data", label: "", description: "", sdna: "", range: "", soft_range: "", default_value: "", update: "rna_Attribute_update_data", items: "", struct_type: "ByteColorAttributeValue", funcs: "rna_Attribute_data_begin,rna_iterator_array_next,rna_iterator_array_end,rna_iterator_array_get,rna_Attribute_data_length,rna_Attribute_data_lookup_int", editable: true },
    PropDef { struct_name: "ByteColorAttributeValue", kind: "float_array", identifier: "color", label: "Color", description: "RGBA color in scene linear color space", sdna: "", range: "0.0f, 1.0f", soft_range: "", default_value: "", update: "rna_Attribute_update_data", items: "", struct_type: "", funcs: "rna_ByteColorAttributeValue_color_get,rna_ByteColorAttributeValue_color_set", editable: true },
    PropDef { struct_name: "ByteColorAttributeValue", kind: "float_array", identifier: "color_srgb", label: "Color", description: "RGBA color in sRGB color space", sdna: "", range: "0.0f, 1.0f", soft_range: "", default_value: "", update: "rna_Attribute_update_data", items: "", struct_type: "", funcs: "rna_ByteColorAttributeValue_color_srgb_get,rna_ByteColorAttributeValue_color_srgb_set", editable: true },
    PropDef { struct_name: "IntAttribute", kind: "collection", identifier: "data", label: "", description: "", sdna: "", range: "", soft_range: "", default_value: "", update: "rna_Attribute_update_data", items: "", struct_type: "IntAttributeValue", funcs: "rna_Attribute_data_begin,rna_iterator_array_next,rna_iterator_array_end,rna_iterator_array_get,rna_Attribute_data_length,rna_Attribute_data_lookup_int", editable: true },
    PropDef { struct_name: "IntAttributeValue", kind: "int", identifier: "value", label: "", description: "", sdna: "i", range: "", soft_range: "", default_value: "", update: "rna_Attribute_update_data", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "StringAttribute", kind: "collection", identifier: "data", label: "", description: "", sdna: "", range: "", soft_range: "", default_value: "", update: "rna_Attribute_update_data", items: "", struct_type: "StringAttributeValue", funcs: "rna_Attribute_data_begin,rna_iterator_array_next,rna_iterator_array_end,rna_iterator_array_get,rna_Attribute_data_length,rna_Attribute_data_lookup_int", editable: true },
    PropDef { struct_name: "StringAttributeValue", kind: "string", identifier: "value", label: "", description: "", sdna: "s", range: "", soft_range: "", default_value: "", update: "rna_Attribute_update_data", items: "", struct_type: "", funcs: "rna_StringAttributeValue_s_get,rna_StringAttributeValue_s_length,rna_StringAttributeValue_s_set", editable: true },
    PropDef { struct_name: "BoolAttribute", kind: "collection", identifier: "data", label: "", description: "", sdna: "", range: "", soft_range: "", default_value: "", update: "rna_Attribute_update_data", items: "", struct_type: "BoolAttributeValue", funcs: "rna_Attribute_data_begin,rna_iterator_array_next,rna_iterator_array_end,rna_iterator_array_get,rna_Attribute_data_length,rna_Attribute_data_lookup_int", editable: true },
    PropDef { struct_name: "BoolAttributeValue", kind: "bool", identifier: "value", label: "", description: "", sdna: "b", range: "", soft_range: "", default_value: "", update: "rna_Attribute_update_data", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "ByteIntAttribute", kind: "collection", identifier: "data", label: "", description: "", sdna: "", range: "", soft_range: "", default_value: "", update: "rna_Attribute_update_data", items: "", struct_type: "ByteIntAttributeValue", funcs: "rna_Attribute_data_begin,rna_iterator_array_next,rna_iterator_array_end,rna_iterator_array_get,rna_Attribute_data_length,rna_Attribute_data_lookup_int", editable: true },
    PropDef { struct_name: "ByteIntAttributeValue", kind: "int", identifier: "value", label: "", description: "", sdna: "i", range: "", soft_range: "", default_value: "", update: "rna_Attribute_update_data", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "Short2Attribute", kind: "collection", identifier: "data", label: "", description: "", sdna: "", range: "", soft_range: "", default_value: "", update: "rna_Attribute_update_data", items: "", struct_type: "Short2AttributeValue", funcs: "rna_Attribute_data_begin,rna_iterator_array_next,rna_iterator_array_end,rna_iterator_array_get,rna_Attribute_data_length,rna_Attribute_data_lookup_int", editable: true },
    PropDef { struct_name: "Short2AttributeValue", kind: "int_array", identifier: "value", label: "Vector", description: "2D vector", sdna: "x", range: "", soft_range: "", default_value: "", update: "rna_Attribute_update_data", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "Int2Attribute", kind: "collection", identifier: "data", label: "", description: "", sdna: "", range: "", soft_range: "", default_value: "", update: "rna_Attribute_update_data", items: "", struct_type: "Int2AttributeValue", funcs: "rna_Attribute_data_begin,rna_iterator_array_next,rna_iterator_array_end,rna_iterator_array_get,rna_Attribute_data_length,rna_Attribute_data_lookup_int", editable: true },
    PropDef { struct_name: "Int2AttributeValue", kind: "int_array", identifier: "value", label: "Vector", description: "2D vector", sdna: "x", range: "", soft_range: "", default_value: "", update: "rna_Attribute_update_data", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "QuaternionAttribute", kind: "collection", identifier: "data", label: "", description: "", sdna: "", range: "", soft_range: "", default_value: "", update: "rna_Attribute_update_data", items: "", struct_type: "QuaternionAttributeValue", funcs: "rna_Attribute_data_begin,rna_iterator_array_next,rna_iterator_array_end,rna_iterator_array_get,rna_Attribute_data_length,rna_Attribute_data_lookup_int", editable: true },
    PropDef { struct_name: "QuaternionAttributeValue", kind: "float_array", identifier: "value", label: "Value", description: "Quaternion", sdna: "x", range: "", soft_range: "", default_value: "", update: "rna_Attribute_update_data", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "Float4x4Attribute", kind: "collection", identifier: "data", label: "", description: "", sdna: "", range: "", soft_range: "", default_value: "", update: "rna_Attribute_update_data", items: "", struct_type: "Float4x4AttributeValue", funcs: "rna_Attribute_data_begin,rna_iterator_array_next,rna_iterator_array_end,rna_iterator_array_get,rna_Attribute_data_length,rna_Attribute_data_lookup_int", editable: true },
    PropDef { struct_name: "Float4x4AttributeValue", kind: "float_array", identifier: "value", label: "Value", description: "Matrix", sdna: "value", range: "", soft_range: "", default_value: "", update: "rna_Attribute_update_data", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "Float2Attribute", kind: "collection", identifier: "data", label: "", description: "", sdna: "", range: "", soft_range: "", default_value: "", update: "rna_Attribute_update_data", items: "", struct_type: "Float2AttributeValue", funcs: "rna_Attribute_data_begin,rna_iterator_array_next,rna_iterator_array_end,rna_iterator_array_get,rna_Attribute_data_length,rna_Attribute_data_lookup_int", editable: true },
    PropDef { struct_name: "Float2AttributeValue", kind: "float_array", identifier: "vector", label: "Vector", description: "2D vector", sdna: "x", range: "", soft_range: "", default_value: "", update: "rna_Attribute_update_data", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "Float4Attribute", kind: "collection", identifier: "data", label: "", description: "", sdna: "", range: "", soft_range: "", default_value: "", update: "rna_Attribute_update_data", items: "", struct_type: "Float4AttributeValue", funcs: "rna_Attribute_data_begin,rna_iterator_array_next,rna_iterator_array_end,rna_iterator_array_get,rna_Attribute_data_length,rna_Attribute_data_lookup_int", editable: true },
    PropDef { struct_name: "Float4AttributeValue", kind: "float_array", identifier: "vector", label: "Vector", description: "4D vector", sdna: "x", range: "", soft_range: "", default_value: "", update: "rna_Attribute_update_data", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "Attribute", kind: "string", identifier: "name", label: "Name", description: "Name of the Attribute", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "rna_Attribute_name_get,rna_Attribute_name_length,rna_Attribute_name_set", editable: true },
    PropDef { struct_name: "Attribute", kind: "enum", identifier: "data_type", label: "Data Type", description: "Type of data stored in attribute", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "rna_enum_attribute_type_items", struct_type: "", funcs: "rna_Attribute_type_get", editable: false },
    PropDef { struct_name: "Attribute", kind: "enum", identifier: "storage_type", label: "Storage Type", description: "Method used to store the data", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "rna_enum_attr_storage_type_items", struct_type: "", funcs: "rna_Attribute_storage_type_get", editable: false },
    PropDef { struct_name: "Attribute", kind: "enum", identifier: "domain", label: "Domain", description: "Domain of the Attribute", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "rna_enum_attribute_domain_items", struct_type: "", funcs: "rna_Attribute_domain_get,rna_Attribute_domain_itemf", editable: false },
    PropDef { struct_name: "Attribute", kind: "bool", identifier: "is_internal", label: "Is Internal", description: "The attribute is meant for internal use by Blender", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "rna_Attribute_is_internal_get", editable: false },
    PropDef { struct_name: "Attribute", kind: "bool", identifier: "is_required", label: "Is Required", description: "Whether the attribute can be removed or renamed", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "rna_Attribute_is_required_get", editable: false },
    PropDef { struct_name: "AttributeGroupMesh/PointCloud/Curves/GreasePencil", kind: "function", identifier: "new", label: "", description: "", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "AttributeGroupMesh/PointCloud/Curves/GreasePencil", kind: "string", identifier: "name", label: "Name", description: "Name of geometry attribute", sdna: "", range: "", soft_range: "", default_value: "\"Attribute\"", update: "", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "AttributeGroupMesh/PointCloud/Curves/GreasePencil", kind: "enum", identifier: "type", label: "Type", description: "Attribute type", sdna: "", range: "", soft_range: "", default_value: "CD_PROP_FLOAT", update: "", items: "rna_enum_attribute_type_items", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "AttributeGroupMesh/PointCloud/Curves/GreasePencil", kind: "enum", identifier: "domain", label: "Domain", description: "Type of element that attribute is stored on", sdna: "", range: "", soft_range: "", default_value: "int(AttrDomain::Point)", update: "", items: "rna_enum_attribute_domain_items", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "AttributeGroupMesh/PointCloud/Curves/GreasePencil", kind: "pointer", identifier: "attribute", label: "", description: "New geometry attribute", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "Attribute", funcs: "", editable: true },
    PropDef { struct_name: "AttributeGroupMesh/PointCloud/Curves/GreasePencil", kind: "function", identifier: "remove", label: "", description: "", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "AttributeGroupMesh/PointCloud/Curves/GreasePencil", kind: "pointer", identifier: "attribute", label: "", description: "Geometry Attribute", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "Attribute", funcs: "", editable: true },
    PropDef { struct_name: "AttributeGroupMesh/PointCloud/Curves/GreasePencil", kind: "pointer", identifier: "active", label: "Active Attribute", description: "Active attribute", sdna: "", range: "", soft_range: "", default_value: "", update: "rna_AttributeGroup_update_active", items: "", struct_type: "Attribute", funcs: "rna_AttributeGroupID_active_get,rna_AttributeGroupID_active_set", editable: true },
    PropDef { struct_name: "AttributeGroupMesh/PointCloud/Curves/GreasePencil", kind: "int", identifier: "active_index", label: "Active Attribute Index", description: "Active attribute index or -1 when none are active", sdna: "", range: "-1, INT_MAX", soft_range: "", default_value: "", update: "rna_AttributeGroup_update_active", items: "", struct_type: "", funcs: "rna_AttributeGroupID_active_index_get,rna_AttributeGroupID_active_index_set,rna_AttributeGroupID_active_index_range", editable: true },
    PropDef { struct_name: "AttributeGroupMesh/PointCloud/Curves/GreasePencil", kind: "function", identifier: "domain_size", label: "", description: "", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "AttributeGroupMesh/PointCloud/Curves/GreasePencil", kind: "enum", identifier: "domain", label: "Domain", description: "Type of element that attribute is stored on", sdna: "", range: "", soft_range: "", default_value: "int(AttrDomain::Point)", update: "", items: "rna_enum_attribute_domain_items", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "AttributeGroupMesh/PointCloud/Curves/GreasePencil", kind: "int", identifier: "size", label: "Size", description: "Size of the domain", sdna: "", range: "0, INT_MAX", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "AttributeGroupMesh", kind: "pointer", identifier: "active_color", label: "Active Color", description: "Active color attribute for display and editing", sdna: "", range: "", soft_range: "", default_value: "", update: "rna_AttributeGroup_update_active_color", items: "", struct_type: "Attribute", funcs: "rna_AttributeGroupMesh_active_color_get,rna_AttributeGroupMesh_active_color_set", editable: true },
    PropDef { struct_name: "AttributeGroupMesh", kind: "int", identifier: "active_color_index", label: "Active Color Index", description: "Active color attribute index", sdna: "", range: "", soft_range: "", default_value: "", update: "rna_AttributeGroup_update_active_color", items: "", struct_type: "", funcs: "rna_AttributeGroupMesh_active_color_index_get,rna_AttributeGroupMesh_active_color_index_set,rna_AttributeGroupMesh_active_color_index_range", editable: true },
    PropDef { struct_name: "AttributeGroupMesh", kind: "int", identifier: "render_color_index", label: "Active Render Color Index", description: "The index of the color attribute used as a fallback for rendering", sdna: "", range: "", soft_range: "", default_value: "", update: "rna_AttributeGroup_update_active_color", items: "", struct_type: "", funcs: "rna_AttributeGroupMesh_render_color_index_get,rna_AttributeGroupMesh_render_color_index_set,rna_AttributeGroupMesh_render_color_index_range", editable: true },
    PropDef { struct_name: "AttributeGroupMesh", kind: "string", identifier: "default_color_name", label: "Default Color Attribute", description: "The name of the default color attribute used as a fallback for rendering", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "rna_AttributeGroupMesh_default_color_name_get,rna_AttributeGroupMesh_default_color_name_length,rna_AttributeGroupMesh_default_color_name_set", editable: true },
    PropDef { struct_name: "AttributeGroupMesh", kind: "string", identifier: "active_color_name", label: "Active Color Attribute", description: "The name of the active color attribute for display and editing", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "rna_AttributeGroupMesh_active_color_name_get,rna_AttributeGroupMesh_active_color_name_length,rna_AttributeGroupMesh_active_color_name_set", editable: true },
    PropDef { struct_name: "AttributeGroupGreasePencilDrawing", kind: "function", identifier: "new", label: "", description: "", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "AttributeGroupGreasePencilDrawing", kind: "string", identifier: "name", label: "Name", description: "Name of geometry attribute", sdna: "", range: "", soft_range: "", default_value: "\"Attribute\"", update: "", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "AttributeGroupGreasePencilDrawing", kind: "enum", identifier: "type", label: "Type", description: "Attribute type", sdna: "", range: "", soft_range: "", default_value: "CD_PROP_FLOAT", update: "", items: "rna_enum_attribute_type_items", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "AttributeGroupGreasePencilDrawing", kind: "enum", identifier: "domain", label: "Domain", description: "Type of element that attribute is stored on", sdna: "", range: "", soft_range: "", default_value: "int(AttrDomain::Point)", update: "", items: "rna_enum_attribute_domain_items", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "AttributeGroupGreasePencilDrawing", kind: "pointer", identifier: "attribute", label: "", description: "New geometry attribute", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "Attribute", funcs: "", editable: true },
    PropDef { struct_name: "AttributeGroupGreasePencilDrawing", kind: "function", identifier: "remove", label: "", description: "", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "AttributeGroupGreasePencilDrawing", kind: "pointer", identifier: "attribute", label: "", description: "Geometry Attribute", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "Attribute", funcs: "", editable: true },
    PropDef { struct_name: "AttributeGroupGreasePencilDrawing", kind: "pointer", identifier: "active", label: "Active Attribute", description: "Active attribute", sdna: "", range: "", soft_range: "", default_value: "", update: "rna_AttributeGroup_update_active", items: "", struct_type: "Attribute", funcs: "rna_AttributeGroupGreasePencilDrawing_active_get,rna_AttributeGroupGreasePencilDrawing_active_set,rna_AttributeGroupGreasePencilDrawing_active_poll", editable: true },
    PropDef { struct_name: "AttributeGroupGreasePencilDrawing", kind: "int", identifier: "active_index", label: "Active Attribute Index", description: "Active attribute index or -1 when none are active", sdna: "", range: "-1, INT_MAX", soft_range: "", default_value: "", update: "rna_AttributeGroup_update_active", items: "", struct_type: "", funcs: "rna_AttributeGroupGreasePencilDrawing_active_index_get,rna_AttributeGroupGreasePencilDrawing_active_index_set,rna_AttributeGroupGreasePencilDrawing_active_index_range", editable: true },
    PropDef { struct_name: "AttributeGroupGreasePencilDrawing", kind: "function", identifier: "domain_size", label: "", description: "", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "AttributeGroupGreasePencilDrawing", kind: "enum", identifier: "domain", label: "Domain", description: "Type of element that attribute is stored on", sdna: "", range: "", soft_range: "", default_value: "int(AttrDomain::Point)", update: "", items: "rna_enum_attribute_domain_items", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "AttributeGroupGreasePencilDrawing", kind: "int", identifier: "size", label: "Size", description: "Size of the domain", sdna: "", range: "0, INT_MAX", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "Mesh/PointCloud/Curves/GreasePencil/GreasePencilDrawing attributes", kind: "collection", identifier: "attributes", label: "Attributes", description: "Geometry attributes", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "Attribute", funcs: "rna_AttributeGroup_iterator_begin,rna_iterator_array_next,rna_iterator_array_end,rna_AttributeGroup_iterator_get,rna_AttributeGroup_length,rna_AttributeGroup_lookup_string", editable: true },
    PropDef { struct_name: "Mesh/PointCloud/Curves/GreasePencil/GreasePencilDrawing attributes", kind: "collection", identifier: "color_attributes", label: "Color Attributes", description: "Geometry color attributes", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "Attribute", funcs: "rna_AttributeGroup_color_iterator_begin,rna_iterator_array_next,rna_iterator_array_end,rna_AttributeGroup_iterator_get,rna_AttributeGroup_color_length", editable: true },
];

pub const CD_AUTO_FROM_NAME: i32 = -1;
pub const CD_PROP_FLOAT: i32 = 10;
pub const CD_PROP_INT32: i32 = 11;
pub const CD_PROP_STRING: i32 = 12;
pub const CD_PROP_BYTE_COLOR: i32 = 17;
pub const CD_PROP_FLOAT4X4: i32 = 20;
pub const CD_PROP_INT16_2D: i32 = 22;
pub const CD_PROP_FLOAT4: i32 = 24;
pub const CD_PROP_INT8: i32 = 45;
pub const CD_PROP_INT32_2D: i32 = 46;
pub const CD_PROP_COLOR: i32 = 47;
pub const CD_PROP_FLOAT3: i32 = 48;
pub const CD_PROP_FLOAT2: i32 = 49;
pub const CD_PROP_BOOL: i32 = 50;
pub const CD_PROP_QUATERNION: i32 = 52;
pub const ATTR_TYPE_BOOL: i32 = 0;
pub const ATTR_TYPE_INT8: i32 = 1;
pub const ATTR_TYPE_INT16_2D: i32 = 2;
pub const ATTR_TYPE_INT32: i32 = 3;
pub const ATTR_TYPE_INT32_2D: i32 = 4;
pub const ATTR_TYPE_FLOAT: i32 = 5;
pub const ATTR_TYPE_FLOAT2: i32 = 6;
pub const ATTR_TYPE_FLOAT3: i32 = 7;
pub const ATTR_TYPE_FLOAT4X4: i32 = 8;
pub const ATTR_TYPE_COLOR_BYTE: i32 = 9;
pub const ATTR_TYPE_COLOR_FLOAT: i32 = 10;
pub const ATTR_TYPE_QUATERNION: i32 = 11;
pub const ATTR_TYPE_STRING: i32 = 12;
pub const ATTR_TYPE_FLOAT4: i32 = 13;
pub const ATTR_DOMAIN_POINT: i32 = 0;
pub const ATTR_DOMAIN_EDGE: i32 = 1;
pub const ATTR_DOMAIN_FACE: i32 = 2;
pub const ATTR_DOMAIN_CORNER: i32 = 3;
pub const ATTR_DOMAIN_CURVE: i32 = 4;
pub const ATTR_DOMAIN_INSTANCE: i32 = 5;
pub const ATTR_DOMAIN_LAYER: i32 = 6;
pub const ATTR_DOMAIN_AUTO: i32 = -1;
pub const ATTR_STORAGE_ARRAY: i32 = 0;
pub const ATTR_STORAGE_SINGLE: i32 = 1;
pub const MAX_CUSTOMDATA_LAYER_NAME_NO_PREFIX: usize = 64;
macro_rules! type_items {
    ($($v:expr, $id:literal, $n:literal, $d:literal);* $(;)?) => {
        &[$(EnumItem { value: $v, identifier: $id, icon: "", name: $n, description: $d }),*]
    };
}
pub const RNA_ENUM_ATTRIBUTE_TYPE_ITEMS: &[EnumItem] = type_items![
    CD_PROP_FLOAT, "FLOAT", "Float", "Floating-point value";
    CD_PROP_INT32, "INT", "Integer", "32-bit integer";
    CD_PROP_BOOL, "BOOLEAN", "Boolean", "True or false";
    CD_PROP_FLOAT3, "FLOAT_VECTOR", "Vector", "3D vector with floating-point values";
    CD_PROP_COLOR, "FLOAT_COLOR", "Color", "RGBA color with 32-bit floating-point values";
    CD_PROP_QUATERNION, "QUATERNION", "Quaternion", "Floating point quaternion rotation";
    CD_PROP_FLOAT4X4, "FLOAT4X4", "4x4 Matrix", "Floating point matrix";
    CD_PROP_STRING, "STRING", "String", "Text string";
    CD_PROP_INT8, "INT8", "8-Bit Integer", "Smaller integer with a range from -128 to 127";
    CD_PROP_INT16_2D, "INT16_2D", "2D 16-Bit Integer Vector", "16-bit signed integer vector";
    CD_PROP_INT32_2D, "INT32_2D", "2D Integer Vector", "32-bit signed integer vector";
    CD_PROP_FLOAT2, "FLOAT2", "2D Vector", "2D vector with floating-point values";
    CD_PROP_FLOAT4, "FLOAT4", "4D Vector", "4D vector with floating-point values";
    CD_PROP_BYTE_COLOR, "BYTE_COLOR", "Byte Color", "RGBA color with 8-bit positive integer values";
];
pub const RNA_ENUM_ATTRTYPE_ITEMS: &[EnumItem] = type_items![
    ATTR_TYPE_FLOAT, "FLOAT", "Float", "Floating-point value";
    ATTR_TYPE_INT32, "INT", "Integer", "32-bit integer";
    ATTR_TYPE_BOOL, "BOOLEAN", "Boolean", "True or false";
    ATTR_TYPE_FLOAT3, "FLOAT_VECTOR", "Vector", "3D vector with floating-point values";
    ATTR_TYPE_COLOR_FLOAT, "FLOAT_COLOR", "Color", "RGBA color with 32-bit floating-point values";
    ATTR_TYPE_QUATERNION, "QUATERNION", "Quaternion", "Floating point quaternion rotation";
    ATTR_TYPE_FLOAT4X4, "FLOAT4X4", "4x4 Matrix", "Floating point matrix";
    ATTR_TYPE_STRING, "STRING", "String", "Text string";
    ATTR_TYPE_INT8, "INT8", "8-Bit Integer", "Smaller integer with a range from -128 to 127";
    ATTR_TYPE_INT16_2D, "INT16_2D", "2D 16-Bit Integer Vector", "16-bit signed integer vector";
    ATTR_TYPE_INT32_2D, "INT32_2D", "2D Integer Vector", "32-bit signed integer vector";
    ATTR_TYPE_FLOAT2, "FLOAT2", "2D Vector", "2D vector with floating-point values";
    ATTR_TYPE_FLOAT4, "FLOAT4", "4D Vector", "4D vector with floating-point values";
    ATTR_TYPE_COLOR_BYTE, "BYTE_COLOR", "Byte Color", "RGBA color with 8-bit positive integer values";
];
pub const RNA_ENUM_COLOR_ATTRIBUTE_TYPE_ITEMS: &[EnumItem] = type_items![
    CD_PROP_COLOR, "FLOAT_COLOR", "Color", "RGBA color 32-bit floating-point values";
    CD_PROP_BYTE_COLOR, "BYTE_COLOR", "Byte Color", "RGBA color with 8-bit positive integer values";
];
pub const RNA_ENUM_ATTR_STORAGE_TYPE_ITEMS: &[EnumItem] = type_items![
    ATTR_STORAGE_ARRAY, "ARRAY", "Array", "Store a value for every element";
    ATTR_STORAGE_SINGLE, "SINGLE", "Single", "Store a single value for the entire domain";
];
const DOMAIN_AUTO: EnumItem = EnumItem { value: ATTR_DOMAIN_AUTO, identifier: "AUTO", icon: "", name: "Auto", description: "" };
const DOMAIN_POINT: EnumItem = EnumItem { value: ATTR_DOMAIN_POINT, identifier: "POINT", icon: "ICON_VERTEXSEL", name: "Point", description: "Vertex or point" };
const DOMAIN_EDGE: EnumItem = EnumItem { value: ATTR_DOMAIN_EDGE, identifier: "EDGE", icon: "ICON_EDGESEL", name: "Edge", description: "Mesh edge" };
const DOMAIN_FACE: EnumItem = EnumItem { value: ATTR_DOMAIN_FACE, identifier: "FACE", icon: "ICON_FACESEL", name: "Face", description: "Mesh face" };
const DOMAIN_CORNER: EnumItem = EnumItem { value: ATTR_DOMAIN_CORNER, identifier: "CORNER", icon: "ICON_FACE_CORNER", name: "Face Corner", description: "Mesh face corner" };
const DOMAIN_CURVE: EnumItem = EnumItem { value: ATTR_DOMAIN_CURVE, identifier: "CURVE", icon: "ICON_CURVE_DATA", name: "Spline", description: "" };
const DOMAIN_INSTANCE: EnumItem = EnumItem { value: ATTR_DOMAIN_INSTANCE, identifier: "INSTANCE", icon: "ICON_EMPTY_AXIS", name: "Instance", description: "" };
const DOMAIN_LAYER: EnumItem = EnumItem { value: ATTR_DOMAIN_LAYER, identifier: "LAYER", icon: "ICON_OUTLINER_DATA_GP_LAYER", name: "Layer", description: "Grease Pencil layer" };
pub const RNA_ENUM_ATTRIBUTE_DOMAIN_ITEMS: &[EnumItem] =
    &[DOMAIN_POINT, DOMAIN_EDGE, DOMAIN_FACE, DOMAIN_CORNER, DOMAIN_CURVE, DOMAIN_INSTANCE, DOMAIN_LAYER];
pub const RNA_ENUM_ATTRIBUTE_DOMAIN_ONLY_MESH_ITEMS: &[EnumItem] =
    &[DOMAIN_POINT, DOMAIN_EDGE, DOMAIN_FACE, DOMAIN_CORNER];
pub const RNA_ENUM_ATTRIBUTE_DOMAIN_ONLY_MESH_NO_EDGE_ITEMS: &[EnumItem] =
    &[DOMAIN_POINT, DOMAIN_FACE, DOMAIN_CORNER];
pub const RNA_ENUM_ATTRIBUTE_DOMAIN_ONLY_MESH_NO_CORNER_ITEMS: &[EnumItem] =
    &[DOMAIN_POINT, DOMAIN_EDGE, DOMAIN_FACE];
pub const RNA_ENUM_ATTRIBUTE_DOMAIN_POINT_FACE_CURVE_ITEMS: &[EnumItem] =
    &[DOMAIN_POINT, DOMAIN_FACE, DOMAIN_CURVE];
pub const RNA_ENUM_ATTRIBUTE_DOMAIN_POINT_EDGE_FACE_CURVE_ITEMS: &[EnumItem] =
    &[DOMAIN_POINT, DOMAIN_EDGE, DOMAIN_FACE, DOMAIN_CURVE];
pub const RNA_ENUM_ATTRIBUTE_DOMAIN_EDGE_FACE_ITEMS: &[EnumItem] = &[DOMAIN_EDGE, DOMAIN_FACE];
pub const RNA_ENUM_ATTRIBUTE_DOMAIN_WITHOUT_CORNER_ITEMS: &[EnumItem] =
    &[DOMAIN_POINT, DOMAIN_EDGE, DOMAIN_FACE, DOMAIN_CURVE, DOMAIN_INSTANCE, DOMAIN_LAYER];
pub const RNA_ENUM_ATTRIBUTE_DOMAIN_WITH_AUTO_ITEMS: &[EnumItem] =
    &[DOMAIN_AUTO, DOMAIN_POINT, DOMAIN_EDGE, DOMAIN_FACE, DOMAIN_CORNER, DOMAIN_CURVE, DOMAIN_INSTANCE, DOMAIN_LAYER];
pub const RNA_ENUM_COLOR_ATTRIBUTE_DOMAIN_ITEMS: &[EnumItem] = &[DOMAIN_POINT, DOMAIN_CORNER];
pub const RNA_ENUM_ATTRIBUTE_CURVES_DOMAIN_ITEMS: &[EnumItem] = &[DOMAIN_POINT, DOMAIN_CURVE];
pub fn srna_by_custom_data_layer_type(cd_type: i32) -> Option<&'static str> {
    Some(match cd_type {
        CD_PROP_FLOAT => "FloatAttribute", CD_PROP_INT32 => "IntAttribute",
        CD_PROP_FLOAT3 => "FloatVectorAttribute", CD_PROP_FLOAT4 => "Float4Attribute",
        CD_PROP_COLOR => "FloatColorAttribute", CD_PROP_BYTE_COLOR => "ByteColorAttribute",
        CD_PROP_STRING => "StringAttribute", CD_PROP_BOOL => "BoolAttribute",
        CD_PROP_FLOAT2 => "Float2Attribute", CD_PROP_INT8 => "ByteIntAttribute",
        CD_PROP_INT16_2D => "Short2Attribute", CD_PROP_INT32_2D => "Int2Attribute",
        CD_PROP_QUATERNION => "QuaternionAttribute", CD_PROP_FLOAT4X4 => "Float4x4Attribute",
        _ => return None,
    })
}
pub fn srna_value_by_custom_data_layer_type(cd_type: i32) -> Option<&'static str> {
    Some(match cd_type {
        CD_PROP_FLOAT => "FloatAttributeValue", CD_PROP_INT32 => "IntAttributeValue",
        CD_PROP_FLOAT3 => "FloatVectorAttributeValue", CD_PROP_COLOR => "FloatColorAttributeValue",
        CD_PROP_BYTE_COLOR => "ByteColorAttributeValue", CD_PROP_STRING => "StringAttributeValue",
        CD_PROP_BOOL => "BoolAttributeValue", CD_PROP_FLOAT2 => "Float2AttributeValue",
        CD_PROP_INT8 => "ByteIntAttributeValue", CD_PROP_INT16_2D => "Short2AttributeValue",
        CD_PROP_INT32_2D => "Int2AttributeValue", CD_PROP_QUATERNION => "QuaternionAttributeValue",
        CD_PROP_FLOAT4X4 => "Float4x4AttributeValue", CD_PROP_FLOAT4 => "Float4AttributeValue",
        _ => return None,
    })
}
pub fn attr_type_to_custom_data_type(attr_type: i32) -> Option<i32> {
    Some(match attr_type {
        ATTR_TYPE_BOOL => CD_PROP_BOOL, ATTR_TYPE_INT8 => CD_PROP_INT8,
        ATTR_TYPE_INT16_2D => CD_PROP_INT16_2D, ATTR_TYPE_INT32 => CD_PROP_INT32,
        ATTR_TYPE_INT32_2D => CD_PROP_INT32_2D, ATTR_TYPE_FLOAT => CD_PROP_FLOAT,
        ATTR_TYPE_FLOAT2 => CD_PROP_FLOAT2, ATTR_TYPE_FLOAT3 => CD_PROP_FLOAT3,
        ATTR_TYPE_FLOAT4X4 => CD_PROP_FLOAT4X4, ATTR_TYPE_COLOR_BYTE => CD_PROP_BYTE_COLOR,
        ATTR_TYPE_COLOR_FLOAT => CD_PROP_COLOR, ATTR_TYPE_QUATERNION => CD_PROP_QUATERNION,
        ATTR_TYPE_STRING => CD_PROP_STRING, ATTR_TYPE_FLOAT4 => CD_PROP_FLOAT4,
        _ => return None,
    })
}
pub fn allow_procedural_attribute_access(name: &str) -> bool {
    !(name.starts_with(".corner") || name.starts_with(".edge") || name.starts_with(".select")
        || name.starts_with(".sculpt") || name.starts_with(".hide") || name.starts_with(".uv")
        || name == ".reference_index" || name.starts_with(".pn."))
}
pub fn attribute_name_is_anonymous(name: &str) -> bool { name.starts_with(".a_") }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttributeOwnerType { Mesh, PointCloud, Curves, GreasePencil, GreasePencilDrawing, Other }
impl Default for AttributeOwnerType {
    fn default() -> Self { Self::Other }
}
pub fn domain_itemf(owner: AttributeOwnerType, include_instances: bool) -> Vec<EnumItem> {
    let mut out = Vec::new();
    for item in RNA_ENUM_ATTRIBUTE_DOMAIN_ITEMS {
        let allowed = match owner {
            AttributeOwnerType::PointCloud => item.value == ATTR_DOMAIN_POINT,
            AttributeOwnerType::Curves => matches!(item.value, ATTR_DOMAIN_POINT | ATTR_DOMAIN_CURVE),
            AttributeOwnerType::Mesh => matches!(item.value,
                ATTR_DOMAIN_POINT | ATTR_DOMAIN_EDGE | ATTR_DOMAIN_FACE | ATTR_DOMAIN_CORNER),
            AttributeOwnerType::GreasePencil => item.value == ATTR_DOMAIN_LAYER,
            _ => true,
        };
        if !allowed { continue; }
        if !include_instances && item.value == ATTR_DOMAIN_INSTANCE { continue; }
        if item.value == ATTR_DOMAIN_POINT && owner == AttributeOwnerType::Mesh {
            out.push(EnumItem { name: "Vertex", description: "Attribute per point/vertex", ..*item });
        } else {
            out.push(*item);
        }
    }
    out
}
#[derive(Clone, Debug, PartialEq)]
pub enum AttributeValue {
    Float(f32), Int(i32), Bool(bool), FloatVector([f32; 3]), FloatColor([f32; 4]),
    ByteColor([u8; 4]), Text(String), Int8(i8), Short2([i16; 2]), Int2([i32; 2]),
    Quaternion([f32; 4]), Float4x4([f32; 16]), Float2([f32; 2]), Float4([f32; 4]),
}
impl AttributeValue {
    pub fn default_for(cd_type: i32) -> Option<Self> {
        Some(match cd_type {
            CD_PROP_FLOAT => Self::Float(0.0), CD_PROP_INT32 => Self::Int(0),
            CD_PROP_BOOL => Self::Bool(false), CD_PROP_FLOAT3 => Self::FloatVector([0.0; 3]),
            CD_PROP_COLOR => Self::FloatColor([0.0; 4]), CD_PROP_BYTE_COLOR => Self::ByteColor([0; 4]),
            CD_PROP_STRING => Self::Text(String::new()), CD_PROP_INT8 => Self::Int8(0),
            CD_PROP_INT16_2D => Self::Short2([0; 2]), CD_PROP_INT32_2D => Self::Int2([0; 2]),
            CD_PROP_QUATERNION => Self::Quaternion([0.0; 4]),
            CD_PROP_FLOAT4X4 => Self::Float4x4([0.0; 16]),
            CD_PROP_FLOAT2 => Self::Float2([0.0; 2]), CD_PROP_FLOAT4 => Self::Float4([0.0; 4]),
            _ => return None,
        })
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct Attribute {
    pub name: String, pub cd_type: i32, pub domain: i32,
    pub storage_type: i32, pub required: bool, pub data: Vec<AttributeValue>,
}
impl Attribute {
    pub fn path(&self) -> String {
        format!("attributes[\"{}\"]", escape_path_name(&self.name))
    }
    pub fn refine(&self) -> Option<&'static str> { srna_by_custom_data_layer_type(self.cd_type) }
    pub fn is_internal(&self) -> bool { !allow_procedural_attribute_access(&self.name) }
    pub fn name_editable(&self) -> (bool, Option<&'static str>) {
        if self.required {
            (false, Some("Cannot modify name of required geometry attribute"))
        } else { (true, None) }
    }
    pub fn data_length(&self, domain_size: usize) -> usize { domain_size }
    pub fn data_lookup_int(&self, index: i32) -> Option<&AttributeValue> {
        if index < 0 { None } else { self.data.get(index as usize) }
    }
}
pub fn srgb_to_linear(c: f32) -> f32 {
    if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
}
pub fn linear_to_srgb(c: f32) -> f32 {
    if c <= 0.0031308 { c * 12.92 } else { 1.055 * c.powf(1.0 / 2.4) - 0.055 }
}
pub fn byte_color_srgb_get(col: [u8; 4]) -> [f32; 4] {
    [col[0] as f32 / 255.0, col[1] as f32 / 255.0, col[2] as f32 / 255.0, col[3] as f32 / 255.0]
}
pub fn byte_color_srgb_set(values: [f32; 4]) -> [u8; 4] {
    let mut out = [0u8; 4];
    for i in 0..4 {
        out[i] = (values[i] * 255.0).round().clamp(0.0, 255.0) as u8;
    }
    out
}
pub fn byte_color_linear_get(col: [u8; 4]) -> [f32; 4] {
    let s = byte_color_srgb_get(col);
    [srgb_to_linear(s[0]), srgb_to_linear(s[1]), srgb_to_linear(s[2]), s[3]]
}
pub fn float_color_srgb_get(col: [f32; 4]) -> [f32; 4] {
    [linear_to_srgb(col[0]), linear_to_srgb(col[1]), linear_to_srgb(col[2]), col[3]]
}
pub fn float_color_srgb_set(values: [f32; 4]) -> [f32; 4] {
    [srgb_to_linear(values[0]), srgb_to_linear(values[1]), srgb_to_linear(values[2]), values[3]]
}
pub fn string_value_set(value: &str) -> String {
    let mut end = value.len().min(254);
    while !value.is_char_boundary(end) { end -= 1; }
    value[..end].to_owned()
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AttributeGroup {
    pub owner: AttributeOwnerType,
    pub attributes: Vec<Attribute>,
    pub active_index: i32,
    pub active_name: Option<String>,
    pub domain_sizes: [usize; 7],
    pub active_color_name: Option<String>,
    pub default_color_name: Option<String>,
    pub active_uv_map: Option<String>,
    pub default_uv_map: Option<String>,
}
impl AttributeGroup {
    pub fn domain_supported(&self, domain: i32) -> bool {
        domain_itemf(self.owner, true).iter().any(|i| i.value == domain)
    }
    pub fn domain_size(&self, domain: i32) -> i32 {
        if (0..7).contains(&domain) { self.domain_sizes[domain as usize] as i32 } else { 0 }
    }
    pub fn unique_name(&self, name: &str) -> String {
        if self.attributes.iter().all(|a| a.name != name) { return name.to_owned(); }
        for i in 1.. {
            let cand = format!("{}.{:03}", name, i);
            if self.attributes.iter().all(|a| a.name != cand) { return cand; }
        }
        unreachable!()
    }
    pub fn new_attribute(&mut self, name: &str, cd_type: i32, domain: i32)
        -> Result<usize, String> {
        if !self.domain_supported(domain) {
            return Err("Attribute domain not supported by this geometry type".to_owned());
        }
        let value = AttributeValue::default_for(cd_type)
            .ok_or_else(|| "Unsupported attribute type".to_owned())?;
        let size = self.domain_size(domain).max(0) as usize;
        let unique = self.unique_name(name);
        self.attributes.push(Attribute {
            name: unique.clone(), cd_type, domain,
            storage_type: ATTR_STORAGE_ARRAY, required: false,
            data: vec![value; size],
        });
        if self.owner == AttributeOwnerType::Mesh {
            if matches!(cd_type, CD_PROP_COLOR | CD_PROP_BYTE_COLOR) {
                if self.active_color_name.is_none() {
                    self.active_color_name = Some(unique.clone());
                }
                if self.default_color_name.is_none() {
                    self.default_color_name = Some(unique.clone());
                }
            }
            if cd_type == CD_PROP_FLOAT2 {
                if self.active_uv_map.is_none() { self.active_uv_map = Some(unique.clone()); }
                if self.default_uv_map.is_none() { self.default_uv_map = Some(unique); }
            }
        }
        Ok(self.attributes.len() - 1)
    }
    pub fn remove(&mut self, index: usize) -> Result<Attribute, String> {
        if index >= self.attributes.len() {
            return Err("Attribute not found".to_owned());
        }
        if self.attributes[index].required {
            return Err("Attribute is required and cannot be removed".to_owned());
        }
        Ok(self.attributes.remove(index))
    }
    pub fn rename(&mut self, index: usize, name: &str) -> Result<(), String> {
        if index >= self.attributes.len() { return Err("Attribute not found".to_owned()); }
        if !self.attributes[index].name_editable().0 {
            return Err("Cannot modify name of required geometry attribute".to_owned());
        }
        let unique = self.unique_name(name);
        self.attributes[index].name = unique;
        Ok(())
    }
    pub fn lookup(&self, name: &str) -> Option<usize> {
        self.attributes.iter().position(|a| a.name == name)
    }
    pub fn color_attributes(&self) -> Vec<usize> {
        self.attributes.iter().enumerate()
            .filter(|(_, a)| matches!(a.domain, ATTR_DOMAIN_POINT | ATTR_DOMAIN_CORNER)
                && matches!(a.cd_type, CD_PROP_COLOR | CD_PROP_BYTE_COLOR))
            .map(|(i, _)| i).collect()
    }
    pub fn set_active_index(&mut self, value: i32) {
        self.active_index = value.max(-1);
    }
    pub fn active_index_range(&self) -> (i32, i32) {
        (-1, self.attributes.len() as i32)
    }
    pub fn active(&self) -> Option<usize> {
        self.active_name.as_deref().and_then(|n| self.lookup(n))
    }
    pub fn set_active(&mut self, index: Option<usize>) {
        self.active_name = index.and_then(|i| self.attributes.get(i)).map(|a| a.name.clone());
    }
    fn color_index(&self, name: &Option<String>) -> i32 {
        let colors = self.color_attributes();
        match name {
            Some(n) => colors.iter().position(|&i| self.attributes[i].name == *n)
                .map(|p| p as i32).unwrap_or(0),
            None => 0,
        }
    }
    pub fn active_color_index(&self) -> i32 { self.color_index(&self.active_color_name) }
    pub fn render_color_index(&self) -> i32 { self.color_index(&self.default_color_name) }
    pub fn set_active_color_index(&mut self, value: i32) -> Result<(), String> {
        let colors = self.color_attributes();
        match colors.get(value.max(0) as usize) {
            Some(&i) if value >= 0 => {
                self.active_color_name = Some(self.attributes[i].name.clone());
                Ok(())
            }
            _ => Err(format!("error setting active color index to {}", value)),
        }
    }
    pub fn set_render_color_index(&mut self, value: i32) -> Result<(), String> {
        let colors = self.color_attributes();
        match colors.get(value.max(0) as usize) {
            Some(&i) if value >= 0 => {
                self.default_color_name = Some(self.attributes[i].name.clone());
                Ok(())
            }
            _ => Err(format!("error setting render color index to {}", value)),
        }
    }
    pub fn set_default_color_name(&mut self, name: &str) {
        self.default_color_name = if name.is_empty() { None } else { Some(name.to_owned()) };
    }
    pub fn set_active_color_name(&mut self, name: &str) {
        self.active_color_name = if name.is_empty() { None } else { Some(name.to_owned()) };
    }
}
pub fn tag_any_attribute_changed(id_kind: &str) -> Option<&'static str> {
    match id_kind {
        "Curves" | "Mesh" | "GreasePencil" => Some("tag_topology_changed"),
        "PointCloud" => Some("tag_positions_and_radii_changed"),
        _ => None,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn refine_mapping() {
        assert_eq!(srna_by_custom_data_layer_type(CD_PROP_FLOAT3), Some("FloatVectorAttribute"));
        assert_eq!(srna_value_by_custom_data_layer_type(CD_PROP_BYTE_COLOR), Some("ByteColorAttributeValue"));
        assert_eq!(attr_type_to_custom_data_type(ATTR_TYPE_COLOR_FLOAT), Some(CD_PROP_COLOR));
        assert_eq!(enum_by_identifier(RNA_ENUM_ATTRIBUTE_TYPE_ITEMS, "BYTE_COLOR").unwrap().value, 17);
    }
    #[test]
    fn group_new_remove_color() {
        let mut g = AttributeGroup { owner: AttributeOwnerType::Mesh, ..Default::default() };
        g.domain_sizes[ATTR_DOMAIN_POINT as usize] = 3;
        let i = g.new_attribute("Col", CD_PROP_BYTE_COLOR, ATTR_DOMAIN_POINT).unwrap();
        assert_eq!(g.attributes[i].data.len(), 3);
        assert_eq!(g.active_color_name.as_deref(), Some("Col"));
        assert!(g.new_attribute("x", CD_PROP_FLOAT, ATTR_DOMAIN_CURVE).is_err());
        g.attributes[i].required = true;
        assert!(g.remove(i).is_err());
        assert_eq!(domain_itemf(AttributeOwnerType::Mesh, true)[0].name, "Vertex");
    }
    #[test]
    fn colors_and_internal() {
        assert_eq!(byte_color_srgb_set([1.0, 0.5, 0.0, 1.0]), [255, 128, 0, 255]);
        assert!((srgb_to_linear(1.0) - 1.0).abs() < 1e-6);
        assert!(!allow_procedural_attribute_access(".select_vert"));
        assert!(attribute_name_is_anonymous(".a_123"));
    }
}

