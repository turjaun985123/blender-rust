//! Cycles SVM `svm` node/kernel logic.
//! Rust conversion of upstream Cycles `svm/svm.h` (kernel logic over
//! stand-in types where device/globals types are not yet ported).
#![allow(non_camel_case_types, non_snake_case, dead_code)]

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/svm/svm.h";
pub const ORIGINAL_LINES: u32 = 683;
pub const STATUS: &str = "written-partial: dispatch loop over stand-in node stream; per-node kernels in their own modules";


pub type Float3 = [f32; 3];
pub fn add(a: Float3, b: Float3) -> Float3 { [a[0]+b[0], a[1]+b[1], a[2]+b[2]] }
pub fn sub(a: Float3, b: Float3) -> Float3 { [a[0]-b[0], a[1]-b[1], a[2]-b[2]] }
pub fn scale(a: Float3, s: f32) -> Float3 { [a[0]*s, a[1]*s, a[2]*s] }
pub fn dot(a: Float3, b: Float3) -> f32 { a[0]*b[0]+a[1]*b[1]+a[2]*b[2] }
pub fn cross(a: Float3, b: Float3) -> Float3 {
    [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]]
}
pub fn len(a: Float3) -> f32 { dot(a, a).sqrt() }
pub fn normalize(a: Float3) -> Float3 {
    let l = len(a); if l == 0.0 { [0.0; 3] } else { scale(a, 1.0 / l) }
}
pub fn clampf(x: f32, lo: f32, hi: f32) -> f32 { x.max(lo).min(hi) }
pub fn mixf(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }
pub fn mix3(a: Float3, b: Float3, t: f32) -> Float3 {
    [mixf(a[0],b[0],t), mixf(a[1],b[1],t), mixf(a[2],b[2],t)]
}

/// Shader Virtual Machine interpreter loop. Nodes are words in a stream;
/// the first word of each node is its type (ShaderNodeType order from
/// node_types_template.h). Execution writes into a 255-float stack.
/// Per-node kernels live in their own converted modules; here a handler
/// callback executes one node and returns words consumed beyond the type
/// word, plus an optional jump target (shader jump / conditional jumps).
pub const SVM_STACK_SIZE: usize = 255;
pub const SVM_STACK_INVALID: u32 = 255;
pub type Stack = [f32; SVM_STACK_SIZE];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SvmFlow { Continue, End, Jump(usize) }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SvmStats { pub nodes_executed: usize, pub words_consumed: usize }
/// Node type values needed by the loop itself (exact template order head).
pub const NODE_END: u32 = 0;
pub const NODE_SHADER_JUMP: u32 = 1;
pub const NODE_JUMP_IF_ZERO: u32 = 9;
pub const NODE_JUMP_IF_ONE: u32 = 10;
/// Conditional jump decision: jump when the tested stack value is
/// exactly zero / one respectively (original semantics).
pub fn jump_if_zero_taken(stack: &Stack, offset: u32) -> bool {
    offset != SVM_STACK_INVALID && stack[offset as usize] == 0.0
}
pub fn jump_if_one_taken(stack: &Stack, offset: u32) -> bool {
    offset != SVM_STACK_INVALID && stack[offset as usize] == 1.0
}
/// Main loop. `handler(node_type, stream, offset, stack)` returns
/// (words_consumed_including_type, flow). Stops at NODE_END, stream end,
/// or a safety bound of `max_nodes` executions (jump loops).
pub fn svm_eval_nodes<F>(stream: &[u32], stack: &mut Stack, max_nodes: usize,
                         mut handler: F) -> SvmStats
where F: FnMut(u32, &[u32], usize, &mut Stack) -> (usize, SvmFlow) {
    let mut offset = 0usize;
    let mut stats = SvmStats::default();
    while offset < stream.len() && stats.nodes_executed < max_nodes {
        let node_type = stream[offset];
        if node_type == NODE_END { stats.nodes_executed += 1; break; }
        let (consumed, flow) = handler(node_type, stream, offset, stack);
        stats.nodes_executed += 1;
        let consumed = consumed.max(1);
        stats.words_consumed += consumed;
        match flow {
            SvmFlow::End => break,
            SvmFlow::Jump(target) => offset = target,
            SvmFlow::Continue => offset += consumed,
        }
    }
    stats
}
/// Derivative-evaluation variant marker: derivative node types directly
/// follow their regular type in the template ordering.
pub fn is_derivative_of(node_type: u32, base_type: u32) -> bool {
    node_type == base_type + 1
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn smoke() { let stream=[42u32,0]; let mut s=[0.0f32;255]; let st=svm_eval_nodes(&stream,&mut s,10,|_,_,_,_|(1,SvmFlow::Continue)); assert_eq!(st.nodes_executed,2); }
}
