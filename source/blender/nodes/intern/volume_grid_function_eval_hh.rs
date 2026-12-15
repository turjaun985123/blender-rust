//! Rust port of `source/blender/nodes/intern/volume_grid_function_eval.hh`: declaration of the volume-grid multi-function entry point.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/intern/volume_grid_function_eval.hh";
pub const ORIGINAL_LINES: u32 = 34;
pub const STATUS: &str = "written";

/// Declaration record for the single exported function. It is assumed at
/// least one input is a grid, otherwise the output grid topology is unknown.
/// Returns false (with an error message) on failure, in which case outputs
/// must not be used.
pub struct VolumeGridFunctionEvalDecl {
    pub function_name: &'static str,
    pub requires_grid_input: bool,
    pub outputs_valid_on_failure: bool,
}
pub const DECLARATION: VolumeGridFunctionEvalDecl = VolumeGridFunctionEvalDecl {
    function_name: "execute_multi_function_on_value_variant__volume_grid",
    requires_grid_input: true,
    outputs_valid_on_failure: false,
};
pub type ExecuteFn<G, F, V> = fn(
    inputs: Vec<super_input::SocketValue<G, F, V>>,
    outputs: &mut [Option<G>],
) -> Result<(), String>;
pub mod super_input {
    /// Local copy of the socket-value classification (self-contained file).
    #[derive(Clone, Debug, PartialEq)]
    pub enum SocketValue<G, F, V> { VolumeGrid(G), ContextDependentField(F), Single(V) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn decl() {
        assert!(DECLARATION.requires_grid_input);
        assert!(!DECLARATION.outputs_valid_on_failure);
    }
}
