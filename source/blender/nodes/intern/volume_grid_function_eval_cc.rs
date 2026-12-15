//! Rust port of `source/blender/nodes/intern/volume_grid_function_eval.cc`: multi-function execution over volume grids.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/intern/volume_grid_function_eval.cc";
pub const ORIGINAL_LINES: u32 = 93;
pub const STATUS: &str = "written-partial: OpenVDB grid evaluation (evaluate_multi_function_on_grid) substituted by caller-supplied evaluator closure";

/// One input slot: a grid, a context-dependent field, or a single value.
#[derive(Clone, Debug, PartialEq)]
pub enum InputVariant<G, F, V> { Grid(G), Field(F), Single(V) }
/// Socket value stand-in distinguishing the three input kinds.
#[derive(Clone, Debug, PartialEq)]
pub enum SocketValue<G, F, V> { VolumeGrid(G), ContextDependentField(F), Single(V) }

pub enum EvalResult<G> { Success { output_grids: Vec<G> }, Failure { error_message: String } }

/// Execute a multi-function where at least one input is a grid. Inputs are
/// classified per socket, output usage is derived from which output slots are
/// present, and on success each used output receives its grid. Without
/// OpenVDB (`with_openvdb == false`) this always fails with the upstream
/// message. The grid evaluator itself is supplied by the caller.
pub fn execute_multi_function_on_value_variant_volume_grid<G, F, V, E>(
    with_openvdb: bool,
    input_values: Vec<SocketValue<G, F, V>>,
    output_slots: &mut [Option<G>],
    evaluate: E,
) -> Result<(), String>
where E: FnOnce(Vec<InputVariant<G, F, V>>, &[bool]) -> EvalResult<G> {
    if !with_openvdb {
        return Err("Compiled without OpenVDB".to_string());
    }
    let inputs: Vec<InputVariant<G, F, V>> = input_values.into_iter().map(|v| match v {
        SocketValue::VolumeGrid(g) => InputVariant::Grid(g),
        SocketValue::ContextDependentField(f) => InputVariant::Field(f),
        SocketValue::Single(v) => InputVariant::Single(v),
    }).collect();
    let output_usages: Vec<bool> = output_slots.iter().map(|s| s.is_some()).collect();
    match evaluate(inputs, &output_usages) {
        EvalResult::Failure { error_message } => Err(error_message),
        EvalResult::Success { output_grids } => {
            for (i, grid) in output_grids.into_iter().enumerate() {
                if output_usages.get(i).copied().unwrap_or(false) {
                    if let Some(slot) = output_slots.get_mut(i) { *slot = Some(grid); }
                }
            }
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn dispatch_and_outputs() {
        let mut out: Vec<Option<i32>> = vec![Some(0), None];
        let r = execute_multi_function_on_value_variant_volume_grid::<i32, i32, i32, _>(
            true, vec![SocketValue::VolumeGrid(1), SocketValue::Single(2)], &mut out,
            |inputs, usages| {
                assert_eq!(usages, &[true, false]);
                assert!(matches!(inputs[0], InputVariant::Grid(1)));
                EvalResult::Success { output_grids: vec![10, 20] }
            });
        assert!(r.is_ok());
        assert_eq!(out, vec![Some(10), None]);
        let mut out2: Vec<Option<i32>> = vec![];
        let r2 = execute_multi_function_on_value_variant_volume_grid::<i32, i32, i32, _>(
            false, vec![], &mut out2, |_, _| EvalResult::Success { output_grids: vec![] });
        assert_eq!(r2.unwrap_err(), "Compiled without OpenVDB");
    }
}
