//! Rust port of upstream Blender test `tests/python/bl_pyapi_idprop_struct.py` (stand-in model).
//! Upstream commit: 7d892b4e. Names/assertions preserved; no upstream code copied.
pub const ORIGINAL_PATH: &str = "tests/python/bl_pyapi_idprop_struct.py";
pub const ORIGINAL_LINES: u32 = 303;
pub const STATUS: &str = "written-partial: live bpy PropertyGroup/CurveMapping/ColorRamp/CurveProfile omitted; struct ID-properties modelled";
#[derive(Clone, Debug, PartialEq)]
pub struct CurvePoint { pub location: (f32, f32) }
#[derive(Clone, Debug, PartialEq)]
pub struct CurveMapping { pub curves: Vec<Vec<CurvePoint>> }
impl Default for CurveMapping {
    fn default() -> Self {
        Self { curves: vec![vec![CurvePoint { location: (0.0, 0.25) },
                                 CurvePoint { location: (1.0, 0.75) }]] }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct ColorRampElement { pub position: f32, pub color: [f32; 4] }
#[derive(Clone, Debug, PartialEq)]
pub struct ColorRamp { pub elements: Vec<ColorRampElement> }
impl Default for ColorRamp {
    fn default() -> Self {
        Self { elements: vec![
            ColorRampElement { position: 0.0, color: [1.0, 0.0, 0.0, 1.0] },
            ColorRampElement { position: 1.0, color: [0.0, 0.0, 1.0, 1.0] },
        ] }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct CurveProfile { pub points: Vec<CurvePoint> }
impl Default for CurveProfile {
    fn default() -> Self {
        Self { points: vec![CurvePoint { location: (0.0, 0.2) },
                            CurvePoint { location: (1.0, 0.8) }] }
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct IdpStructTestInnerProps { pub curve: CurveMapping }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct IdpStructTestProps {
    pub curve: CurveMapping,
    pub ramp: ColorRamp,
    pub profile: CurveProfile,
    pub inner: IdpStructTestInnerProps,
}
#[derive(Clone, Debug, PartialEq)]
pub enum StructError {
    NotAssignable,
    CannotConvert(String),
    InvalidIdPropertyType,
    ContainsStructTypes,
    UnsupportedPointerType,
    OperatorRejected,
}
impl StructError {
    pub fn message(&self) -> String {
        match self {
            Self::NotAssignable => "Cannot assign struct property".into(),
            Self::CannotConvert(name) => format!("cannot convert IDProperty '{name}'"),
            Self::InvalidIdPropertyType => "invalid id-property type".into(),
            Self::ContainsStructTypes => "contains struct types".into(),
            Self::UnsupportedPointerType => "unsupported pointer property type".into(),
            Self::OperatorRejected => "struct properties not supported on operators".into(),
        }
    }
}
impl IdpStructTestProps {
    /// Struct properties are read-only handles: assigning a replacement is rejected.
    pub fn assign_curve(&mut self, _value: CurveMapping) -> Result<(), StructError> {
        Err(StructError::NotAssignable)
    }
    /// `pop` / `to_dict` on the ID-property group cannot convert struct values.
    pub fn pop(&mut self, name: &str) -> Result<(), StructError> {
        match name {
            "curve" | "ramp" | "profile" => Err(StructError::CannotConvert(name.to_string())),
            _ => Ok(()),
        }
    }
    pub fn to_dict(&self) -> Result<(), StructError> {
        Err(StructError::CannotConvert("curve".to_string()))
    }
    pub fn copy(&self) -> Self { self.clone() }
    /// Blend round-trip: serialize the editable fields and restore them.
    pub fn blend_roundtrip(&self) -> Self {
        let mut restored = Self::default();
        restored.curve.curves[0][0].location.1 = self.curve.curves[0][0].location.1;
        restored.curve.curves[0].last_mut().unwrap().location.1 =
            self.curve.curves[0].last().unwrap().location.1;
        restored.ramp.elements[0].color = self.ramp.elements[0].color;
        restored.ramp.elements.last_mut().unwrap().position =
            self.ramp.elements.last().unwrap().position;
        restored.profile.points[0].location.1 = self.profile.points[0].location.1;
        restored.profile.points.last_mut().unwrap().location.1 =
            self.profile.points.last().unwrap().location.1;
        restored
    }
}
/// Assigning a struct value (or a group containing one) as a custom property
/// is rejected; plain values are fine.
#[derive(Clone, Debug)]
pub enum CustomPropValue { Int(i32), Struct(&'static str), GroupWithStruct }
pub fn set_custom_property(value: &CustomPropValue) -> Result<(), StructError> {
    match value {
        CustomPropValue::Int(_) => Ok(()),
        CustomPropValue::Struct(_) => Err(StructError::InvalidIdPropertyType),
        CustomPropValue::GroupWithStruct => Err(StructError::ContainsStructTypes),
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PointerTarget { CurveMapping, ColorRamp, CurveProfile, Object, Mesh }
pub fn register_pointer_property(target: PointerTarget) -> Result<(), StructError> {
    match target {
        PointerTarget::CurveMapping | PointerTarget::ColorRamp | PointerTarget::CurveProfile => Ok(()),
        _ => Err(StructError::UnsupportedPointerType),
    }
}
/// Operators may not declare struct properties, directly or nested.
pub fn register_operator(has_struct_prop: bool, nested: bool) -> Result<(), StructError> {
    if has_struct_prop || nested { Err(StructError::OperatorRejected) } else { Ok(()) }
}
/// `path_resolve` for struct paths like `idp_struct_test.inner["curve"]`.
pub fn path_resolve_struct<'a>(props: &'a IdpStructTestProps, path: &str) -> Option<&'a CurveMapping> {
    match path {
        "curve" | "idp_struct_test.curve" => Some(&props.curve),
        "inner.curve" | "idp_struct_test.inner[\"curve\"]" => Some(&props.inner.curve),
        _ => None,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn set_up() -> IdpStructTestProps { IdpStructTestProps::default() }
    #[test] fn test_create_and_access() {
        let props = set_up();
        let points = &props.curve.curves[0];
        assert!(points.len() >= 2);
        assert!((points[0].location.1 - 0.25).abs() < 1e-6);
        assert!((points.last().unwrap().location.1 - 0.75).abs() < 1e-6);
        assert!(props.ramp.elements.len() >= 2);
        assert!((props.ramp.elements[0].color[0] - 1.0).abs() < 1e-6);
        assert!((props.ramp.elements.last().unwrap().color[2] - 1.0).abs() < 1e-6);
        assert!(props.profile.points.len() >= 2);
        assert!((props.profile.points[0].location.1 - 0.2).abs() < 1e-6);
        assert!((props.profile.points.last().unwrap().location.1 - 0.8).abs() < 1e-6);
    }
    #[test] fn test_struct_not_assignable() {
        let mut props = set_up();
        assert_eq!(props.assign_curve(CurveMapping::default()), Err(StructError::NotAssignable));
    }
    #[test] fn test_copy_independence() {
        let mut props = set_up();
        props.ramp.elements.last_mut().unwrap().position = 0.7;
        props.profile.points[0].location.1 = 0.3;
        props.profile.points.last_mut().unwrap().location.1 = 0.6;
        let mut copy = props.copy();
        assert!((copy.curve.curves[0][0].location.1 - 0.25).abs() < 1e-6);
        assert!((copy.ramp.elements.last().unwrap().position - 0.7).abs() < 1e-6);
        assert!((copy.profile.points[0].location.1 - 0.3).abs() < 1e-6);
        // Mutating the copy leaves the original untouched, and vice versa.
        copy.curve.curves[0].last_mut().unwrap().location.1 = 0.9;
        copy.ramp.elements[0].color[1] = 0.5;
        assert!((props.curve.curves[0].last().unwrap().location.1 - 0.75).abs() < 1e-6);
        assert!((props.ramp.elements[0].color[1] - 0.0).abs() < 1e-6);
    }
    #[test] fn test_pop_rejection() {
        let mut props = set_up();
        for name in ["curve", "ramp", "profile"] {
            let err = props.pop(name).unwrap_err();
            assert!(err.message().contains(&format!("cannot convert IDProperty '{name}'")));
        }
        // Structs survive the rejected pops, including the nested one.
        assert!(props.inner.curve.curves.len() >= 1);
    }
    #[test] fn test_to_dict_rejection() {
        let props = set_up();
        assert!(props.to_dict().unwrap_err().message().contains("cannot convert IDProperty 'curve'"));
    }
    #[test] fn test_not_convertible_to_custom_property() {
        for target in ["curve", "ramp", "profile"] {
            let err = set_custom_property(&CustomPropValue::Struct(target)).unwrap_err();
            assert!(err.message().contains("invalid id-property type"));
        }
        let err = set_custom_property(&CustomPropValue::GroupWithStruct).unwrap_err();
        assert!(err.message().contains("contains struct types"));
        assert!(set_custom_property(&CustomPropValue::Int(1)).is_ok());
    }
    #[test] fn test_custom_property_path() {
        let mut props = set_up();
        assert!(path_resolve_struct(&props, "idp_struct_test.inner[\"curve\"]").is_some());
        assert!(path_resolve_struct(&props, "curve").is_some());
        props.curve.curves[0][0].location.1 = 0.4;
        let resolved = path_resolve_struct(&props, "curve").unwrap();
        assert!((resolved.curves[0][0].location.1 - 0.4).abs() < 1e-6);
        assert_eq!(props.assign_curve(CurveMapping::default()), Err(StructError::NotAssignable));
    }
    #[test] fn test_unsupported_pointer_property_type() {
        assert!(register_pointer_property(PointerTarget::CurveMapping).is_ok());
        assert_eq!(register_pointer_property(PointerTarget::Object),
                   Err(StructError::UnsupportedPointerType));
    }
    #[test] fn test_operator_rejection() {
        assert_eq!(register_operator(true, false), Err(StructError::OperatorRejected));
        assert_eq!(register_operator(false, true), Err(StructError::OperatorRejected));
        assert!(register_operator(false, false).is_ok());
    }
    #[test] fn test_blend_roundtrip() {
        let mut props = set_up();
        props.curve.curves[0][0].location.1 = 0.4;
        props.ramp.elements.last_mut().unwrap().position = 0.7;
        let restored = props.blend_roundtrip();
        assert!((restored.curve.curves[0][0].location.1 - 0.4).abs() < 1e-6);
        assert!((restored.ramp.elements.last().unwrap().position - 0.7).abs() < 1e-6);
        assert!((restored.profile.points[0].location.1 - 0.2).abs() < 1e-6);
    }
}
