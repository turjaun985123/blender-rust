//! Rust port of upstream Blender file `source/blender/functions/FN_multi_function_param_type.hh`.
//! Parameter interface/category typing for multi-functions.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

pub const ORIGINAL_PATH: &str = "source/blender/functions/FN_multi_function_param_type.hh";
pub const ORIGINAL_LINES: u32 = 165;
pub const STATUS: &str = "written";

use std::any::TypeId;

/// Whether a parameter holds one value per index or a vector per index.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DataCategory { Single, Vector }

/// Stand-in for the upstream data-type descriptor: a category plus the
/// element type identity (name kept for diagnostics).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct DataType {
    category: DataCategory,
    type_name: String,
    type_id: Option<TypeId>,
}
impl DataType {
    pub fn for_single<T: 'static>() -> Self {
        Self { category: DataCategory::Single, type_name: std::any::type_name::<T>().into(), type_id: Some(TypeId::of::<T>()) }
    }
    pub fn for_vector<T: 'static>() -> Self {
        Self { category: DataCategory::Vector, type_name: std::any::type_name::<T>().into(), type_id: Some(TypeId::of::<T>()) }
    }
    /// Named (type-erased) variant, mirroring construction from a runtime type descriptor.
    pub fn named(category: DataCategory, type_name: impl Into<String>) -> Self {
        Self { category, type_name: type_name.into(), type_id: None }
    }
    pub fn category(&self) -> DataCategory { self.category }
    pub fn is_single(&self) -> bool { self.category == DataCategory::Single }
    pub fn is_vector(&self) -> bool { self.category == DataCategory::Vector }
    pub fn type_name(&self) -> &str { &self.type_name }
    pub fn to_string_repr(&self) -> String {
        match self.category {
            DataCategory::Single => self.type_name.clone(),
            DataCategory::Vector => format!("{} Vector", self.type_name),
        }
    }
}

/// The six parameter categories, in upstream declaration order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ParamCategory {
    SingleInput, VectorInput, SingleOutput, VectorOutput, SingleMutable, VectorMutable,
}

/// Direction of a parameter as seen by the function body.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum InterfaceType { Input, Output, Mutable }

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ParamType {
    interface_type: InterfaceType,
    data_type: DataType,
}
impl ParamType {
    pub fn new(interface_type: InterfaceType, data_type: DataType) -> Self {
        Self { interface_type, data_type }
    }
    pub fn for_single_input<T: 'static>() -> Self { Self::new(InterfaceType::Input, DataType::for_single::<T>()) }
    pub fn for_vector_input<T: 'static>() -> Self { Self::new(InterfaceType::Input, DataType::for_vector::<T>()) }
    pub fn for_single_output<T: 'static>() -> Self { Self::new(InterfaceType::Output, DataType::for_single::<T>()) }
    pub fn for_vector_output<T: 'static>() -> Self { Self::new(InterfaceType::Output, DataType::for_vector::<T>()) }
    pub fn for_mutable_single<T: 'static>() -> Self { Self::new(InterfaceType::Mutable, DataType::for_single::<T>()) }
    pub fn for_mutable_vector<T: 'static>() -> Self { Self::new(InterfaceType::Mutable, DataType::for_vector::<T>()) }

    pub fn data_type(&self) -> &DataType { &self.data_type }
    pub fn interface_type(&self) -> InterfaceType { self.interface_type }
    pub fn category(&self) -> ParamCategory {
        use InterfaceType::*;
        match (self.data_type.category(), self.interface_type) {
            (DataCategory::Single, Input) => ParamCategory::SingleInput,
            (DataCategory::Single, Output) => ParamCategory::SingleOutput,
            (DataCategory::Single, Mutable) => ParamCategory::SingleMutable,
            (DataCategory::Vector, Input) => ParamCategory::VectorInput,
            (DataCategory::Vector, Output) => ParamCategory::VectorOutput,
            (DataCategory::Vector, Mutable) => ParamCategory::VectorMutable,
        }
    }
    pub fn is_input_or_mutable(&self) -> bool {
        matches!(self.interface_type, InterfaceType::Input | InterfaceType::Mutable)
    }
    pub fn is_output_or_mutable(&self) -> bool {
        matches!(self.interface_type, InterfaceType::Output | InterfaceType::Mutable)
    }
    pub fn is_output(&self) -> bool { self.interface_type == InterfaceType::Output }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn categories_and_predicates() {
        let cases = [
            (ParamType::for_single_input::<f32>(), ParamCategory::SingleInput, true, false),
            (ParamType::for_vector_input::<f32>(), ParamCategory::VectorInput, true, false),
            (ParamType::for_single_output::<i32>(), ParamCategory::SingleOutput, false, true),
            (ParamType::for_vector_output::<i32>(), ParamCategory::VectorOutput, false, true),
            (ParamType::for_mutable_single::<bool>(), ParamCategory::SingleMutable, true, true),
            (ParamType::for_mutable_vector::<bool>(), ParamCategory::VectorMutable, true, true),
        ];
        for (pt, cat, inp, out) in cases {
            assert_eq!(pt.category(), cat);
            assert_eq!(pt.is_input_or_mutable(), inp);
            assert_eq!(pt.is_output_or_mutable(), out);
            assert_eq!(pt.is_output(), cat == ParamCategory::SingleOutput || cat == ParamCategory::VectorOutput);
        }
        assert!(DataType::for_vector::<f32>().to_string_repr().ends_with(" Vector"));
        assert_ne!(ParamType::for_single_input::<f32>(), ParamType::for_single_input::<i32>());
    }
}
