//! Rust port of upstream Blender file `source/blender/blenlib/BLI_multi_eval.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Element-wise evaluation over parallel arrays, with parameters described
//! by a compact string ("i" input, "o" output, "m" mutable, "#" SoA).
//! Omissions: structure-of-arrays splitting, flatten/unroll compiler
//! attributes (recorded but only unroll is honoured, as chunking), and the
//! variadic template machinery (fixed-arity helpers instead).

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_multi_eval.hh";
pub const ORIGINAL_LINES: u32 = 370;
pub const STATUS: &str = "written-partial";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParamCategory {
    Input,
    Output,
    Mutable,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParamTag {
    pub category: ParamCategory,
    pub use_soa: bool,
}
impl ParamTag {
    pub const fn input() -> Self { Self { category: ParamCategory::Input, use_soa: false } }
    pub const fn output() -> Self { Self { category: ParamCategory::Output, use_soa: false } }
    pub const fn mutable() -> Self { Self { category: ParamCategory::Mutable, use_soa: false } }
    pub const fn soa(mut self) -> Self { self.use_soa = true; self }
}

/// Parse a parameter string for `args_num` arguments; None if malformed
/// (upstream: compile-time static_assert).
pub fn parse_param_str(s: &str, args_num: usize) -> Option<Vec<ParamTag>> {
    let bytes = s.as_bytes();
    let mut tags = Vec::with_capacity(args_num);
    let mut i = 0;
    while tags.len() < args_num {
        let category = match *bytes.get(i)? {
            b'i' => ParamCategory::Input,
            b'm' => ParamCategory::Mutable,
            b'o' => ParamCategory::Output,
            _ => return None,
        };
        i += 1;
        let use_soa = bytes.get(i) == Some(&b'#');
        if use_soa { i += 1; }
        tags.push(ParamTag { category, use_soa });
    }
    if i != bytes.len() { return None; }
    Some(tags)
}

#[derive(Clone, Copy, Debug, Default)]
pub struct MultiEvalCompilerAttributes {
    /// Flatten/inline aggressively for auto-vectorization (advisory here).
    pub flatten: bool,
    /// Manual unroll factor; <= 1 disables explicit unrolling.
    pub unroll: i32,
}

/// Pointer offset of each parameter when SoA params expand to components.
/// `component_counts[i]` is 1 for non-SoA params.
pub fn param_pointer_offsets(component_counts: &[usize]) -> Vec<usize> {
    let mut offsets = Vec::with_capacity(component_counts.len());
    let mut offset = 0;
    for &count in component_counts {
        offsets.push(offset);
        offset += count;
    }
    offsets
}

fn unrolled(size: usize, attrs: MultiEvalCompilerAttributes,
            mut process: impl FnMut(usize)) {
    let unroll = attrs.unroll.max(1) as usize;
    let mut i = 0;
    while i + unroll <= size {
        for j in 0..unroll { process(i + j); }
        i += unroll;
    }
    while i < size { process(i); i += 1; }
}

/// One input, one output: `out[i] = f(input[i])` for i in 0..size.
pub fn evaluate_io<I: Copy, O>(size: usize, input: &[I], output: &mut [O],
                               attrs: MultiEvalCompilerAttributes,
                               mut f: impl FnMut(I) -> O) {
    assert!(input.len() >= size && output.len() >= size);
    unrolled(size, attrs, |i| output[i] = f(input[i]));
}

/// Two inputs, one output.
pub fn evaluate_iio<A: Copy, B: Copy, O>(size: usize, a: &[A], b: &[B], output: &mut [O],
                                         attrs: MultiEvalCompilerAttributes,
                                         mut f: impl FnMut(A, B) -> O) {
    assert!(a.len() >= size && b.len() >= size && output.len() >= size);
    unrolled(size, attrs, |i| output[i] = f(a[i], b[i]));
}

/// One mutable parameter, updated in place.
pub fn evaluate_mutable<T: Copy>(size: usize, data: &mut [T],
                                 attrs: MultiEvalCompilerAttributes,
                                 mut f: impl FnMut(T) -> T) {
    assert!(data.len() >= size);
    unrolled(size, attrs, |i| data[i] = f(data[i]));
}

/// Generic form driven by a parameter string, over f32 slices: inputs are
/// read, the single output/mutable slice is written by `f` receiving all
/// parameter values at each index. Validates the string against the arity.
pub fn evaluate_element_wise(param_str: &str, size: usize,
                             inputs: &[&[f32]], output: &mut [f32],
                             attrs: MultiEvalCompilerAttributes,
                             mut f: impl FnMut(&[f32]) -> f32) -> bool {
    let Some(tags) = parse_param_str(param_str, inputs.len() + 1) else {
        return false;
    };
    if tags.iter().filter(|t| t.category != ParamCategory::Input).count() != 1 {
        return false;
    }
    let mut values = vec![0.0f32; inputs.len() + 1];
    unrolled(size, attrs, |i| {
        for (j, input) in inputs.iter().enumerate() { values[j] = input[i]; }
        values[inputs.len()] = output[i];
        output[i] = f(&values);
    });
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn param_strings() {
        assert_eq!(parse_param_str("io", 2).unwrap(),
                   vec![ParamTag::input(), ParamTag::output()]);
        assert_eq!(parse_param_str("i#m", 2).unwrap()[0], ParamTag::input().soa());
        assert!(parse_param_str("ix", 2).is_none());
        assert!(parse_param_str("io", 3).is_none());
        assert!(parse_param_str("ioo", 2).is_none());
        assert_eq!(param_pointer_offsets(&[1, 3, 1]), vec![0, 1, 4]);
    }
    #[test]
    fn evaluate() {
        let attrs = MultiEvalCompilerAttributes { flatten: true, unroll: 4 };
        let mut out = [0.0f32; 5];
        evaluate_iio(5, &[1.0, 2.0, 3.0, 4.0, 5.0], &[10.0; 5], &mut out, attrs,
                     |a, b| a + b);
        assert_eq!(out, [11.0, 12.0, 13.0, 14.0, 15.0]);
        let mut data = [1, 2, 3];
        evaluate_mutable(3, &mut data, Default::default(), |v| v * v);
        assert_eq!(data, [1, 4, 9]);
        assert!(evaluate_element_wise("io", 2, &[&[3.0, 4.0]], &mut out[..2],
                                      Default::default(), |v| v[0] * 2.0));
        assert_eq!(&out[..2], &[6.0, 8.0]);
    }
}
