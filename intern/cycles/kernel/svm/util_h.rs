//! Cycles SVM `util` node/kernel logic.
//! Rust conversion of upstream Cycles `svm/util.h` (kernel logic over
//! stand-in types where device/globals types are not yet ported).
#![allow(non_camel_case_types, non_snake_case, dead_code)]

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/svm/util.h";
pub const ORIGINAL_LINES: u32 = 269;
pub const STATUS: &str = "written";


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

/// Exact constants from svm/types.h used by this file.
pub const SVM_INPUT_STACK_OFFSET_MASK: u32 = 0x7FC00000;
pub const SVM_STACK_SIZE: usize = 255;
pub const SVM_STACK_INVALID: u32 = 255;
pub type Stack = [f32; SVM_STACK_SIZE];
pub fn stack_valid(a: u32) -> bool { a != SVM_STACK_INVALID }
pub fn stack_load_float(stack: &Stack, a: u32) -> f32 {
    debug_assert!((a as usize) < SVM_STACK_SIZE); stack[a as usize]
}
pub fn stack_load_float_default(stack: &Stack, a: u32, value: f32) -> f32 {
    if a == SVM_STACK_INVALID { value } else { stack_load_float(stack, a) }
}
pub fn stack_load_float3(stack: &Stack, a: u32) -> Float3 {
    let a = a as usize; [stack[a], stack[a+1], stack[a+2]]
}
pub fn stack_load_float3_default(stack: &Stack, a: u32, value: Float3) -> Float3 {
    if a == SVM_STACK_INVALID { value } else { stack_load_float3(stack, a) }
}
pub fn stack_load_int(stack: &Stack, a: u32) -> i32 { stack_load_float(stack, a).to_bits() as i32 }
/// Dual (value, dx, dy) loads: derivatives follow the value in the stack.
pub fn stack_load_dual1(stack: &Stack, a: u32) -> [f32; 3] {
    [stack_load_float(stack,a), stack_load_float(stack,a+1), stack_load_float(stack,a+2)]
}
pub fn stack_load_dual3(stack: &Stack, a: u32) -> [Float3; 3] {
    [stack_load_float3(stack,a), stack_load_float3(stack,a+3), stack_load_float3(stack,a+6)]
}
/// SVMInputFloat packing: stack offset tagged by the mask in the high bits,
/// otherwise the bits are the literal float.
pub fn input_float_is_stack(bits: u32) -> bool {
    (bits >> 8) == (SVM_INPUT_STACK_OFFSET_MASK >> 8)
}
pub fn stack_load_input_float(stack: &Stack, bits: u32) -> f32 {
    if input_float_is_stack(bits) { stack_load_float(stack, bits & 0xFF) }
    else { f32::from_bits(bits) }
}
pub fn stack_load_input_float_dual(stack: &Stack, bits: u32) -> [f32; 3] {
    if input_float_is_stack(bits) { stack_load_dual1(stack, bits & 0xFF) }
    else { [f32::from_bits(bits), 0.0, 0.0] }
}
pub fn stack_load_input_float3(stack: &Stack, bits: [u32; 3]) -> Float3 {
    if input_float_is_stack(bits[0]) { stack_load_float3(stack, bits[0] & 0xFF) }
    else { [f32::from_bits(bits[0]), f32::from_bits(bits[1]), f32::from_bits(bits[2])] }
}
pub fn stack_load_input_float3_dual(stack: &Stack, bits: [u32; 3]) -> [Float3; 3] {
    if input_float_is_stack(bits[0]) { stack_load_dual3(stack, bits[0] & 0xFF) }
    else { [stack_load_input_float3(stack, bits), [0.0;3], [0.0;3]] }
}
/// SVMInputInt: invalid offset means the literal value is used.
pub fn stack_load_input_int(stack: &Stack, offset: u32, value: i32) -> i32 {
    if offset == SVM_STACK_INVALID { value } else { stack_load_int(stack, offset) }
}
pub fn stack_store_float(stack: &mut Stack, a: u32, f: f32) { stack[a as usize] = f; }
pub fn stack_store_float3(stack: &mut Stack, a: u32, f: Float3) {
    let a = a as usize; stack[a]=f[0]; stack[a+1]=f[1]; stack[a+2]=f[2];
}
pub fn stack_store_int(stack: &mut Stack, a: u32, i: i32) {
    stack_store_float(stack, a, f32::from_bits(i as u32));
}
pub fn stack_store_dual1(stack: &mut Stack, a: u32, f: [f32;3]) {
    stack_store_float(stack,a,f[0]); stack_store_float(stack,a+1,f[1]);
    stack_store_float(stack,a+2,f[2]);
}
pub fn stack_store_dual3(stack: &mut Stack, a: u32, f: [Float3;3]) {
    stack_store_float3(stack,a,f[0]); stack_store_float3(stack,a+3,f[1]);
    stack_store_float3(stack,a+6,f[2]);
}
/// Node data fetch stand-in: svm_nodes word array, float4 view.
pub fn svm_node_get_data_float4(nodes: &[u32], offset: usize) -> [f32; 4] {
    [f32::from_bits(nodes[offset]), f32::from_bits(nodes[offset+1]),
     f32::from_bits(nodes[offset+2]), f32::from_bits(nodes[offset+3])]
}
pub fn svm_node_word_count(byte_size: usize) -> usize {
    debug_assert_eq!(byte_size % 4, 0); byte_size / 4
}
/// Derivative helpers: dPdx/dPdy stand-ins over (value, dx, dy) triples.
pub fn dpdx(d: [Float3;3]) -> Float3 { d[1] }
pub fn dpdy(d: [Float3;3]) -> Float3 { d[2] }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn smoke() { let mut s=[0.0f32;255]; stack_store_float3(&mut s,3,[1.0,2.0,3.0]); assert_eq!(stack_load_float3(&s,3),[1.0,2.0,3.0]); assert!(!stack_valid(255)); assert_eq!(stack_load_input_float(&s,1.5f32.to_bits()),1.5); }
}
