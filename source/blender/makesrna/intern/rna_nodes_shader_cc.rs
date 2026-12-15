//! Shader-node RNA definitions and runtime callbacks.
//!
//! Port of the upstream file: all node registrations, property metadata
//! with full builder chains, the enum tables defined in the file with
//! header-resolved values, and the runtime callbacks (mix/attribute/
//! vector-transform item filters, IES/script mode setters, script bytecode
//! accessors, active-output setter) over local stand-in types.

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_nodes_shader.cc";
pub const ORIGINAL_LINES: usize = 2198;
pub const STATUS: &str = "written-partial: real RNA runtime registration, blend-relative filepath conversion, render-engine script-node updates, and depsgraph/notifier side effects need the kernel/context";

/// One entry of an RNA enum item table. `value` is resolved from the
/// DNA/RNA headers; `value_symbol` keeps the original constant name so the
/// mapping stays auditable. Separator/heading rows use value -1/-2.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EnumItem {
    pub value: i64,
    pub value_symbol: &'static str,
    pub identifier: &'static str,
    pub icon_symbol: &'static str,
    pub name: &'static str,
    pub description: &'static str,
}

/// A named enum item table defined in this file.
#[derive(Clone, Copy, Debug)]
pub struct EnumTable {
    pub name: &'static str,
    pub defined_in: &'static str,
    pub items: &'static [EnumItem],
}

impl EnumTable {
    pub fn find_by_identifier(&self, identifier: &str) -> Option<&'static EnumItem> {
        self.items.iter().find(|item| item.identifier == identifier)
    }
    pub fn find_by_value(&self, value: i64) -> Option<&'static EnumItem> {
        self.items.iter().find(|item| item.value == value && !item.identifier.is_empty())
    }
    /// Real (non-separator, non-heading) items only.
    pub fn real_items(&self) -> impl Iterator<Item = &'static EnumItem> {
        self.items.iter().filter(|item| !item.identifier.is_empty())
    }
}

/// Look up an enum table defined in this file by its C++ variable name.
pub fn enum_table(name: &str) -> Option<&'static EnumTable> {
    ENUM_TABLES.iter().find(|table| table.name == name)
}

/// Filter enum items the way the runtime item callbacks do: keep the items
/// whose value passes `supported`, preserving table order.
pub fn filter_enum_items(
    items: &[EnumItem],
    supported: impl Fn(&EnumItem) -> bool,
) -> Vec<EnumItem> {
    items.iter().copied().filter(|item| supported(item)).collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PropKind {
    Bool,
    Int,
    Float,
    FloatArray,
    IntArray,
    BoolArray,
    String,
    Enum,
    EnumFlag,
    Pointer,
    Collection,
}

/// Metadata for one RNA property (or one function parameter): identifier,
/// kind, SDNA backing field, label/description, enum table, hard/soft
/// ranges, default, update callback, accessor callbacks, and the full
/// builder chain as (method, arguments) pairs so no flag is lost.
#[derive(Clone, Copy, Debug)]
pub struct PropertyDef {
    pub identifier: &'static str,
    pub kind: PropKind,
    /// Extra `add_*` arguments (array dimensions, subtype, ...), verbatim.
    pub extra_args: &'static str,
    pub sdna: Option<&'static str>,
    pub label: &'static str,
    pub description: &'static str,
    pub struct_type: Option<&'static str>,
    pub enum_items: Option<&'static str>,
    pub range: Option<(f64, f64)>,
    pub soft_range: Option<(f64, f64)>,
    pub default_value: &'static str,
    pub update: &'static str,
    pub funcs: &'static str,
    pub chain: &'static [(&'static str, &'static str)],
}

impl PropertyDef {
    pub fn has_chain_method(&self, method: &str) -> bool {
        self.chain.iter().any(|(name, _)| *name == method)
    }
    pub fn chain_arg(&self, method: &str) -> Option<&'static str> {
        self.chain.iter().find(|(name, _)| *name == method).map(|(_, arg)| *arg)
    }
    pub fn is_required(&self) -> bool {
        self.has_chain_method("required")
    }
    pub fn is_output(&self) -> bool {
        self.has_chain_method("function_output") || self.has_chain_method("output")
    }
    pub fn is_return(&self) -> bool {
        self.has_chain_method("function_return")
    }
    /// Clamp a numeric value to the hard range, as RNA does on assignment.
    pub fn clamp_f64(&self, value: f64) -> f64 {
        match self.range {
            Some((lo, hi)) => value.clamp(lo.min(hi), lo.max(hi)),
            None => value,
        }
    }
    pub fn clamp_i64(&self, value: i64) -> i64 {
        self.clamp_f64(value as f64) as i64
    }
}

/// One RNA function: identifier, C callback name, description, builder
/// chain (use_context/use_reports/...) and its parameters.
#[derive(Clone, Copy, Debug)]
pub struct FunctionDef {
    pub identifier: &'static str,
    pub callback: &'static str,
    pub description: &'static str,
    pub chain: &'static [(&'static str, &'static str)],
    pub params: &'static [PropertyDef],
}

impl FunctionDef {
    pub fn param(&self, identifier: &str) -> Option<&'static PropertyDef> {
        self.params.iter().find(|param| param.identifier == identifier)
    }
    pub fn required_params(&self) -> impl Iterator<Item = &'static PropertyDef> {
        self.params.iter().filter(|param| param.is_required())
    }
}

/// One struct definition group: either a named struct created with
/// `add_struct`, or the properties a `def_*` function adds to the struct
/// passed in (then `name` is empty and `defined_by` names the function).
#[derive(Clone, Copy, Debug)]
pub struct StructDef {
    pub name: &'static str,
    pub base: Option<&'static str>,
    pub defined_by: &'static str,
    pub sdna_from: Option<(&'static str, &'static str)>,
    pub sdna: Option<&'static str>,
    pub label: &'static str,
    pub description: &'static str,
    pub icon: &'static str,
    pub chain: &'static [(&'static str, &'static str)],
    pub properties: &'static [PropertyDef],
    pub functions: &'static [FunctionDef],
    /// Helper definition calls made while building this struct, as
    /// (function, arguments) — e.g. item-array common functions.
    pub helper_calls: &'static [(&'static str, &'static str)],
}

impl StructDef {
    pub fn property(&self, identifier: &str) -> Option<&'static PropertyDef> {
        self.properties.iter().find(|prop| prop.identifier == identifier)
    }
    pub fn function(&self, identifier: &str) -> Option<&'static FunctionDef> {
        self.functions.iter().find(|func| func.identifier == identifier)
    }
}

/// A `define(base, struct, def_fn)` node registration.
#[derive(Clone, Copy, Debug)]
pub struct Registration {
    pub base: &'static str,
    pub struct_name: &'static str,
    pub define_fn: Option<&'static str>,
}

pub fn struct_def(name: &str) -> Option<&'static StructDef> {
    STRUCT_DEFS.iter().find(|def| def.name == name && !name.is_empty())
}

pub fn def_group(define_fn: &str) -> Option<&'static StructDef> {
    STRUCT_DEFS.iter().find(|def| def.defined_by == define_fn && def.name.is_empty())
}

pub fn registration(struct_name: &str) -> Option<&'static Registration> {
    REGISTRATIONS.iter().find(|reg| reg.struct_name == struct_name)
}

/// Properties a registration contributes: the named struct's own properties
/// plus those added by its `def_*` function, in definition order.
pub fn registration_properties(struct_name: &str) -> Vec<&'static PropertyDef> {
    let mut out = Vec::new();
    if let Some(def) = struct_def(struct_name) {
        out.extend(def.properties.iter());
    }
    if let Some(reg) = registration(struct_name) {
        if let Some(fn_name) = reg.define_fn {
            if let Some(group) = def_group(fn_name) {
                out.extend(group.properties.iter());
            }
        }
    }
    out
}

