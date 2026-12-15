// RNA definitions for the RNA meta-types themselves.
//
// Struct/Property/Function/EnumPropertyItem/BlenderRNA metadata and enum
// tables are tabulated below; accessor logic, inheritance property and
// function iteration, and library-override diff/store/apply are
// implemented over local models.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_rna.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: usize = 3981;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: real PointerRNA/IDProperty storage, context-driven dynamic enum item generation, recursive override matching over live data, translation lookup and Python registration are host responsibilities; meta-type accessors, inheritance iteration and override diff/store/apply run over local models";

/// One entry of an RNA enum item table.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EnumItem {
    /// Numeric value from the DNA/RNA enum (None only for separator rows).
    pub value: Option<i32>,
    /// C expression the value came from, kept for traceability.
    pub value_expr: &'static str,
    pub identifier: &'static str,
    pub icon: &'static str,
    pub name: &'static str,
    pub description: &'static str,
}

/// RNA property (or function parameter) definition metadata.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PropDef {
    pub identifier: &'static str,
    /// Builder kind: bool, int, float, string, enum, pointer, collection, *_array.
    pub kind: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    /// DNA field name, empty when the property is purely computed.
    pub sdna: &'static str,
    /// DNA flag/bit expression for boolean properties, empty otherwise.
    pub sdna_flag: &'static str,
    pub subtype: &'static str,
    /// Array dimensions as written upstream, empty for scalars.
    pub array_dims: &'static str,
    pub range: Option<(f64, f64)>,
    pub range_raw: &'static str,
    pub soft_range: Option<(f64, f64)>,
    pub soft_range_raw: &'static str,
    pub default_raw: &'static str,
    pub step: &'static str,
    pub precision: &'static str,
    pub maxlength: &'static str,
    /// Remaining builder modifiers, e.g. "editable(false)", "never_null",
    /// "function_output", "lib_overridable_define".
    pub flags: &'static [&'static str],
    /// Positional get/set/length/lookup callback names ("" = none).
    pub funcs: &'static [&'static str],
    /// Update callback arguments as written upstream.
    pub update: &'static str,
    /// Enum item table name for enum properties.
    pub enum_items: &'static str,
    pub struct_type: &'static str,
    pub translation_context: &'static str,
    pub icon: &'static str,
}

/// RNA function definition on a struct.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FuncDef {
    pub identifier: &'static str,
    pub call: &'static str,
    pub description: &'static str,
    pub flags: &'static [&'static str],
    pub params: &'static [PropDef],
}

/// RNA struct definition.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StructDef {
    pub name: &'static str,
    pub base: Option<&'static str>,
    pub label: &'static str,
    pub description: &'static str,
    pub sdna: &'static str,
    pub icon: &'static str,
    pub refine_func: &'static str,
    pub path_func: &'static str,
    pub flags: &'static [&'static str],
    /// Shared definition helpers applied to this struct, with arguments.
    pub common: &'static [&'static str],
    pub properties: &'static [PropDef],
    pub functions: &'static [FuncDef],
}

/// Look a struct definition up by RNA name.
pub fn struct_def(name: &str) -> Option<&'static StructDef> {
    STRUCTS.iter().find(|s| s.name == name)
}

/// Look a property definition up on a struct by identifier.
pub fn property_def(struct_name: &str, identifier: &str) -> Option<&'static PropDef> {
    struct_def(struct_name)?.properties.iter().find(|p| p.identifier == identifier)
}

/// Clamp `value` into a property hard range when one is defined.
pub fn clamp_to_range(prop: &PropDef, value: f64) -> f64 {
    match prop.range {
        Some((lo, hi)) => value.clamp(lo, hi),
        None => value,
    }
}

/// Find an enum item by identifier in a table.
pub fn enum_item<'a>(items: &'a [EnumItem], identifier: &str) -> Option<&'a EnumItem> {
    items.iter().find(|i| i.identifier == identifier)
}

/// Enum items from `rna_enum_dummy_NULL_items_data`.
pub const RNA_ENUM_DUMMY_NULL_ITEMS_DATA: &[EnumItem] = &[
];

/// Enum items from `rna_enum_dummy_DEFAULT_items_data`.
pub const RNA_ENUM_DUMMY_DEFAULT_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: Some(0), value_expr: "0", identifier: "DEFAULT", icon: "", name: "Default", description: "" },
];

/// Enum items from `rna_enum_property_type_items_data`.
pub const RNA_ENUM_PROPERTY_TYPE_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: Some(0), value_expr: "PROP_BOOLEAN", identifier: "BOOLEAN", icon: "", name: "Boolean", description: "" },
    EnumItem { value: Some(1), value_expr: "PROP_INT", identifier: "INT", icon: "", name: "Integer", description: "" },
    EnumItem { value: Some(2), value_expr: "PROP_FLOAT", identifier: "FLOAT", icon: "", name: "Float", description: "" },
    EnumItem { value: Some(3), value_expr: "PROP_STRING", identifier: "STRING", icon: "", name: "String", description: "" },
    EnumItem { value: Some(4), value_expr: "PROP_ENUM", identifier: "ENUM", icon: "", name: "Enumeration", description: "" },
    EnumItem { value: Some(5), value_expr: "PROP_POINTER", identifier: "POINTER", icon: "", name: "Pointer", description: "" },
    EnumItem { value: Some(6), value_expr: "PROP_COLLECTION", identifier: "COLLECTION", icon: "", name: "Collection", description: "" },
];

/// Enum items from `rna_enum_property_subtype_string_items_data`.
pub const RNA_ENUM_PROPERTY_SUBTYPE_STRING_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: Some(1), value_expr: "PROP_FILEPATH", identifier: "FILE_PATH", icon: "", name: "File Path", description: "" },
    EnumItem { value: Some(2), value_expr: "PROP_DIRPATH", identifier: "DIR_PATH", icon: "", name: "Directory Path", description: "" },
    EnumItem { value: Some(3), value_expr: "PROP_FILENAME", identifier: "FILE_NAME", icon: "", name: "File Name", description: "" },
    EnumItem { value: Some(4), value_expr: "PROP_BYTESTRING", identifier: "BYTE_STRING", icon: "", name: "Byte String", description: "" },
    EnumItem { value: Some(6), value_expr: "PROP_PASSWORD", identifier: "PASSWORD", icon: "", name: "Password", description: "A string that is displayed hidden ('********')" },
    EnumItem { value: Some(0), value_expr: "PROP_NONE", identifier: "NONE", icon: "", name: "None", description: "" },
];

/// Enum items from `rna_enum_property_subtype_number_items_data`.
pub const RNA_ENUM_PROPERTY_SUBTYPE_NUMBER_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: Some(12), value_expr: "PROP_PIXEL", identifier: "PIXEL", icon: "", name: "Pixel", description: "A distance on screen" },
    EnumItem { value: Some(47), value_expr: "PROP_PIXEL_DIAMETER", identifier: "PIXEL_DIAMETER", icon: "", name: "Pixel", description: "A distance on screen, specifically representing a diameter value" },
    EnumItem { value: Some(13), value_expr: "PROP_UNSIGNED", identifier: "UNSIGNED", icon: "", name: "Unsigned", description: "" },
    EnumItem { value: Some(14), value_expr: "PROP_PERCENTAGE", identifier: "PERCENTAGE", icon: "", name: "Percentage", description: "A percentage between 0 and 100" },
    EnumItem { value: Some(15), value_expr: "PROP_FACTOR", identifier: "FACTOR", icon: "", name: "Factor", description: "A factor between 0.0 and 1.0" },
    EnumItem { value: Some(262193), value_expr: "PROP_MASS", identifier: "MASS", icon: "", name: "Mass", description: "A mass, based on scene unit settings" },
    EnumItem { value: Some(327696), value_expr: "PROP_ANGLE", identifier: "ANGLE", icon: "", name: "Angle", description: "A rotational value specified in radians" },
    EnumItem { value: Some(393233), value_expr: "PROP_TIME", identifier: "TIME", icon: "", name: "Time (Scene Relative)", description: "Time specified in frames, converted to seconds based on scene frame rate" },
    EnumItem { value: Some(458769), value_expr: "PROP_TIME_ABSOLUTE", identifier: "TIME_ABSOLUTE", icon: "", name: "Time (Absolute)", description: "Time specified in seconds, independent of the scene" },
    EnumItem { value: Some(65554), value_expr: "PROP_DISTANCE", identifier: "DISTANCE", icon: "", name: "Distance", description: "A distance between two points" },
    EnumItem { value: Some(65584), value_expr: "PROP_DISTANCE_DIAMETER", identifier: "DISTANCE_DIAMETER", icon: "", name: "Distance", description: "A distance between two points, specifically representing a diameter value" },
    EnumItem { value: Some(655379), value_expr: "PROP_DISTANCE_CAMERA", identifier: "DISTANCE_CAMERA", icon: "", name: "Camera Distance", description: "" },
    EnumItem { value: Some(720938), value_expr: "PROP_POWER", identifier: "POWER", icon: "", name: "Power", description: "" },
    EnumItem { value: Some(786475), value_expr: "PROP_TEMPERATURE", identifier: "TEMPERATURE", icon: "", name: "Temperature", description: "" },
    EnumItem { value: Some(852012), value_expr: "PROP_WAVELENGTH", identifier: "WAVELENGTH", icon: "", name: "Wavelength", description: "" },
    EnumItem { value: Some(917549), value_expr: "PROP_COLOR_TEMPERATURE", identifier: "COLOR_TEMPERATURE", icon: "", name: "Color Temperature", description: "" },
    EnumItem { value: Some(983086), value_expr: "PROP_FREQUENCY", identifier: "FREQUENCY", icon: "", name: "Frequency", description: "" },
    EnumItem { value: Some(1048626), value_expr: "PROP_WAVELENGTH_UM", identifier: "WAVELENGTH_UM", icon: "", name: "Wavelength (um)", description: "" },
    EnumItem { value: Some(0), value_expr: "PROP_NONE", identifier: "NONE", icon: "", name: "None", description: "" },
];

/// Enum items from `rna_enum_property_subtype_number_array_items_data`.
pub const RNA_ENUM_PROPERTY_SUBTYPE_NUMBER_ARRAY_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: Some(20), value_expr: "PROP_COLOR", identifier: "COLOR", icon: "", name: "Linear Color", description: "Color in the scene linear working color space" },
    EnumItem { value: Some(65557), value_expr: "PROP_TRANSLATION", identifier: "TRANSLATION", icon: "", name: "Translation", description: "" },
    EnumItem { value: Some(22), value_expr: "PROP_DIRECTION", identifier: "DIRECTION", icon: "", name: "Direction", description: "" },
    EnumItem { value: Some(524311), value_expr: "PROP_VELOCITY", identifier: "VELOCITY", icon: "", name: "Velocity", description: "" },
    EnumItem { value: Some(589848), value_expr: "PROP_ACCELERATION", identifier: "ACCELERATION", icon: "", name: "Acceleration", description: "" },
    EnumItem { value: Some(25), value_expr: "PROP_MATRIX", identifier: "MATRIX", icon: "", name: "Matrix", description: "" },
    EnumItem { value: Some(327706), value_expr: "PROP_EULER", identifier: "EULER", icon: "", name: "Euler Angles", description: "Euler rotation angles in radians" },
    EnumItem { value: Some(27), value_expr: "PROP_QUATERNION", identifier: "QUATERNION", icon: "", name: "Quaternion", description: "Quaternion rotation (affects NLA blending)" },
    EnumItem { value: Some(28), value_expr: "PROP_AXISANGLE", identifier: "AXISANGLE", icon: "", name: "Axis-Angle", description: "Angle and axis to rotate around" },
    EnumItem { value: Some(29), value_expr: "PROP_XYZ", identifier: "XYZ", icon: "", name: "XYZ", description: "" },
    EnumItem { value: Some(65565), value_expr: "PROP_XYZ_LENGTH", identifier: "XYZ_LENGTH", icon: "", name: "XYZ Length", description: "" },
    EnumItem { value: Some(30), value_expr: "PROP_COLOR_GAMMA", identifier: "COLOR_GAMMA", icon: "", name: "sRGB Color", description: "Color in sRGB color space (mainly for user interface colors)" },
    EnumItem { value: Some(31), value_expr: "PROP_COORDS", identifier: "COORDINATES", icon: "", name: "Coordinates", description: "" },
    EnumItem { value: Some(40), value_expr: "PROP_LAYER", identifier: "LAYER", icon: "", name: "Layer", description: "" },
    EnumItem { value: Some(41), value_expr: "PROP_LAYER_MEMBER", identifier: "LAYER_MEMBER", icon: "", name: "Layer Member", description: "" },
    EnumItem { value: Some(0), value_expr: "PROP_NONE", identifier: "NONE", icon: "", name: "None", description: "" },
];

