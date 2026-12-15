//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_bake_attribute_field.hh` (commit 7d892b4e).
//! Bake attribute field input whose type is resolved later.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_bake_attribute_field.hh";
pub const ORIGINAL_LINES: u32 = 37;
pub const STATUS: &str = "written-partial: fn::FieldInput base reduced to name + dummy-typed value production; full field system is FN_field.hh";

/// Parameters for producing field input values (mask size upstream).
#[derive(Clone, Copy, Debug, Default)]
pub struct GetValuesParams { pub min_array_size: usize }

/// Field input interface (duplicated minimal form).
pub trait FieldInput {
    type Dummy;
    fn get_values_for_context(&self, params: &GetValuesParams) -> Vec<Self::Dummy>;
}

/// When reading an attribute field from a bake, the type may not be
/// known immediately because it used to not be stored. It is derived
/// later when all actually existing attributes are known; until then
/// the field produces dummy `f32` values.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeferredTypeAttributeFieldInput {
    pub attribute_name: String,
}
impl DeferredTypeAttributeFieldInput {
    pub fn new(attribute_name: impl Into<String>) -> Self {
        Self { attribute_name: attribute_name.into() }
    }
}
impl FieldInput for DeferredTypeAttributeFieldInput {
    type Dummy = f32;
    fn get_values_for_context(&self, params: &GetValuesParams) -> Vec<f32> {
        vec![0.0; params.min_array_size]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dummy_values() {
        let input = DeferredTypeAttributeFieldInput::new("density");
        assert_eq!(input.attribute_name, "density");
        assert_eq!(input.get_values_for_context(&GetValuesParams { min_array_size: 3 }), vec![0.0; 3]);
    }
}
