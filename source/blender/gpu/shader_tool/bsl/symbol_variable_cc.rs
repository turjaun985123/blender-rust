// Rust mirror of upstream Blender file `source/blender/gpu/shader_tool/bsl/symbol_variable.cc`.
// Self-contained; not module-wired. Written, not run (write-only program).
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shader_tool/bsl/symbol_variable.cc";
pub const ORIGINAL_LINES: u32 = 154;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CompType {
    Bool,
    Uint,
    #[default]
    Int,
    Float,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ConstexprValue {
    pub values: Vec<u32>,
    pub comp_type: CompType,
}
impl ConstexprValue {
    pub fn error(v: i32) -> Self {
        Self { values: vec![v as u32], comp_type: CompType::Int }
    }
    pub fn comp_type(&self) -> CompType { self.comp_type }
    pub fn comp_as_int(&self, i: usize) -> i32 {
        self.values.get(i).copied().unwrap_or(0) as i32
    }
}

/// Declarator stand-in carrying what the constructor reads.
#[derive(Clone, Debug, Default)]
pub struct Declarator {
    pub identifier: String,
    pub array_dimensions: i8,
    /// Per-dimension size expressions; `None` = unsized/unknown.
    pub array_sizes: Vec<Option<i32>>,
    pub is_bitfield: bool,
    pub is_static: bool,
    pub is_constexpr: bool,
    pub is_const: bool,
    pub is_compilation_const: bool,
    pub is_pointer: bool,
}

#[derive(Clone, Debug, Default)]
pub struct SymbolVariable {
    pub identifier: String,
    pub original: String,
    pub parent: i32,
    pub ty: String,
    pub type_size: i32,
    pub type_align: i32,
    pub value: ConstexprValue,
    pub array_dimensions: i8,
    pub array_elements: i32,
    pub offset: i32,
    pub is_bitfield: bool,
    pub is_static: bool,
    pub is_error: bool,
    pub is_constexpr: bool,
    pub is_const: bool,
    pub is_compilation_const: bool,
    pub is_ptr: bool,
    pub parent_class_name: String,
}

impl SymbolVariable {
    /// `array_sizes` are the constexpr-evaluated dimension sizes
    /// (`None` when missing or non-constexpr, as in the original).
    pub fn new(parent: i32, ty: &str, type_size: i32, type_align: i32,
               decl: &Declarator) -> Self {
        let mut var = Self {
            identifier: decl.identifier.clone(),
            original: decl.identifier.clone(),
            parent,
            ty: ty.to_string(),
            type_size,
            type_align,
            value: ConstexprValue::error(0),
            array_dimensions: decl.array_dimensions,
            array_elements: 0,
            offset: 0,
            is_bitfield: decl.is_bitfield,
            is_static: decl.is_static,
            is_error: false,
            is_constexpr: decl.is_constexpr,
            is_const: decl.is_constexpr || decl.is_const,
            is_compilation_const: decl.is_compilation_const,
            is_ptr: decl.is_pointer,
            parent_class_name: String::new(),
        };
        if decl.array_dimensions > 0 {
            var.array_elements = 1;
            for size in &decl.array_sizes {
                match size {
                    Some(n) => var.array_elements *= n,
                    None => {
                        var.array_elements = -1;
                        break;
                    }
                }
            }
        }
        var
    }

    pub fn set_offset(&mut self, is_union: bool, offset: &mut i32) {
        if is_union {
            self.offset = 0;
        } else {
            self.offset = pad(*offset, self.type_align);
            *offset = self.offset;
            let elements = if self.array_dimensions == 0 {
                1
            } else {
                self.array_elements
            };
            if elements != -1 {
                *offset += self.type_size * elements;
            } else {
                // Non-static array size: reserve one element.
                *offset += self.type_size;
            }
        }
    }

    /// Parent class name; empty in global space.
    pub fn parent_class(&self) -> Option<&str> {
        if self.parent_class_name.is_empty() {
            None
        } else {
            Some(&self.parent_class_name)
        }
    }

    pub fn value_str(&self) -> String {
        assert!(self.is_constexpr);
        constexpr_to_string(&self.value)
    }
}

/// Round `offset` up to `align` (alignment padding).
pub fn pad(offset: i32, align: i32) -> i32 {
    if align <= 1 { return offset; }
    ((offset + align - 1) / align) * align
}

/// Exact float formatting, mirroring upstream
/// `ss << std::setprecision(max_digits10) << val`: defaultfloat with 9
/// significant digits (scientific when the decimal exponent is < -4 or
/// >= 9, fixed otherwise), trailing zeros/dot trimmed by the stream,
/// then `.0` appended if no `.`/`e`/`E` remains, plus a trailing `f`.
/// E.g. 2.0 streams as "2", so the result is "2.0f" (not "2.f").
pub fn to_string_exact(val: f32) -> String {
    if !val.is_finite() {
        // Stream spellings; upstream still appends ".0" (no `.eE` present).
        let s = if val.is_nan() {
            "nan"
        } else if val > 0.0 {
            "inf"
        } else {
            "-inf"
        };
        return format!("{s}.0f");
    }
    // 9 significant digits in scientific form, to get the decimal exponent
    // and the correctly rounded mantissa digits.
    let sci = format!("{val:.8e}"); // e.g. "-1.50000000e0", "2.00000000e0"
    let (mantissa, exponent) = sci.split_once('e').unwrap();
    let exponent: i32 = exponent.parse().unwrap();
    let mut s = if !(-4..9).contains(&exponent) {
        // Scientific: trim mantissa, exponent at least two digits, signed.
        let mantissa = mantissa.trim_end_matches('0').trim_end_matches('.');
        format!("{mantissa}e{exponent:+03}")
    } else {
        // Fixed: 9 significant digits means 8 - exponent fractional digits.
        let frac = (8 - exponent).max(0) as usize;
        let fixed = format!("{val:.frac$}");
        if fixed.contains('.') {
            fixed.trim_end_matches('0').trim_end_matches('.').to_string()
        } else {
            fixed
        }
    };
    if !s.contains(['.', 'e', 'E']) {
        s += ".0";
    }
    s + "f"
}

pub fn constexpr_to_string(v: &ConstexprValue) -> String {
    let size = v.values.len();
    let mut s = String::new();
    if size > 1 {
        s += match v.comp_type() {
            CompType::Bool => "bool",
            CompType::Uint => "uint",
            CompType::Int => "int",
            CompType::Float => "float",
        };
        s += &format!("{size}(");
    }
    for (i, raw) in v.values.iter().enumerate() {
        match v.comp_type() {
            CompType::Bool => s += if *raw != 0 { "true" } else { "false" },
            CompType::Uint => s += &format!("{raw}u"),
            CompType::Int => s += &format!("{}", *raw as i32),
            CompType::Float => {
                let f = f32::from_bits(*raw);
                if f.is_nan() {
                    s += "uintBitsToFloat(0x7FC00000u)";
                } else {
                    s += &to_string_exact(f);
                }
            }
        }
        if size > 1 && i + 1 < size {
            s += ", ";
        }
    }
    if size > 1 {
        s += ")";
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn offsets_and_values() {
        let decl = Declarator {
            identifier: "a".into(),
            array_dimensions: 2,
            array_sizes: vec![Some(3), Some(4)],
            is_constexpr: true,
            ..Default::default()
        };
        let mut var = SymbolVariable::new(0, "float", 4, 4, &decl);
        assert_eq!(var.array_elements, 12);
        assert!(var.is_const);
        let mut offset = 6;
        var.set_offset(false, &mut offset);
        assert_eq!(var.offset, 8);
        assert_eq!(offset, 8 + 48);
        var.set_offset(true, &mut offset);
        assert_eq!(var.offset, 0);
        let v = ConstexprValue {
            values: vec![1.5f32.to_bits(), 2.0f32.to_bits()],
            comp_type: CompType::Float,
        };
        assert_eq!(constexpr_to_string(&v), "float2(1.5f, 2.0f)");
        let v = ConstexprValue {
            values: vec![f32::NAN.to_bits()],
            comp_type: CompType::Float,
        };
        assert_eq!(constexpr_to_string(&v), "uintBitsToFloat(0x7FC00000u)");
        assert_eq!(to_string_exact(3.0), "3.0f");
    }
}
