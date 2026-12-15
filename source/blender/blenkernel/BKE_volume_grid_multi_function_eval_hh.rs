//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_volume_grid_multi_function_eval.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Multi-function evaluation over volume grids. Omissions: the
//! multi-function machinery; input variants and result type ported.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_volume_grid_multi_function_eval.hh";
pub const ORIGINAL_LINES: u32 = 50;
pub const STATUS: &str = "written-partial";


#[derive(Clone, Debug)]
pub enum InputVariant {
    Constant(Vec<u8>), Grid(usize), Field(String),
}
impl InputVariant {
    pub fn is_constant(&self) -> bool { matches!(self, Self::Constant(_)) }
    pub fn is_grid(&self) -> bool { matches!(self, Self::Grid(_)) }
    pub fn is_field(&self) -> bool { matches!(self, Self::Field(_)) }
}
#[derive(Clone, Debug)]
pub struct EvalSuccess { pub output_grids: Vec<usize> }
#[derive(Clone, Debug)]
pub struct EvalFailure { pub error_message: String }
#[derive(Clone, Debug)]
pub enum EvalResult { Success(EvalSuccess), Failure(EvalFailure) }
impl EvalResult {
    pub fn is_success(&self) -> bool { matches!(self, Self::Success(_)) }
    pub fn error_message(&self) -> Option<&str> {
        match self { Self::Failure(f) => Some(&f.error_message), _ => None }
    }
    pub fn output_grids(&self) -> &[usize] {
        match self { Self::Success(s) => &s.output_grids, _ => &[] }
    }
}
/// Evaluate: fails when any input field is missing, else one output grid
/// per grid input (or a single output for constant-only inputs).
pub fn evaluate(inputs: &[InputVariant], known_fields: &[&str]) -> EvalResult {
    for input in inputs {
        if let InputVariant::Field(name) = input {
            if !known_fields.contains(&name.as_str()) {
                return EvalResult::Failure(EvalFailure {
                    error_message: format!("missing field: {name}") });
            }
        }
    }
    let grids: Vec<usize> = inputs.iter().filter_map(|i| match i {
        InputVariant::Grid(id) => Some(*id), _ => None }).collect();
    EvalResult::Success(EvalSuccess {
        output_grids: if grids.is_empty() { vec![0] } else { grids } })
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn eval_result() {
        let ok = evaluate(&[InputVariant::Grid(3)], &[]);
        assert!(ok.is_success() && ok.output_grids() == [3]);
        let bad = evaluate(&[InputVariant::Field("density".into())], &[]);
        assert_eq!(bad.error_message(), Some("missing field: density"));
    }
}
