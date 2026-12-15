//! Rust port of `source/blender/python/intern/bpy_utils_units.cc`.
//!
//! The `bpy.utils.units` module: unit-system/category name tables exposed
//! as struct-sequences, plus `to_value` / `to_string` conversion entry
//! points. Validation logic and error messages are ported exactly; the
//! actual unit parsing/formatting lives in `BKE_unit` upstream and is
//! injected here as a backend trait. No CPython FFI.

pub const ORIGINAL_PATH: &str = "source/blender/python/intern/bpy_utils_units.cc";
pub const ORIGINAL_LINES: u32 = 391;
pub const STATUS: &str =
    "written-partial: BKE_unit string replace/format and Python expression evaluation behind backend trait, CPython FFI omitted";

pub const MODULE_NAME: &str = "bpy.utils.units";
pub const MODULE_DOC: &str = "This module contains some data/methods regarding units handling.\n";

/// Unit systems, index-aligned with the `BKE_unit` system enum.
pub const UNIT_SYSTEM_ITEMS: &[&str] = &["NONE", "METRIC", "IMPERIAL"];

/// Unit categories, index-aligned with the `B_UNIT_*` enum in
/// `BKE_unit.hh` (`B_UNIT_NONE = 0` .. `B_UNIT_AUDIO_LEVEL = 17`,
/// `B_UNIT_TYPE_TOT = 18`); the upstream static assert pins this length.
pub const UNIT_CATEGORY_ITEMS: &[&str] = &[
    "NONE",
    "LENGTH",
    "AREA",
    "VOLUME",
    "MASS",
    "ROTATION",
    "TIME",
    "TIME_ABSOLUTE",
    "VELOCITY",
    "ACCELERATION",
    "CAMERA",
    "POWER",
    "TEMPERATURE",
    "WAVELENGTH",
    "COLOR_TEMPERATURE",
    "FREQUENCY",
    "WAVELENGTH_UM",
    "AUDIO_LEVEL",
];

/// `B_UNIT_TYPE_TOT` from `BKE_unit.hh`.
pub const B_UNIT_TYPE_TOT: usize = 18;
/// Number of unit systems (`UNIT_SYSTEM_TOT` counts NONE/METRIC/IMPERIAL).
pub const UNIT_SYSTEM_TOT: usize = 3;

const _: () = assert!(UNIT_CATEGORY_ITEMS.len() == B_UNIT_TYPE_TOT);
const _: () = assert!(UNIT_SYSTEM_ITEMS.len() == UNIT_SYSTEM_TOT);

/// Category indices, mirroring the `B_UNIT_*` values.
pub mod category {
    pub const NONE: usize = 0;
    pub const LENGTH: usize = 1;
    pub const AREA: usize = 2;
    pub const VOLUME: usize = 3;
    pub const MASS: usize = 4;
    pub const ROTATION: usize = 5;
    pub const TIME: usize = 6;
    pub const TIME_ABSOLUTE: usize = 7;
    pub const VELOCITY: usize = 8;
    pub const ACCELERATION: usize = 9;
    pub const CAMERA: usize = 10;
    pub const POWER: usize = 11;
    pub const TEMPERATURE: usize = 12;
    pub const WAVELENGTH: usize = 13;
    pub const COLOR_TEMPERATURE: usize = 14;
    pub const FREQUENCY: usize = 15;
    pub const WAVELENGTH_UM: usize = 16;
    pub const AUDIO_LEVEL: usize = 17;
}

/// System indices.
pub mod system {
    pub const NONE: usize = 0;
    pub const METRIC: usize = 1;
    pub const IMPERIAL: usize = 2;
}

/// Model of a `PyStructSequence` type+instance pair built from strings:
/// a named tuple whose fields and values are the same strings.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StructSequence {
    pub type_name: &'static str,
    pub doc: &'static str,
    pub fields: &'static [&'static str],
}

impl StructSequence {
    /// Field access by name, like attribute access on the struct-sequence.
    pub fn get(&self, field: &str) -> Option<&'static str> {
        self.fields.iter().find(|name| **name == field).copied()
    }
    pub fn len(&self) -> usize {
        self.fields.len()
    }
    pub fn is_empty(&self) -> bool {
        self.fields.is_empty()
    }
}

