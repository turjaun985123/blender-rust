//! Rust port of upstream Blender file `source/blender/functions/intern/multi_function_params.cc`.
//! Scratch output allocation for functions that do not support unused outputs.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

pub const ORIGINAL_PATH: &str = "source/blender/functions/intern/multi_function_params.cc";
pub const ORIGINAL_LINES: u32 = 25;
pub const STATUS: &str = "written-partial: typed allocation/destruction modelled with a Value enum and destruct counters";

#[derive(Clone, Debug, PartialEq)]
pub enum Value { Int(i32), Float(f32), Bool(bool), Str(String) }

/// Runtime type descriptor stand-in.
#[derive(Clone, Debug)]
pub struct TypeDesc {
    pub name: String,
    pub is_trivially_destructible: bool,
}
impl TypeDesc {
    pub fn new(name: &str, is_trivially_destructible: bool) -> Self {
        Self { name: name.into(), is_trivially_destructible }
    }
    pub fn default_value(&self) -> Value {
        match self.name.as_str() {
            "float" => Value::Float(0.0),
            "bool" => Value::Bool(false),
            "string" => Value::Str(String::new()),
            _ => Value::Int(0),
        }
    }
}

/// Owns scratch buffers and runs their destructors when dropped
/// (upstream: a resource scope with an allocator and destruct calls).
#[derive(Default)]
pub struct ResourceScope {
    buffers: Vec<Vec<Value>>,
    /// Indices (into the mask) destructed per non-trivial buffer, in
    /// registration order; recorded so tests can observe the calls.
    pub destruct_log: Vec<Vec<i64>>,
}
impl ResourceScope {
    pub fn new() -> Self { Self::default() }
    pub fn allocate_array(&mut self, type_desc: &TypeDesc, size: usize) -> usize {
        self.buffers.push(vec![type_desc.default_value(); size]);
        self.buffers.len() - 1
    }
    pub fn buffer_mut(&mut self, index: usize) -> &mut [Value] { &mut self.buffers[index] }
    pub fn add_destruct_call(&mut self, mask: &[i64]) {
        self.destruct_log.push(mask.to_vec());
    }
}

/// The one out-of-line builder method: allocate a scratch array of
/// `min_array_size` elements for an ignored output, registering a
/// destruct call for the masked indices when the type needs it.
/// Returns the buffer index in the scope.
pub fn add_unused_output_for_unsupporting_function(
    scope: &mut ResourceScope,
    type_desc: &TypeDesc,
    min_array_size: usize,
    mask: &[i64],
) -> usize {
    let buffer = scope.allocate_array(type_desc, min_array_size);
    if !type_desc.is_trivially_destructible {
        scope.add_destruct_call(mask);
    }
    buffer
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scratch_allocation_and_destruct_registration() {
        let mut scope = ResourceScope::new();
        let trivial = TypeDesc::new("int", true);
        let buffer = add_unused_output_for_unsupporting_function(&mut scope, &trivial, 4, &[0, 2]);
        assert_eq!(scope.buffer_mut(buffer).len(), 4);
        assert!(scope.destruct_log.is_empty());

        let stringy = TypeDesc::new("string", false);
        let buffer = add_unused_output_for_unsupporting_function(&mut scope, &stringy, 3, &[0, 2]);
        assert_eq!(scope.buffer_mut(buffer)[0], Value::Str(String::new()));
        assert_eq!(scope.destruct_log, vec![vec![0, 2]]);
    }
}
