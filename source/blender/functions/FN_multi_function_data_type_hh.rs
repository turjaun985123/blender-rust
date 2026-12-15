//! Data types describing multi-function parameters: a single element or
//! a vector of elements, each of some runtime-known element type. Only
//! these two categories exist upstream.

use std::any::TypeId;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

pub const ORIGINAL_PATH: &str = "source/blender/functions/FN_multi_function_data_type.hh";
pub const ORIGINAL_LINES: u32 = 131;
pub const STATUS: &str = "written";

/// Stand-in for the runtime type descriptor (`CPPType` upstream).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CppType {
    pub name: &'static str,
    pub size: usize,
    pub alignment: usize,
    pub is_trivial: bool,
    type_id: TypeId,
}

impl CppType {
    pub fn of<T: 'static>() -> Self {
        Self {
            name: std::any::type_name::<T>(),
            size: std::mem::size_of::<T>(),
            alignment: std::mem::align_of::<T>(),
            is_trivial: !std::mem::needs_drop::<T>(),
            type_id: TypeId::of::<T>(),
        }
    }
    pub fn named<T: 'static>(name: &'static str) -> Self {
        Self { name, ..Self::of::<T>() }
    }
    pub fn is<T: 'static>(&self) -> bool { self.type_id == TypeId::of::<T>() }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Category { Single, Vector }

/// What kind of data a multi-function parameter holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DataType { category: Category, element_type: CppType }

impl DataType {
    fn new(category: Category, element_type: CppType) -> Self {
        Self { category, element_type }
    }
    pub fn for_single(element_type: CppType) -> Self {
        Self::new(Category::Single, element_type)
    }
    pub fn for_vector(element_type: CppType) -> Self {
        Self::new(Category::Vector, element_type)
    }
    pub fn single<T: 'static>() -> Self { Self::for_single(CppType::of::<T>()) }
    pub fn vector<T: 'static>() -> Self { Self::for_vector(CppType::of::<T>()) }
    pub fn is_single(&self) -> bool { self.category == Category::Single }
    pub fn is_vector(&self) -> bool { self.category == Category::Vector }
    pub fn category(&self) -> Category { self.category }

    /// Panics unless single-element, mirroring the upstream assertion.
    pub fn single_type(&self) -> &CppType {
        assert!(self.is_single(), "single_type called on a vector data type");
        &self.element_type
    }
    /// Panics unless a vector type, mirroring the upstream assertion.
    pub fn vector_base_type(&self) -> &CppType {
        assert!(self.is_vector(), "vector_base_type called on a single data type");
        &self.element_type
    }
    pub fn element_type(&self) -> &CppType { &self.element_type }

    pub fn to_string(&self) -> String {
        match self.category {
            Category::Single => self.element_type.name.to_string(),
            Category::Vector => format!("{} Vector", self.element_type.name),
        }
    }

    /// Hash combining element type and category, as upstream.
    pub fn hash(&self) -> u64 {
        let mut hasher = DefaultHasher::new();
        self.element_type.hash(&mut hasher);
        self.category.hash(&mut hasher);
        hasher.finish()
    }
}

impl std::fmt::Display for DataType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn categories_display_and_hash() {
        let single = DataType::for_single(CppType::named::<f32>("float"));
        let vector = DataType::for_vector(CppType::named::<f32>("float"));
        assert!(single.is_single() && vector.is_vector());
        assert_eq!(single.single_type().name, "float");
        assert_eq!(vector.vector_base_type().name, "float");
        assert_eq!(single.to_string(), "float");
        assert_eq!(vector.to_string(), "float Vector");
        assert_ne!(single, vector);
        assert_ne!(single.hash(), vector.hash());
    }
    #[test]
    #[should_panic]
    fn single_type_panics_on_vector() { let _ = DataType::vector::<f32>().single_type(); }
}