/// Port of `py_structseq_from_strings` for the systems table.
pub fn systems_structseq() -> StructSequence {
    StructSequence {
        type_name: "bpy.utils.units.systems",
        doc: "This named tuple contains all predefined unit systems",
        fields: UNIT_SYSTEM_ITEMS,
    }
}

/// Port of `py_structseq_from_strings` for the categories table.
pub fn categories_structseq() -> StructSequence {
    StructSequence {
        type_name: "bpy.utils.units.categories",
        doc: "This named tuple contains all predefined unit names",
        fields: UNIT_CATEGORY_ITEMS,
    }
}

fn index_in_array(items: &[&str], value: &str) -> Option<usize> {
    items.iter().position(|item| *item == value)
}

/// `BKE_unit_is_valid`: range check only (any in-range combination is
/// accepted at this layer, exactly as upstream).
pub fn unit_is_valid(system: usize, category: usize) -> bool {
    system <= UNIT_SYSTEM_TOT && category <= B_UNIT_TYPE_TOT
}

/// Validation failure, carrying the exact `ValueError` message upstream
/// formats (with the `%.200s` truncation applied).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnitsError(pub String);

impl std::fmt::Display for UnitsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for UnitsError {}

fn truncate_200(s: &str) -> &str {
    // %.200s truncates by bytes; stay on a char boundary for safety.
    if s.len() <= 200 {
        s
    } else {
        let mut end = 200;
        while !s.is_char_boundary(end) {
            end -= 1;
        }
        &s[..end]
    }
}

/// Port of `bpyunits_validate`: resolve names to indices, rejecting
/// unknown systems/categories and invalid combinations.
pub fn validate(system_name: &str, category_name: &str) -> Result<(usize, usize), UnitsError> {
    let system = index_in_array(UNIT_SYSTEM_ITEMS, system_name).ok_or_else(|| {
        UnitsError(format!("Unknown unit system specified: {}.", truncate_200(system_name)))
    })?;
    let category = index_in_array(UNIT_CATEGORY_ITEMS, category_name).ok_or_else(|| {
        UnitsError(format!(
            "Unknown unit category specified: {}.",
            truncate_200(category_name)
        ))
    })?;
    if !unit_is_valid(system, category) {
        return Err(UnitsError(format!(
            "{} / {} unit system/category combination is not valid.",
            truncate_200(system_name),
            truncate_200(category_name)
        )));
    }
    Ok((system, category))
}

/// The `BKE_unit` operations this module delegates to, plus evaluation of
/// the rewritten arithmetic string (a Python `eval` upstream).
pub trait UnitBackend {
    /// Rewrite unit suffixes in `input` into a plain arithmetic
    /// expression (`BKE_unit_replace_string`, scale fixed at 1.0 here).
    fn replace_string(
        &self,
        input: &str,
        reference_unit: Option<&str>,
        system: usize,
        category: usize,
    ) -> String;
    /// Evaluate the rewritten expression as a number.
    fn evaluate(&self, expression: &str) -> Option<f64>;
    /// Adaptive value formatting (`BKE_unit_value_as_string_adaptive`
    /// with the fixed flags used upstream).
    fn value_as_string_adaptive(
        &self,
        value: f64,
        precision: i32,
        system: usize,
        category: usize,
        split_unit: bool,
    ) -> String;
    /// Keyboard-friendly unit spelling (`BKE_unit_name_to_alt`).
    fn name_to_alt(&self, text: &str, system: usize, category: usize) -> String;
}

/// `to_value(unit_system, unit_category, str_input, *, str_ref_unit=None)`.
pub fn to_value(
    backend: &dyn UnitBackend,
    unit_system: &str,
    unit_category: &str,
    str_input: &str,
    str_ref_unit: Option<&str>,
) -> Result<f64, UnitsError> {
    let (system, category) = validate(unit_system, unit_category)?;
    // Upstream copies into a buffer of `2 * len + 64` before rewriting.
    let converted = backend.replace_string(str_input, str_ref_unit, system, category);
    backend.evaluate(&converted).ok_or_else(|| {
        UnitsError(format!(
            "'{}' (converted as '{}') could not be evaluated.",
            truncate_200(str_input),
            converted
        ))
    })
}

