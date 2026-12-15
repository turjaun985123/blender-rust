//! Rust mirror of upstream `intern/cycles/scene/shader_nodes.cpp`.
//!
//! The full registered node surface as data: every node type with its
//! sockets (name, UI label, direction, kind, default expression, implicit
//! link, enum table with verified values), texture-mapping sockets expanded
//! into texture nodes, plus compile/lowering and constant-folding logic over
//! stand-in graph records. SVM/OSL emission is lowered to op records rather
//! than driving a real compiler; image loading, sky precomputation and IES
//! parsing are represented by parameter extraction only.

pub const ORIGINAL_PATH: &str = "intern/cycles/scene/shader_nodes.cpp";
pub const ORIGINAL_LINES: u32 = 9054;
pub const STATUS: &str = "written-partial: SVM/OSL emission lowered to op records; image load, sky precompute (Preetham/Hosek/Nishita) and IES parsing are parameter extraction only; constant folding covers the pure arithmetic/color subset";

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float3 { pub x: f32, pub y: f32, pub z: f32 }
impl Float3 {
    pub const ZERO: Self = Self { x: 0.0, y: 0.0, z: 0.0 };
    pub const ONE: Self = Self { x: 1.0, y: 1.0, z: 1.0 };
    pub fn new(x: f32, y: f32, z: f32) -> Self { Self { x, y, z } }
    pub fn splat(v: f32) -> Self { Self::new(v, v, v) }
    pub fn average(&self) -> f32 { (self.x + self.y + self.z) / 3.0 }
    pub fn map(&self, f: impl Fn(f32) -> f32) -> Self {
        Self::new(f(self.x), f(self.y), f(self.z))
    }
}
impl std::ops::Add for Float3 {
    type Output = Self;
    fn add(self, o: Self) -> Self { Self::new(self.x+o.x, self.y+o.y, self.z+o.z) }
}
impl std::ops::Sub for Float3 {
    type Output = Self;
    fn sub(self, o: Self) -> Self { Self::new(self.x-o.x, self.y-o.y, self.z-o.z) }
}
impl std::ops::Mul<f32> for Float3 {
    type Output = Self;
    fn mul(self, s: f32) -> Self { Self::new(self.x*s, self.y*s, self.z*s) }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SocketKind {
    Float, Int, Boolean, Color, Vector, Point, Normal, String, Closure,
    Enum, Transform, Quaternion, FloatArray, ColorArray, VectorArray, IntArray,
}
impl SocketKind {
    pub fn is_float3(&self) -> bool {
        matches!(self, SocketKind::Color | SocketKind::Vector | SocketKind::Point | SocketKind::Normal)
    }
    pub fn type_name(&self) -> &'static str {
        match self {
            SocketKind::Float => "float", SocketKind::Int => "int",
            SocketKind::Boolean => "boolean", SocketKind::Color => "color",
            SocketKind::Vector => "vector", SocketKind::Point => "point",
            SocketKind::Normal => "normal", SocketKind::String => "string",
            SocketKind::Closure => "closure", SocketKind::Enum => "enum",
            SocketKind::Transform => "transform", SocketKind::Quaternion => "quaternion",
            SocketKind::FloatArray => "float_array", SocketKind::ColorArray => "color_array",
            SocketKind::VectorArray => "vector_array", SocketKind::IntArray => "int_array",
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction { Input, Output, Property }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnumEntry { pub name: &'static str, pub symbol: &'static str, pub value: i64 }

#[derive(Clone, Copy, Debug)]
pub struct SocketDef {
    pub name: &'static str,
    pub ui_name: &'static str,
    pub direction: Direction,
    pub kind: SocketKind,
    pub default_expr: &'static str,
    pub link: &'static str,
    pub enum_entries: &'static [EnumEntry],
}
impl SocketDef {
    pub fn enum_value(&self, name: &str) -> Option<i64> {
        self.enum_entries.iter().find(|e| e.name == name).map(|e| e.value)
    }
    pub fn default_enum(&self) -> Option<&EnumEntry> {
        self.enum_entries.iter().find(|e| e.symbol == self.default_expr)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct NodeDef {
    pub class_name: &'static str,
    pub type_name: &'static str,
    pub base_class: &'static str,
    pub has_texture_mapping: bool,
    pub methods: &'static [&'static str],
    pub sockets: &'static [SocketDef],
}
impl NodeDef {
    pub fn socket(&self, name: &str) -> Option<&SocketDef> {
        self.sockets.iter().find(|s| s.name == name)
    }
    pub fn has_method(&self, name: &str) -> bool { self.methods.contains(&name) }
}

/// Magenta substituted for missing image data.
pub const IMAGE_MISSING_RGB: Float3 = Float3 { x: 1.0, y: 0.0, z: 1.0 };

/// All statically registered node types, in upstream registration order.
/// Texture-mapping sockets are expanded into each texture node.
pub const NODE_DEFS: &[NodeDef] = &[
    NodeDef { class_name: "ImageTextureNode", type_name: "image_texture", base_class: "ImageSlotTextureNode", has_texture_mapping: true,
        methods: &["ImageTextureNode", "clone", "image_params", "cull_tiles", "attributes", "shader_node_type", "update_images", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "tex_mapping.translation", ui_name: "Translation", direction: Direction::Property, kind: SocketKind::Point, default_expr: "zero_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "tex_mapping.rotation", ui_name: "Rotation", direction: Direction::Property, kind: SocketKind::Vector, default_expr: "zero_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "tex_mapping.scale", ui_name: "Scale", direction: Direction::Property, kind: SocketKind::Vector, default_expr: "one_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "tex_mapping.min", ui_name: "Min", direction: Direction::Property, kind: SocketKind::Vector, default_expr: "make_float3(-FLT_MAX, -FLT_MAX, -FLT_MAX)", link: "", enum_entries: &[] },
        SocketDef { name: "tex_mapping.max", ui_name: "Max", direction: Direction::Property, kind: SocketKind::Vector, default_expr: "make_float3(FLT_MAX, FLT_MAX, FLT_MAX)", link: "", enum_entries: &[] },
        SocketDef { name: "tex_mapping.use_minmax", ui_name: "Use Min Max", direction: Direction::Property, kind: SocketKind::Boolean, default_expr: "false", link: "", enum_entries: &[] },
        SocketDef { name: "tex_mapping.x_mapping", ui_name: "x_mapping", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "TextureMapping::X", link: "", enum_entries: &[EnumEntry { name: "none", symbol: "TextureMapping::NONE", value: 0 }, EnumEntry { name: "x", symbol: "TextureMapping::X", value: 1 }, EnumEntry { name: "y", symbol: "TextureMapping::Y", value: 2 }, EnumEntry { name: "z", symbol: "TextureMapping::Z", value: 3 }] },
        SocketDef { name: "tex_mapping.y_mapping", ui_name: "y_mapping", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "TextureMapping::Y", link: "", enum_entries: &[EnumEntry { name: "none", symbol: "TextureMapping::NONE", value: 0 }, EnumEntry { name: "x", symbol: "TextureMapping::X", value: 1 }, EnumEntry { name: "y", symbol: "TextureMapping::Y", value: 2 }, EnumEntry { name: "z", symbol: "TextureMapping::Z", value: 3 }] },
        SocketDef { name: "tex_mapping.z_mapping", ui_name: "z_mapping", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "TextureMapping::Z", link: "", enum_entries: &[EnumEntry { name: "none", symbol: "TextureMapping::NONE", value: 0 }, EnumEntry { name: "x", symbol: "TextureMapping::X", value: 1 }, EnumEntry { name: "y", symbol: "TextureMapping::Y", value: 2 }, EnumEntry { name: "z", symbol: "TextureMapping::Z", value: 3 }] },
        SocketDef { name: "tex_mapping.type", ui_name: "Type", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "TextureMapping::TEXTURE", link: "", enum_entries: &[EnumEntry { name: "point", symbol: "TextureMapping::POINT", value: 0 }, EnumEntry { name: "texture", symbol: "TextureMapping::TEXTURE", value: 1 }, EnumEntry { name: "vector", symbol: "TextureMapping::VECTOR", value: 2 }, EnumEntry { name: "normal", symbol: "TextureMapping::NORMAL", value: 3 }] },
        SocketDef { name: "tex_mapping.projection", ui_name: "Projection", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "TextureMapping::FLAT", link: "", enum_entries: &[EnumEntry { name: "flat", symbol: "TextureMapping::FLAT", value: 0 }, EnumEntry { name: "cube", symbol: "TextureMapping::CUBE", value: 1 }, EnumEntry { name: "tube", symbol: "TextureMapping::TUBE", value: 2 }, EnumEntry { name: "sphere", symbol: "TextureMapping::SPHERE", value: 3 }] },
        SocketDef { name: "filename", ui_name: "Filename", direction: Direction::Property, kind: SocketKind::String, default_expr: "ustring()", link: "", enum_entries: &[] },
        SocketDef { name: "colorspace", ui_name: "Colorspace", direction: Direction::Property, kind: SocketKind::String, default_expr: "u_colorspace_auto", link: "", enum_entries: &[] },
        SocketDef { name: "alpha_type", ui_name: "Alpha Type", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "IMAGE_ALPHA_AUTO", link: "", enum_entries: &[EnumEntry { name: "auto", symbol: "IMAGE_ALPHA_AUTO", value: 4 }, EnumEntry { name: "unassociated", symbol: "IMAGE_ALPHA_UNASSOCIATED", value: 0 }, EnumEntry { name: "associated", symbol: "IMAGE_ALPHA_ASSOCIATED", value: 1 }, EnumEntry { name: "channel_packed", symbol: "IMAGE_ALPHA_CHANNEL_PACKED", value: 2 }, EnumEntry { name: "ignore", symbol: "IMAGE_ALPHA_IGNORE", value: 3 }] },
        SocketDef { name: "interpolation", ui_name: "Interpolation", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "INTERPOLATION_LINEAR", link: "", enum_entries: &[EnumEntry { name: "closest", symbol: "INTERPOLATION_CLOSEST", value: 1 }, EnumEntry { name: "linear", symbol: "INTERPOLATION_LINEAR", value: 0 }, EnumEntry { name: "cubic", symbol: "INTERPOLATION_CUBIC", value: 2 }, EnumEntry { name: "smart", symbol: "INTERPOLATION_SMART", value: 3 }] },
        SocketDef { name: "extension", ui_name: "Extension", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "EXTENSION_REPEAT", link: "", enum_entries: &[EnumEntry { name: "periodic", symbol: "EXTENSION_REPEAT", value: 0 }, EnumEntry { name: "clamp", symbol: "EXTENSION_EXTEND", value: 1 }, EnumEntry { name: "black", symbol: "EXTENSION_CLIP", value: 2 }, EnumEntry { name: "mirror", symbol: "EXTENSION_MIRROR", value: 3 }] },
        SocketDef { name: "projection", ui_name: "Projection", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "NODE_IMAGE_PROJ_FLAT", link: "", enum_entries: &[EnumEntry { name: "flat", symbol: "NODE_IMAGE_PROJ_FLAT", value: 0 }, EnumEntry { name: "box", symbol: "NODE_IMAGE_PROJ_BOX", value: 1 }, EnumEntry { name: "sphere", symbol: "NODE_IMAGE_PROJ_SPHERE", value: 2 }, EnumEntry { name: "tube", symbol: "NODE_IMAGE_PROJ_TUBE", value: 3 }] },
        SocketDef { name: "projection_blend", ui_name: "Projection Blend", direction: Direction::Property, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "tiles", ui_name: "Tiles", direction: Direction::Property, kind: SocketKind::IntArray, default_expr: "array<int>()", link: "", enum_entries: &[] },
        SocketDef { name: "animated", ui_name: "Animated", direction: Direction::Property, kind: SocketKind::Boolean, default_expr: "false", link: "", enum_entries: &[] },
        SocketDef { name: "vector", ui_name: "Vector", direction: Direction::Input, kind: SocketKind::Point, default_expr: "zero_float3()", link: "SocketType::LINK_TEXTURE_UV", enum_entries: &[] },
        SocketDef { name: "missing", ui_name: "Missing", direction: Direction::Input, kind: SocketKind::Color, default_expr: "IMAGE_MISSING_RGB", link: "", enum_entries: &[] },
        SocketDef { name: "missing_alpha", ui_name: "Missing Alpha", direction: Direction::Input, kind: SocketKind::Float, default_expr: "1.0f", link: "", enum_entries: &[] },
        SocketDef { name: "color", ui_name: "Color", direction: Direction::Output, kind: SocketKind::Color, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "alpha", ui_name: "Alpha", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "EnvironmentTextureNode", type_name: "environment_texture", base_class: "ImageSlotTextureNode", has_texture_mapping: true,
        methods: &["EnvironmentTextureNode", "clone", "image_params", "attributes", "update_images", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "tex_mapping.translation", ui_name: "Translation", direction: Direction::Property, kind: SocketKind::Point, default_expr: "zero_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "tex_mapping.rotation", ui_name: "Rotation", direction: Direction::Property, kind: SocketKind::Vector, default_expr: "zero_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "tex_mapping.scale", ui_name: "Scale", direction: Direction::Property, kind: SocketKind::Vector, default_expr: "one_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "tex_mapping.min", ui_name: "Min", direction: Direction::Property, kind: SocketKind::Vector, default_expr: "make_float3(-FLT_MAX, -FLT_MAX, -FLT_MAX)", link: "", enum_entries: &[] },
        SocketDef { name: "tex_mapping.max", ui_name: "Max", direction: Direction::Property, kind: SocketKind::Vector, default_expr: "make_float3(FLT_MAX, FLT_MAX, FLT_MAX)", link: "", enum_entries: &[] },
        SocketDef { name: "tex_mapping.use_minmax", ui_name: "Use Min Max", direction: Direction::Property, kind: SocketKind::Boolean, default_expr: "false", link: "", enum_entries: &[] },
        SocketDef { name: "tex_mapping.x_mapping", ui_name: "x_mapping", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "TextureMapping::X", link: "", enum_entries: &[EnumEntry { name: "none", symbol: "TextureMapping::NONE", value: 0 }, EnumEntry { name: "x", symbol: "TextureMapping::X", value: 1 }, EnumEntry { name: "y", symbol: "TextureMapping::Y", value: 2 }, EnumEntry { name: "z", symbol: "TextureMapping::Z", value: 3 }] },
        SocketDef { name: "tex_mapping.y_mapping", ui_name: "y_mapping", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "TextureMapping::Y", link: "", enum_entries: &[EnumEntry { name: "none", symbol: "TextureMapping::NONE", value: 0 }, EnumEntry { name: "x", symbol: "TextureMapping::X", value: 1 }, EnumEntry { name: "y", symbol: "TextureMapping::Y", value: 2 }, EnumEntry { name: "z", symbol: "TextureMapping::Z", value: 3 }] },
        SocketDef { name: "tex_mapping.z_mapping", ui_name: "z_mapping", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "TextureMapping::Z", link: "", enum_entries: &[EnumEntry { name: "none", symbol: "TextureMapping::NONE", value: 0 }, EnumEntry { name: "x", symbol: "TextureMapping::X", value: 1 }, EnumEntry { name: "y", symbol: "TextureMapping::Y", value: 2 }, EnumEntry { name: "z", symbol: "TextureMapping::Z", value: 3 }] },
        SocketDef { name: "tex_mapping.type", ui_name: "Type", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "TextureMapping::TEXTURE", link: "", enum_entries: &[EnumEntry { name: "point", symbol: "TextureMapping::POINT", value: 0 }, EnumEntry { name: "texture", symbol: "TextureMapping::TEXTURE", value: 1 }, EnumEntry { name: "vector", symbol: "TextureMapping::VECTOR", value: 2 }, EnumEntry { name: "normal", symbol: "TextureMapping::NORMAL", value: 3 }] },
        SocketDef { name: "tex_mapping.projection", ui_name: "Projection", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "TextureMapping::FLAT", link: "", enum_entries: &[EnumEntry { name: "flat", symbol: "TextureMapping::FLAT", value: 0 }, EnumEntry { name: "cube", symbol: "TextureMapping::CUBE", value: 1 }, EnumEntry { name: "tube", symbol: "TextureMapping::TUBE", value: 2 }, EnumEntry { name: "sphere", symbol: "TextureMapping::SPHERE", value: 3 }] },
        SocketDef { name: "filename", ui_name: "Filename", direction: Direction::Property, kind: SocketKind::String, default_expr: "ustring()", link: "", enum_entries: &[] },
        SocketDef { name: "colorspace", ui_name: "Colorspace", direction: Direction::Property, kind: SocketKind::String, default_expr: "u_colorspace_auto", link: "", enum_entries: &[] },
        SocketDef { name: "alpha_type", ui_name: "Alpha Type", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "IMAGE_ALPHA_AUTO", link: "", enum_entries: &[EnumEntry { name: "auto", symbol: "IMAGE_ALPHA_AUTO", value: 4 }, EnumEntry { name: "unassociated", symbol: "IMAGE_ALPHA_UNASSOCIATED", value: 0 }, EnumEntry { name: "associated", symbol: "IMAGE_ALPHA_ASSOCIATED", value: 1 }, EnumEntry { name: "channel_packed", symbol: "IMAGE_ALPHA_CHANNEL_PACKED", value: 2 }, EnumEntry { name: "ignore", symbol: "IMAGE_ALPHA_IGNORE", value: 3 }] },
        SocketDef { name: "interpolation", ui_name: "Interpolation", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "INTERPOLATION_LINEAR", link: "", enum_entries: &[EnumEntry { name: "closest", symbol: "INTERPOLATION_CLOSEST", value: 1 }, EnumEntry { name: "linear", symbol: "INTERPOLATION_LINEAR", value: 0 }, EnumEntry { name: "cubic", symbol: "INTERPOLATION_CUBIC", value: 2 }, EnumEntry { name: "smart", symbol: "INTERPOLATION_SMART", value: 3 }] },
        SocketDef { name: "projection", ui_name: "Projection", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "NODE_ENVIRONMENT_EQUIRECTANGULAR", link: "", enum_entries: &[EnumEntry { name: "equirectangular", symbol: "NODE_ENVIRONMENT_EQUIRECTANGULAR", value: 0 }, EnumEntry { name: "mirror_ball", symbol: "NODE_ENVIRONMENT_MIRROR_BALL", value: 1 }] },
        SocketDef { name: "animated", ui_name: "Animated", direction: Direction::Property, kind: SocketKind::Boolean, default_expr: "false", link: "", enum_entries: &[] },
        SocketDef { name: "vector", ui_name: "Vector", direction: Direction::Input, kind: SocketKind::Point, default_expr: "zero_float3()", link: "SocketType::LINK_POSITION", enum_entries: &[] },
        SocketDef { name: "missing", ui_name: "Missing", direction: Direction::Input, kind: SocketKind::Color, default_expr: "IMAGE_MISSING_RGB", link: "", enum_entries: &[] },
        SocketDef { name: "missing_alpha", ui_name: "Missing Alpha", direction: Direction::Input, kind: SocketKind::Float, default_expr: "1.0f", link: "", enum_entries: &[] },
        SocketDef { name: "color", ui_name: "Color", direction: Direction::Output, kind: SocketKind::Color, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "alpha", ui_name: "Alpha", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "SkyTextureNode", type_name: "sky_texture", base_class: "TextureNode", has_texture_mapping: true,
        methods: &["get_sun_average_radiance", "SkyTextureNode", "simplify_settings", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "tex_mapping.translation", ui_name: "Translation", direction: Direction::Property, kind: SocketKind::Point, default_expr: "zero_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "tex_mapping.rotation", ui_name: "Rotation", direction: Direction::Property, kind: SocketKind::Vector, default_expr: "zero_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "tex_mapping.scale", ui_name: "Scale", direction: Direction::Property, kind: SocketKind::Vector, default_expr: "one_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "tex_mapping.min", ui_name: "Min", direction: Direction::Property, kind: SocketKind::Vector, default_expr: "make_float3(-FLT_MAX, -FLT_MAX, -FLT_MAX)", link: "", enum_entries: &[] },
        SocketDef { name: "tex_mapping.max", ui_name: "Max", direction: Direction::Property, kind: SocketKind::Vector, default_expr: "make_float3(FLT_MAX, FLT_MAX, FLT_MAX)", link: "", enum_entries: &[] },
        SocketDef { name: "tex_mapping.use_minmax", ui_name: "Use Min Max", direction: Direction::Property, kind: SocketKind::Boolean, default_expr: "false", link: "", enum_entries: &[] },
        SocketDef { name: "tex_mapping.x_mapping", ui_name: "x_mapping", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "TextureMapping::X", link: "", enum_entries: &[EnumEntry { name: "none", symbol: "TextureMapping::NONE", value: 0 }, EnumEntry { name: "x", symbol: "TextureMapping::X", value: 1 }, EnumEntry { name: "y", symbol: "TextureMapping::Y", value: 2 }, EnumEntry { name: "z", symbol: "TextureMapping::Z", value: 3 }] },
        SocketDef { name: "tex_mapping.y_mapping", ui_name: "y_mapping", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "TextureMapping::Y", link: "", enum_entries: &[EnumEntry { name: "none", symbol: "TextureMapping::NONE", value: 0 }, EnumEntry { name: "x", symbol: "TextureMapping::X", value: 1 }, EnumEntry { name: "y", symbol: "TextureMapping::Y", value: 2 }, EnumEntry { name: "z", symbol: "TextureMapping::Z", value: 3 }] },
        SocketDef { name: "tex_mapping.z_mapping", ui_name: "z_mapping", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "TextureMapping::Z", link: "", enum_entries: &[EnumEntry { name: "none", symbol: "TextureMapping::NONE", value: 0 }, EnumEntry { name: "x", symbol: "TextureMapping::X", value: 1 }, EnumEntry { name: "y", symbol: "TextureMapping::Y", value: 2 }, EnumEntry { name: "z", symbol: "TextureMapping::Z", value: 3 }] },
        SocketDef { name: "tex_mapping.type", ui_name: "Type", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "TextureMapping::TEXTURE", link: "", enum_entries: &[EnumEntry { name: "point", symbol: "TextureMapping::POINT", value: 0 }, EnumEntry { name: "texture", symbol: "TextureMapping::TEXTURE", value: 1 }, EnumEntry { name: "vector", symbol: "TextureMapping::VECTOR", value: 2 }, EnumEntry { name: "normal", symbol: "TextureMapping::NORMAL", value: 3 }] },
        SocketDef { name: "tex_mapping.projection", ui_name: "Projection", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "TextureMapping::FLAT", link: "", enum_entries: &[EnumEntry { name: "flat", symbol: "TextureMapping::FLAT", value: 0 }, EnumEntry { name: "cube", symbol: "TextureMapping::CUBE", value: 1 }, EnumEntry { name: "tube", symbol: "TextureMapping::TUBE", value: 2 }, EnumEntry { name: "sphere", symbol: "TextureMapping::SPHERE", value: 3 }] },
        SocketDef { name: "sky_type", ui_name: "Type", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "NODE_SKY_MULTIPLE_SCATTERING", link: "", enum_entries: &[EnumEntry { name: "preetham", symbol: "NODE_SKY_PREETHAM", value: 0 }, EnumEntry { name: "hosek_wilkie", symbol: "NODE_SKY_HOSEK", value: 1 }, EnumEntry { name: "single_scattering", symbol: "NODE_SKY_SINGLE_SCATTERING", value: 2 }, EnumEntry { name: "multiple_scattering", symbol: "NODE_SKY_MULTIPLE_SCATTERING", value: 3 }] },
        SocketDef { name: "sun_disc", ui_name: "Sun Disc", direction: Direction::Property, kind: SocketKind::Boolean, default_expr: "true", link: "", enum_entries: &[] },
        SocketDef { name: "sun_size", ui_name: "Sun Size", direction: Direction::Property, kind: SocketKind::Float, default_expr: "0.009512f", link: "", enum_entries: &[] },
        SocketDef { name: "sun_intensity", ui_name: "Sun Intensity", direction: Direction::Property, kind: SocketKind::Float, default_expr: "1.0f", link: "", enum_entries: &[] },
        SocketDef { name: "sun_elevation", ui_name: "Sun Elevation", direction: Direction::Property, kind: SocketKind::Float, default_expr: "15.0f * M_PI_F / 180.0f", link: "", enum_entries: &[] },
        SocketDef { name: "sun_rotation", ui_name: "Sun Rotation", direction: Direction::Property, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "altitude", ui_name: "Altitude", direction: Direction::Property, kind: SocketKind::Float, default_expr: "100.0f", link: "", enum_entries: &[] },
        SocketDef { name: "air_density", ui_name: "Air", direction: Direction::Property, kind: SocketKind::Float, default_expr: "1.0f", link: "", enum_entries: &[] },
        SocketDef { name: "aerosol_density", ui_name: "Aerosol", direction: Direction::Property, kind: SocketKind::Float, default_expr: "1.0f", link: "", enum_entries: &[] },
        SocketDef { name: "ozone_density", ui_name: "Ozone", direction: Direction::Property, kind: SocketKind::Float, default_expr: "1.0f", link: "", enum_entries: &[] },
        SocketDef { name: "vector", ui_name: "Vector", direction: Direction::Input, kind: SocketKind::Point, default_expr: "zero_float3()", link: "SocketType::LINK_TEXTURE_GENERATED", enum_entries: &[] },
        SocketDef { name: "color", ui_name: "Color", direction: Direction::Output, kind: SocketKind::Color, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "sun_direction", ui_name: "Sun Direction", direction: Direction::Property, kind: SocketKind::Vector, default_expr: "make_float3(0.0f, 0.0f, 1.0f)", link: "", enum_entries: &[] },
        SocketDef { name: "turbidity", ui_name: "Turbidity", direction: Direction::Property, kind: SocketKind::Float, default_expr: "2.2f", link: "", enum_entries: &[] },
        SocketDef { name: "ground_albedo", ui_name: "Ground Albedo", direction: Direction::Property, kind: SocketKind::Float, default_expr: "0.3f", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "GradientTextureNode", type_name: "gradient_texture", base_class: "TextureNode", has_texture_mapping: true,
        methods: &["GradientTextureNode", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "tex_mapping.translation", ui_name: "Translation", direction: Direction::Property, kind: SocketKind::Point, default_expr: "zero_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "tex_mapping.rotation", ui_name: "Rotation", direction: Direction::Property, kind: SocketKind::Vector, default_expr: "zero_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "tex_mapping.scale", ui_name: "Scale", direction: Direction::Property, kind: SocketKind::Vector, default_expr: "one_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "tex_mapping.min", ui_name: "Min", direction: Direction::Property, kind: SocketKind::Vector, default_expr: "make_float3(-FLT_MAX, -FLT_MAX, -FLT_MAX)", link: "", enum_entries: &[] },
        SocketDef { name: "tex_mapping.max", ui_name: "Max", direction: Direction::Property, kind: SocketKind::Vector, default_expr: "make_float3(FLT_MAX, FLT_MAX, FLT_MAX)", link: "", enum_entries: &[] },
        SocketDef { name: "tex_mapping.use_minmax", ui_name: "Use Min Max", direction: Direction::Property, kind: SocketKind::Boolean, default_expr: "false", link: "", enum_entries: &[] },
        SocketDef { name: "tex_mapping.x_mapping", ui_name: "x_mapping", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "TextureMapping::X", link: "", enum_entries: &[EnumEntry { name: "none", symbol: "TextureMapping::NONE", value: 0 }, EnumEntry { name: "x", symbol: "TextureMapping::X", value: 1 }, EnumEntry { name: "y", symbol: "TextureMapping::Y", value: 2 }, EnumEntry { name: "z", symbol: "TextureMapping::Z", value: 3 }] },
        SocketDef { name: "tex_mapping.y_mapping", ui_name: "y_mapping", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "TextureMapping::Y", link: "", enum_entries: &[EnumEntry { name: "none", symbol: "TextureMapping::NONE", value: 0 }, EnumEntry { name: "x", symbol: "TextureMapping::X", value: 1 }, EnumEntry { name: "y", symbol: "TextureMapping::Y", value: 2 }, EnumEntry { name: "z", symbol: "TextureMapping::Z", value: 3 }] },
        SocketDef { name: "tex_mapping.z_mapping", ui_name: "z_mapping", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "TextureMapping::Z", link: "", enum_entries: &[EnumEntry { name: "none", symbol: "TextureMapping::NONE", value: 0 }, EnumEntry { name: "x", symbol: "TextureMapping::X", value: 1 }, EnumEntry { name: "y", symbol: "TextureMapping::Y", value: 2 }, EnumEntry { name: "z", symbol: "TextureMapping::Z", value: 3 }] },
        SocketDef { name: "tex_mapping.type", ui_name: "Type", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "TextureMapping::TEXTURE", link: "", enum_entries: &[EnumEntry { name: "point", symbol: "TextureMapping::POINT", value: 0 }, EnumEntry { name: "texture", symbol: "TextureMapping::TEXTURE", value: 1 }, EnumEntry { name: "vector", symbol: "TextureMapping::VECTOR", value: 2 }, EnumEntry { name: "normal", symbol: "TextureMapping::NORMAL", value: 3 }] },
        SocketDef { name: "tex_mapping.projection", ui_name: "Projection", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "TextureMapping::FLAT", link: "", enum_entries: &[EnumEntry { name: "flat", symbol: "TextureMapping::FLAT", value: 0 }, EnumEntry { name: "cube", symbol: "TextureMapping::CUBE", value: 1 }, EnumEntry { name: "tube", symbol: "TextureMapping::TUBE", value: 2 }, EnumEntry { name: "sphere", symbol: "TextureMapping::SPHERE", value: 3 }] },
        SocketDef { name: "gradient_type", ui_name: "Type", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "NODE_BLEND_LINEAR", link: "", enum_entries: &[EnumEntry { name: "linear", symbol: "NODE_BLEND_LINEAR", value: 0 }, EnumEntry { name: "quadratic", symbol: "NODE_BLEND_QUADRATIC", value: 1 }, EnumEntry { name: "easing", symbol: "NODE_BLEND_EASING", value: 2 }, EnumEntry { name: "diagonal", symbol: "NODE_BLEND_DIAGONAL", value: 3 }, EnumEntry { name: "radial", symbol: "NODE_BLEND_RADIAL", value: 4 }, EnumEntry { name: "quadratic_sphere", symbol: "NODE_BLEND_QUADRATIC_SPHERE", value: 5 }, EnumEntry { name: "spherical", symbol: "NODE_BLEND_SPHERICAL", value: 6 }] },
        SocketDef { name: "vector", ui_name: "Vector", direction: Direction::Input, kind: SocketKind::Point, default_expr: "zero_float3()", link: "SocketType::LINK_TEXTURE_GENERATED", enum_entries: &[] },
        SocketDef { name: "color", ui_name: "Color", direction: Direction::Output, kind: SocketKind::Color, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "fac", ui_name: "Fac", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "NoiseTextureNode", type_name: "noise_texture", base_class: "TextureNode", has_texture_mapping: true,
        methods: &["NoiseTextureNode", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "tex_mapping.translation", ui_name: "Translation", direction: Direction::Property, kind: SocketKind::Point, default_expr: "zero_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "tex_mapping.rotation", ui_name: "Rotation", direction: Direction::Property, kind: SocketKind::Vector, default_expr: "zero_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "tex_mapping.scale", ui_name: "Scale", direction: Direction::Property, kind: SocketKind::Vector, default_expr: "one_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "tex_mapping.min", ui_name: "Min", direction: Direction::Property, kind: SocketKind::Vector, default_expr: "make_float3(-FLT_MAX, -FLT_MAX, -FLT_MAX)", link: "", enum_entries: &[] },
        SocketDef { name: "tex_mapping.max", ui_name: "Max", direction: Direction::Property, kind: SocketKind::Vector, default_expr: "make_float3(FLT_MAX, FLT_MAX, FLT_MAX)", link: "", enum_entries: &[] },
        SocketDef { name: "tex_mapping.use_minmax", ui_name: "Use Min Max", direction: Direction::Property, kind: SocketKind::Boolean, default_expr: "false", link: "", enum_entries: &[] },
        SocketDef { name: "tex_mapping.x_mapping", ui_name: "x_mapping", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "TextureMapping::X", link: "", enum_entries: &[EnumEntry { name: "none", symbol: "TextureMapping::NONE", value: 0 }, EnumEntry { name: "x", symbol: "TextureMapping::X", value: 1 }, EnumEntry { name: "y", symbol: "TextureMapping::Y", value: 2 }, EnumEntry { name: "z", symbol: "TextureMapping::Z", value: 3 }] },
        SocketDef { name: "tex_mapping.y_mapping", ui_name: "y_mapping", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "TextureMapping::Y", link: "", enum_entries: &[EnumEntry { name: "none", symbol: "TextureMapping::NONE", value: 0 }, EnumEntry { name: "x", symbol: "TextureMapping::X", value: 1 }, EnumEntry { name: "y", symbol: "TextureMapping::Y", value: 2 }, EnumEntry { name: "z", symbol: "TextureMapping::Z", value: 3 }] },
        SocketDef { name: "tex_mapping.z_mapping", ui_name: "z_mapping", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "TextureMapping::Z", link: "", enum_entries: &[EnumEntry { name: "none", symbol: "TextureMapping::NONE", value: 0 }, EnumEntry { name: "x", symbol: "TextureMapping::X", value: 1 }, EnumEntry { name: "y", symbol: "TextureMapping::Y", value: 2 }, EnumEntry { name: "z", symbol: "TextureMapping::Z", value: 3 }] },
        SocketDef { name: "tex_mapping.type", ui_name: "Type", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "TextureMapping::TEXTURE", link: "", enum_entries: &[EnumEntry { name: "point", symbol: "TextureMapping::POINT", value: 0 }, EnumEntry { name: "texture", symbol: "TextureMapping::TEXTURE", value: 1 }, EnumEntry { name: "vector", symbol: "TextureMapping::VECTOR", value: 2 }, EnumEntry { name: "normal", symbol: "TextureMapping::NORMAL", value: 3 }] },
        SocketDef { name: "tex_mapping.projection", ui_name: "Projection", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "TextureMapping::FLAT", link: "", enum_entries: &[EnumEntry { name: "flat", symbol: "TextureMapping::FLAT", value: 0 }, EnumEntry { name: "cube", symbol: "TextureMapping::CUBE", value: 1 }, EnumEntry { name: "tube", symbol: "TextureMapping::TUBE", value: 2 }, EnumEntry { name: "sphere", symbol: "TextureMapping::SPHERE", value: 3 }] },
        SocketDef { name: "dimensions", ui_name: "Dimensions", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "3", link: "", enum_entries: &[EnumEntry { name: "1D", symbol: "1", value: 1 }, EnumEntry { name: "2D", symbol: "2", value: 2 }, EnumEntry { name: "3D", symbol: "3", value: 3 }, EnumEntry { name: "4D", symbol: "4", value: 4 }] },
        SocketDef { name: "type", ui_name: "Type", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "NODE_NOISE_FBM", link: "", enum_entries: &[EnumEntry { name: "multifractal", symbol: "NODE_NOISE_MULTIFRACTAL", value: 0 }, EnumEntry { name: "fBM", symbol: "NODE_NOISE_FBM", value: 1 }, EnumEntry { name: "hybrid_multifractal", symbol: "NODE_NOISE_HYBRID_MULTIFRACTAL", value: 2 }, EnumEntry { name: "ridged_multifractal", symbol: "NODE_NOISE_RIDGED_MULTIFRACTAL", value: 3 }, EnumEntry { name: "hetero_terrain", symbol: "NODE_NOISE_HETERO_TERRAIN", value: 4 }] },
        SocketDef { name: "use_normalize", ui_name: "Normalize", direction: Direction::Property, kind: SocketKind::Boolean, default_expr: "true", link: "", enum_entries: &[] },
        SocketDef { name: "vector", ui_name: "Vector", direction: Direction::Input, kind: SocketKind::Point, default_expr: "zero_float3()", link: "SocketType::LINK_TEXTURE_GENERATED", enum_entries: &[] },
        SocketDef { name: "w", ui_name: "W", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "scale", ui_name: "Scale", direction: Direction::Input, kind: SocketKind::Float, default_expr: "1.0f", link: "", enum_entries: &[] },
        SocketDef { name: "detail", ui_name: "Detail", direction: Direction::Input, kind: SocketKind::Float, default_expr: "2.0f", link: "", enum_entries: &[] },
        SocketDef { name: "roughness", ui_name: "Roughness", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.5f", link: "", enum_entries: &[] },
        SocketDef { name: "lacunarity", ui_name: "Lacunarity", direction: Direction::Input, kind: SocketKind::Float, default_expr: "2.0f", link: "", enum_entries: &[] },
        SocketDef { name: "offset", ui_name: "Offset", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "gain", ui_name: "Gain", direction: Direction::Input, kind: SocketKind::Float, default_expr: "1.0f", link: "", enum_entries: &[] },
        SocketDef { name: "distortion", ui_name: "Distortion", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "fac", ui_name: "Fac", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "color", ui_name: "Color", direction: Direction::Output, kind: SocketKind::Color, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "GaborTextureNode", type_name: "gabor_texture", base_class: "TextureNode", has_texture_mapping: true,
        methods: &["GaborTextureNode", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "tex_mapping.translation", ui_name: "Translation", direction: Direction::Property, kind: SocketKind::Point, default_expr: "zero_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "tex_mapping.rotation", ui_name: "Rotation", direction: Direction::Property, kind: SocketKind::Vector, default_expr: "zero_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "tex_mapping.scale", ui_name: "Scale", direction: Direction::Property, kind: SocketKind::Vector, default_expr: "one_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "tex_mapping.min", ui_name: "Min", direction: Direction::Property, kind: SocketKind::Vector, default_expr: "make_float3(-FLT_MAX, -FLT_MAX, -FLT_MAX)", link: "", enum_entries: &[] },
        SocketDef { name: "tex_mapping.max", ui_name: "Max", direction: Direction::Property, kind: SocketKind::Vector, default_expr: "make_float3(FLT_MAX, FLT_MAX, FLT_MAX)", link: "", enum_entries: &[] },
        SocketDef { name: "tex_mapping.use_minmax", ui_name: "Use Min Max", direction: Direction::Property, kind: SocketKind::Boolean, default_expr: "false", link: "", enum_entries: &[] },
        SocketDef { name: "tex_mapping.x_mapping", ui_name: "x_mapping", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "TextureMapping::X", link: "", enum_entries: &[EnumEntry { name: "none", symbol: "TextureMapping::NONE", value: 0 }, EnumEntry { name: "x", symbol: "TextureMapping::X", value: 1 }, EnumEntry { name: "y", symbol: "TextureMapping::Y", value: 2 }, EnumEntry { name: "z", symbol: "TextureMapping::Z", value: 3 }] },
        SocketDef { name: "tex_mapping.y_mapping", ui_name: "y_mapping", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "TextureMapping::Y", link: "", enum_entries: &[EnumEntry { name: "none", symbol: "TextureMapping::NONE", value: 0 }, EnumEntry { name: "x", symbol: "TextureMapping::X", value: 1 }, EnumEntry { name: "y", symbol: "TextureMapping::Y", value: 2 }, EnumEntry { name: "z", symbol: "TextureMapping::Z", value: 3 }] },
        SocketDef { name: "tex_mapping.z_mapping", ui_name: "z_mapping", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "TextureMapping::Z", link: "", enum_entries: &[EnumEntry { name: "none", symbol: "TextureMapping::NONE", value: 0 }, EnumEntry { name: "x", symbol: "TextureMapping::X", value: 1 }, EnumEntry { name: "y", symbol: "TextureMapping::Y", value: 2 }, EnumEntry { name: "z", symbol: "TextureMapping::Z", value: 3 }] },
        SocketDef { name: "tex_mapping.type", ui_name: "Type", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "TextureMapping::TEXTURE", link: "", enum_entries: &[EnumEntry { name: "point", symbol: "TextureMapping::POINT", value: 0 }, EnumEntry { name: "texture", symbol: "TextureMapping::TEXTURE", value: 1 }, EnumEntry { name: "vector", symbol: "TextureMapping::VECTOR", value: 2 }, EnumEntry { name: "normal", symbol: "TextureMapping::NORMAL", value: 3 }] },
        SocketDef { name: "tex_mapping.projection", ui_name: "Projection", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "TextureMapping::FLAT", link: "", enum_entries: &[EnumEntry { name: "flat", symbol: "TextureMapping::FLAT", value: 0 }, EnumEntry { name: "cube", symbol: "TextureMapping::CUBE", value: 1 }, EnumEntry { name: "tube", symbol: "TextureMapping::TUBE", value: 2 }, EnumEntry { name: "sphere", symbol: "TextureMapping::SPHERE", value: 3 }] },
        SocketDef { name: "type", ui_name: "Type", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "NODE_GABOR_TYPE_2D", link: "", enum_entries: &[EnumEntry { name: "2D", symbol: "NODE_GABOR_TYPE_2D", value: 0 }, EnumEntry { name: "3D", symbol: "NODE_GABOR_TYPE_3D", value: 1 }] },
        SocketDef { name: "vector", ui_name: "Vector", direction: Direction::Input, kind: SocketKind::Point, default_expr: "zero_float3()", link: "SocketType::LINK_TEXTURE_GENERATED", enum_entries: &[] },
        SocketDef { name: "scale", ui_name: "Scale", direction: Direction::Input, kind: SocketKind::Float, default_expr: "5.0f", link: "", enum_entries: &[] },
        SocketDef { name: "frequency", ui_name: "Frequency", direction: Direction::Input, kind: SocketKind::Float, default_expr: "2.0f", link: "", enum_entries: &[] },
        SocketDef { name: "anisotropy", ui_name: "Anisotropy", direction: Direction::Input, kind: SocketKind::Float, default_expr: "1.0f", link: "", enum_entries: &[] },
        SocketDef { name: "orientation_2d", ui_name: "Orientation 2D", direction: Direction::Input, kind: SocketKind::Float, default_expr: "M_PI_F / 4.0f", link: "", enum_entries: &[] },
        SocketDef { name: "orientation_3d", ui_name: "Orientation 3D", direction: Direction::Input, kind: SocketKind::Vector, default_expr: "make_float3(M_SQRT2_F, M_SQRT2_F, 0.0f)", link: "", enum_entries: &[] },
        SocketDef { name: "value", ui_name: "Value", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "phase", ui_name: "Phase", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "intensity", ui_name: "Intensity", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "VoronoiTextureNode", type_name: "voronoi_texture", base_class: "TextureNode", has_texture_mapping: true,
        methods: &["VoronoiTextureNode", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "tex_mapping.translation", ui_name: "Translation", direction: Direction::Property, kind: SocketKind::Point, default_expr: "zero_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "tex_mapping.rotation", ui_name: "Rotation", direction: Direction::Property, kind: SocketKind::Vector, default_expr: "zero_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "tex_mapping.scale", ui_name: "Scale", direction: Direction::Property, kind: SocketKind::Vector, default_expr: "one_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "tex_mapping.min", ui_name: "Min", direction: Direction::Property, kind: SocketKind::Vector, default_expr: "make_float3(-FLT_MAX, -FLT_MAX, -FLT_MAX)", link: "", enum_entries: &[] },
        SocketDef { name: "tex_mapping.max", ui_name: "Max", direction: Direction::Property, kind: SocketKind::Vector, default_expr: "make_float3(FLT_MAX, FLT_MAX, FLT_MAX)", link: "", enum_entries: &[] },
        SocketDef { name: "tex_mapping.use_minmax", ui_name: "Use Min Max", direction: Direction::Property, kind: SocketKind::Boolean, default_expr: "false", link: "", enum_entries: &[] },
        SocketDef { name: "tex_mapping.x_mapping", ui_name: "x_mapping", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "TextureMapping::X", link: "", enum_entries: &[EnumEntry { name: "none", symbol: "TextureMapping::NONE", value: 0 }, EnumEntry { name: "x", symbol: "TextureMapping::X", value: 1 }, EnumEntry { name: "y", symbol: "TextureMapping::Y", value: 2 }, EnumEntry { name: "z", symbol: "TextureMapping::Z", value: 3 }] },
        SocketDef { name: "tex_mapping.y_mapping", ui_name: "y_mapping", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "TextureMapping::Y", link: "", enum_entries: &[EnumEntry { name: "none", symbol: "TextureMapping::NONE", value: 0 }, EnumEntry { name: "x", symbol: "TextureMapping::X", value: 1 }, EnumEntry { name: "y", symbol: "TextureMapping::Y", value: 2 }, EnumEntry { name: "z", symbol: "TextureMapping::Z", value: 3 }] },
        SocketDef { name: "tex_mapping.z_mapping", ui_name: "z_mapping", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "TextureMapping::Z", link: "", enum_entries: &[EnumEntry { name: "none", symbol: "TextureMapping::NONE", value: 0 }, EnumEntry { name: "x", symbol: "TextureMapping::X", value: 1 }, EnumEntry { name: "y", symbol: "TextureMapping::Y", value: 2 }, EnumEntry { name: "z", symbol: "TextureMapping::Z", value: 3 }] },
        SocketDef { name: "tex_mapping.type", ui_name: "Type", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "TextureMapping::TEXTURE", link: "", enum_entries: &[EnumEntry { name: "point", symbol: "TextureMapping::POINT", value: 0 }, EnumEntry { name: "texture", symbol: "TextureMapping::TEXTURE", value: 1 }, EnumEntry { name: "vector", symbol: "TextureMapping::VECTOR", value: 2 }, EnumEntry { name: "normal", symbol: "TextureMapping::NORMAL", value: 3 }] },
        SocketDef { name: "tex_mapping.projection", ui_name: "Projection", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "TextureMapping::FLAT", link: "", enum_entries: &[EnumEntry { name: "flat", symbol: "TextureMapping::FLAT", value: 0 }, EnumEntry { name: "cube", symbol: "TextureMapping::CUBE", value: 1 }, EnumEntry { name: "tube", symbol: "TextureMapping::TUBE", value: 2 }, EnumEntry { name: "sphere", symbol: "TextureMapping::SPHERE", value: 3 }] },
        SocketDef { name: "dimensions", ui_name: "Dimensions", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "3", link: "", enum_entries: &[EnumEntry { name: "1D", symbol: "1", value: 1 }, EnumEntry { name: "2D", symbol: "2", value: 2 }, EnumEntry { name: "3D", symbol: "3", value: 3 }, EnumEntry { name: "4D", symbol: "4", value: 4 }] },
        SocketDef { name: "metric", ui_name: "Distance Metric", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "NODE_VORONOI_EUCLIDEAN", link: "", enum_entries: &[EnumEntry { name: "euclidean", symbol: "NODE_VORONOI_EUCLIDEAN", value: 0 }, EnumEntry { name: "manhattan", symbol: "NODE_VORONOI_MANHATTAN", value: 1 }, EnumEntry { name: "chebychev", symbol: "NODE_VORONOI_CHEBYCHEV", value: 2 }, EnumEntry { name: "minkowski", symbol: "NODE_VORONOI_MINKOWSKI", value: 3 }] },
        SocketDef { name: "feature", ui_name: "Feature", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "NODE_VORONOI_F1", link: "", enum_entries: &[EnumEntry { name: "f1", symbol: "NODE_VORONOI_F1", value: 0 }, EnumEntry { name: "f2", symbol: "NODE_VORONOI_F2", value: 1 }, EnumEntry { name: "smooth_f1", symbol: "NODE_VORONOI_SMOOTH_F1", value: 2 }, EnumEntry { name: "distance_to_edge", symbol: "NODE_VORONOI_DISTANCE_TO_EDGE", value: 3 }, EnumEntry { name: "n_sphere_radius", symbol: "NODE_VORONOI_N_SPHERE_RADIUS", value: 4 }] },
        SocketDef { name: "use_normalize", ui_name: "Normalize", direction: Direction::Property, kind: SocketKind::Boolean, default_expr: "false", link: "", enum_entries: &[] },
        SocketDef { name: "vector", ui_name: "Vector", direction: Direction::Input, kind: SocketKind::Point, default_expr: "zero_float3()", link: "SocketType::LINK_TEXTURE_GENERATED", enum_entries: &[] },
        SocketDef { name: "w", ui_name: "W", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "scale", ui_name: "Scale", direction: Direction::Input, kind: SocketKind::Float, default_expr: "5.0f", link: "", enum_entries: &[] },
        SocketDef { name: "detail", ui_name: "Detail", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "roughness", ui_name: "Roughness", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.5f", link: "", enum_entries: &[] },
        SocketDef { name: "lacunarity", ui_name: "Lacunarity", direction: Direction::Input, kind: SocketKind::Float, default_expr: "2.0f", link: "", enum_entries: &[] },
        SocketDef { name: "smoothness", ui_name: "Smoothness", direction: Direction::Input, kind: SocketKind::Float, default_expr: "5.0f", link: "", enum_entries: &[] },
        SocketDef { name: "exponent", ui_name: "Exponent", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.5f", link: "", enum_entries: &[] },
        SocketDef { name: "randomness", ui_name: "Randomness", direction: Direction::Input, kind: SocketKind::Float, default_expr: "1.0f", link: "", enum_entries: &[] },
        SocketDef { name: "distance", ui_name: "Distance", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "color", ui_name: "Color", direction: Direction::Output, kind: SocketKind::Color, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "position", ui_name: "Position", direction: Direction::Output, kind: SocketKind::Point, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "w", ui_name: "W", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "radius", ui_name: "Radius", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "IESLightNode", type_name: "ies_light", base_class: "TextureNode", has_texture_mapping: true,
        methods: &["IESLightNode", "clone", "get_slot", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "tex_mapping.translation", ui_name: "Translation", direction: Direction::Property, kind: SocketKind::Point, default_expr: "zero_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "tex_mapping.rotation", ui_name: "Rotation", direction: Direction::Property, kind: SocketKind::Vector, default_expr: "zero_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "tex_mapping.scale", ui_name: "Scale", direction: Direction::Property, kind: SocketKind::Vector, default_expr: "one_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "tex_mapping.min", ui_name: "Min", direction: Direction::Property, kind: SocketKind::Vector, default_expr: "make_float3(-FLT_MAX, -FLT_MAX, -FLT_MAX)", link: "", enum_entries: &[] },
        SocketDef { name: "tex_mapping.max", ui_name: "Max", direction: Direction::Property, kind: SocketKind::Vector, default_expr: "make_float3(FLT_MAX, FLT_MAX, FLT_MAX)", link: "", enum_entries: &[] },
        SocketDef { name: "tex_mapping.use_minmax", ui_name: "Use Min Max", direction: Direction::Property, kind: SocketKind::Boolean, default_expr: "false", link: "", enum_entries: &[] },
        SocketDef { name: "tex_mapping.x_mapping", ui_name: "x_mapping", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "TextureMapping::X", link: "", enum_entries: &[EnumEntry { name: "none", symbol: "TextureMapping::NONE", value: 0 }, EnumEntry { name: "x", symbol: "TextureMapping::X", value: 1 }, EnumEntry { name: "y", symbol: "TextureMapping::Y", value: 2 }, EnumEntry { name: "z", symbol: "TextureMapping::Z", value: 3 }] },
        SocketDef { name: "tex_mapping.y_mapping", ui_name: "y_mapping", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "TextureMapping::Y", link: "", enum_entries: &[EnumEntry { name: "none", symbol: "TextureMapping::NONE", value: 0 }, EnumEntry { name: "x", symbol: "TextureMapping::X", value: 1 }, EnumEntry { name: "y", symbol: "TextureMapping::Y", value: 2 }, EnumEntry { name: "z", symbol: "TextureMapping::Z", value: 3 }] },
        SocketDef { name: "tex_mapping.z_mapping", ui_name: "z_mapping", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "TextureMapping::Z", link: "", enum_entries: &[EnumEntry { name: "none", symbol: "TextureMapping::NONE", value: 0 }, EnumEntry { name: "x", symbol: "TextureMapping::X", value: 1 }, EnumEntry { name: "y", symbol: "TextureMapping::Y", value: 2 }, EnumEntry { name: "z", symbol: "TextureMapping::Z", value: 3 }] },
        SocketDef { name: "tex_mapping.type", ui_name: "Type", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "TextureMapping::TEXTURE", link: "", enum_entries: &[EnumEntry { name: "point", symbol: "TextureMapping::POINT", value: 0 }, EnumEntry { name: "texture", symbol: "TextureMapping::TEXTURE", value: 1 }, EnumEntry { name: "vector", symbol: "TextureMapping::VECTOR", value: 2 }, EnumEntry { name: "normal", symbol: "TextureMapping::NORMAL", value: 3 }] },
        SocketDef { name: "tex_mapping.projection", ui_name: "Projection", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "TextureMapping::FLAT", link: "", enum_entries: &[EnumEntry { name: "flat", symbol: "TextureMapping::FLAT", value: 0 }, EnumEntry { name: "cube", symbol: "TextureMapping::CUBE", value: 1 }, EnumEntry { name: "tube", symbol: "TextureMapping::TUBE", value: 2 }, EnumEntry { name: "sphere", symbol: "TextureMapping::SPHERE", value: 3 }] },
        SocketDef { name: "ies", ui_name: "IES", direction: Direction::Property, kind: SocketKind::String, default_expr: "ustring()", link: "", enum_entries: &[] },
        SocketDef { name: "filename", ui_name: "File Name", direction: Direction::Property, kind: SocketKind::String, default_expr: "ustring()", link: "", enum_entries: &[] },
        SocketDef { name: "strength", ui_name: "Strength", direction: Direction::Input, kind: SocketKind::Float, default_expr: "1.0f", link: "", enum_entries: &[] },
        SocketDef { name: "vector", ui_name: "Vector", direction: Direction::Input, kind: SocketKind::Point, default_expr: "zero_float3()", link: "SocketType::LINK_TEXTURE_INCOMING", enum_entries: &[] },
        SocketDef { name: "fac", ui_name: "Fac", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "WhiteNoiseTextureNode", type_name: "white_noise_texture", base_class: "ShaderNode", has_texture_mapping: false,
        methods: &["WhiteNoiseTextureNode", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "dimensions", ui_name: "Dimensions", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "3", link: "", enum_entries: &[EnumEntry { name: "1D", symbol: "1", value: 1 }, EnumEntry { name: "2D", symbol: "2", value: 2 }, EnumEntry { name: "3D", symbol: "3", value: 3 }, EnumEntry { name: "4D", symbol: "4", value: 4 }] },
        SocketDef { name: "vector", ui_name: "Vector", direction: Direction::Input, kind: SocketKind::Point, default_expr: "zero_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "w", ui_name: "W", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "value", ui_name: "Value", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "color", ui_name: "Color", direction: Direction::Output, kind: SocketKind::Color, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "WaveTextureNode", type_name: "wave_texture", base_class: "TextureNode", has_texture_mapping: true,
        methods: &["WaveTextureNode", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "tex_mapping.translation", ui_name: "Translation", direction: Direction::Property, kind: SocketKind::Point, default_expr: "zero_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "tex_mapping.rotation", ui_name: "Rotation", direction: Direction::Property, kind: SocketKind::Vector, default_expr: "zero_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "tex_mapping.scale", ui_name: "Scale", direction: Direction::Property, kind: SocketKind::Vector, default_expr: "one_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "tex_mapping.min", ui_name: "Min", direction: Direction::Property, kind: SocketKind::Vector, default_expr: "make_float3(-FLT_MAX, -FLT_MAX, -FLT_MAX)", link: "", enum_entries: &[] },
        SocketDef { name: "tex_mapping.max", ui_name: "Max", direction: Direction::Property, kind: SocketKind::Vector, default_expr: "make_float3(FLT_MAX, FLT_MAX, FLT_MAX)", link: "", enum_entries: &[] },
        SocketDef { name: "tex_mapping.use_minmax", ui_name: "Use Min Max", direction: Direction::Property, kind: SocketKind::Boolean, default_expr: "false", link: "", enum_entries: &[] },
        SocketDef { name: "tex_mapping.x_mapping", ui_name: "x_mapping", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "TextureMapping::X", link: "", enum_entries: &[EnumEntry { name: "none", symbol: "TextureMapping::NONE", value: 0 }, EnumEntry { name: "x", symbol: "TextureMapping::X", value: 1 }, EnumEntry { name: "y", symbol: "TextureMapping::Y", value: 2 }, EnumEntry { name: "z", symbol: "TextureMapping::Z", value: 3 }] },
        SocketDef { name: "tex_mapping.y_mapping", ui_name: "y_mapping", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "TextureMapping::Y", link: "", enum_entries: &[EnumEntry { name: "none", symbol: "TextureMapping::NONE", value: 0 }, EnumEntry { name: "x", symbol: "TextureMapping::X", value: 1 }, EnumEntry { name: "y", symbol: "TextureMapping::Y", value: 2 }, EnumEntry { name: "z", symbol: "TextureMapping::Z", value: 3 }] },
        SocketDef { name: "tex_mapping.z_mapping", ui_name: "z_mapping", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "TextureMapping::Z", link: "", enum_entries: &[EnumEntry { name: "none", symbol: "TextureMapping::NONE", value: 0 }, EnumEntry { name: "x", symbol: "TextureMapping::X", value: 1 }, EnumEntry { name: "y", symbol: "TextureMapping::Y", value: 2 }, EnumEntry { name: "z", symbol: "TextureMapping::Z", value: 3 }] },
        SocketDef { name: "tex_mapping.type", ui_name: "Type", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "TextureMapping::TEXTURE", link: "", enum_entries: &[EnumEntry { name: "point", symbol: "TextureMapping::POINT", value: 0 }, EnumEntry { name: "texture", symbol: "TextureMapping::TEXTURE", value: 1 }, EnumEntry { name: "vector", symbol: "TextureMapping::VECTOR", value: 2 }, EnumEntry { name: "normal", symbol: "TextureMapping::NORMAL", value: 3 }] },
        SocketDef { name: "tex_mapping.projection", ui_name: "Projection", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "TextureMapping::FLAT", link: "", enum_entries: &[EnumEntry { name: "flat", symbol: "TextureMapping::FLAT", value: 0 }, EnumEntry { name: "cube", symbol: "TextureMapping::CUBE", value: 1 }, EnumEntry { name: "tube", symbol: "TextureMapping::TUBE", value: 2 }, EnumEntry { name: "sphere", symbol: "TextureMapping::SPHERE", value: 3 }] },
        SocketDef { name: "wave_type", ui_name: "Type", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "NODE_WAVE_BANDS", link: "", enum_entries: &[EnumEntry { name: "bands", symbol: "NODE_WAVE_BANDS", value: 0 }, EnumEntry { name: "rings", symbol: "NODE_WAVE_RINGS", value: 1 }] },
        SocketDef { name: "bands_direction", ui_name: "Bands Direction", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "NODE_WAVE_BANDS_DIRECTION_X", link: "", enum_entries: &[EnumEntry { name: "x", symbol: "NODE_WAVE_BANDS_DIRECTION_X", value: 0 }, EnumEntry { name: "y", symbol: "NODE_WAVE_BANDS_DIRECTION_Y", value: 1 }, EnumEntry { name: "z", symbol: "NODE_WAVE_BANDS_DIRECTION_Z", value: 2 }, EnumEntry { name: "diagonal", symbol: "NODE_WAVE_BANDS_DIRECTION_DIAGONAL", value: 3 }] },
        SocketDef { name: "rings_direction", ui_name: "Rings Direction", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "NODE_WAVE_BANDS_DIRECTION_X", link: "", enum_entries: &[EnumEntry { name: "x", symbol: "NODE_WAVE_RINGS_DIRECTION_X", value: 0 }, EnumEntry { name: "y", symbol: "NODE_WAVE_RINGS_DIRECTION_Y", value: 1 }, EnumEntry { name: "z", symbol: "NODE_WAVE_RINGS_DIRECTION_Z", value: 2 }, EnumEntry { name: "spherical", symbol: "NODE_WAVE_RINGS_DIRECTION_SPHERICAL", value: 3 }] },
        SocketDef { name: "profile", ui_name: "Profile", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "NODE_WAVE_PROFILE_SIN", link: "", enum_entries: &[EnumEntry { name: "sine", symbol: "NODE_WAVE_PROFILE_SIN", value: 0 }, EnumEntry { name: "saw", symbol: "NODE_WAVE_PROFILE_SAW", value: 1 }, EnumEntry { name: "tri", symbol: "NODE_WAVE_PROFILE_TRI", value: 2 }] },
        SocketDef { name: "vector", ui_name: "Vector", direction: Direction::Input, kind: SocketKind::Point, default_expr: "zero_float3()", link: "SocketType::LINK_TEXTURE_GENERATED", enum_entries: &[] },
        SocketDef { name: "scale", ui_name: "Scale", direction: Direction::Input, kind: SocketKind::Float, default_expr: "1.0f", link: "", enum_entries: &[] },
        SocketDef { name: "distortion", ui_name: "Distortion", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "detail", ui_name: "Detail", direction: Direction::Input, kind: SocketKind::Float, default_expr: "2.0f", link: "", enum_entries: &[] },
        SocketDef { name: "detail_scale", ui_name: "Detail Scale", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "detail_roughness", ui_name: "Detail Roughness", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.5f", link: "", enum_entries: &[] },
        SocketDef { name: "phase", ui_name: "Phase Offset", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "color", ui_name: "Color", direction: Direction::Output, kind: SocketKind::Color, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "fac", ui_name: "Fac", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "MagicTextureNode", type_name: "magic_texture", base_class: "TextureNode", has_texture_mapping: true,
        methods: &["MagicTextureNode", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "tex_mapping.translation", ui_name: "Translation", direction: Direction::Property, kind: SocketKind::Point, default_expr: "zero_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "tex_mapping.rotation", ui_name: "Rotation", direction: Direction::Property, kind: SocketKind::Vector, default_expr: "zero_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "tex_mapping.scale", ui_name: "Scale", direction: Direction::Property, kind: SocketKind::Vector, default_expr: "one_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "tex_mapping.min", ui_name: "Min", direction: Direction::Property, kind: SocketKind::Vector, default_expr: "make_float3(-FLT_MAX, -FLT_MAX, -FLT_MAX)", link: "", enum_entries: &[] },
        SocketDef { name: "tex_mapping.max", ui_name: "Max", direction: Direction::Property, kind: SocketKind::Vector, default_expr: "make_float3(FLT_MAX, FLT_MAX, FLT_MAX)", link: "", enum_entries: &[] },
        SocketDef { name: "tex_mapping.use_minmax", ui_name: "Use Min Max", direction: Direction::Property, kind: SocketKind::Boolean, default_expr: "false", link: "", enum_entries: &[] },
        SocketDef { name: "tex_mapping.x_mapping", ui_name: "x_mapping", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "TextureMapping::X", link: "", enum_entries: &[EnumEntry { name: "none", symbol: "TextureMapping::NONE", value: 0 }, EnumEntry { name: "x", symbol: "TextureMapping::X", value: 1 }, EnumEntry { name: "y", symbol: "TextureMapping::Y", value: 2 }, EnumEntry { name: "z", symbol: "TextureMapping::Z", value: 3 }] },
        SocketDef { name: "tex_mapping.y_mapping", ui_name: "y_mapping", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "TextureMapping::Y", link: "", enum_entries: &[EnumEntry { name: "none", symbol: "TextureMapping::NONE", value: 0 }, EnumEntry { name: "x", symbol: "TextureMapping::X", value: 1 }, EnumEntry { name: "y", symbol: "TextureMapping::Y", value: 2 }, EnumEntry { name: "z", symbol: "TextureMapping::Z", value: 3 }] },
        SocketDef { name: "tex_mapping.z_mapping", ui_name: "z_mapping", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "TextureMapping::Z", link: "", enum_entries: &[EnumEntry { name: "none", symbol: "TextureMapping::NONE", value: 0 }, EnumEntry { name: "x", symbol: "TextureMapping::X", value: 1 }, EnumEntry { name: "y", symbol: "TextureMapping::Y", value: 2 }, EnumEntry { name: "z", symbol: "TextureMapping::Z", value: 3 }] },
        SocketDef { name: "tex_mapping.type", ui_name: "Type", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "TextureMapping::TEXTURE", link: "", enum_entries: &[EnumEntry { name: "point", symbol: "TextureMapping::POINT", value: 0 }, EnumEntry { name: "texture", symbol: "TextureMapping::TEXTURE", value: 1 }, EnumEntry { name: "vector", symbol: "TextureMapping::VECTOR", value: 2 }, EnumEntry { name: "normal", symbol: "TextureMapping::NORMAL", value: 3 }] },
        SocketDef { name: "tex_mapping.projection", ui_name: "Projection", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "TextureMapping::FLAT", link: "", enum_entries: &[EnumEntry { name: "flat", symbol: "TextureMapping::FLAT", value: 0 }, EnumEntry { name: "cube", symbol: "TextureMapping::CUBE", value: 1 }, EnumEntry { name: "tube", symbol: "TextureMapping::TUBE", value: 2 }, EnumEntry { name: "sphere", symbol: "TextureMapping::SPHERE", value: 3 }] },
        SocketDef { name: "depth", ui_name: "Depth", direction: Direction::Property, kind: SocketKind::Int, default_expr: "2", link: "", enum_entries: &[] },
        SocketDef { name: "vector", ui_name: "Vector", direction: Direction::Input, kind: SocketKind::Point, default_expr: "zero_float3()", link: "SocketType::LINK_TEXTURE_GENERATED", enum_entries: &[] },
        SocketDef { name: "scale", ui_name: "Scale", direction: Direction::Input, kind: SocketKind::Float, default_expr: "5.0f", link: "", enum_entries: &[] },
        SocketDef { name: "distortion", ui_name: "Distortion", direction: Direction::Input, kind: SocketKind::Float, default_expr: "1.0f", link: "", enum_entries: &[] },
        SocketDef { name: "color", ui_name: "Color", direction: Direction::Output, kind: SocketKind::Color, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "fac", ui_name: "Fac", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "CheckerTextureNode", type_name: "checker_texture", base_class: "TextureNode", has_texture_mapping: true,
        methods: &["CheckerTextureNode", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "tex_mapping.translation", ui_name: "Translation", direction: Direction::Property, kind: SocketKind::Point, default_expr: "zero_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "tex_mapping.rotation", ui_name: "Rotation", direction: Direction::Property, kind: SocketKind::Vector, default_expr: "zero_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "tex_mapping.scale", ui_name: "Scale", direction: Direction::Property, kind: SocketKind::Vector, default_expr: "one_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "tex_mapping.min", ui_name: "Min", direction: Direction::Property, kind: SocketKind::Vector, default_expr: "make_float3(-FLT_MAX, -FLT_MAX, -FLT_MAX)", link: "", enum_entries: &[] },
        SocketDef { name: "tex_mapping.max", ui_name: "Max", direction: Direction::Property, kind: SocketKind::Vector, default_expr: "make_float3(FLT_MAX, FLT_MAX, FLT_MAX)", link: "", enum_entries: &[] },
        SocketDef { name: "tex_mapping.use_minmax", ui_name: "Use Min Max", direction: Direction::Property, kind: SocketKind::Boolean, default_expr: "false", link: "", enum_entries: &[] },
        SocketDef { name: "tex_mapping.x_mapping", ui_name: "x_mapping", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "TextureMapping::X", link: "", enum_entries: &[EnumEntry { name: "none", symbol: "TextureMapping::NONE", value: 0 }, EnumEntry { name: "x", symbol: "TextureMapping::X", value: 1 }, EnumEntry { name: "y", symbol: "TextureMapping::Y", value: 2 }, EnumEntry { name: "z", symbol: "TextureMapping::Z", value: 3 }] },
        SocketDef { name: "tex_mapping.y_mapping", ui_name: "y_mapping", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "TextureMapping::Y", link: "", enum_entries: &[EnumEntry { name: "none", symbol: "TextureMapping::NONE", value: 0 }, EnumEntry { name: "x", symbol: "TextureMapping::X", value: 1 }, EnumEntry { name: "y", symbol: "TextureMapping::Y", value: 2 }, EnumEntry { name: "z", symbol: "TextureMapping::Z", value: 3 }] },
        SocketDef { name: "tex_mapping.z_mapping", ui_name: "z_mapping", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "TextureMapping::Z", link: "", enum_entries: &[EnumEntry { name: "none", symbol: "TextureMapping::NONE", value: 0 }, EnumEntry { name: "x", symbol: "TextureMapping::X", value: 1 }, EnumEntry { name: "y", symbol: "TextureMapping::Y", value: 2 }, EnumEntry { name: "z", symbol: "TextureMapping::Z", value: 3 }] },
        SocketDef { name: "tex_mapping.type", ui_name: "Type", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "TextureMapping::TEXTURE", link: "", enum_entries: &[EnumEntry { name: "point", symbol: "TextureMapping::POINT", value: 0 }, EnumEntry { name: "texture", symbol: "TextureMapping::TEXTURE", value: 1 }, EnumEntry { name: "vector", symbol: "TextureMapping::VECTOR", value: 2 }, EnumEntry { name: "normal", symbol: "TextureMapping::NORMAL", value: 3 }] },
        SocketDef { name: "tex_mapping.projection", ui_name: "Projection", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "TextureMapping::FLAT", link: "", enum_entries: &[EnumEntry { name: "flat", symbol: "TextureMapping::FLAT", value: 0 }, EnumEntry { name: "cube", symbol: "TextureMapping::CUBE", value: 1 }, EnumEntry { name: "tube", symbol: "TextureMapping::TUBE", value: 2 }, EnumEntry { name: "sphere", symbol: "TextureMapping::SPHERE", value: 3 }] },
        SocketDef { name: "vector", ui_name: "Vector", direction: Direction::Input, kind: SocketKind::Point, default_expr: "zero_float3()", link: "SocketType::LINK_TEXTURE_GENERATED", enum_entries: &[] },
        SocketDef { name: "color1", ui_name: "Color1", direction: Direction::Input, kind: SocketKind::Color, default_expr: "zero_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "color2", ui_name: "Color2", direction: Direction::Input, kind: SocketKind::Color, default_expr: "zero_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "scale", ui_name: "Scale", direction: Direction::Input, kind: SocketKind::Float, default_expr: "1.0f", link: "", enum_entries: &[] },
        SocketDef { name: "color", ui_name: "Color", direction: Direction::Output, kind: SocketKind::Color, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "fac", ui_name: "Fac", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "BrickTextureNode", type_name: "brick_texture", base_class: "TextureNode", has_texture_mapping: true,
        methods: &["BrickTextureNode", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "tex_mapping.translation", ui_name: "Translation", direction: Direction::Property, kind: SocketKind::Point, default_expr: "zero_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "tex_mapping.rotation", ui_name: "Rotation", direction: Direction::Property, kind: SocketKind::Vector, default_expr: "zero_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "tex_mapping.scale", ui_name: "Scale", direction: Direction::Property, kind: SocketKind::Vector, default_expr: "one_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "tex_mapping.min", ui_name: "Min", direction: Direction::Property, kind: SocketKind::Vector, default_expr: "make_float3(-FLT_MAX, -FLT_MAX, -FLT_MAX)", link: "", enum_entries: &[] },
        SocketDef { name: "tex_mapping.max", ui_name: "Max", direction: Direction::Property, kind: SocketKind::Vector, default_expr: "make_float3(FLT_MAX, FLT_MAX, FLT_MAX)", link: "", enum_entries: &[] },
        SocketDef { name: "tex_mapping.use_minmax", ui_name: "Use Min Max", direction: Direction::Property, kind: SocketKind::Boolean, default_expr: "false", link: "", enum_entries: &[] },
        SocketDef { name: "tex_mapping.x_mapping", ui_name: "x_mapping", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "TextureMapping::X", link: "", enum_entries: &[EnumEntry { name: "none", symbol: "TextureMapping::NONE", value: 0 }, EnumEntry { name: "x", symbol: "TextureMapping::X", value: 1 }, EnumEntry { name: "y", symbol: "TextureMapping::Y", value: 2 }, EnumEntry { name: "z", symbol: "TextureMapping::Z", value: 3 }] },
        SocketDef { name: "tex_mapping.y_mapping", ui_name: "y_mapping", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "TextureMapping::Y", link: "", enum_entries: &[EnumEntry { name: "none", symbol: "TextureMapping::NONE", value: 0 }, EnumEntry { name: "x", symbol: "TextureMapping::X", value: 1 }, EnumEntry { name: "y", symbol: "TextureMapping::Y", value: 2 }, EnumEntry { name: "z", symbol: "TextureMapping::Z", value: 3 }] },
        SocketDef { name: "tex_mapping.z_mapping", ui_name: "z_mapping", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "TextureMapping::Z", link: "", enum_entries: &[EnumEntry { name: "none", symbol: "TextureMapping::NONE", value: 0 }, EnumEntry { name: "x", symbol: "TextureMapping::X", value: 1 }, EnumEntry { name: "y", symbol: "TextureMapping::Y", value: 2 }, EnumEntry { name: "z", symbol: "TextureMapping::Z", value: 3 }] },
        SocketDef { name: "tex_mapping.type", ui_name: "Type", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "TextureMapping::TEXTURE", link: "", enum_entries: &[EnumEntry { name: "point", symbol: "TextureMapping::POINT", value: 0 }, EnumEntry { name: "texture", symbol: "TextureMapping::TEXTURE", value: 1 }, EnumEntry { name: "vector", symbol: "TextureMapping::VECTOR", value: 2 }, EnumEntry { name: "normal", symbol: "TextureMapping::NORMAL", value: 3 }] },
        SocketDef { name: "tex_mapping.projection", ui_name: "Projection", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "TextureMapping::FLAT", link: "", enum_entries: &[EnumEntry { name: "flat", symbol: "TextureMapping::FLAT", value: 0 }, EnumEntry { name: "cube", symbol: "TextureMapping::CUBE", value: 1 }, EnumEntry { name: "tube", symbol: "TextureMapping::TUBE", value: 2 }, EnumEntry { name: "sphere", symbol: "TextureMapping::SPHERE", value: 3 }] },
        SocketDef { name: "offset", ui_name: "Offset", direction: Direction::Property, kind: SocketKind::Float, default_expr: "0.5f", link: "", enum_entries: &[] },
        SocketDef { name: "offset_frequency", ui_name: "Offset Frequency", direction: Direction::Property, kind: SocketKind::Int, default_expr: "2", link: "", enum_entries: &[] },
        SocketDef { name: "squash", ui_name: "Squash", direction: Direction::Property, kind: SocketKind::Float, default_expr: "1.0f", link: "", enum_entries: &[] },
        SocketDef { name: "squash_frequency", ui_name: "Squash Frequency", direction: Direction::Property, kind: SocketKind::Int, default_expr: "2", link: "", enum_entries: &[] },
        SocketDef { name: "vector", ui_name: "Vector", direction: Direction::Input, kind: SocketKind::Point, default_expr: "zero_float3()", link: "SocketType::LINK_TEXTURE_GENERATED", enum_entries: &[] },
        SocketDef { name: "color1", ui_name: "Color1", direction: Direction::Input, kind: SocketKind::Color, default_expr: "zero_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "color2", ui_name: "Color2", direction: Direction::Input, kind: SocketKind::Color, default_expr: "zero_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "mortar", ui_name: "Mortar", direction: Direction::Input, kind: SocketKind::Color, default_expr: "zero_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "scale", ui_name: "Scale", direction: Direction::Input, kind: SocketKind::Float, default_expr: "5.0f", link: "", enum_entries: &[] },
        SocketDef { name: "mortar_size", ui_name: "Mortar Size", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.02f", link: "", enum_entries: &[] },
        SocketDef { name: "mortar_smooth", ui_name: "Mortar Smooth", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "bias", ui_name: "Bias", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "brick_width", ui_name: "Brick Width", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.5f", link: "", enum_entries: &[] },
        SocketDef { name: "row_height", ui_name: "Row Height", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.25f", link: "", enum_entries: &[] },
        SocketDef { name: "color", ui_name: "Color", direction: Direction::Output, kind: SocketKind::Color, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "fac", ui_name: "Fac", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "NormalNode", type_name: "normal", base_class: "ShaderNode", has_texture_mapping: false,
        methods: &["NormalNode", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "direction", ui_name: "direction", direction: Direction::Property, kind: SocketKind::Vector, default_expr: "zero_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "normal", ui_name: "Normal", direction: Direction::Input, kind: SocketKind::Normal, default_expr: "zero_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "normal", ui_name: "Normal", direction: Direction::Output, kind: SocketKind::Normal, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "dot", ui_name: "Dot", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "MappingNode", type_name: "mapping", base_class: "ShaderNode", has_texture_mapping: false,
        methods: &["MappingNode", "constant_fold", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "mapping_type", ui_name: "Type", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "NODE_MAPPING_TYPE_POINT", link: "", enum_entries: &[EnumEntry { name: "point", symbol: "NODE_MAPPING_TYPE_POINT", value: 0 }, EnumEntry { name: "texture", symbol: "NODE_MAPPING_TYPE_TEXTURE", value: 1 }, EnumEntry { name: "vector", symbol: "NODE_MAPPING_TYPE_VECTOR", value: 2 }, EnumEntry { name: "normal", symbol: "NODE_MAPPING_TYPE_NORMAL", value: 3 }] },
        SocketDef { name: "vector", ui_name: "Vector", direction: Direction::Input, kind: SocketKind::Point, default_expr: "zero_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "location", ui_name: "Location", direction: Direction::Input, kind: SocketKind::Point, default_expr: "zero_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "rotation", ui_name: "Rotation", direction: Direction::Input, kind: SocketKind::Point, default_expr: "zero_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "scale", ui_name: "Scale", direction: Direction::Input, kind: SocketKind::Point, default_expr: "one_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "vector", ui_name: "Vector", direction: Direction::Output, kind: SocketKind::Point, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "RGBToBWNode", type_name: "rgb_to_bw", base_class: "ShaderNode", has_texture_mapping: false,
        methods: &["RGBToBWNode", "constant_fold", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "color", ui_name: "Color", direction: Direction::Input, kind: SocketKind::Color, default_expr: "zero_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "val", ui_name: "Val", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "MetallicBsdfNode", type_name: "metallic_bsdf", base_class: "BsdfNode", has_texture_mapping: false,
        methods: &["MetallicBsdfNode", "is_isotropic", "attributes", "simplify_settings", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "color", ui_name: "Base Color", direction: Direction::Input, kind: SocketKind::Color, default_expr: "make_float3(0.617f, 0.577f, 0.540f)", link: "", enum_entries: &[] },
        SocketDef { name: "normal", ui_name: "Normal", direction: Direction::Input, kind: SocketKind::Normal, default_expr: "zero_float3()", link: "SocketType::LINK_NORMAL", enum_entries: &[] },
        SocketDef { name: "surface_mix_weight", ui_name: "SurfaceMixWeight", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "SocketType::SVM_INTERNAL", enum_entries: &[] },
        SocketDef { name: "distribution", ui_name: "Distribution", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "CLOSURE_BSDF_MICROFACET_MULTI_GGX_ID", link: "", enum_entries: &[EnumEntry { name: "beckmann", symbol: "CLOSURE_BSDF_MICROFACET_BECKMANN_ID", value: 13 }, EnumEntry { name: "single_ggx", symbol: "CLOSURE_BSDF_MICROFACET_GGX_ID", value: 12 }, EnumEntry { name: "ggx", symbol: "CLOSURE_BSDF_MICROFACET_MULTI_GGX_ID", value: 14 }] },
        SocketDef { name: "fresnel_type", ui_name: "fresnel_type", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "CLOSURE_BSDF_F82_CONDUCTOR", link: "", enum_entries: &[EnumEntry { name: "f82", symbol: "CLOSURE_BSDF_F82_CONDUCTOR", value: 11 }, EnumEntry { name: "physical_conductor", symbol: "CLOSURE_BSDF_PHYSICAL_CONDUCTOR", value: 10 }] },
        SocketDef { name: "edge_tint", ui_name: "Edge Tint", direction: Direction::Input, kind: SocketKind::Color, default_expr: "make_float3(0.695f, 0.726f, 0.770f)", link: "", enum_entries: &[] },
        SocketDef { name: "ior", ui_name: "IOR", direction: Direction::Input, kind: SocketKind::Vector, default_expr: "make_float3(2.757f, 2.513f, 2.231f)", link: "", enum_entries: &[] },
        SocketDef { name: "k", ui_name: "Extinction", direction: Direction::Input, kind: SocketKind::Vector, default_expr: "make_float3(3.867f, 3.404f, 3.009f)", link: "", enum_entries: &[] },
        SocketDef { name: "tangent", ui_name: "Tangent", direction: Direction::Input, kind: SocketKind::Vector, default_expr: "zero_float3()", link: "SocketType::LINK_TANGENT", enum_entries: &[] },
        SocketDef { name: "roughness", ui_name: "Roughness", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.5f", link: "", enum_entries: &[] },
        SocketDef { name: "anisotropy", ui_name: "Anisotropy", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "rotation", ui_name: "Rotation", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "thin_film_thickness", ui_name: "Thin Film Thickness", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "thin_film_ior", ui_name: "Thin Film IOR", direction: Direction::Input, kind: SocketKind::Float, default_expr: "1.33f", link: "", enum_entries: &[] },
        SocketDef { name: "BSDF", ui_name: "BSDF", direction: Direction::Output, kind: SocketKind::Closure, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "GlossyBsdfNode", type_name: "glossy_bsdf", base_class: "BsdfNode", has_texture_mapping: false,
        methods: &["GlossyBsdfNode", "is_isotropic", "attributes", "simplify_settings", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "color", ui_name: "Color", direction: Direction::Input, kind: SocketKind::Color, default_expr: "make_float3(0.8f, 0.8f, 0.8f)", link: "", enum_entries: &[] },
        SocketDef { name: "normal", ui_name: "Normal", direction: Direction::Input, kind: SocketKind::Normal, default_expr: "zero_float3()", link: "SocketType::LINK_NORMAL", enum_entries: &[] },
        SocketDef { name: "surface_mix_weight", ui_name: "SurfaceMixWeight", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "SocketType::SVM_INTERNAL", enum_entries: &[] },
        SocketDef { name: "distribution", ui_name: "Distribution", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "CLOSURE_BSDF_MICROFACET_GGX_ID", link: "", enum_entries: &[EnumEntry { name: "beckmann", symbol: "CLOSURE_BSDF_MICROFACET_BECKMANN_ID", value: 13 }, EnumEntry { name: "single_ggx", symbol: "CLOSURE_BSDF_MICROFACET_GGX_ID", value: 12 }, EnumEntry { name: "ashikhmin_shirley", symbol: "CLOSURE_BSDF_ASHIKHMIN_SHIRLEY_ID", value: 15 }, EnumEntry { name: "ggx", symbol: "CLOSURE_BSDF_MICROFACET_MULTI_GGX_ID", value: 14 }] },
        SocketDef { name: "tangent", ui_name: "Tangent", direction: Direction::Input, kind: SocketKind::Vector, default_expr: "zero_float3()", link: "SocketType::LINK_TANGENT", enum_entries: &[] },
        SocketDef { name: "roughness", ui_name: "Roughness", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.5f", link: "", enum_entries: &[] },
        SocketDef { name: "anisotropy", ui_name: "Anisotropy", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "rotation", ui_name: "Rotation", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "BSDF", ui_name: "BSDF", direction: Direction::Output, kind: SocketKind::Closure, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "GlassBsdfNode", type_name: "glass_bsdf", base_class: "BsdfNode", has_texture_mapping: false,
        methods: &["GlassBsdfNode", "is_isotropic", "attributes", "simplify_settings", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "color", ui_name: "Color", direction: Direction::Input, kind: SocketKind::Color, default_expr: "make_float3(0.8f, 0.8f, 0.8f)", link: "", enum_entries: &[] },
        SocketDef { name: "normal", ui_name: "Normal", direction: Direction::Input, kind: SocketKind::Normal, default_expr: "zero_float3()", link: "SocketType::LINK_NORMAL", enum_entries: &[] },
        SocketDef { name: "surface_mix_weight", ui_name: "SurfaceMixWeight", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "SocketType::SVM_INTERNAL", enum_entries: &[] },
        SocketDef { name: "distribution", ui_name: "Distribution", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "CLOSURE_BSDF_MICROFACET_GGX_GLASS_ID", link: "", enum_entries: &[EnumEntry { name: "beckmann", symbol: "CLOSURE_BSDF_MICROFACET_BECKMANN_GLASS_ID", value: 24 }, EnumEntry { name: "single_ggx", symbol: "CLOSURE_BSDF_MICROFACET_GGX_GLASS_ID", value: 25 }, EnumEntry { name: "ggx", symbol: "CLOSURE_BSDF_MICROFACET_MULTI_GGX_GLASS_ID", value: 26 }] },
        SocketDef { name: "tangent", ui_name: "Tangent", direction: Direction::Input, kind: SocketKind::Vector, default_expr: "zero_float3()", link: "SocketType::LINK_TANGENT", enum_entries: &[] },
        SocketDef { name: "roughness", ui_name: "Roughness", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "anisotropy", ui_name: "Anisotropy", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "rotation", ui_name: "Rotation", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "IOR", ui_name: "IOR", direction: Direction::Input, kind: SocketKind::Float, default_expr: "1.5f", link: "", enum_entries: &[] },
        SocketDef { name: "thin_film_thickness", ui_name: "Thin Film Thickness", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "thin_film_ior", ui_name: "Thin Film IOR", direction: Direction::Input, kind: SocketKind::Float, default_expr: "1.33f", link: "", enum_entries: &[] },
        SocketDef { name: "BSDF", ui_name: "BSDF", direction: Direction::Output, kind: SocketKind::Closure, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "RefractionBsdfNode", type_name: "refraction_bsdf", base_class: "BsdfNode", has_texture_mapping: false,
        methods: &["RefractionBsdfNode", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "color", ui_name: "Color", direction: Direction::Input, kind: SocketKind::Color, default_expr: "make_float3(0.8f, 0.8f, 0.8f)", link: "", enum_entries: &[] },
        SocketDef { name: "normal", ui_name: "Normal", direction: Direction::Input, kind: SocketKind::Normal, default_expr: "zero_float3()", link: "SocketType::LINK_NORMAL", enum_entries: &[] },
        SocketDef { name: "surface_mix_weight", ui_name: "SurfaceMixWeight", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "SocketType::SVM_INTERNAL", enum_entries: &[] },
        SocketDef { name: "distribution", ui_name: "Distribution", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "CLOSURE_BSDF_MICROFACET_GGX_REFRACTION_ID", link: "", enum_entries: &[EnumEntry { name: "beckmann", symbol: "CLOSURE_BSDF_MICROFACET_BECKMANN_REFRACTION_ID", value: 20 }, EnumEntry { name: "single_ggx", symbol: "CLOSURE_BSDF_MICROFACET_GGX_REFRACTION_ID", value: 21 }] },
        SocketDef { name: "roughness", ui_name: "Roughness", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "IOR", ui_name: "IOR", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.3f", link: "", enum_entries: &[] },
        SocketDef { name: "BSDF", ui_name: "BSDF", direction: Direction::Output, kind: SocketKind::Closure, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "ToonBsdfNode", type_name: "toon_bsdf", base_class: "BsdfNode", has_texture_mapping: false,
        methods: &["ToonBsdfNode", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "color", ui_name: "Color", direction: Direction::Input, kind: SocketKind::Color, default_expr: "make_float3(0.8f, 0.8f, 0.8f)", link: "", enum_entries: &[] },
        SocketDef { name: "normal", ui_name: "Normal", direction: Direction::Input, kind: SocketKind::Normal, default_expr: "zero_float3()", link: "SocketType::LINK_NORMAL", enum_entries: &[] },
        SocketDef { name: "surface_mix_weight", ui_name: "SurfaceMixWeight", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "SocketType::SVM_INTERNAL", enum_entries: &[] },
        SocketDef { name: "component", ui_name: "Component", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "CLOSURE_BSDF_DIFFUSE_TOON_ID", link: "", enum_entries: &[EnumEntry { name: "diffuse", symbol: "CLOSURE_BSDF_DIFFUSE_TOON_ID", value: 8 }, EnumEntry { name: "glossy", symbol: "CLOSURE_BSDF_GLOSSY_TOON_ID", value: 18 }] },
        SocketDef { name: "size", ui_name: "Size", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.5f", link: "", enum_entries: &[] },
        SocketDef { name: "smooth", ui_name: "Smooth", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "BSDF", ui_name: "BSDF", direction: Direction::Output, kind: SocketKind::Closure, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "SheenBsdfNode", type_name: "sheen_bsdf", base_class: "BsdfNode", has_texture_mapping: false,
        methods: &["SheenBsdfNode", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "color", ui_name: "Color", direction: Direction::Input, kind: SocketKind::Color, default_expr: "make_float3(0.8f, 0.8f, 0.8f)", link: "", enum_entries: &[] },
        SocketDef { name: "normal", ui_name: "Normal", direction: Direction::Input, kind: SocketKind::Normal, default_expr: "zero_float3()", link: "SocketType::LINK_NORMAL", enum_entries: &[] },
        SocketDef { name: "surface_mix_weight", ui_name: "SurfaceMixWeight", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "SocketType::SVM_INTERNAL", enum_entries: &[] },
        SocketDef { name: "roughness", ui_name: "Roughness", direction: Direction::Input, kind: SocketKind::Float, default_expr: "1.0f", link: "", enum_entries: &[] },
        SocketDef { name: "distribution", ui_name: "Distribution", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "CLOSURE_BSDF_SHEEN_ID", link: "", enum_entries: &[EnumEntry { name: "ashikhmin", symbol: "CLOSURE_BSDF_ASHIKHMIN_VELVET_ID", value: 16 }, EnumEntry { name: "microfiber", symbol: "CLOSURE_BSDF_SHEEN_ID", value: 7 }] },
        SocketDef { name: "BSDF", ui_name: "BSDF", direction: Direction::Output, kind: SocketKind::Closure, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "DiffuseBsdfNode", type_name: "diffuse_bsdf", base_class: "BsdfNode", has_texture_mapping: false,
        methods: &["DiffuseBsdfNode", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "color", ui_name: "Color", direction: Direction::Input, kind: SocketKind::Color, default_expr: "make_float3(0.8f, 0.8f, 0.8f)", link: "", enum_entries: &[] },
        SocketDef { name: "normal", ui_name: "Normal", direction: Direction::Input, kind: SocketKind::Normal, default_expr: "zero_float3()", link: "SocketType::LINK_NORMAL", enum_entries: &[] },
        SocketDef { name: "surface_mix_weight", ui_name: "SurfaceMixWeight", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "SocketType::SVM_INTERNAL", enum_entries: &[] },
        SocketDef { name: "roughness", ui_name: "Roughness", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "BSDF", ui_name: "BSDF", direction: Direction::Output, kind: SocketKind::Closure, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "OpenPBRBsdfNode", type_name: "open_pbr_bsdf", base_class: "BsdfBaseNode", has_texture_mapping: false,
        methods: &["OpenPBRBsdfNode", "attributes", "compile_svm", "compile_osl", "has_surface_transparent", "is_thin_wall", "has_surface_emission", "subsurface_has_positive_weight", "has_surface_bssrdf", "has_implicit_volume", "has_dispersion", "has_bump", "has_bssrdf_bump", "is_possibly_nonzero", "simplify_settings", "expand"],
        sockets: &[
        SocketDef { name: "base_weight", ui_name: "Base Weight", direction: Direction::Input, kind: SocketKind::Float, default_expr: "1.0f", link: "", enum_entries: &[] },
        SocketDef { name: "base_color", ui_name: "Base Color", direction: Direction::Input, kind: SocketKind::Color, default_expr: "make_float3(0.8f)", link: "", enum_entries: &[] },
        SocketDef { name: "base_metalness", ui_name: "Base Metalness", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "base_diffuse_roughness", ui_name: "Base Diffuse Roughness", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "specular_weight", ui_name: "Specular Weight", direction: Direction::Input, kind: SocketKind::Float, default_expr: "1.0f", link: "", enum_entries: &[] },
        SocketDef { name: "specular_color", ui_name: "Specular Color", direction: Direction::Input, kind: SocketKind::Color, default_expr: "one_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "specular_roughness", ui_name: "Specular Roughness", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.3f", link: "", enum_entries: &[] },
        SocketDef { name: "specular_roughness_anisotropy", ui_name: "Specular Roughness Anisotropy", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "specular_ior", ui_name: "Specular IOR", direction: Direction::Input, kind: SocketKind::Float, default_expr: "1.5f", link: "", enum_entries: &[] },
        SocketDef { name: "transmission_weight", ui_name: "Transmission Weight", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "transmission_color", ui_name: "Transmission Color", direction: Direction::Input, kind: SocketKind::Color, default_expr: "one_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "transmission_depth", ui_name: "Transmission Depth", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "transmission_scatter", ui_name: "Transmission Scatter", direction: Direction::Input, kind: SocketKind::Color, default_expr: "zero_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "transmission_scatter_anisotropy", ui_name: "Transmission Scatter Anisotropy", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "transmission_dispersion_scale", ui_name: "Transmission Dispersion Scale", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "transmission_dispersion_abbe_number", ui_name: "Transmission Dispersion Abbe Number", direction: Direction::Input, kind: SocketKind::Float, default_expr: "20.0f", link: "", enum_entries: &[] },
        SocketDef { name: "subsurface_weight", ui_name: "Subsurface Weight", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "subsurface_color", ui_name: "Subsurface Color", direction: Direction::Input, kind: SocketKind::Color, default_expr: "make_float3(0.8f)", link: "", enum_entries: &[] },
        SocketDef { name: "subsurface_radius", ui_name: "Subsurface Radius", direction: Direction::Input, kind: SocketKind::Float, default_expr: "1.0f", link: "", enum_entries: &[] },
        SocketDef { name: "subsurface_radius_scale", ui_name: "Subsurface Radius Scale", direction: Direction::Input, kind: SocketKind::Color, default_expr: "make_float3(1.0f, 0.5f, 0.25f)", link: "", enum_entries: &[] },
        SocketDef { name: "subsurface_scatter_anisotropy", ui_name: "Subsurface Scatter Anisotropy", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "coat_weight", ui_name: "Coat Weight", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "coat_color", ui_name: "Coat Color", direction: Direction::Input, kind: SocketKind::Color, default_expr: "one_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "coat_roughness", ui_name: "Coat Roughness", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "coat_roughness_anisotropy", ui_name: "Coat Roughness Anisotropy", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "coat_ior", ui_name: "Coat IOR", direction: Direction::Input, kind: SocketKind::Float, default_expr: "1.6f", link: "", enum_entries: &[] },
        SocketDef { name: "coat_darkening", ui_name: "Coat Darkening", direction: Direction::Input, kind: SocketKind::Float, default_expr: "1.0f", link: "", enum_entries: &[] },
        SocketDef { name: "fuzz_weight", ui_name: "Fuzz Weight", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "fuzz_color", ui_name: "Fuzz Color", direction: Direction::Input, kind: SocketKind::Color, default_expr: "one_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "fuzz_roughness", ui_name: "Fuzz Roughness", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.5f", link: "", enum_entries: &[] },
        SocketDef { name: "emission_luminance", ui_name: "Emission Luminance", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "emission_color", ui_name: "Emission Color", direction: Direction::Input, kind: SocketKind::Color, default_expr: "one_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "thin_film_weight", ui_name: "Thin Film Weight", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "thin_film_thickness", ui_name: "Thin Film Thickness", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.5f", link: "", enum_entries: &[] },
        SocketDef { name: "thin_film_ior", ui_name: "Thin Film IOR", direction: Direction::Input, kind: SocketKind::Float, default_expr: "1.4f", link: "", enum_entries: &[] },
        SocketDef { name: "geometry_opacity", ui_name: "Geometry Opacity", direction: Direction::Input, kind: SocketKind::Float, default_expr: "1.0f", link: "", enum_entries: &[] },
        SocketDef { name: "geometry_thin_walled", ui_name: "Geometry Thin Walled", direction: Direction::Input, kind: SocketKind::Int, default_expr: "false", link: "", enum_entries: &[] },
        SocketDef { name: "geometry_normal", ui_name: "Geometry Normal", direction: Direction::Input, kind: SocketKind::Normal, default_expr: "zero_float3()", link: "SocketType::LINK_NORMAL", enum_entries: &[] },
        SocketDef { name: "geometry_tangent", ui_name: "Geometry Tangent", direction: Direction::Input, kind: SocketKind::Normal, default_expr: "zero_float3()", link: "SocketType::LINK_TANGENT", enum_entries: &[] },
        SocketDef { name: "geometry_coat_normal", ui_name: "Geometry Coat Normal", direction: Direction::Input, kind: SocketKind::Normal, default_expr: "zero_float3()", link: "SocketType::LINK_NORMAL", enum_entries: &[] },
        SocketDef { name: "geometry_coat_tangent", ui_name: "Geometry Coat Tangent", direction: Direction::Input, kind: SocketKind::Normal, default_expr: "zero_float3()", link: "SocketType::LINK_TANGENT", enum_entries: &[] },
        SocketDef { name: "surface_mix_weight", ui_name: "SurfaceMixWeight", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "SocketType::SVM_INTERNAL", enum_entries: &[] },
        SocketDef { name: "BSDF", ui_name: "BSDF", direction: Direction::Output, kind: SocketKind::Closure, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "PrincipledBsdfNode", type_name: "principled_bsdf", base_class: "BsdfBaseNode", has_texture_mapping: false,
        methods: &["PrincipledBsdfNode", "simplify_settings", "has_surface_transparent", "is_thin_wall", "has_surface_emission", "subsurface_has_positive_weight", "has_surface_bssrdf", "has_dispersion", "has_nonzero_weight", "attributes", "compile_svm", "compile_osl", "has_bssrdf_bump"],
        sockets: &[
        SocketDef { name: "distribution", ui_name: "Distribution", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "CLOSURE_BSDF_MICROFACET_MULTI_GGX_GLASS_ID", link: "", enum_entries: &[EnumEntry { name: "single_ggx", symbol: "CLOSURE_BSDF_MICROFACET_GGX_GLASS_ID", value: 25 }, EnumEntry { name: "ggx", symbol: "CLOSURE_BSDF_MICROFACET_MULTI_GGX_GLASS_ID", value: 26 }] },
        SocketDef { name: "subsurface_method", ui_name: "Subsurface Method", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "CLOSURE_BSSRDF_RANDOM_WALK_ID", link: "", enum_entries: &[EnumEntry { name: "burley", symbol: "CLOSURE_BSSRDF_BURLEY_ID", value: 31 }, EnumEntry { name: "random_walk", symbol: "CLOSURE_BSSRDF_RANDOM_WALK_ID", value: 32 }, EnumEntry { name: "random_walk_skin", symbol: "CLOSURE_BSSRDF_RANDOM_WALK_SKIN_ID", value: 34 }, EnumEntry { name: "random_walk_legacy", symbol: "CLOSURE_BSSRDF_RANDOM_WALK_LEGACY_ID", value: 33 }] },
        SocketDef { name: "base_color", ui_name: "Base Color", direction: Direction::Input, kind: SocketKind::Color, default_expr: "make_float3(0.8f, 0.8f, 0.8f)", link: "", enum_entries: &[] },
        SocketDef { name: "metallic", ui_name: "Metallic", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "roughness", ui_name: "Roughness", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.5f", link: "", enum_entries: &[] },
        SocketDef { name: "ior", ui_name: "IOR", direction: Direction::Input, kind: SocketKind::Float, default_expr: "1.5f", link: "", enum_entries: &[] },
        SocketDef { name: "alpha", ui_name: "Alpha", direction: Direction::Input, kind: SocketKind::Float, default_expr: "1.0f", link: "", enum_entries: &[] },
        SocketDef { name: "thin_wall", ui_name: "Thin Wall", direction: Direction::Input, kind: SocketKind::Int, default_expr: "int(false)", link: "", enum_entries: &[] },
        SocketDef { name: "normal", ui_name: "Normal", direction: Direction::Input, kind: SocketKind::Normal, default_expr: "zero_float3()", link: "SocketType::LINK_NORMAL", enum_entries: &[] },
        SocketDef { name: "diffuse_roughness", ui_name: "Diffuse Roughness", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "subsurface_weight", ui_name: "Subsurface Weight", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "subsurface_scale", ui_name: "Subsurface Scale", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.005f", link: "", enum_entries: &[] },
        SocketDef { name: "subsurface_radius", ui_name: "Subsurface Radius", direction: Direction::Input, kind: SocketKind::Vector, default_expr: "make_float3(1.0f, 0.2f, 0.1f)", link: "", enum_entries: &[] },
        SocketDef { name: "subsurface_ior", ui_name: "Subsurface IOR", direction: Direction::Input, kind: SocketKind::Float, default_expr: "1.4f", link: "", enum_entries: &[] },
        SocketDef { name: "subsurface_anisotropy", ui_name: "Subsurface Anisotropy", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "specular_ior_level", ui_name: "Specular IOR Level", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.5f", link: "", enum_entries: &[] },
        SocketDef { name: "specular_tint", ui_name: "Specular Tint", direction: Direction::Input, kind: SocketKind::Color, default_expr: "one_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "anisotropic", ui_name: "Anisotropic", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "anisotropic_rotation", ui_name: "Anisotropic Rotation", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "tangent", ui_name: "Tangent", direction: Direction::Input, kind: SocketKind::Normal, default_expr: "zero_float3()", link: "SocketType::LINK_TANGENT", enum_entries: &[] },
        SocketDef { name: "transmission_weight", ui_name: "Transmission Weight", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "transmission_dispersion_scale", ui_name: "Transmission Dispersion Scale", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "transmission_dispersion_abbe_number", ui_name: "Transmission Dispersion Abbe Number", direction: Direction::Input, kind: SocketKind::Float, default_expr: "20.0f", link: "", enum_entries: &[] },
        SocketDef { name: "sheen_weight", ui_name: "Sheen Weight", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "sheen_roughness", ui_name: "Sheen Roughness", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.5f", link: "", enum_entries: &[] },
        SocketDef { name: "sheen_tint", ui_name: "Sheen Tint", direction: Direction::Input, kind: SocketKind::Color, default_expr: "one_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "coat_weight", ui_name: "Coat Weight", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "coat_roughness", ui_name: "Coat Roughness", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.03f", link: "", enum_entries: &[] },
        SocketDef { name: "coat_ior", ui_name: "Coat IOR", direction: Direction::Input, kind: SocketKind::Float, default_expr: "1.5f", link: "", enum_entries: &[] },
        SocketDef { name: "coat_tint", ui_name: "Coat Tint", direction: Direction::Input, kind: SocketKind::Color, default_expr: "one_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "coat_normal", ui_name: "Coat Normal", direction: Direction::Input, kind: SocketKind::Normal, default_expr: "zero_float3()", link: "SocketType::LINK_NORMAL", enum_entries: &[] },
        SocketDef { name: "emission_color", ui_name: "Emission Color", direction: Direction::Input, kind: SocketKind::Color, default_expr: "one_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "emission_strength", ui_name: "Emission Strength", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "thin_film_thickness", ui_name: "Thin Film Thickness", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "thin_film_ior", ui_name: "Thin Film IOR", direction: Direction::Input, kind: SocketKind::Float, default_expr: "1.33f", link: "", enum_entries: &[] },
        SocketDef { name: "surface_mix_weight", ui_name: "SurfaceMixWeight", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "SocketType::SVM_INTERNAL", enum_entries: &[] },
        SocketDef { name: "BSDF", ui_name: "BSDF", direction: Direction::Output, kind: SocketKind::Closure, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "TranslucentBsdfNode", type_name: "translucent_bsdf", base_class: "BsdfNode", has_texture_mapping: false,
        methods: &["TranslucentBsdfNode", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "color", ui_name: "Color", direction: Direction::Input, kind: SocketKind::Color, default_expr: "make_float3(0.8f, 0.8f, 0.8f)", link: "", enum_entries: &[] },
        SocketDef { name: "normal", ui_name: "Normal", direction: Direction::Input, kind: SocketKind::Normal, default_expr: "zero_float3()", link: "SocketType::LINK_NORMAL", enum_entries: &[] },
        SocketDef { name: "surface_mix_weight", ui_name: "SurfaceMixWeight", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "SocketType::SVM_INTERNAL", enum_entries: &[] },
        SocketDef { name: "BSDF", ui_name: "BSDF", direction: Direction::Output, kind: SocketKind::Closure, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "TransparentBsdfNode", type_name: "transparent_bsdf", base_class: "BsdfNode", has_texture_mapping: false,
        methods: &["TransparentBsdfNode", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "color", ui_name: "Color", direction: Direction::Input, kind: SocketKind::Color, default_expr: "one_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "surface_mix_weight", ui_name: "SurfaceMixWeight", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "SocketType::SVM_INTERNAL", enum_entries: &[] },
        SocketDef { name: "BSDF", ui_name: "BSDF", direction: Direction::Output, kind: SocketKind::Closure, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "RayPortalBsdfNode", type_name: "ray_portal_bsdf", base_class: "BsdfNode", has_texture_mapping: false,
        methods: &["RayPortalBsdfNode", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "color", ui_name: "Color", direction: Direction::Input, kind: SocketKind::Color, default_expr: "one_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "surface_mix_weight", ui_name: "SurfaceMixWeight", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "SocketType::SVM_INTERNAL", enum_entries: &[] },
        SocketDef { name: "position", ui_name: "Position", direction: Direction::Input, kind: SocketKind::Vector, default_expr: "zero_float3()", link: "SocketType::LINK_POSITION", enum_entries: &[] },
        SocketDef { name: "direction", ui_name: "Direction", direction: Direction::Input, kind: SocketKind::Vector, default_expr: "zero_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "BSDF", ui_name: "BSDF", direction: Direction::Output, kind: SocketKind::Closure, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "SubsurfaceScatteringNode", type_name: "subsurface_scattering", base_class: "BsdfNode", has_texture_mapping: false,
        methods: &["SubsurfaceScatteringNode", "compile_svm", "compile_osl", "has_bssrdf_bump"],
        sockets: &[
        SocketDef { name: "color", ui_name: "Color", direction: Direction::Input, kind: SocketKind::Color, default_expr: "make_float3(0.8f, 0.8f, 0.8f)", link: "", enum_entries: &[] },
        SocketDef { name: "normal", ui_name: "Normal", direction: Direction::Input, kind: SocketKind::Normal, default_expr: "zero_float3()", link: "SocketType::LINK_NORMAL", enum_entries: &[] },
        SocketDef { name: "surface_mix_weight", ui_name: "SurfaceMixWeight", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "SocketType::SVM_INTERNAL", enum_entries: &[] },
        SocketDef { name: "method", ui_name: "Method", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "CLOSURE_BSSRDF_RANDOM_WALK_ID", link: "", enum_entries: &[EnumEntry { name: "burley", symbol: "CLOSURE_BSSRDF_BURLEY_ID", value: 31 }, EnumEntry { name: "random_walk", symbol: "CLOSURE_BSSRDF_RANDOM_WALK_ID", value: 32 }, EnumEntry { name: "random_walk_skin", symbol: "CLOSURE_BSSRDF_RANDOM_WALK_SKIN_ID", value: 34 }, EnumEntry { name: "random_walk_legacy", symbol: "CLOSURE_BSSRDF_RANDOM_WALK_LEGACY_ID", value: 33 }] },
        SocketDef { name: "scale", ui_name: "Scale", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.005f", link: "", enum_entries: &[] },
        SocketDef { name: "radius", ui_name: "Radius", direction: Direction::Input, kind: SocketKind::Vector, default_expr: "make_float3(1.0f, 0.2f, 0.1f)", link: "", enum_entries: &[] },
        SocketDef { name: "subsurface_ior", ui_name: "IOR", direction: Direction::Input, kind: SocketKind::Float, default_expr: "1.4f", link: "", enum_entries: &[] },
        SocketDef { name: "subsurface_roughness", ui_name: "Roughness", direction: Direction::Input, kind: SocketKind::Float, default_expr: "1.0f", link: "", enum_entries: &[] },
        SocketDef { name: "subsurface_anisotropy", ui_name: "Anisotropy", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "BSSRDF", ui_name: "BSSRDF", direction: Direction::Output, kind: SocketKind::Closure, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "EmissionNode", type_name: "emission", base_class: "ShaderNode", has_texture_mapping: false,
        methods: &["EmissionNode", "compile_svm", "compile_osl", "constant_fold"],
        sockets: &[
        SocketDef { name: "color", ui_name: "Color", direction: Direction::Input, kind: SocketKind::Color, default_expr: "make_float3(0.8f, 0.8f, 0.8f)", link: "", enum_entries: &[] },
        SocketDef { name: "strength", ui_name: "Strength", direction: Direction::Input, kind: SocketKind::Float, default_expr: "10.0f", link: "", enum_entries: &[] },
        SocketDef { name: "surface_mix_weight", ui_name: "SurfaceMixWeight", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "SocketType::SVM_INTERNAL", enum_entries: &[] },
        SocketDef { name: "volume_mix_weight", ui_name: "VolumeMixWeight", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "SocketType::SVM_INTERNAL", enum_entries: &[] },
        SocketDef { name: "emission", ui_name: "Emission", direction: Direction::Output, kind: SocketKind::Closure, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "BackgroundNode", type_name: "background_shader", base_class: "ShaderNode", has_texture_mapping: false,
        methods: &["BackgroundNode", "compile_svm", "compile_osl", "constant_fold"],
        sockets: &[
        SocketDef { name: "color", ui_name: "Color", direction: Direction::Input, kind: SocketKind::Color, default_expr: "make_float3(0.8f, 0.8f, 0.8f)", link: "", enum_entries: &[] },
        SocketDef { name: "strength", ui_name: "Strength", direction: Direction::Input, kind: SocketKind::Float, default_expr: "1.0f", link: "", enum_entries: &[] },
        SocketDef { name: "surface_mix_weight", ui_name: "SurfaceMixWeight", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "SocketType::SVM_INTERNAL", enum_entries: &[] },
        SocketDef { name: "background", ui_name: "Background", direction: Direction::Output, kind: SocketKind::Closure, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "HoldoutNode", type_name: "holdout", base_class: "ShaderNode", has_texture_mapping: false,
        methods: &["HoldoutNode", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "surface_mix_weight", ui_name: "SurfaceMixWeight", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "SocketType::SVM_INTERNAL", enum_entries: &[] },
        SocketDef { name: "volume_mix_weight", ui_name: "VolumeMixWeight", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "SocketType::SVM_INTERNAL", enum_entries: &[] },
        SocketDef { name: "holdout", ui_name: "Holdout", direction: Direction::Output, kind: SocketKind::Closure, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "AmbientOcclusionNode", type_name: "ambient_occlusion", base_class: "ShaderNode", has_texture_mapping: false,
        methods: &["AmbientOcclusionNode", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "samples", ui_name: "Samples", direction: Direction::Property, kind: SocketKind::Int, default_expr: "16", link: "", enum_entries: &[] },
        SocketDef { name: "color", ui_name: "Color", direction: Direction::Input, kind: SocketKind::Color, default_expr: "one_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "distance", ui_name: "Distance", direction: Direction::Input, kind: SocketKind::Float, default_expr: "1.0f", link: "", enum_entries: &[] },
        SocketDef { name: "normal", ui_name: "Normal", direction: Direction::Input, kind: SocketKind::Normal, default_expr: "zero_float3()", link: "SocketType::LINK_NORMAL", enum_entries: &[] },
        SocketDef { name: "inside", ui_name: "Inside", direction: Direction::Property, kind: SocketKind::Boolean, default_expr: "false", link: "", enum_entries: &[] },
        SocketDef { name: "only_local", ui_name: "Only Local", direction: Direction::Property, kind: SocketKind::Boolean, default_expr: "false", link: "", enum_entries: &[] },
        SocketDef { name: "color", ui_name: "Color", direction: Direction::Output, kind: SocketKind::Color, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "ao", ui_name: "AO", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "AbsorptionVolumeNode", type_name: "absorption_volume", base_class: "VolumeNode", has_texture_mapping: false,
        methods: &["AbsorptionVolumeNode", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "color", ui_name: "Color", direction: Direction::Input, kind: SocketKind::Color, default_expr: "make_float3(0.8f, 0.8f, 0.8f)", link: "", enum_entries: &[] },
        SocketDef { name: "density", ui_name: "Density", direction: Direction::Input, kind: SocketKind::Float, default_expr: "1.0f", link: "", enum_entries: &[] },
        SocketDef { name: "volume_mix_weight", ui_name: "VolumeMixWeight", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "SocketType::SVM_INTERNAL", enum_entries: &[] },
        SocketDef { name: "volume", ui_name: "Volume", direction: Direction::Output, kind: SocketKind::Closure, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "ScatterVolumeNode", type_name: "scatter_volume", base_class: "VolumeNode", has_texture_mapping: false,
        methods: &["ScatterVolumeNode", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "color", ui_name: "Color", direction: Direction::Input, kind: SocketKind::Color, default_expr: "make_float3(0.8f, 0.8f, 0.8f)", link: "", enum_entries: &[] },
        SocketDef { name: "density", ui_name: "Density", direction: Direction::Input, kind: SocketKind::Float, default_expr: "1.0f", link: "", enum_entries: &[] },
        SocketDef { name: "anisotropy", ui_name: "Anisotropy", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "IOR", ui_name: "IOR", direction: Direction::Input, kind: SocketKind::Float, default_expr: "1.33f", link: "", enum_entries: &[] },
        SocketDef { name: "backscatter", ui_name: "Backscatter", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.1f", link: "", enum_entries: &[] },
        SocketDef { name: "alpha", ui_name: "Alpha", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.5f", link: "", enum_entries: &[] },
        SocketDef { name: "diameter", ui_name: "Diameter", direction: Direction::Input, kind: SocketKind::Float, default_expr: "20.0f", link: "", enum_entries: &[] },
        SocketDef { name: "phase", ui_name: "Phase", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "CLOSURE_VOLUME_HENYEY_GREENSTEIN_ID", link: "", enum_entries: &[EnumEntry { name: "Henyey-Greenstein", symbol: "CLOSURE_VOLUME_HENYEY_GREENSTEIN_ID", value: 38 }, EnumEntry { name: "Fournier-Forand", symbol: "CLOSURE_VOLUME_FOURNIER_FORAND_ID", value: 40 }, EnumEntry { name: "Draine", symbol: "CLOSURE_VOLUME_DRAINE_ID", value: 42 }, EnumEntry { name: "Rayleigh", symbol: "CLOSURE_VOLUME_RAYLEIGH_ID", value: 41 }, EnumEntry { name: "Mie", symbol: "CLOSURE_VOLUME_MIE_ID", value: 39 }] },
        SocketDef { name: "volume_mix_weight", ui_name: "VolumeMixWeight", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "SocketType::SVM_INTERNAL", enum_entries: &[] },
        SocketDef { name: "volume", ui_name: "Volume", direction: Direction::Output, kind: SocketKind::Closure, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "VolumeCoefficientsNode", type_name: "volume_coefficients", base_class: "ScatterVolumeNode", has_texture_mapping: false,
        methods: &["VolumeCoefficientsNode", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "scatter_coeffs", ui_name: "Scatter Coefficients", direction: Direction::Input, kind: SocketKind::Vector, default_expr: "make_float3(1.0f, 1.0f, 1.0f)", link: "", enum_entries: &[] },
        SocketDef { name: "absorption_coeffs", ui_name: "Absorption Coefficients", direction: Direction::Input, kind: SocketKind::Vector, default_expr: "make_float3(1.0f, 1.0f, 1.0f)", link: "", enum_entries: &[] },
        SocketDef { name: "anisotropy", ui_name: "Anisotropy", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "IOR", ui_name: "IOR", direction: Direction::Input, kind: SocketKind::Float, default_expr: "1.33f", link: "", enum_entries: &[] },
        SocketDef { name: "backscatter", ui_name: "Backscatter", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.1f", link: "", enum_entries: &[] },
        SocketDef { name: "alpha", ui_name: "Alpha", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.5f", link: "", enum_entries: &[] },
        SocketDef { name: "diameter", ui_name: "Diameter", direction: Direction::Input, kind: SocketKind::Float, default_expr: "20.0f", link: "", enum_entries: &[] },
        SocketDef { name: "emission_coeffs", ui_name: "Emission Coefficients", direction: Direction::Input, kind: SocketKind::Vector, default_expr: "make_float3(0.0f, 0.0f, 0.0f)", link: "", enum_entries: &[] },
        SocketDef { name: "phase", ui_name: "Phase", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "CLOSURE_VOLUME_HENYEY_GREENSTEIN_ID", link: "", enum_entries: &[EnumEntry { name: "Henyey-Greenstein", symbol: "CLOSURE_VOLUME_HENYEY_GREENSTEIN_ID", value: 38 }, EnumEntry { name: "Fournier-Forand", symbol: "CLOSURE_VOLUME_FOURNIER_FORAND_ID", value: 40 }, EnumEntry { name: "Draine", symbol: "CLOSURE_VOLUME_DRAINE_ID", value: 42 }, EnumEntry { name: "Rayleigh", symbol: "CLOSURE_VOLUME_RAYLEIGH_ID", value: 41 }, EnumEntry { name: "Mie", symbol: "CLOSURE_VOLUME_MIE_ID", value: 39 }] },
        SocketDef { name: "volume_mix_weight", ui_name: "VolumeMixWeight", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "SocketType::SVM_INTERNAL", enum_entries: &[] },
        SocketDef { name: "volume", ui_name: "Volume", direction: Direction::Output, kind: SocketKind::Closure, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "PrincipledVolumeNode", type_name: "principled_volume", base_class: "VolumeNode", has_texture_mapping: false,
        methods: &["PrincipledVolumeNode", "attributes", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "density_attribute", ui_name: "Density Attribute", direction: Direction::Input, kind: SocketKind::String, default_expr: "ustring()", link: "", enum_entries: &[] },
        SocketDef { name: "color_attribute", ui_name: "Color Attribute", direction: Direction::Input, kind: SocketKind::String, default_expr: "ustring()", link: "", enum_entries: &[] },
        SocketDef { name: "temperature_attribute", ui_name: "Temperature Attribute", direction: Direction::Input, kind: SocketKind::String, default_expr: "ustring()", link: "", enum_entries: &[] },
        SocketDef { name: "color", ui_name: "Color", direction: Direction::Input, kind: SocketKind::Color, default_expr: "make_float3(0.5f, 0.5f, 0.5f)", link: "", enum_entries: &[] },
        SocketDef { name: "density", ui_name: "Density", direction: Direction::Input, kind: SocketKind::Float, default_expr: "1.0f", link: "", enum_entries: &[] },
        SocketDef { name: "anisotropy", ui_name: "Anisotropy", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "absorption_color", ui_name: "Absorption Color", direction: Direction::Input, kind: SocketKind::Color, default_expr: "zero_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "emission_strength", ui_name: "Emission Strength", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "emission_color", ui_name: "Emission Color", direction: Direction::Input, kind: SocketKind::Color, default_expr: "one_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "blackbody_intensity", ui_name: "Blackbody Intensity", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "blackbody_tint", ui_name: "Blackbody Tint", direction: Direction::Input, kind: SocketKind::Color, default_expr: "one_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "temperature", ui_name: "Temperature", direction: Direction::Input, kind: SocketKind::Float, default_expr: "1000.0f", link: "", enum_entries: &[] },
        SocketDef { name: "volume_mix_weight", ui_name: "VolumeMixWeight", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "SocketType::SVM_INTERNAL", enum_entries: &[] },
        SocketDef { name: "volume", ui_name: "Volume", direction: Direction::Output, kind: SocketKind::Closure, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "PrincipledHairBsdfNode", type_name: "principled_hair_bsdf", base_class: "BsdfBaseNode", has_texture_mapping: false,
        methods: &["PrincipledHairBsdfNode", "has_surface_transparent", "attributes", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "model", ui_name: "Model", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "NODE_PRINCIPLED_HAIR_HUANG", link: "", enum_entries: &[EnumEntry { name: "Chiang", symbol: "NODE_PRINCIPLED_HAIR_CHIANG", value: 0 }, EnumEntry { name: "Huang", symbol: "NODE_PRINCIPLED_HAIR_HUANG", value: 1 }] },
        SocketDef { name: "parametrization", ui_name: "Parametrization", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "NODE_PRINCIPLED_HAIR_REFLECTANCE", link: "", enum_entries: &[EnumEntry { name: "Direct coloring", symbol: "NODE_PRINCIPLED_HAIR_REFLECTANCE", value: 0 }, EnumEntry { name: "Melanin concentration", symbol: "NODE_PRINCIPLED_HAIR_PIGMENT_CONCENTRATION", value: 1 }, EnumEntry { name: "Absorption coefficient", symbol: "NODE_PRINCIPLED_HAIR_DIRECT_ABSORPTION", value: 2 }] },
        SocketDef { name: "color", ui_name: "Color", direction: Direction::Input, kind: SocketKind::Color, default_expr: "make_float3(0.017513f, 0.005763f, 0.002059f)", link: "", enum_entries: &[] },
        SocketDef { name: "melanin", ui_name: "Melanin", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.8f", link: "", enum_entries: &[] },
        SocketDef { name: "melanin_redness", ui_name: "Melanin Redness", direction: Direction::Input, kind: SocketKind::Float, default_expr: "1.0f", link: "", enum_entries: &[] },
        SocketDef { name: "tint", ui_name: "Tint", direction: Direction::Input, kind: SocketKind::Color, default_expr: "make_float3(1.f, 1.f, 1.f)", link: "", enum_entries: &[] },
        SocketDef { name: "absorption_coefficient", ui_name: "Absorption Coefficient", direction: Direction::Input, kind: SocketKind::Vector, default_expr: "make_float3(0.245531f, 0.52f, 1.365f)", link: "", enum_entries: &[] },
        SocketDef { name: "aspect_ratio", ui_name: "Aspect Ratio", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.85f", link: "", enum_entries: &[] },
        SocketDef { name: "offset", ui_name: "Offset", direction: Direction::Input, kind: SocketKind::Float, default_expr: "2.f * M_PI_F / 180.f", link: "", enum_entries: &[] },
        SocketDef { name: "roughness", ui_name: "Roughness", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.3f", link: "", enum_entries: &[] },
        SocketDef { name: "radial_roughness", ui_name: "Radial Roughness", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.3f", link: "", enum_entries: &[] },
        SocketDef { name: "coat", ui_name: "Coat", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "ior", ui_name: "IOR", direction: Direction::Input, kind: SocketKind::Float, default_expr: "1.55f", link: "", enum_entries: &[] },
        SocketDef { name: "random_roughness", ui_name: "Random Roughness", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "random_color", ui_name: "Random Color", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "random", ui_name: "Random", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "R", ui_name: "R lobe", direction: Direction::Input, kind: SocketKind::Float, default_expr: "1.0f", link: "", enum_entries: &[] },
        SocketDef { name: "TT", ui_name: "TT lobe", direction: Direction::Input, kind: SocketKind::Float, default_expr: "1.0f", link: "", enum_entries: &[] },
        SocketDef { name: "TRT", ui_name: "TRT lobe", direction: Direction::Input, kind: SocketKind::Float, default_expr: "1.0f", link: "", enum_entries: &[] },
        SocketDef { name: "surface_mix_weight", ui_name: "SurfaceMixWeight", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "SocketType::SVM_INTERNAL", enum_entries: &[] },
        SocketDef { name: "BSDF", ui_name: "BSDF", direction: Direction::Output, kind: SocketKind::Closure, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "HairBsdfNode", type_name: "hair_bsdf", base_class: "BsdfNode", has_texture_mapping: false,
        methods: &["HairBsdfNode", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "color", ui_name: "Color", direction: Direction::Input, kind: SocketKind::Color, default_expr: "make_float3(0.8f, 0.8f, 0.8f)", link: "", enum_entries: &[] },
        SocketDef { name: "surface_mix_weight", ui_name: "SurfaceMixWeight", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "SocketType::SVM_INTERNAL", enum_entries: &[] },
        SocketDef { name: "component", ui_name: "Component", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "CLOSURE_BSDF_HAIR_REFLECTION_ID", link: "", enum_entries: &[EnumEntry { name: "reflection", symbol: "CLOSURE_BSDF_HAIR_REFLECTION_ID", value: 19 }, EnumEntry { name: "transmission", symbol: "CLOSURE_BSDF_HAIR_TRANSMISSION_ID", value: 23 }] },
        SocketDef { name: "offset", ui_name: "Offset", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "roughness_u", ui_name: "RoughnessU", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.2f", link: "", enum_entries: &[] },
        SocketDef { name: "roughness_v", ui_name: "RoughnessV", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.2f", link: "", enum_entries: &[] },
        SocketDef { name: "tangent", ui_name: "Tangent", direction: Direction::Input, kind: SocketKind::Vector, default_expr: "zero_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "BSDF", ui_name: "BSDF", direction: Direction::Output, kind: SocketKind::Closure, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "GeometryNode", type_name: "geometry", base_class: "ShaderNode", has_texture_mapping: false,
        methods: &["GeometryNode", "attributes", "shader_node_type", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "position", ui_name: "Position", direction: Direction::Output, kind: SocketKind::Point, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "normal", ui_name: "Normal", direction: Direction::Output, kind: SocketKind::Normal, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "tangent", ui_name: "Tangent", direction: Direction::Output, kind: SocketKind::Normal, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "true_normal", ui_name: "True Normal", direction: Direction::Output, kind: SocketKind::Normal, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "incoming", ui_name: "Incoming", direction: Direction::Output, kind: SocketKind::Vector, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "parametric", ui_name: "Parametric", direction: Direction::Output, kind: SocketKind::Point, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "backfacing", ui_name: "Backfacing", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "pointiness", ui_name: "Pointiness", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "random_per_island", ui_name: "Random Per Island", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "TextureCoordinateNode", type_name: "texture_coordinate", base_class: "ShaderNode", has_texture_mapping: false,
        methods: &["get_node_type", "TextureCoordinateNode", "attributes", "shader_node_type", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "from_dupli", ui_name: "From Dupli", direction: Direction::Property, kind: SocketKind::Boolean, default_expr: "false", link: "", enum_entries: &[] },
        SocketDef { name: "use_transform", ui_name: "Use Transform", direction: Direction::Property, kind: SocketKind::Boolean, default_expr: "false", link: "", enum_entries: &[] },
        SocketDef { name: "ob_tfm", ui_name: "Object Transform", direction: Direction::Property, kind: SocketKind::Transform, default_expr: "transform_identity()", link: "", enum_entries: &[] },
        SocketDef { name: "generated", ui_name: "Generated", direction: Direction::Output, kind: SocketKind::Point, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "normal", ui_name: "Normal", direction: Direction::Output, kind: SocketKind::Normal, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "UV", ui_name: "UV", direction: Direction::Output, kind: SocketKind::Point, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "object", ui_name: "Object", direction: Direction::Output, kind: SocketKind::Point, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "camera", ui_name: "Camera", direction: Direction::Output, kind: SocketKind::Point, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "window", ui_name: "Window", direction: Direction::Output, kind: SocketKind::Point, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "reflection", ui_name: "Reflection", direction: Direction::Output, kind: SocketKind::Normal, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "UVMapNode", type_name: "uvmap", base_class: "ShaderNode", has_texture_mapping: false,
        methods: &["get_node_type", "UVMapNode", "attributes", "shader_node_type", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "attribute", ui_name: "attribute", direction: Direction::Property, kind: SocketKind::String, default_expr: "ustring()", link: "", enum_entries: &[] },
        SocketDef { name: "from_dupli", ui_name: "from dupli", direction: Direction::Input, kind: SocketKind::Boolean, default_expr: "false", link: "", enum_entries: &[] },
        SocketDef { name: "UV", ui_name: "UV", direction: Direction::Output, kind: SocketKind::Point, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "LightPathNode", type_name: "light_path", base_class: "ShaderNode", has_texture_mapping: false,
        methods: &["LightPathNode", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "is_camera_ray", ui_name: "Is Camera Ray", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "is_shadow_ray", ui_name: "Is Shadow Ray", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "is_diffuse_ray", ui_name: "Is Diffuse Ray", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "is_glossy_ray", ui_name: "Is Glossy Ray", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "is_singular_ray", ui_name: "Is Singular Ray", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "is_reflection_ray", ui_name: "Is Reflection Ray", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "is_transmission_ray", ui_name: "Is Transmission Ray", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "is_volume_scatter_ray", ui_name: "Is Volume Scatter Ray", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "ray_length", ui_name: "Ray Length", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "ray_depth", ui_name: "Ray Depth", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "diffuse_depth", ui_name: "Diffuse Depth", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "glossy_depth", ui_name: "Glossy Depth", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "transparent_depth", ui_name: "Transparent Depth", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "transmission_depth", ui_name: "Transmission Depth", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "portal_depth", ui_name: "Portal Depth", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "LightFalloffNode", type_name: "light_falloff", base_class: "ShaderNode", has_texture_mapping: false,
        methods: &["LightFalloffNode", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "strength", ui_name: "Strength", direction: Direction::Input, kind: SocketKind::Float, default_expr: "100.0f", link: "", enum_entries: &[] },
        SocketDef { name: "smooth", ui_name: "Smooth", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "quadratic", ui_name: "Quadratic", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "linear", ui_name: "Linear", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "constant", ui_name: "Constant", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "ObjectInfoNode", type_name: "object_info", base_class: "ShaderNode", has_texture_mapping: false,
        methods: &["ObjectInfoNode", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "location", ui_name: "Location", direction: Direction::Output, kind: SocketKind::Vector, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "color", ui_name: "Color", direction: Direction::Output, kind: SocketKind::Color, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "alpha", ui_name: "Alpha", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "object_index", ui_name: "Object Index", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "material_index", ui_name: "Material Index", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "random", ui_name: "Random", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "ParticleInfoNode", type_name: "particle_info", base_class: "ShaderNode", has_texture_mapping: false,
        methods: &["ParticleInfoNode", "attributes", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "index", ui_name: "Index", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "random", ui_name: "Random", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "age", ui_name: "Age", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "lifetime", ui_name: "Lifetime", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "location", ui_name: "Location", direction: Direction::Output, kind: SocketKind::Point, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "rotation", ui_name: "Rotation", direction: Direction::Output, kind: SocketKind::Quaternion, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "size", ui_name: "Size", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "velocity", ui_name: "Velocity", direction: Direction::Output, kind: SocketKind::Vector, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "angular_velocity", ui_name: "Angular Velocity", direction: Direction::Output, kind: SocketKind::Vector, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "HairInfoNode", type_name: "hair_info", base_class: "ShaderNode", has_texture_mapping: false,
        methods: &["HairInfoNode", "attributes", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "is_strand", ui_name: "Is Strand", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "intercept", ui_name: "Intercept", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "size", ui_name: "Length", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "thickness", ui_name: "Thickness", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "tangent_normal", ui_name: "Tangent Normal", direction: Direction::Output, kind: SocketKind::Normal, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "index", ui_name: "Random", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "PointInfoNode", type_name: "point_info", base_class: "ShaderNode", has_texture_mapping: false,
        methods: &["PointInfoNode", "attributes", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "position", ui_name: "Position", direction: Direction::Output, kind: SocketKind::Point, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "radius", ui_name: "Radius", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "random", ui_name: "Random", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "VolumeInfoNode", type_name: "volume_info", base_class: "ShaderNode", has_texture_mapping: false,
        methods: &["VolumeInfoNode", "attributes", "expand", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "color", ui_name: "Color", direction: Direction::Output, kind: SocketKind::Color, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "density", ui_name: "Density", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "flame", ui_name: "Flame", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "temperature", ui_name: "Temperature", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "VertexColorNode", type_name: "vertex_color", base_class: "ShaderNode", has_texture_mapping: false,
        methods: &["VertexColorNode", "attributes", "expand", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "layer_name", ui_name: "Layer Name", direction: Direction::Property, kind: SocketKind::String, default_expr: "ustring()", link: "", enum_entries: &[] },
        SocketDef { name: "color", ui_name: "Color", direction: Direction::Output, kind: SocketKind::Color, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "alpha", ui_name: "Alpha", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "ValueNode", type_name: "value", base_class: "ShaderNode", has_texture_mapping: false,
        methods: &["ValueNode", "constant_fold", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "value", ui_name: "Value", direction: Direction::Property, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "value", ui_name: "Value", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "ColorNode", type_name: "color", base_class: "ShaderNode", has_texture_mapping: false,
        methods: &["ColorNode", "constant_fold", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "value", ui_name: "Value", direction: Direction::Property, kind: SocketKind::Color, default_expr: "zero_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "color", ui_name: "Color", direction: Direction::Output, kind: SocketKind::Color, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "AddClosureNode", type_name: "add_closure", base_class: "ShaderNode", has_texture_mapping: false,
        methods: &["AddClosureNode", "compile_svm", "compile_osl", "constant_fold"],
        sockets: &[
        SocketDef { name: "closure1", ui_name: "Closure1", direction: Direction::Input, kind: SocketKind::Closure, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "closure2", ui_name: "Closure2", direction: Direction::Input, kind: SocketKind::Closure, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "closure", ui_name: "Closure", direction: Direction::Output, kind: SocketKind::Closure, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "MixClosureNode", type_name: "mix_closure", base_class: "ShaderNode", has_texture_mapping: false,
        methods: &["MixClosureNode", "compile_svm", "compile_osl", "constant_fold"],
        sockets: &[
        SocketDef { name: "fac", ui_name: "Fac", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.5f", link: "", enum_entries: &[] },
        SocketDef { name: "closure1", ui_name: "Closure1", direction: Direction::Input, kind: SocketKind::Closure, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "closure2", ui_name: "Closure2", direction: Direction::Input, kind: SocketKind::Closure, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "closure", ui_name: "Closure", direction: Direction::Output, kind: SocketKind::Closure, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "MixClosureWeightNode", type_name: "mix_closure_weight", base_class: "ShaderNode", has_texture_mapping: false,
        methods: &["MixClosureWeightNode", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "weight", ui_name: "Weight", direction: Direction::Input, kind: SocketKind::Float, default_expr: "1.0f", link: "", enum_entries: &[] },
        SocketDef { name: "fac", ui_name: "Fac", direction: Direction::Input, kind: SocketKind::Float, default_expr: "1.0f", link: "", enum_entries: &[] },
        SocketDef { name: "weight1", ui_name: "Weight1", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "weight2", ui_name: "Weight2", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "InvertNode", type_name: "invert", base_class: "ShaderNode", has_texture_mapping: false,
        methods: &["InvertNode", "constant_fold", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "fac", ui_name: "Fac", direction: Direction::Input, kind: SocketKind::Float, default_expr: "1.0f", link: "", enum_entries: &[] },
        SocketDef { name: "color", ui_name: "Color", direction: Direction::Input, kind: SocketKind::Color, default_expr: "zero_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "color", ui_name: "Color", direction: Direction::Output, kind: SocketKind::Color, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "MixNode", type_name: "mix", base_class: "ShaderNode", has_texture_mapping: false,
        methods: &["MixNode", "compile_svm", "compile_osl", "constant_fold", "is_linear_operation"],
        sockets: &[
        SocketDef { name: "mix_type", ui_name: "Type", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "NODE_MIX_BLEND", link: "", enum_entries: &[EnumEntry { name: "mix", symbol: "NODE_MIX_BLEND", value: 0 }, EnumEntry { name: "add", symbol: "NODE_MIX_ADD", value: 1 }, EnumEntry { name: "multiply", symbol: "NODE_MIX_MUL", value: 2 }, EnumEntry { name: "screen", symbol: "NODE_MIX_SCREEN", value: 4 }, EnumEntry { name: "overlay", symbol: "NODE_MIX_OVERLAY", value: 9 }, EnumEntry { name: "subtract", symbol: "NODE_MIX_SUB", value: 3 }, EnumEntry { name: "divide", symbol: "NODE_MIX_DIV", value: 5 }, EnumEntry { name: "difference", symbol: "NODE_MIX_DIFF", value: 6 }, EnumEntry { name: "darken", symbol: "NODE_MIX_DARK", value: 7 }, EnumEntry { name: "lighten", symbol: "NODE_MIX_LIGHT", value: 8 }, EnumEntry { name: "dodge", symbol: "NODE_MIX_DODGE", value: 10 }, EnumEntry { name: "burn", symbol: "NODE_MIX_BURN", value: 11 }, EnumEntry { name: "hue", symbol: "NODE_MIX_HUE", value: 12 }, EnumEntry { name: "saturation", symbol: "NODE_MIX_SAT", value: 13 }, EnumEntry { name: "value", symbol: "NODE_MIX_VAL", value: 14 }, EnumEntry { name: "color", symbol: "NODE_MIX_COL", value: 15 }, EnumEntry { name: "soft_light", symbol: "NODE_MIX_SOFT", value: 16 }, EnumEntry { name: "linear_light", symbol: "NODE_MIX_LINEAR", value: 17 }, EnumEntry { name: "exclusion", symbol: "NODE_MIX_EXCLUSION", value: 18 }] },
        SocketDef { name: "use_clamp", ui_name: "Use Clamp", direction: Direction::Property, kind: SocketKind::Boolean, default_expr: "false", link: "", enum_entries: &[] },
        SocketDef { name: "fac", ui_name: "Fac", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.5f", link: "", enum_entries: &[] },
        SocketDef { name: "color1", ui_name: "Color1", direction: Direction::Input, kind: SocketKind::Color, default_expr: "zero_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "color2", ui_name: "Color2", direction: Direction::Input, kind: SocketKind::Color, default_expr: "zero_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "color", ui_name: "Color", direction: Direction::Output, kind: SocketKind::Color, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "MixColorNode", type_name: "mix_color", base_class: "ShaderNode", has_texture_mapping: false,
        methods: &["MixColorNode", "compile_svm", "compile_osl", "constant_fold", "is_linear_operation"],
        sockets: &[
        SocketDef { name: "blend_type", ui_name: "Type", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "NODE_MIX_BLEND", link: "", enum_entries: &[EnumEntry { name: "mix", symbol: "NODE_MIX_BLEND", value: 0 }, EnumEntry { name: "add", symbol: "NODE_MIX_ADD", value: 1 }, EnumEntry { name: "multiply", symbol: "NODE_MIX_MUL", value: 2 }, EnumEntry { name: "screen", symbol: "NODE_MIX_SCREEN", value: 4 }, EnumEntry { name: "overlay", symbol: "NODE_MIX_OVERLAY", value: 9 }, EnumEntry { name: "subtract", symbol: "NODE_MIX_SUB", value: 3 }, EnumEntry { name: "divide", symbol: "NODE_MIX_DIV", value: 5 }, EnumEntry { name: "difference", symbol: "NODE_MIX_DIFF", value: 6 }, EnumEntry { name: "darken", symbol: "NODE_MIX_DARK", value: 7 }, EnumEntry { name: "lighten", symbol: "NODE_MIX_LIGHT", value: 8 }, EnumEntry { name: "dodge", symbol: "NODE_MIX_DODGE", value: 10 }, EnumEntry { name: "burn", symbol: "NODE_MIX_BURN", value: 11 }, EnumEntry { name: "hue", symbol: "NODE_MIX_HUE", value: 12 }, EnumEntry { name: "saturation", symbol: "NODE_MIX_SAT", value: 13 }, EnumEntry { name: "value", symbol: "NODE_MIX_VAL", value: 14 }, EnumEntry { name: "color", symbol: "NODE_MIX_COL", value: 15 }, EnumEntry { name: "soft_light", symbol: "NODE_MIX_SOFT", value: 16 }, EnumEntry { name: "linear_light", symbol: "NODE_MIX_LINEAR", value: 17 }, EnumEntry { name: "exclusion", symbol: "NODE_MIX_EXCLUSION", value: 18 }] },
        SocketDef { name: "fac", ui_name: "Factor", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.5f", link: "", enum_entries: &[] },
        SocketDef { name: "a", ui_name: "A", direction: Direction::Input, kind: SocketKind::Color, default_expr: "zero_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "b", ui_name: "B", direction: Direction::Input, kind: SocketKind::Color, default_expr: "zero_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "use_clamp_result", ui_name: "Use Clamp Result", direction: Direction::Property, kind: SocketKind::Boolean, default_expr: "false", link: "", enum_entries: &[] },
        SocketDef { name: "use_clamp", ui_name: "Use Clamp", direction: Direction::Property, kind: SocketKind::Boolean, default_expr: "true", link: "", enum_entries: &[] },
        SocketDef { name: "result", ui_name: "Result", direction: Direction::Output, kind: SocketKind::Color, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "MixFloatNode", type_name: "mix_float", base_class: "ShaderNode", has_texture_mapping: false,
        methods: &["MixFloatNode", "compile_svm", "compile_osl", "constant_fold", "is_linear_operation"],
        sockets: &[
        SocketDef { name: "fac", ui_name: "Factor", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.5f", link: "", enum_entries: &[] },
        SocketDef { name: "a", ui_name: "A", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "b", ui_name: "B", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "use_clamp", ui_name: "Use Clamp", direction: Direction::Property, kind: SocketKind::Boolean, default_expr: "true", link: "", enum_entries: &[] },
        SocketDef { name: "result", ui_name: "Result", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "MixVectorNode", type_name: "mix_vector", base_class: "ShaderNode", has_texture_mapping: false,
        methods: &["MixVectorNode", "compile_svm", "compile_osl", "constant_fold", "is_linear_operation"],
        sockets: &[
        SocketDef { name: "fac", ui_name: "Factor", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.5f", link: "", enum_entries: &[] },
        SocketDef { name: "a", ui_name: "A", direction: Direction::Input, kind: SocketKind::Vector, default_expr: "zero_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "b", ui_name: "B", direction: Direction::Input, kind: SocketKind::Vector, default_expr: "zero_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "use_clamp", ui_name: "Use Clamp", direction: Direction::Property, kind: SocketKind::Boolean, default_expr: "true", link: "", enum_entries: &[] },
        SocketDef { name: "result", ui_name: "Result", direction: Direction::Output, kind: SocketKind::Vector, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "MixVectorNonUniformNode", type_name: "mix_vector_non_uniform", base_class: "ShaderNode", has_texture_mapping: false,
        methods: &["MixVectorNonUniformNode", "compile_svm", "compile_osl", "constant_fold", "is_linear_operation"],
        sockets: &[
        SocketDef { name: "fac", ui_name: "Factor", direction: Direction::Input, kind: SocketKind::Vector, default_expr: "make_float3(0.5f, 0.5f, 0.5f)", link: "", enum_entries: &[] },
        SocketDef { name: "a", ui_name: "A", direction: Direction::Input, kind: SocketKind::Vector, default_expr: "zero_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "b", ui_name: "B", direction: Direction::Input, kind: SocketKind::Vector, default_expr: "zero_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "use_clamp", ui_name: "Use Clamp", direction: Direction::Property, kind: SocketKind::Boolean, default_expr: "true", link: "", enum_entries: &[] },
        SocketDef { name: "result", ui_name: "Result", direction: Direction::Output, kind: SocketKind::Vector, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "CombineColorNode", type_name: "combine_color", base_class: "ShaderNode", has_texture_mapping: false,
        methods: &["CombineColorNode", "constant_fold", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "color_type", ui_name: "Type", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "NODE_COMBSEP_COLOR_RGB", link: "", enum_entries: &[EnumEntry { name: "rgb", symbol: "NODE_COMBSEP_COLOR_RGB", value: 0 }, EnumEntry { name: "hsv", symbol: "NODE_COMBSEP_COLOR_HSV", value: 1 }, EnumEntry { name: "hsl", symbol: "NODE_COMBSEP_COLOR_HSL", value: 2 }] },
        SocketDef { name: "r", ui_name: "Red", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "g", ui_name: "Green", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "b", ui_name: "Blue", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "color", ui_name: "Color", direction: Direction::Output, kind: SocketKind::Color, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "CombineXYZNode", type_name: "combine_xyz", base_class: "ShaderNode", has_texture_mapping: false,
        methods: &["CombineXYZNode", "constant_fold", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "x", ui_name: "X", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "y", ui_name: "Y", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "z", ui_name: "Z", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "vector", ui_name: "Vector", direction: Direction::Output, kind: SocketKind::Vector, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "GammaNode", type_name: "gamma", base_class: "ShaderNode", has_texture_mapping: false,
        methods: &["GammaNode", "constant_fold", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "color", ui_name: "Color", direction: Direction::Input, kind: SocketKind::Color, default_expr: "zero_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "gamma", ui_name: "Gamma", direction: Direction::Input, kind: SocketKind::Float, default_expr: "1.0f", link: "", enum_entries: &[] },
        SocketDef { name: "color", ui_name: "Color", direction: Direction::Output, kind: SocketKind::Color, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "BrightContrastNode", type_name: "brightness_contrast", base_class: "ShaderNode", has_texture_mapping: false,
        methods: &["BrightContrastNode", "constant_fold", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "color", ui_name: "Color", direction: Direction::Input, kind: SocketKind::Color, default_expr: "zero_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "bright", ui_name: "Bright", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "contrast", ui_name: "Contrast", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "color", ui_name: "Color", direction: Direction::Output, kind: SocketKind::Color, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "SeparateColorNode", type_name: "separate_color", base_class: "ShaderNode", has_texture_mapping: false,
        methods: &["SeparateColorNode", "constant_fold", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "color_type", ui_name: "Type", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "NODE_COMBSEP_COLOR_RGB", link: "", enum_entries: &[EnumEntry { name: "rgb", symbol: "NODE_COMBSEP_COLOR_RGB", value: 0 }, EnumEntry { name: "hsv", symbol: "NODE_COMBSEP_COLOR_HSV", value: 1 }, EnumEntry { name: "hsl", symbol: "NODE_COMBSEP_COLOR_HSL", value: 2 }] },
        SocketDef { name: "color", ui_name: "Color", direction: Direction::Input, kind: SocketKind::Color, default_expr: "zero_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "r", ui_name: "Red", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "g", ui_name: "Green", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "b", ui_name: "Blue", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "SeparateXYZNode", type_name: "separate_xyz", base_class: "ShaderNode", has_texture_mapping: false,
        methods: &["SeparateXYZNode", "constant_fold", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "vector", ui_name: "Vector", direction: Direction::Input, kind: SocketKind::Color, default_expr: "zero_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "x", ui_name: "X", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "y", ui_name: "Y", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "z", ui_name: "Z", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "GetVectorComponentNode", type_name: "get_vector_component", base_class: "ShaderNode", has_texture_mapping: false,
        methods: &["GetVectorComponentNode", "constant_fold", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "vector", ui_name: "Vector", direction: Direction::Input, kind: SocketKind::Vector, default_expr: "zero_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "index", ui_name: "Index", direction: Direction::Input, kind: SocketKind::Int, default_expr: "0", link: "", enum_entries: &[] },
        SocketDef { name: "value", ui_name: "Value", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "HSVNode", type_name: "hsv", base_class: "ShaderNode", has_texture_mapping: false,
        methods: &["HSVNode", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "hue", ui_name: "Hue", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.5f", link: "", enum_entries: &[] },
        SocketDef { name: "saturation", ui_name: "Saturation", direction: Direction::Input, kind: SocketKind::Float, default_expr: "1.0f", link: "", enum_entries: &[] },
        SocketDef { name: "value", ui_name: "Value", direction: Direction::Input, kind: SocketKind::Float, default_expr: "1.0f", link: "", enum_entries: &[] },
        SocketDef { name: "fac", ui_name: "Fac", direction: Direction::Input, kind: SocketKind::Float, default_expr: "1.0f", link: "", enum_entries: &[] },
        SocketDef { name: "color", ui_name: "Color", direction: Direction::Input, kind: SocketKind::Color, default_expr: "zero_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "color", ui_name: "Color", direction: Direction::Output, kind: SocketKind::Color, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "AttributeNode", type_name: "attribute", base_class: "ShaderNode", has_texture_mapping: false,
        methods: &["AttributeNode", "attributes", "shader_node_type", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "attribute", ui_name: "Attribute", direction: Direction::Property, kind: SocketKind::String, default_expr: "ustring()", link: "", enum_entries: &[] },
        SocketDef { name: "missing", ui_name: "Missing", direction: Direction::Input, kind: SocketKind::Color, default_expr: "zero_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "missing_alpha", ui_name: "Missing Alpha", direction: Direction::Input, kind: SocketKind::Float, default_expr: "1.0f", link: "", enum_entries: &[] },
        SocketDef { name: "color", ui_name: "Color", direction: Direction::Output, kind: SocketKind::Color, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "vector", ui_name: "Vector", direction: Direction::Output, kind: SocketKind::Vector, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "fac", ui_name: "Fac", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "alpha", ui_name: "Alpha", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "CameraNode", type_name: "camera_info", base_class: "ShaderNode", has_texture_mapping: false,
        methods: &["CameraNode", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "view_vector", ui_name: "View Vector", direction: Direction::Output, kind: SocketKind::Vector, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "view_z_depth", ui_name: "View Z Depth", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "view_distance", ui_name: "View Distance", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "FresnelNode", type_name: "fresnel", base_class: "ShaderNode", has_texture_mapping: false,
        methods: &["FresnelNode", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "normal", ui_name: "Normal", direction: Direction::Input, kind: SocketKind::Normal, default_expr: "zero_float3()", link: "SocketType::LINK_NORMAL | SocketType::OSL_INTERNAL", enum_entries: &[] },
        SocketDef { name: "IOR", ui_name: "IOR", direction: Direction::Input, kind: SocketKind::Float, default_expr: "1.5f", link: "", enum_entries: &[] },
        SocketDef { name: "fac", ui_name: "Fac", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "LayerWeightNode", type_name: "layer_weight", base_class: "ShaderNode", has_texture_mapping: false,
        methods: &["LayerWeightNode", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "normal", ui_name: "Normal", direction: Direction::Input, kind: SocketKind::Normal, default_expr: "zero_float3()", link: "SocketType::LINK_NORMAL | SocketType::OSL_INTERNAL", enum_entries: &[] },
        SocketDef { name: "blend", ui_name: "Blend", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.5f", link: "", enum_entries: &[] },
        SocketDef { name: "fresnel", ui_name: "Fresnel", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "facing", ui_name: "Facing", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "WireframeNode", type_name: "wireframe", base_class: "ShaderNode", has_texture_mapping: false,
        methods: &["WireframeNode", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "use_pixel_size", ui_name: "Use Pixel Size", direction: Direction::Property, kind: SocketKind::Boolean, default_expr: "false", link: "", enum_entries: &[] },
        SocketDef { name: "size", ui_name: "Size", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.01f", link: "", enum_entries: &[] },
        SocketDef { name: "fac", ui_name: "Fac", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "WavelengthNode", type_name: "wavelength", base_class: "ShaderNode", has_texture_mapping: false,
        methods: &["WavelengthNode", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "wavelength", ui_name: "Wavelength", direction: Direction::Input, kind: SocketKind::Float, default_expr: "500.0f", link: "", enum_entries: &[] },
        SocketDef { name: "color", ui_name: "Color", direction: Direction::Output, kind: SocketKind::Color, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "BlackbodyNode", type_name: "blackbody", base_class: "ShaderNode", has_texture_mapping: false,
        methods: &["BlackbodyNode", "constant_fold", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "temperature", ui_name: "Temperature", direction: Direction::Input, kind: SocketKind::Float, default_expr: "1200.0f", link: "", enum_entries: &[] },
        SocketDef { name: "color", ui_name: "Color", direction: Direction::Output, kind: SocketKind::Color, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "OutputNode", type_name: "output", base_class: "ShaderNode", has_texture_mapping: false,
        methods: &["OutputNode", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "surface", ui_name: "Surface", direction: Direction::Input, kind: SocketKind::Closure, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "volume", ui_name: "Volume", direction: Direction::Input, kind: SocketKind::Closure, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "displacement", ui_name: "Displacement", direction: Direction::Input, kind: SocketKind::Vector, default_expr: "zero_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "normal", ui_name: "Normal", direction: Direction::Input, kind: SocketKind::Normal, default_expr: "zero_float3()", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "MapRangeNode", type_name: "map_range", base_class: "ShaderNode", has_texture_mapping: false,
        methods: &["MapRangeNode", "expand", "is_linear_operation", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "range_type", ui_name: "Type", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "NODE_MAP_RANGE_LINEAR", link: "", enum_entries: &[EnumEntry { name: "linear", symbol: "NODE_MAP_RANGE_LINEAR", value: 0 }, EnumEntry { name: "stepped", symbol: "NODE_MAP_RANGE_STEPPED", value: 1 }, EnumEntry { name: "smoothstep", symbol: "NODE_MAP_RANGE_SMOOTHSTEP", value: 2 }, EnumEntry { name: "smootherstep", symbol: "NODE_MAP_RANGE_SMOOTHERSTEP", value: 3 }] },
        SocketDef { name: "value", ui_name: "Value", direction: Direction::Input, kind: SocketKind::Float, default_expr: "1.0f", link: "", enum_entries: &[] },
        SocketDef { name: "from_min", ui_name: "From Min", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "from_max", ui_name: "From Max", direction: Direction::Input, kind: SocketKind::Float, default_expr: "1.0f", link: "", enum_entries: &[] },
        SocketDef { name: "to_min", ui_name: "To Min", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "to_max", ui_name: "To Max", direction: Direction::Input, kind: SocketKind::Float, default_expr: "1.0f", link: "", enum_entries: &[] },
        SocketDef { name: "steps", ui_name: "Steps", direction: Direction::Input, kind: SocketKind::Float, default_expr: "4.0f", link: "", enum_entries: &[] },
        SocketDef { name: "clamp", ui_name: "Clamp", direction: Direction::Input, kind: SocketKind::Boolean, default_expr: "false", link: "", enum_entries: &[] },
        SocketDef { name: "result", ui_name: "Result", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "VectorMapRangeNode", type_name: "vector_map_range", base_class: "ShaderNode", has_texture_mapping: false,
        methods: &["VectorMapRangeNode", "expand", "is_linear_operation", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "range_type", ui_name: "Type", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "NODE_MAP_RANGE_LINEAR", link: "", enum_entries: &[EnumEntry { name: "linear", symbol: "NODE_MAP_RANGE_LINEAR", value: 0 }, EnumEntry { name: "stepped", symbol: "NODE_MAP_RANGE_STEPPED", value: 1 }, EnumEntry { name: "smoothstep", symbol: "NODE_MAP_RANGE_SMOOTHSTEP", value: 2 }, EnumEntry { name: "smootherstep", symbol: "NODE_MAP_RANGE_SMOOTHERSTEP", value: 3 }] },
        SocketDef { name: "vector", ui_name: "Vector", direction: Direction::Input, kind: SocketKind::Vector, default_expr: "zero_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "from_min", ui_name: "From_Min_FLOAT3", direction: Direction::Input, kind: SocketKind::Vector, default_expr: "zero_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "from_max", ui_name: "From_Max_FLOAT3", direction: Direction::Input, kind: SocketKind::Vector, default_expr: "one_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "to_min", ui_name: "To_Min_FLOAT3", direction: Direction::Input, kind: SocketKind::Vector, default_expr: "zero_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "to_max", ui_name: "To_Max_FLOAT3", direction: Direction::Input, kind: SocketKind::Vector, default_expr: "one_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "steps", ui_name: "Steps_FLOAT3", direction: Direction::Input, kind: SocketKind::Vector, default_expr: "make_float3(4.0f)", link: "", enum_entries: &[] },
        SocketDef { name: "use_clamp", ui_name: "Use Clamp", direction: Direction::Property, kind: SocketKind::Boolean, default_expr: "false", link: "", enum_entries: &[] },
        SocketDef { name: "vector", ui_name: "Vector", direction: Direction::Output, kind: SocketKind::Vector, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "ClampNode", type_name: "clamp", base_class: "ShaderNode", has_texture_mapping: false,
        methods: &["ClampNode", "constant_fold", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "clamp_type", ui_name: "Type", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "NODE_CLAMP_MINMAX", link: "", enum_entries: &[EnumEntry { name: "minmax", symbol: "NODE_CLAMP_MINMAX", value: 0 }, EnumEntry { name: "range", symbol: "NODE_CLAMP_RANGE", value: 1 }] },
        SocketDef { name: "value", ui_name: "Value", direction: Direction::Input, kind: SocketKind::Float, default_expr: "1.0f", link: "", enum_entries: &[] },
        SocketDef { name: "min", ui_name: "Min", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "max", ui_name: "Max", direction: Direction::Input, kind: SocketKind::Float, default_expr: "1.0f", link: "", enum_entries: &[] },
        SocketDef { name: "result", ui_name: "Result", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "OutputAOVNode", type_name: "aov_output", base_class: "ShaderNode", has_texture_mapping: false,
        methods: &["OutputAOVNode", "simplify_settings", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "color", ui_name: "Color", direction: Direction::Input, kind: SocketKind::Color, default_expr: "zero_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "value", ui_name: "Value", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "name", ui_name: "AOV Name", direction: Direction::Property, kind: SocketKind::String, default_expr: "ustring(\"\")", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "MathNode", type_name: "math", base_class: "ShaderNode", has_texture_mapping: false,
        methods: &["MathNode", "expand", "constant_fold", "is_linear_operation", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "math_type", ui_name: "Type", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "NODE_MATH_ADD", link: "", enum_entries: &[EnumEntry { name: "add", symbol: "NODE_MATH_ADD", value: 0 }, EnumEntry { name: "subtract", symbol: "NODE_MATH_SUBTRACT", value: 1 }, EnumEntry { name: "multiply", symbol: "NODE_MATH_MULTIPLY", value: 2 }, EnumEntry { name: "divide", symbol: "NODE_MATH_DIVIDE", value: 3 }, EnumEntry { name: "multiply_add", symbol: "NODE_MATH_MULTIPLY_ADD", value: 36 }, EnumEntry { name: "sine", symbol: "NODE_MATH_SINE", value: 4 }, EnumEntry { name: "cosine", symbol: "NODE_MATH_COSINE", value: 5 }, EnumEntry { name: "tangent", symbol: "NODE_MATH_TANGENT", value: 6 }, EnumEntry { name: "sinh", symbol: "NODE_MATH_SINH", value: 29 }, EnumEntry { name: "cosh", symbol: "NODE_MATH_COSH", value: 30 }, EnumEntry { name: "tanh", symbol: "NODE_MATH_TANH", value: 31 }, EnumEntry { name: "arcsine", symbol: "NODE_MATH_ARCSINE", value: 7 }, EnumEntry { name: "arccosine", symbol: "NODE_MATH_ARCCOSINE", value: 8 }, EnumEntry { name: "arctangent", symbol: "NODE_MATH_ARCTANGENT", value: 9 }, EnumEntry { name: "power", symbol: "NODE_MATH_POWER", value: 10 }, EnumEntry { name: "logarithm", symbol: "NODE_MATH_LOGARITHM", value: 11 }, EnumEntry { name: "minimum", symbol: "NODE_MATH_MINIMUM", value: 12 }, EnumEntry { name: "maximum", symbol: "NODE_MATH_MAXIMUM", value: 13 }, EnumEntry { name: "round", symbol: "NODE_MATH_ROUND", value: 14 }, EnumEntry { name: "less_than", symbol: "NODE_MATH_LESS_THAN", value: 15 }, EnumEntry { name: "greater_than", symbol: "NODE_MATH_GREATER_THAN", value: 16 }, EnumEntry { name: "modulo", symbol: "NODE_MATH_MODULO", value: 17 }, EnumEntry { name: "floored_modulo", symbol: "NODE_MATH_FLOORED_MODULO", value: 40 }, EnumEntry { name: "absolute", symbol: "NODE_MATH_ABSOLUTE", value: 18 }, EnumEntry { name: "arctan2", symbol: "NODE_MATH_ARCTAN2", value: 19 }, EnumEntry { name: "floor", symbol: "NODE_MATH_FLOOR", value: 20 }, EnumEntry { name: "ceil", symbol: "NODE_MATH_CEIL", value: 21 }, EnumEntry { name: "fraction", symbol: "NODE_MATH_FRACTION", value: 22 }, EnumEntry { name: "trunc", symbol: "NODE_MATH_TRUNC", value: 32 }, EnumEntry { name: "snap", symbol: "NODE_MATH_SNAP", value: 33 }, EnumEntry { name: "wrap", symbol: "NODE_MATH_WRAP", value: 34 }, EnumEntry { name: "pingpong", symbol: "NODE_MATH_PINGPONG", value: 37 }, EnumEntry { name: "sqrt", symbol: "NODE_MATH_SQRT", value: 23 }, EnumEntry { name: "inversesqrt", symbol: "NODE_MATH_INV_SQRT", value: 24 }, EnumEntry { name: "sign", symbol: "NODE_MATH_SIGN", value: 25 }, EnumEntry { name: "exponent", symbol: "NODE_MATH_EXPONENT", value: 26 }, EnumEntry { name: "radians", symbol: "NODE_MATH_RADIANS", value: 27 }, EnumEntry { name: "degrees", symbol: "NODE_MATH_DEGREES", value: 28 }, EnumEntry { name: "smoothmin", symbol: "NODE_MATH_SMOOTH_MIN", value: 38 }, EnumEntry { name: "smoothmax", symbol: "NODE_MATH_SMOOTH_MAX", value: 39 }, EnumEntry { name: "compare", symbol: "NODE_MATH_COMPARE", value: 35 }] },
        SocketDef { name: "use_clamp", ui_name: "Use Clamp", direction: Direction::Property, kind: SocketKind::Boolean, default_expr: "false", link: "", enum_entries: &[] },
        SocketDef { name: "value1", ui_name: "Value1", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.5f", link: "", enum_entries: &[] },
        SocketDef { name: "value2", ui_name: "Value2", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.5f", link: "", enum_entries: &[] },
        SocketDef { name: "value3", ui_name: "Value3", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "value", ui_name: "Value", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "BooleanMathNode", type_name: "boolean_math", base_class: "ShaderNode", has_texture_mapping: false,
        methods: &["BooleanMathNode", "constant_fold", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "math_type", ui_name: "Type", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "NODE_BOOLEAN_MATH_AND", link: "", enum_entries: &[EnumEntry { name: "and", symbol: "NODE_BOOLEAN_MATH_AND", value: 0 }, EnumEntry { name: "or", symbol: "NODE_BOOLEAN_MATH_OR", value: 1 }, EnumEntry { name: "not", symbol: "NODE_BOOLEAN_MATH_NOT", value: 2 }, EnumEntry { name: "nand", symbol: "NODE_BOOLEAN_MATH_NAND", value: 3 }, EnumEntry { name: "nor", symbol: "NODE_BOOLEAN_MATH_NOR", value: 4 }, EnumEntry { name: "xnor", symbol: "NODE_BOOLEAN_MATH_XNOR", value: 5 }, EnumEntry { name: "xor", symbol: "NODE_BOOLEAN_MATH_XOR", value: 6 }, EnumEntry { name: "imply", symbol: "NODE_BOOLEAN_MATH_IMPLY", value: 7 }, EnumEntry { name: "nimply", symbol: "NODE_BOOLEAN_MATH_NIMPLY", value: 8 }] },
        SocketDef { name: "boolean1", ui_name: "Boolean1", direction: Direction::Input, kind: SocketKind::Int, default_expr: "0", link: "", enum_entries: &[] },
        SocketDef { name: "boolean2", ui_name: "Boolean2", direction: Direction::Input, kind: SocketKind::Int, default_expr: "0", link: "", enum_entries: &[] },
        SocketDef { name: "boolean", ui_name: "Boolean", direction: Direction::Output, kind: SocketKind::Int, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "IntegerMathNode", type_name: "integer_math", base_class: "ShaderNode", has_texture_mapping: false,
        methods: &["IntegerMathNode", "constant_fold", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "math_type", ui_name: "Type", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "NODE_INTEGER_MATH_ADD", link: "", enum_entries: &[EnumEntry { name: "add", symbol: "NODE_INTEGER_MATH_ADD", value: 0 }, EnumEntry { name: "subtract", symbol: "NODE_INTEGER_MATH_SUBTRACT", value: 1 }, EnumEntry { name: "multiply", symbol: "NODE_INTEGER_MATH_MULTIPLY", value: 2 }, EnumEntry { name: "divide", symbol: "NODE_INTEGER_MATH_DIVIDE", value: 3 }, EnumEntry { name: "multiply_add", symbol: "NODE_INTEGER_MATH_MULTIPLY_ADD", value: 4 }, EnumEntry { name: "power", symbol: "NODE_INTEGER_MATH_POWER", value: 5 }, EnumEntry { name: "floored_modulo", symbol: "NODE_INTEGER_MATH_FLOORED_MODULO", value: 6 }, EnumEntry { name: "absolute", symbol: "NODE_INTEGER_MATH_ABSOLUTE", value: 7 }, EnumEntry { name: "minimum", symbol: "NODE_INTEGER_MATH_MINIMUM", value: 8 }, EnumEntry { name: "maximum", symbol: "NODE_INTEGER_MATH_MAXIMUM", value: 9 }, EnumEntry { name: "gcd", symbol: "NODE_INTEGER_MATH_GCD", value: 10 }, EnumEntry { name: "lcm", symbol: "NODE_INTEGER_MATH_LCM", value: 11 }, EnumEntry { name: "negate", symbol: "NODE_INTEGER_MATH_NEGATE", value: 12 }, EnumEntry { name: "sign", symbol: "NODE_INTEGER_MATH_SIGN", value: 13 }, EnumEntry { name: "divide_floor", symbol: "NODE_INTEGER_MATH_DIVIDE_FLOOR", value: 14 }, EnumEntry { name: "divide_ceil", symbol: "NODE_INTEGER_MATH_DIVIDE_CEIL", value: 15 }, EnumEntry { name: "divide_round", symbol: "NODE_INTEGER_MATH_DIVIDE_ROUND", value: 16 }, EnumEntry { name: "modulo", symbol: "NODE_INTEGER_MATH_MODULO", value: 17 }] },
        SocketDef { name: "value1", ui_name: "Value1", direction: Direction::Input, kind: SocketKind::Int, default_expr: "0", link: "", enum_entries: &[] },
        SocketDef { name: "value2", ui_name: "Value2", direction: Direction::Input, kind: SocketKind::Int, default_expr: "0", link: "", enum_entries: &[] },
        SocketDef { name: "value3", ui_name: "Value3", direction: Direction::Input, kind: SocketKind::Int, default_expr: "0", link: "", enum_entries: &[] },
        SocketDef { name: "value", ui_name: "Value", direction: Direction::Output, kind: SocketKind::Int, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "VectorMathNode", type_name: "vector_math", base_class: "ShaderNode", has_texture_mapping: false,
        methods: &["VectorMathNode", "constant_fold", "is_linear_operation", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "math_type", ui_name: "Type", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "NODE_VECTOR_MATH_ADD", link: "", enum_entries: &[EnumEntry { name: "add", symbol: "NODE_VECTOR_MATH_ADD", value: 0 }, EnumEntry { name: "subtract", symbol: "NODE_VECTOR_MATH_SUBTRACT", value: 1 }, EnumEntry { name: "multiply", symbol: "NODE_VECTOR_MATH_MULTIPLY", value: 2 }, EnumEntry { name: "divide", symbol: "NODE_VECTOR_MATH_DIVIDE", value: 3 }, EnumEntry { name: "cross_product", symbol: "NODE_VECTOR_MATH_CROSS_PRODUCT", value: 4 }, EnumEntry { name: "project", symbol: "NODE_VECTOR_MATH_PROJECT", value: 5 }, EnumEntry { name: "reflect", symbol: "NODE_VECTOR_MATH_REFLECT", value: 6 }, EnumEntry { name: "refract", symbol: "NODE_VECTOR_MATH_REFRACT", value: 24 }, EnumEntry { name: "faceforward", symbol: "NODE_VECTOR_MATH_FACEFORWARD", value: 25 }, EnumEntry { name: "multiply_add", symbol: "NODE_VECTOR_MATH_MULTIPLY_ADD", value: 26 }, EnumEntry { name: "dot_product", symbol: "NODE_VECTOR_MATH_DOT_PRODUCT", value: 7 }, EnumEntry { name: "distance", symbol: "NODE_VECTOR_MATH_DISTANCE", value: 8 }, EnumEntry { name: "length", symbol: "NODE_VECTOR_MATH_LENGTH", value: 9 }, EnumEntry { name: "scale", symbol: "NODE_VECTOR_MATH_SCALE", value: 10 }, EnumEntry { name: "normalize", symbol: "NODE_VECTOR_MATH_NORMALIZE", value: 11 }, EnumEntry { name: "snap", symbol: "NODE_VECTOR_MATH_SNAP", value: 12 }, EnumEntry { name: "round", symbol: "NODE_VECTOR_MATH_ROUND", value: 29 }, EnumEntry { name: "floor", symbol: "NODE_VECTOR_MATH_FLOOR", value: 13 }, EnumEntry { name: "ceil", symbol: "NODE_VECTOR_MATH_CEIL", value: 14 }, EnumEntry { name: "modulo", symbol: "NODE_VECTOR_MATH_MODULO", value: 15 }, EnumEntry { name: "wrap", symbol: "NODE_VECTOR_MATH_WRAP", value: 20 }, EnumEntry { name: "fraction", symbol: "NODE_VECTOR_MATH_FRACTION", value: 16 }, EnumEntry { name: "absolute", symbol: "NODE_VECTOR_MATH_ABSOLUTE", value: 17 }, EnumEntry { name: "power", symbol: "NODE_VECTOR_MATH_POWER", value: 27 }, EnumEntry { name: "sign", symbol: "NODE_VECTOR_MATH_SIGN", value: 28 }, EnumEntry { name: "minimum", symbol: "NODE_VECTOR_MATH_MINIMUM", value: 18 }, EnumEntry { name: "maximum", symbol: "NODE_VECTOR_MATH_MAXIMUM", value: 19 }, EnumEntry { name: "sine", symbol: "NODE_VECTOR_MATH_SINE", value: 21 }, EnumEntry { name: "cosine", symbol: "NODE_VECTOR_MATH_COSINE", value: 22 }, EnumEntry { name: "tangent", symbol: "NODE_VECTOR_MATH_TANGENT", value: 23 }, EnumEntry { name: "sigma_a", symbol: "NODE_VECTOR_MATH_INTERIOR_VOLUME_ABSORPTION", value: 31 }, EnumEntry { name: "sigma_s", symbol: "NODE_VECTOR_MATH_INTERIOR_VOLUME_SCATTER", value: 30 }] },
        SocketDef { name: "vector1", ui_name: "Vector1", direction: Direction::Input, kind: SocketKind::Vector, default_expr: "zero_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "vector2", ui_name: "Vector2", direction: Direction::Input, kind: SocketKind::Vector, default_expr: "zero_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "vector3", ui_name: "Vector3", direction: Direction::Input, kind: SocketKind::Vector, default_expr: "zero_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "scale", ui_name: "Scale", direction: Direction::Input, kind: SocketKind::Float, default_expr: "1.0f", link: "", enum_entries: &[] },
        SocketDef { name: "value", ui_name: "Value", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "vector", ui_name: "Vector", direction: Direction::Output, kind: SocketKind::Vector, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "VectorRotateNode", type_name: "vector_rotate", base_class: "ShaderNode", has_texture_mapping: false,
        methods: &["VectorRotateNode", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "rotate_type", ui_name: "Type", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "NODE_VECTOR_ROTATE_TYPE_AXIS", link: "", enum_entries: &[EnumEntry { name: "axis", symbol: "NODE_VECTOR_ROTATE_TYPE_AXIS", value: 0 }, EnumEntry { name: "x_axis", symbol: "NODE_VECTOR_ROTATE_TYPE_AXIS_X", value: 1 }, EnumEntry { name: "y_axis", symbol: "NODE_VECTOR_ROTATE_TYPE_AXIS_Y", value: 2 }, EnumEntry { name: "z_axis", symbol: "NODE_VECTOR_ROTATE_TYPE_AXIS_Z", value: 3 }, EnumEntry { name: "euler_xyz", symbol: "NODE_VECTOR_ROTATE_TYPE_EULER_XYZ", value: 4 }] },
        SocketDef { name: "invert", ui_name: "Invert", direction: Direction::Property, kind: SocketKind::Boolean, default_expr: "false", link: "", enum_entries: &[] },
        SocketDef { name: "vector", ui_name: "Vector", direction: Direction::Input, kind: SocketKind::Vector, default_expr: "zero_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "rotation", ui_name: "Rotation", direction: Direction::Input, kind: SocketKind::Point, default_expr: "zero_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "center", ui_name: "Center", direction: Direction::Input, kind: SocketKind::Point, default_expr: "zero_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "axis", ui_name: "Axis", direction: Direction::Input, kind: SocketKind::Vector, default_expr: "make_float3(0.0f, 0.0f, 1.0f)", link: "", enum_entries: &[] },
        SocketDef { name: "angle", ui_name: "Angle", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "vector", ui_name: "Vector", direction: Direction::Output, kind: SocketKind::Vector, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "VectorTransformNode", type_name: "vector_transform", base_class: "ShaderNode", has_texture_mapping: false,
        methods: &["VectorTransformNode", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "transform_type", ui_name: "Type", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "NODE_VECTOR_TRANSFORM_TYPE_VECTOR", link: "", enum_entries: &[EnumEntry { name: "vector", symbol: "NODE_VECTOR_TRANSFORM_TYPE_VECTOR", value: 0 }, EnumEntry { name: "point", symbol: "NODE_VECTOR_TRANSFORM_TYPE_POINT", value: 1 }, EnumEntry { name: "normal", symbol: "NODE_VECTOR_TRANSFORM_TYPE_NORMAL", value: 2 }] },
        SocketDef { name: "convert_from", ui_name: "Convert From", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "NODE_VECTOR_TRANSFORM_CONVERT_SPACE_WORLD", link: "", enum_entries: &[EnumEntry { name: "world", symbol: "NODE_VECTOR_TRANSFORM_CONVERT_SPACE_WORLD", value: 0 }, EnumEntry { name: "object", symbol: "NODE_VECTOR_TRANSFORM_CONVERT_SPACE_OBJECT", value: 1 }, EnumEntry { name: "camera", symbol: "NODE_VECTOR_TRANSFORM_CONVERT_SPACE_CAMERA", value: 2 }] },
        SocketDef { name: "convert_to", ui_name: "Convert To", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "NODE_VECTOR_TRANSFORM_CONVERT_SPACE_OBJECT", link: "", enum_entries: &[EnumEntry { name: "world", symbol: "NODE_VECTOR_TRANSFORM_CONVERT_SPACE_WORLD", value: 0 }, EnumEntry { name: "object", symbol: "NODE_VECTOR_TRANSFORM_CONVERT_SPACE_OBJECT", value: 1 }, EnumEntry { name: "camera", symbol: "NODE_VECTOR_TRANSFORM_CONVERT_SPACE_CAMERA", value: 2 }] },
        SocketDef { name: "vector", ui_name: "Vector", direction: Direction::Input, kind: SocketKind::Vector, default_expr: "zero_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "vector", ui_name: "Vector", direction: Direction::Output, kind: SocketKind::Vector, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "BumpNode", type_name: "bump", base_class: "ShaderNode", has_texture_mapping: false,
        methods: &["BumpNode", "compile_svm", "compile_osl", "constant_fold"],
        sockets: &[
        SocketDef { name: "invert", ui_name: "Invert", direction: Direction::Property, kind: SocketKind::Boolean, default_expr: "false", link: "", enum_entries: &[] },
        SocketDef { name: "use_object_space", ui_name: "UseObjectSpace", direction: Direction::Property, kind: SocketKind::Boolean, default_expr: "false", link: "", enum_entries: &[] },
        SocketDef { name: "height", ui_name: "Height", direction: Direction::Input, kind: SocketKind::Float, default_expr: "1.0f", link: "", enum_entries: &[] },
        SocketDef { name: "sample_center", ui_name: "SampleCenter", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "sample_x", ui_name: "SampleX", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "sample_y", ui_name: "SampleY", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "normal", ui_name: "Normal", direction: Direction::Input, kind: SocketKind::Normal, default_expr: "zero_float3()", link: "SocketType::LINK_NORMAL", enum_entries: &[] },
        SocketDef { name: "strength", ui_name: "Strength", direction: Direction::Input, kind: SocketKind::Float, default_expr: "1.0f", link: "", enum_entries: &[] },
        SocketDef { name: "distance", ui_name: "Distance", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.1f", link: "", enum_entries: &[] },
        SocketDef { name: "filter_width", ui_name: "Filter Width", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.1f", link: "", enum_entries: &[] },
        SocketDef { name: "normal", ui_name: "Normal", direction: Direction::Output, kind: SocketKind::Normal, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "RGBCurvesNode", type_name: "rgb_curves", base_class: "CurvesNode", has_texture_mapping: false,
        methods: &["RGBCurvesNode", "constant_fold", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "curves", ui_name: "Curves", direction: Direction::Property, kind: SocketKind::ColorArray, default_expr: "array<packed_float3>()", link: "", enum_entries: &[] },
        SocketDef { name: "min_x", ui_name: "Min X", direction: Direction::Property, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "max_x", ui_name: "Max X", direction: Direction::Property, kind: SocketKind::Float, default_expr: "1.0f", link: "", enum_entries: &[] },
        SocketDef { name: "extrapolate", ui_name: "Extrapolate", direction: Direction::Property, kind: SocketKind::Boolean, default_expr: "true", link: "", enum_entries: &[] },
        SocketDef { name: "fac", ui_name: "Fac", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "value", ui_name: "Color", direction: Direction::Input, kind: SocketKind::Color, default_expr: "zero_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "value", ui_name: "Color", direction: Direction::Output, kind: SocketKind::Color, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "VectorCurvesNode", type_name: "vector_curves", base_class: "CurvesNode", has_texture_mapping: false,
        methods: &["VectorCurvesNode", "constant_fold", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "curves", ui_name: "Curves", direction: Direction::Property, kind: SocketKind::VectorArray, default_expr: "array<packed_float3>()", link: "", enum_entries: &[] },
        SocketDef { name: "min_x", ui_name: "Min X", direction: Direction::Property, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "max_x", ui_name: "Max X", direction: Direction::Property, kind: SocketKind::Float, default_expr: "1.0f", link: "", enum_entries: &[] },
        SocketDef { name: "extrapolate", ui_name: "Extrapolate", direction: Direction::Property, kind: SocketKind::Boolean, default_expr: "true", link: "", enum_entries: &[] },
        SocketDef { name: "fac", ui_name: "Fac", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "value", ui_name: "Vector", direction: Direction::Input, kind: SocketKind::Vector, default_expr: "zero_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "value", ui_name: "Vector", direction: Direction::Output, kind: SocketKind::Vector, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "FloatCurveNode", type_name: "float_curve", base_class: "ShaderNode", has_texture_mapping: false,
        methods: &["FloatCurveNode", "constant_fold", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "curve", ui_name: "Curve", direction: Direction::Property, kind: SocketKind::FloatArray, default_expr: "array<float>()", link: "", enum_entries: &[] },
        SocketDef { name: "min_x", ui_name: "Min X", direction: Direction::Property, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "max_x", ui_name: "Max X", direction: Direction::Property, kind: SocketKind::Float, default_expr: "1.0f", link: "", enum_entries: &[] },
        SocketDef { name: "extrapolate", ui_name: "Extrapolate", direction: Direction::Property, kind: SocketKind::Boolean, default_expr: "true", link: "", enum_entries: &[] },
        SocketDef { name: "fac", ui_name: "Factor", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "value", ui_name: "Value", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "value", ui_name: "Value", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "RGBRampNode", type_name: "rgb_ramp", base_class: "ShaderNode", has_texture_mapping: false,
        methods: &["RGBRampNode", "constant_fold", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "ramp", ui_name: "Ramp", direction: Direction::Property, kind: SocketKind::ColorArray, default_expr: "array<packed_float3>()", link: "", enum_entries: &[] },
        SocketDef { name: "ramp_alpha", ui_name: "Ramp Alpha", direction: Direction::Property, kind: SocketKind::FloatArray, default_expr: "array<float>()", link: "", enum_entries: &[] },
        SocketDef { name: "interpolate", ui_name: "Interpolate", direction: Direction::Property, kind: SocketKind::Boolean, default_expr: "true", link: "", enum_entries: &[] },
        SocketDef { name: "fac", ui_name: "Fac", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "color", ui_name: "Color", direction: Direction::Output, kind: SocketKind::Color, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "alpha", ui_name: "Alpha", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "SetNormalNode", type_name: "set_normal", base_class: "ShaderNode", has_texture_mapping: false,
        methods: &["SetNormalNode", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "direction", ui_name: "Direction", direction: Direction::Input, kind: SocketKind::Vector, default_expr: "zero_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "normal", ui_name: "Normal", direction: Direction::Output, kind: SocketKind::Normal, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "NormalMapNode", type_name: "normal_map", base_class: "ShaderNode", has_texture_mapping: false,
        methods: &["NormalMapNode", "attributes", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "space", ui_name: "Space", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "NODE_NORMAL_MAP_TANGENT", link: "", enum_entries: &[EnumEntry { name: "tangent", symbol: "NODE_NORMAL_MAP_TANGENT", value: 0 }, EnumEntry { name: "object", symbol: "NODE_NORMAL_MAP_OBJECT", value: 1 }, EnumEntry { name: "world", symbol: "NODE_NORMAL_MAP_WORLD", value: 2 }, EnumEntry { name: "blender_object", symbol: "NODE_NORMAL_MAP_BLENDER_OBJECT", value: 3 }, EnumEntry { name: "blender_world", symbol: "NODE_NORMAL_MAP_BLENDER_WORLD", value: 4 }] },
        SocketDef { name: "convention", ui_name: "Convention", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "NODE_NORMAL_MAP_CONVENTION_OPENGL", link: "", enum_entries: &[EnumEntry { name: "opengl", symbol: "NODE_NORMAL_MAP_CONVENTION_OPENGL", value: 0 }, EnumEntry { name: "directx", symbol: "NODE_NORMAL_MAP_CONVENTION_DIRECTX", value: 1 }] },
        SocketDef { name: "base", ui_name: "Base", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "NODE_NORMAL_MAP_BASE_ORIGINAL", link: "", enum_entries: &[EnumEntry { name: "original", symbol: "NODE_NORMAL_MAP_BASE_ORIGINAL", value: 0 }, EnumEntry { name: "displaced", symbol: "NODE_NORMAL_MAP_BASE_DISPLACED", value: 1 }] },
        SocketDef { name: "attribute", ui_name: "Attribute", direction: Direction::Property, kind: SocketKind::String, default_expr: "ustring()", link: "", enum_entries: &[] },
        SocketDef { name: "strength", ui_name: "Strength", direction: Direction::Input, kind: SocketKind::Float, default_expr: "1.0f", link: "", enum_entries: &[] },
        SocketDef { name: "color", ui_name: "Color", direction: Direction::Input, kind: SocketKind::Color, default_expr: "make_float3(0.5f, 0.5f, 1.0f)", link: "", enum_entries: &[] },
        SocketDef { name: "normal", ui_name: "Normal", direction: Direction::Output, kind: SocketKind::Normal, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "RadialTilingNode", type_name: "radial_tiling", base_class: "ShaderNode", has_texture_mapping: false,
        methods: &["RadialTilingNode", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "use_normalize", ui_name: "Normalize", direction: Direction::Property, kind: SocketKind::Boolean, default_expr: "false", link: "", enum_entries: &[] },
        SocketDef { name: "vector", ui_name: "Vector", direction: Direction::Input, kind: SocketKind::Point, default_expr: "zero_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "r_gon_sides", ui_name: "Sides", direction: Direction::Input, kind: SocketKind::Float, default_expr: "5.0f", link: "", enum_entries: &[] },
        SocketDef { name: "r_gon_roundness", ui_name: "Roundness", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "segment_coordinates", ui_name: "Segment Coordinates", direction: Direction::Output, kind: SocketKind::Point, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "segment_id", ui_name: "Segment ID", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "max_unit_parameter", ui_name: "Segment Width", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "x_axis_A_angle_bisector", ui_name: "Segment Rotation", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "TangentNode", type_name: "tangent", base_class: "ShaderNode", has_texture_mapping: false,
        methods: &["TangentNode", "attributes", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "direction_type", ui_name: "Direction Type", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "NODE_TANGENT_RADIAL", link: "", enum_entries: &[EnumEntry { name: "radial", symbol: "NODE_TANGENT_RADIAL", value: 0 }, EnumEntry { name: "uv_map", symbol: "NODE_TANGENT_UVMAP", value: 1 }] },
        SocketDef { name: "axis", ui_name: "Axis", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "NODE_TANGENT_AXIS_X", link: "", enum_entries: &[EnumEntry { name: "x", symbol: "NODE_TANGENT_AXIS_X", value: 0 }, EnumEntry { name: "y", symbol: "NODE_TANGENT_AXIS_Y", value: 1 }, EnumEntry { name: "z", symbol: "NODE_TANGENT_AXIS_Z", value: 2 }] },
        SocketDef { name: "attribute", ui_name: "Attribute", direction: Direction::Property, kind: SocketKind::String, default_expr: "ustring()", link: "", enum_entries: &[] },
        SocketDef { name: "tangent", ui_name: "Tangent", direction: Direction::Output, kind: SocketKind::Normal, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "BevelNode", type_name: "bevel", base_class: "ShaderNode", has_texture_mapping: false,
        methods: &["BevelNode", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "samples", ui_name: "Samples", direction: Direction::Property, kind: SocketKind::Int, default_expr: "4", link: "", enum_entries: &[] },
        SocketDef { name: "radius", ui_name: "Radius", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.05f", link: "", enum_entries: &[] },
        SocketDef { name: "normal", ui_name: "Normal", direction: Direction::Input, kind: SocketKind::Normal, default_expr: "zero_float3()", link: "SocketType::LINK_NORMAL", enum_entries: &[] },
        SocketDef { name: "bevel", ui_name: "Normal", direction: Direction::Output, kind: SocketKind::Normal, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "DisplacementNode", type_name: "displacement", base_class: "ShaderNode", has_texture_mapping: false,
        methods: &["DisplacementNode", "constant_fold", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "space", ui_name: "Space", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "NODE_NORMAL_MAP_OBJECT", link: "", enum_entries: &[EnumEntry { name: "object", symbol: "NODE_NORMAL_MAP_OBJECT", value: 1 }, EnumEntry { name: "world", symbol: "NODE_NORMAL_MAP_WORLD", value: 2 }] },
        SocketDef { name: "height", ui_name: "Height", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "midlevel", ui_name: "Midlevel", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.5f", link: "", enum_entries: &[] },
        SocketDef { name: "scale", ui_name: "Scale", direction: Direction::Input, kind: SocketKind::Float, default_expr: "1.0f", link: "", enum_entries: &[] },
        SocketDef { name: "normal", ui_name: "Normal", direction: Direction::Input, kind: SocketKind::Normal, default_expr: "zero_float3()", link: "SocketType::LINK_NORMAL", enum_entries: &[] },
        SocketDef { name: "displacement", ui_name: "Displacement", direction: Direction::Output, kind: SocketKind::Vector, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "VectorDisplacementNode", type_name: "vector_displacement", base_class: "ShaderNode", has_texture_mapping: false,
        methods: &["VectorDisplacementNode", "constant_fold", "attributes", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "space", ui_name: "Space", direction: Direction::Property, kind: SocketKind::Enum, default_expr: "NODE_NORMAL_MAP_TANGENT", link: "", enum_entries: &[EnumEntry { name: "tangent", symbol: "NODE_NORMAL_MAP_TANGENT", value: 0 }, EnumEntry { name: "object", symbol: "NODE_NORMAL_MAP_OBJECT", value: 1 }, EnumEntry { name: "world", symbol: "NODE_NORMAL_MAP_WORLD", value: 2 }] },
        SocketDef { name: "attribute", ui_name: "Attribute", direction: Direction::Property, kind: SocketKind::String, default_expr: "ustring()", link: "", enum_entries: &[] },
        SocketDef { name: "vector", ui_name: "Vector", direction: Direction::Input, kind: SocketKind::Color, default_expr: "zero_float3()", link: "", enum_entries: &[] },
        SocketDef { name: "midlevel", ui_name: "Midlevel", direction: Direction::Input, kind: SocketKind::Float, default_expr: "0.0f", link: "", enum_entries: &[] },
        SocketDef { name: "scale", ui_name: "Scale", direction: Direction::Input, kind: SocketKind::Float, default_expr: "1.0f", link: "", enum_entries: &[] },
        SocketDef { name: "displacement", ui_name: "Displacement", direction: Direction::Output, kind: SocketKind::Vector, default_expr: "", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "RaycastNode", type_name: "raycast", base_class: "ShaderNode", has_texture_mapping: false,
        methods: &["RaycastNode", "global_attributes", "add_output_attribute_socket", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "position", ui_name: "Position", direction: Direction::Input, kind: SocketKind::Point, default_expr: "zero_float3()", link: "SocketType::LINK_POSITION", enum_entries: &[] },
        SocketDef { name: "direction", ui_name: "Direction", direction: Direction::Input, kind: SocketKind::Normal, default_expr: "zero_float3()", link: "SocketType::LINK_NORMAL", enum_entries: &[] },
        SocketDef { name: "length", ui_name: "Length", direction: Direction::Input, kind: SocketKind::Float, default_expr: "1.0f", link: "", enum_entries: &[] },
        SocketDef { name: "is_hit", ui_name: "Is Hit", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "is_self_hit", ui_name: "Self Hit", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "hit_distance", ui_name: "Hit Distance", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "hit_position", ui_name: "Hit Position", direction: Direction::Output, kind: SocketKind::Point, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "hit_normal", ui_name: "Hit Normal", direction: Direction::Output, kind: SocketKind::Normal, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "only_local", ui_name: "Only Local", direction: Direction::Property, kind: SocketKind::Boolean, default_expr: "false", link: "", enum_entries: &[] },
        ] },
    NodeDef { class_name: "SceneTimeNode", type_name: "scene_time", base_class: "ShaderNode", has_texture_mapping: false,
        methods: &["SceneTimeNode", "compile_svm", "compile_osl"],
        sockets: &[
        SocketDef { name: "seconds", ui_name: "Seconds", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        SocketDef { name: "frame", ui_name: "Frame", direction: Direction::Output, kind: SocketKind::Float, default_expr: "", link: "", enum_entries: &[] },
        ] },
];

pub fn node_def(type_name: &str) -> Option<&'static NodeDef> {
    NODE_DEFS.iter().find(|n| n.type_name == type_name)
}
pub fn node_def_by_class(class_name: &str) -> Option<&'static NodeDef> {
    NODE_DEFS.iter().find(|n| n.class_name == class_name)
}

/// Convert node type names are generated for every ordered pair of the
/// eight convertible socket kinds (upstream registers all 64, including
/// same-kind proxies).
pub const CONVERT_KINDS: &[SocketKind] = &[
    SocketKind::Float, SocketKind::Int, SocketKind::Color, SocketKind::Vector,
    SocketKind::Point, SocketKind::Normal, SocketKind::String, SocketKind::Closure,
];
pub fn convert_type_name(from: SocketKind, to: SocketKind) -> String {
    format!("convert_{}_to_{}", from.type_name(), to.type_name())
}
/// Conversion opcode selection mirroring ConvertNode::convert_type.
/// Returns "none" for float3-to-float3 and other no-op pairs.
pub fn convert_opcode(from: SocketKind, to: SocketKind) -> &'static str {
    match (from, to) {
        (SocketKind::Float, SocketKind::Int) => "NODE_CONVERT_FI",
        (SocketKind::Float, k) if k.is_float3() => "NODE_CONVERT_FV",
        (SocketKind::Int, SocketKind::Float) => "NODE_CONVERT_IF",
        (SocketKind::Int, k) if k.is_float3() => "NODE_CONVERT_IV",
        (SocketKind::Color, SocketKind::Float) => "NODE_CONVERT_CF",
        (k, SocketKind::Float) if k.is_float3() => "NODE_CONVERT_VF",
        (SocketKind::Color, SocketKind::Int) => "NODE_CONVERT_CI",
        (k, SocketKind::Int) if k.is_float3() => "NODE_CONVERT_VI",
        _ => "NODE_CONVERT_NONE",
    }
}

/// OSL nodes have dynamically added sockets; this record is the stand-in.
#[derive(Clone, Debug, Default)]
pub struct OslNodeRecord {
    pub filepath: String,
    pub bytecode_hash: String,
    pub has_emission: bool,
    pub inputs: Vec<(String, SocketKind)>,
    pub outputs: Vec<(String, SocketKind)>,
}
impl OslNodeRecord {
    pub fn add_input(&mut self, name: &str, kind: SocketKind) {
        self.inputs.push((name.to_string(), kind));
    }
    pub fn add_output(&mut self, name: &str, kind: SocketKind) {
        self.outputs.push((name.to_string(), kind));
    }
}

/// Runtime socket value in a graph record.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Float(f32), Int(i64), Bool(bool), Float3(Float3), Text(String),
    Enum(i64), Closure, FloatArray(Vec<f32>), IntArray(Vec<i64>),
    ColorArray(Vec<Float3>), None,
}
impl Value {
    pub fn as_float(&self) -> Option<f32> {
        match self { Value::Float(v) => Some(*v), Value::Int(v) => Some(*v as f32),
                     Value::Bool(v) => Some(if *v { 1.0 } else { 0.0 }), _ => None }
    }
    pub fn as_float3(&self) -> Option<Float3> {
        match self { Value::Float3(v) => Some(*v),
                     Value::Float(v) => Some(Float3::splat(*v)), _ => None }
    }
}

/// Interpret the common upstream default expressions.
pub fn parse_default(expr: &str) -> Value {
    let e = expr.trim();
    match e {
        "" => Value::None,
        "true" => Value::Bool(true),
        "false" => Value::Bool(false),
        "zero_float3()" => Value::Float3(Float3::ZERO),
        "one_float3()" => Value::Float3(Float3::ONE),
        "IMAGE_MISSING_RGB" => Value::Float3(IMAGE_MISSING_RGB),
        "ustring()" => Value::Text(String::new()),
        "u_colorspace_auto" => Value::Text("auto".to_string()),
        "u_colorspace_scene_linear" => Value::Text("scene_linear".to_string()),
        "array<int>()" => Value::IntArray(Vec::new()),
        _ => {
            if let Some(inner) = e.strip_prefix("make_float3(").and_then(|s| s.strip_suffix(')')) {
                let parts: Vec<f32> = inner.split(',')
                    .map(|p| parse_float_token(p.trim())).collect();
                if parts.len() == 3 {
                    return Value::Float3(Float3::new(parts[0], parts[1], parts[2]));
                }
            }
            if let Ok(v) = e.trim_end_matches('f').parse::<f32>() {
                if e.contains('.') || e.ends_with('f') { return Value::Float(v); }
                return Value::Int(v as i64);
            }
            if e.starts_with('"') { return Value::Text(e.trim_matches('"').to_string()); }
            // Enum symbols and named constants stay symbolic.
            Value::Text(e.to_string())
        }
    }
}
fn parse_float_token(t: &str) -> f32 {
    match t {
        "FLT_MAX" => f32::MAX, "-FLT_MAX" => f32::MIN,
        "M_PI_F" => std::f32::consts::PI, "M_SQRT2_F" => std::f32::consts::SQRT_2,
        _ => t.trim_end_matches('f').parse::<f32>().unwrap_or(0.0),
    }
}

/// Stand-in graph node instance.
#[derive(Clone, Debug, Default)]
pub struct NodeInstance {
    pub type_name: String,
    pub values: Vec<(String, Value)>,
}
impl NodeInstance {
    pub fn new(type_name: &str) -> Self {
        Self { type_name: type_name.to_string(), values: Vec::new() }
    }
    pub fn set(&mut self, socket: &str, value: Value) -> &mut Self {
        if let Some(slot) = self.values.iter_mut().find(|(n, _)| n == socket) {
            slot.1 = value;
        } else { self.values.push((socket.to_string(), value)); }
        self
    }
    pub fn get(&self, socket: &str) -> Option<&Value> {
        self.values.iter().find(|(n, _)| n == socket).map(|(_, v)| v)
    }
    /// Effective value: explicit value, else the definition default.
    pub fn effective(&self, socket: &str) -> Value {
        if let Some(v) = self.get(socket) { return v.clone(); }
        match node_def(&self.type_name).and_then(|d| d.socket(socket)) {
            Some(def) => parse_default(def.default_expr),
            None => Value::None,
        }
    }
    pub fn float(&self, socket: &str) -> f32 {
        self.effective(socket).as_float().unwrap_or(0.0)
    }
    pub fn float3(&self, socket: &str) -> Float3 {
        self.effective(socket).as_float3().unwrap_or(Float3::ZERO)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Link {
    pub from_node: usize, pub from_socket: &'static str,
    pub to_node: usize, pub to_socket: &'static str,
}

#[derive(Clone, Debug, Default)]
pub struct ShaderGraphRecord {
    pub nodes: Vec<NodeInstance>,
    pub links: Vec<Link>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GraphError {
    UnknownNodeType(String),
    UnknownSocket { node: usize, socket: String },
    DirectionMismatch { node: usize, socket: String },
    KindMismatch { from: SocketKind, to: SocketKind },
    Cycle,
    IndexOutOfRange(usize),
}

/// Validate node types, socket existence/direction, and link kind
/// compatibility. Float/int to float3 and float3 to float/int are
/// auto-convertible upstream, so they are accepted here.
pub fn validate_graph(graph: &ShaderGraphRecord) -> Result<(), GraphError> {
    for node in &graph.nodes {
        if node_def(&node.type_name).is_none()
            && !node.type_name.starts_with("convert_")
            && node.type_name != "osl" {
            return Err(GraphError::UnknownNodeType(node.type_name.clone()));
        }
    }
    for link in &graph.links {
        let from = graph.nodes.get(link.from_node)
            .ok_or(GraphError::IndexOutOfRange(link.from_node))?;
        let to = graph.nodes.get(link.to_node)
            .ok_or(GraphError::IndexOutOfRange(link.to_node))?;
        let (Some(fd), Some(td)) = (node_def(&from.type_name), node_def(&to.type_name))
        else { continue };
        let fs = fd.socket(link.from_socket).ok_or_else(|| GraphError::UnknownSocket {
            node: link.from_node, socket: link.from_socket.to_string() })?;
        let ts = td.socket(link.to_socket).ok_or_else(|| GraphError::UnknownSocket {
            node: link.to_node, socket: link.to_socket.to_string() })?;
        if fs.direction != Direction::Output {
            return Err(GraphError::DirectionMismatch {
                node: link.from_node, socket: link.from_socket.to_string() });
        }
        if ts.direction != Direction::Input {
            return Err(GraphError::DirectionMismatch {
                node: link.to_node, socket: link.to_socket.to_string() });
        }
        let ok = fs.kind == ts.kind
            || (matches!(fs.kind, SocketKind::Float | SocketKind::Int) && ts.kind.is_float3())
            || (fs.kind.is_float3() && matches!(ts.kind, SocketKind::Float | SocketKind::Int))
            || (fs.kind.is_float3() && ts.kind.is_float3());
        if !ok {
            return Err(GraphError::KindMismatch { from: fs.kind, to: ts.kind });
        }
    }
    Ok(())
}

/// One lowered compile op for a node instance.
#[derive(Clone, Debug, PartialEq)]
pub struct LoweredOp {
    pub node_index: usize,
    pub type_name: String,
    pub class_name: &'static str,
    pub has_svm_compile: bool,
    pub has_osl_compile: bool,
    pub texture_mapping_applied: bool,
    pub attribute_requests: Vec<String>,
}

/// Attribute names a node instance requests, derived from its type and
/// name-bearing sockets (attribute / uvmap / vertex color / tangent /
/// normal map / principled volume attribute sockets).
pub fn attribute_requests(node: &NodeInstance) -> Vec<String> {
    let mut out = Vec::new();
    let text = |n: &NodeInstance, s: &str| match n.effective(s) {
        Value::Text(t) if !t.is_empty() => Some(t), _ => None };
    match node.type_name.as_str() {
        "attribute" => { if let Some(t) = text(node, "attribute") { out.push(t); } }
        "uvmap" => { if let Some(t) = text(node, "attribute") { out.push(t); } }
        "vertex_color" => { if let Some(t) = text(node, "layer_name") { out.push(t); } }
        "tangent" | "normal_map" => {
            if let Some(t) = text(node, "attribute") { out.push(t); } }
        "principled_volume" => {
            for s in ["density_attribute", "color_attribute", "temperature_attribute"] {
                if let Some(t) = text(node, s) { out.push(t); }
            }
        }
        "image_texture" | "environment_texture" => out.push("uv".to_string()),
        _ => {}
    }
    out
}

/// Lower a graph to compile ops in dependency (topological) order.
/// Texture mapping is marked applied only when it is not identity.
pub fn lower_graph(graph: &ShaderGraphRecord) -> Result<Vec<LoweredOp>, GraphError> {
    validate_graph(graph)?;
    let n = graph.nodes.len();
    let mut indeg = vec![0usize; n];
    let mut edges: Vec<Vec<usize>> = vec![Vec::new(); n];
    for link in &graph.links {
        edges[link.from_node].push(link.to_node);
        indeg[link.to_node] += 1;
    }
    let mut ready: Vec<usize> = (0..n).filter(|&i| indeg[i] == 0).collect();
    let mut order = Vec::with_capacity(n);
    while let Some(i) = ready.pop() {
        order.push(i);
        for &j in &edges[i] {
            indeg[j] -= 1;
            if indeg[j] == 0 { ready.push(j); }
        }
    }
    if order.len() != n { return Err(GraphError::Cycle); }
    let mut ops = Vec::with_capacity(n);
    for i in order {
        let node = &graph.nodes[i];
        let def = node_def(&node.type_name);
        let mapping_applied = def.map(|d| d.has_texture_mapping).unwrap_or(false)
            && !texture_mapping_is_identity(node);
        ops.push(LoweredOp {
            node_index: i,
            type_name: node.type_name.clone(),
            class_name: def.map(|d| d.class_name).unwrap_or(""),
            has_svm_compile: def.map(|d| d.has_method("compile_svm")).unwrap_or(false),
            has_osl_compile: def.map(|d| d.has_method("compile_osl")).unwrap_or(false),
            texture_mapping_applied: mapping_applied,
            attribute_requests: attribute_requests(node),
        });
    }
    Ok(ops)
}

fn texture_mapping_is_identity(node: &NodeInstance) -> bool {
    node.float3("tex_mapping.translation") == Float3::ZERO
        && node.float3("tex_mapping.rotation") == Float3::ZERO
        && node.float3("tex_mapping.scale") == Float3::ONE
        && !matches!(node.effective("tex_mapping.use_minmax"), Value::Bool(true))
}

/// Row-major 4x4 matrix helpers for texture mapping transforms.
pub type Mat4 = [[f32; 4]; 4];
pub fn mat_identity() -> Mat4 {
    [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]]
}
pub fn mat_mul(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut out = [[0.0f32; 4]; 4];
    for i in 0..4 { for j in 0..4 { for k in 0..4 { out[i][j] += a[i][k] * b[k][j]; } } }
    out
}
pub fn mat_scale(s: Float3) -> Mat4 {
    [[s.x,0.0,0.0,0.0],[0.0,s.y,0.0,0.0],[0.0,0.0,s.z,0.0],[0.0,0.0,0.0,1.0]]
}
pub fn mat_translate(t: Float3) -> Mat4 {
    [[1.0,0.0,0.0,t.x],[0.0,1.0,0.0,t.y],[0.0,0.0,1.0,t.z],[0.0,0.0,0.0,1.0]]
}
/// Euler XYZ rotation matrix.
pub fn mat_euler(r: Float3) -> Mat4 {
    let (sx, cx) = r.x.sin_cos(); let (sy, cy) = r.y.sin_cos(); let (sz, cz) = r.z.sin_cos();
    let rx = [[1.0,0.0,0.0,0.0],[0.0,cx,-sx,0.0],[0.0,sx,cx,0.0],[0.0,0.0,0.0,1.0]];
    let ry = [[cy,0.0,sy,0.0],[0.0,1.0,0.0,0.0],[-sy,0.0,cy,0.0],[0.0,0.0,0.0,1.0]];
    let rz = [[cz,-sz,0.0,0.0],[sz,cz,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]];
    mat_mul(&rz, &mat_mul(&ry, &rx))
}
pub fn mat_inverse(m: &Mat4) -> Mat4 {
    // General 4x4 inverse via Gauss-Jordan with partial pivoting.
    let mut a = *m;
    let mut inv = mat_identity();
    for col in 0..4 {
        let mut pivot = col;
        for row in col+1..4 {
            if a[row][col].abs() > a[pivot][col].abs() { pivot = row; }
        }
        if a[pivot][col].abs() < 1e-12 { continue; }
        a.swap(col, pivot); inv.swap(col, pivot);
        let d = a[col][col];
        for j in 0..4 { a[col][j] /= d; inv[col][j] /= d; }
        for row in 0..4 {
            if row != col && a[row][col] != 0.0 {
                let f = a[row][col];
                for j in 0..4 { a[row][j] -= f * a[col][j]; inv[row][j] -= f * inv[col][j]; }
            }
        }
    }
    inv
}
pub fn mat_transposed_inverse(m: &Mat4) -> Mat4 {
    let inv = mat_inverse(m);
    let mut out = mat_identity();
    for i in 0..4 { for j in 0..4 { out[i][j] = inv[j][i]; } }
    out
}

/// Texture mapping parameters read from a node instance.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextureMappingParams {
    pub translation: Float3, pub rotation: Float3, pub scale: Float3,
    pub min: Float3, pub max: Float3, pub use_minmax: bool,
    pub ty: i64, pub x_mapping: i64, pub y_mapping: i64, pub z_mapping: i64,
}
impl Default for TextureMappingParams {
    fn default() -> Self {
        Self { translation: Float3::ZERO, rotation: Float3::ZERO, scale: Float3::ONE,
               min: Float3::splat(f32::MIN), max: Float3::splat(f32::MAX),
               use_minmax: false, ty: 1, x_mapping: 1, y_mapping: 2, z_mapping: 3 }
    }
}
impl TextureMappingParams {
    pub fn skip(&self) -> bool {
        self.translation == Float3::ZERO && self.rotation == Float3::ZERO
            && self.scale == Float3::ONE
            && self.x_mapping == 1 && self.y_mapping == 2 && self.z_mapping == 3
            && !self.use_minmax
    }
    /// Mapping matrix following the upstream mode rules: texture mode
    /// inverts, vector mode drops translation, normal mode uses the
    /// transposed inverse, axis remap is applied last.
    pub fn compute_transform(&self) -> Mat4 {
        let mut mmat = mat_scale(Float3::ZERO);
        for (row, axis) in [self.x_mapping, self.y_mapping, self.z_mapping].iter().enumerate() {
            if *axis != 0 { mmat[row][(*axis - 1) as usize] = 1.0; }
        }
        mmat[3][3] = 1.0;
        let mut scale = self.scale;
        if self.ty == 1 || self.ty == 3 {
            let clamp = |v: f32| if v.abs() < 1e-5 { v.signum() * 1e-5 } else { v };
            scale = Float3::new(clamp(scale.x), clamp(scale.y), clamp(scale.z));
        }
        let smat = mat_scale(scale);
        let rmat = mat_euler(self.rotation);
        let tmat = mat_translate(self.translation);
        let mat = match self.ty {
            1 => mat_inverse(&mat_mul(&tmat, &mat_mul(&rmat, &smat))),
            0 => mat_mul(&tmat, &mat_mul(&rmat, &smat)),
            2 => mat_mul(&rmat, &smat),
            _ => mat_transposed_inverse(&mat_mul(&rmat, &smat)),
        };
        mat_mul(&mat, &mmat)
    }
}

/// Image parameters extracted from an image/environment texture node.
#[derive(Clone, Debug, PartialEq)]
pub struct ImageParamsRecord {
    pub filename: String, pub colorspace: String, pub alpha_type: String,
    pub interpolation: String, pub extension: String, pub projection: String,
    pub animated: bool,
}
pub fn image_params(node: &NodeInstance) -> ImageParamsRecord {
    let text = |s: &str| match node.effective(s) {
        Value::Text(t) => t, _ => String::new() };
    ImageParamsRecord {
        filename: text("filename"), colorspace: text("colorspace"),
        alpha_type: text("alpha_type"), interpolation: text("interpolation"),
        extension: text("extension"), projection: text("projection"),
        animated: matches!(node.effective("animated"), Value::Bool(true)),
    }
}

/// True for node types whose output is a surface/volume closure.
pub fn is_closure_node(type_name: &str) -> bool {
    match node_def(type_name) {
        Some(def) => def.sockets.iter().any(|s| {
            s.direction == Direction::Output && s.kind == SocketKind::Closure }),
        None => false,
    }
}

/// Constant-fold a pure node whose inputs are all constant values.
/// Covers the arithmetic/color subset; returns None for nodes that
/// need scene state (textures, closures, geometry, lights).
pub fn constant_fold(node: &NodeInstance) -> Option<Value> {
    let f = |s: &str| node.float(s);
    let v = |s: &str| node.float3(s);
    let clamp01 = |x: f32| x.clamp(0.0, 1.0);
    match node.type_name.as_str() {
        "value" => Some(Value::Float(f("value"))),
        "color" => Some(Value::Float3(v("value"))),
        "rgb_to_bw" => {
            let c = v("color");
            Some(Value::Float(0.2126 * c.x + 0.7152 * c.y + 0.0722 * c.z))
        }
        "invert" => {
            let fac = clamp01(f("fac")); let c = v("color");
            Some(Value::Float3(c.map(|x| x * (1.0 - fac) + (1.0 - x) * fac)))
        }
        "gamma" => {
            let g = f("gamma"); let c = v("color");
            Some(Value::Float3(c.map(|x| x.max(0.0).powf(g))))
        }
        "brightness_contrast" => {
            let (b, k) = (f("bright"), f("contrast")); let c = v("color");
            Some(Value::Float3(c.map(|x| {
                let y = if b < 0.0 { x * (1.0 + b) } else { x + (1.0 - x) * b };
                if k < 0.0 { y * (1.0 + k) + 0.5 * (-k) } else { 0.5 + (y - 0.5) * (1.0 + k) }
            })))
        }
        "clamp" => {
            let (x, lo, hi) = (f("value"), f("min"), f("max"));
            Some(Value::Float(x.clamp(lo.min(hi), lo.max(hi))))
        }
        "map_range" => {
            let (x, a, b, c, d) = (f("value"), f("from_min"), f("from_max"),
                                    f("to_min"), f("to_max"));
            if (b - a).abs() < f32::EPSILON { return Some(Value::Float(c)); }
            let t = (x - a) / (b - a);
            let t = if matches!(node.effective("clamp"), Value::Bool(true)) {
                clamp01(t) } else { t };
            Some(Value::Float(c + t * (d - c)))
        }
        "combine_xyz" => Some(Value::Float3(Float3::new(f("x"), f("y"), f("z")))),
        "combine_color" => Some(Value::Float3(Float3::new(f("r"), f("g"), f("b")))),
        "mix_float" => {
            let fac = clamp01(f("fac"));
            Some(Value::Float(f("a") * (1.0 - fac) + f("b") * fac))
        }
        "mix_vector" | "mix_color" => {
            let fac = clamp01(f("fac"));
            Some(Value::Float3(v("a") * (1.0 - fac) + v("b") * fac))
        }
        "math" => {
            let (a, b) = (f("value1"), f("value2"));
            let op = match node.effective("math_type") {
                Value::Text(t) => t, _ => String::new() };
            let r = match op.as_str() {
                "NODE_MATH_ADD" | "add" => a + b,
                "NODE_MATH_SUBTRACT" | "subtract" => a - b,
                "NODE_MATH_MULTIPLY" | "multiply" => a * b,
                "NODE_MATH_DIVIDE" | "divide" => if b == 0.0 { 0.0 } else { a / b },
                "NODE_MATH_POWER" | "power" => a.powf(b),
                "NODE_MATH_MINIMUM" | "minimum" => a.min(b),
                "NODE_MATH_MAXIMUM" | "maximum" => a.max(b),
                "NODE_MATH_ABSOLUTE" | "absolute" => a.abs(),
                "NODE_MATH_SQRT" | "sqrt" => a.max(0.0).sqrt(),
                _ => return None,
            };
            let r = if matches!(node.effective("use_clamp"), Value::Bool(true)) {
                clamp01(r) } else { r };
            Some(Value::Float(r))
        }
        "vector_math" => {
            let (a, b) = (v("vector1"), v("vector2"));
            let op = match node.effective("math_type") {
                Value::Text(t) => t, _ => String::new() };
            match op.as_str() {
                "NODE_VECTOR_MATH_ADD" | "add" => Some(Value::Float3(a + b)),
                "NODE_VECTOR_MATH_SUBTRACT" | "subtract" => Some(Value::Float3(a - b)),
                "NODE_VECTOR_MATH_SCALE" | "scale" => Some(Value::Float3(a * f("scale"))),
                "NODE_VECTOR_MATH_LENGTH" | "length" =>
                    Some(Value::Float((a.x*a.x + a.y*a.y + a.z*a.z).sqrt())),
                "NODE_VECTOR_MATH_DOT_PRODUCT" | "dot_product" =>
                    Some(Value::Float(a.x*b.x + a.y*b.y + a.z*b.z)),
                "NODE_VECTOR_MATH_NORMALIZE" | "normalize" => {
                    let l = (a.x*a.x + a.y*a.y + a.z*a.z).sqrt();
                    Some(Value::Float3(if l > 0.0 { a * (1.0 / l) } else { a }))
                }
                _ => None,
            }
        }
        "wavelength" => Some(Value::Float3(wavelength_to_rgb(f("wavelength")))),
        "blackbody" => Some(Value::Float3(blackbody_to_rgb(f("temperature")))),
        _ => None,
    }
}

/// Approximate visible-spectrum color for a wavelength in nanometers.
pub fn wavelength_to_rgb(nm: f32) -> Float3 {
    let (r, g, b) = if nm < 440.0 { ((440.0 - nm) / 60.0, 0.0, 1.0) }
        else if nm < 490.0 { (0.0, (nm - 440.0) / 50.0, 1.0) }
        else if nm < 510.0 { (0.0, 1.0, (510.0 - nm) / 20.0) }
        else if nm < 580.0 { ((nm - 510.0) / 70.0, 1.0, 0.0) }
        else if nm < 645.0 { (1.0, (645.0 - nm) / 65.0, 0.0) }
        else { (1.0, 0.0, 0.0) };
    Float3::new(r.clamp(0.0, 1.0), g.clamp(0.0, 1.0), b.clamp(0.0, 1.0))
}

/// Rough blackbody color ramp by temperature in kelvin.
pub fn blackbody_to_rgb(kelvin: f32) -> Float3 {
    let t = (kelvin / 100.0).clamp(10.0, 400.0);
    let r = if t <= 66.0 { 255.0 } else { 329.698727446 * (t - 60.0).powf(-0.1332047592) };
    let g = if t <= 66.0 { 99.4708025861 * t.ln() - 161.1195681661 }
            else { 288.1221695283 * (t - 60.0).powf(-0.0755148492) };
    let b = if t >= 66.0 { 255.0 }
            else if t <= 19.0 { 0.0 }
            else { 138.5177312231 * (t - 10.0).ln() - 305.0447927307 };
    Float3::new((r / 255.0).clamp(0.0, 1.0), (g / 255.0).clamp(0.0, 1.0),
                (b / 255.0).clamp(0.0, 1.0))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn node_surface_complete() {
        assert_eq!(NODE_DEFS.len(), 101);
        assert!(node_def("principled_bsdf").is_some());
        assert!(node_def("open_pbr_bsdf").is_some());
        assert!(node_def("scene_time").is_some());
        let img = node_def("image_texture").unwrap();
        assert!(img.has_texture_mapping);
        assert!(img.socket("tex_mapping.scale").is_some());
        let alpha = img.socket("alpha_type").unwrap();
        assert_eq!(alpha.enum_value("auto"), Some(4));
        assert!(is_closure_node("diffuse_bsdf"));
        assert!(!is_closure_node("math"));
    }
    #[test]
    fn defaults_parse() {
        assert_eq!(parse_default("zero_float3()"), Value::Float3(Float3::ZERO));
        assert_eq!(parse_default("1.0f"), Value::Float(1.0));
        assert_eq!(parse_default("IMAGE_MISSING_RGB"), Value::Float3(IMAGE_MISSING_RGB));
    }
    #[test]
    fn lowering_orders_dependencies() {
        let mut g = ShaderGraphRecord::default();
        g.nodes.push(NodeInstance::new("value"));
        g.nodes.push(NodeInstance::new("math"));
        g.links.push(Link { from_node: 0, from_socket: "value",
                            to_node: 1, to_socket: "value1" });
        let ops = lower_graph(&g).unwrap();
        assert_eq!(ops[0].type_name, "value");
        assert_eq!(ops[1].type_name, "math");
    }
    #[test]
    fn fold_and_convert() {
        let mut n = NodeInstance::new("rgb_to_bw");
        n.set("color", Value::Float3(Float3::ONE));
        match constant_fold(&n) {
            Some(Value::Float(v)) => assert!((v - 1.0).abs() < 1e-6),
            other => panic!("unexpected fold result: {:?}", other),
        }
        assert_eq!(convert_opcode(SocketKind::Color, SocketKind::Float), "NODE_CONVERT_CF");
        assert_eq!(convert_type_name(SocketKind::Float, SocketKind::Color),
                   "convert_float_to_color");
    }
    #[test]
    fn mapping_identity_transform() {
        let p = TextureMappingParams::default();
        assert!(p.skip());
        assert_eq!(p.compute_transform(), mat_identity());
    }
}
