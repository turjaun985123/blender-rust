//! Conversion of upstream Blender file `source/blender/python/bmesh/bmesh_py_ops_call.hh` (commit 7d892b4e).
//! Python bridge logic over stand-ins; the CPython C-API runtime itself
//! is a named omission where noted in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/python/bmesh/bmesh_py_ops_call.hh";
pub const ORIGINAL_LINES: u32 = 25;
pub const STATUS: &str =
    "written-partial: CPython C-API runtime (PyObject_HEAD type layout, tp_call dispatch for BPy_BMO_call)";

/// Stand-in for `BPy_BMeshOpFunc`: a callable `bmesh.ops.<opname>`
/// object. Upstream it carries only the operator name (a static string
/// from the operator definitions) after the Python object header.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct BMeshOpFunc {
    pub opname: String,
}

/// Python type name of the callable (`tp_name` upstream).
pub const TYPE_NAME: &str = "BMeshOpFunc";

impl BMeshOpFunc {
    pub fn new(opname: &str) -> Self {
        Self { opname: opname.to_string() }
    }
    /// `tp_repr`: `<BMeshOpFunc bmesh.ops.<opname>()>`, with both parts
    /// truncated to 200 chars as upstream's `%.200s` formatting does.
    pub fn repr(&self) -> String {
        format!(
            "<{} bmesh.ops.{}()>",
            truncate_200(TYPE_NAME),
            truncate_200(&self.opname)
        )
    }
    pub fn qualified_name(&self) -> String {
        format!("bmesh.ops.{}", self.opname)
    }
}

pub fn truncate_200(s: &str) -> &str {
    if s.len() <= 200 {
        s
    } else {
        // Back off to a char boundary at or below 200 bytes.
        let mut end = 200;
        while !s.is_char_boundary(end) {
            end -= 1;
        }
        &s[..end]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn repr_and_truncation() {
        let op = BMeshOpFunc::new("create_cube");
        assert_eq!(op.repr(), "<BMeshOpFunc bmesh.ops.create_cube()>");
        assert_eq!(op.qualified_name(), "bmesh.ops.create_cube");
        let long = "x".repeat(250);
        assert_eq!(truncate_200(&long).len(), 200);
    }
}