/// `to_string(unit_system, unit_category, value, *, precision=3,
/// split_unit=False, compatible_unit=False)`.
#[allow(clippy::too_many_arguments)]
pub fn to_string(
    backend: &dyn UnitBackend,
    unit_system: &str,
    unit_category: &str,
    value: f64,
    precision: i32,
    split_unit: bool,
    compatible_unit: bool,
) -> Result<String, UnitsError> {
    let (system, category) = validate(unit_system, unit_category)?;
    let text = backend.value_as_string_adaptive(value, precision, system, category, split_unit);
    Ok(if compatible_unit {
        backend.name_to_alt(&text, system, category)
    } else {
        text
    })
}

/// One row of the Python method table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MethodDef {
    pub name: &'static str,
    pub flags: &'static str,
    pub signature: &'static str,
    pub keywords: &'static [&'static str],
}

/// `bpyunits_methods`, in declaration order.
pub const METHODS: &[MethodDef] = &[
    MethodDef {
        name: "to_value",
        flags: "METH_VARARGS | METH_KEYWORDS",
        signature: "to_value(unit_system, unit_category, str_input, *, str_ref_unit=None)",
        keywords: &["unit_system", "unit_category", "str_input", "str_ref_unit"],
    },
    MethodDef {
        name: "to_string",
        flags: "METH_VARARGS | METH_KEYWORDS",
        signature: "to_string(unit_system, unit_category, value, *, precision=3, \
                    split_unit=False, compatible_unit=False)",
        keywords: &[
            "unit_system",
            "unit_category",
            "value",
            "precision",
            "split_unit",
            "compatible_unit",
        ],
    },
];

/// Stand-in for the created module object. Upstream `m_size` is -1
/// (re-initialisation copies the module dict) and the module is also
/// registered in the interpreter's module dictionary.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UtilsUnitsModule {
    pub name: &'static str,
    pub doc: &'static str,
    pub methods: &'static [MethodDef],
    pub systems: StructSequence,
    pub categories: StructSequence,
}

/// Port of `BPY_utils_units`.
pub fn bpy_utils_units() -> UtilsUnitsModule {
    UtilsUnitsModule {
        name: MODULE_NAME,
        doc: MODULE_DOC,
        methods: METHODS,
        systems: systems_structseq(),
        categories: categories_structseq(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct FakeBackend;
    impl UnitBackend for FakeBackend {
        fn replace_string(&self, input: &str, _r: Option<&str>, _s: usize, _c: usize) -> String {
            input.trim_end_matches('m').to_string()
        }
        fn evaluate(&self, expression: &str) -> Option<f64> {
            expression.parse().ok()
        }
        fn value_as_string_adaptive(
            &self,
            value: f64,
            precision: i32,
            _s: usize,
            _c: usize,
            _split: bool,
        ) -> String {
            format!("{:.*}m²", precision as usize, value)
        }
        fn name_to_alt(&self, text: &str, _s: usize, _c: usize) -> String {
            text.replace('²', "2")
        }
    }

    #[test]
    fn tables_align_with_enums() {
        assert_eq!(UNIT_CATEGORY_ITEMS[category::LENGTH], "LENGTH");
        assert_eq!(UNIT_CATEGORY_ITEMS[category::AUDIO_LEVEL], "AUDIO_LEVEL");
        assert_eq!(UNIT_SYSTEM_ITEMS[system::IMPERIAL], "IMPERIAL");
    }

    #[test]
    fn validate_rejects_unknown_names() {
        assert_eq!(validate("METRIC", "LENGTH").unwrap(), (1, 1));
        assert_eq!(
            validate("ROMAN", "LENGTH").unwrap_err().0,
            "Unknown unit system specified: ROMAN."
        );
        assert_eq!(
            validate("METRIC", "WEIGHT").unwrap_err().0,
            "Unknown unit category specified: WEIGHT."
        );
    }

    #[test]
    fn conversions_flow_through_backend() {
        let backend = FakeBackend;
        assert_eq!(to_value(&backend, "METRIC", "LENGTH", "2.5m", None).unwrap(), 2.5);
        assert!(to_value(&backend, "METRIC", "LENGTH", "abc", None).is_err());
        assert_eq!(
            to_string(&backend, "METRIC", "AREA", 1.5, 3, false, true).unwrap(),
            "1.500m2"
        );
    }
}
