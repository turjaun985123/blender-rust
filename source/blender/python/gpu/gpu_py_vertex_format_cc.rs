//! `GPUVertFormat` type.
//!
//! Python-bridge logic modelled over stand-in records. The CPython C-API
//! runtime and any live backend are named omissions in `STATUS`; no
//! upstream C++ is copied, only the public API shape and verified
//! constants are reproduced.

pub const ORIGINAL_PATH: &str = "source/blender/python/gpu/gpu_py_vertex_format.cc";
pub const ORIGINAL_LINES: u32 = 265;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/PyTypeObject creation, refcounting, argument parsing); live GPU backend calls (GPUVertFormat packing)";

pub const TYPE_NAME: &str = "GPUVertFormat";
pub const METHODS: &[&str] = &["attr_add"];
pub const GETSET: &[&str] = &["id"];
pub const COMP_TYPE_ITEMS: &[&str] = &["I8", "U8", "I16", "U16", "I32", "U32", "F32", "I10"];
pub const FETCH_MODE_ITEMS: &[&str] = &["FLOAT", "INT", "INT_TO_FLOAT_UNIT"];
/// Bytes per component for each component type (I10 packs into 4 bytes).
pub fn comp_size(comp_type: &str) -> Option<usize> {
    Some(match comp_type {
        "I8" | "U8" => 1,
        "I16" | "U16" => 2,
        "I32" | "U32" | "F32" | "I10" => 4,
        _ => return None,
    })
}

#[derive(Debug, Clone, PartialEq)]
pub enum VertFormatError {
    UnknownCompType(String), UnknownFetchMode(String), MaxAttrReached(usize),
    NoArguments,
}
impl VertFormatError {
    pub fn message(&self) -> String {
        match self {
            Self::UnknownCompType(t) => format!("unknown component type: {t}"),
            Self::UnknownFetchMode(m) => format!("unknown fetch mode: {m}"),
            Self::MaxAttrReached(n) => format!("Maximum attr reached {n}"),
            Self::NoArguments => "This function takes no arguments".into(),
        }
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct VertAttr {
    pub name: String, pub comp_type: String, pub comp_len: usize,
    pub fetch_mode: String,
}
impl VertAttr {
    pub fn byte_size(&self) -> usize {
        comp_size(&self.comp_type).unwrap_or(0) * self.comp_len
    }
}
/// `GPU_VERT_ATTR_MAX_LEN`, reported as "Maximum attr reached 16".
pub const GPU_VERT_ATTR_MAX_LEN: usize = 16;
/// Stand-in `GPUVertFormat`.
#[derive(Debug, Clone, PartialEq)]
pub struct GpuVertFormat {
    pub attrs: Vec<VertAttr>,
    pub max_attrs: usize,
    id: i32,
}
impl Default for GpuVertFormat {
    fn default() -> Self {
        Self { attrs: Vec::new(), max_attrs: GPU_VERT_ATTR_MAX_LEN, id: 0 }
    }
}
impl GpuVertFormat {
    pub fn new() -> Self { Self::default() }
    pub fn id(&self) -> i32 { self.id }
    /// `attr_add(id, comp_type, comp_len, fetch_mode='FLOAT')`.
    pub fn attr_add(&mut self, name: &str, comp_type: &str, comp_len: usize,
                    fetch_mode: &str) -> Result<i32, VertFormatError>
    {
        if comp_size(comp_type).is_none() {
            return Err(VertFormatError::UnknownCompType(comp_type.to_string()));
        }
        if !FETCH_MODE_ITEMS.contains(&fetch_mode) {
            return Err(VertFormatError::UnknownFetchMode(fetch_mode.to_string()));
        }
        if self.attrs.len() >= self.max_attrs {
            return Err(VertFormatError::MaxAttrReached(self.max_attrs));
        }
        self.attrs.push(VertAttr {
            name: name.to_string(), comp_type: comp_type.to_string(),
            comp_len, fetch_mode: fetch_mode.to_string(),
        });
        self.id += 1;
        Ok(self.attrs.len() as i32 - 1)
    }
    pub fn stride(&self) -> usize { self.attrs.iter().map(|a| a.byte_size()).sum() }
    pub fn attr_index(&self, name: &str) -> Option<usize> {
        self.attrs.iter().position(|a| a.name == name)
    }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn attr_add_and_stride() {
        let mut f = GpuVertFormat::new();
        assert_eq!(f.attr_add("pos", "F32", 3, "FLOAT").unwrap(), 0);
        f.attr_add("color", "U8", 4, "INT_TO_FLOAT_UNIT").unwrap();
        assert_eq!(f.stride(), 16);
        assert!(f.attr_add("x", "F64", 1, "FLOAT").is_err());
        assert!(f.attr_add("x", "F32", 1, "DOUBLE").is_err());
    }
}
