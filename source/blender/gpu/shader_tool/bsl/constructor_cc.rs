//! Generation of every legal BSL builtin constructor: scalar/vector
//! constructors restricted to matching component types, matrix constructors
//! restricted to `float`, plus the string constructor. Types are identifier
//! stand-ins resolved through a `make_type` callback.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/shader_tool/bsl/constructor.cc";
pub const ORIGINAL_LINES: u32 = 96;
pub const STATUS: &str = "written";

/// One builtin function signature: return type, name, argument types.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BuiltinFunc {
    pub return_type: String,
    pub identifier: String,
    pub arg_types: Vec<String>,
}

impl BuiltinFunc {
    fn new(return_type: &str, args: &[&str]) -> Self {
        Self {
            return_type: return_type.to_string(),
            identifier: return_type.to_string(),
            arg_types: args.iter().map(|a| a.to_string()).collect(),
        }
    }
}

/// One builtin type entry: the type and its scalar base type.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BuiltinType {
    pub type_id: String,
    pub base_id: String,
    pub comp_len: i8,
}

/// Generates every single legal BSL constructor dynamically.
///
/// `make_type(base, size)` mirrors the symbol table lookup: size 1 is the
/// scalar itself, 2..4 the vector (or, for a vector base, the matrix with
/// that many columns). `str_cls`/`uint_cls`/`float_cls` name the string,
/// uint and float scalar classes.
pub fn generate_all_constructors(
    types: &[BuiltinType],
    str_cls: &str,
    uint_cls: &str,
    float_cls: &str,
    make_type: &dyn Fn(&str, i32) -> String,
) -> Vec<BuiltinFunc> {
    let mut funcs = Vec::new();

    funcs.push(BuiltinFunc::new(str_cls, &[uint_cls]));

    // Vector and scalar constructors (matching component types only).
    for ty in types {
        let s = ty.base_id.as_str();
        let v2 = make_type(s, 2);
        let v3 = make_type(s, 3);
        let v4 = make_type(s, 4);
        let (v2, v3, v4) = (v2.as_str(), v3.as_str(), v4.as_str());
        match ty.comp_len {
            1 => {
                // Scalar copy: float(float)
                funcs.push(BuiltinFunc::new(s, &[s]));
            }
            2 => {
                funcs.push(BuiltinFunc::new(v2, &[v2])); // copy
                funcs.push(BuiltinFunc::new(v2, &[s])); // broadcast
                funcs.push(BuiltinFunc::new(v2, &[s, s])); // 1+1
            }
            3 => {
                funcs.push(BuiltinFunc::new(v3, &[v3])); // copy
                funcs.push(BuiltinFunc::new(v3, &[s])); // broadcast
                funcs.push(BuiltinFunc::new(v3, &[s, s, s])); // 1+1+1
                funcs.push(BuiltinFunc::new(v3, &[s, v2])); // 1+2
                funcs.push(BuiltinFunc::new(v3, &[v2, s])); // 2+1
            }
            4 => {
                funcs.push(BuiltinFunc::new(v4, &[v4])); // copy
                funcs.push(BuiltinFunc::new(v4, &[s])); // broadcast
                funcs.push(BuiltinFunc::new(v4, &[s, s, s, s])); // 1+1+1+1
                funcs.push(BuiltinFunc::new(v4, &[s, v3])); // 1+3
                funcs.push(BuiltinFunc::new(v4, &[v3, s])); // 3+1
                funcs.push(BuiltinFunc::new(v4, &[v2, v2])); // 2+2
                funcs.push(BuiltinFunc::new(v4, &[v2, s, s])); // 2+1+1
                funcs.push(BuiltinFunc::new(v4, &[s, v2, s])); // 1+2+1
                funcs.push(BuiltinFunc::new(v4, &[s, s, v2])); // 1+1+2
            }
            _ => {}
        }
    }

    // Matrix constructors (matching `float` component type only).
    for n in 2..=4 {
        for m in 2..=4 {
            let row = make_type(float_cls, m);
            let mat = make_type(&row, n);
            // Broadcast: float3x3(float)
            funcs.push(BuiltinFunc::new(&mat, &[float_cls]));
            // All-scalar: n*m scalars.
            let scalars: Vec<&str> = vec![float_cls; (n * m) as usize];
            funcs.push(BuiltinFunc::new(&mat, &scalars));
            // All-vector: n row vectors.
            let rows: Vec<&str> = vec![row.as_str(); n as usize];
            funcs.push(BuiltinFunc::new(&mat, &rows));
        }
    }

    funcs
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_type(base: &str, size: i32) -> String {
        match (base, size) {
            (_, 1) => base.to_string(),
            ("float2", n) => format!("float{n}x2"),
            ("float3", n) => format!("float{n}x3"),
            ("float4", n) => format!("float{n}x4"),
            _ => format!("{base}{size}"),
        }
    }

    fn types() -> Vec<BuiltinType> {
        // 9 scalar bases x lengths 1..4, as generated upstream.
        let bases = ["bool", "char", "short", "int", "uchar", "ushort", "uint", "half", "float"];
        let mut out = Vec::new();
        for len in 1..=4i8 {
            for base in bases {
                let type_id = if len == 1 { base.to_string() } else { format!("{base}{len}") };
                out.push(BuiltinType { type_id, base_id: base.into(), comp_len: len });
            }
        }
        out
    }

    #[test]
    fn counts_per_category() {
        let funcs = generate_all_constructors(&types(), "string_t", "uint", "float", &make_type);
        // 1 string + 9*(1+3+5+9) scalar/vector + 9 matrices * 3 forms.
        assert_eq!(funcs.len(), 1 + 9 * 18 + 27);
        assert_eq!(funcs[0].identifier, "string_t");
        assert_eq!(funcs[0].arg_types, ["uint"]);
    }

    #[test]
    fn vector_forms_present() {
        let funcs = generate_all_constructors(&types(), "string_t", "uint", "float", &make_type);
        let has = |ret: &str, args: &[&str]| {
            funcs.iter().any(|f| f.return_type == ret && f.arg_types == args)
        };
        assert!(has("float", &["float"]));
        assert!(has("float2", &["float"]));
        assert!(has("float3", &["float", "float2"]));
        assert!(has("float3", &["float2", "float"]));
        assert!(has("float4", &["float2", "float2"]));
        assert!(has("float4", &["float", "float", "float2"]));
        // No mixed-component constructors.
        assert!(!has("float3", &["int", "float2"]));
        assert!(!has("float4", &["float3", "float3"]));
    }

    #[test]
    fn matrix_forms_present() {
        let funcs = generate_all_constructors(&types(), "string_t", "uint", "float", &make_type);
        let has = |ret: &str, args: &[&str]| {
            funcs.iter().any(|f| f.return_type == ret && f.arg_types == args)
        };
        assert!(has("float3x3", &["float"]));
        assert!(has("float3x3", &["float"; 9]));
        assert!(has("float3x3", &["float3", "float3", "float3"]));
        assert!(has("float2x4", &["float4", "float4"]));
        assert!(has("float4x2", &["float2", "float2", "float2", "float2"]));
    }
}