pub const ENUM_TABLES: &[EnumTable] = &[
    EnumTable { name: "rna_enum_mapping_type_items_data", defined_in: "", items: &[
        EnumItem { value: 0, value_symbol: "NODE_MAPPING_TYPE_POINT", identifier: "POINT", icon_symbol: "0", name: "Point", description: "Transform a point" },
        EnumItem { value: 1, value_symbol: "NODE_MAPPING_TYPE_TEXTURE", identifier: "TEXTURE", icon_symbol: "0", name: "Texture", description: "Transform a texture by inverse mapping the texture coordinate" },
        EnumItem { value: 2, value_symbol: "NODE_MAPPING_TYPE_VECTOR", identifier: "VECTOR", icon_symbol: "0", name: "Vector", description: "Transform a direction vector (Location is ignored)" },
        EnumItem { value: 3, value_symbol: "NODE_MAPPING_TYPE_NORMAL", identifier: "NORMAL", icon_symbol: "0", name: "Normal", description: "Transform a unit normal vector (Location is ignored)" },
    ] },
    EnumTable { name: "rna_enum_vector_rotate_type_items", defined_in: "", items: &[
        EnumItem { value: 0, value_symbol: "NODE_VECTOR_ROTATE_TYPE_AXIS", identifier: "AXIS_ANGLE", icon_symbol: "0", name: "Axis Angle", description: "Rotate a point using axis angle" },
        EnumItem { value: 1, value_symbol: "NODE_VECTOR_ROTATE_TYPE_AXIS_X", identifier: "X_AXIS", icon_symbol: "0", name: "X Axis", description: "Rotate a point using X axis" },
        EnumItem { value: 2, value_symbol: "NODE_VECTOR_ROTATE_TYPE_AXIS_Y", identifier: "Y_AXIS", icon_symbol: "0", name: "Y Axis", description: "Rotate a point using Y axis" },
        EnumItem { value: 3, value_symbol: "NODE_VECTOR_ROTATE_TYPE_AXIS_Z", identifier: "Z_AXIS", icon_symbol: "0", name: "Z Axis", description: "Rotate a point using Z axis" },
        EnumItem { value: 4, value_symbol: "NODE_VECTOR_ROTATE_TYPE_EULER_XYZ", identifier: "EULER_XYZ", icon_symbol: "0", name: "Euler", description: "Rotate a point using XYZ order" },
    ] },
    EnumTable { name: "rna_enum_node_vec_math_items_data", defined_in: "", items: &[
        EnumItem { value: 0, value_symbol: "NODE_VECTOR_MATH_ADD", identifier: "ADD", icon_symbol: "0", name: "Add", description: "A + B" },
        EnumItem { value: 1, value_symbol: "NODE_VECTOR_MATH_SUBTRACT", identifier: "SUBTRACT", icon_symbol: "0", name: "Subtract", description: "A - B" },
        EnumItem { value: 2, value_symbol: "NODE_VECTOR_MATH_MULTIPLY", identifier: "MULTIPLY", icon_symbol: "0", name: "Multiply", description: "Entry-wise multiply" },
        EnumItem { value: 3, value_symbol: "NODE_VECTOR_MATH_DIVIDE", identifier: "DIVIDE", icon_symbol: "0", name: "Divide", description: "Entry-wise divide" },
        EnumItem { value: 26, value_symbol: "NODE_VECTOR_MATH_MULTIPLY_ADD", identifier: "MULTIPLY_ADD", icon_symbol: "0", name: "Multiply Add", description: "A * B + C" },
        EnumItem { value: -1, value_symbol: "RNA_ENUM_ITEM_SEPR", identifier: "", icon_symbol: "0", name: "", description: "" },
        EnumItem { value: 4, value_symbol: "NODE_VECTOR_MATH_CROSS_PRODUCT", identifier: "CROSS_PRODUCT", icon_symbol: "0", name: "Cross Product", description: "A cross B" },
        EnumItem { value: 5, value_symbol: "NODE_VECTOR_MATH_PROJECT", identifier: "PROJECT", icon_symbol: "0", name: "Project", description: "Project A onto B" },
        EnumItem { value: 6, value_symbol: "NODE_VECTOR_MATH_REFLECT", identifier: "REFLECT", icon_symbol: "0", name: "Reflect", description: "Reflect A around the normal B. B does not need to be normalized." },
        EnumItem { value: 24, value_symbol: "NODE_VECTOR_MATH_REFRACT", identifier: "REFRACT", icon_symbol: "0", name: "Refract", description: "For a given incident vector A, surface normal B and ratio of indices of refraction, Ior, refract returns the refraction vector, R" },
        EnumItem { value: 25, value_symbol: "NODE_VECTOR_MATH_FACEFORWARD", identifier: "FACEFORWARD", icon_symbol: "0", name: "Faceforward", description: "Orients a vector A to point away from a surface B as defined by its normal C. Returns (dot(B, C) < 0) ? A : -A" },
        EnumItem { value: 7, value_symbol: "NODE_VECTOR_MATH_DOT_PRODUCT", identifier: "DOT_PRODUCT", icon_symbol: "0", name: "Dot Product", description: "A dot B" },
        EnumItem { value: -1, value_symbol: "RNA_ENUM_ITEM_SEPR", identifier: "", icon_symbol: "0", name: "", description: "" },
        EnumItem { value: 8, value_symbol: "NODE_VECTOR_MATH_DISTANCE", identifier: "DISTANCE", icon_symbol: "0", name: "Distance", description: "Distance between A and B" },
        EnumItem { value: 9, value_symbol: "NODE_VECTOR_MATH_LENGTH", identifier: "LENGTH", icon_symbol: "0", name: "Length", description: "Length of A" },
        EnumItem { value: 10, value_symbol: "NODE_VECTOR_MATH_SCALE", identifier: "SCALE", icon_symbol: "0", name: "Scale", description: "A multiplied by Scale" },
        EnumItem { value: 11, value_symbol: "NODE_VECTOR_MATH_NORMALIZE", identifier: "NORMALIZE", icon_symbol: "0", name: "Normalize", description: "Normalize A" },
        EnumItem { value: -1, value_symbol: "RNA_ENUM_ITEM_SEPR", identifier: "", icon_symbol: "0", name: "", description: "" },
        EnumItem { value: 17, value_symbol: "NODE_VECTOR_MATH_ABSOLUTE", identifier: "ABSOLUTE", icon_symbol: "0", name: "Absolute", description: "Entry-wise absolute" },
        EnumItem { value: 27, value_symbol: "NODE_VECTOR_MATH_POWER", identifier: "POWER", icon_symbol: "0", name: "Power", description: "Entry-wise power" },
        EnumItem { value: 28, value_symbol: "NODE_VECTOR_MATH_SIGN", identifier: "SIGN", icon_symbol: "0", name: "Sign", description: "Entry-wise sign" },
        EnumItem { value: 18, value_symbol: "NODE_VECTOR_MATH_MINIMUM", identifier: "MINIMUM", icon_symbol: "0", name: "Minimum", description: "Entry-wise minimum" },
        EnumItem { value: 19, value_symbol: "NODE_VECTOR_MATH_MAXIMUM", identifier: "MAXIMUM", icon_symbol: "0", name: "Maximum", description: "Entry-wise maximum" },
        EnumItem { value: 29, value_symbol: "NODE_VECTOR_MATH_ROUND", identifier: "ROUND", icon_symbol: "0", name: "Round", description: "Entry-wise round to the nearest integer. Round upward if the fraction part is 0.5" },
        EnumItem { value: 13, value_symbol: "NODE_VECTOR_MATH_FLOOR", identifier: "FLOOR", icon_symbol: "0", name: "Floor", description: "Entry-wise floor" },
        EnumItem { value: 14, value_symbol: "NODE_VECTOR_MATH_CEIL", identifier: "CEIL", icon_symbol: "0", name: "Ceil", description: "Entry-wise ceil" },
        EnumItem { value: 16, value_symbol: "NODE_VECTOR_MATH_FRACTION", identifier: "FRACTION", icon_symbol: "0", name: "Fraction", description: "The fraction part of A entry-wise" },
        EnumItem { value: 15, value_symbol: "NODE_VECTOR_MATH_MODULO", identifier: "MODULO", icon_symbol: "0", name: "Modulo", description: "Entry-wise modulo using fmod(A,B)" },
        EnumItem { value: 20, value_symbol: "NODE_VECTOR_MATH_WRAP", identifier: "WRAP", icon_symbol: "0", name: "Wrap", description: "Entry-wise wrap(A,B)" },
        EnumItem { value: 12, value_symbol: "NODE_VECTOR_MATH_SNAP", identifier: "SNAP", icon_symbol: "0", name: "Snap", description: "Round A to the largest integer multiple of B less than or equal A" },
        EnumItem { value: -1, value_symbol: "RNA_ENUM_ITEM_SEPR", identifier: "", icon_symbol: "0", name: "", description: "" },
        EnumItem { value: 21, value_symbol: "NODE_VECTOR_MATH_SINE", identifier: "SINE", icon_symbol: "0", name: "Sine", description: "Entry-wise sin(A)" },
        EnumItem { value: 22, value_symbol: "NODE_VECTOR_MATH_COSINE", identifier: "COSINE", icon_symbol: "0", name: "Cosine", description: "Entry-wise cos(A)" },
        EnumItem { value: 23, value_symbol: "NODE_VECTOR_MATH_TANGENT", identifier: "TANGENT", icon_symbol: "0", name: "Tangent", description: "Entry-wise tan(A)" },
    ] },
    EnumTable { name: "rna_enum_node_map_range_items_data", defined_in: "", items: &[
        EnumItem { value: 0, value_symbol: "NODE_MAP_RANGE_LINEAR", identifier: "LINEAR", icon_symbol: "0", name: "Linear", description: "Linear interpolation between From Min and From Max values" },
        EnumItem { value: 1, value_symbol: "NODE_MAP_RANGE_STEPPED", identifier: "STEPPED", icon_symbol: "0", name: "Stepped Linear", description: "Stepped linear interpolation between From Min and From Max values" },
        EnumItem { value: 2, value_symbol: "NODE_MAP_RANGE_SMOOTHSTEP", identifier: "SMOOTHSTEP", icon_symbol: "0", name: "Smooth Step", description: "Smooth Hermite edge interpolation between From Min and From Max values" },
        EnumItem { value: 3, value_symbol: "NODE_MAP_RANGE_SMOOTHERSTEP", identifier: "SMOOTHERSTEP", icon_symbol: "0", name: "Smoother Step", description: "Smoother Hermite edge interpolation between From Min and From Max values" },
    ] },
    EnumTable { name: "rna_enum_node_clamp_items_data", defined_in: "", items: &[
        EnumItem { value: 0, value_symbol: "NODE_CLAMP_MINMAX", identifier: "MINMAX", icon_symbol: "0", name: "Min Max", description: "Constrain value between min and max" },
        EnumItem { value: 1, value_symbol: "NODE_CLAMP_RANGE", identifier: "RANGE", icon_symbol: "0", name: "Range", description: "Constrain value between min and max, swapping arguments when min > max" },
    ] },
    EnumTable { name: "rna_enum_node_tex_dimensions_items", defined_in: "", items: &[
        EnumItem { value: 1, value_symbol: "1", identifier: "1D", icon_symbol: "0", name: "1D", description: "Use the scalar value W as input" },
        EnumItem { value: 2, value_symbol: "2", identifier: "2D", icon_symbol: "0", name: "2D", description: "Use the 2D vector (X, Y) as input. The Z component is ignored." },
        EnumItem { value: 3, value_symbol: "3", identifier: "3D", icon_symbol: "0", name: "3D", description: "Use the 3D vector (X, Y, Z) as input" },
        EnumItem { value: 4, value_symbol: "4", identifier: "4D", icon_symbol: "0", name: "4D", description: "Use the 4D vector (X, Y, Z, W) as input" },
    ] },
    EnumTable { name: "rna_enum_mix_data_type_items", defined_in: "", items: &[
        EnumItem { value: 0, value_symbol: "SOCK_FLOAT", identifier: "FLOAT", icon_symbol: "ICON_NODE_SOCKET_FLOAT", name: "Float", description: "" },
        EnumItem { value: 1, value_symbol: "SOCK_VECTOR", identifier: "VECTOR", icon_symbol: "ICON_NODE_SOCKET_VECTOR", name: "Vector", description: "" },
        EnumItem { value: 2, value_symbol: "SOCK_RGBA", identifier: "RGBA", icon_symbol: "ICON_NODE_SOCKET_RGBA", name: "Color", description: "" },
        EnumItem { value: 14, value_symbol: "SOCK_ROTATION", identifier: "ROTATION", icon_symbol: "ICON_NODE_SOCKET_ROTATION", name: "Rotation", description: "" },
    ] },
    EnumTable { name: "rna_enum_shader_attribute_type_items", defined_in: "", items: &[
        EnumItem { value: 0, value_symbol: "SHD_ATTRIBUTE_GEOMETRY", identifier: "GEOMETRY", icon_symbol: "0", name: "Geometry", description: "The attribute is associated with the object geometry, and its value varies from vertex to vertex, or within the object volume" },
        EnumItem { value: 1, value_symbol: "SHD_ATTRIBUTE_OBJECT", identifier: "OBJECT", icon_symbol: "0", name: "Object", description: "The attribute is associated with the object or mesh data-block itself, and its value is uniform" },
        EnumItem { value: 2, value_symbol: "SHD_ATTRIBUTE_INSTANCER", identifier: "INSTANCER", icon_symbol: "0", name: "Instancer", description: "The attribute is associated with the instancer particle system or object, falling back to the Object mode if the attribute isn't found, or the object is not instanced" },
        EnumItem { value: 3, value_symbol: "SHD_ATTRIBUTE_VIEW_LAYER", identifier: "VIEW_LAYER", icon_symbol: "0", name: "View Layer", description: "The attribute is associated with the View Layer, Scene or World that is being rendered" },
        EnumItem { value: 4, value_symbol: "SHD_ATTRIBUTE_LIGHT", identifier: "LIGHT", icon_symbol: "0", name: "Light", description: "The attribute is associated with the Light that is being rendered" },
    ] },
    EnumTable { name: "rna_enum_shader_vect_transform_space_items", defined_in: "", items: &[
        EnumItem { value: 0, value_symbol: "SHD_VECT_TRANSFORM_SPACE_WORLD", identifier: "WORLD", icon_symbol: "0", name: "World", description: "" },
        EnumItem { value: 1, value_symbol: "SHD_VECT_TRANSFORM_SPACE_OBJECT", identifier: "OBJECT", icon_symbol: "0", name: "Object", description: "" },
        EnumItem { value: 2, value_symbol: "SHD_VECT_TRANSFORM_SPACE_CAMERA", identifier: "CAMERA", icon_symbol: "0", name: "Camera", description: "" },
        EnumItem { value: 3, value_symbol: "SHD_VECT_TRANSFORM_SPACE_LIGHT", identifier: "LIGHT", icon_symbol: "0", name: "Light", description: "" },
    ] },
    EnumTable { name: "node_metallic_distribution_items", defined_in: "", items: &[
        EnumItem { value: 0, value_symbol: "SHD_GLOSSY_BECKMANN", identifier: "BECKMANN", icon_symbol: "0", name: "Beckmann", description: "" },
        EnumItem { value: 2, value_symbol: "SHD_GLOSSY_GGX", identifier: "GGX", icon_symbol: "0", name: "GGX", description: "" },
        EnumItem { value: 4, value_symbol: "SHD_GLOSSY_MULTI_GGX", identifier: "MULTI_GGX", icon_symbol: "0", name: "Multiscatter GGX", description: "GGX with additional correction to account for multiple scattering, preserve energy and prevent unexpected darkening at high roughness" },
    ] },
    EnumTable { name: "node_metallic_fresnel_type_items", defined_in: "", items: &[
        EnumItem { value: 0, value_symbol: "SHD_PHYSICAL_CONDUCTOR", identifier: "PHYSICAL_CONDUCTOR", icon_symbol: "0", name: "Physical Conductor", description: "Fresnel conductor based on the complex refractive index per color channel" },
        EnumItem { value: 1, value_symbol: "SHD_CONDUCTOR_F82", identifier: "F82", icon_symbol: "0", name: "F82 Tint", description: "An approximation of the Fresnel conductor curve based on the colors at perpendicular and near-grazing (roughly 82°) angles" },
    ] },
    EnumTable { name: "node_glossy_items", defined_in: "", items: &[
        EnumItem { value: 0, value_symbol: "SHD_GLOSSY_BECKMANN", identifier: "BECKMANN", icon_symbol: "0", name: "Beckmann", description: "" },
        EnumItem { value: 2, value_symbol: "SHD_GLOSSY_GGX", identifier: "GGX", icon_symbol: "0", name: "GGX", description: "" },
        EnumItem { value: 3, value_symbol: "SHD_GLOSSY_ASHIKHMIN_SHIRLEY", identifier: "ASHIKHMIN_SHIRLEY", icon_symbol: "0", name: "Ashikhmin-Shirley", description: "" },
        EnumItem { value: 4, value_symbol: "SHD_GLOSSY_MULTI_GGX", identifier: "MULTI_GGX", icon_symbol: "0", name: "Multiscatter GGX", description: "GGX with additional correction to account for multiple scattering, preserve energy and prevent unexpected darkening at high roughness" },
    ] },
    EnumTable { name: "node_glass_items", defined_in: "", items: &[
        EnumItem { value: 0, value_symbol: "SHD_GLOSSY_BECKMANN", identifier: "BECKMANN", icon_symbol: "0", name: "Beckmann", description: "" },
        EnumItem { value: 2, value_symbol: "SHD_GLOSSY_GGX", identifier: "GGX", icon_symbol: "0", name: "GGX", description: "" },
        EnumItem { value: 4, value_symbol: "SHD_GLOSSY_MULTI_GGX", identifier: "MULTI_GGX", icon_symbol: "0", name: "Multiscatter GGX", description: "GGX with additional correction to account for multiple scattering, preserve energy and prevent unexpected darkening at high roughness" },
    ] },
    EnumTable { name: "node_refraction_items", defined_in: "", items: &[
        EnumItem { value: 0, value_symbol: "SHD_GLOSSY_BECKMANN", identifier: "BECKMANN", icon_symbol: "0", name: "Beckmann", description: "" },
        EnumItem { value: 2, value_symbol: "SHD_GLOSSY_GGX", identifier: "GGX", icon_symbol: "0", name: "GGX", description: "" },
    ] },
    EnumTable { name: "node_sheen_items", defined_in: "", items: &[
        EnumItem { value: 0, value_symbol: "SHD_SHEEN_ASHIKHMIN", identifier: "ASHIKHMIN", icon_symbol: "0", name: "Ashikhmin", description: "Classic Ashikhmin velvet (legacy model)" },
        EnumItem { value: 1, value_symbol: "SHD_SHEEN_MICROFIBER", identifier: "MICROFIBER", icon_symbol: "0", name: "Microfiber", description: "Microflake-based model of multiple scattering between normal-oriented fibers" },
    ] },
    EnumTable { name: "node_toon_items", defined_in: "", items: &[
        EnumItem { value: 0, value_symbol: "SHD_TOON_DIFFUSE", identifier: "DIFFUSE", icon_symbol: "0", name: "Diffuse", description: "Use diffuse BSDF" },
        EnumItem { value: 1, value_symbol: "SHD_TOON_GLOSSY", identifier: "GLOSSY", icon_symbol: "0", name: "Glossy", description: "Use glossy BSDF" },
    ] },
    EnumTable { name: "node_hair_items", defined_in: "", items: &[
        EnumItem { value: 0, value_symbol: "SHD_HAIR_REFLECTION", identifier: "Reflection", icon_symbol: "0", name: "Reflection", description: "The light that bounces off the surface of the hair" },
        EnumItem { value: 1, value_symbol: "SHD_HAIR_TRANSMISSION", identifier: "Transmission", icon_symbol: "0", name: "Transmission", description: "The light that passes through the hair and exits on the other side" },
    ] },
    EnumTable { name: "node_principled_hair_model_items", defined_in: "", items: &[
        EnumItem { value: 0, value_symbol: "SHD_PRINCIPLED_HAIR_CHIANG", identifier: "CHIANG", icon_symbol: "0", name: "Chiang", description: "Near-field hair scattering model by Chiang et al. 2016, suitable for close-up looks, but is more noisy when viewing from a distance." },
        EnumItem { value: 1, value_symbol: "SHD_PRINCIPLED_HAIR_HUANG", identifier: "HUANG", icon_symbol: "0", name: "Huang", description: "Multi-scale hair scattering model by Huang et al. 2022, suitable for viewing both up close and from a distance, supports elliptical cross-sections and has more precise highlight in forward scattering directions." },
    ] },
    EnumTable { name: "node_principled_hair_parametrization_items", defined_in: "", items: &[
        EnumItem { value: 2, value_symbol: "SHD_PRINCIPLED_HAIR_DIRECT_ABSORPTION", identifier: "ABSORPTION", icon_symbol: "0", name: "Absorption Coefficient", description: "Directly set the absorption coefficient \"sigma_a\" (this is not the most intuitive way to color hair)" },
        EnumItem { value: 1, value_symbol: "SHD_PRINCIPLED_HAIR_PIGMENT_CONCENTRATION", identifier: "MELANIN", icon_symbol: "0", name: "Melanin Concentration", description: "Define the melanin concentrations below to get the most realistic-looking hair (you can get the concentrations for different types of hair online)" },
        EnumItem { value: 0, value_symbol: "SHD_PRINCIPLED_HAIR_REFLECTANCE", identifier: "COLOR", icon_symbol: "0", name: "Direct Coloring", description: "Choose the color of your preference, and the shader will approximate the absorption coefficient to render lookalike hair" },
    ] },
    EnumTable { name: "node_script_mode_items", defined_in: "", items: &[
        EnumItem { value: 0, value_symbol: "NODE_SCRIPT_INTERNAL", identifier: "INTERNAL", icon_symbol: "0", name: "Internal", description: "Use internal text data-block" },
        EnumItem { value: 1, value_symbol: "NODE_SCRIPT_EXTERNAL", identifier: "EXTERNAL", icon_symbol: "0", name: "External", description: "Use external .osl or .oso file" },
    ] },
    EnumTable { name: "node_ies_mode_items", defined_in: "", items: &[
        EnumItem { value: 0, value_symbol: "NODE_IES_INTERNAL", identifier: "INTERNAL", icon_symbol: "0", name: "Internal", description: "Use internal text data-block" },
        EnumItem { value: 1, value_symbol: "NODE_IES_EXTERNAL", identifier: "EXTERNAL", icon_symbol: "0", name: "External", description: "Use external .ies file" },
    ] },
    EnumTable { name: "node_principled_distribution_items", defined_in: "", items: &[
        EnumItem { value: 2, value_symbol: "SHD_GLOSSY_GGX", identifier: "GGX", icon_symbol: "0", name: "GGX", description: "" },
        EnumItem { value: 4, value_symbol: "SHD_GLOSSY_MULTI_GGX", identifier: "MULTI_GGX", icon_symbol: "0", name: "Multiscatter GGX", description: "GGX with additional correction to account for multiple scattering, preserve energy and prevent unexpected darkening at high roughness" },
    ] },
    EnumTable { name: "node_light_evaluation_mode_items", defined_in: "", items: &[
        EnumItem { value: 0, value_symbol: "SHD_LIGHT_EVAL_DIFFUSE", identifier: "DIFFUSE", icon_symbol: "0", name: "Diffuse", description: "" },
        EnumItem { value: 1, value_symbol: "SHD_LIGHT_EVAL_GLOSSY", identifier: "GLOSSY", icon_symbol: "0", name: "Glossy", description: "" },
    ] },
    EnumTable { name: "node_subsurface_method_items", defined_in: "", items: &[
        EnumItem { value: 3, value_symbol: "SHD_SUBSURFACE_BURLEY", identifier: "BURLEY", icon_symbol: "0", name: "Christensen-Burley", description: "Approximation to physically based volume scattering" },
        EnumItem { value: 6, value_symbol: "SHD_SUBSURFACE_RANDOM_WALK", identifier: "RANDOM_WALK", icon_symbol: "0", name: "Random Walk", description: "Volumetric approximation to physically based volume scattering, using the scattering radius as specified" },
        EnumItem { value: 5, value_symbol: "SHD_SUBSURFACE_RANDOM_WALK_SKIN", identifier: "RANDOM_WALK_SKIN", icon_symbol: "0", name: "Random Walk (Skin)", description: "Volumetric approximation to physically based volume scattering, with scattering radius automatically adjusted to match color textures. Designed for skin shading." },
        EnumItem { value: 4, value_symbol: "SHD_SUBSURFACE_RANDOM_WALK_LEGACY", identifier: "RANDOM_WALK_LEGACY", icon_symbol: "0", name: "Random Walk (Legacy)", description: "Volumetric approximation to physically based volume scattering, using the scattering radius as specified" },
    ] },
    EnumTable { name: "node_scatter_phase_items", defined_in: "", items: &[
        EnumItem { value: 0, value_symbol: "SHD_PHASE_HENYEY_GREENSTEIN", identifier: "HENYEY_GREENSTEIN", icon_symbol: "0", name: "Henyey-Greenstein", description: "Henyey-Greenstein, default phase function for the scattering of light" },
        EnumItem { value: 1, value_symbol: "SHD_PHASE_FOURNIER_FORAND", identifier: "FOURNIER_FORAND", icon_symbol: "0", name: "Fournier-Forand", description: "Fournier-Forand phase function, used for the scattering of light in underwater environments" },
        EnumItem { value: 2, value_symbol: "SHD_PHASE_DRAINE", identifier: "DRAINE", icon_symbol: "0", name: "Draine", description: "Draine phase functions, mostly used for the scattering of light in interstellar dust" },
        EnumItem { value: 3, value_symbol: "SHD_PHASE_RAYLEIGH", identifier: "RAYLEIGH", icon_symbol: "0", name: "Rayleigh", description: "Rayleigh phase function, mostly used for particles smaller than the wavelength of light, such as scattering of sunlight in earth's atmosphere" },
        EnumItem { value: 4, value_symbol: "SHD_PHASE_MIE", identifier: "MIE", icon_symbol: "0", name: "Mie", description: "Approximation of Mie scattering in water droplets, used for scattering in clouds and fog" },
    ] },
    EnumTable { name: "rna_enum_data_type_items", defined_in: "def_map_range", items: &[
        EnumItem { value: 10, value_symbol: "CD_PROP_FLOAT", identifier: "FLOAT", icon_symbol: "ICON_NODE_SOCKET_FLOAT", name: "Float", description: "Floating-point value" },
        EnumItem { value: 48, value_symbol: "CD_PROP_FLOAT3", identifier: "FLOAT_VECTOR", icon_symbol: "ICON_NODE_SOCKET_VECTOR", name: "Vector", description: "3D vector with floating-point values" },
    ] },
    EnumTable { name: "rna_enum_mix_mode_items", defined_in: "def_sh_mix", items: &[
        EnumItem { value: 0, value_symbol: "NODE_MIX_MODE_UNIFORM", identifier: "UNIFORM", icon_symbol: "0", name: "Uniform", description: "Use a single factor for all components" },
        EnumItem { value: 1, value_symbol: "NODE_MIX_MODE_NON_UNIFORM", identifier: "NON_UNIFORM", icon_symbol: "0", name: "Non-Uniform", description: "Per component factor" },
    ] },
    EnumTable { name: "prop_sky_type", defined_in: "def_sh_tex_sky", items: &[
        EnumItem { value: 2, value_symbol: "SHD_SKY_SINGLE_SCATTERING", identifier: "SINGLE_SCATTERING", icon_symbol: "0", name: "Single Scattering", description: "Single scattering sky model" },
        EnumItem { value: 3, value_symbol: "SHD_SKY_MULTIPLE_SCATTERING", identifier: "MULTIPLE_SCATTERING", icon_symbol: "0", name: "Multiple Scattering", description: "Multiple scattering sky model (more accurate)" },
        EnumItem { value: 0, value_symbol: "SHD_SKY_PREETHAM", identifier: "PREETHAM", icon_symbol: "0", name: "Preetham", description: "Preetham 1999 (Legacy)" },
        EnumItem { value: 1, value_symbol: "SHD_SKY_HOSEK", identifier: "HOSEK_WILKIE", icon_symbol: "0", name: "Hosek / Wilkie", description: "Hosek / Wilkie 2012 (Legacy)" },
    ] },
    EnumTable { name: "sh_tex_prop_interpolation_items", defined_in: "", items: &[
        EnumItem { value: 0, value_symbol: "SHD_INTERP_LINEAR", identifier: "Linear", icon_symbol: "0", name: "Linear", description: "Linear interpolation" },
        EnumItem { value: 1, value_symbol: "SHD_INTERP_CLOSEST", identifier: "Closest", icon_symbol: "0", name: "Closest", description: "No interpolation (sample closest texel)" },
        EnumItem { value: 2, value_symbol: "SHD_INTERP_CUBIC", identifier: "Cubic", icon_symbol: "0", name: "Cubic", description: "Cubic interpolation" },
        EnumItem { value: 3, value_symbol: "SHD_INTERP_SMART", identifier: "Smart", icon_symbol: "0", name: "Smart", description: "Bicubic when magnifying, else bilinear (OSL only)" },
    ] },
    EnumTable { name: "prop_projection_items", defined_in: "def_sh_tex_environment", items: &[
        EnumItem { value: 0, value_symbol: "SHD_PROJ_EQUIRECTANGULAR", identifier: "EQUIRECTANGULAR", icon_symbol: "0", name: "Equirectangular", description: "Equirectangular or latitude-longitude projection" },
        EnumItem { value: 1, value_symbol: "SHD_PROJ_MIRROR_BALL", identifier: "MIRROR_BALL", icon_symbol: "0", name: "Mirror Ball", description: "Projection from an orthographic photo of a mirror ball" },
    ] },
    EnumTable { name: "prop_gabor_types", defined_in: "def_sh_tex_gabor", items: &[
        EnumItem { value: 0, value_symbol: "SHD_GABOR_TYPE_2D", identifier: "2D", icon_symbol: "0", name: "2D", description: "Use the 2D vector (X, Y) as input. The Z component is ignored." },
        EnumItem { value: 1, value_symbol: "SHD_GABOR_TYPE_3D", identifier: "3D", icon_symbol: "0", name: "3D", description: "Use the 3D vector (X, Y, Z) as input" },
    ] },
    EnumTable { name: "prop_projection_items", defined_in: "def_sh_tex_image", items: &[
        EnumItem { value: 0, value_symbol: "SHD_PROJ_FLAT", identifier: "FLAT", icon_symbol: "0", name: "Flat", description: "Image is projected flat using the X and Y coordinates of the texture vector" },
        EnumItem { value: 1, value_symbol: "SHD_PROJ_BOX", identifier: "BOX", icon_symbol: "0", name: "Box", description: "Image is projected using different components for each side of the object space bounding box" },
        EnumItem { value: 2, value_symbol: "SHD_PROJ_SPHERE", identifier: "SPHERE", icon_symbol: "0", name: "Sphere", description: "Image is projected spherically using the Z axis as central" },
        EnumItem { value: 3, value_symbol: "SHD_PROJ_TUBE", identifier: "TUBE", icon_symbol: "0", name: "Tube", description: "Image is projected from the tube using the Z axis as central" },
    ] },
    EnumTable { name: "prop_gradient_type", defined_in: "def_sh_tex_gradient", items: &[
        EnumItem { value: 0, value_symbol: "SHD_BLEND_LINEAR", identifier: "LINEAR", icon_symbol: "0", name: "Linear", description: "Create a linear progression" },
        EnumItem { value: 1, value_symbol: "SHD_BLEND_QUADRATIC", identifier: "QUADRATIC", icon_symbol: "0", name: "Quadratic", description: "Create a quadratic progression" },
        EnumItem { value: 2, value_symbol: "SHD_BLEND_EASING", identifier: "EASING", icon_symbol: "0", name: "Easing", description: "Create a progression easing from one step to the next" },
        EnumItem { value: 3, value_symbol: "SHD_BLEND_DIAGONAL", identifier: "DIAGONAL", icon_symbol: "0", name: "Diagonal", description: "Create a diagonal progression" },
        EnumItem { value: 6, value_symbol: "SHD_BLEND_SPHERICAL", identifier: "SPHERICAL", icon_symbol: "0", name: "Spherical", description: "Create a spherical progression" },
        EnumItem { value: 5, value_symbol: "SHD_BLEND_QUADRATIC_SPHERE", identifier: "QUADRATIC_SPHERE", icon_symbol: "0", name: "Quadratic Sphere", description: "Create a quadratic progression in the shape of a sphere" },
        EnumItem { value: 4, value_symbol: "SHD_BLEND_RADIAL", identifier: "RADIAL", icon_symbol: "0", name: "Radial", description: "Create a radial progression" },
    ] },
    EnumTable { name: "prop_noise_type", defined_in: "def_sh_tex_noise", items: &[
        EnumItem { value: 0, value_symbol: "SHD_NOISE_MULTIFRACTAL", identifier: "MULTIFRACTAL", icon_symbol: "0", name: "Multifractal", description: "More uneven result (varies with location), more similar to a real terrain" },
        EnumItem { value: 3, value_symbol: "SHD_NOISE_RIDGED_MULTIFRACTAL", identifier: "RIDGED_MULTIFRACTAL", icon_symbol: "0", name: "Ridged Multifractal", description: "Create sharp peaks" },
        EnumItem { value: 2, value_symbol: "SHD_NOISE_HYBRID_MULTIFRACTAL", identifier: "HYBRID_MULTIFRACTAL", icon_symbol: "0", name: "Hybrid Multifractal", description: "Create peaks and valleys with different roughness values" },
        EnumItem { value: 1, value_symbol: "SHD_NOISE_FBM", identifier: "FBM", icon_symbol: "0", name: "fBM", description: "The standard fractal Perlin noise" },
        EnumItem { value: 4, value_symbol: "SHD_NOISE_HETERO_TERRAIN", identifier: "HETERO_TERRAIN", icon_symbol: "0", name: "Hetero Terrain", description: "Similar to Hybrid Multifractal creates a heterogeneous terrain, but with the likeness of river channels" },
    ] },
    EnumTable { name: "prop_distance_items", defined_in: "def_sh_tex_voronoi", items: &[
        EnumItem { value: 0, value_symbol: "SHD_VORONOI_EUCLIDEAN", identifier: "EUCLIDEAN", icon_symbol: "0", name: "Euclidean", description: "Euclidean distance" },
        EnumItem { value: 1, value_symbol: "SHD_VORONOI_MANHATTAN", identifier: "MANHATTAN", icon_symbol: "0", name: "Manhattan", description: "Manhattan distance" },
        EnumItem { value: 2, value_symbol: "SHD_VORONOI_CHEBYCHEV", identifier: "CHEBYCHEV", icon_symbol: "0", name: "Chebychev", description: "Chebychev distance" },
        EnumItem { value: 3, value_symbol: "SHD_VORONOI_MINKOWSKI", identifier: "MINKOWSKI", icon_symbol: "0", name: "Minkowski", description: "Minkowski distance" },
    ] },
    EnumTable { name: "prop_feature_items", defined_in: "def_sh_tex_voronoi", items: &[
        EnumItem { value: 0, value_symbol: "SHD_VORONOI_F1", identifier: "F1", icon_symbol: "0", name: "F1", description: "Computes the distance to the closest point as well as its position and color" },
        EnumItem { value: 1, value_symbol: "SHD_VORONOI_F2", identifier: "F2", icon_symbol: "0", name: "F2", description: "Computes the distance to the second closest point as well as its position and color" },
        EnumItem { value: 2, value_symbol: "SHD_VORONOI_SMOOTH_F1", identifier: "SMOOTH_F1", icon_symbol: "0", name: "Smooth F1", description: "Smoothed version of F1. Weighted sum of neighbor voronoi cells." },
        EnumItem { value: 3, value_symbol: "SHD_VORONOI_DISTANCE_TO_EDGE", identifier: "DISTANCE_TO_EDGE", icon_symbol: "0", name: "Distance to Edge", description: "Computes the distance to the edge of the voronoi cell" },
        EnumItem { value: 4, value_symbol: "SHD_VORONOI_N_SPHERE_RADIUS", identifier: "N_SPHERE_RADIUS", icon_symbol: "0", name: "N-Sphere Radius", description: "Computes the radius of the n-sphere inscribed in the voronoi cell" },
    ] },
    EnumTable { name: "prop_wave_type_items", defined_in: "def_sh_tex_wave", items: &[
        EnumItem { value: 0, value_symbol: "SHD_WAVE_BANDS", identifier: "BANDS", icon_symbol: "0", name: "Bands", description: "Use standard wave texture in bands" },
        EnumItem { value: 1, value_symbol: "SHD_WAVE_RINGS", identifier: "RINGS", icon_symbol: "0", name: "Rings", description: "Use wave texture in rings" },
    ] },
    EnumTable { name: "prop_wave_bands_direction_items", defined_in: "def_sh_tex_wave", items: &[
        EnumItem { value: 0, value_symbol: "SHD_WAVE_BANDS_DIRECTION_X", identifier: "X", icon_symbol: "0", name: "X", description: "Bands across X axis" },
        EnumItem { value: 1, value_symbol: "SHD_WAVE_BANDS_DIRECTION_Y", identifier: "Y", icon_symbol: "0", name: "Y", description: "Bands across Y axis" },
        EnumItem { value: 2, value_symbol: "SHD_WAVE_BANDS_DIRECTION_Z", identifier: "Z", icon_symbol: "0", name: "Z", description: "Bands across Z axis" },
        EnumItem { value: 3, value_symbol: "SHD_WAVE_BANDS_DIRECTION_DIAGONAL", identifier: "DIAGONAL", icon_symbol: "0", name: "Diagonal", description: "Bands across diagonal axis" },
    ] },
    EnumTable { name: "prop_wave_rings_direction_items", defined_in: "def_sh_tex_wave", items: &[
        EnumItem { value: 0, value_symbol: "SHD_WAVE_RINGS_DIRECTION_X", identifier: "X", icon_symbol: "0", name: "X", description: "Rings along X axis" },
        EnumItem { value: 1, value_symbol: "SHD_WAVE_RINGS_DIRECTION_Y", identifier: "Y", icon_symbol: "0", name: "Y", description: "Rings along Y axis" },
        EnumItem { value: 2, value_symbol: "SHD_WAVE_RINGS_DIRECTION_Z", identifier: "Z", icon_symbol: "0", name: "Z", description: "Rings along Z axis" },
        EnumItem { value: 3, value_symbol: "SHD_WAVE_RINGS_DIRECTION_SPHERICAL", identifier: "SPHERICAL", icon_symbol: "0", name: "Spherical", description: "Rings along spherical distance" },
    ] },
    EnumTable { name: "prop_wave_profile_items", defined_in: "def_sh_tex_wave", items: &[
        EnumItem { value: 0, value_symbol: "SHD_WAVE_PROFILE_SIN", identifier: "SIN", icon_symbol: "0", name: "Sine", description: "Use a standard sine profile" },
        EnumItem { value: 1, value_symbol: "SHD_WAVE_PROFILE_SAW", identifier: "SAW", icon_symbol: "0", name: "Saw", description: "Use a sawtooth profile" },
        EnumItem { value: 2, value_symbol: "SHD_WAVE_PROFILE_TRI", identifier: "TRI", icon_symbol: "0", name: "Triangle", description: "Use a triangle profile" },
    ] },
    EnumTable { name: "prop_vect_type_items", defined_in: "def_sh_vect_transform", items: &[
        EnumItem { value: 1, value_symbol: "SHD_VECT_TRANSFORM_TYPE_POINT", identifier: "POINT", icon_symbol: "0", name: "Point", description: "Transform a point" },
        EnumItem { value: 0, value_symbol: "SHD_VECT_TRANSFORM_TYPE_VECTOR", identifier: "VECTOR", icon_symbol: "0", name: "Vector", description: "Transform a direction vector" },
        EnumItem { value: 2, value_symbol: "SHD_VECT_TRANSFORM_TYPE_NORMAL", identifier: "NORMAL", icon_symbol: "0", name: "Normal", description: "Transform a normal vector with unit length" },
    ] },
    EnumTable { name: "prop_space_items", defined_in: "def_sh_normal_map", items: &[
        EnumItem { value: 0, value_symbol: "SHD_SPACE_TANGENT", identifier: "TANGENT", icon_symbol: "0", name: "Tangent Space", description: "Tangent space normal mapping" },
        EnumItem { value: 1, value_symbol: "SHD_SPACE_OBJECT", identifier: "OBJECT", icon_symbol: "0", name: "Object Space", description: "Object space normal mapping" },
        EnumItem { value: 2, value_symbol: "SHD_SPACE_WORLD", identifier: "WORLD", icon_symbol: "0", name: "World Space", description: "World space normal mapping" },
        EnumItem { value: 3, value_symbol: "SHD_SPACE_BLENDER_OBJECT", identifier: "BLENDER_OBJECT", icon_symbol: "0", name: "Blender Object Space", description: "Object space normal mapping, compatible with Blender render baking" },
        EnumItem { value: 4, value_symbol: "SHD_SPACE_BLENDER_WORLD", identifier: "BLENDER_WORLD", icon_symbol: "0", name: "Blender World Space", description: "World space normal mapping, compatible with Blender render baking" },
    ] },
    EnumTable { name: "prop_convention_items", defined_in: "def_sh_normal_map", items: &[
        EnumItem { value: 0, value_symbol: "SHD_NORMAL_MAP_CONVENTION_OPENGL", identifier: "OPENGL", icon_symbol: "0", name: "OpenGL", description: "Normal map uses OpenGL convention, with Y axis in the green channel pointing up" },
        EnumItem { value: 1, value_symbol: "SHD_NORMAL_MAP_CONVENTION_DIRECTX", identifier: "DIRECTX", icon_symbol: "0", name: "DirectX", description: "Normal map uses DirectX convention, with Y axis in the green channel pointing down" },
    ] },
    EnumTable { name: "prop_base_items", defined_in: "def_sh_normal_map", items: &[
        EnumItem { value: 0, value_symbol: "SHD_NORMAL_MAP_BASE_ORIGINAL", identifier: "ORIGINAL", icon_symbol: "0", name: "Original Base", description: "Apply normal map relative to the smooth undisplaced surface, for normal maps that match the displacement map" },
        EnumItem { value: 1, value_symbol: "SHD_NORMAL_MAP_BASE_DISPLACED", identifier: "DISPLACED", icon_symbol: "0", name: "Displaced Base", description: "Apply normal map relative to the displaced surface, for normal maps that are to be applied in addition to the displacement map" },
    ] },
    EnumTable { name: "prop_space_items", defined_in: "def_sh_displacement", items: &[
        EnumItem { value: 1, value_symbol: "SHD_SPACE_OBJECT", identifier: "OBJECT", icon_symbol: "0", name: "Object Space", description: "Displacement is in object space, affected by object scale" },
        EnumItem { value: 2, value_symbol: "SHD_SPACE_WORLD", identifier: "WORLD", icon_symbol: "0", name: "World Space", description: "Displacement is in world space, not affected by object scale" },
    ] },
    EnumTable { name: "prop_space_items", defined_in: "def_sh_vector_displacement", items: &[
        EnumItem { value: 0, value_symbol: "SHD_SPACE_TANGENT", identifier: "TANGENT", icon_symbol: "0", name: "Tangent Space", description: "Tangent space vector displacement mapping" },
        EnumItem { value: 1, value_symbol: "SHD_SPACE_OBJECT", identifier: "OBJECT", icon_symbol: "0", name: "Object Space", description: "Object space vector displacement mapping" },
        EnumItem { value: 2, value_symbol: "SHD_SPACE_WORLD", identifier: "WORLD", icon_symbol: "0", name: "World Space", description: "World space vector displacement mapping" },
    ] },
    EnumTable { name: "prop_direction_type_items", defined_in: "def_sh_tangent", items: &[
        EnumItem { value: 0, value_symbol: "SHD_TANGENT_RADIAL", identifier: "RADIAL", icon_symbol: "0", name: "Radial", description: "Radial tangent around the X, Y or Z axis" },
        EnumItem { value: 1, value_symbol: "SHD_TANGENT_UVMAP", identifier: "UV_MAP", icon_symbol: "0", name: "UV Map", description: "Tangent from UV map" },
    ] },
    EnumTable { name: "prop_axis_items", defined_in: "def_sh_tangent", items: &[
        EnumItem { value: 0, value_symbol: "SHD_TANGENT_AXIS_X", identifier: "X", icon_symbol: "0", name: "X", description: "X axis" },
        EnumItem { value: 1, value_symbol: "SHD_TANGENT_AXIS_Y", identifier: "Y", icon_symbol: "0", name: "Y", description: "Y axis" },
        EnumItem { value: 2, value_symbol: "SHD_TANGENT_AXIS_Z", identifier: "Z", icon_symbol: "0", name: "Z", description: "Z axis" },
    ] },
];
pub const STRUCT_DEFS: &[StructDef] = &[
    StructDef {
        name: "", base: None, defined_by: "def_clamp",
        sdna_from: None, sdna: None, label: "", description: "", icon: "",
        chain: &[],
        properties: &[
            PropertyDef { identifier: "clamp_type", kind: PropKind::Enum, extra_args: "", sdna: Some("custom1"), label: "Clamp Type", description: "", struct_type: None, enum_items: Some("rna_enum_node_clamp_items"), range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_ShaderNode_socket_update\"", funcs: "", chain: &[("sdna", "\"custom1\""), ("items", "rna_enum_node_clamp_items"), ("label", "\"Clamp Type\""), ("update", "NC_NODE | NA_EDITED, \"rna_ShaderNode_socket_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "", base: None, defined_by: "def_map_range",
        sdna_from: Some(("NodeMapRange", "storage")), sdna: None, label: "", description: "", icon: "",
        chain: &[("sdna_from", "\"NodeMapRange\", \"storage\"")],
        properties: &[
            PropertyDef { identifier: "clamp", kind: PropKind::Bool, extra_args: "", sdna: Some("clamp|1"), label: "Clamp", description: "Clamp the result to the target range [To Min, To Max]", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "true", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"clamp\", 1"), ("label", "\"Clamp\""), ("description", "\"Clamp the result to the target range [To Min, To Max]\""), ("default_value", "true"), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
            PropertyDef { identifier: "interpolation_type", kind: PropKind::Enum, extra_args: "", sdna: Some("interpolation_type"), label: "Interpolation Type", description: "", struct_type: None, enum_items: Some("rna_enum_node_map_range_items"), range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_ShaderNode_socket_update\"", funcs: "", chain: &[("sdna", "\"interpolation_type\""), ("items", "rna_enum_node_map_range_items"), ("label", "\"Interpolation Type\""), ("update", "NC_NODE | NA_EDITED, \"rna_ShaderNode_socket_update\"")] },
            PropertyDef { identifier: "data_type", kind: PropKind::Enum, extra_args: "", sdna: None, label: "Data Type", description: "", struct_type: None, enum_items: Some("rna_enum_data_type_items"), range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_ShaderNode_socket_update\"", funcs: "", chain: &[("sdna_bitflag", "\"data_type\""), ("items", "rna_enum_data_type_items"), ("label", "\"Data Type\""), ("update", "NC_NODE | NA_EDITED, \"rna_ShaderNode_socket_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "", base: None, defined_by: "def_sh_mix",
        sdna_from: Some(("NodeShaderMix", "storage")), sdna: None, label: "", description: "", icon: "",
        chain: &[("sdna_from", "\"NodeShaderMix\", \"storage\"")],
        properties: &[
            PropertyDef { identifier: "data_type", kind: PropKind::Enum, extra_args: "", sdna: None, label: "Data Type", description: "", struct_type: None, enum_items: Some("rna_enum_mix_data_type_items"), range: None, soft_range: None, default_value: "SOCK_FLOAT", update: "NC_NODE | NA_EDITED, \"rna_Node_socket_update\"", funcs: "nullptr, nullptr, \"rna_ShaderNodeMix_data_type_itemf\"", chain: &[("funcs", "nullptr, nullptr, \"rna_ShaderNodeMix_data_type_itemf\""), ("items", "rna_enum_mix_data_type_items"), ("default_value", "SOCK_FLOAT"), ("label", "\"Data Type\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_socket_update\"")] },
            PropertyDef { identifier: "factor_mode", kind: PropKind::Enum, extra_args: "", sdna: None, label: "Factor Mode", description: "", struct_type: None, enum_items: Some("rna_enum_mix_mode_items"), range: None, soft_range: None, default_value: "NODE_MIX_MODE_UNIFORM", update: "NC_NODE | NA_EDITED, \"rna_Node_socket_update\"", funcs: "", chain: &[("items", "rna_enum_mix_mode_items"), ("default_value", "NODE_MIX_MODE_UNIFORM"), ("label", "\"Factor Mode\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_socket_update\"")] },
            PropertyDef { identifier: "blend_type", kind: PropKind::Enum, extra_args: "", sdna: Some("blend_type"), label: "Blending Mode", description: "", struct_type: None, enum_items: Some("rna_enum_ramp_blend_items"), range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"blend_type\""), ("items", "rna_enum_ramp_blend_items"), ("label", "\"Blending Mode\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
            PropertyDef { identifier: "clamp_factor", kind: PropKind::Bool, extra_args: "", sdna: Some("clamp_factor|1"), label: "Clamp Factor", description: "Clamp the factor to [0,1] range", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "true", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"clamp_factor\", 1"), ("default_value", "true"), ("label", "\"Clamp Factor\""), ("description", "\"Clamp the factor to [0,1] range\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
            PropertyDef { identifier: "clamp_result", kind: PropKind::Bool, extra_args: "", sdna: Some("clamp_result|1"), label: "Clamp Result", description: "Clamp the result to [0,1] range", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"clamp_result\", 1"), ("label", "\"Clamp Result\""), ("description", "\"Clamp the result to [0,1] range\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "", base: None, defined_by: "def_vector_math",
        sdna_from: None, sdna: None, label: "", description: "", icon: "",
        chain: &[],
        properties: &[
            PropertyDef { identifier: "operation", kind: PropKind::Enum, extra_args: "", sdna: Some("custom1"), label: "Operation", description: "", struct_type: None, enum_items: Some("rna_enum_node_vec_math_items"), range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_ShaderNode_socket_update\"", funcs: "", chain: &[("sdna", "\"custom1\""), ("items", "rna_enum_node_vec_math_items"), ("label", "\"Operation\""), ("translation_context", "BLT_I18NCONTEXT_ID_NODETREE"), ("update", "NC_NODE | NA_EDITED, \"rna_ShaderNode_socket_update\""), ("animatable", "false")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "", base: None, defined_by: "def_vector_curve",
        sdna_from: None, sdna: None, label: "", description: "", icon: "",
        chain: &[],
        properties: &[
            PropertyDef { identifier: "mapping", kind: PropKind::Pointer, extra_args: "", sdna: Some("storage"), label: "Mapping", description: "", struct_type: Some("CurveMapping"), enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"storage\""), ("struct_type", "\"CurveMapping\""), ("label", "\"Mapping\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "", base: None, defined_by: "def_float_curve",
        sdna_from: None, sdna: None, label: "", description: "", icon: "",
        chain: &[],
        properties: &[
            PropertyDef { identifier: "mapping", kind: PropKind::Pointer, extra_args: "", sdna: Some("storage"), label: "Mapping", description: "", struct_type: Some("CurveMapping"), enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"storage\""), ("struct_type", "\"CurveMapping\""), ("label", "\"Mapping\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "", base: None, defined_by: "def_sh_output",
        sdna_from: None, sdna: None, label: "", description: "", icon: "",
        chain: &[],
        properties: &[
            PropertyDef { identifier: "is_active_output", kind: PropKind::Bool, extra_args: "", sdna: Some("flag|NODE_DO_OUTPUT"), label: "Active Output", description: "True if this node is used as the active output", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "nullptr, \"rna_ShaderNode_is_active_output_set\"", chain: &[("sdna", "\"flag\", NODE_DO_OUTPUT"), ("label", "\"Active Output\""), ("description", "\"True if this node is used as the active output\""), ("funcs", "nullptr, \"rna_ShaderNode_is_active_output_set\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
            PropertyDef { identifier: "target", kind: PropKind::Enum, extra_args: "", sdna: Some("custom1"), label: "Target", description: "Which renderer and viewport shading types to use the shaders for", struct_type: None, enum_items: Some("prop_shader_output_target_items"), range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"custom1\""), ("items", "prop_shader_output_target_items"), ("label", "\"Target\""), ("description", "\"Which renderer and viewport shading types to use the shaders for\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "", base: None, defined_by: "def_sh_output_linestyle",
        sdna_from: None, sdna: None, label: "", description: "", icon: "",
        chain: &[],
        properties: &[
        ],
        functions: &[
        ],
        helper_calls: &[("def_sh_output", "brna, srna"), ("def_mix_rgb", "brna, srna")],
    },
    StructDef {
        name: "", base: None, defined_by: "def_sh_mapping",
        sdna_from: None, sdna: None, label: "", description: "", icon: "",
        chain: &[],
        properties: &[
            PropertyDef { identifier: "vector_type", kind: PropKind::Enum, extra_args: "", sdna: Some("custom1"), label: "Type", description: "Type of vector that the mapping transforms", struct_type: None, enum_items: Some("rna_enum_mapping_type_items"), range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_ShaderNode_socket_update\"", funcs: "", chain: &[("sdna", "\"custom1\""), ("items", "rna_enum_mapping_type_items"), ("label", "\"Type\""), ("description", "\"Type of vector that the mapping transforms\""), ("update", "NC_NODE | NA_EDITED, \"rna_ShaderNode_socket_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "", base: None, defined_by: "def_sh_vector_rotate",
        sdna_from: None, sdna: None, label: "", description: "", icon: "",
        chain: &[],
        properties: &[
            PropertyDef { identifier: "rotation_type", kind: PropKind::Enum, extra_args: "", sdna: Some("custom1"), label: "Type", description: "Type of angle input", struct_type: None, enum_items: Some("rna_enum_vector_rotate_type_items"), range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_ShaderNode_socket_update\"", funcs: "", chain: &[("sdna", "\"custom1\""), ("items", "rna_enum_vector_rotate_type_items"), ("label", "\"Type\""), ("description", "\"Type of angle input\""), ("update", "NC_NODE | NA_EDITED, \"rna_ShaderNode_socket_update\"")] },
            PropertyDef { identifier: "invert", kind: PropKind::Bool, extra_args: "", sdna: Some("custom2"), label: "Invert", description: "Invert the rotation angle", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"custom2\""), ("label", "\"Invert\""), ("description", "\"Invert the rotation angle\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "", base: None, defined_by: "def_sh_attribute",
        sdna_from: Some(("NodeShaderAttribute", "storage")), sdna: None, label: "", description: "", icon: "",
        chain: &[("sdna_from", "\"NodeShaderAttribute\", \"storage\"")],
        properties: &[
            PropertyDef { identifier: "attribute_type", kind: PropKind::Enum, extra_args: "", sdna: Some("type"), label: "Attribute Type", description: "General type of the attribute", struct_type: None, enum_items: Some("rna_enum_shader_attribute_type_items"), range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_update_relations\"", funcs: "nullptr, nullptr, \"rna_NodeShaderAttribute_type_itemf\"", chain: &[("sdna", "\"type\""), ("funcs", "nullptr, nullptr, \"rna_NodeShaderAttribute_type_itemf\""), ("items", "rna_enum_shader_attribute_type_items"), ("label", "\"Attribute Type\""), ("description", "\"General type of the attribute\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update_relations\"")] },
            PropertyDef { identifier: "attribute_name", kind: PropKind::String, extra_args: "", sdna: Some("name"), label: "Attribute Name", description: "", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_update_relations\"", funcs: "", chain: &[("sdna", "\"name\""), ("label", "\"Attribute Name\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update_relations\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "", base: None, defined_by: "def_sh_tex",
        sdna_from: None, sdna: None, label: "", description: "", icon: "",
        chain: &[],
        properties: &[
            PropertyDef { identifier: "texture_mapping", kind: PropKind::Pointer, extra_args: "", sdna: Some("base.tex_mapping"), label: "Texture Mapping", description: "Texture coordinate mapping settings", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("sdna", "\"base.tex_mapping\""), ("never_null", ""), ("label", "\"Texture Mapping\""), ("description", "\"Texture coordinate mapping settings\"")] },
            PropertyDef { identifier: "color_mapping", kind: PropKind::Pointer, extra_args: "", sdna: Some("base.color_mapping"), label: "Color Mapping", description: "Color mapping settings", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("sdna", "\"base.color_mapping\""), ("never_null", ""), ("label", "\"Color Mapping\""), ("description", "\"Color mapping settings\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "", base: None, defined_by: "def_sh_tex_sky",
        sdna_from: Some(("NodeTexSky", "storage")), sdna: None, label: "", description: "", icon: "",
        chain: &[("sdna_from", "\"NodeTexSky\", \"storage\"")],
        properties: &[
            PropertyDef { identifier: "sky_type", kind: PropKind::Enum, extra_args: "", sdna: Some("sky_model"), label: "Sky Type", description: "Which sky model should be used", struct_type: None, enum_items: Some("prop_sky_type"), range: None, soft_range: None, default_value: "SHD_SKY_MULTIPLE_SCATTERING", update: "\"rna_ShaderNode_socket_update\"", funcs: "", chain: &[("sdna", "\"sky_model\""), ("items", "prop_sky_type"), ("default_value", "SHD_SKY_MULTIPLE_SCATTERING"), ("label", "\"Sky Type\""), ("description", "\"Which sky model should be used\""), ("update", "\"rna_ShaderNode_socket_update\"")] },
            PropertyDef { identifier: "sun_disc", kind: PropKind::Bool, extra_args: "", sdna: Some("sun_disc|1"), label: "Sun Disc", description: "Include the sun itself in the output", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "true", update: "\"rna_ShaderNode_socket_update\"", funcs: "", chain: &[("label", "\"Sun Disc\""), ("description", "\"Include the sun itself in the output\""), ("sdna", "\"sun_disc\", 1"), ("default_value", "true"), ("update", "\"rna_ShaderNode_socket_update\"")] },
            PropertyDef { identifier: "sun_size", kind: PropKind::Float, extra_args: "PROP_ANGLE", sdna: None, label: "Sun Size", description: "Size of sun disc", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "DEG2RADF(0.545)", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "", chain: &[("label", "\"Sun Size\""), ("description", "\"Size of sun disc\""), ("range", "0.0f, M_PI_2"), ("default_value", "DEG2RADF(0.545)"), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
            PropertyDef { identifier: "sun_intensity", kind: PropKind::Float, extra_args: "", sdna: None, label: "Sun Intensity", description: "Strength of Sun", struct_type: None, enum_items: None, range: Some((0.0, 1000.0)), soft_range: None, default_value: "1.0f", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "", chain: &[("label", "\"Sun Intensity\""), ("description", "\"Strength of Sun\""), ("range", "0.0f, 1000.0f"), ("default_value", "1.0f"), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
            PropertyDef { identifier: "sun_elevation", kind: PropKind::Float, extra_args: "PROP_ANGLE", sdna: None, label: "Sun Elevation", description: "Sun angle from horizon", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "DEG2RADF(15.0f)", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "", chain: &[("label", "\"Sun Elevation\""), ("description", "\"Sun angle from horizon\""), ("default_value", "DEG2RADF(15.0f)"), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
            PropertyDef { identifier: "sun_rotation", kind: PropKind::Float, extra_args: "PROP_ANGLE", sdna: None, label: "Sun Rotation", description: "Rotation of sun around zenith", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "0.0f", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "", chain: &[("label", "\"Sun Rotation\""), ("description", "\"Rotation of sun around zenith\""), ("default_value", "0.0f"), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
            PropertyDef { identifier: "altitude", kind: PropKind::Float, extra_args: "PROP_DISTANCE", sdna: None, label: "Altitude", description: "Height from sea level", struct_type: None, enum_items: None, range: Some((0.0, 100000.0)), soft_range: None, default_value: "100.0f", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "", chain: &[("label", "\"Altitude\""), ("description", "\"Height from sea level\""), ("range", "0.0f, 100000.0f"), ("precision", "1"), ("default_value", "100.0f"), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
            PropertyDef { identifier: "air_density", kind: PropKind::Float, extra_args: "", sdna: None, label: "Air", description: "Density of air molecules.\n0 means no air, 1 means urban city air", struct_type: None, enum_items: None, range: Some((0.0, 1000.0)), soft_range: None, default_value: "1.0f", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "", chain: &[("label", "\"Air\""), ("description", "\"Density of air molecules.\\n\" \"0 means no air, 1 means urban city air\""), ("range", "0.0f, 1000.0f"), ("default_value", "1.0f"), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
            PropertyDef { identifier: "aerosol_density", kind: PropKind::Float, extra_args: "", sdna: None, label: "Aerosols", description: "Density of dust, pollution and water droplets.\n0 means no aerosols, 1 means urban city aerosols", struct_type: None, enum_items: None, range: Some((0.0, 1000.0)), soft_range: None, default_value: "1.0f", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "", chain: &[("label", "\"Aerosols\""), ("description", "\"Density of dust, pollution and water droplets.\\n\" \"0 means no aerosols, 1 means urban city aerosols\""), ("range", "0.0f, 1000.0f"), ("default_value", "1.0f"), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
            PropertyDef { identifier: "ozone_density", kind: PropKind::Float, extra_args: "", sdna: None, label: "Ozone", description: "Density of ozone layer.\n0 means no ozone, 1 means urban city ozone", struct_type: None, enum_items: None, range: Some((0.0, 1000.0)), soft_range: None, default_value: "1.0f", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "", chain: &[("label", "\"Ozone\""), ("description", "\"Density of ozone layer.\\n\" \"0 means no ozone, 1 means urban city ozone\""), ("range", "0.0f, 1000.0f"), ("default_value", "1.0f"), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
            PropertyDef { identifier: "sun_direction", kind: PropKind::FloatArray, extra_args: "3; PROP_DIRECTION", sdna: None, label: "Sun Direction", description: "Direction from where the sun is shining", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "", chain: &[("label", "\"Sun Direction\""), ("description", "\"Direction from where the sun is shining\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
            PropertyDef { identifier: "turbidity", kind: PropKind::Float, extra_args: "", sdna: None, label: "Turbidity", description: "Atmospheric turbidity", struct_type: None, enum_items: None, range: Some((1.0, 10.0)), soft_range: None, default_value: "2.2f", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "", chain: &[("range", "1.0f, 10.0f"), ("default_value", "2.2f"), ("label", "\"Turbidity\""), ("description", "\"Atmospheric turbidity\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
            PropertyDef { identifier: "ground_albedo", kind: PropKind::Float, extra_args: "PROP_FACTOR", sdna: None, label: "Ground Albedo", description: "Ground color that is subtly reflected in the sky", struct_type: None, enum_items: None, range: Some((0.0, 1.0)), soft_range: None, default_value: "0.3f", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "", chain: &[("range", "0.0f, 1.0f"), ("default_value", "0.3f"), ("label", "\"Ground Albedo\""), ("description", "\"Ground color that is subtly reflected in the sky\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[("def_sh_tex", "brna, srna")],
    },
    StructDef {
        name: "", base: None, defined_by: "def_sh_tex_environment",
        sdna_from: Some(("NodeTexEnvironment", "storage")), sdna: None, label: "", description: "", icon: "",
        chain: &[("sdna_from", "\"NodeTexEnvironment\", \"storage\"")],
        properties: &[
            PropertyDef { identifier: "image", kind: PropKind::Pointer, extra_args: "", sdna: Some("id"), label: "Image", description: "", struct_type: Some("Image"), enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_tex_image_update\"", funcs: "nullptr, nullptr, nullptr, \"rna_Image_no_renderresult_or_viewer_poll\"", chain: &[("sdna", "\"id\""), ("struct_type", "\"Image\""), ("editable", ""), ("overridable_library", ""), ("label", "\"Image\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_tex_image_update\""), ("funcs", "nullptr, nullptr, nullptr, \"rna_Image_no_renderresult_or_viewer_poll\"")] },
            PropertyDef { identifier: "projection", kind: PropKind::Enum, extra_args: "", sdna: None, label: "Projection", description: "Projection of the input image", struct_type: None, enum_items: Some("prop_projection_items"), range: None, soft_range: None, default_value: "", update: "\"rna_Node_update\"", funcs: "", chain: &[("items", "prop_projection_items"), ("label", "\"Projection\""), ("description", "\"Projection of the input image\""), ("update", "\"rna_Node_update\"")] },
            PropertyDef { identifier: "interpolation", kind: PropKind::Enum, extra_args: "", sdna: None, label: "Interpolation", description: "Texture interpolation", struct_type: None, enum_items: Some("sh_tex_prop_interpolation_items"), range: None, soft_range: None, default_value: "", update: "\"rna_Node_update\"", funcs: "", chain: &[("items", "sh_tex_prop_interpolation_items"), ("label", "\"Interpolation\""), ("description", "\"Texture interpolation\""), ("update", "\"rna_Node_update\"")] },
            PropertyDef { identifier: "image_user", kind: PropKind::Pointer, extra_args: "", sdna: Some("iuser"), label: "Image User", description: "Parameters defining which layer, pass and frame of the image is displayed", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "\"rna_Node_update\"", funcs: "", chain: &[("never_null", ""), ("sdna", "\"iuser\""), ("label", "\"Image User\""), ("description", "\"Parameters defining which layer, pass and frame of the image is displayed\""), ("update", "\"rna_Node_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[("def_sh_tex", "brna, srna")],
    },
    StructDef {
        name: "", base: None, defined_by: "def_sh_tex_gabor",
        sdna_from: Some(("NodeTexGabor", "storage")), sdna: None, label: "", description: "", icon: "",
        chain: &[("sdna_from", "\"NodeTexGabor\", \"storage\"")],
        properties: &[
            PropertyDef { identifier: "gabor_type", kind: PropKind::Enum, extra_args: "", sdna: Some("type"), label: "Type", description: "The type of Gabor noise to evaluate", struct_type: None, enum_items: Some("prop_gabor_types"), range: None, soft_range: None, default_value: "", update: "\"rna_ShaderNode_socket_update\"", funcs: "", chain: &[("sdna", "\"type\""), ("items", "prop_gabor_types"), ("label", "\"Type\""), ("description", "\"The type of Gabor noise to evaluate\""), ("update", "\"rna_ShaderNode_socket_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[("def_sh_tex", "brna, srna")],
    },
    StructDef {
        name: "", base: None, defined_by: "def_sh_tex_image",
        sdna_from: Some(("NodeTexImage", "storage")), sdna: None, label: "", description: "", icon: "",
        chain: &[("sdna_from", "\"NodeTexImage\", \"storage\"")],
        properties: &[
            PropertyDef { identifier: "image", kind: PropKind::Pointer, extra_args: "", sdna: Some("id"), label: "Image", description: "", struct_type: Some("Image"), enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_tex_image_update\"", funcs: "nullptr, nullptr, nullptr, \"rna_Image_no_renderresult_or_viewer_poll\"", chain: &[("sdna", "\"id\""), ("struct_type", "\"Image\""), ("editable", ""), ("overridable_library", ""), ("label", "\"Image\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_tex_image_update\""), ("funcs", "nullptr, nullptr, nullptr, \"rna_Image_no_renderresult_or_viewer_poll\"")] },
            PropertyDef { identifier: "projection", kind: PropKind::Enum, extra_args: "", sdna: None, label: "Projection", description: "Method to project 2D image on object with a 3D texture vector", struct_type: None, enum_items: Some("prop_projection_items"), range: None, soft_range: None, default_value: "", update: "\"rna_Node_update\"", funcs: "", chain: &[("items", "prop_projection_items"), ("label", "\"Projection\""), ("description", "\"Method to project 2D image on object with a 3D texture vector\""), ("translation_context", "BLT_I18NCONTEXT_ID_IMAGE"), ("update", "\"rna_Node_update\"")] },
            PropertyDef { identifier: "interpolation", kind: PropKind::Enum, extra_args: "", sdna: None, label: "Interpolation", description: "Texture interpolation", struct_type: None, enum_items: Some("sh_tex_prop_interpolation_items"), range: None, soft_range: None, default_value: "", update: "\"rna_Node_update\"", funcs: "", chain: &[("items", "sh_tex_prop_interpolation_items"), ("label", "\"Interpolation\""), ("description", "\"Texture interpolation\""), ("update", "\"rna_Node_update\"")] },
            PropertyDef { identifier: "projection_blend", kind: PropKind::Float, extra_args: "PROP_FACTOR", sdna: None, label: "Projection Blend", description: "For box projection, amount of blend to use between sides", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "\"rna_Node_update\"", funcs: "", chain: &[("label", "\"Projection Blend\""), ("description", "\"For box projection, amount of blend to use between sides\""), ("update", "\"rna_Node_update\"")] },
            PropertyDef { identifier: "extension", kind: PropKind::Enum, extra_args: "", sdna: None, label: "Extension", description: "How the image is extrapolated past its original bounds", struct_type: None, enum_items: Some("prop_image_extension"), range: None, soft_range: None, default_value: "", update: "\"rna_Node_update\"", funcs: "", chain: &[("items", "prop_image_extension"), ("label", "\"Extension\""), ("description", "\"How the image is extrapolated past its original bounds\""), ("translation_context", "BLT_I18NCONTEXT_ID_IMAGE"), ("update", "\"rna_Node_update\"")] },
            PropertyDef { identifier: "image_user", kind: PropKind::Pointer, extra_args: "", sdna: Some("iuser"), label: "Image User", description: "Parameters defining which layer, pass and frame of the image is displayed", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "\"rna_Node_update\"", funcs: "", chain: &[("never_null", ""), ("sdna", "\"iuser\""), ("label", "\"Image User\""), ("description", "\"Parameters defining which layer, pass and frame of the image is displayed\""), ("update", "\"rna_Node_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[("def_sh_tex", "brna, srna")],
    },
    StructDef {
        name: "", base: None, defined_by: "def_sh_tex_gradient",
        sdna_from: Some(("NodeTexGradient", "storage")), sdna: None, label: "", description: "", icon: "",
        chain: &[("sdna_from", "\"NodeTexGradient\", \"storage\"")],
        properties: &[
            PropertyDef { identifier: "gradient_type", kind: PropKind::Enum, extra_args: "", sdna: None, label: "Gradient Type", description: "Style of the color blending", struct_type: None, enum_items: Some("prop_gradient_type"), range: None, soft_range: None, default_value: "", update: "\"rna_Node_update\"", funcs: "", chain: &[("items", "prop_gradient_type"), ("label", "\"Gradient Type\""), ("description", "\"Style of the color blending\""), ("update", "\"rna_Node_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[("def_sh_tex", "brna, srna")],
    },
    StructDef {
        name: "", base: None, defined_by: "def_sh_tex_noise",
        sdna_from: Some(("NodeTexNoise", "storage")), sdna: None, label: "", description: "", icon: "",
        chain: &[("sdna_from", "\"NodeTexNoise\", \"storage\"")],
        properties: &[
            PropertyDef { identifier: "noise_dimensions", kind: PropKind::Enum, extra_args: "", sdna: Some("dimensions"), label: "Dimensions", description: "Number of dimensions to output noise for", struct_type: None, enum_items: Some("rna_enum_node_tex_dimensions_items"), range: None, soft_range: None, default_value: "", update: "\"rna_ShaderNode_socket_update\"", funcs: "", chain: &[("sdna", "\"dimensions\""), ("items", "rna_enum_node_tex_dimensions_items"), ("label", "\"Dimensions\""), ("description", "\"Number of dimensions to output noise for\""), ("translation_context", "BLT_I18NCONTEXT_ID_TEXTURE"), ("update", "\"rna_ShaderNode_socket_update\"")] },
            PropertyDef { identifier: "noise_type", kind: PropKind::Enum, extra_args: "", sdna: Some("type"), label: "Type", description: "Type of the Noise texture", struct_type: None, enum_items: Some("prop_noise_type"), range: None, soft_range: None, default_value: "SHD_NOISE_FBM", update: "\"rna_ShaderNode_socket_update\"", funcs: "", chain: &[("sdna", "\"type\""), ("items", "prop_noise_type"), ("default_value", "SHD_NOISE_FBM"), ("label", "\"Type\""), ("description", "\"Type of the Noise texture\""), ("update", "\"rna_ShaderNode_socket_update\"")] },
            PropertyDef { identifier: "normalize", kind: PropKind::Bool, extra_args: "", sdna: Some("normalize"), label: "Normalize", description: "Normalize outputs to 0.0 to 1.0 range", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "true", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"normalize\""), ("default_value", "true"), ("label", "\"Normalize\""), ("description", "\"Normalize outputs to 0.0 to 1.0 range\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[("def_sh_tex", "brna, srna")],
    },
    StructDef {
        name: "", base: None, defined_by: "def_sh_tex_checker",
        sdna_from: Some(("NodeTexChecker", "storage")), sdna: None, label: "", description: "", icon: "",
        chain: &[("sdna_from", "\"NodeTexChecker\", \"storage\"")],
        properties: &[
        ],
        functions: &[
        ],
        helper_calls: &[("def_sh_tex", "brna, srna")],
    },
    StructDef {
        name: "", base: None, defined_by: "def_sh_tex_brick",
        sdna_from: Some(("NodeTexBrick", "storage")), sdna: None, label: "", description: "", icon: "",
        chain: &[("sdna_from", "\"NodeTexBrick\", \"storage\"")],
        properties: &[
            PropertyDef { identifier: "offset_frequency", kind: PropKind::Int, extra_args: "", sdna: Some("offset_freq"), label: "Offset Frequency", description: "How often rows are offset. A value of 2 gives an even/uneven pattern of rows.", struct_type: None, enum_items: None, range: Some((1.0, 99.0)), soft_range: None, default_value: "2", update: "\"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"offset_freq\""), ("default_value", "2"), ("range", "1, 99"), ("label", "\"Offset Frequency\""), ("description", "\"How often rows are offset. A value of 2 gives an even/uneven pattern of rows.\""), ("update", "\"rna_Node_update\"")] },
            PropertyDef { identifier: "squash_frequency", kind: PropKind::Int, extra_args: "", sdna: Some("squash_freq"), label: "Squash Frequency", description: "How often rows consist of \"squished\" bricks", struct_type: None, enum_items: None, range: Some((1.0, 99.0)), soft_range: None, default_value: "2", update: "\"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"squash_freq\""), ("default_value", "2"), ("range", "1, 99"), ("label", "\"Squash Frequency\""), ("description", "\"How often rows consist of \\\"squished\\\" bricks\""), ("update", "\"rna_Node_update\"")] },
            PropertyDef { identifier: "offset", kind: PropKind::Float, extra_args: "", sdna: Some("offset"), label: "Offset Amount", description: "Determines the brick offset of the various rows", struct_type: None, enum_items: None, range: Some((0.0, 1.0)), soft_range: None, default_value: "0.5f", update: "\"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"offset\""), ("default_value", "0.5f"), ("range", "0.0f, 1.0f"), ("label", "\"Offset Amount\""), ("description", "\"Determines the brick offset of the various rows\""), ("update", "\"rna_Node_update\"")] },
            PropertyDef { identifier: "squash", kind: PropKind::Float, extra_args: "", sdna: Some("squash"), label: "Squash Amount", description: "Factor to adjust the brick's width for particular rows determined by the Offset Frequency", struct_type: None, enum_items: None, range: Some((0.0, 99.0)), soft_range: None, default_value: "1.0f", update: "\"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"squash\""), ("default_value", "1.0f"), ("range", "0.0f, 99.0f"), ("label", "\"Squash Amount\""), ("description", "\"Factor to adjust the brick's width for particular rows determined by the Offset \" \"Frequency\""), ("update", "\"rna_Node_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[("def_sh_tex", "brna, srna")],
    },
    StructDef {
        name: "", base: None, defined_by: "def_sh_tex_magic",
        sdna_from: Some(("NodeTexMagic", "storage")), sdna: None, label: "", description: "", icon: "",
        chain: &[("sdna_from", "\"NodeTexMagic\", \"storage\"")],
        properties: &[
            PropertyDef { identifier: "turbulence_depth", kind: PropKind::Int, extra_args: "", sdna: Some("depth"), label: "Depth", description: "Level of detail in the added turbulent noise", struct_type: None, enum_items: None, range: Some((0.0, 10.0)), soft_range: None, default_value: "2", update: "\"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"depth\""), ("default_value", "2"), ("range", "0, 10"), ("label", "\"Depth\""), ("description", "\"Level of detail in the added turbulent noise\""), ("update", "\"rna_Node_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[("def_sh_tex", "brna, srna")],
    },
    StructDef {
        name: "", base: None, defined_by: "def_sh_tex_voronoi",
        sdna_from: Some(("NodeTexVoronoi", "storage")), sdna: None, label: "", description: "", icon: "",
        chain: &[("sdna_from", "\"NodeTexVoronoi\", \"storage\"")],
        properties: &[
            PropertyDef { identifier: "voronoi_dimensions", kind: PropKind::Enum, extra_args: "", sdna: Some("dimensions"), label: "Dimensions", description: "Number of dimensions to output noise for", struct_type: None, enum_items: Some("rna_enum_node_tex_dimensions_items"), range: None, soft_range: None, default_value: "", update: "\"rna_ShaderNode_socket_update\"", funcs: "", chain: &[("sdna", "\"dimensions\""), ("items", "rna_enum_node_tex_dimensions_items"), ("label", "\"Dimensions\""), ("description", "\"Number of dimensions to output noise for\""), ("translation_context", "BLT_I18NCONTEXT_ID_TEXTURE"), ("update", "\"rna_ShaderNode_socket_update\"")] },
            PropertyDef { identifier: "distance", kind: PropKind::Enum, extra_args: "", sdna: Some("distance"), label: "Distance Metric", description: "The distance metric used to compute the texture", struct_type: None, enum_items: Some("prop_distance_items"), range: None, soft_range: None, default_value: "", update: "\"rna_ShaderNode_socket_update\"", funcs: "", chain: &[("sdna", "\"distance\""), ("items", "prop_distance_items"), ("label", "\"Distance Metric\""), ("description", "\"The distance metric used to compute the texture\""), ("update", "\"rna_ShaderNode_socket_update\"")] },
            PropertyDef { identifier: "feature", kind: PropKind::Enum, extra_args: "", sdna: Some("feature"), label: "Feature Output", description: "The Voronoi feature that the node will compute", struct_type: None, enum_items: Some("prop_feature_items"), range: None, soft_range: None, default_value: "", update: "\"rna_ShaderNode_socket_update\"", funcs: "", chain: &[("sdna", "\"feature\""), ("items", "prop_feature_items"), ("label", "\"Feature Output\""), ("description", "\"The Voronoi feature that the node will compute\""), ("update", "\"rna_ShaderNode_socket_update\"")] },
            PropertyDef { identifier: "normalize", kind: PropKind::Bool, extra_args: "", sdna: Some("normalize"), label: "Normalize", description: "Normalize output Distance to 0.0 to 1.0 range", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"normalize\""), ("label", "\"Normalize\""), ("description", "\"Normalize output Distance to 0.0 to 1.0 range\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[("def_sh_tex", "brna, srna")],
    },
    StructDef {
        name: "", base: None, defined_by: "def_sh_tex_wave",
        sdna_from: Some(("NodeTexWave", "storage")), sdna: None, label: "", description: "", icon: "",
        chain: &[("sdna_from", "\"NodeTexWave\", \"storage\"")],
        properties: &[
            PropertyDef { identifier: "wave_type", kind: PropKind::Enum, extra_args: "", sdna: Some("wave_type"), label: "Wave Type", description: "", struct_type: None, enum_items: Some("prop_wave_type_items"), range: None, soft_range: None, default_value: "", update: "\"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"wave_type\""), ("items", "prop_wave_type_items"), ("label", "\"Wave Type\""), ("update", "\"rna_Node_update\"")] },
            PropertyDef { identifier: "bands_direction", kind: PropKind::Enum, extra_args: "", sdna: Some("bands_direction"), label: "Bands Direction", description: "", struct_type: None, enum_items: Some("prop_wave_bands_direction_items"), range: None, soft_range: None, default_value: "", update: "\"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"bands_direction\""), ("items", "prop_wave_bands_direction_items"), ("label", "\"Bands Direction\""), ("update", "\"rna_Node_update\"")] },
            PropertyDef { identifier: "rings_direction", kind: PropKind::Enum, extra_args: "", sdna: Some("rings_direction"), label: "Rings Direction", description: "", struct_type: None, enum_items: Some("prop_wave_rings_direction_items"), range: None, soft_range: None, default_value: "", update: "\"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"rings_direction\""), ("items", "prop_wave_rings_direction_items"), ("label", "\"Rings Direction\""), ("update", "\"rna_Node_update\"")] },
            PropertyDef { identifier: "wave_profile", kind: PropKind::Enum, extra_args: "", sdna: Some("wave_profile"), label: "Wave Profile", description: "", struct_type: None, enum_items: Some("prop_wave_profile_items"), range: None, soft_range: None, default_value: "", update: "\"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"wave_profile\""), ("items", "prop_wave_profile_items"), ("label", "\"Wave Profile\""), ("update", "\"rna_Node_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[("def_sh_tex", "brna, srna")],
    },
    StructDef {
        name: "", base: None, defined_by: "def_sh_tex_white_noise",
        sdna_from: None, sdna: None, label: "", description: "", icon: "",
        chain: &[],
        properties: &[
            PropertyDef { identifier: "noise_dimensions", kind: PropKind::Enum, extra_args: "", sdna: Some("custom1"), label: "Dimensions", description: "Number of dimensions to output noise for", struct_type: None, enum_items: Some("rna_enum_node_tex_dimensions_items"), range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_ShaderNode_socket_update\"", funcs: "", chain: &[("sdna", "\"custom1\""), ("items", "rna_enum_node_tex_dimensions_items"), ("label", "\"Dimensions\""), ("description", "\"Number of dimensions to output noise for\""), ("translation_context", "BLT_I18NCONTEXT_ID_TEXTURE"), ("update", "NC_NODE | NA_EDITED, \"rna_ShaderNode_socket_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "", base: None, defined_by: "def_sh_tex_coord",
        sdna_from: None, sdna: None, label: "", description: "", icon: "",
        chain: &[],
        properties: &[
            PropertyDef { identifier: "object", kind: PropKind::Pointer, extra_args: "", sdna: Some("id"), label: "Object", description: "Use coordinates from this object (for object texture coordinates output)", struct_type: Some("Object"), enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_update_relations\"", funcs: "", chain: &[("sdna", "\"id\""), ("struct_type", "\"Object\""), ("editable", ""), ("id_refcount", ""), ("overridable_library", ""), ("label", "\"Object\""), ("description", "\"Use coordinates from this object (for object texture coordinates output)\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update_relations\"")] },
            PropertyDef { identifier: "from_instancer", kind: PropKind::Bool, extra_args: "", sdna: Some("custom1|1"), label: "From Instancer", description: "Use the parent of the instance object if possible", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"custom1\", 1"), ("label", "\"From Instancer\""), ("description", "\"Use the parent of the instance object if possible\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "", base: None, defined_by: "def_sh_vect_transform",
        sdna_from: Some(("NodeShaderVectTransform", "storage")), sdna: None, label: "", description: "", icon: "",
        chain: &[("sdna_from", "\"NodeShaderVectTransform\", \"storage\"")],
        properties: &[
            PropertyDef { identifier: "vector_type", kind: PropKind::Enum, extra_args: "", sdna: Some("type"), label: "Type", description: "", struct_type: None, enum_items: Some("prop_vect_type_items"), range: None, soft_range: None, default_value: "", update: "\"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"type\""), ("items", "prop_vect_type_items"), ("label", "\"Type\""), ("update", "\"rna_Node_update\"")] },
            PropertyDef { identifier: "convert_from", kind: PropKind::Enum, extra_args: "", sdna: None, label: "Convert From", description: "Space to convert from", struct_type: None, enum_items: Some("rna_enum_shader_vect_transform_space_items"), range: None, soft_range: None, default_value: "", update: "\"rna_Node_update\"", funcs: "nullptr, nullptr, \"rna_NodeShaderVectTransform_space_itemf\"", chain: &[("items", "rna_enum_shader_vect_transform_space_items"), ("funcs", "nullptr, nullptr, \"rna_NodeShaderVectTransform_space_itemf\""), ("label", "\"Convert From\""), ("description", "\"Space to convert from\""), ("update", "\"rna_Node_update\"")] },
            PropertyDef { identifier: "convert_to", kind: PropKind::Enum, extra_args: "", sdna: None, label: "Convert To", description: "Space to convert to", struct_type: None, enum_items: Some("rna_enum_shader_vect_transform_space_items"), range: None, soft_range: None, default_value: "SHD_VECT_TRANSFORM_SPACE_OBJECT", update: "\"rna_Node_update\"", funcs: "nullptr, nullptr, \"rna_NodeShaderVectTransform_space_itemf\"", chain: &[("items", "rna_enum_shader_vect_transform_space_items"), ("default_value", "SHD_VECT_TRANSFORM_SPACE_OBJECT"), ("funcs", "nullptr, nullptr, \"rna_NodeShaderVectTransform_space_itemf\""), ("label", "\"Convert To\""), ("description", "\"Space to convert to\""), ("update", "\"rna_Node_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "", base: None, defined_by: "def_sh_tex_wireframe",
        sdna_from: None, sdna: None, label: "", description: "", icon: "",
        chain: &[],
        properties: &[
            PropertyDef { identifier: "use_pixel_size", kind: PropKind::Bool, extra_args: "", sdna: Some("custom1|1"), label: "Pixel Size", description: "Use screen pixel size instead of world units", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"custom1\", 1"), ("label", "\"Pixel Size\""), ("description", "\"Use screen pixel size instead of world units\""), ("translation_context", "BLT_I18NCONTEXT_UNIT"), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "", base: None, defined_by: "def_metallic",
        sdna_from: None, sdna: None, label: "", description: "", icon: "",
        chain: &[],
        properties: &[
            PropertyDef { identifier: "distribution", kind: PropKind::Enum, extra_args: "", sdna: Some("custom1"), label: "Distribution", description: "Light scattering distribution on rough surface", struct_type: None, enum_items: Some("node_metallic_distribution_items"), range: None, soft_range: None, default_value: "SHD_GLOSSY_MULTI_GGX", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"custom1\""), ("items", "node_metallic_distribution_items"), ("default_value", "SHD_GLOSSY_MULTI_GGX"), ("label", "\"Distribution\""), ("description", "\"Light scattering distribution on rough surface\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
            PropertyDef { identifier: "fresnel_type", kind: PropKind::Enum, extra_args: "", sdna: Some("custom2"), label: "Fresnel Type", description: "Fresnel method used to tint the metal", struct_type: None, enum_items: Some("node_metallic_fresnel_type_items"), range: None, soft_range: None, default_value: "SHD_CONDUCTOR_F82", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"custom2\""), ("items", "node_metallic_fresnel_type_items"), ("default_value", "SHD_CONDUCTOR_F82"), ("label", "\"Fresnel Type\""), ("description", "\"Fresnel method used to tint the metal\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "", base: None, defined_by: "def_glossy",
        sdna_from: None, sdna: None, label: "", description: "", icon: "",
        chain: &[],
        properties: &[
            PropertyDef { identifier: "distribution", kind: PropKind::Enum, extra_args: "", sdna: Some("custom1"), label: "Distribution", description: "Light scattering distribution on rough surface", struct_type: None, enum_items: Some("node_glossy_items"), range: None, soft_range: None, default_value: "SHD_GLOSSY_MULTI_GGX", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"custom1\""), ("items", "node_glossy_items"), ("default_value", "SHD_GLOSSY_MULTI_GGX"), ("label", "\"Distribution\""), ("description", "\"Light scattering distribution on rough surface\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "", base: None, defined_by: "def_glass",
        sdna_from: None, sdna: None, label: "", description: "", icon: "",
        chain: &[],
        properties: &[
            PropertyDef { identifier: "distribution", kind: PropKind::Enum, extra_args: "", sdna: Some("custom1"), label: "Distribution", description: "Light scattering distribution on rough surface", struct_type: None, enum_items: Some("node_glass_items"), range: None, soft_range: None, default_value: "SHD_GLOSSY_MULTI_GGX", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"custom1\""), ("items", "node_glass_items"), ("default_value", "SHD_GLOSSY_MULTI_GGX"), ("label", "\"Distribution\""), ("description", "\"Light scattering distribution on rough surface\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "", base: None, defined_by: "def_sheen",
        sdna_from: None, sdna: None, label: "", description: "", icon: "",
        chain: &[],
        properties: &[
            PropertyDef { identifier: "distribution", kind: PropKind::Enum, extra_args: "", sdna: Some("custom1"), label: "Distribution", description: "Sheen shading model", struct_type: None, enum_items: Some("node_sheen_items"), range: None, soft_range: None, default_value: "SHD_SHEEN_MICROFIBER", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"custom1\""), ("items", "node_sheen_items"), ("default_value", "SHD_SHEEN_MICROFIBER"), ("label", "\"Distribution\""), ("description", "\"Sheen shading model\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "", base: None, defined_by: "def_principled",
        sdna_from: None, sdna: None, label: "", description: "", icon: "",
        chain: &[],
        properties: &[
            PropertyDef { identifier: "distribution", kind: PropKind::Enum, extra_args: "", sdna: Some("custom1"), label: "Distribution", description: "Light scattering distribution on rough surface", struct_type: None, enum_items: Some("node_principled_distribution_items"), range: None, soft_range: None, default_value: "SHD_GLOSSY_MULTI_GGX", update: "NC_NODE | NA_EDITED, \"rna_ShaderNode_socket_update\"", funcs: "", chain: &[("sdna", "\"custom1\""), ("items", "node_principled_distribution_items"), ("default_value", "SHD_GLOSSY_MULTI_GGX"), ("label", "\"Distribution\""), ("description", "\"Light scattering distribution on rough surface\""), ("update", "NC_NODE | NA_EDITED, \"rna_ShaderNode_socket_update\"")] },
            PropertyDef { identifier: "subsurface_method", kind: PropKind::Enum, extra_args: "", sdna: Some("custom2"), label: "Subsurface Method", description: "Method for rendering subsurface scattering", struct_type: None, enum_items: Some("node_subsurface_method_items"), range: None, soft_range: None, default_value: "SHD_SUBSURFACE_RANDOM_WALK", update: "NC_NODE | NA_EDITED, \"rna_ShaderNode_socket_update\"", funcs: "", chain: &[("sdna", "\"custom2\""), ("items", "node_subsurface_method_items"), ("default_value", "SHD_SUBSURFACE_RANDOM_WALK"), ("label", "\"Subsurface Method\""), ("description", "\"Method for rendering subsurface scattering\""), ("update", "NC_NODE | NA_EDITED, \"rna_ShaderNode_socket_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "", base: None, defined_by: "def_light_evaluation",
        sdna_from: None, sdna: None, label: "", description: "", icon: "",
        chain: &[],
        properties: &[
            PropertyDef { identifier: "mode", kind: PropKind::Enum, extra_args: "", sdna: Some("custom1"), label: "Mode", description: "Defines parametrization of the light evaluation", struct_type: None, enum_items: Some("node_light_evaluation_mode_items"), range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_ShaderNode_socket_update\"", funcs: "", chain: &[("sdna", "\"custom1\""), ("items", "node_light_evaluation_mode_items"), ("label", "\"Mode\""), ("description", "\"Defines parametrization of the light evaluation\""), ("update", "NC_NODE | NA_EDITED, \"rna_ShaderNode_socket_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "", base: None, defined_by: "def_refraction",
        sdna_from: None, sdna: None, label: "", description: "", icon: "",
        chain: &[],
        properties: &[
            PropertyDef { identifier: "distribution", kind: PropKind::Enum, extra_args: "", sdna: Some("custom1"), label: "Distribution", description: "Light scattering distribution on rough surface", struct_type: None, enum_items: Some("node_refraction_items"), range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"custom1\""), ("items", "node_refraction_items"), ("label", "\"Distribution\""), ("description", "\"Light scattering distribution on rough surface\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "", base: None, defined_by: "def_scatter",
        sdna_from: None, sdna: None, label: "", description: "", icon: "",
        chain: &[],
        properties: &[
            PropertyDef { identifier: "phase", kind: PropKind::Enum, extra_args: "", sdna: Some("custom1"), label: "Phase", description: "Phase function for the scattered light", struct_type: None, enum_items: Some("node_scatter_phase_items"), range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"custom1\""), ("items", "node_scatter_phase_items"), ("label", "\"Phase\""), ("description", "\"Phase function for the scattered light\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "", base: None, defined_by: "def_volume_coefficients",
        sdna_from: None, sdna: None, label: "", description: "", icon: "",
        chain: &[],
        properties: &[
            PropertyDef { identifier: "phase", kind: PropKind::Enum, extra_args: "", sdna: Some("custom1"), label: "Phase", description: "Phase function for the scattered light", struct_type: None, enum_items: Some("node_scatter_phase_items"), range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"custom1\""), ("items", "node_scatter_phase_items"), ("label", "\"Phase\""), ("description", "\"Phase function for the scattered light\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "", base: None, defined_by: "def_toon",
        sdna_from: None, sdna: None, label: "", description: "", icon: "",
        chain: &[],
        properties: &[
            PropertyDef { identifier: "component", kind: PropKind::Enum, extra_args: "", sdna: Some("custom1"), label: "Component", description: "Toon BSDF component to use", struct_type: None, enum_items: Some("node_toon_items"), range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"custom1\""), ("items", "node_toon_items"), ("label", "\"Component\""), ("description", "\"Toon BSDF component to use\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "", base: None, defined_by: "def_sh_bump",
        sdna_from: None, sdna: None, label: "", description: "", icon: "",
        chain: &[],
        properties: &[
            PropertyDef { identifier: "invert", kind: PropKind::Bool, extra_args: "", sdna: Some("custom1|1"), label: "Invert", description: "Invert the bump mapping direction to push into the surface instead of out", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"custom1\", 1"), ("label", "\"Invert\""), ("description", "\"Invert the bump mapping direction to push into the surface instead of out\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "", base: None, defined_by: "def_hair",
        sdna_from: None, sdna: None, label: "", description: "", icon: "",
        chain: &[],
        properties: &[
            PropertyDef { identifier: "component", kind: PropKind::Enum, extra_args: "", sdna: Some("custom1"), label: "Component", description: "Hair BSDF component to use", struct_type: None, enum_items: Some("node_hair_items"), range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"custom1\""), ("items", "node_hair_items"), ("label", "\"Component\""), ("description", "\"Hair BSDF component to use\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "", base: None, defined_by: "def_hair_principled",
        sdna_from: Some(("NodeShaderHairPrincipled", "storage")), sdna: None, label: "", description: "", icon: "",
        chain: &[("sdna_from", "\"NodeShaderHairPrincipled\", \"storage\"")],
        properties: &[
            PropertyDef { identifier: "model", kind: PropKind::Enum, extra_args: "", sdna: Some("model"), label: "Scattering model", description: "Select from Chiang or Huang model", struct_type: None, enum_items: Some("node_principled_hair_model_items"), range: None, soft_range: None, default_value: "SHD_PRINCIPLED_HAIR_CHIANG", update: "NC_NODE | NA_EDITED, \"rna_ShaderNode_socket_update\"", funcs: "", chain: &[("sdna", "\"model\""), ("label", "\"Scattering model\""), ("description", "\"Select from Chiang or Huang model\""), ("items", "node_principled_hair_model_items"), ("default_value", "SHD_PRINCIPLED_HAIR_CHIANG"), ("update", "NC_NODE | NA_EDITED, \"rna_ShaderNode_socket_update\"")] },
            PropertyDef { identifier: "parametrization", kind: PropKind::Enum, extra_args: "", sdna: Some("parametrization"), label: "Color Parametrization", description: "Select the shader's color parametrization", struct_type: None, enum_items: Some("node_principled_hair_parametrization_items"), range: None, soft_range: None, default_value: "SHD_PRINCIPLED_HAIR_REFLECTANCE", update: "NC_NODE | NA_EDITED, \"rna_ShaderNode_socket_update\"", funcs: "", chain: &[("sdna", "\"parametrization\""), ("label", "\"Color Parametrization\""), ("description", "\"Select the shader's color parametrization\""), ("items", "node_principled_hair_parametrization_items"), ("default_value", "SHD_PRINCIPLED_HAIR_REFLECTANCE"), ("update", "NC_NODE | NA_EDITED, \"rna_ShaderNode_socket_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "", base: None, defined_by: "def_sh_uvmap",
        sdna_from: Some(("bNode", "")), sdna: None, label: "", description: "", icon: "",
        chain: &[("sdna_from", "\"NodeShaderUVMap\", \"storage\""), ("sdna_from", "\"bNode\", nullptr")],
        properties: &[
            PropertyDef { identifier: "from_instancer", kind: PropKind::Bool, extra_args: "", sdna: Some("custom1|1"), label: "From Instancer", description: "Use the parent of the instance object if possible", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"custom1\", 1"), ("label", "\"From Instancer\""), ("description", "\"Use the parent of the instance object if possible\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
            PropertyDef { identifier: "uv_map", kind: PropKind::String, extra_args: "", sdna: None, label: "UV Map", description: "UV coordinates to be used for mapping", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "", chain: &[("label", "\"UV Map\""), ("description", "\"UV coordinates to be used for mapping\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "", base: None, defined_by: "def_sh_vertex_color",
        sdna_from: Some(("bNode", "")), sdna: None, label: "", description: "", icon: "",
        chain: &[("sdna_from", "\"NodeShaderVertexColor\", \"storage\""), ("sdna_from", "\"bNode\", nullptr")],
        properties: &[
            PropertyDef { identifier: "layer_name", kind: PropKind::String, extra_args: "", sdna: None, label: "Color Attribute", description: "Color Attribute", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "", chain: &[("label", "\"Color Attribute\""), ("description", "\"Color Attribute\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "", base: None, defined_by: "def_sh_uvalongstroke",
        sdna_from: None, sdna: None, label: "", description: "", icon: "",
        chain: &[],
        properties: &[
            PropertyDef { identifier: "use_tips", kind: PropKind::Bool, extra_args: "", sdna: Some("custom1|1"), label: "Use Tips", description: "Lower half of the texture is for tips of the stroke", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"custom1\", 1"), ("label", "\"Use Tips\""), ("description", "\"Lower half of the texture is for tips of the stroke\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "", base: None, defined_by: "def_sh_normal_map",
        sdna_from: Some(("bNode", "")), sdna: None, label: "", description: "", icon: "",
        chain: &[("sdna_from", "\"NodeShaderNormalMap\", \"storage\""), ("sdna_from", "\"bNode\", nullptr")],
        properties: &[
            PropertyDef { identifier: "space", kind: PropKind::Enum, extra_args: "", sdna: None, label: "Space", description: "Space of the input normal", struct_type: None, enum_items: Some("prop_space_items"), range: None, soft_range: None, default_value: "", update: "\"rna_Node_update\"", funcs: "", chain: &[("items", "prop_space_items"), ("label", "\"Space\""), ("description", "\"Space of the input normal\""), ("update", "\"rna_Node_update\"")] },
            PropertyDef { identifier: "uv_map", kind: PropKind::String, extra_args: "", sdna: None, label: "UV Map", description: "UV Map for tangent space maps", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "", chain: &[("label", "\"UV Map\""), ("description", "\"UV Map for tangent space maps\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
            PropertyDef { identifier: "convention", kind: PropKind::Enum, extra_args: "", sdna: None, label: "Mode", description: "OpenGL or DirectX", struct_type: None, enum_items: Some("prop_convention_items"), range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "", chain: &[("items", "prop_convention_items"), ("label", "\"Mode\""), ("description", "\"OpenGL or DirectX\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
            PropertyDef { identifier: "base", kind: PropKind::Enum, extra_args: "", sdna: None, label: "Base", description: "Base surface that the normal map is applied relative to, when displacement is used", struct_type: None, enum_items: Some("prop_base_items"), range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "", chain: &[("items", "prop_base_items"), ("label", "\"Base\""), ("description", "\"Base surface that the normal map is applied relative to, when displacement is used\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "", base: None, defined_by: "def_sh_radial_tiling",
        sdna_from: Some(("NodeRadialTiling", "storage")), sdna: None, label: "", description: "", icon: "",
        chain: &[("sdna_from", "\"NodeRadialTiling\", \"storage\"")],
        properties: &[
            PropertyDef { identifier: "normalize", kind: PropKind::Bool, extra_args: "", sdna: Some("normalize"), label: "Normalize", description: "Normalize the X coordinate of the Segment Coordinates output to a [0, 1] interval and offset the Y coordinate into a [0, infinity) interval. When checked, the textures are stretched to fit into each angular segment. When not checked, the parts of the textures that don't fit into each angular segment are cropped", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"normalize\""), ("label", "\"Normalize\""), ("description", "\"Normalize the X coordinate of the Segment Coordinates output to a [0, 1] interval and \" \"offset the Y coordinate into a [0, infinity) interval. When checked, the textures are \" \"stretched to fit into each angular segment. When not checked, the parts of the \" \"textures \" \"that don't fit into each angular segment are cropped\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "NodeRaycastSampleAttributeItem", base: None, defined_by: "rna_def_sh_raycast_sample_attribute_item",
        sdna_from: None, sdna: Some("NodeRaycastSampleAttributeItem"), label: "Raycast Sample Attribute Item", description: "", icon: "",
        chain: &[("label", "\"Raycast Sample Attribute Item\""), ("sdna", "\"NodeRaycastSampleAttributeItem\"")],
        properties: &[
            PropertyDef { identifier: "data_type", kind: PropKind::Enum, extra_args: "", sdna: None, label: "Data Type", description: "", struct_type: None, enum_items: Some("rna_enum_attribute_type_items"), range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_ItemArray_item_update<RaycastSampleAttributeItemsAccessor>\"", funcs: "nullptr, nullptr, \"rna_NodeRaycastSampleAttributeItem_data_type_itemf\"", chain: &[("items", "rna_enum_attribute_type_items"), ("funcs", "nullptr, nullptr, \"rna_NodeRaycastSampleAttributeItem_data_type_itemf\""), ("label", "\"Data Type\""), ("animatable", "false"), ("update", "NC_NODE | NA_EDITED, \"rna_Node_ItemArray_item_update<RaycastSampleAttributeItemsAccessor>\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[("rna_def_node_item_array_socket_item_common", "srna, \"RaycastSampleAttributeItemsAccessor\", false")],
    },
    StructDef {
        name: "NodeRaycastSampleAttributeItems", base: None, defined_by: "rna_def_sh_raycast_sample_attribute_items",
        sdna_from: None, sdna: Some("bNode"), label: "Items", description: "Collection of capture attribute items", icon: "",
        chain: &[("label", "\"Items\""), ("description", "\"Collection of capture attribute items\""), ("sdna", "\"bNode\"")],
        properties: &[
        ],
        functions: &[
        ],
        helper_calls: &[("rna_def_node_item_array_new_with_socket_and_name", "srna, \"NodeRaycastSampleAttributeItem\", \"RaycastSampleAttributeItemsAccessor\""), ("rna_def_node_item_array_common_functions", "srna, \"NodeRaycastSampleAttributeItem\", \"RaycastSampleAttributeItemsAccessor\"")],
    },
    StructDef {
        name: "", base: None, defined_by: "def_sh_raycast",
        sdna_from: Some(("NodeShaderRaycast", "storage")), sdna: None, label: "", description: "", icon: "",
        chain: &[("sdna_from", "\"NodeShaderRaycast\", \"storage\"")],
        properties: &[
            PropertyDef { identifier: "only_local", kind: PropKind::Bool, extra_args: "", sdna: Some("custom1"), label: "Only Local", description: "Only raycast against the object itself", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"custom1\""), ("label", "\"Only Local\""), ("description", "\"Only raycast against the object itself\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
            PropertyDef { identifier: "sample_attribute_items", kind: PropKind::Collection, extra_args: "", sdna: Some("sample_attribute_items|\"sample_attribute_items_num\""), label: "Items", description: "", struct_type: Some("NodeRaycastSampleAttributeItem"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("sdna", "\"sample_attribute_items\", \"sample_attribute_items_num\""), ("struct_type", "\"NodeRaycastSampleAttributeItem\""), ("label", "\"Items\""), ("srna", "\"NodeRaycastSampleAttributeItems\"")] },
            PropertyDef { identifier: "active_index", kind: PropKind::Int, extra_args: "PROP_UNSIGNED", sdna: Some("active_index"), label: "Active Item Index", description: "Index of the active item", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE", funcs: "", chain: &[("sdna", "\"active_index\""), ("label", "\"Active Item Index\""), ("description", "\"Index of the active item\""), ("animatable", "false"), ("no_deg_update", ""), ("update", "NC_NODE")] },
            PropertyDef { identifier: "active_item", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "Active Item Index", description: "Index of the active item", struct_type: Some("NodeRaycastSampleAttributeItem"), enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE", funcs: "\"rna_Node_ItemArray_active_get<RaycastSampleAttributeItemsAccessor>\", \"rna_Node_ItemArray_active_set<RaycastSampleAttributeItemsAccessor>\"", chain: &[("struct_type", "\"NodeRaycastSampleAttributeItem\""), ("funcs", "\"rna_Node_ItemArray_active_get<RaycastSampleAttributeItemsAccessor>\", \"rna_Node_ItemArray_active_set<RaycastSampleAttributeItemsAccessor>\""), ("editable", ""), ("no_deg_update", ""), ("label", "\"Active Item Index\""), ("description", "\"Index of the active item\""), ("update", "NC_NODE")] },
        ],
        functions: &[
        ],
        helper_calls: &[("rna_def_sh_raycast_sample_attribute_item", "brna"), ("rna_def_sh_raycast_sample_attribute_items", "brna")],
    },
    StructDef {
        name: "", base: None, defined_by: "def_sh_displacement",
        sdna_from: Some(("bNode", "")), sdna: None, label: "", description: "", icon: "",
        chain: &[("sdna_from", "\"bNode\", nullptr")],
        properties: &[
            PropertyDef { identifier: "space", kind: PropKind::Enum, extra_args: "", sdna: Some("custom1"), label: "Space", description: "Space of the input height", struct_type: None, enum_items: Some("prop_space_items"), range: None, soft_range: None, default_value: "", update: "\"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"custom1\""), ("items", "prop_space_items"), ("label", "\"Space\""), ("description", "\"Space of the input height\""), ("update", "\"rna_Node_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "", base: None, defined_by: "def_sh_vector_displacement",
        sdna_from: Some(("bNode", "")), sdna: None, label: "", description: "", icon: "",
        chain: &[("sdna_from", "\"bNode\", nullptr")],
        properties: &[
            PropertyDef { identifier: "space", kind: PropKind::Enum, extra_args: "", sdna: Some("custom1"), label: "Space", description: "Space of the input height", struct_type: None, enum_items: Some("prop_space_items"), range: None, soft_range: None, default_value: "", update: "\"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"custom1\""), ("items", "prop_space_items"), ("label", "\"Space\""), ("description", "\"Space of the input height\""), ("update", "\"rna_Node_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "", base: None, defined_by: "def_sh_tangent",
        sdna_from: Some(("bNode", "")), sdna: None, label: "", description: "", icon: "",
        chain: &[("sdna_from", "\"NodeShaderTangent\", \"storage\""), ("sdna_from", "\"bNode\", nullptr")],
        properties: &[
            PropertyDef { identifier: "direction_type", kind: PropKind::Enum, extra_args: "", sdna: None, label: "Direction", description: "Method to use for the tangent", struct_type: None, enum_items: Some("prop_direction_type_items"), range: None, soft_range: None, default_value: "", update: "\"rna_Node_update\"", funcs: "", chain: &[("items", "prop_direction_type_items"), ("label", "\"Direction\""), ("description", "\"Method to use for the tangent\""), ("update", "\"rna_Node_update\"")] },
            PropertyDef { identifier: "axis", kind: PropKind::Enum, extra_args: "", sdna: None, label: "Axis", description: "Axis for radial tangents", struct_type: None, enum_items: Some("prop_axis_items"), range: None, soft_range: None, default_value: "SHD_TANGENT_AXIS_Z", update: "\"rna_Node_update\"", funcs: "", chain: &[("items", "prop_axis_items"), ("default_value", "SHD_TANGENT_AXIS_Z"), ("label", "\"Axis\""), ("description", "\"Axis for radial tangents\""), ("update", "\"rna_Node_update\"")] },
            PropertyDef { identifier: "uv_map", kind: PropKind::String, extra_args: "", sdna: None, label: "UV Map", description: "UV Map for tangent generated from UV", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "", chain: &[("label", "\"UV Map\""), ("description", "\"UV Map for tangent generated from UV\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "", base: None, defined_by: "def_sh_bevel",
        sdna_from: None, sdna: None, label: "", description: "", icon: "",
        chain: &[],
        properties: &[
            PropertyDef { identifier: "samples", kind: PropKind::Int, extra_args: "PROP_UNSIGNED", sdna: Some("custom1"), label: "Samples", description: "Number of rays to trace per shader evaluation", struct_type: None, enum_items: None, range: Some((2.0, 128.0)), soft_range: Some((2.0, 16.0)), default_value: "4", update: "\"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"custom1\""), ("range", "2, 128"), ("soft_range", "2, 16"), ("default_value", "4"), ("label", "\"Samples\""), ("description", "\"Number of rays to trace per shader evaluation\""), ("update", "\"rna_Node_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "", base: None, defined_by: "def_sh_ambient_occlusion",
        sdna_from: None, sdna: None, label: "", description: "", icon: "",
        chain: &[],
        properties: &[
            PropertyDef { identifier: "samples", kind: PropKind::Int, extra_args: "PROP_UNSIGNED", sdna: Some("custom1"), label: "Samples", description: "Number of rays to trace per shader evaluation", struct_type: None, enum_items: None, range: Some((1.0, 128.0)), soft_range: None, default_value: "16", update: "\"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"custom1\""), ("range", "1, 128"), ("default_value", "16"), ("label", "\"Samples\""), ("description", "\"Number of rays to trace per shader evaluation\""), ("update", "\"rna_Node_update\"")] },
            PropertyDef { identifier: "inside", kind: PropKind::Bool, extra_args: "", sdna: Some("custom2|SHD_AO_INSIDE"), label: "Inside", description: "Trace rays towards the inside of the object", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"custom2\", SHD_AO_INSIDE"), ("label", "\"Inside\""), ("description", "\"Trace rays towards the inside of the object\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
            PropertyDef { identifier: "only_local", kind: PropKind::Bool, extra_args: "", sdna: Some("custom2|SHD_AO_LOCAL"), label: "Only Local", description: "Only consider the object itself when computing AO", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"custom2\", SHD_AO_LOCAL"), ("label", "\"Only Local\""), ("description", "\"Only consider the object itself when computing AO\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "", base: None, defined_by: "def_sh_subsurface",
        sdna_from: None, sdna: None, label: "", description: "", icon: "",
        chain: &[],
        properties: &[
            PropertyDef { identifier: "falloff", kind: PropKind::Enum, extra_args: "", sdna: Some("custom1"), label: "Method", description: "Method for rendering subsurface scattering", struct_type: None, enum_items: Some("node_subsurface_method_items"), range: None, soft_range: None, default_value: "SHD_SUBSURFACE_RANDOM_WALK", update: "NC_NODE | NA_EDITED, \"rna_ShaderNode_socket_update\"", funcs: "", chain: &[("sdna", "\"custom1\""), ("items", "node_subsurface_method_items"), ("default_value", "SHD_SUBSURFACE_RANDOM_WALK"), ("label", "\"Method\""), ("description", "\"Method for rendering subsurface scattering\""), ("update", "NC_NODE | NA_EDITED, \"rna_ShaderNode_socket_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "", base: None, defined_by: "def_sh_tex_ies",
        sdna_from: Some(("bNode", "")), sdna: None, label: "", description: "", icon: "",
        chain: &[("sdna_from", "\"NodeShaderTexIES\", \"storage\""), ("sdna_from", "\"bNode\", nullptr")],
        properties: &[
            PropertyDef { identifier: "ies", kind: PropKind::Pointer, extra_args: "", sdna: Some("id"), label: "IES Text", description: "Internal IES file", struct_type: Some("Text"), enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"id\""), ("struct_type", "\"Text\""), ("editable", ""), ("id_refcount", ""), ("overridable_library", ""), ("label", "\"IES Text\""), ("description", "\"Internal IES file\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
            PropertyDef { identifier: "filepath", kind: PropKind::String, extra_args: "PROP_FILEPATH", sdna: None, label: "File Path", description: "IES light path", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "", chain: &[("label", "\"File Path\""), ("description", "\"IES light path\""), ("path_supports_blend_relative", ""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
            PropertyDef { identifier: "mode", kind: PropKind::Enum, extra_args: "", sdna: None, label: "Source", description: "Whether the IES file is loaded from disk or from a text data-block", struct_type: None, enum_items: Some("node_ies_mode_items"), range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "nullptr, \"rna_ShaderNodeTexIES_mode_set\"", chain: &[("funcs", "nullptr, \"rna_ShaderNodeTexIES_mode_set\""), ("items", "node_ies_mode_items"), ("label", "\"Source\""), ("description", "\"Whether the IES file is loaded from disk or from a text data-block\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "", base: None, defined_by: "def_sh_output_aov",
        sdna_from: Some(("bNode", "")), sdna: None, label: "", description: "", icon: "",
        chain: &[("sdna_from", "\"NodeShaderOutputAOV\", \"storage\""), ("sdna_from", "\"bNode\", nullptr")],
        properties: &[
            PropertyDef { identifier: "aov_name", kind: PropKind::String, extra_args: "", sdna: Some("name"), label: "Name", description: "Name of the AOV that this output writes to", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"name\""), ("label", "\"Name\""), ("description", "\"Name of the AOV that this output writes to\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "", base: None, defined_by: "def_sh_combsep_color",
        sdna_from: Some(("NodeCombSepColor", "storage")), sdna: None, label: "", description: "", icon: "",
        chain: &[("sdna_from", "\"NodeCombSepColor\", \"storage\"")],
        properties: &[
            PropertyDef { identifier: "mode", kind: PropKind::Enum, extra_args: "", sdna: None, label: "Mode", description: "Mode of color processing", struct_type: None, enum_items: Some("rna_enum_node_combsep_color_items"), range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_socket_update\"", funcs: "", chain: &[("items", "rna_enum_node_combsep_color_items"), ("label", "\"Mode\""), ("description", "\"Mode of color processing\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_socket_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "", base: None, defined_by: "def_sh_script",
        sdna_from: Some(("bNode", "")), sdna: None, label: "", description: "", icon: "",
        chain: &[("sdna_from", "\"NodeShaderScript\", \"storage\""), ("sdna_from", "\"bNode\", nullptr")],
        properties: &[
            PropertyDef { identifier: "script", kind: PropKind::Pointer, extra_args: "", sdna: Some("id"), label: "Script", description: "Internal shader script to define the shader", struct_type: Some("Text"), enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_ShaderNodeScript_update\"", funcs: "", chain: &[("sdna", "\"id\""), ("struct_type", "\"Text\""), ("editable", ""), ("id_refcount", ""), ("overridable_library", ""), ("label", "\"Script\""), ("description", "\"Internal shader script to define the shader\""), ("update", "NC_NODE | NA_EDITED, \"rna_ShaderNodeScript_update\"")] },
            PropertyDef { identifier: "filepath", kind: PropKind::String, extra_args: "PROP_FILEPATH", sdna: None, label: "File Path", description: "Shader script path", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_ShaderNodeScript_update\"", funcs: "", chain: &[("label", "\"File Path\""), ("description", "\"Shader script path\""), ("path_supports_blend_relative", ""), ("update", "NC_NODE | NA_EDITED, \"rna_ShaderNodeScript_update\"")] },
            PropertyDef { identifier: "mode", kind: PropKind::Enum, extra_args: "", sdna: None, label: "Script Source", description: "", struct_type: None, enum_items: Some("node_script_mode_items"), range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "nullptr, \"rna_ShaderNodeScript_mode_set\"", chain: &[("funcs", "nullptr, \"rna_ShaderNodeScript_mode_set\""), ("items", "node_script_mode_items"), ("label", "\"Script Source\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
            PropertyDef { identifier: "use_auto_update", kind: PropKind::Bool, extra_args: "", sdna: Some("flag|NODE_SCRIPT_AUTO_UPDATE"), label: "Auto Update", description: "Automatically update the shader when the .osl file changes (external scripts only)", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("sdna", "\"flag\", NODE_SCRIPT_AUTO_UPDATE"), ("label", "\"Auto Update\""), ("description", "\"Automatically update the shader when the .osl file changes (external scripts only)\"")] },
            PropertyDef { identifier: "bytecode", kind: PropKind::String, extra_args: "", sdna: None, label: "Bytecode", description: "Compile bytecode for shader script node", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "\"rna_ShaderNodeScript_bytecode_get\", \"rna_ShaderNodeScript_bytecode_length\", \"rna_ShaderNodeScript_bytecode_set\"", chain: &[("funcs", "\"rna_ShaderNodeScript_bytecode_get\", \"rna_ShaderNodeScript_bytecode_length\", \"rna_ShaderNodeScript_bytecode_set\""), ("label", "\"Bytecode\""), ("description", "\"Compile bytecode for shader script node\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
            PropertyDef { identifier: "bytecode_hash", kind: PropKind::String, extra_args: "", sdna: None, label: "Bytecode Hash", description: "Hash of compile bytecode, for quick equality checking", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "", chain: &[("label", "\"Bytecode Hash\""), ("description", "\"Hash of compile bytecode, for quick equality checking\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
        ],
        functions: &[
            FunctionDef { identifier: "find_socket", callback: "rna_ShaderNodeScript_find_socket", description: "Find a socket by name", chain: &[("description", "\"Find a socket by name\"")], params: &[
                PropertyDef { identifier: "name", kind: PropKind::String, extra_args: "", sdna: None, label: "Socket name", description: "", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("label", "\"Socket name\""), ("required", "")] },
                PropertyDef { identifier: "is_output", kind: PropKind::Bool, extra_args: "", sdna: None, label: "Output", description: "Whether the socket is an output", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("label", "\"Output\""), ("description", "\"Whether the socket is an output\"")] },
                PropertyDef { identifier: "result", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "", description: "", struct_type: Some("NodeSocket"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("struct_type", "\"NodeSocket\""), ("function_return", "")] },
            ] },
            FunctionDef { identifier: "add_socket", callback: "rna_ShaderNodeScript_add_socket", description: "Add a socket", chain: &[("description", "\"Add a socket\""), ("use_self_id", "")], params: &[
                PropertyDef { identifier: "name", kind: PropKind::String, extra_args: "", sdna: None, label: "Name", description: "", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("label", "\"Name\""), ("required", "")] },
                PropertyDef { identifier: "type", kind: PropKind::Enum, extra_args: "", sdna: None, label: "Type", description: "", struct_type: None, enum_items: Some("rna_enum_node_socket_type_items"), range: None, soft_range: None, default_value: "SOCK_FLOAT", update: "", funcs: "", chain: &[("label", "\"Type\""), ("items", "rna_enum_node_socket_type_items"), ("default_value", "SOCK_FLOAT"), ("required", "")] },
                PropertyDef { identifier: "is_output", kind: PropKind::Bool, extra_args: "", sdna: None, label: "Output", description: "Whether the socket is an output", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("label", "\"Output\""), ("description", "\"Whether the socket is an output\"")] },
                PropertyDef { identifier: "result", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "", description: "", struct_type: Some("NodeSocket"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("struct_type", "\"NodeSocket\""), ("function_return", "")] },
            ] },
            FunctionDef { identifier: "remove_socket", callback: "rna_ShaderNodeScript_remove_socket", description: "Remove a socket", chain: &[("description", "\"Remove a socket\""), ("use_self_id", "")], params: &[
                PropertyDef { identifier: "sock", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "Socket", description: "", struct_type: Some("NodeSocket"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("struct_type", "\"NodeSocket\""), ("label", "\"Socket\""), ("never_null", ""), ("required", "")] },
            ] },
        ],
        helper_calls: &[],
    },
];
pub const REGISTRATIONS: &[Registration] = &[
    Registration { base: "ShaderNode", struct_name: "ShaderNodeAddShader", define_fn: None },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeAmbientOcclusion", define_fn: Some("def_sh_ambient_occlusion") },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeAttribute", define_fn: Some("def_sh_attribute") },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeBackground", define_fn: None },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeBevel", define_fn: Some("def_sh_bevel") },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeBlackbody", define_fn: None },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeBrightContrast", define_fn: None },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeBsdfAnisotropic", define_fn: Some("def_glossy") },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeBsdfDiffuse", define_fn: None },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeBsdfGlass", define_fn: Some("def_glass") },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeBsdfHair", define_fn: Some("def_hair") },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeBsdfHairPrincipled", define_fn: Some("def_hair_principled") },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeBsdfMetallic", define_fn: Some("def_metallic") },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeBsdfPrincipled", define_fn: Some("def_principled") },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeBsdfOpenPBR", define_fn: None },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeBsdfRayPortal", define_fn: None },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeBsdfRefraction", define_fn: Some("def_refraction") },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeBsdfSheen", define_fn: Some("def_sheen") },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeBsdfToon", define_fn: Some("def_toon") },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeBsdfTranslucent", define_fn: None },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeBsdfTransparent", define_fn: None },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeBump", define_fn: Some("def_sh_bump") },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeCameraData", define_fn: None },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeClamp", define_fn: Some("def_clamp") },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeCombineColor", define_fn: Some("def_sh_combsep_color") },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeCombineXYZ", define_fn: None },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeDisplacement", define_fn: Some("def_sh_displacement") },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeEeveeSpecular", define_fn: None },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeEmission", define_fn: None },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeFloatCurve", define_fn: Some("def_float_curve") },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeFresnel", define_fn: None },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeGamma", define_fn: None },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeHairInfo", define_fn: None },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeHoldout", define_fn: None },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeHueSaturation", define_fn: None },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeInvert", define_fn: None },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeLayerWeight", define_fn: None },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeLightAccumulation", define_fn: None },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeLightEvaluation", define_fn: Some("def_light_evaluation") },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeLightFalloff", define_fn: None },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeLightInfo", define_fn: None },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeLightIterInternalInput", define_fn: None },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeLightIterInternalOutput", define_fn: None },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeLightPath", define_fn: None },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeMapping", define_fn: Some("def_sh_mapping") },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeMapRange", define_fn: Some("def_map_range") },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeMath", define_fn: Some("def_math") },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeMix", define_fn: Some("def_sh_mix") },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeMixRGB", define_fn: Some("def_mix_rgb") },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeMixShader", define_fn: None },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeNewGeometry", define_fn: None },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeNormal", define_fn: None },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeNormalMap", define_fn: Some("def_sh_normal_map") },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeObjectInfo", define_fn: None },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeOutputAOV", define_fn: Some("def_sh_output_aov") },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeOutputLight", define_fn: Some("def_sh_output") },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeOutputLineStyle", define_fn: Some("def_sh_output_linestyle") },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeOutputMaterial", define_fn: Some("def_sh_output") },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeOutputWorld", define_fn: Some("def_sh_output") },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeParticleInfo", define_fn: None },
    Registration { base: "ShaderNode", struct_name: "ShaderNodePointInfo", define_fn: None },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeRadialTiling", define_fn: Some("def_sh_radial_tiling") },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeRaycast", define_fn: Some("def_sh_raycast") },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeRGB", define_fn: None },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeRGBCurve", define_fn: Some("def_rgb_curve") },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeRGBToBW", define_fn: None },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeScript", define_fn: Some("def_sh_script") },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeSeparateColor", define_fn: Some("def_sh_combsep_color") },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeSeparateXYZ", define_fn: None },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeShaderToRGB", define_fn: None },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeShadowRaycast", define_fn: None },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeSqueeze", define_fn: None },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeSubsurfaceScattering", define_fn: Some("def_sh_subsurface") },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeTangent", define_fn: Some("def_sh_tangent") },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeTexBrick", define_fn: Some("def_sh_tex_brick") },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeTexChecker", define_fn: Some("def_sh_tex_checker") },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeTexCoord", define_fn: Some("def_sh_tex_coord") },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeTexEnvironment", define_fn: Some("def_sh_tex_environment") },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeTexGabor", define_fn: Some("def_sh_tex_gabor") },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeTexGradient", define_fn: Some("def_sh_tex_gradient") },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeTexIES", define_fn: Some("def_sh_tex_ies") },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeTexImage", define_fn: Some("def_sh_tex_image") },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeTexMagic", define_fn: Some("def_sh_tex_magic") },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeTexNoise", define_fn: Some("def_sh_tex_noise") },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeTexSky", define_fn: Some("def_sh_tex_sky") },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeTexVoronoi", define_fn: Some("def_sh_tex_voronoi") },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeTexWave", define_fn: Some("def_sh_tex_wave") },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeTexWhiteNoise", define_fn: Some("def_sh_tex_white_noise") },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeUVAlongStroke", define_fn: Some("def_sh_uvalongstroke") },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeUVMap", define_fn: Some("def_sh_uvmap") },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeValToRGB", define_fn: Some("def_colorramp") },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeValue", define_fn: None },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeVectorCurve", define_fn: Some("def_vector_curve") },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeVectorDisplacement", define_fn: Some("def_sh_vector_displacement") },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeVectorMath", define_fn: Some("def_vector_math") },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeVectorRotate", define_fn: Some("def_sh_vector_rotate") },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeVectorTransform", define_fn: Some("def_sh_vect_transform") },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeVertexColor", define_fn: Some("def_sh_vertex_color") },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeVolumeAbsorption", define_fn: None },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeVolumeInfo", define_fn: None },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeVolumePrincipled", define_fn: None },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeVolumeScatter", define_fn: Some("def_scatter") },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeVolumeCoefficients", define_fn: Some("def_volume_coefficients") },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeWavelength", define_fn: None },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeWireframe", define_fn: Some("def_sh_tex_wireframe") },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeGroup", define_fn: Some("def_group") },
];

// ---------------------------------------------------------------------------
// Runtime callbacks, ported over local stand-in types. Path absolutize /
// relativize against the blend file and render-engine script updates need
// the real Main/context and are recorded as events / left to the caller.
// ---------------------------------------------------------------------------

pub mod sock {
    pub const FLOAT: i64 = 0;
    pub const VECTOR: i64 = 1;
    pub const RGBA: i64 = 2;
    pub const ROTATION: i64 = 14;
}

pub const NTREE_SHADER: i64 = 0;
pub const NTREE_COMPOSIT: i64 = 1;
pub const NTREE_GEOMETRY: i64 = 3;
pub const NODE_DO_OUTPUT: i32 = 64;
pub const NODE_SCRIPT_EXTERNAL: i32 = 1;
pub const NODE_IES_EXTERNAL: i32 = 1;
pub const NODE_SCRIPT_AUTO_UPDATE: i32 = 1;
pub const SHD_ATTRIBUTE_LIGHT: i64 = 4;
pub const SHD_VECT_TRANSFORM_SPACE_LIGHT: i64 = 3;
/// Shader-from value for object shading (DNA_space_types.h SNODE_SHADER_OBJECT).
pub const SNODE_SHADER_OBJECT: i32 = 0;

/// Mix-node data-type callback: rotation is only offered in geometry and
/// compositor trees; float/vector/color always are.
pub fn mix_data_type_items(items: &[EnumItem], tree_type: i64) -> Vec<EnumItem> {
    filter_enum_items(items, |item| {
        if item.value == sock::ROTATION
            && matches!(tree_type, NTREE_GEOMETRY | NTREE_COMPOSIT)
        {
            return true;
        }
        matches!(item.value, sock::FLOAT | sock::VECTOR | sock::RGBA)
    })
}

/// Raycast sample-attribute data types: float, float3 and color only.
pub fn raycast_sample_attribute_data_type_items(items: &[EnumItem]) -> Vec<EnumItem> {
    filter_enum_items(items, |item| matches!(item.value, 10 | 48 | 47))
}

/// Context facts the attribute / vector-transform item callbacks consult.
#[derive(Clone, Copy, Debug, Default)]
pub struct ShaderContext {
    pub has_scene: bool,
    pub has_space_node: bool,
    pub engine_is_cycles: bool,
    pub shader_from: i32,
}

impl ShaderContext {
    fn supports_light(&self) -> bool {
        // Mirrors the upstream predicate exactly.
        !self.engine_is_cycles && self.shader_from == SNODE_SHADER_OBJECT
    }
    fn usable(&self) -> bool {
        self.has_scene && self.has_space_node
    }
}

/// Attribute-type callback: without a usable context the full table is
/// returned; otherwise the light entry is dropped unless supported.
pub fn shader_attribute_type_items(
    items: &[EnumItem],
    context: Option<ShaderContext>,
) -> Vec<EnumItem> {
    match context {
        Some(ctx) if ctx.usable() => {
            let supports = ctx.supports_light();
            filter_enum_items(items, |item| supports || item.value != SHD_ATTRIBUTE_LIGHT)
        }
        _ => items.to_vec(),
    }
}

/// Vector-transform space callback, same shape as the attribute one.
pub fn vect_transform_space_items(
    items: &[EnumItem],
    context: Option<ShaderContext>,
) -> Vec<EnumItem> {
    match context {
        Some(ctx) if ctx.usable() => {
            let supports = ctx.supports_light();
            filter_enum_items(items, |item| {
                supports || item.value != SHD_VECT_TRANSFORM_SPACE_LIGHT
            })
        }
        _ => items.to_vec(),
    }
}

/// Stand-in for a node with an optional text data-block reference.
#[derive(Clone, Debug, Default)]
pub struct TextRefNode {
    pub mode: i32,
    pub filepath: String,
    pub flag: i32,
    /// (filepath of the referenced text block, its user count)
    pub text: Option<(String, i32)>,
    pub events: Vec<&'static str>,
}

impl TextRefNode {
    /// Shared mode-set logic of the IES and script nodes: on a real change,
    /// clear the filepath, adopt the text block's filepath when switching to
    /// external, then drop the text reference (decrementing its users).
    /// Returns the adopted filepath before blend-relative conversion, which
    /// needs the real blend path and is left to the caller.
    fn set_mode(&mut self, value: i32, external_value: i32) -> Option<String> {
        if self.mode == value {
            return None;
        }
        self.mode = value;
        self.filepath.clear();
        let mut adopted = None;
        if let Some((text_filepath, users)) = self.text.take() {
            if value == external_value && !text_filepath.is_empty() {
                self.filepath = text_filepath.clone();
                adopted = Some(text_filepath);
            }
            let _ = users - 1; // id_us_min
            self.events.push("text_ref_dropped");
        }
        adopted
    }

    pub fn ies_mode_set(&mut self, value: i32) -> Option<String> {
        self.set_mode(value, NODE_IES_EXTERNAL)
    }

    pub fn script_mode_set(&mut self, value: i32, bytecode: &mut Option<String>, hash: &mut String) -> Option<String> {
        if self.mode == value {
            return None;
        }
        let adopted = self.set_mode(value, NODE_SCRIPT_EXTERNAL);
        self.flag &= !NODE_SCRIPT_AUTO_UPDATE;
        *bytecode = None;
        hash.clear();
        adopted
    }
}

/// Script node bytecode accessors.
#[derive(Clone, Debug, Default)]
pub struct ScriptBytecode {
    pub bytecode: Option<String>,
    pub bytecode_hash: String,
}

impl ScriptBytecode {
    pub fn get(&self) -> &str {
        self.bytecode.as_deref().unwrap_or("")
    }
    pub fn length(&self) -> usize {
        self.bytecode.as_ref().map_or(0, |code| code.len())
    }
    pub fn set(&mut self, value: Option<&str>) {
        self.bytecode = match value {
            Some(text) if !text.is_empty() => Some(text.to_owned()),
            _ => None,
        };
    }
}

/// Image-texture update and script update both tag the node property and
/// re-ensure invariants; the image one also tags relations and notifies.
pub fn tex_image_update_events() -> [&'static str; 4] {
    ["tag_node_property", "ensure_invariants", "relations_tag_update", "notifier_image"]
}

pub fn script_update_events(engine_updates_scripts: bool) -> Vec<&'static str> {
    let mut events = Vec::new();
    if engine_updates_scripts {
        events.push("engine_update_script_node");
    }
    events.push("tag_node_property");
    events.push("ensure_invariants");
    events
}

/// One output node in a tree, for the active-output setter.
#[derive(Clone, Copy, Debug, Default)]
pub struct OutputNode {
    pub type_legacy: i32,
    pub flag: i32,
}

/// Setting a shader node as active output clears the flag on every node of
/// the same type first; unsetting only clears its own flag.
pub fn is_active_output_set(nodes: &mut [OutputNode], index: usize, value: bool) {
    if value {
        let type_legacy = nodes[index].type_legacy;
        for node in nodes.iter_mut() {
            if node.type_legacy == type_legacy {
                node.flag &= !NODE_DO_OUTPUT;
            }
        }
        nodes[index].flag |= NODE_DO_OUTPUT;
    } else {
        nodes[index].flag &= !NODE_DO_OUTPUT;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(value: i64) -> EnumItem {
        EnumItem { value, value_symbol: "", identifier: "X", icon_symbol: "0", name: "", description: "" }
    }

    #[test]
    fn mix_rotation_only_in_geometry_or_compositor() {
        let table = enum_table("rna_enum_mix_data_type_items").expect("mix table");
        assert_eq!(mix_data_type_items(table.items, NTREE_SHADER).len(), 3);
        assert_eq!(mix_data_type_items(table.items, NTREE_GEOMETRY).len(), 4);
        assert_eq!(mix_data_type_items(table.items, NTREE_COMPOSIT).len(), 4);
    }

    #[test]
    fn light_items_depend_on_context() {
        let items = [item(0), item(SHD_ATTRIBUTE_LIGHT)];
        assert_eq!(shader_attribute_type_items(&items, None).len(), 2);
        let ctx = ShaderContext { has_scene: true, has_space_node: true, engine_is_cycles: true, shader_from: SNODE_SHADER_OBJECT };
        assert_eq!(shader_attribute_type_items(&items, Some(ctx)).len(), 1);
        let ctx = ShaderContext { engine_is_cycles: false, ..ctx };
        assert_eq!(shader_attribute_type_items(&items, Some(ctx)).len(), 2);
    }

    #[test]
    fn mode_set_adopts_text_filepath_and_clears_bytecode() {
        let mut node = TextRefNode {
            mode: 0,
            filepath: "old".into(),
            flag: NODE_SCRIPT_AUTO_UPDATE,
            text: Some(("//script.osl".into(), 2)),
            events: Vec::new(),
        };
        let mut bytecode = Some("code".to_owned());
        let mut hash = "abc".to_owned();
        let adopted = node.script_mode_set(NODE_SCRIPT_EXTERNAL, &mut bytecode, &mut hash);
        assert_eq!(adopted.as_deref(), Some("//script.osl"));
        assert_eq!(node.filepath, "//script.osl");
        assert!(node.text.is_none());
        assert_eq!(node.flag & NODE_SCRIPT_AUTO_UPDATE, 0);
        assert!(bytecode.is_none() && hash.is_empty());
        // Same mode again: no change.
        assert!(node.script_mode_set(NODE_SCRIPT_EXTERNAL, &mut bytecode, &mut hash).is_none());
    }

    #[test]
    fn bytecode_accessors() {
        let mut code = ScriptBytecode::default();
        assert_eq!(code.get(), "");
        assert_eq!(code.length(), 0);
        code.set(Some("oso"));
        assert_eq!(code.length(), 3);
        code.set(Some(""));
        assert!(code.bytecode.is_none());
    }

    #[test]
    fn active_output_is_exclusive_per_type() {
        let mut nodes = [
            OutputNode { type_legacy: 1, flag: NODE_DO_OUTPUT },
            OutputNode { type_legacy: 1, flag: 0 },
            OutputNode { type_legacy: 2, flag: NODE_DO_OUTPUT },
        ];
        is_active_output_set(&mut nodes, 1, true);
        assert_eq!(nodes[0].flag & NODE_DO_OUTPUT, 0);
        assert_ne!(nodes[1].flag & NODE_DO_OUTPUT, 0);
        assert_ne!(nodes[2].flag & NODE_DO_OUTPUT, 0);
        is_active_output_set(&mut nodes, 1, false);
        assert_eq!(nodes[1].flag & NODE_DO_OUTPUT, 0);
    }

    #[test]
    fn registrations_cover_shader_nodes() {
        assert_eq!(REGISTRATIONS.len(), 106);
        assert!(registration("ShaderNodeTexImage").is_some());
    }
}