/// Enum items from `rna_enum_property_subtype_items_data`.
pub const RNA_ENUM_PROPERTY_SUBTYPE_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: Some(0), value_expr: "PROP_NONE", identifier: "NONE", icon: "", name: "None", description: "" },
    EnumItem { value: Some(1), value_expr: "PROP_FILEPATH", identifier: "FILE_PATH", icon: "", name: "File Path", description: "" },
    EnumItem { value: Some(2), value_expr: "PROP_DIRPATH", identifier: "DIR_PATH", icon: "", name: "Directory Path", description: "" },
    EnumItem { value: Some(3), value_expr: "PROP_FILENAME", identifier: "FILE_NAME", icon: "", name: "File Name", description: "" },
    EnumItem { value: Some(4), value_expr: "PROP_BYTESTRING", identifier: "BYTE_STRING", icon: "", name: "Byte String", description: "" },
    EnumItem { value: Some(6), value_expr: "PROP_PASSWORD", identifier: "PASSWORD", icon: "", name: "Password", description: "A string that is displayed hidden ('********')" },
    EnumItem { value: Some(12), value_expr: "PROP_PIXEL", identifier: "PIXEL", icon: "", name: "Pixel", description: "A distance on screen" },
    EnumItem { value: Some(47), value_expr: "PROP_PIXEL_DIAMETER", identifier: "PIXEL_DIAMETER", icon: "", name: "Pixel", description: "A distance on screen, specifically representing a diameter value" },
    EnumItem { value: Some(13), value_expr: "PROP_UNSIGNED", identifier: "UNSIGNED", icon: "", name: "Unsigned", description: "" },
    EnumItem { value: Some(14), value_expr: "PROP_PERCENTAGE", identifier: "PERCENTAGE", icon: "", name: "Percentage", description: "A percentage between 0 and 100" },
    EnumItem { value: Some(15), value_expr: "PROP_FACTOR", identifier: "FACTOR", icon: "", name: "Factor", description: "A factor between 0.0 and 1.0" },
    EnumItem { value: Some(262193), value_expr: "PROP_MASS", identifier: "MASS", icon: "", name: "Mass", description: "A mass, based on scene unit settings" },
    EnumItem { value: Some(327696), value_expr: "PROP_ANGLE", identifier: "ANGLE", icon: "", name: "Angle", description: "A rotational value specified in radians" },
    EnumItem { value: Some(393233), value_expr: "PROP_TIME", identifier: "TIME", icon: "", name: "Time (Scene Relative)", description: "Time specified in frames, converted to seconds based on scene frame rate" },
    EnumItem { value: Some(458769), value_expr: "PROP_TIME_ABSOLUTE", identifier: "TIME_ABSOLUTE", icon: "", name: "Time (Absolute)", description: "Time specified in seconds, independent of the scene" },
    EnumItem { value: Some(65554), value_expr: "PROP_DISTANCE", identifier: "DISTANCE", icon: "", name: "Distance", description: "A distance between two points" },
    EnumItem { value: Some(65584), value_expr: "PROP_DISTANCE_DIAMETER", identifier: "DISTANCE_DIAMETER", icon: "", name: "Distance", description: "A distance between two points, specifically representing a diameter value" },
    EnumItem { value: Some(655379), value_expr: "PROP_DISTANCE_CAMERA", identifier: "DISTANCE_CAMERA", icon: "", name: "Camera Distance", description: "" },
    EnumItem { value: Some(720938), value_expr: "PROP_POWER", identifier: "POWER", icon: "", name: "Power", description: "" },
    EnumItem { value: Some(786475), value_expr: "PROP_TEMPERATURE", identifier: "TEMPERATURE", icon: "", name: "Temperature", description: "" },
    EnumItem { value: Some(852012), value_expr: "PROP_WAVELENGTH", identifier: "WAVELENGTH", icon: "", name: "Wavelength", description: "" },
    EnumItem { value: Some(917549), value_expr: "PROP_COLOR_TEMPERATURE", identifier: "COLOR_TEMPERATURE", icon: "", name: "Color Temperature", description: "" },
    EnumItem { value: Some(983086), value_expr: "PROP_FREQUENCY", identifier: "FREQUENCY", icon: "", name: "Frequency", description: "" },
    EnumItem { value: Some(1048626), value_expr: "PROP_WAVELENGTH_UM", identifier: "WAVELENGTH_UM", icon: "", name: "Wavelength (um)", description: "" },
    EnumItem { value: Some(20), value_expr: "PROP_COLOR", identifier: "COLOR", icon: "", name: "Linear Color", description: "Color in the scene linear working color space" },
    EnumItem { value: Some(65557), value_expr: "PROP_TRANSLATION", identifier: "TRANSLATION", icon: "", name: "Translation", description: "" },
    EnumItem { value: Some(22), value_expr: "PROP_DIRECTION", identifier: "DIRECTION", icon: "", name: "Direction", description: "" },
    EnumItem { value: Some(524311), value_expr: "PROP_VELOCITY", identifier: "VELOCITY", icon: "", name: "Velocity", description: "" },
    EnumItem { value: Some(589848), value_expr: "PROP_ACCELERATION", identifier: "ACCELERATION", icon: "", name: "Acceleration", description: "" },
    EnumItem { value: Some(25), value_expr: "PROP_MATRIX", identifier: "MATRIX", icon: "", name: "Matrix", description: "" },
    EnumItem { value: Some(327706), value_expr: "PROP_EULER", identifier: "EULER", icon: "", name: "Euler Angles", description: "Euler rotation angles in radians" },
    EnumItem { value: Some(27), value_expr: "PROP_QUATERNION", identifier: "QUATERNION", icon: "", name: "Quaternion", description: "Quaternion rotation (affects NLA blending)" },
    EnumItem { value: Some(28), value_expr: "PROP_AXISANGLE", identifier: "AXISANGLE", icon: "", name: "Axis-Angle", description: "Angle and axis to rotate around" },
    EnumItem { value: Some(29), value_expr: "PROP_XYZ", identifier: "XYZ", icon: "", name: "XYZ", description: "" },
    EnumItem { value: Some(65565), value_expr: "PROP_XYZ_LENGTH", identifier: "XYZ_LENGTH", icon: "", name: "XYZ Length", description: "" },
    EnumItem { value: Some(30), value_expr: "PROP_COLOR_GAMMA", identifier: "COLOR_GAMMA", icon: "", name: "sRGB Color", description: "Color in sRGB color space (mainly for user interface colors)" },
    EnumItem { value: Some(31), value_expr: "PROP_COORDS", identifier: "COORDINATES", icon: "", name: "Coordinates", description: "" },
    EnumItem { value: Some(40), value_expr: "PROP_LAYER", identifier: "LAYER", icon: "", name: "Layer", description: "" },
    EnumItem { value: Some(41), value_expr: "PROP_LAYER_MEMBER", identifier: "LAYER_MEMBER", icon: "", name: "Layer Member", description: "" },
];

/// Enum items from `rna_enum_property_unit_items_data`.
pub const RNA_ENUM_PROPERTY_UNIT_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: Some(0), value_expr: "PROP_UNIT_NONE", identifier: "NONE", icon: "", name: "None", description: "" },
    EnumItem { value: Some(65536), value_expr: "PROP_UNIT_LENGTH", identifier: "LENGTH", icon: "", name: "Length", description: "" },
    EnumItem { value: Some(131072), value_expr: "PROP_UNIT_AREA", identifier: "AREA", icon: "", name: "Area", description: "" },
    EnumItem { value: Some(196608), value_expr: "PROP_UNIT_VOLUME", identifier: "VOLUME", icon: "", name: "Volume", description: "" },
    EnumItem { value: Some(327680), value_expr: "PROP_UNIT_ROTATION", identifier: "ROTATION", icon: "", name: "Rotation", description: "" },
    EnumItem { value: Some(393216), value_expr: "PROP_UNIT_TIME", identifier: "TIME", icon: "", name: "Time (Scene Relative)", description: "" },
    EnumItem { value: Some(458752), value_expr: "PROP_UNIT_TIME_ABSOLUTE", identifier: "TIME_ABSOLUTE", icon: "", name: "Time (Absolute)", description: "" },
    EnumItem { value: Some(524288), value_expr: "PROP_UNIT_VELOCITY", identifier: "VELOCITY", icon: "", name: "Velocity", description: "" },
    EnumItem { value: Some(589824), value_expr: "PROP_UNIT_ACCELERATION", identifier: "ACCELERATION", icon: "", name: "Acceleration", description: "" },
    EnumItem { value: Some(262144), value_expr: "PROP_UNIT_MASS", identifier: "MASS", icon: "", name: "Mass", description: "" },
    EnumItem { value: Some(655360), value_expr: "PROP_UNIT_CAMERA", identifier: "CAMERA", icon: "", name: "Camera", description: "" },
    EnumItem { value: Some(720896), value_expr: "PROP_UNIT_POWER", identifier: "POWER", icon: "", name: "Power", description: "" },
    EnumItem { value: Some(786432), value_expr: "PROP_UNIT_TEMPERATURE", identifier: "TEMPERATURE", icon: "", name: "Temperature", description: "" },
    EnumItem { value: Some(851968), value_expr: "PROP_UNIT_WAVELENGTH", identifier: "WAVELENGTH", icon: "", name: "Wavelength", description: "" },
    EnumItem { value: Some(917504), value_expr: "PROP_UNIT_COLOR_TEMPERATURE", identifier: "COLOR_TEMPERATURE", icon: "", name: "Color Temperature", description: "" },
    EnumItem { value: Some(983040), value_expr: "PROP_UNIT_FREQUENCY", identifier: "FREQUENCY", icon: "", name: "Frequency", description: "" },
    EnumItem { value: Some(1048576), value_expr: "PROP_UNIT_WAVELENGTH_UM", identifier: "WAVELENGTH_UM", icon: "", name: "Wavelength (um)", description: "" },
    EnumItem { value: Some(1114112), value_expr: "PROP_UNIT_AUDIO_LEVEL", identifier: "AUDIO_LEVEL", icon: "", name: "Audio Level", description: "" },
];

/// Enum items from `rna_enum_property_flag_items_data`.
pub const RNA_ENUM_PROPERTY_FLAG_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: Some(1), value_expr: "PROP_EDITABLE", identifier: "READ_ONLY", icon: "", name: "Read Only", description: "When set, the property cannot be edited" },
    EnumItem { value: Some(524288), value_expr: "PROP_HIDDEN", identifier: "HIDDEN", icon: "", name: "Hidden", description: "For operators: hide from places in the user interface where Blender would add the property automatically, like Adjust Last Operation. Also this property is not written to presets." },
    EnumItem { value: Some(268435456), value_expr: "PROP_SKIP_SAVE", identifier: "SKIP_SAVE", icon: "", name: "Skip Save", description: "For operators: the value of this property will not be remembered between invocations of the operator; instead, each invocation will start by using the default value. Also this property is not written to presets." },
    EnumItem { value: Some(2048), value_expr: "PROP_SKIP_PRESET", identifier: "SKIP_PRESET", icon: "", name: "Skip Preset", description: "Do not write in presets" },
    EnumItem { value: Some(2), value_expr: "PROP_ANIMATABLE", identifier: "ANIMATABLE", icon: "", name: "Animatable", description: "" },
    EnumItem { value: Some(65536), value_expr: "PROP_LIB_EXCEPTION", identifier: "LIBRARY_EDITABLE", icon: "", name: "Library Editable", description: "This property can be edited, even when it is used on linked data (which normally is read-only). Note that edits to the property will not be saved to the blend file." },
    EnumItem { value: Some(67108864), value_expr: "PROP_PROPORTIONAL", identifier: "PROPORTIONAL", icon: "", name: "Adjust values proportionally to each other", description: "" },
    EnumItem { value: Some(i32::MIN) /* 1<<31 flag bits */, value_expr: "int(PROP_TEXTEDIT_UPDATE)", identifier: "TEXTEDIT_UPDATE", icon: "", name: "Update on every keystroke in textedit 'mode'", description: "" },
    EnumItem { value: Some(4), value_expr: "PROP_PATH_OUTPUT", identifier: "OUTPUT_PATH", icon: "", name: "Output Path", description: "" },
    EnumItem { value: Some(32768), value_expr: "PROP_PATH_SUPPORTS_BLEND_RELATIVE", identifier: "PATH_SUPPORTS_BLEND_RELATIVE", icon: "", name: "Relative Path Support", description: "This path supports relative prefix \"//\" which is expanded the directory where the current \".blend\" file is located." },
    EnumItem { value: Some(16384), value_expr: "PROP_PATH_SUPPORTS_TEMPLATES", identifier: "SUPPORTS_TEMPLATES", icon: "", name: "Variable expression support", description: "This path supports the \"{variable_name}\" template syntax, which substitutes the value of the referenced variable in place of the template expression" },
];

/// Enum items from `rna_enum_property_flag_enum_items_data`.
pub const RNA_ENUM_PROPERTY_FLAG_ENUM_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: Some(1), value_expr: "PROP_EDITABLE", identifier: "READ_ONLY", icon: "", name: "Read Only", description: "When set, the property cannot be edited" },
    EnumItem { value: Some(524288), value_expr: "PROP_HIDDEN", identifier: "HIDDEN", icon: "", name: "Hidden", description: "For operators: hide from places in the user interface where Blender would add the property automatically, like Adjust Last Operation. Also this property is not written to presets." },
    EnumItem { value: Some(268435456), value_expr: "PROP_SKIP_SAVE", identifier: "SKIP_SAVE", icon: "", name: "Skip Save", description: "For operators: the value of this property will not be remembered between invocations of the operator; instead, each invocation will start by using the default value. Also this property is not written to presets." },
    EnumItem { value: Some(2), value_expr: "PROP_ANIMATABLE", identifier: "ANIMATABLE", icon: "", name: "Animatable", description: "" },
    EnumItem { value: Some(65536), value_expr: "PROP_LIB_EXCEPTION", identifier: "LIBRARY_EDITABLE", icon: "", name: "Library Editable", description: "This property can be edited, even when it is used on linked data (which normally is read-only). Note that edits to the property will not be saved to the blend file." },
    EnumItem { value: Some(2097152), value_expr: "PROP_ENUM_FLAG", identifier: "ENUM_FLAG", icon: "", name: "Enum Flag", description: "" },
];

/// Enum items from `rna_enum_property_override_flag_items_data`.
pub const RNA_ENUM_PROPERTY_OVERRIDE_FLAG_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: Some(1), value_expr: "PROPOVERRIDE_OVERRIDABLE_LIBRARY", identifier: "LIBRARY_OVERRIDABLE", icon: "", name: "Library Overridable", description: "Make that property editable in library overrides of linked data-blocks.\nNOTE: For a property to be overridable, its whole chain of parent properties must also be defined as overridable" },
];

/// Enum items from `rna_enum_property_override_flag_collection_items_data`.
pub const RNA_ENUM_PROPERTY_OVERRIDE_FLAG_COLLECTION_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: Some(1), value_expr: "PROPOVERRIDE_OVERRIDABLE_LIBRARY", identifier: "LIBRARY_OVERRIDABLE", icon: "", name: "Library Overridable", description: "Make that property editable in library overrides of linked data-blocks.\nNOTE: For a property to be overridable, its whole chain of parent properties must also be defined as overridable" },
    EnumItem { value: Some(2048), value_expr: "PROPOVERRIDE_NO_PROP_NAME", identifier: "NO_PROPERTY_NAME", icon: "", name: "No Name", description: "Do not use the names of the items, only their indices in the collection" },
    EnumItem { value: Some(1024), value_expr: "PROPOVERRIDE_LIBRARY_INSERTION", identifier: "USE_INSERTION", icon: "", name: "Use Insertion", description: "Allow users to add new items in that collection in library overrides" },
];

/// Enum items from `rna_enum_property_string_search_flag_items_data`.
pub const RNA_ENUM_PROPERTY_STRING_SEARCH_FLAG_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: Some(2), value_expr: "PROP_STRING_SEARCH_SORT", identifier: "SORT", icon: "", name: "Sort Search Results", description: "" },
    EnumItem { value: Some(4), value_expr: "PROP_STRING_SEARCH_SUGGESTION", identifier: "SUGGESTION", icon: "", name: "Suggestion", description: "Search results are suggestions (other values may be entered)" },
];

