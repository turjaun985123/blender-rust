//! Conversion of upstream Blender file `source/blender/python/intern/bpy_rna_array.cc` (commit 7d892b4e).
//! Python bridge logic over stand-in RNA/DNA records; the CPython C-API
//! runtime itself is a named omission where noted in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/python/intern/bpy_rna_array.cc";
pub const ORIGINAL_LINES: u32 = 1112;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/module/type creation, GIL, refcounting); mathutils object creation from arrays, RNA get/set against live data";

/// Maximum array dimensions (`MAX_ARRAY_DIMENSION`).
pub const MAX_ARRAY_DIMENSION: usize = 10;
/// Stack buffer size for `contains` before heap allocation upstream.
pub const CONTAINS_STACK_LEN: usize = 32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ItemKind { Float, Int, Bool }
impl ItemKind {
    pub fn type_str(self) -> &'static str {
        match self { Self::Float => "float", Self::Int => "int", Self::Bool => "boolean" }
    }
}
/// A Python-side scalar as delivered to the converter. Float properties
/// accept any number, int only ints, bool only bools (upstream checks).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PyScalar { Float(f64), Int(i64), Bool(bool), Other }
impl PyScalar {
    pub fn check(self, kind: ItemKind) -> bool {
        match kind {
            ItemKind::Float => matches!(self, Self::Float(_) | Self::Int(_)),
            ItemKind::Int => matches!(self, Self::Int(_)),
            ItemKind::Bool => matches!(self, Self::Bool(_)),
        }
    }
    pub fn as_f64(self) -> f64 {
        match self { Self::Float(v) => v, Self::Int(v) => v as f64,
                     Self::Bool(b) => b as i32 as f64, Self::Other => 0.0 }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub enum PySeq { Scalar(PyScalar), Seq(Vec<PySeq>) }
impl PySeq {
    pub fn len(&self) -> Option<usize> {
        match self { Self::Seq(v) => Some(v.len()), Self::Scalar(_) => None }
    }
}

/// Clamp ranges carried per item kind (`ItemConvertArgData`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ItemRange { Float(f32, f32), Int(i32, i32), Bool }
pub fn convert_scalar(value: PyScalar, range: ItemRange) -> PyScalar {
    match range {
        ItemRange::Float(lo, hi) => PyScalar::Float((value.as_f64() as f32).clamp(lo, hi) as f64),
        ItemRange::Int(lo, hi) => {
            let v = match value { PyScalar::Int(i) => i as i32, _ => value.as_f64() as i32 };
            PyScalar::Int(v.clamp(lo, hi) as i64)
        }
        ItemRange::Bool => PyScalar::Bool(value.as_f64() != 0.0),
    }
}

/// `validate_array_type`: nested sequences must match `dimsize` per level
/// (dynamic arrays skip the outermost length), leaves must type-check.
pub fn validate_array_type(seq: &PySeq, dim: usize, dimsize: &[usize], is_dynamic: bool,
                           kind: ItemKind, prefix: &str) -> Result<(), String> {
    let totdim = dimsize.len();
    if dim + 1 < totdim {
        let Some(items) = (match seq { PySeq::Seq(v) => Some(v), _ => None }) else {
            return Err(format!("{prefix} expected a sequence of {}, not scalar", kind.type_str()));
        };
        for item in items {
            let Some(item_len) = item.len() else {
                return Err(format!("{prefix} expected a sequence of {}, not scalar", kind.type_str()));
            };
            if item_len != dimsize[dim + 1] {
                return Err(format!(
                    "{prefix} sequences of dimension {} should contain {} items, not {}",
                    dim + 1, dimsize[dim + 1], item_len));
            }
            validate_array_type(item, dim + 1, dimsize, is_dynamic, kind, prefix)?;
        }
        Ok(())
    } else {
        let PySeq::Seq(items) = seq else {
            return Err(format!("{prefix} expected a sequence of {}", kind.type_str()));
        };
        if !is_dynamic && dim == 0 && items.len() != dimsize[0] {
            // length itself is checked by validate_array_length upstream
        }
        for item in items {
            match item {
                PySeq::Scalar(s) if s.check(kind) => {}
                _ => return Err(format!(
                    "{prefix} expected a sequence of {}, not other", kind.type_str())),
            }
        }
        Ok(())
    }
}

/// `count_items`: total leaf count through nesting.
pub fn count_items(seq: &PySeq, dim: usize, totdim: usize) -> usize {
    match seq {
        PySeq::Seq(items) if dim + 1 < totdim =>
            items.iter().map(|i| count_items(i, dim + 1, totdim)).sum(),
        PySeq::Seq(items) => items.len(),
        PySeq::Scalar(_) => 1,
    }
}

/// `validate_array_length` + full validation; returns total item count.
pub fn validate_array(seq: &PySeq, dimsize: &[usize], is_dynamic: bool,
                      kind: ItemKind, prefix: &str) -> Result<usize, String> {
    if dimsize.is_empty() || dimsize.len() > MAX_ARRAY_DIMENSION {
        return Err(format!("{prefix} invalid array dimension"));
    }
    let Some(outer) = seq.len() else {
        return Err(format!("{prefix} expected a sequence of {}", kind.type_str()));
    };
    if !is_dynamic && outer != dimsize[0] {
        return Err(format!("{prefix} expected sequence size {}, not {}", dimsize[0], outer));
    }
    validate_array_type(seq, 0, dimsize, is_dynamic, kind, prefix)?;
    Ok(count_items(seq, 0, dimsize.len()))
}

/// Flatten validated input to converted scalars (`copy_values` order:
/// row-major, last dimension fastest).
pub fn copy_values(seq: &PySeq, range: ItemRange, out: &mut Vec<PyScalar>) {
    match seq {
        PySeq::Scalar(s) => out.push(convert_scalar(*s, range)),
        PySeq::Seq(items) => for item in items { copy_values(item, range, out); },
    }
}

/// `py_to_array`: validate then convert; dynamic (parameter) arrays may
/// change length, fixed arrays must match exactly.
pub fn py_to_array(seq: &PySeq, dimsize: &[usize], is_dynamic: bool,
                   kind: ItemKind, range: ItemRange, prefix: &str)
    -> Result<Vec<PyScalar>, String> {
    validate_array(seq, dimsize, is_dynamic, kind, prefix)?;
    let mut out = Vec::new();
    copy_values(seq, range, &mut out);
    Ok(out)
}

/// Flat index for a sub-array assignment (`py_to_array_index` arithmetic):
/// `arr[2][3]` in `arr[3][4][5]` starts at `2*4*5 + 3*5`.
pub fn flat_index(dimsize: &[usize], indices: &[usize], array_offset: usize) -> usize {
    let mut index = 0usize;
    for (level, &i) in indices.iter().enumerate() {
        let stride: usize = dimsize[level + 1..].iter().product();
        index += i * stride;
    }
    array_offset + index
}

/// `pyrna_py_from_array_index`: bounds-checked step into a multi-dim
/// array; returns (new_dim, new_offset) or the leaf flat index.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArrayStep { SubArray { dim: usize, offset: usize }, Leaf(usize) }
pub fn array_index_step(dimsize: &[usize], array_dim: usize, array_offset: usize,
                        index: i32) -> Result<ArrayStep, String> {
    let len = dimsize.get(array_dim).copied().unwrap_or(0) as i32;
    if index >= len || index < 0 { return Err("out of range".into()); }
    let index = index as usize;
    if array_dim + 1 < dimsize.len() {
        let stride: usize = dimsize[array_dim + 1..].iter().product();
        Ok(ArrayStep::SubArray { dim: array_dim + 1, offset: array_offset + index * stride })
    } else {
        Ok(ArrayStep::Leaf(array_offset + index))
    }
}

/// `pyrna_array_index`: leaf value by kind; other kinds are a TypeError.
pub fn array_leaf(kind: Option<ItemKind>, values: &[PyScalar], index: usize)
    -> Result<PyScalar, String> {
    if kind.is_none() { return Err("not an array type".into()); }
    values.get(index).copied().ok_or_else(|| "out of range".to_string())
}

/// `pyrna_array_contains_py`: 1/0/-1 protocol; empty (dynamic) arrays
/// contain nothing; multi-dimensional arrays are unsupported; a value
/// that fails conversion simply is not contained.
pub fn array_contains(values: &[PyScalar], dim_count: usize, kind: ItemKind,
                      value: PyScalar) -> i32 {
    if values.is_empty() { return 0; }
    if dim_count > 1 { return -1; }
    if !value.check(kind) && kind != ItemKind::Float { return 0; }
    let found = values.iter().any(|v| match kind {
        ItemKind::Float => v.as_f64() as f32 == value.as_f64() as f32,
        ItemKind::Int => *v == value,
        ItemKind::Bool => v.as_f64() != 0.0 && value.as_f64() != 0.0
            || v.as_f64() == 0.0 && value.as_f64() == 0.0,
    });
    if found { 1 } else { 0 }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn seq(v: Vec<PySeq>) -> PySeq { PySeq::Seq(v) }
    fn f(v: f64) -> PySeq { PySeq::Scalar(PyScalar::Float(v)) }
    #[test] fn validate_and_convert_with_clamp() {
        let input = seq(vec![seq(vec![f(0.5), f(2.0)]), seq(vec![f(-1.0), f(0.25)])]);
        let out = py_to_array(&input, &[2, 2], false, ItemKind::Float,
                              ItemRange::Float(0.0, 1.0), "test:").unwrap();
        assert_eq!(out, vec![PyScalar::Float(0.5), PyScalar::Float(1.0),
                             PyScalar::Float(0.0), PyScalar::Float(0.25)]);
        assert!(py_to_array(&input, &[3, 2], false, ItemKind::Float,
                            ItemRange::Float(0.0, 1.0), "test:").is_err());
        assert!(py_to_array(&input, &[9, 2], true, ItemKind::Float,
                            ItemRange::Float(0.0, 1.0), "test:").is_ok());
    }
    #[test] fn type_checks() {
        assert!(PyScalar::Int(1).check(ItemKind::Float));
        assert!(!PyScalar::Float(1.0).check(ItemKind::Int));
        assert!(!PyScalar::Int(1).check(ItemKind::Bool));
    }
    #[test] fn index_arithmetic() {
        assert_eq!(flat_index(&[3, 4, 5], &[2, 3], 0), 2 * 4 * 5 + 3 * 5);
        assert_eq!(array_index_step(&[3, 4, 5], 0, 0, 2).unwrap(),
                   ArrayStep::SubArray { dim: 1, offset: 40 });
        assert_eq!(array_index_step(&[3, 4, 5], 2, 55, 4).unwrap(), ArrayStep::Leaf(59));
        assert!(array_index_step(&[3], 0, 0, 3).is_err());
    }
    #[test] fn contains_protocol() {
        let values = vec![PyScalar::Int(1), PyScalar::Int(2)];
        assert_eq!(array_contains(&values, 1, ItemKind::Int, PyScalar::Int(2)), 1);
        assert_eq!(array_contains(&values, 1, ItemKind::Int, PyScalar::Int(9)), 0);
        assert_eq!(array_contains(&values, 2, ItemKind::Int, PyScalar::Int(2)), -1);
        assert_eq!(array_contains(&[], 1, ItemKind::Int, PyScalar::Int(2)), 0);
    }
}
