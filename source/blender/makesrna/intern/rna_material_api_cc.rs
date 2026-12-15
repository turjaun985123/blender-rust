//! RNA API registration for `Material`.
//!
//! The upstream translation unit is intentionally empty in both its
//! runtime and definition halves: the registration entry point exists so
//! `RNA_def_material` can call it unconditionally, but it adds no
//! functions or parameters to the material struct. This port keeps that
//! exact behaviour over a local stand-in for the struct builder.

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_material_api.cc";
pub const ORIGINAL_LINES: u32 = 27;
pub const STATUS: &str = "written";

/// Minimal stand-in for an RNA struct definition being built.
///
/// Only the parts an API registration function could touch are modelled:
/// the struct identifier plus the function and parameter names that were
/// registered on it, in registration order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StructBuilder {
    pub identifier: String,
    pub functions: Vec<String>,
    pub parameters: Vec<String>,
}

impl StructBuilder {
    pub fn new(identifier: &str) -> Self {
        Self {
            identifier: identifier.to_string(),
            functions: Vec::new(),
            parameters: Vec::new(),
        }
    }

    /// Record a function registration, mirroring a builder `add_function`.
    pub fn add_function(&mut self, identifier: &str) {
        self.functions.push(identifier.to_string());
    }

    /// Record a parameter registration on the most recent function.
    pub fn add_parameter(&mut self, identifier: &str) {
        self.parameters.push(identifier.to_string());
    }
}

/// Register the material API surface.
///
/// Upstream this is a no-op (the body holds only commented-out builder
/// declarations), so the struct must come out byte-for-byte unchanged:
/// no functions, no parameters, identifier untouched.
pub fn rna_api_material(_srna: &mut StructBuilder) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registration_is_a_no_op() {
        let mut srna = StructBuilder::new("Material");
        rna_api_material(&mut srna);
        assert_eq!(srna, StructBuilder::new("Material"));
        assert!(srna.functions.is_empty());
        assert!(srna.parameters.is_empty());
    }

    #[test]
    fn registration_preserves_existing_entries() {
        let mut srna = StructBuilder::new("Material");
        srna.add_function("existing");
        srna.add_parameter("value");
        let before = srna.clone();
        rna_api_material(&mut srna);
        assert_eq!(srna, before);
    }
}
