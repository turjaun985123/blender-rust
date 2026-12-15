//! `GPUVertBuf` type.
//!
//! Python-bridge logic modelled over stand-in records. The CPython C-API
//! runtime and any live backend are named omissions in `STATUS`; no
//! upstream C++ is copied, only the public API shape and verified
//! constants are reproduced.

pub const ORIGINAL_PATH: &str = "source/blender/python/gpu/gpu_py_vertex_buffer.cc";
pub const ORIGINAL_LINES: u32 = 434;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/PyTypeObject creation, refcounting, argument parsing); live GPU backend calls (GPUVertBuf allocation/upload)";

pub const TYPE_NAME: &str = "GPUVertBuf";
pub const METHODS: &[&str] = &["attr_fill"];
pub const GETSET: &[&str] = &["format", "id"];

#[derive(Debug, Clone, PartialEq)]
pub enum VertBufError {
    FormatIdOutOfRange(i32), StaticBufferInUse, UnknownAttribute(String),
    BadIdentifier, WrongLength { expected: usize, got: usize },
}
impl VertBufError {
    pub fn message(&self) -> String {
        match self {
            Self::FormatIdOutOfRange(id) => format!("Format id {id} out of range"),
            Self::StaticBufferInUse => "Can't fill, static buffer already in use".into(),
            Self::UnknownAttribute(n) => format!("Unknown attribute '{n}'"),
            Self::BadIdentifier => "expected int or str type as identifier".into(),
            Self::WrongLength { expected, got } =>
                format!("expected {expected} values, got {got}"),
        }
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct FormatAttr { pub name: String, pub comp_len: usize }
/// Stand-in vertex buffer over a format descriptor. Fill state models
/// the static-buffer rule: once filled and in use, refilling fails.
#[derive(Debug, Clone, PartialEq)]
pub struct GpuVertBuf {
    pub format_id: i32,
    pub attrs: Vec<FormatAttr>,
    pub vertex_count: usize,
    pub data: Vec<Vec<f32>>,
    pub in_use: bool,
}
impl GpuVertBuf {
    /// `GPUVertBuf(format, length)`; format may be given by id or object.
    pub fn new(format_id: i32, attrs: Vec<FormatAttr>, vertex_count: usize)
        -> Result<Self, VertBufError>
    {
        if format_id < 0 { return Err(VertBufError::FormatIdOutOfRange(format_id)); }
        let data = attrs.iter().map(|a| vec![0.0; vertex_count * a.comp_len]).collect();
        Ok(Self { format_id, attrs, vertex_count, data, in_use: false })
    }
    pub fn id(&self) -> i32 { self.format_id }
    fn resolve(&self, identifier: &AttrId) -> Result<usize, VertBufError> {
        match identifier {
            AttrId::Index(i) => {
                if *i >= 0 && (*i as usize) < self.attrs.len() { Ok(*i as usize) }
                else { Err(VertBufError::FormatIdOutOfRange(*i)) }
            }
            AttrId::Name(n) => self.attrs.iter().position(|a| &a.name == n)
                .ok_or_else(|| VertBufError::UnknownAttribute(n.clone())),
            AttrId::Other => Err(VertBufError::BadIdentifier),
        }
    }
    /// `attr_fill(id, data)`: id is an int index or attribute name; data
    /// is a flat sequence or sequence of per-vertex sequences upstream,
    /// flattened here before the call.
    pub fn attr_fill(&mut self, identifier: &AttrId, values: &[f32])
        -> Result<(), VertBufError>
    {
        if self.in_use { return Err(VertBufError::StaticBufferInUse); }
        let idx = self.resolve(identifier)?;
        let expected = self.vertex_count * self.attrs[idx].comp_len;
        if values.len() != expected {
            return Err(VertBufError::WrongLength { expected, got: values.len() });
        }
        self.data[idx].copy_from_slice(values);
        Ok(())
    }
    pub fn mark_in_use(&mut self) { self.in_use = true; }
}
#[derive(Debug, Clone, PartialEq)]
pub enum AttrId { Index(i32), Name(String), Other }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn fill_by_name_and_index() {
        let attrs = vec![FormatAttr { name: "pos".into(), comp_len: 3 }];
        let mut b = GpuVertBuf::new(0, attrs, 2).unwrap();
        b.attr_fill(&AttrId::Name("pos".into()), &[0.0; 6]).unwrap();
        assert!(b.attr_fill(&AttrId::Name("nope".into()), &[0.0; 6]).is_err());
        assert!(b.attr_fill(&AttrId::Other, &[0.0; 6]).is_err());
        b.mark_in_use();
        assert_eq!(b.attr_fill(&AttrId::Index(0), &[0.0; 6]),
                   Err(VertBufError::StaticBufferInUse));
    }
}
