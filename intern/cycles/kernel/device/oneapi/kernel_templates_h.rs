//! Rust port of upstream Blender file `intern/cycles/kernel/device/oneapi/kernel_templates.h` (Cycles kernel).
//! Self-contained: device stand-ins model the original semantics; no copied C++.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/device/oneapi/kernel_templates.h";
pub const ORIGINAL_LINES: u32 = 124;
pub const STATUS: &str = "written";

/// Typed kernel argument forwarding: the original macro family builds
/// oneapi_call overloads for 1..=21 arguments, casting each void* arg
/// to the kernel's parameter type. Modelled with typed arg slots.
pub const MAX_KERNEL_ARGS: usize = 21;
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Arg {
    Int(i32), UInt(u32), Float(f32), Bool(bool), Ptr(u64), Size(usize),
}
impl Arg {
    pub fn type_name(&self) -> &'static str {
        match self { Self::Int(_) => "int", Self::UInt(_) => "uint",
                     Self::Float(_) => "float", Self::Bool(_) => "bool",
                     Self::Ptr(_) => "ptr", Self::Size(_) => "size_t" }
    }
}
#[derive(Clone, Copy, Debug)]
pub struct LaunchParams { pub global_size: usize, pub local_size: usize }
/// oneapi_call: validate arity, then invoke with the typed arguments.
pub fn oneapi_call<F: FnMut(&[Arg])>(params: LaunchParams, args: &[Arg],
                                     expected_types: &[&str], mut func: F) -> bool {
    if args.len() > MAX_KERNEL_ARGS || args.len() != expected_types.len() { return false; }
    if params.local_size == 0 || params.global_size % params.local_size != 0 { return false; }
    if args.iter().zip(expected_types).any(|(a, t)| a.type_name() != *t) { return false; }
    func(args); true
}
/// Arity of the generated overload for n arguments (ONEAPI_n).
pub fn overload_arity(n: usize) -> Option<usize> {
    if (1..=MAX_KERNEL_ARGS).contains(&n) { Some(n) } else { None }
}
pub fn arg_type_list(n: usize) -> Vec<String> {
    (0..n).map(|i| format!("T{i}")).collect()
}
pub fn arg_cast_list(n: usize) -> Vec<String> {
    (0..n).map(|i| format!("*(T{i} *)(args[{i}])")).collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn typed_call() {
        let mut seen = Vec::new();
        let ok = oneapi_call(LaunchParams { global_size: 256, local_size: 64 },
            &[Arg::Int(3), Arg::Float(1.5)], &["int", "float"],
            |args| seen = args.to_vec());
        assert!(ok && seen.len() == 2);
        assert!(!oneapi_call(LaunchParams { global_size: 256, local_size: 64 },
            &[Arg::Int(3)], &["float"], |_| {}));
        assert_eq!(overload_arity(21), Some(21));
        assert_eq!(overload_arity(22), None);
        assert_eq!(arg_cast_list(2)[1], "*(T1 *)(args[1])");
    }
}
