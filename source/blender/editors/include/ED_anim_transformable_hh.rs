//! Transformable animation targets (object / pose channel) with location, rotation modes and scale blending.
//!
//! Declaration surface is modelled as definition tables plus
//! substantive logic over stand-in types; host UI/RNA/depsgraph
//! execution is recorded as `HostAction`s for the caller.

pub const ORIGINAL_PATH: &str = "source/blender/editors/include/ED_anim_transformable.hh";
pub const ORIGINAL_LINES: u32 = 268;
pub const STATUS: &str = "written-partial: transform/rotation logic over stand-ins; RNA path resolution and depsgraph evaluation recorded as actions";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AxisMutable {
    AXIS_MUTABLE_X = 1 << 0,
    AXIS_MUTABLE_Y = 1 << 1,
    AXIS_MUTABLE_Z = 1 << 2,
    AXIS_MUTABLE_ALL,
}
impl AxisMutable {
    pub const ALL: &[AxisMutable] = &[
        AxisMutable::AXIS_MUTABLE_X,
        AxisMutable::AXIS_MUTABLE_Y,
        AxisMutable::AXIS_MUTABLE_Z,
        AxisMutable::AXIS_MUTABLE_ALL,
    ];
    pub fn name(self) -> &'static str { match self {
        AxisMutable::AXIS_MUTABLE_X => "AXIS_MUTABLE_X",
        AxisMutable::AXIS_MUTABLE_Y => "AXIS_MUTABLE_Y",
        AxisMutable::AXIS_MUTABLE_Z => "AXIS_MUTABLE_Z",
        AxisMutable::AXIS_MUTABLE_ALL => "AXIS_MUTABLE_ALL",
    } }
    pub fn from_name(name: &str) -> Option<AxisMutable> {
        Self::ALL.iter().copied().find(|v| v.name() == name)
    }
    pub fn index(self) -> usize {
        Self::ALL.iter().position(|v| *v == self).unwrap_or(usize::MAX)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Type {
    POSE_BONE,
    OBJECT,
}
impl Type {
    pub const ALL: &[Type] = &[
        Type::POSE_BONE,
        Type::OBJECT,
    ];
    pub fn name(self) -> &'static str { match self {
        Type::POSE_BONE => "POSE_BONE",
        Type::OBJECT => "OBJECT",
    } }
    pub fn from_name(name: &str) -> Option<Type> {
        Self::ALL.iter().copied().find(|v| v.name() == name)
    }
    pub fn index(self) -> usize {
        Self::ALL.iter().position(|v| *v == self).unwrap_or(usize::MAX)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PropertyType {
    LOCATION,
    ROTATION,
    SCALE,
}
impl PropertyType {
    pub const ALL: &[PropertyType] = &[
        PropertyType::LOCATION,
        PropertyType::ROTATION,
        PropertyType::SCALE,
    ];
    pub fn name(self) -> &'static str { match self {
        PropertyType::LOCATION => "LOCATION",
        PropertyType::ROTATION => "ROTATION",
        PropertyType::SCALE => "SCALE",
    } }
    pub fn from_name(name: &str) -> Option<PropertyType> {
        Self::ALL.iter().copied().find(|v| v.name() == name)
    }
    pub fn index(self) -> usize {
        Self::ALL.iter().position(|v| *v == self).unwrap_or(usize::MAX)
    }
}

/// Types declared or forward-declared by the header.
pub const DECLARED_TYPES: &[(&str, &str)] = &[
    ("struct", "bPoseChannel"),
    ("struct", "bContext"),
    ("struct", "ID"),
    ("struct", "Depsgraph"),
    ("struct", "Rotation"),
    ("class", "AnimTransformable"),
];

