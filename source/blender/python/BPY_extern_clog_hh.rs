//! Conversion of upstream Blender file `source/blender/python/BPY_extern_clog.hh` (commit 7d892b4e).
//! Python bridge logic over stand-ins; the CPython C-API runtime itself
//! is a named omission where noted in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/python/BPY_extern_clog.hh";
pub const ORIGINAL_LINES: u32 = 21;
pub const STATUS: &str = "written";

/// Stand-in for the CLOG log reference declared upstream as
/// `extern CLG_LogRef *BPY_LOG_RNA` (defined in `bpy_interface.cc`
/// with the identifier below).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ClgLogRef {
    pub identifier: &'static str,
}

/// The RNA log channel used across the Python/RNA bridge.
pub const BPY_LOG_RNA: ClgLogRef = ClgLogRef { identifier: "bpy.rna" };

impl ClgLogRef {
    pub const fn new(identifier: &'static str) -> Self {
        Self { identifier }
    }
    /// CLOG identifiers are dot-separated lowercase namespaces.
    pub fn is_valid_identifier(&self) -> bool {
        !self.identifier.is_empty()
            && self.identifier.split('.').all(|part| {
                !part.is_empty()
                    && part.chars().all(|c| c.is_ascii_lowercase() || c == '_')
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rna_log_identifier() {
        assert_eq!(BPY_LOG_RNA.identifier, "bpy.rna");
        assert!(BPY_LOG_RNA.is_valid_identifier());
        assert!(!ClgLogRef::new("").is_valid_identifier());
        assert!(!ClgLogRef::new("bpy..rna").is_valid_identifier());
    }
}
