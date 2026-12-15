//! LLDB summary/synthetic providers for blender::VecBase, math matrices and blender::Vector.
//!
//! Converted from upstream Blender `tools/debug/lldb/blender_lldb_formatter.py` (commit 7d892b4e).
//! Execution (subprocesses, network, external tools) is recorded as
//! action/command values or supplied by caller closures; the decision
//! logic itself is implemented here.

pub const ORIGINAL_PATH: &str = "tools/debug/lldb/blender_lldb_formatter.py";
pub const ORIGINAL_LINES: u32 = 122;
pub const STATUS: &str = "written";


/// Registration commands issued by `__lldb_init_module`.
pub const INIT_COMMANDS: &[&str] = &[
    "type summary add -x \"^blender::VecBase<\" -F blender_lldb_formatter.math_vector_SummaryProvider",
    "type synthetic add -x \"^blender::(float|double)(2|3|4)x(2|3|4)$\" -l blender_lldb_formatter.math_matrix_SyntheticProvider",
    "type synthetic add -x \"^blender::Vector<\" -l blender_lldb_formatter.bli_vector_SyntheticProvider",
];

/// Summary for a math vector from its component values (`None` when a
/// component is absent): `{x, y}`, `{x, y, z}` or `{x, y, z, w}`.
pub fn math_vector_summary(components: &[Option<&str>; 4]) -> Option<String> {
    let [x, y, z, w] = components;
    if let (Some(x), Some(y), Some(z), Some(w)) = (x, y, z, w) {
        return Some(format!("{{{x}, {y}, {z}, {w}}}"));
    }
    if let (Some(x), Some(y), Some(z)) = (x, y, z) {
        return Some(format!("{{{x}, {y}, {z}}}"));
    }
    if let (Some(x), Some(y)) = (x, y) {
        return Some(format!("{{{x}, {y}}}"));
    }
    None
}

/// Matrix synthetic provider: children are the column vectors x/y/z/w.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MathMatrixProvider {
    pub type_name: String,
    pub len: usize,
}

impl MathMatrixProvider {
    /// Length from which of `w`/`z`/`y` members exist.
    pub fn new(type_name: &str, has_y: bool, has_z: bool, has_w: bool) -> Self {
        let len = if has_w {
            4
        } else if has_z {
            3
        } else if has_y {
            2
        } else {
            0
        };
        Self { type_name: type_name.to_string(), len }
    }

    pub fn num_children(&self) -> usize {
        self.len
    }

    /// Column vector type for this matrix type.
    pub fn vec_type_name(&self) -> Option<&'static str> {
        for name in [
            "blender::float4",
            "blender::float3",
            "blender::float2",
            "blender::double4",
            "blender::double3",
            "blender::double2",
        ] {
            let short = name.strip_prefix("blender::").unwrap();
            if self.type_name.contains(short) {
                return Some(name);
            }
        }
        None
    }

    /// Child member name at `index`, cast to the column vector type.
    pub fn child_at_index(&self, index: usize) -> Option<(&'static str, &'static str)> {
        let member = match index {
            0 => "x",
            1 => "y",
            2 => "z",
            3 => "w",
            _ => return None,
        };
        Some((member, self.vec_type_name()?))
    }
}

/// `blender::Vector` synthetic provider over begin/end/capacity_end.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BliVectorProvider {
    pub begin: u64,
    pub end: u64,
    pub capacity_end: u64,
    pub data_size: u64,
}

impl BliVectorProvider {
    /// Element count, 0 for null/inverted/over-capacity/misaligned
    /// storage (any inconsistency is treated as empty upstream).
    pub fn num_children(&self) -> u64 {
        if self.begin == 0 || self.end == 0 || self.capacity_end == 0 {
            return 0;
        }
        if self.begin >= self.end || self.end > self.capacity_end {
            return 0;
        }
        if self.data_size == 0 {
            return 0;
        }
        let size_in_bytes = self.end - self.begin;
        if size_in_bytes % self.data_size != 0 {
            return 0;
        }
        size_in_bytes / self.data_size
    }

    /// `(name, byte offset)` for the child at `index`.
    pub fn child_at_index(&self, index: u64) -> (String, u64) {
        (format!("[{index}]"), index * self.data_size)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn providers() {
        assert_eq!(INIT_COMMANDS.len(), 3);
        assert_eq!(
            math_vector_summary(&[Some("1"), Some("2"), Some("3"), None]).unwrap(),
            "{1, 2, 3}"
        );
        assert!(math_vector_summary(&[Some("1"), None, None, None]).is_none());
        let matrix = MathMatrixProvider::new("blender::float4x4", true, true, true);
        assert_eq!(matrix.num_children(), 4);
        assert_eq!(matrix.child_at_index(2), Some(("z", "blender::float4")));
        let vector = BliVectorProvider { begin: 0x1000, end: 0x1018, capacity_end: 0x1020, data_size: 8 };
        assert_eq!(vector.num_children(), 3);
        assert_eq!(vector.child_at_index(2), ("[2]".to_string(), 16));
        let bad = BliVectorProvider { begin: 0, end: 8, capacity_end: 8, data_size: 8 };
        assert_eq!(bad.num_children(), 0);
    }
}