/// One declared function/method: name, original signature text, role.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FunctionSpec {
    pub name: &'static str,
    pub signature: &'static str,
    pub category: &'static str,
}
pub const FUNCTIONS: &[FunctionSpec] = &[
    FunctionSpec { name: "converted_to_mode", signature: "Rotation converted_to_mode(eRotationModes mode, const Rotation *reference_euler = nullptr)", category: "editor" },
    FunctionSpec { name: "mirror", signature: "void mirror()", category: "editor" },
    FunctionSpec { name: "get_rotation_array_from_mode", signature: "const TransformFloatPtrs * get_rotation_array_from_mode(eRotationModes mode)", category: "editor" },
    FunctionSpec { name: "AnimTransformable", signature: "public: AnimTransformable(Object &owner_id, bPoseChannel &pchan)", category: "editor" },
    FunctionSpec { name: "AnimTransformable", signature: "explicit AnimTransformable(Object &object)", category: "editor" },
    FunctionSpec { name: "type", signature: "Type type()", category: "editor" },
    FunctionSpec { name: "owner_id", signature: "ID * owner_id()", category: "editor" },
    FunctionSpec { name: "fcurve_group_name", signature: "StringRefNull fcurve_group_name()", category: "editor" },
    FunctionSpec { name: "name", signature: "StringRefNull name()", category: "editor" },
    FunctionSpec { name: "data", signature: "template<typename T> T data()", category: "editor" },
    FunctionSpec { name: "rna_path", signature: "StringRefNull rna_path()", category: "editor" },
    FunctionSpec { name: "rna_path_to_property", signature: "std::string rna_path_to_property(PropertyType prop_type)", category: "editor" },
    FunctionSpec { name: "rna_path_to_property", signature: "std::string rna_path_to_property(const StringRef property_name)", category: "editor" },
    FunctionSpec { name: "rna_path_to_rotation", signature: "std::string rna_path_to_rotation(eRotationModes rotation_mode)", category: "editor" },
    FunctionSpec { name: "rna_path_to_rotation_mode", signature: "std::string rna_path_to_rotation_mode()", category: "editor" },
    FunctionSpec { name: "get_rotation", signature: "Rotation get_rotation()", category: "editor" },
    FunctionSpec { name: "get_rotation_for_mode", signature: "Rotation get_rotation_for_mode(eRotationModes mode)", category: "editor" },
    FunctionSpec { name: "set_rotation", signature: "void set_rotation(const Rotation &rotation)", category: "editor" },
    FunctionSpec { name: "get_rotation_mode", signature: "eRotationModes get_rotation_mode()", category: "editor" },
    FunctionSpec { name: "set_rotation_mode", signature: "void set_rotation_mode(eRotationModes mode)", category: "editor" },
    FunctionSpec { name: "blend_rotation_to", signature: "void blend_rotation_to(const Rotation &target, float factor, AxisMutable axis_flag)", category: "editor" },
    FunctionSpec { name: "get_property", signature: "TransformFloats get_property(PropertyType prop_type)", category: "editor" },
    FunctionSpec { name: "set_property", signature: "void set_property(PropertyType prop_type, Span<float> values, AxisMutable axis_flag)", category: "editor" },
    FunctionSpec { name: "blend_property_to", signature: "void blend_property_to(PropertyType prop_type, Span<float> target, float factor, AxisMutable axis_flag)", category: "editor" },
    FunctionSpec { name: "blend_property_to", signature: "void blend_property_to(PropertyType prop_type, float target, float factor, AxisMutable axis_flag)", category: "editor" },
    FunctionSpec { name: "get_world_space", signature: "float4x4 get_world_space(const Depsgraph &depsgraph)", category: "editor" },
    FunctionSpec { name: "world_to_local", signature: "float4x4 world_to_local(const Depsgraph &depsgraph, const float4x4 &world_matrix)", category: "editor" },
    FunctionSpec { name: "identity_rotation", signature: "Rotation identity_rotation(eRotationModes mode)", category: "editor" },
    FunctionSpec { name: "rotation_interpolated", signature: "Rotation rotation_interpolated(const Rotation &a, const Rotation &b, float factor)", category: "editor" },
    FunctionSpec { name: "property_interpolated", signature: "Array<float> property_interpolated(Span<float> a, Span<float> b, float factor)", category: "editor" },
    FunctionSpec { name: "selected_transformables_from_context", signature: "Vector<AnimTransformable> selected_transformables_from_context(bContext &C)", category: "selection" },
];

pub fn find_function(name: &str) -> Option<&'static FunctionSpec> {
    FUNCTIONS.iter().find(|f| f.name == name)
}
pub fn functions_in_category(category: &str) -> Vec<&'static FunctionSpec> {
    FUNCTIONS.iter().filter(|f| f.category == category).collect()
}

