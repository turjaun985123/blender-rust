//! Rust port of upstream Blender file `source/blender/functions/FN_multi_function_signature.hh`.
//! Multi-function signature: name plus ordered parameter descriptions, and its builder.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

pub const ORIGINAL_PATH: &str = "source/blender/functions/FN_multi_function_signature.hh";
pub const ORIGINAL_LINES: u32 = 198;
pub const STATUS: &str = "written";

use std::any::TypeId;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DataCategory { Single, Vector }
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum InterfaceType { Input, Output, Mutable }

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct DataType { category: DataCategory, type_name: String, type_id: Option<TypeId> }
impl DataType {
    pub fn for_single<T: 'static>() -> Self { Self { category: DataCategory::Single, type_name: std::any::type_name::<T>().into(), type_id: Some(TypeId::of::<T>()) } }
    pub fn for_vector<T: 'static>() -> Self { Self { category: DataCategory::Vector, type_name: std::any::type_name::<T>().into(), type_id: Some(TypeId::of::<T>()) } }
    pub fn named(category: DataCategory, type_name: impl Into<String>) -> Self { Self { category, type_name: type_name.into(), type_id: None } }
    pub fn category(&self) -> DataCategory { self.category }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ParamType { interface_type: InterfaceType, data_type: DataType }
impl ParamType {
    pub fn new(interface_type: InterfaceType, data_type: DataType) -> Self { Self { interface_type, data_type } }
    pub fn interface_type(&self) -> InterfaceType { self.interface_type }
    pub fn data_type(&self) -> &DataType { &self.data_type }
}

/// Per-parameter flags. Values verified against the upstream header.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ParamFlag(pub u32);
impl ParamFlag {
    pub const NONE: Self = Self(0);
    /// The caller may leave this output uncomputed (ignored output).
    pub const SUPPORTS_UNUSED_OUTPUT: Self = Self(1 << 0);
    pub fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl std::ops::BitOr for ParamFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParamInfo {
    pub param_type: ParamType,
    pub name: String,
    pub flag: ParamFlag,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Signature {
    pub function_name: String,
    pub params: Vec<ParamInfo>,
}

/// Builds a [`Signature`] in place, mirroring the upstream builder API.
pub struct SignatureBuilder<'a> { signature: &'a mut Signature }
impl<'a> SignatureBuilder<'a> {
    pub fn new(function_name: impl Into<String>, signature: &'a mut Signature) -> Self {
        signature.function_name = function_name.into();
        Self { signature }
    }
    pub fn single_input<T: 'static>(&mut self, name: &str) { self.input(name, DataType::for_single::<T>()); }
    pub fn single_input_named(&mut self, name: &str, type_name: &str) { self.input(name, DataType::named(DataCategory::Single, type_name)); }
    pub fn vector_input<T: 'static>(&mut self, name: &str) { self.input(name, DataType::for_vector::<T>()); }
    pub fn vector_input_named(&mut self, name: &str, type_name: &str) { self.input(name, DataType::named(DataCategory::Vector, type_name)); }
    pub fn input(&mut self, name: &str, data_type: DataType) {
        self.signature.params.push(ParamInfo { param_type: ParamType::new(InterfaceType::Input, data_type), name: name.into(), flag: ParamFlag::NONE });
    }
    pub fn single_output<T: 'static>(&mut self, name: &str, flag: ParamFlag) { self.output(name, DataType::for_single::<T>(), flag); }
    pub fn single_output_named(&mut self, name: &str, type_name: &str, flag: ParamFlag) { self.output(name, DataType::named(DataCategory::Single, type_name), flag); }
    pub fn vector_output<T: 'static>(&mut self, name: &str, flag: ParamFlag) { self.output(name, DataType::for_vector::<T>(), flag); }
    pub fn vector_output_named(&mut self, name: &str, type_name: &str, flag: ParamFlag) { self.output(name, DataType::named(DataCategory::Vector, type_name), flag); }
    pub fn output(&mut self, name: &str, data_type: DataType, flag: ParamFlag) {
        self.signature.params.push(ParamInfo { param_type: ParamType::new(InterfaceType::Output, data_type), name: name.into(), flag });
    }
    pub fn single_mutable<T: 'static>(&mut self, name: &str) { self.mutable_(name, DataType::for_single::<T>()); }
    pub fn single_mutable_named(&mut self, name: &str, type_name: &str) { self.mutable_(name, DataType::named(DataCategory::Single, type_name)); }
    pub fn vector_mutable<T: 'static>(&mut self, name: &str) { self.mutable_(name, DataType::for_vector::<T>()); }
    pub fn vector_mutable_named(&mut self, name: &str, type_name: &str) { self.mutable_(name, DataType::named(DataCategory::Vector, type_name)); }
    pub fn mutable_(&mut self, name: &str, data_type: DataType) {
        self.signature.params.push(ParamInfo { param_type: ParamType::new(InterfaceType::Mutable, data_type), name: name.into(), flag: ParamFlag::NONE });
    }
    /// Append a parameter described by an existing [`ParamType`]; outputs
    /// added this way carry no flag, as upstream.
    pub fn add(&mut self, name: &str, param_type: ParamType) {
        match param_type.interface_type() {
            InterfaceType::Input => self.input(name, param_type.data_type.clone()),
            InterfaceType::Mutable => self.mutable_(name, param_type.data_type.clone()),
            InterfaceType::Output => self.output(name, param_type.data_type.clone(), ParamFlag::NONE),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn builder_orders_params() {
        let mut sig = Signature::default();
        {
            let mut b = SignatureBuilder::new("Add", &mut sig);
            b.single_input::<f32>("A");
            b.vector_input::<i32>("B");
            b.single_output::<f32>("Result", ParamFlag::SUPPORTS_UNUSED_OUTPUT);
            b.single_mutable::<bool>("Flag");
            b.add("Extra", ParamType::new(InterfaceType::Output, DataType::for_single::<i32>()));
        }
        assert_eq!(sig.function_name, "Add");
        let names: Vec<&str> = sig.params.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names, ["A", "B", "Result", "Flag", "Extra"]);
        assert!(sig.params[2].flag.contains(ParamFlag::SUPPORTS_UNUSED_OUTPUT));
        assert_eq!(sig.params[4].flag, ParamFlag::NONE);
        assert_eq!(ParamFlag::SUPPORTS_UNUSED_OUTPUT.0, 1);
    }
}
