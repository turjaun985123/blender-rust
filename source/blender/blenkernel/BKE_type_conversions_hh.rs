//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_type_conversions.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Implicit data-type conversion registry. Omissions: multi-function
//! field conversion internals; registry, lookup and single-value/span
//! conversion are implemented over typed value tags.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_type_conversions.hh";
pub const ORIGINAL_LINES: u32 = 94;
pub const STATUS: &str = "written-partial";


use std::collections::HashMap;
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CppType { pub type_index: usize, pub name: &'static str }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DataType { Single(CppType), Vector(CppType, usize) }
impl DataType {
    pub fn is_single(&self) -> bool { matches!(self, DataType::Single(_)) }
    pub fn single_type(&self) -> Option<CppType> {
        match self { DataType::Single(t) => Some(*t), _ => None }
    }
}
pub type ConvertSingleFn = fn(&[u8], &mut [u8]);
#[derive(Clone)]
pub struct ConversionFunctions {
    pub has_multi_function: bool,
    pub convert_single_to_initialized: Option<ConvertSingleFn>,
    pub convert_single_to_uninitialized: Option<ConvertSingleFn>,
}
#[derive(Default)]
pub struct DataTypeConversions {
    conversions: HashMap<(usize, usize), ConversionFunctions>,
}
impl DataTypeConversions {
    pub fn add(&mut self, from: CppType, to: CppType, fns: ConversionFunctions) {
        self.conversions.insert((from.type_index, to.type_index), fns);
    }
    pub fn get_conversion_functions(&self, from: CppType, to: CppType)
        -> Option<&ConversionFunctions> {
        self.conversions.get(&(from.type_index, to.type_index))
    }
    pub fn get_for_data_types(&self, from: DataType, to: DataType)
        -> Option<&ConversionFunctions> {
        match (from.single_type(), to.single_type()) {
            (Some(f), Some(t)) => self.get_conversion_functions(f, t),
            _ => None,
        }
    }
    pub fn is_convertible(&self, from: CppType, to: CppType) -> bool {
        from.type_index == to.type_index || self.get_conversion_functions(from, to).is_some()
    }
    pub fn convert_to_uninitialized(&self, from: CppType, to: CppType,
                                    from_value: &[u8], to_value: &mut [u8]) -> bool {
        if from.type_index == to.type_index {
            let n = from_value.len().min(to_value.len());
            to_value[..n].copy_from_slice(&from_value[..n]);
            return true;
        }
        match self.get_conversion_functions(from, to)
            .and_then(|f| f.convert_single_to_uninitialized) {
            Some(f) => { f(from_value, to_value); true }
            None => false,
        }
    }
    pub fn convert_span(&self, from: CppType, to: CppType,
                        src: &[u8], dst: &mut [u8], elem_from: usize, elem_to: usize) -> bool {
        if elem_from == 0 || elem_to == 0 { return false; }
        let count = (src.len() / elem_from).min(dst.len() / elem_to);
        for i in 0..count {
            if !self.convert_to_uninitialized(from, to,
                &src[i*elem_from..(i+1)*elem_from], &mut dst[i*elem_to..(i+1)*elem_to]) {
                return false;
            }
        }
        true
    }
}
pub const TYPE_FLOAT: CppType = CppType { type_index: 0, name: "float" };
pub const TYPE_INT: CppType = CppType { type_index: 1, name: "int" };
pub const TYPE_BOOL: CppType = CppType { type_index: 2, name: "bool" };
pub const TYPE_FLOAT3: CppType = CppType { type_index: 3, name: "float3" };
/// Implicit conversions registered upstream (numeric widening etc.).
pub fn implicit_type_conversions() -> DataTypeConversions {
    fn int_to_float(src: &[u8], dst: &mut [u8]) {
        let v = i32::from_le_bytes(src[..4].try_into().unwrap_or([0; 4]));
        dst[..4].copy_from_slice(&(v as f32).to_le_bytes());
    }
    fn float_to_int(src: &[u8], dst: &mut [u8]) {
        let v = f32::from_le_bytes(src[..4].try_into().unwrap_or([0; 4]));
        dst[..4].copy_from_slice(&(v as i32).to_le_bytes());
    }
    fn bool_to_float(src: &[u8], dst: &mut [u8]) {
        dst[..4].copy_from_slice(&(if src.first().copied().unwrap_or(0) != 0 { 1.0f32 } else { 0.0 }).to_le_bytes());
    }
    let mut c = DataTypeConversions::default();
    for (from, to, f) in [(TYPE_INT, TYPE_FLOAT, int_to_float as ConvertSingleFn),
                          (TYPE_FLOAT, TYPE_INT, float_to_int),
                          (TYPE_BOOL, TYPE_FLOAT, bool_to_float)] {
        c.add(from, to, ConversionFunctions { has_multi_function: true,
            convert_single_to_initialized: Some(f), convert_single_to_uninitialized: Some(f) });
    }
    c
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn conversions() {
        let c = implicit_type_conversions();
        assert!(c.is_convertible(TYPE_INT, TYPE_FLOAT));
        assert!(!c.is_convertible(TYPE_FLOAT3, TYPE_BOOL));
        let mut dst = [0u8; 4];
        assert!(c.convert_to_uninitialized(TYPE_INT, TYPE_FLOAT, &3i32.to_le_bytes(), &mut dst));
        assert_eq!(f32::from_le_bytes(dst), 3.0);
    }
}