/// Host-side effect recorded instead of performed (UI/RNA/depsgraph).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HostAction {
    Register(&'static str),
    Notify(&'static str),
    TagUpdate(&'static str),
}
/// Registration entry points declared by this header, as actions.
pub fn registration_actions() -> Vec<HostAction> {
    FUNCTIONS.iter()
        .filter(|f| f.category.ends_with("registration") || f.category == "menu")
        .map(|f| HostAction::Register(f.name))
        .collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RotationMode { Xyz, Xzy, Yxz, Yzx, Zxy, Zyx, AxisAngle, Quaternion }
impl RotationMode {
    pub fn component_count(self) -> usize {
        match self { RotationMode::AxisAngle | RotationMode::Quaternion => 4, _ => 3 }
    }
    pub fn is_euler(self) -> bool { self.component_count() == 3 }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rotation { pub mode: RotationMode, pub values: [f32; 4] }
impl Rotation {
    pub fn identity(mode: RotationMode) -> Self {
        let values = if mode == RotationMode::Quaternion { [1.0, 0.0, 0.0, 0.0] } else { [0.0; 4] };
        Self { mode, values }
    }
    pub fn mirror(&mut self) { for v in &mut self.values[1..] { *v = -*v; } }
    /// Convert via quaternion as the common representation (euler orders
    /// use intrinsic XYZ composition for the stand-in).
    pub fn to_quaternion(self) -> [f32; 4] {
        match self.mode {
            RotationMode::Quaternion => normalize4(self.values),
            RotationMode::AxisAngle => {
                let [w, x, y, z] = self.values;
                let s = (w * 0.5).sin();
                normalize4([ (w * 0.5).cos(), x * s, y * s, z * s ])
            }
            _ => {
                let (cx, sx) = ((self.values[0] * 0.5).cos(), (self.values[0] * 0.5).sin());
                let (cy, sy) = ((self.values[1] * 0.5).cos(), (self.values[1] * 0.5).sin());
                let (cz, sz) = ((self.values[2] * 0.5).cos(), (self.values[2] * 0.5).sin());
                normalize4([cx*cy*cz + sx*sy*sz, sx*cy*cz - cx*sy*sz,
                            cx*sy*cz + sx*cy*sz, cx*cy*sz - sx*sy*cz])
            }
        }
    }
    pub fn interpolated(self, other: Rotation, fac: f32) -> Rotation {
        let a = self.to_quaternion(); let mut b = other.to_quaternion();
        if a.iter().zip(b.iter()).map(|(x, y)| x * y).sum::<f32>() < 0.0 {
            for v in &mut b { *v = -*v; }
        }
        let mut values = [0.0; 4];
        for i in 0..4 { values[i] = a[i] + (b[i] - a[i]) * fac.clamp(0.0, 1.0); }
        Rotation { mode: RotationMode::Quaternion, values: normalize4(values) }
    }
}
fn normalize4(v: [f32; 4]) -> [f32; 4] {
    let len = v.iter().map(|x| x * x).sum::<f32>().sqrt();
    if len == 0.0 { [1.0, 0.0, 0.0, 0.0] } else { v.map(|x| x / len) }
}
#[derive(Clone, Debug)]
pub struct AnimTransformable { pub kind: Type, pub owner: String, pub bone: Option<String>,
    pub location: [f32; 3], pub rotation: Rotation, pub scale: [f32; 3], pub mutable_axes: u8 }
impl AnimTransformable {
    pub fn rna_path(&self) -> String {
        match &self.bone { Some(b) => format!("pose.bones[\"{b}\"]"), None => String::new() }
    }
    pub fn rna_path_to_property(&self, prop: PropertyType) -> String {
        let base = self.rna_path();
        let name = match prop { PropertyType::LOCATION => "location",
            PropertyType::ROTATION => "rotation_euler", PropertyType::SCALE => "scale" };
        if base.is_empty() { name.to_string() } else { format!("{base}.{name}") }
    }
    pub fn blend_property_to(&mut self, prop: PropertyType, target: [f32; 3], fac: f32) {
        let slot = match prop { PropertyType::LOCATION => &mut self.location,
            PropertyType::SCALE => &mut self.scale,
            PropertyType::ROTATION => return };
        for i in 0..3 {
            if self.mutable_axes & (1 << i) != 0 {
                slot[i] += (target[i] - slot[i]) * fac.clamp(0.0, 1.0);
            }
        }
    }
    pub fn axis_mutable(&self, axis: usize) -> bool { self.mutable_axes & (1 << axis) != 0 }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn declaration_tables_are_consistent() {
        assert!(!FUNCTIONS.is_empty());
        assert!(find_function("converted_to_mode").is_some());
        assert!(find_function("__missing__").is_none());
        assert_eq!(AxisMutable::ALL.len(), 4);
        for v in AxisMutable::ALL { assert_eq!(AxisMutable::from_name(v.name()), Some(*v)); }
        assert_eq!(Type::ALL.len(), 2);
        for v in Type::ALL { assert_eq!(Type::from_name(v.name()), Some(*v)); }
        let _ = registration_actions();
    }
}