/// All RNA structs defined by this file, in source order.
pub const STRUCTS: &[StructDef] = &[
    StructDef {
        name: "Struct",
        base: None,
        label: "Struct Definition",
        description: "RNA structure definition",
        sdna: "",
        icon: "ICON_RNA",
        refine_func: "",
        path_func: "",
        flags: &["rna_definition"],
        common: &[],
        properties: &[
            PropDef {
                identifier: "name",
                kind: "string",
                label: "Name",
                description: "Human readable name",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_Struct_name_get", "rna_Struct_name_length"],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "identifier",
                kind: "string",
                label: "Identifier",
                description: "Unique name used in the code and scripting",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)", "name_property"],
                funcs: &["rna_Struct_identifier_get", "rna_Struct_identifier_length"],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "description",
                kind: "string",
                label: "Description",
                description: "Description of the Struct's purpose",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_Struct_description_get", "rna_Struct_description_length"],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "translation_context",
                kind: "string",
                label: "Translation Context",
                description: "Translation context of the struct's name",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_Struct_translation_context_get", "rna_Struct_translation_context_length"],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "base",
                kind: "pointer",
                label: "Base",
                description: "Struct definition this is derived from",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_Struct_base_get"],
                update: "",
                enum_items: "",
                struct_type: "Struct",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "nested",
                kind: "pointer",
                label: "Nested",
                description: "Struct in which this struct is always nested, and to which it logically belongs",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_Struct_nested_get"],
                update: "",
                enum_items: "",
                struct_type: "Struct",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "name_property",
                kind: "pointer",
                label: "Name Property",
                description: "Property that gives the name of the struct",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_Struct_name_property_get"],
                update: "",
                enum_items: "",
                struct_type: "StringProperty",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "properties",
                kind: "collection",
                label: "Properties",
                description: "Properties in the struct",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_Struct_properties_begin", "rna_Struct_properties_next", "rna_iterator_listbase_end", "rna_Struct_properties_get"],
                update: "",
                enum_items: "",
                struct_type: "Property",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "functions",
                kind: "collection",
                label: "Functions",
                description: "",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_Struct_functions_begin", "rna_iterator_array_next", "rna_iterator_array_end", "rna_Struct_functions_get"],
                update: "",
                enum_items: "",
                struct_type: "Function",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "property_tags",
                kind: "collection",
                label: "Property Tags",
                description: "Tags that properties can use to influence behavior",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_Struct_property_tags_begin", "rna_iterator_array_next", "rna_iterator_array_end", "rna_iterator_array_get"],
                update: "",
                enum_items: "",
                struct_type: "EnumPropertyItem",
                translation_context: "",
                icon: "",
            },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "Property",
        base: None,
        label: "Property Definition",
        description: "RNA property definition",
        sdna: "",
        icon: "ICON_RNA",
        refine_func: "rna_Property_refine",
        path_func: "",
        flags: &["rna_definition"],
        common: &[],
        properties: &[
            PropDef {
                identifier: "name",
                kind: "string",
                label: "Name",
                description: "Human readable name",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_Property_name_get", "rna_Property_name_length"],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "identifier",
                kind: "string",
                label: "Identifier",
                description: "Unique name used in the code and scripting",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)", "name_property"],
                funcs: &["rna_Property_identifier_get", "rna_Property_identifier_length"],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "description",
                kind: "string",
                label: "Description",
                description: "Description of the property for tooltips",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_Property_description_get", "rna_Property_description_length"],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "translation_context",
                kind: "string",
                label: "Translation Context",
                description: "Translation context of the property's name",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_Property_translation_context_get", "rna_Property_translation_context_length"],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "type",
                kind: "enum",
                label: "Type",
                description: "Data type of the property",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_Property_type_get"],
                update: "",
                enum_items: "rna_enum_property_type_items",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "subtype",
                kind: "enum",
                label: "Subtype",
                description: "Semantic interpretation of the property",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_Property_subtype_get"],
                update: "",
                enum_items: "rna_enum_property_subtype_items",
                struct_type: "",
                translation_context: "BLT_I18NCONTEXT_UNIT",
                icon: "",
            },
            PropDef {
                identifier: "srna",
                kind: "pointer",
                label: "Base",
                description: "Struct definition used for properties assigned to this item",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_Property_srna_get"],
                update: "",
                enum_items: "",
                struct_type: "Struct",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "unit",
                kind: "enum",
                label: "Unit",
                description: "Type of units for this property",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_Property_unit_get"],
                update: "",
                enum_items: "rna_enum_property_unit_items",
                struct_type: "",
                translation_context: "BLT_I18NCONTEXT_UNIT",
                icon: "",
            },
            PropDef {
                identifier: "icon",
                kind: "enum",
                label: "Icon",
                description: "Icon of the item",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_Property_icon_get"],
                update: "",
                enum_items: "rna_enum_icon_items",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "is_readonly",
                kind: "bool",
                label: "Read Only",
                description: "Property is editable through RNA",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_Property_readonly_get"],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "is_animatable",
                kind: "bool",
                label: "Animatable",
                description: "Property is animatable through RNA",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_Property_animatable_get"],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "is_overridable",
                kind: "bool",
                label: "Overridable",
                description: "Property is overridable through RNA",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_Property_overridable_get"],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "is_required",
                kind: "bool",
                label: "Required",
                description: "False when this property is an optional argument in an RNA function",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_Property_is_required_get"],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "is_argument_optional",
                kind: "bool",
                label: "Optional Argument",
                description: "True when the property is optional in a Python function implementing an RNA function",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_Property_is_argument_optional_get"],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "is_never_none",
                kind: "bool",
                label: "Never None",
                description: "True when this value cannot be set to None",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_Property_is_never_none_get"],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "is_hidden",
                kind: "bool",
                label: "Hidden",
                description: "True when the property is hidden",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_Property_is_hidden_get"],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "is_skip_save",
                kind: "bool",
                label: "Skip Save",
                description: "True when the property uses ghost values",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_Property_is_skip_save_get"],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "is_skip_preset",
                kind: "bool",
                label: "Skip Preset",
                description: "True when the property is not saved in presets",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_Property_is_skip_preset_get"],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "is_output",
                kind: "bool",
                label: "Return",
                description: "True when this property is an output value from an RNA function",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_Property_use_output_get"],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "is_registered",
                kind: "bool",
                label: "Registered",
                description: "Property is registered as part of type registration",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_Property_is_registered_get"],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "is_registered_optional",
                kind: "bool",
                label: "Registered Optionally",
                description: "Property is optionally registered as part of type registration",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_Property_is_registered_optional_get"],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "is_runtime",
                kind: "bool",
                label: "Runtime",
                description: "Property has been dynamically created at runtime",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_Property_is_runtime_get"],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "is_enum_flag",
                kind: "bool",
                label: "Enum Flag",
                description: "True when multiple enums",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_Property_is_enum_flag_get"],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "is_library_editable",
                kind: "bool",
                label: "Library Editable",
                description: "Property is editable from linked instances (changes not saved)",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_Property_is_library_editable_flag_get"],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "is_path_output",
                kind: "bool",
                label: "Path Output",
                description: "Property is a filename, filepath or directory output",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_Property_is_path_output_flag_get"],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "is_path_supports_blend_relative",
                kind: "bool",
                label: "Path Relative",
                description: "Property is a path which supports the \"//\" prefix, signifying the location as relative to the \".blend\" file's directory",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_Property_is_path_supports_blend_relative_flag_get"],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "is_path_supports_templates",
                kind: "bool",
                label: "Variable Expression Support",
                description: "Property is a path which supports the \"{variable_name}\" variable expression syntax, which substitutes the value of the referenced variable in place of the expression",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_Property_is_path_supports_templates_flag_get"],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "is_deprecated",
                kind: "bool",
                label: "Deprecated",
                description: "The property is deprecated",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_Property_is_deprecated_get"],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "deprecated_note",
                kind: "string",
                label: "Deprecated Note",
                description: "A note regarding deprecation",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_Property_deprecated_note_get", "rna_Property_deprecated_note_length"],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "deprecated_version",
                kind: "int_array",
                label: "Deprecated Version",
                description: "The Blender version this was deprecated",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "3",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_Property_deprecated_version_get"],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "deprecated_removal_version",
                kind: "int_array",
                label: "Deprecated Removal Version",
                description: "The Blender version this is expected to be removed",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "3",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_Property_deprecated_removal_version_get"],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "tags",
                kind: "enum_flag",
                label: "Tags",
                description: "Subset of tags (defined in parent struct) that are set for this property",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)", "registerable_optional"],
                funcs: &["rna_Property_tags_get", "", "rna_Property_tags_itemf"],
                update: "",
                enum_items: "rna_enum_dummy_NULL_items",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "Function",
        base: None,
        label: "Function Definition",
        description: "RNA function definition",
        sdna: "",
        icon: "ICON_RNA",
        refine_func: "",
        path_func: "",
        flags: &[],
        common: &[],
        properties: &[
            PropDef {
                identifier: "identifier",
                kind: "string",
                label: "Identifier",
                description: "Unique name used in the code and scripting",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)", "name_property"],
                funcs: &["rna_Function_identifier_get", "rna_Function_identifier_length"],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "description",
                kind: "string",
                label: "Description",
                description: "Description of the Function's purpose",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_Function_description_get", "rna_Function_description_length"],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "parameters",
                kind: "collection",
                label: "Parameters",
                description: "Parameters for the function",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &["rna_Function_parameters_begin", "rna_iterator_listbase_next", "rna_iterator_listbase_end", "rna_iterator_listbase_get"],
                update: "",
                enum_items: "",
                struct_type: "Property",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "is_registered",
                kind: "bool",
                label: "Registered",
                description: "Function is registered as callback as part of type registration",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_Function_registered_get"],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "is_registered_optional",
                kind: "bool",
                label: "Registered Optionally",
                description: "Function is optionally registered as callback part of type registration",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_Function_registered_optional_get"],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "use_self",
                kind: "bool",
                label: "No Self",
                description: "Function does not pass itself as an argument (becomes a static method in Python)",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_Function_no_self_get"],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "use_self_type",
                kind: "bool",
                label: "Use Self Type",
                description: "Function passes itself type as an argument (becomes a class method in Python if use_self is false)",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_Function_use_self_type_get"],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "PrimitiveString",
        base: None,
        label: "String Value",
        description: "RNA wrapped string",
        sdna: "",
        icon: "",
        refine_func: "",
        path_func: "",
        flags: &[],
        common: &[],
        properties: &[
            PropDef {
                identifier: "value",
                kind: "string",
                label: "",
                description: "",
                sdna: "",
                sdna_flag: "",
                subtype: "PROP_BYTESTRING",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_PrimitiveString_value_get", "rna_PrimitiveString_value_length"],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "PrimitiveInt",
        base: None,
        label: "Primitive Int",
        description: "RNA wrapped int",
        sdna: "",
        icon: "",
        refine_func: "",
        path_func: "",
        flags: &[],
        common: &[],
        properties: &[
            PropDef {
                identifier: "value",
                kind: "int",
                label: "",
                description: "",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_PrimitiveInt_value_get"],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "PrimitiveFloat",
        base: None,
        label: "Primitive Float",
        description: "RNA wrapped float",
        sdna: "",
        icon: "",
        refine_func: "",
        path_func: "",
        flags: &[],
        common: &[],
        properties: &[
            PropDef {
                identifier: "value",
                kind: "float",
                label: "",
                description: "",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_PrimitiveFloat_value_get"],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "PrimitiveBoolean",
        base: None,
        label: "Primitive Boolean",
        description: "RNA wrapped boolean",
        sdna: "",
        icon: "",
        refine_func: "",
        path_func: "",
        flags: &[],
        common: &[],
        properties: &[
            PropDef {
                identifier: "value",
                kind: "bool",
                label: "",
                description: "",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_PrimitiveBoolean_value_get"],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "BoolProperty",
        base: Some("Property"),
        label: "Boolean Definition",
        description: "RNA boolean property definition",
        sdna: "",
        icon: "",
        refine_func: "",
        path_func: "",
        flags: &[],
        common: &[],
        properties: &[
            PropDef {
                identifier: "default",
                kind: "bool",
                label: "Default",
                description: "Default value for this number",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_BoolProperty_default_get", ""],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "default_array",
                kind: "bool_array",
                label: "Default Array",
                description: "Default value for this array",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "RNA_MAX_ARRAY_DIMENSION",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)", "dynamic(rna_NumberProperty_default_array_get_length)"],
                funcs: &["rna_BoolProperty_default_array_get", ""],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "array_length",
                kind: "int",
                label: "Array Length",
                description: "Maximum length of the array, 0 means unlimited",
                sdna: "",
                sdna_flag: "",
                subtype: "PROP_UNSIGNED",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_Property_array_length_get"],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "array_dimensions",
                kind: "int_array",
                label: "Array Dimensions",
                description: "Length of each dimension of the array",
                sdna: "",
                sdna_flag: "",
                subtype: "PROP_UNSIGNED",
                array_dims: "RNA_MAX_ARRAY_DIMENSION",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_Property_array_dimensions_get"],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "is_array",
                kind: "bool",
                label: "Is Array",
                description: "",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_NumberProperty_is_array_get"],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "IntProperty",
        base: Some("Property"),
        label: "Int Definition",
        description: "RNA integer number property definition",
        sdna: "",
        icon: "",
        refine_func: "",
        path_func: "",
        flags: &[],
        common: &[],
        properties: &[
            PropDef {
                identifier: "default",
                kind: "int",
                label: "Default",
                description: "Default value for this number",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_IntProperty_default_get", "", ""],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "default_array",
                kind: "int_array",
                label: "Default Array",
                description: "Default value for this array",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "RNA_MAX_ARRAY_DIMENSION",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)", "dynamic(rna_NumberProperty_default_array_get_length)"],
                funcs: &["rna_IntProperty_default_array_get", "", ""],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "array_length",
                kind: "int",
                label: "Array Length",
                description: "Maximum length of the array, 0 means unlimited",
                sdna: "",
                sdna_flag: "",
                subtype: "PROP_UNSIGNED",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_Property_array_length_get"],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "array_dimensions",
                kind: "int_array",
                label: "Array Dimensions",
                description: "Length of each dimension of the array",
                sdna: "",
                sdna_flag: "",
                subtype: "PROP_UNSIGNED",
                array_dims: "RNA_MAX_ARRAY_DIMENSION",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_Property_array_dimensions_get"],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "is_array",
                kind: "bool",
                label: "Is Array",
                description: "",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_NumberProperty_is_array_get"],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "hard_min",
                kind: "int",
                label: "Hard Minimum",
                description: "Hard minimum, trying to assign a value below will silently assign this minimum instead",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_IntProperty_hard_min_get", "", ""],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "hard_max",
                kind: "int",
                label: "Hard Maximum",
                description: "Hard maximum, trying to assign a value above will silently assign this maximum instead",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_IntProperty_hard_max_get", "", ""],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "soft_min",
                kind: "int",
                label: "Soft Minimum",
                description: "Soft minimum (>= hard_min), user cannot drag widgets below this value in the UI",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_IntProperty_soft_min_get", "", ""],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "soft_max",
                kind: "int",
                label: "Soft Maximum",
                description: "Soft maximum (<= hard_max), user cannot drag widgets above this value in the UI",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_IntProperty_soft_max_get", "", ""],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "step",
                kind: "int",
                label: "Step",
                description: "Step size used by number buttons, for floats 1/100th of the step size",
                sdna: "",
                sdna_flag: "",
                subtype: "PROP_UNSIGNED",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_IntProperty_step_get", "", ""],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "FloatProperty",
        base: Some("Property"),
        label: "Float Definition",
        description: "RNA floating-point number (single precision) property definition",
        sdna: "",
        icon: "",
        refine_func: "",
        path_func: "",
        flags: &[],
        common: &[],
        properties: &[
            PropDef {
                identifier: "default",
                kind: "float",
                label: "Default",
                description: "Default value for this number",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_FloatProperty_default_get", "", ""],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "default_array",
                kind: "float_array",
                label: "Default Array",
                description: "Default value for this array",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "RNA_MAX_ARRAY_DIMENSION",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)", "dynamic(rna_NumberProperty_default_array_get_length)"],
                funcs: &["rna_FloatProperty_default_array_get", "", ""],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "array_length",
                kind: "int",
                label: "Array Length",
                description: "Maximum length of the array, 0 means unlimited",
                sdna: "",
                sdna_flag: "",
                subtype: "PROP_UNSIGNED",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_Property_array_length_get"],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "array_dimensions",
                kind: "int_array",
                label: "Array Dimensions",
                description: "Length of each dimension of the array",
                sdna: "",
                sdna_flag: "",
                subtype: "PROP_UNSIGNED",
                array_dims: "RNA_MAX_ARRAY_DIMENSION",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_Property_array_dimensions_get"],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "is_array",
                kind: "bool",
                label: "Is Array",
                description: "",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_NumberProperty_is_array_get"],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "hard_min",
                kind: "float",
                label: "Hard Minimum",
                description: "Hard minimum, trying to assign a value below will silently assign this minimum instead",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_FloatProperty_hard_min_get", "", ""],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "hard_max",
                kind: "float",
                label: "Hard Maximum",
                description: "Hard maximum, trying to assign a value above will silently assign this maximum instead",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_FloatProperty_hard_max_get", "", ""],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "soft_min",
                kind: "float",
                label: "Soft Minimum",
                description: "Soft minimum (>= hard_min), user cannot drag widgets below this value in the UI",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_FloatProperty_soft_min_get", "", ""],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "soft_max",
                kind: "float",
                label: "Soft Maximum",
                description: "Soft maximum (<= hard_max), user cannot drag widgets above this value in the UI",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_FloatProperty_soft_max_get", "", ""],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "step",
                kind: "float",
                label: "Step",
                description: "Step size used by number buttons, for floats 1/100th of the step size",
                sdna: "",
                sdna_flag: "",
                subtype: "PROP_UNSIGNED",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_FloatProperty_step_get", "", ""],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "precision",
                kind: "int",
                label: "Precision",
                description: "Number of digits after the dot used by buttons. Fraction is automatically hidden for exact integer values of fields with unit 'NONE' or 'TIME' (frame count) and step divisible by 100.",
                sdna: "",
                sdna_flag: "",
                subtype: "PROP_UNSIGNED",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_FloatProperty_precision_get"],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "StringProperty",
        base: Some("Property"),
        label: "String Definition",
        description: "RNA text string property definition",
        sdna: "",
        icon: "",
        refine_func: "",
        path_func: "",
        flags: &[],
        common: &[],
        properties: &[
            PropDef {
                identifier: "default",
                kind: "string",
                label: "Default",
                description: "String default value",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_StringProperty_default_get", "rna_StringProperty_default_length"],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "length_max",
                kind: "int",
                label: "Maximum Length",
                description: "Maximum length of the string, 0 means unlimited",
                sdna: "",
                sdna_flag: "",
                subtype: "PROP_UNSIGNED",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_StringProperty_max_length_get"],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "EnumProperty",
        base: Some("Property"),
        label: "Enum Definition",
        description: "RNA enumeration property definition, to choose from a number of predefined options",
        sdna: "",
        icon: "",
        refine_func: "",
        path_func: "",
        flags: &[],
        common: &[],
        properties: &[
            PropDef {
                identifier: "default",
                kind: "enum",
                label: "Default",
                description: "Default value for this enum",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_EnumProperty_default_get", "", "rna_EnumProperty_default_itemf"],
                update: "",
                enum_items: "rna_enum_dummy_DEFAULT_items",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "default_flag",
                kind: "enum_flag",
                label: "Default",
                description: "Default value for this enum",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_EnumProperty_default_get", "", "rna_EnumProperty_default_itemf"],
                update: "",
                enum_items: "rna_enum_dummy_DEFAULT_items",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "enum_items",
                kind: "collection",
                label: "Items",
                description: "Possible values for the property",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_EnumProperty_items_begin", "rna_iterator_array_next", "rna_iterator_array_end", "rna_iterator_array_get"],
                update: "",
                enum_items: "",
                struct_type: "EnumPropertyItem",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "enum_items_static",
                kind: "collection",
                label: "Static Items",
                description: "Possible values for the property (never calls optional dynamic generation of those)",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_EnumProperty_items_begin", "rna_iterator_array_next", "rna_iterator_array_end", "rna_iterator_array_get"],
                update: "",
                enum_items: "",
                struct_type: "EnumPropertyItem",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "enum_items_static_ui",
                kind: "collection",
                label: "Static Items with UI Elements",
                description: "Possible values for the property (never calls optional dynamic generation of those). Includes UI elements (separators and section headings).",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_EnumProperty_items_ui_begin", "rna_iterator_array_next", "rna_iterator_array_end", "rna_iterator_array_get"],
                update: "",
                enum_items: "",
                struct_type: "EnumPropertyItem",
                translation_context: "",
                icon: "",
            },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "EnumPropertyItem",
        base: None,
        label: "Enum Item Definition",
        description: "Definition of a choice in an RNA enum property",
        sdna: "",
        icon: "ICON_RNA",
        refine_func: "",
        path_func: "",
        flags: &["rna_definition"],
        common: &[],
        properties: &[
            PropDef {
                identifier: "name",
                kind: "string",
                label: "Name",
                description: "Human readable name",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_EnumPropertyItem_name_get", "rna_EnumPropertyItem_name_length"],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "description",
                kind: "string",
                label: "Description",
                description: "Description of the item's purpose",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_EnumPropertyItem_description_get", "rna_EnumPropertyItem_description_length"],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "identifier",
                kind: "string",
                label: "Identifier",
                description: "Unique name used in the code and scripting",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)", "name_property"],
                funcs: &["rna_EnumPropertyItem_identifier_get", "rna_EnumPropertyItem_identifier_length"],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "value",
                kind: "int",
                label: "Value",
                description: "Value of the item",
                sdna: "",
                sdna_flag: "",
                subtype: "PROP_UNSIGNED",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_EnumPropertyItem_value_get"],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "icon",
                kind: "enum",
                label: "Icon",
                description: "Icon of the item",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_EnumPropertyItem_icon_get"],
                update: "",
                enum_items: "rna_enum_icon_items",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "PointerProperty",
        base: Some("Property"),
        label: "Pointer Definition",
        description: "RNA pointer property to point to another RNA struct",
        sdna: "",
        icon: "",
        refine_func: "",
        path_func: "",
        flags: &[],
        common: &[],
        properties: &[
            PropDef {
                identifier: "fixed_type",
                kind: "pointer",
                label: "Pointer Type",
                description: "Fixed pointer type, empty if variable type",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_PointerProperty_fixed_type_get"],
                update: "",
                enum_items: "",
                struct_type: "Struct",
                translation_context: "",
                icon: "",
            },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "CollectionProperty",
        base: Some("Property"),
        label: "Collection Definition",
        description: "RNA collection property to define lists, arrays and mappings",
        sdna: "",
        icon: "",
        refine_func: "",
        path_func: "",
        flags: &[],
        common: &[],
        properties: &[
            PropDef {
                identifier: "fixed_type",
                kind: "pointer",
                label: "Pointer Type",
                description: "Fixed pointer type, empty if variable type",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_CollectionProperty_fixed_type_get"],
                update: "",
                enum_items: "",
                struct_type: "Struct",
                translation_context: "",
                icon: "",
            },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "BlenderRNA",
        base: None,
        label: "Blender RNA",
        description: "Blender RNA structure definitions",
        sdna: "",
        icon: "ICON_RNA",
        refine_func: "",
        path_func: "",
        flags: &["rna_definition"],
        common: &[],
        properties: &[
            PropDef {
                identifier: "structs",
                kind: "collection",
                label: "Structs",
                description: "",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_BlenderRNA_structs_begin", "rna_iterator_array_next", "rna_iterator_array_end", "rna_iterator_array_dereference_get", "rna_BlenderRNA_structs_length", "rna_BlenderRNA_structs_lookup_int", "rna_BlenderRNA_structs_lookup_string", ""],
                update: "",
                enum_items: "",
                struct_type: "Struct",
                translation_context: "",
                icon: "",
            },
        ],
        functions: &[
        ],
    },
];

// ---------------------------------------------------------------------------
// Local stand-in model for the RNA meta-types (Struct, Property and its
// refinements, Function, EnumPropertyItem, BlenderRNA, primitives) and
// the default library-override diff/store/apply callbacks. The model
// structs carry the same fields the runtime accessors read; override
// operations run over a local value tree standing in for PointerRNA
// data, with the operation store modelled explicitly.
// ---------------------------------------------------------------------------

/// Property types (`PropertyType`, RNA_types.hh).
pub const PROP_BOOLEAN: i32 = 0;
pub const PROP_INT: i32 = 1;
pub const PROP_FLOAT: i32 = 2;
pub const PROP_STRING: i32 = 3;
pub const PROP_ENUM: i32 = 4;
pub const PROP_POINTER: i32 = 5;
pub const PROP_COLLECTION: i32 = 6;

/// Property flags.
pub const PROP_EDITABLE: i32 = 1 << 0;
pub const PROP_ANIMATABLE: i32 = 1 << 1;
pub const PROP_PATH_OUTPUT: i32 = 1 << 2;
pub const PROP_REGISTER: i32 = 1 << 4;
pub const PROP_REGISTER_OPTIONAL: i32 = PROP_REGISTER | (1 << 5);
pub const PROP_PTR_NO_OWNERSHIP: i32 = 1 << 7;
pub const PROP_IDPROPERTY: i32 = 1 << 10;
pub const PROP_SKIP_PRESET: i32 = 1 << 11;
pub const PROP_PATH_SUPPORTS_TEMPLATES: i32 = 1 << 14;
pub const PROP_PATH_SUPPORTS_BLEND_RELATIVE: i32 = 1 << 15;
pub const PROP_LIB_EXCEPTION: i32 = 1 << 16;
pub const PROP_NEVER_NULL: i32 = 1 << 18;
pub const PROP_HIDDEN: i32 = 1 << 19;
pub const PROP_ENUM_FLAG: i32 = 1 << 21;
pub const PROP_PROPORTIONAL: i32 = 1 << 26;
pub const PROP_SKIP_SAVE: i32 = 1 << 28;
pub const PROP_TEXTEDIT_UPDATE: u32 = 1 << 31;
/// Internal property flags.
pub const PROP_INTERN_BUILTIN: i32 = 1 << 0;
/// Override flags.
pub const PROPOVERRIDE_OVERRIDABLE_LIBRARY: i32 = 1 << 0;
pub const PROPOVERRIDE_LIBRARY_INSERTION: i32 = 1 << 10;
pub const PROPOVERRIDE_NO_PROP_NAME: i32 = 1 << 11;
/// Parameter flags.
pub const PARM_REQUIRED: i32 = 1 << 0;
pub const PARM_OUTPUT: i32 = 1 << 1;
pub const PARM_PYFUNC_REGISTER_OPTIONAL: i32 = 1 << 3;
/// Function flags.
pub const FUNC_NO_SELF: i32 = 1 << 0;
pub const FUNC_USE_SELF_TYPE: i32 = 1 << 1;
pub const FUNC_REGISTER: i32 = 1 << 5;
pub const FUNC_REGISTER_OPTIONAL: i32 = FUNC_REGISTER | (1 << 6);
pub const FUNC_BUILTIN: i32 = 1 << 7;
/// Struct flags.
pub const STRUCT_ID: i32 = 1 << 0;
pub const STRUCT_PUBLIC_NAMESPACE: i32 = 1 << 9;
/// IDProperty flags.
pub const IDP_FLAG_OVERRIDABLE_LIBRARY: i32 = 1 << 0;
/// Override operation kinds (`eID_OverrideLib_Op`, DNA_ID.h).
pub const LIBOVERRIDE_OP_REPLACE: i32 = 1;
pub const LIBOVERRIDE_OP_ADD: i32 = 101;
pub const LIBOVERRIDE_OP_SUBTRACT: i32 = 102;
pub const LIBOVERRIDE_OP_MULTIPLY: i32 = 103;
pub const LIBOVERRIDE_OP_INSERT_AFTER: i32 = 201;
pub const LIBOVERRIDE_OP_INSERT_BEFORE: i32 = 202;
pub const LIBOVERRIDE_OP_FLAG_IDPOINTER_MATCH_REFERENCE: i32 = 1 << 8;
pub const LIBOVERRIDE_PROP_OP_TAG_UNUSED: i32 = 1 << 0;
/// Override compare flags/results (RNA_access.hh).
pub const RNA_OVERRIDE_COMPARE_CREATE: i32 = 1 << 16;
pub const RNA_OVERRIDE_MATCH_RESULT_CREATED: i32 = 1 << 0;
/// `RNA_MAX_ARRAY_DIMENSION`.
pub const RNA_MAX_ARRAY_DIMENSION: usize = 3;

/// Deprecation info (`DeprecatedRNA`): versions are major*100+minor.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Deprecated {
    pub note: String,
    pub version: i32,
    pub removal_version: i32,
}

/// One enum item in the runtime model.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct EnumItemModel {
    pub value: i32,
    pub identifier: String,
    pub icon: i32,
    pub name: Option<String>,
    pub description: Option<String>,
}

impl EnumItemModel {
    pub fn new(value: i32, identifier: &str, name: &str) -> Self {
        Self {
            value,
            identifier: identifier.to_string(),
            icon: 0,
            name: Some(name.to_string()),
            description: Some(String::new()),
        }
    }
    /// Separator rows have an empty identifier (`rna_enum_check_separator`).
    pub fn is_separator(&self) -> bool {
        self.identifier.is_empty()
    }
}

/// Runtime property definition (`PropertyRNA` and refinements merged).
#[derive(Debug, Clone, PartialEq)]
pub struct PropertyModel {
    pub identifier: String,
    pub name: Option<String>,
    pub description: Option<String>,
    pub translation_context: String,
    pub property_type: i32,
    pub subtype: i32,
    pub unit: i32,
    pub icon: i32,
    pub flag: i32,
    pub flag_parameter: i32,
    pub flag_override: i32,
    pub flag_internal: i32,
    /// Parent struct identifier (`srna`).
    pub srna: String,
    pub array_dims: Vec<i32>,
    pub tags: i32,
    pub deprecated: Option<Deprecated>,
    /// IDProperty-backed (custom or dynamic RNA storage).
    pub is_idprop: bool,
    pub idprop_flag: i32,
    pub is_runtime: bool,
    // Number defaults and ranges.
    pub default_bool: bool,
    pub default_int: i32,
    pub default_float: f32,
    pub default_bool_array: Vec<bool>,
    pub default_int_array: Vec<i32>,
    pub default_float_array: Vec<f32>,
    pub hard_min_int: i32,
    pub hard_max_int: i32,
    pub soft_min_int: i32,
    pub soft_max_int: i32,
    pub step_int: i32,
    pub hard_min_float: f32,
    pub hard_max_float: f32,
    pub soft_min_float: f32,
    pub soft_max_float: f32,
    pub step_float: f32,
    pub precision: i32,
    // String / enum / pointer specifics.
    pub default_string: String,
    pub maxlength: i32,
    pub default_enum: i32,
    pub enum_items: Vec<EnumItemModel>,
    pub enum_items_dynamic: bool,
    pub fixed_type: Option<String>,
}

impl Default for PropertyModel {
    fn default() -> Self {
        Self {
            identifier: String::new(),
            name: None,
            description: None,
            translation_context: String::new(),
            property_type: PROP_BOOLEAN,
            subtype: 0,
            unit: 0,
            icon: 0,
            flag: PROP_EDITABLE,
            flag_parameter: 0,
            flag_override: 0,
            flag_internal: 0,
            srna: String::new(),
            array_dims: Vec::new(),
            tags: 0,
            deprecated: None,
            is_idprop: false,
            idprop_flag: 0,
            is_runtime: false,
            default_bool: false,
            default_int: 0,
            default_float: 0.0,
            default_bool_array: Vec::new(),
            default_int_array: Vec::new(),
            default_float_array: Vec::new(),
            hard_min_int: i32::MIN,
            hard_max_int: i32::MAX,
            soft_min_int: i32::MIN,
            soft_max_int: i32::MAX,
            step_int: 1,
            hard_min_float: -f32::MAX,
            hard_max_float: f32::MAX,
            soft_min_float: -f32::MAX,
            soft_max_float: f32::MAX,
            step_float: 1.0,
            precision: 3,
            default_string: String::new(),
            maxlength: 0,
            default_enum: 0,
            enum_items: Vec::new(),
            enum_items_dynamic: false,
            fixed_type: None,
        }
    }
}

impl PropertyModel {
    pub fn new(identifier: &str, property_type: i32) -> Self {
        Self { identifier: identifier.to_string(), property_type, ..Default::default() }
    }

    /// `rna_Property_refine`: the refined meta-struct name.
    pub fn refined_type_name(&self) -> &'static str {
        match self.property_type {
            PROP_BOOLEAN => "BoolProperty",
            PROP_INT => "IntProperty",
            PROP_FLOAT => "FloatProperty",
            PROP_STRING => "StringProperty",
            PROP_ENUM => "EnumProperty",
            PROP_POINTER => "PointerProperty",
            PROP_COLLECTION => "CollectionProperty",
            _ => "Property",
        }
    }

    pub fn identifier(&self) -> &str {
        &self.identifier
    }
    pub fn name(&self) -> &str {
        self.name.as_deref().unwrap_or("")
    }
    pub fn description(&self) -> &str {
        self.description.as_deref().unwrap_or("")
    }
    pub fn is_readonly(&self) -> bool {
        self.flag & PROP_EDITABLE == 0
    }
    pub fn is_animatable(&self) -> bool {
        self.flag & PROP_ANIMATABLE != 0
    }
    /// `rna_Property_overridable_get`: IDProperties use their own flag.
    pub fn is_overridable(&self) -> bool {
        if self.is_idprop {
            self.idprop_flag & IDP_FLAG_OVERRIDABLE_LIBRARY != 0
        } else {
            self.flag_override & PROPOVERRIDE_OVERRIDABLE_LIBRARY != 0
        }
    }
    pub fn is_output(&self) -> bool {
        self.flag_parameter & PARM_OUTPUT != 0
    }
    pub fn is_required(&self) -> bool {
        self.flag_parameter & PARM_REQUIRED != 0
    }
    pub fn is_argument_optional(&self) -> bool {
        self.flag_parameter & PARM_PYFUNC_REGISTER_OPTIONAL != 0
    }
    pub fn is_never_none(&self) -> bool {
        self.flag & PROP_NEVER_NULL != 0
    }
    pub fn is_hidden(&self) -> bool {
        self.flag & PROP_HIDDEN != 0
    }
    pub fn is_skip_save(&self) -> bool {
        self.flag & PROP_SKIP_SAVE != 0
    }
    /// Skip-preset also covers hidden and skip-save properties.
    pub fn is_skip_preset(&self) -> bool {
        self.flag & (PROP_SKIP_SAVE | PROP_HIDDEN | PROP_SKIP_PRESET) != 0
    }
    pub fn is_enum_flag(&self) -> bool {
        self.flag & PROP_ENUM_FLAG != 0
    }
    pub fn is_library_editable(&self) -> bool {
        self.flag & PROP_LIB_EXCEPTION != 0
    }
    pub fn is_path_output(&self) -> bool {
        self.flag & PROP_PATH_OUTPUT != 0
    }
    pub fn is_path_supports_blend_relative(&self) -> bool {
        self.flag & PROP_PATH_SUPPORTS_BLEND_RELATIVE != 0
    }
    pub fn is_path_supports_templates(&self) -> bool {
        self.flag & PROP_PATH_SUPPORTS_TEMPLATES != 0
    }
    pub fn is_registered(&self) -> bool {
        self.flag & PROP_REGISTER != 0
    }
    pub fn is_registered_optional(&self) -> bool {
        self.flag & PROP_REGISTER_OPTIONAL != 0
    }
    pub fn is_deprecated(&self) -> bool {
        self.deprecated.is_some()
    }
    pub fn deprecated_note(&self) -> &str {
        self.deprecated.as_ref().map(|d| d.note.as_str()).unwrap_or("")
    }
    /// (major, minor, 0) like `bpy.app.version`.
    pub fn deprecated_version(&self) -> [i32; 3] {
        let version = self.deprecated.as_ref().map(|d| d.version).unwrap_or(0);
        [version / 100, version % 100, 0]
    }
    pub fn deprecated_removal_version(&self) -> [i32; 3] {
        let version = self.deprecated.as_ref().map(|d| d.removal_version).unwrap_or(0);
        [version / 100, version % 100, 0]
    }

    /// Total array length (`totarraylength`); 0 for scalars.
    pub fn array_length(&self) -> i32 {
        if self.array_dims.is_empty() {
            0
        } else {
            self.array_dims.iter().product()
        }
    }
    pub fn is_array(&self) -> bool {
        !self.array_dims.is_empty()
    }
    /// `rna_Property_array_dimensions_get`.
    pub fn array_dimensions(&self) -> [i32; RNA_MAX_ARRAY_DIMENSION] {
        let mut dimensions = [0; RNA_MAX_ARRAY_DIMENSION];
        if self.array_dims.len() > 1 {
            for (i, slot) in dimensions.iter_mut().enumerate() {
                *slot = self.array_dims.get(i).copied().unwrap_or(0);
            }
        } else {
            dimensions[0] = self.array_length();
        }
        dimensions
    }
    /// `rna_NumberProperty_default_array_get_length`.
    pub fn default_array_length(&self) -> i32 {
        self.array_length()
    }

    /// `rna_EnumProperty_default_itemf`: flag-ness must match the parent
    /// property; static items are used unless a dynamic generator with
    /// a context is available (host-supplied here as `dynamic_items`).
    pub fn enum_default_items(
        &self,
        parent_is_enum_flag: bool,
        has_context: bool,
        dynamic_items: Option<Vec<EnumItemModel>>,
    ) -> Vec<EnumItemModel> {
        if parent_is_enum_flag != self.is_enum_flag() {
            return Vec::new();
        }
        if !self.enum_items_dynamic || !has_context {
            return self.enum_items.clone();
        }
        dynamic_items.unwrap_or_else(|| self.enum_items.clone())
    }

    /// `rna_EnumProperty_items_begin`: separators are skipped.
    pub fn enum_items_visible(&self) -> Vec<&EnumItemModel> {
        self.enum_items.iter().filter(|item| !item.is_separator()).collect()
    }
    /// `rna_EnumProperty_items_ui_begin`: separators included.
    pub fn enum_items_ui(&self) -> &[EnumItemModel] {
        &self.enum_items
    }
}

/// Runtime function definition (`FunctionRNA`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FunctionModel {
    pub identifier: String,
    pub description: String,
    pub flag: i32,
    pub parameters: Vec<PropertyModel>,
}

impl FunctionModel {
    pub fn is_registered(&self) -> bool {
        self.flag & FUNC_REGISTER != 0
    }
    pub fn is_registered_optional(&self) -> bool {
        self.flag & (FUNC_REGISTER_OPTIONAL & !FUNC_REGISTER) != 0
    }
    /// `rna_Function_no_self_get` backs the `use_self` property, so it
    /// returns the inverse of the flag.
    pub fn use_self(&self) -> bool {
        self.flag & FUNC_NO_SELF == 0
    }
    pub fn use_self_type(&self) -> bool {
        self.flag & FUNC_USE_SELF_TYPE != 0
    }
    /// Parameters with builtin parameters skipped.
    pub fn visible_parameters(&self) -> Vec<&PropertyModel> {
        self.parameters
            .iter()
            .filter(|p| p.flag_internal & PROP_INTERN_BUILTIN == 0)
            .collect()
    }
}

/// Runtime struct definition (`StructRNA`); base/nested are indices
/// into the owning [`BlenderRna`] registry.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StructModel {
    pub identifier: String,
    pub name: String,
    pub description: String,
    pub translation_context: String,
    pub base: Option<usize>,
    pub nested: Option<usize>,
    pub name_property: Option<String>,
    pub flag: i32,
    pub properties: Vec<PropertyModel>,
    pub functions: Vec<FunctionModel>,
    pub property_tags: Vec<EnumItemModel>,
}

/// The `BlenderRNA` registry.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BlenderRna {
    pub structs: Vec<StructModel>,
}

impl BlenderRna {
    /// `rna_BlenderRNA_structs_length` (includes non-public structs;
    /// iteration skips them, length does not).
    pub fn structs_length(&self) -> usize {
        self.structs.len()
    }
    /// Public structs in registration order (`rna_struct_is_public`).
    pub fn public_structs(&self) -> Vec<&StructModel> {
        self.structs
            .iter()
            .filter(|s| s.flag & STRUCT_PUBLIC_NAMESPACE != 0)
            .collect()
    }
    /// `rna_BlenderRNA_structs_lookup_int`.
    pub fn structs_lookup_int(&self, index: usize) -> Option<&StructModel> {
        self.structs.get(index)
    }
    /// `rna_BlenderRNA_structs_lookup_string`.
    pub fn structs_lookup_string(&self, key: &str) -> Option<&StructModel> {
        self.structs.iter().find(|s| s.identifier == key)
    }

    /// Struct hierarchy, base first (`struct_hierarchy_get`).
    pub fn hierarchy(&self, mut index: usize) -> Vec<usize> {
        let mut chain = Vec::new();
        loop {
            chain.push(index);
            match self.structs.get(index).and_then(|s| s.base) {
                Some(base) => index = base,
                None => break,
            }
        }
        chain.reverse();
        chain
    }

    /// `rna_Struct_properties_begin/next`: properties of the whole
    /// hierarchy, base first, builtin properties skipped, then unknown
    /// IDProperties (custom data not wrapped by a dynamic RNA property
    /// and not struct-typed).
    pub fn struct_properties(
        &self,
        index: usize,
        idprops: &[PropertyModel],
    ) -> Vec<PropertyModel> {
        let mut out = Vec::new();
        for level in self.hierarchy(index) {
            for prop in &self.structs[level].properties {
                if prop.flag_internal & PROP_INTERN_BUILTIN == 0 {
                    out.push(prop.clone());
                }
            }
        }
        for idprop in idprops {
            if !self.idproperty_known(index, idprop) {
                out.push(idprop.clone());
            }
        }
        out
    }

    /// `rna_idproperty_known`.
    pub fn idproperty_known(&self, index: usize, idprop: &PropertyModel) -> bool {
        if idprop.property_type == PROP_POINTER || idprop.property_type == PROP_COLLECTION {
            // Struct-typed IDProperties are only exposed through pointer
            // property definitions.
            if idprop.is_idprop && idprop.fixed_type.is_some() {
                return true;
            }
        }
        for level in self.hierarchy(index) {
            for prop in &self.structs[level].properties {
                if prop.flag_internal & PROP_INTERN_BUILTIN == 0
                    && prop.flag & PROP_IDPROPERTY != 0
                    && prop.identifier == idprop.identifier
                {
                    return true;
                }
            }
        }
        false
    }

    /// `rna_Struct_functions_begin`: hierarchy functions, base first,
    /// builtin functions skipped.
    pub fn struct_functions(&self, index: usize) -> Vec<&FunctionModel> {
        let mut out = Vec::new();
        for level in self.hierarchy(index) {
            for func in &self.structs[level].functions {
                if func.flag & FUNC_BUILTIN == 0 {
                    out.push(func);
                }
            }
        }
        out
    }

    /// `rna_builtin_properties_lookup_string`.
    pub fn builtin_property_lookup(&self, index: usize, key: &str) -> Option<&PropertyModel> {
        for level in self.hierarchy(index).into_iter().rev() {
            if let Some(prop) = self.structs[level]
                .properties
                .iter()
                .find(|p| p.identifier == key)
            {
                return Some(prop);
            }
        }
        None
    }
}

/// Primitive value wrappers (`PrimitiveString/Int/Float/Boolean`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PrimitiveString {
    pub value: Option<String>,
}
impl PrimitiveString {
    pub fn value(&self) -> &str {
        self.value.as_deref().unwrap_or("")
    }
}
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct PrimitiveInt {
    pub value: i32,
}
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct PrimitiveFloat {
    pub value: f32,
}
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct PrimitiveBoolean {
    pub value: bool,
}

// ---------------------------------------------------------------------------
// Library override diff / store / apply over a local value tree.
// ---------------------------------------------------------------------------

/// A pointer/collection item value in the override model.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PointerValue {
    pub type_name: String,
    /// Name property value, when the type has one.
    pub name: Option<String>,
    /// ID identity for ID pointers.
    pub id: Option<usize>,
    pub is_id: bool,
    pub properties: Vec<(String, OverrideValue)>,
}

/// A property value in the override model.
#[derive(Debug, Clone, PartialEq)]
pub enum OverrideValue {
    Bool(bool),
    BoolArray(Vec<bool>),
    Int(i32),
    IntArray(Vec<i32>),
    Float(f32),
    FloatArray(Vec<f32>),
    Enum(i32),
    Text(String),
    Pointer(Option<Box<PointerValue>>),
    Collection(Vec<PointerValue>),
}

impl OverrideValue {
    pub fn property_type(&self) -> i32 {
        match self {
            OverrideValue::Bool(_) | OverrideValue::BoolArray(_) => PROP_BOOLEAN,
            OverrideValue::Int(_) | OverrideValue::IntArray(_) => PROP_INT,
            OverrideValue::Float(_) | OverrideValue::FloatArray(_) => PROP_FLOAT,
            OverrideValue::Enum(_) => PROP_ENUM,
            OverrideValue::Text(_) => PROP_STRING,
            OverrideValue::Pointer(_) => PROP_POINTER,
            OverrideValue::Collection(_) => PROP_COLLECTION,
        }
    }
}

/// One override operation (`IDOverrideLibraryPropertyOperation`).
#[derive(Debug, Clone, PartialEq)]
pub struct OverrideOperation {
    pub operation: i32,
    pub subitem_reference_name: Option<String>,
    pub subitem_local_name: Option<String>,
    pub subitem_reference_index: i32,
    pub subitem_local_index: i32,
    pub subitem_reference_id: Option<usize>,
    pub subitem_local_id: Option<usize>,
    pub flag: i32,
    pub tag: i32,
}

impl OverrideOperation {
    fn new(operation: i32) -> Self {
        Self {
            operation,
            subitem_reference_name: None,
            subitem_local_name: None,
            subitem_reference_index: -1,
            subitem_local_index: -1,
            subitem_reference_id: None,
            subitem_local_id: None,
            flag: 0,
            tag: 0,
        }
    }
}

/// One overridden property (`IDOverrideLibraryProperty`).
#[derive(Debug, Clone, PartialEq)]
pub struct OverrideProperty {
    pub rna_path: String,
    pub rna_prop_type: i32,
    pub tag: i32,
    pub operations: Vec<OverrideOperation>,
}

/// The override store (`IDOverrideLibrary` subset).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LibOverride {
    pub properties: Vec<OverrideProperty>,
}

impl LibOverride {
    pub fn property_find(&mut self, rna_path: &str) -> Option<&mut OverrideProperty> {
        self.properties.iter_mut().find(|p| p.rna_path == rna_path)
    }
    /// `BKE_lib_override_library_property_get`: (property, created).
    pub fn property_get(&mut self, rna_path: &str) -> (&mut OverrideProperty, bool) {
        if let Some(index) = self.properties.iter().position(|p| p.rna_path == rna_path) {
            return (&mut self.properties[index], false);
        }
        self.properties.push(OverrideProperty {
            rna_path: rna_path.to_string(),
            rna_prop_type: 0,
            tag: 0,
            operations: Vec::new(),
        });
        (self.properties.last_mut().unwrap(), true)
    }
}

/// Get or create an operation matching the given identity, mirroring
/// `BKE_lib_override_library_property_operation_get` with validation on.
/// Returns whether it was created.
#[allow(clippy::too_many_arguments)]
fn operation_get(
    property: &mut OverrideProperty,
    operation: i32,
    reference_name: Option<&str>,
    local_name: Option<&str>,
    reference_id: Option<usize>,
    local_id: Option<usize>,
    reference_index: i32,
    local_index: i32,
) -> bool {
    let exists = property.operations.iter().any(|op| {
        op.operation == operation
            && op.subitem_reference_name.as_deref() == reference_name
            && op.subitem_local_name.as_deref() == local_name
            && op.subitem_reference_index == reference_index
            && op.subitem_local_index == local_index
    });
    if exists {
        return false;
    }
    let mut op = OverrideOperation::new(operation);
    op.subitem_reference_name = reference_name.map(|s| s.to_string());
    op.subitem_local_name = local_name.map(|s| s.to_string());
    op.subitem_reference_id = reference_id;
    op.subitem_local_id = local_id;
    op.subitem_reference_index = reference_index;
    op.subitem_local_index = local_index;
    property.operations.push(op);
    true
}

/// Context for one diff (`RNAPropertyOverrideDiffContext` subset).
#[derive(Debug, Clone, Default)]
pub struct DiffContext {
    pub liboverride_flags: i32,
    pub rna_path: Option<String>,
    /// 0 = matching, -1/1 = ordered difference, nonzero = different.
    pub comparison: i32,
    pub report_flag: i32,
    /// Owner IDs need resync (suppresses ID-pointer match updates).
    pub owner_needs_resync: bool,
    /// Reference ID of the local ID, for match-reference checks.
    pub local_id_reference: Option<usize>,
    pub reference_id_reference: Option<usize>,
}

impl DiffContext {
    fn do_create(&self) -> bool {
        self.liboverride_flags & RNA_OVERRIDE_COMPARE_CREATE != 0 && self.rna_path.is_some()
    }
    fn create_replace(&mut self, liboverride: &mut LibOverride, property_type: i32) {
        if !self.do_create() || self.comparison == 0 {
            return;
        }
        let path = self.rna_path.clone().unwrap();
        let (property, created) = liboverride.property_get(&path);
        if created {
            operation_get(property, LIBOVERRIDE_OP_REPLACE, None, None, None, None, -1, -1);
            self.report_flag |= RNA_OVERRIDE_MATCH_RESULT_CREATED;
        }
        property.rna_prop_type = property_type;
    }
}

fn compare_ordered<T: PartialOrd>(a: T, b: T) -> i32 {
    if a < b {
        -1
    } else if a > b {
        1
    } else {
        0
    }
}

/// Validation result for pointer diffing
/// (`rna_property_override_diff_propptr_validate_diffing`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PointerDiffValidation {
    pub is_valid_for_diffing: bool,
    pub is_id: bool,
    pub is_null: bool,
    pub is_type_diff: bool,
    pub name_a: Option<String>,
    pub name_b: Option<String>,
    pub id_a: Option<usize>,
    pub id_b: Option<usize>,
}

pub fn validate_pointer_diffing(
    a: Option<&PointerValue>,
    b: Option<&PointerValue>,
    no_ownership: bool,
    no_prop_name: bool,
    do_force_name: bool,
    use_id_pointer: bool,
) -> PointerDiffValidation {
    let is_same_type = match (a, b) {
        (Some(a), Some(b)) => a.type_name == b.type_name,
        _ => false,
    };
    let mut out = PointerDiffValidation { is_valid_for_diffing: true, ..Default::default() };
    match a {
        None => {
            out.is_null = true;
            if let Some(b) = b {
                out.is_id = b.is_id;
                out.is_type_diff = !is_same_type;
            }
            out.is_valid_for_diffing = false;
        }
        Some(a) => {
            out.is_id = a.is_id;
            out.is_null = b.is_none();
            out.is_type_diff = !is_same_type;
            out.is_valid_for_diffing =
                !((out.is_id && no_ownership) || out.is_null || out.is_type_diff);
        }
    }
    if !no_prop_name && (out.is_valid_for_diffing || do_force_name) {
        out.name_a = a.and_then(|a| a.name.clone());
        out.name_b = b.and_then(|b| b.name.clone());
        if use_id_pointer && out.is_id {
            out.id_a = a.and_then(|a| a.id);
            out.id_b = b.and_then(|b| b.id);
        }
        if let (Some(name_a), Some(name_b)) = (&out.name_a, &out.name_b) {
            if out.id_a != out.id_b || name_a != name_b {
                out.is_valid_for_diffing = false;
            }
        }
    }
    out
}

/// Recursive struct equality for pointer contents: same property names
/// with equal values (the local stand-in for `RNA_struct_equals` /
/// `RNA_struct_override_matches` without operation creation).
pub fn pointer_values_equal(a: &PointerValue, b: &PointerValue) -> bool {
    if a.type_name != b.type_name || a.properties.len() != b.properties.len() {
        return false;
    }
    a.properties.iter().zip(b.properties.iter()).all(|((name_a, value_a), (name_b, value_b))| {
        name_a == name_b && values_equal(value_a, value_b)
    })
}

pub fn values_equal(a: &OverrideValue, b: &OverrideValue) -> bool {
    match (a, b) {
        (OverrideValue::Pointer(Some(a)), OverrideValue::Pointer(Some(b))) => {
            pointer_values_equal(a, b)
        }
        (OverrideValue::Collection(a), OverrideValue::Collection(b)) => {
            a.len() == b.len() && a.iter().zip(b.iter()).all(|(x, y)| pointer_values_equal(x, y))
        }
        _ => a == b,
    }
}

/// Diff one property value pair (`rna_property_override_diff_default`
/// plus the pointer helper). `a` is local, `b` is reference.
/// `has_apply_cb` and `flag_override` come from the property definition.
#[allow(clippy::too_many_arguments)]
pub fn override_diff_default(
    ctx: &mut DiffContext,
    liboverride: Option<&mut LibOverride>,
    identifier: &str,
    a: &OverrideValue,
    b: &OverrideValue,
    no_ownership: bool,
    has_apply_cb: bool,
    flag_override: i32,
) {
    let property_type = a.property_type();
    match (a, b) {
        (OverrideValue::Bool(x), OverrideValue::Bool(y)) => {
            ctx.comparison = compare_ordered(*x, *y);
        }
        (OverrideValue::BoolArray(x), OverrideValue::BoolArray(y)) => {
            ctx.comparison = if x == y { 0 } else { 1 };
        }
        (OverrideValue::Int(x), OverrideValue::Int(y)) => {
            ctx.comparison = compare_ordered(*x, *y);
        }
        (OverrideValue::IntArray(x), OverrideValue::IntArray(y)) => {
            ctx.comparison = if x == y { 0 } else { 1 };
        }
        (OverrideValue::Float(x), OverrideValue::Float(y)) => {
            ctx.comparison = compare_ordered(*x, *y);
        }
        (OverrideValue::FloatArray(x), OverrideValue::FloatArray(y)) => {
            ctx.comparison = if x == y { 0 } else { 1 };
        }
        (OverrideValue::Enum(x), OverrideValue::Enum(y)) => {
            ctx.comparison = i32::from(x != y);
        }
        (OverrideValue::Text(x), OverrideValue::Text(y)) => {
            ctx.comparison = compare_ordered(x.as_str(), y.as_str());
        }
        (OverrideValue::Pointer(x), OverrideValue::Pointer(y)) => {
            if identifier == "rna_type" {
                // Meta-data, ignored.
                ctx.comparison = 0;
                return;
            }
            diff_pointer(
                ctx,
                liboverride,
                x.as_deref(),
                y.as_deref(),
                property_type,
                no_ownership,
                true,
                false,
                false,
                has_apply_cb,
                -1,
                -1,
            );
            return;
        }
        (OverrideValue::Collection(x), OverrideValue::Collection(y)) => {
            diff_collection(ctx, liboverride, x, y, no_ownership, has_apply_cb, flag_override);
            return;
        }
        _ => {
            ctx.comparison = 1;
            return;
        }
    }
    if let Some(liboverride) = liboverride {
        ctx.create_replace(liboverride, property_type);
    }
}

/// Pointer/collection-item diff (`rna_property_override_diff_propptr`).
#[allow(clippy::too_many_arguments)]
fn diff_pointer(
    ctx: &mut DiffContext,
    mut liboverride: Option<&mut LibOverride>,
    a: Option<&PointerValue>,
    b: Option<&PointerValue>,
    property_type: i32,
    no_ownership: bool,
    no_prop_name: bool,
    do_force_name: bool,
    use_id_pointer: bool,
    has_apply_cb: bool,
    index_a: i32,
    index_b: i32,
) {
    let validation = validate_pointer_diffing(
        a,
        b,
        no_ownership,
        no_prop_name,
        do_force_name,
        use_id_pointer,
    );
    let do_create = liboverride.is_some()
        && (validation.is_id || has_apply_cb)
        && ctx.do_create();
    if liboverride.is_none() {
        ctx.comparison = if no_ownership
            || validation.is_null
            || validation.is_type_diff
            || !validation.is_valid_for_diffing
        {
            i32::from(a.map(|p| p.id) != b.map(|p| p.id) || a.is_some() != b.is_some())
        } else {
            i32::from(!pointer_values_equal(a.unwrap(), b.unwrap()))
        };
        return;
    }
    let liboverride = liboverride.as_deref_mut().unwrap();
    if no_ownership || validation.is_null || validation.is_type_diff || !validation.is_valid_for_diffing {
        // Compare the pointers themselves, not their contents.
        ctx.comparison = i32::from(
            a.map(|p| (p.id, &p.type_name)) != b.map(|p| (p.id, &p.type_name)),
        );
        if do_create && ctx.comparison != 0 {
            let path = ctx.rna_path.clone().unwrap();
            let (property, created) = liboverride.property_get(&path);
            if created || property.rna_prop_type == 0 {
                property.rna_prop_type = property_type;
            }
            let has_identity = created
                || validation.name_a.as_deref().is_some_and(|n| !n.is_empty())
                || validation.name_b.as_deref().is_some_and(|n| !n.is_empty())
                || index_a != -1
                || index_b != -1;
            if has_identity {
                let op_created = operation_get(
                    property,
                    LIBOVERRIDE_OP_REPLACE,
                    validation.name_b.as_deref(),
                    validation.name_a.as_deref(),
                    validation.id_b,
                    validation.id_a,
                    index_b,
                    index_a,
                );
                property.tag &= !LIBOVERRIDE_PROP_OP_TAG_UNUSED;
                if op_created {
                    ctx.report_flag |= RNA_OVERRIDE_MATCH_RESULT_CREATED;
                }
            } else {
                for op in &mut property.operations {
                    op.tag |= LIBOVERRIDE_PROP_OP_TAG_UNUSED;
                }
            }
            if validation.is_id && no_ownership {
                // Track whether the ID pointer still matches its reference.
                let id_a = a.and_then(|p| p.id);
                let id_b = b.and_then(|p| p.id);
                if let Some(op) = property.operations.last_mut() {
                    op.tag &= !LIBOVERRIDE_PROP_OP_TAG_UNUSED;
                    if id_a.is_none() || id_b.is_none() {
                        op.flag &= !LIBOVERRIDE_OP_FLAG_IDPOINTER_MATCH_REFERENCE;
                    } else if ctx.owner_needs_resync {
                        // Leave the match status untouched.
                    } else if ctx.local_id_reference == id_b
                        || ctx.reference_id_reference == id_a
                    {
                        op.flag |= LIBOVERRIDE_OP_FLAG_IDPOINTER_MATCH_REFERENCE;
                    } else {
                        op.flag &= !LIBOVERRIDE_OP_FLAG_IDPOINTER_MATCH_REFERENCE;
                    }
                }
            }
        }
    } else {
        // Owned, same-type pointers: compare contents under the
        // extended path (name or index suffix when inside a collection).
        let extended_path = ctx.rna_path.as_ref().map(|path| {
            if let (Some(name_a), Some(name_b)) = (&validation.name_a, &validation.name_b) {
                if !name_a.is_empty() && !name_b.is_empty() {
                    let escaped = name_a.replace('\\', "\\\\").replace('"', "\\\"");
                    return format!("{path}[\"{escaped}\"]");
                }
            }
            if index_a != -1 {
                return format!("{path}[{index_a}]");
            }
            path.clone()
        });
        let equal = pointer_values_equal(a.unwrap(), b.unwrap());
        ctx.comparison = i32::from(!equal);
        if let Some(extended) = extended_path {
            if let Some(property) = liboverride.property_find(&extended) {
                property.tag &= !LIBOVERRIDE_PROP_OP_TAG_UNUSED;
            }
        }
    }
}

/// Collection diff with optional insertion operations.
fn diff_collection(
    ctx: &mut DiffContext,
    mut liboverride: Option<&mut LibOverride>,
    a: &[PointerValue],
    b: &[PointerValue],
    no_ownership: bool,
    has_apply_cb: bool,
    flag_override: i32,
) {
    let no_prop_name = flag_override & PROPOVERRIDE_NO_PROP_NAME != 0;
    let do_create = liboverride.is_some() && ctx.do_create();
    let use_insertion =
        has_apply_cb && do_create && flag_override & PROPOVERRIDE_LIBRARY_INSERTION != 0;
    if use_insertion {
        // Existing insertion operations are regenerated from scratch.
        if let (Some(liboverride), Some(path)) = (liboverride.as_deref_mut(), ctx.rna_path.clone()) {
            if let Some(property) = liboverride.property_find(&path) {
                property.operations.retain(|op| {
                    op.operation != LIBOVERRIDE_OP_INSERT_AFTER
                        && op.operation != LIBOVERRIDE_OP_INSERT_BEFORE
                });
            }
        }
    }
    let mut equals = true;
    let mut abort = false;
    let mut idx_a = 0usize;
    let mut idx_b = 0usize;
    let mut prev_name_a: Option<String> = None;
    let mut prev_id_a: Option<usize> = None;
    while idx_a < a.len() && !abort {
        loop {
            let item_a = &a[idx_a];
            let item_b = b.get(idx_b);
            let validation = if item_b.is_some() || use_insertion {
                validate_pointer_diffing(
                    Some(item_a),
                    item_b,
                    no_ownership,
                    no_prop_name,
                    !no_prop_name,
                    !no_prop_name,
                )
            } else {
                PointerDiffValidation::default()
            };
            let is_valid_for_diffing = validation.is_valid_for_diffing;
            let is_id = validation.is_id;
            let is_valid_for_insertion = use_insertion && !is_id && !is_valid_for_diffing;
            if !(is_id || is_valid_for_diffing || is_valid_for_insertion) {
                equals = false;
                abort = true;
                break;
            }
            if is_valid_for_insertion {
                if let (Some(liboverride), Some(path)) =
                    (liboverride.as_deref_mut(), ctx.rna_path.clone())
                {
                    let (property, _) = liboverride.property_get(&path);
                    operation_get(
                        property,
                        LIBOVERRIDE_OP_INSERT_AFTER,
                        if no_prop_name { None } else { prev_name_a.as_deref() },
                        if no_prop_name { None } else { validation.name_a.as_deref() },
                        prev_id_a,
                        validation.id_a,
                        idx_a as i32 - 1,
                        idx_a as i32,
                    );
                }
                equals = false;
            } else if equals || do_create {
                let mut sub_ctx = ctx.clone();
                diff_pointer(
                    &mut sub_ctx,
                    liboverride.as_deref_mut(),
                    Some(item_a),
                    item_b,
                    PROP_COLLECTION,
                    no_ownership,
                    true,
                    false,
                    false,
                    has_apply_cb,
                    idx_a as i32,
                    idx_b as i32,
                );
                ctx.report_flag |= sub_ctx.report_flag;
                equals = equals && sub_ctx.comparison == 0;
            }
            prev_name_a = validation.name_a.clone();
            prev_id_a = validation.id_a;
            if !do_create && !equals {
                abort = true;
                break;
            }
            if !(use_insertion && !(is_id || is_valid_for_diffing)) {
                break;
            }
            idx_a += 1;
            if idx_a >= a.len() {
                break;
            }
        }
        idx_a += 1;
        if idx_b < b.len() {
            idx_b += 1;
        }
    }
    equals = equals && idx_a >= a.len() && idx_b >= b.len() && !abort;
    ctx.comparison = i32::from(!equals);
}

/// Store a diff operation's operand (`rna_property_override_store_default`):
/// for add/subtract/multiply, compute the operand from local vs
/// reference, flipping add<->subtract or falling back to REPLACE when
/// the operand would leave the property range. Returns whether a
/// value was stored; `operation` may be rewritten.
pub fn override_store_default(
    operation: &mut i32,
    local: &OverrideValue,
    reference: &OverrideValue,
    storage: &mut OverrideValue,
    int_range: (i32, i32),
    float_range: (f32, f32),
    subitem_index: i32,
) -> bool {
    if ![LIBOVERRIDE_OP_ADD, LIBOVERRIDE_OP_SUBTRACT, LIBOVERRIDE_OP_MULTIPLY].contains(operation) {
        return false;
    }
    match (local, reference, storage) {
        (OverrideValue::Int(local), OverrideValue::Int(reference), OverrideValue::Int(storage)) => {
            store_int(operation, *local, *reference, storage, int_range)
        }
        (
            OverrideValue::IntArray(local),
            OverrideValue::IntArray(reference),
            OverrideValue::IntArray(storage),
        ) => {
            if subitem_index >= 0 {
                let i = subitem_index as usize;
                if i >= local.len() || i >= reference.len() || i >= storage.len() {
                    return false;
                }
                let mut slot = storage[i];
                let changed = store_int(operation, local[i], reference[i], &mut slot, int_range);
                if changed {
                    storage[i] = slot;
                }
                changed
            } else {
                store_int_array(operation, local, reference, storage, int_range)
            }
        }
        (OverrideValue::Float(local), OverrideValue::Float(reference), OverrideValue::Float(storage)) => {
            // Upstream returns true for floats even on REPLACE fallback.
            store_float(operation, *local, *reference, storage, float_range);
            true
        }
        (
            OverrideValue::FloatArray(local),
            OverrideValue::FloatArray(reference),
            OverrideValue::FloatArray(storage),
        ) => {
            if subitem_index >= 0 {
                let i = subitem_index as usize;
                if i >= local.len() || i >= reference.len() || i >= storage.len() {
                    return false;
                }
                let mut slot = storage[i];
                store_float(operation, local[i], reference[i], &mut slot, float_range);
                storage[i] = slot;
            } else {
                store_float_array(operation, local, reference, storage, float_range);
            }
            true
        }
        // Bool/enum/pointer/string/collection support no diff operation.
        _ => false,
    }
}

fn store_int(
    operation: &mut i32,
    local: i32,
    reference: i32,
    storage: &mut i32,
    range: (i32, i32),
) -> bool {
    match *operation {
        LIBOVERRIDE_OP_ADD | LIBOVERRIDE_OP_SUBTRACT => {
            let fac = if *operation == LIBOVERRIDE_OP_ADD { 1 } else { -1 };
            let mut operand = fac * (local - reference);
            if operand < range.0 || operand > range.1 {
                *operation = if *operation == LIBOVERRIDE_OP_ADD {
                    LIBOVERRIDE_OP_SUBTRACT
                } else {
                    LIBOVERRIDE_OP_ADD
                };
                operand = -operand;
                if operand < range.0 || operand > range.1 {
                    *operation = LIBOVERRIDE_OP_REPLACE;
                    return false;
                }
            }
            *storage = operand;
            true
        }
        _ => false,
    }
}

fn store_int_array(
    operation: &mut i32,
    local: &[i32],
    reference: &[i32],
    storage: &mut [i32],
    range: (i32, i32),
) -> bool {
    if ![LIBOVERRIDE_OP_ADD, LIBOVERRIDE_OP_SUBTRACT].contains(operation) {
        return false;
    }
    let fac = if *operation == LIBOVERRIDE_OP_ADD { 1 } else { -1 };
    let mut operands: Vec<i32> = local
        .iter()
        .zip(reference.iter())
        .map(|(l, r)| fac * (l - r))
        .collect();
    if operands.iter().any(|v| *v < range.0 || *v > range.1) {
        *operation = if *operation == LIBOVERRIDE_OP_ADD {
            LIBOVERRIDE_OP_SUBTRACT
        } else {
            LIBOVERRIDE_OP_ADD
        };
        for operand in &mut operands {
            *operand = -*operand;
        }
        if operands.iter().any(|v| *v < range.0 || *v > range.1) {
            *operation = LIBOVERRIDE_OP_REPLACE;
            return false;
        }
    }
    storage.copy_from_slice(&operands[..storage.len().min(operands.len())]);
    true
}

fn store_float(
    operation: &mut i32,
    local: f32,
    reference: f32,
    storage: &mut f32,
    range: (f32, f32),
) -> bool {
    match *operation {
        LIBOVERRIDE_OP_ADD | LIBOVERRIDE_OP_SUBTRACT => {
            let fac = if *operation == LIBOVERRIDE_OP_ADD { 1.0 } else { -1.0 };
            let mut operand = fac * (local - reference);
            if operand < range.0 || operand > range.1 {
                *operation = if *operation == LIBOVERRIDE_OP_ADD {
                    LIBOVERRIDE_OP_SUBTRACT
                } else {
                    LIBOVERRIDE_OP_ADD
                };
                operand = -operand;
                if operand < range.0 || operand > range.1 {
                    *operation = LIBOVERRIDE_OP_REPLACE;
                    return false;
                }
            }
            *storage = operand;
            true
        }
        LIBOVERRIDE_OP_MULTIPLY => {
            let operand = local / if reference == 0.0 { 1.0 } else { reference };
            if operand < range.0 || operand > range.1 {
                *operation = LIBOVERRIDE_OP_REPLACE;
                return false;
            }
            *storage = operand;
            true
        }
        _ => false,
    }
}

fn store_float_array(
    operation: &mut i32,
    local: &[f32],
    reference: &[f32],
    storage: &mut [f32],
    range: (f32, f32),
) -> bool {
    match *operation {
        LIBOVERRIDE_OP_ADD | LIBOVERRIDE_OP_SUBTRACT => {
            let fac = if *operation == LIBOVERRIDE_OP_ADD { 1.0 } else { -1.0 };
            let mut operands: Vec<f32> = local
                .iter()
                .zip(reference.iter())
                .map(|(l, r)| fac * (l - r))
                .collect();
            if operands.iter().any(|v| *v < range.0 || *v > range.1) {
                *operation = if *operation == LIBOVERRIDE_OP_ADD {
                    LIBOVERRIDE_OP_SUBTRACT
                } else {
                    LIBOVERRIDE_OP_ADD
                };
                for operand in &mut operands {
                    *operand = -*operand;
                }
                if operands.iter().any(|v| *v < range.0 || *v > range.1) {
                    *operation = LIBOVERRIDE_OP_REPLACE;
                    return false;
                }
            }
            storage.copy_from_slice(&operands[..storage.len().min(operands.len())]);
            true
        }
        LIBOVERRIDE_OP_MULTIPLY => {
            let operands: Vec<f32> = local
                .iter()
                .zip(reference.iter())
                .map(|(l, r)| if *r == 0.0 { *l } else { l / r })
                .collect();
            if operands.iter().any(|v| *v < range.0 || *v > range.1) {
                *operation = LIBOVERRIDE_OP_REPLACE;
                return false;
            }
            storage.copy_from_slice(&operands[..storage.len().min(operands.len())]);
            true
        }
        _ => false,
    }
}

/// Validate an enum value against a property's items: exact match, or
/// subset of the bitmask for flag enums.
pub fn validate_enum_value(property: &PropertyModel, value: i32) -> bool {
    if property.flag & PROP_ENUM_FLAG != 0 {
        let mut bitmask = 0;
        for item in &property.enum_items {
            if !item.identifier.is_empty() {
                bitmask |= item.value;
            }
        }
        value & !bitmask == 0
    } else {
        property
            .enum_items
            .iter()
            .any(|item| !item.identifier.is_empty() && item.value == value)
    }
}

/// Apply one override operation (`rna_property_override_apply_default`).
/// `dst` is modified in place; `src` is the reference value, `storage`
/// the stored operand for diff operations. Type mismatches and
/// unsupported operations return false with a report message.
#[allow(clippy::too_many_arguments)]
pub fn override_apply_default(
    operation: &OverrideOperation,
    dst: &mut OverrideValue,
    src: &OverrideValue,
    storage: Option<&OverrideValue>,
    dst_property: &PropertyModel,
    src_property: &PropertyModel,
    dst_is_idprop: bool,
    src_is_idprop: bool,
) -> Result<(), String> {
    if dst.property_type() != src.property_type() {
        return Err(format!(
            "Inconsistency between stored property type ({}) and linked reference one ({}), skipping liboverride apply",
            src.property_type(),
            dst.property_type()
        ));
    }
    let op = operation.operation;
    let unsupported = |kind: &str| -> String {
        format!("Unsupported override operation {op} on {kind}")
    };
    match (dst, src) {
        (OverrideValue::Bool(dst), OverrideValue::Bool(src)) => {
            if op != LIBOVERRIDE_OP_REPLACE {
                return Err(unsupported("boolean"));
            }
            *dst = *src;
        }
        (OverrideValue::BoolArray(dst), OverrideValue::BoolArray(src)) => {
            if op != LIBOVERRIDE_OP_REPLACE {
                return Err(unsupported("boolean array"));
            }
            apply_array(dst, src, operation, |_| Err(unsupported("boolean array")))?;
        }
        (OverrideValue::Int(dst), OverrideValue::Int(src)) => {
            let stored = match storage {
                Some(OverrideValue::Int(v)) => *v,
                _ => 0,
            };
            match op {
                LIBOVERRIDE_OP_REPLACE => *dst = *src,
                LIBOVERRIDE_OP_ADD => *dst += stored,
                LIBOVERRIDE_OP_SUBTRACT => *dst -= stored,
                _ => return Err(unsupported("integer")),
            }
        }
        (OverrideValue::IntArray(dst), OverrideValue::IntArray(src)) => {
            apply_int_array(dst, src, storage, operation)?;
        }
        (OverrideValue::Float(dst), OverrideValue::Float(src)) => {
            let stored = match storage {
                Some(OverrideValue::Float(v)) => *v,
                _ => 0.0,
            };
            match op {
                LIBOVERRIDE_OP_REPLACE => *dst = *src,
                LIBOVERRIDE_OP_ADD => *dst += stored,
                LIBOVERRIDE_OP_SUBTRACT => *dst -= stored,
                LIBOVERRIDE_OP_MULTIPLY => *dst *= stored,
                _ => return Err(unsupported("float")),
            }
        }
        (OverrideValue::FloatArray(dst), OverrideValue::FloatArray(src)) => {
            apply_float_array(dst, src, storage, operation)?;
        }
        (OverrideValue::Enum(dst), OverrideValue::Enum(src)) => {
            if op != LIBOVERRIDE_OP_REPLACE {
                return Err(unsupported("enum"));
            }
            if dst_property.identifier != src_property.identifier
                && !validate_enum_value(dst_property, *src)
            {
                return Err(
                    "The source property enum value is incompatible with the destination property"
                        .to_string(),
                );
            }
            *dst = *src;
        }
        (OverrideValue::Pointer(dst), OverrideValue::Pointer(src)) => {
            if op != LIBOVERRIDE_OP_REPLACE {
                return Err(unsupported("pointer"));
            }
            *dst = src.clone();
        }
        (OverrideValue::Text(dst), OverrideValue::Text(src)) => {
            if op != LIBOVERRIDE_OP_REPLACE {
                return Err(unsupported("string"));
            }
            *dst = src.clone();
        }
        (OverrideValue::Collection(dst), OverrideValue::Collection(src)) => {
            if !(src_is_idprop && dst_is_idprop) {
                return Err(
                    "Override operations on RNA collections require a specific override apply callback to be defined."
                        .to_string(),
                );
            }
            if op != LIBOVERRIDE_OP_INSERT_AFTER {
                return Err(unsupported("collection"));
            }
            apply_collection_insert(dst, src, operation)?;
        }
        _ => return Err(unsupported("property")),
    }
    Ok(())
}

fn apply_array<T: Copy>(
    dst: &mut [T],
    src: &[T],
    operation: &OverrideOperation,
    _unused: impl Fn(&str) -> Result<(), String>,
) -> Result<(), String> {
    let (index_dst, index_src) = array_indices(operation, dst.len());
    if index_dst < 0 {
        dst.copy_from_slice(&src[..dst.len().min(src.len())]);
    } else if (index_dst as usize) < dst.len() && (index_src as usize) < src.len() {
        dst[index_dst as usize] = src[index_src as usize];
    }
    Ok(())
}

/// Destination/source indices: a single set index serves both sides;
/// -1/-1 copies the whole array.
fn array_indices(operation: &OverrideOperation, _len: usize) -> (i32, i32) {
    let index_dst = if operation.subitem_reference_index != -1 {
        operation.subitem_reference_index
    } else {
        operation.subitem_local_index
    };
    let index_src = if operation.subitem_local_index != -1 {
        operation.subitem_local_index
    } else {
        operation.subitem_reference_index
    };
    (index_dst, index_src)
}

fn apply_int_array(
    dst: &mut [i32],
    src: &[i32],
    storage: Option<&OverrideValue>,
    operation: &OverrideOperation,
) -> Result<(), String> {
    let (index_dst, index_src) = array_indices(operation, dst.len());
    let stored: &[i32] = match storage {
        Some(OverrideValue::IntArray(values)) => values,
        _ => &[],
    };
    if index_dst < 0 {
        match operation.operation {
            LIBOVERRIDE_OP_REPLACE => {
                dst.copy_from_slice(&src[..dst.len().min(src.len())]);
            }
            LIBOVERRIDE_OP_ADD | LIBOVERRIDE_OP_SUBTRACT => {
                for (i, slot) in dst.iter_mut().enumerate() {
                    let operand = stored.get(i).copied().unwrap_or(0);
                    if operation.operation == LIBOVERRIDE_OP_ADD {
                        *slot += operand;
                    } else {
                        *slot -= operand;
                    }
                }
            }
            _ => return Err("Unsupported override operation on integer array".to_string()),
        }
    } else {
        let i = index_dst as usize;
        if i >= dst.len() {
            return Ok(());
        }
        let stored_value = stored.get(i).copied().unwrap_or(0);
        match operation.operation {
            LIBOVERRIDE_OP_REPLACE => {
                if (index_src as usize) < src.len() {
                    dst[i] = src[index_src as usize];
                }
            }
            LIBOVERRIDE_OP_ADD => dst[i] += stored_value,
            LIBOVERRIDE_OP_SUBTRACT => dst[i] -= stored_value,
            _ => return Err("Unsupported override operation on integer".to_string()),
        }
    }
    Ok(())
}

fn apply_float_array(
    dst: &mut [f32],
    src: &[f32],
    storage: Option<&OverrideValue>,
    operation: &OverrideOperation,
) -> Result<(), String> {
    let (index_dst, index_src) = array_indices(operation, dst.len());
    let stored: &[f32] = match storage {
        Some(OverrideValue::FloatArray(values)) => values,
        _ => &[],
    };
    if index_dst < 0 {
        match operation.operation {
            LIBOVERRIDE_OP_REPLACE => {
                dst.copy_from_slice(&src[..dst.len().min(src.len())]);
            }
            LIBOVERRIDE_OP_ADD | LIBOVERRIDE_OP_SUBTRACT | LIBOVERRIDE_OP_MULTIPLY => {
                for (i, slot) in dst.iter_mut().enumerate() {
                    let operand = stored.get(i).copied().unwrap_or(0.0);
                    match operation.operation {
                        LIBOVERRIDE_OP_ADD => *slot += operand,
                        LIBOVERRIDE_OP_SUBTRACT => *slot -= operand,
                        _ => *slot *= operand,
                    }
                }
            }
            _ => return Err("Unsupported override operation on float array".to_string()),
        }
    } else {
        let i = index_dst as usize;
        if i >= dst.len() {
            return Ok(());
        }
        let stored_value = stored.get(i).copied().unwrap_or(0.0);
        match operation.operation {
            LIBOVERRIDE_OP_REPLACE => {
                if (index_src as usize) < src.len() {
                    dst[i] = src[index_src as usize];
                }
            }
            LIBOVERRIDE_OP_ADD => dst[i] += stored_value,
            LIBOVERRIDE_OP_SUBTRACT => dst[i] -= stored_value,
            LIBOVERRIDE_OP_MULTIPLY => dst[i] *= stored_value,
            _ => return Err("Unsupported override operation on float".to_string()),
        }
    }
    Ok(())
}

/// IDProperty collection insertion: find the source item by name, else
/// by index, else take the first; insert its copy after the anchor.
fn apply_collection_insert(
    dst: &mut Vec<PointerValue>,
    src: &[PointerValue],
    operation: &OverrideOperation,
) -> Result<(), String> {
    let mut item_src: Option<&PointerValue> = None;
    let mut item_index_dst: Option<usize> = None;
    if let Some(local_name) = &operation.subitem_local_name {
        if !local_name.is_empty() {
            let src_found = src.iter().find(|item| item.name.as_deref() == Some(local_name));
            let anchor = operation
                .subitem_reference_name
                .as_ref()
                .and_then(|name| dst.iter().position(|item| item.name.as_deref() == Some(name)));
            if let (Some(found), Some(anchor)) = (src_found, anchor) {
                item_src = Some(found);
                item_index_dst = Some(anchor + 1);
            }
        }
    }
    if item_src.is_none() && operation.subitem_local_index >= 0 {
        let src_found = src.get(operation.subitem_local_index as usize);
        let anchor_ok = operation.subitem_reference_index >= 0
            && (operation.subitem_reference_index as usize) < dst.len();
        if let (Some(found), true) = (src_found, anchor_ok) {
            item_src = Some(found);
            item_index_dst = Some(operation.subitem_reference_index as usize + 1);
        }
    }
    if item_src.is_none() {
        if let Some(found) = src.first() {
            item_src = Some(found);
            item_index_dst = Some(0);
        }
    }
    let (Some(item), Some(index)) = (item_src, item_index_dst) else {
        return Err("Could not find collection item to insert".to_string());
    };
    let item = item.clone();
    dst.insert(index.min(dst.len()), item);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn definitions_and_enums() {
        let names: Vec<&str> = STRUCTS.iter().map(|s| s.name).collect();
        assert!(names.contains(&"Struct"));
        assert!(names.contains(&"BlenderRNA"));
        assert_eq!(struct_def("BoolProperty").unwrap().base, Some("Property"));
        assert_eq!(property_def("Property", "tags").unwrap().kind, "enum_flag");
        assert_eq!(property_def("FloatProperty", "precision").unwrap().kind, "int");
        assert!(property_def("BoolProperty", "hard_min").is_none());
        assert_eq!(
            enum_item(RNA_ENUM_PROPERTY_TYPE_ITEMS_DATA, "COLLECTION").unwrap().value,
            Some(PROP_COLLECTION)
        );
        assert_eq!(
            enum_item(RNA_ENUM_PROPERTY_SUBTYPE_ITEMS_DATA, "PASSWORD").unwrap().value,
            Some(6)
        );
        assert_eq!(
            enum_item(RNA_ENUM_PROPERTY_FLAG_ITEMS_DATA, "READ_ONLY").unwrap().value,
            Some(PROP_EDITABLE)
        );
        assert_eq!(RNA_ENUM_DUMMY_NULL_ITEMS_DATA.len(), 0);
        assert_eq!(RNA_ENUM_DUMMY_DEFAULT_ITEMS_DATA[0].identifier, "DEFAULT");
    }

    #[test]
    fn property_accessors() {
        let mut prop = PropertyModel::new("location", PROP_FLOAT);
        prop.array_dims = vec![3];
        prop.flag = PROP_ANIMATABLE | PROP_HIDDEN;
        assert!(prop.is_readonly());
        assert!(prop.is_animatable());
        assert!(prop.is_hidden());
        assert!(prop.is_skip_preset());
        assert_eq!(prop.array_length(), 3);
        assert_eq!(prop.array_dimensions(), [3, 0, 0]);
        assert_eq!(prop.refined_type_name(), "FloatProperty");
        prop.deprecated = Some(Deprecated { note: "use other".to_string(), version: 402, removal_version: 500 });
        assert!(prop.is_deprecated());
        assert_eq!(prop.deprecated_version(), [4, 2, 0]);
        assert_eq!(prop.deprecated_removal_version(), [5, 0, 0]);
        let mut matrix = PropertyModel::new("matrix", PROP_FLOAT);
        matrix.array_dims = vec![4, 4];
        assert_eq!(matrix.array_length(), 16);
        assert_eq!(matrix.array_dimensions(), [4, 4, 0]);
    }

    #[test]
    fn registry_and_inheritance() {
        let mut brna = BlenderRna::default();
        let mut base = StructModel { identifier: "ID".to_string(), flag: STRUCT_ID | STRUCT_PUBLIC_NAMESPACE, ..Default::default() };
        base.properties.push(PropertyModel::new("name", PROP_STRING));
        let mut builtin = PropertyModel::new("rna_type", PROP_POINTER);
        builtin.flag_internal = PROP_INTERN_BUILTIN;
        base.properties.push(builtin);
        brna.structs.push(base);
        let mut object = StructModel {
            identifier: "Object".to_string(),
            base: Some(0),
            flag: STRUCT_PUBLIC_NAMESPACE,
            ..Default::default()
        };
        let mut dynamic = PropertyModel::new("custom", PROP_FLOAT);
        dynamic.flag = PROP_EDITABLE | PROP_IDPROPERTY;
        object.properties.push(dynamic);
        object.functions.push(FunctionModel { identifier: "hide_set".to_string(), ..Default::default() });
        let mut builtin_func = FunctionModel { identifier: "builtin".to_string(), ..Default::default() };
        builtin_func.flag = FUNC_BUILTIN;
        object.functions.push(builtin_func);
        brna.structs.push(object);
        brna.structs.push(StructModel { identifier: "Hidden".to_string(), ..Default::default() });
        assert_eq!(brna.structs_length(), 3);
        assert_eq!(brna.public_structs().len(), 2);
        assert_eq!(brna.structs_lookup_string("Object").unwrap().identifier, "Object");
        assert!(brna.structs_lookup_int(9).is_none());
        let idprops = vec![
            PropertyModel { is_idprop: true, ..PropertyModel::new("custom", PROP_FLOAT) },
            PropertyModel { is_idprop: true, ..PropertyModel::new("other", PROP_INT) },
        ];
        let props = brna.struct_properties(1, &idprops);
        let names: Vec<&str> = props.iter().map(|p| p.identifier.as_str()).collect();
        assert_eq!(names, ["name", "custom", "other"]);
        assert_eq!(brna.struct_functions(1).len(), 1);
        assert_eq!(brna.builtin_property_lookup(1, "name").unwrap().property_type, PROP_STRING);
    }

    #[test]
    fn diff_creates_replace_operations() {
        let mut liboverride = LibOverride::default();
        let mut ctx = DiffContext {
            liboverride_flags: RNA_OVERRIDE_COMPARE_CREATE,
            rna_path: Some("location".to_string()),
            ..Default::default()
        };
        override_diff_default(
            &mut ctx,
            Some(&mut liboverride),
            "location",
            &OverrideValue::FloatArray(vec![1.0, 0.0, 0.0]),
            &OverrideValue::FloatArray(vec![0.0, 0.0, 0.0]),
            false,
            false,
            0,
        );
        assert_ne!(ctx.comparison, 0);
        assert_eq!(ctx.report_flag & RNA_OVERRIDE_MATCH_RESULT_CREATED, RNA_OVERRIDE_MATCH_RESULT_CREATED);
        let property = &liboverride.properties[0];
        assert_eq!(property.rna_prop_type, PROP_FLOAT);
        assert_eq!(property.operations[0].operation, LIBOVERRIDE_OP_REPLACE);
        // Matching values create nothing.
        let mut ctx = DiffContext {
            liboverride_flags: RNA_OVERRIDE_COMPARE_CREATE,
            rna_path: Some("scale".to_string()),
            ..Default::default()
        };
        override_diff_default(
            &mut ctx,
            Some(&mut liboverride),
            "scale",
            &OverrideValue::Int(2),
            &OverrideValue::Int(2),
            false,
            false,
            0,
        );
        assert_eq!(ctx.comparison, 0);
        assert_eq!(liboverride.properties.len(), 1);
        // Ordered comparison without an override store.
        let mut ctx = DiffContext::default();
        override_diff_default(&mut ctx, None, "x", &OverrideValue::Int(1), &OverrideValue::Int(2), false, false, 0);
        assert_eq!(ctx.comparison, -1);
    }

    #[test]
    fn diff_collection_insertion() {
        let item = |name: &str| PointerValue {
            type_name: "Constraint".to_string(),
            name: Some(name.to_string()),
            ..Default::default()
        };
        let mut liboverride = LibOverride::default();
        let mut ctx = DiffContext {
            liboverride_flags: RNA_OVERRIDE_COMPARE_CREATE,
            rna_path: Some("constraints".to_string()),
            ..Default::default()
        };
        override_diff_default(
            &mut ctx,
            Some(&mut liboverride),
            "constraints",
            &OverrideValue::Collection(vec![item("A"), item("B"), item("C")]),
            &OverrideValue::Collection(vec![item("A"), item("C")]),
            false,
            true,
            PROPOVERRIDE_LIBRARY_INSERTION,
        );
        assert_ne!(ctx.comparison, 0);
        let property = liboverride.property_find("constraints").unwrap();
        let insert = property
            .operations
            .iter()
            .find(|op| op.operation == LIBOVERRIDE_OP_INSERT_AFTER)
            .unwrap();
        assert_eq!(insert.subitem_reference_name.as_deref(), Some("A"));
        assert_eq!(insert.subitem_local_name.as_deref(), Some("B"));
    }

    #[test]
    fn store_and_apply_numeric_ops() {
        let mut operation = LIBOVERRIDE_OP_ADD;
        let mut storage = OverrideValue::Float(0.0);
        assert!(override_store_default(
            &mut operation,
            &OverrideValue::Float(3.0),
            &OverrideValue::Float(1.0),
            &mut storage,
            (i32::MIN, i32::MAX),
            (-10.0, 10.0),
            -1,
        ));
        assert_eq!(storage, OverrideValue::Float(2.0));
        // Operand out of range flips add to subtract.
        let mut operation = LIBOVERRIDE_OP_ADD;
        let mut storage = OverrideValue::Int(0);
        assert!(override_store_default(
            &mut operation,
            &OverrideValue::Int(0),
            &OverrideValue::Int(50),
            &mut storage,
            (0, 100),
            (-1.0, 1.0),
            -1,
        ));
        assert_eq!(operation, LIBOVERRIDE_OP_SUBTRACT);
        assert_eq!(storage, OverrideValue::Int(50));
        // Both directions out of range falls back to REPLACE.
        let mut operation = LIBOVERRIDE_OP_ADD;
        let mut storage = OverrideValue::Int(0);
        assert!(!override_store_default(
            &mut operation,
            &OverrideValue::Int(1000),
            &OverrideValue::Int(0),
            &mut storage,
            (0, 10),
            (-1.0, 1.0),
            -1,
        ));
        assert_eq!(operation, LIBOVERRIDE_OP_REPLACE);
        // Apply.
        let prop = PropertyModel::new("x", PROP_FLOAT);
        let mut dst = OverrideValue::Float(1.0);
        let op = OverrideOperation { operation: LIBOVERRIDE_OP_MULTIPLY, ..OverrideOperation::new(0) };
        override_apply_default(&op, &mut dst, &OverrideValue::Float(9.0), Some(&OverrideValue::Float(3.0)), &prop, &prop, false, false).unwrap();
        assert_eq!(dst, OverrideValue::Float(3.0));
        let op = OverrideOperation { operation: LIBOVERRIDE_OP_REPLACE, ..OverrideOperation::new(0) };
        override_apply_default(&op, &mut dst, &OverrideValue::Float(9.0), None, &prop, &prop, false, false).unwrap();
        assert_eq!(dst, OverrideValue::Float(9.0));
    }

    #[test]
    fn apply_enum_validation_and_collection_insert() {
        let mut dst_prop = PropertyModel::new("mode", PROP_ENUM);
        dst_prop.enum_items = vec![EnumItemModel::new(0, "A", "A"), EnumItemModel::new(1, "B", "B")];
        let src_prop = PropertyModel::new("other_mode", PROP_ENUM);
        let op = OverrideOperation { operation: LIBOVERRIDE_OP_REPLACE, ..OverrideOperation::new(0) };
        let mut dst = OverrideValue::Enum(0);
        assert!(override_apply_default(&op, &mut dst, &OverrideValue::Enum(5), None, &dst_prop, &src_prop, false, false).is_err());
        assert!(override_apply_default(&op, &mut dst, &OverrideValue::Enum(1), None, &dst_prop, &src_prop, false, false).is_ok());
        assert_eq!(dst, OverrideValue::Enum(1));
        // Collection insertion requires IDProperty collections.
        let item = |name: &str| PointerValue { name: Some(name.to_string()), ..Default::default() };
        let mut dst = OverrideValue::Collection(vec![item("A"), item("C")]);
        let src = OverrideValue::Collection(vec![item("A"), item("B"), item("C")]);
        let mut op = OverrideOperation::new(LIBOVERRIDE_OP_INSERT_AFTER);
        op.subitem_reference_name = Some("A".to_string());
        op.subitem_local_name = Some("B".to_string());
        let prop = PropertyModel::new("items", PROP_COLLECTION);
        assert!(override_apply_default(&op, &mut dst, &src, None, &prop, &prop, false, false).is_err());
        override_apply_default(&op, &mut dst, &src, None, &prop, &prop, true, true).unwrap();
        if let OverrideValue::Collection(items) = &dst {
            let names: Vec<&str> = items.iter().map(|i| i.name.as_deref().unwrap()).collect();
            assert_eq!(names, ["A", "B", "C"]);
        } else {
            panic!("expected collection");
        }
    }
}
