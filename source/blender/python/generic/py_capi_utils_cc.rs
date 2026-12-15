//! CPython utilities: array conversion, `O&` parsers, exceptions,
//! namespaces, flag sets, expression evaluation and integer checks.
//!
//! Python-bridge logic modelled over stand-in records. The CPython C-API
//! runtime is a named omission in `STATUS`; no upstream C++ is copied.
//! Functions after the array/parsers section are excluded upstream under
//! `MATH_STANDALONE`; that split is recorded in `MATH_STANDALONE_EXCLUDED`.

pub const ORIGINAL_PATH: &str = "source/blender/python/generic/py_capi_utils.cc";
pub const ORIGINAL_LINES: u32 = 2236;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/PyTypeObject creation, refcounting, argument parsing); interpreter execution (PyRun_String, imports, traceback display)";

pub const MATH_STANDALONE_EXCLUDED: &[&str] = &[
    "PyC_ObSpit", "PyC_ExceptionBuffer", "PyC_UnicodeAsBytes",
    "PyC_DefaultNameSpace", "PyC_RunQuicky", "PyC_FlagSet_ToBitfield",
    "PyC_RunString_AsNumber", "PyC_MemoryView_FromBufferOwned",
];

#[derive(Debug, Clone, PartialEq)]
pub enum PyValue {
    None, Bool(bool), Int(i64), Float(f64), Str(String),
    Bytes(Vec<u8>), Seq(Vec<PyValue>), Set(Vec<PyValue>), Other(String),
}
impl PyValue {
    pub fn type_name(&self) -> &str {
        match self {
            PyValue::None => "NoneType", PyValue::Bool(_) => "bool",
            PyValue::Int(_) => "int", PyValue::Float(_) => "float",
            PyValue::Str(_) => "str", PyValue::Bytes(_) => "bytes",
            PyValue::Seq(_) => "tuple", PyValue::Set(_) => "set",
            PyValue::Other(t) => t,
        }
    }
    pub fn as_f64(&self) -> Option<f64> {
        match self {
            PyValue::Float(f) => Some(*f),
            PyValue::Int(i) => Some(*i as f64),
            PyValue::Bool(b) => Some(if *b { 1.0 } else { 0.0 }),
            _ => None,
        }
    }
    pub fn as_i64(&self) -> Option<i64> {
        match self {
            PyValue::Int(i) => Some(*i),
            PyValue::Bool(b) => Some(if *b { 1 } else { 0 }),
            _ => None,
        }
    }
}

/// Element type for `PyC_AsArray`: float, long or bool, with the C item
/// size selecting the concrete width (float 4/8, ints 1/2/4/8).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArrayType { Float, Long, Bool }
impl ArrayType {
    pub fn type_name(&self) -> &'static str {
        match self { ArrayType::Float => "float", ArrayType::Long => "int",
                     ArrayType::Bool => "bool" }
    }
    fn valid_size(&self, size: usize) -> bool {
        match self {
            ArrayType::Float => matches!(size, 4 | 8),
            _ => matches!(size, 1 | 2 | 4 | 8),
        }
    }
}
#[derive(Debug, Clone, PartialEq)]
pub enum ArrayData { Floats(Vec<f64>), Ints(Vec<i64>), Bools(Vec<bool>) }
/// `PyC_AsArray_FAST`/`PyC_AsArray`: exact length required; conversion
/// failure of any item is one combined `TypeError`. Bool items convert
/// via long truthiness upstream.
pub fn as_array(value: &PyValue, length: usize, ty: ArrayType,
                item_size: usize, error_prefix: &str)
    -> Result<ArrayData, String>
{
    let items = match value {
        PyValue::Seq(items) => items,
        _ => return Err(error_prefix.to_string()),
    };
    if items.len() != length {
        return Err(format!(
            "{error_prefix:.200}: invalid sequence length. expected {length}, \
             got {}", items.len()));
    }
    if !ty.valid_size(item_size) {
        return Err(format!("{error_prefix}: internal error {} is invalid",
                           ty.type_name()));
    }
    let failed = || format!("{error_prefix}: one or more items could not be \
                             used as a {}", ty.type_name());
    match ty {
        ArrayType::Float => items.iter().map(|i| i.as_f64().ok_or_else(failed))
            .collect::<Result<Vec<_>, _>>().map(ArrayData::Floats),
        ArrayType::Long => items.iter().map(|i| i.as_i64().ok_or_else(failed))
            .collect::<Result<Vec<_>, _>>().map(ArrayData::Ints),
        ArrayType::Bool => items.iter()
            .map(|i| i.as_i64().map(|v| v != 0).ok_or_else(failed))
            .collect::<Result<Vec<_>, _>>().map(ArrayData::Bools),
    }
}
/// `PyC_AsArray_Multi`: nested sequences flattened row-major, each level
/// length-checked against `dims`.
pub fn as_array_multi(value: &PyValue, dims: &[usize], ty: ArrayType,
                      item_size: usize, error_prefix: &str)
    -> Result<ArrayData, String>
{
    if dims.len() <= 1 {
        return as_array(value, dims.first().copied().unwrap_or(0), ty,
                        item_size, error_prefix);
    }
    let items = match value {
        PyValue::Seq(items) => items,
        _ => return Err(error_prefix.to_string()),
    };
    if items.len() != dims[0] {
        return Err(format!(
            "{error_prefix:.200}: invalid sequence length. expected {}, got {}",
            dims[0], items.len()));
    }
    let mut floats = Vec::new();
    let mut ints = Vec::new();
    let mut bools = Vec::new();
    for item in items {
        match as_array_multi(item, &dims[1..], ty, item_size, error_prefix)? {
            ArrayData::Floats(v) => floats.extend(v),
            ArrayData::Ints(v) => ints.extend(v),
            ArrayData::Bools(v) => bools.extend(v),
        }
    }
    Ok(match ty {
        ArrayType::Float => ArrayData::Floats(floats),
        ArrayType::Long => ArrayData::Ints(ints),
        ArrayType::Bool => ArrayData::Bools(bools),
    })
}

/// Tuple packers: `F32`/`F64` widen to Python floats, `I32FromBool`
/// yields bools from ints, `String` fails whole on any bad string.
pub fn tuple_pack_f32(array: &[f32]) -> Vec<PyValue> {
    array.iter().map(|v| PyValue::Float(*v as f64)).collect()
}
pub fn tuple_pack_f64(array: &[f64]) -> Vec<PyValue> {
    array.iter().map(|v| PyValue::Float(*v)).collect()
}
pub fn tuple_pack_i32(array: &[i32]) -> Vec<PyValue> {
    array.iter().map(|v| PyValue::Int(*v as i64)).collect()
}
pub fn tuple_pack_i32_from_bool(array: &[i32]) -> Vec<PyValue> {
    array.iter().map(|v| PyValue::Bool(*v != 0)).collect()
}
pub fn tuple_pack_bool(array: &[bool]) -> Vec<PyValue> {
    array.iter().map(|v| PyValue::Bool(*v)).collect()
}
pub fn tuple_pack_string(array: &[Option<&str>]) -> Option<Vec<PyValue>> {
    array.iter().map(|s| s.map(|s| PyValue::Str(s.to_string()))).collect()
}
/// Nested tuple packing by dims (row-major input).
#[derive(Debug, Clone, PartialEq)]
pub enum Nested { Leaf(PyValue), Tuple(Vec<Nested>) }
pub fn tuple_pack_multi(values: &[PyValue], dims: &[usize]) -> Nested {
    if dims.len() <= 1 {
        return Nested::Tuple(values.iter().take(dims.first().copied().unwrap_or(0))
            .cloned().map(Nested::Leaf).collect());
    }
    let stride: usize = dims[1..].iter().product();
    Nested::Tuple((0..dims[0]).map(|i| {
        tuple_pack_multi(&values[i * stride..(i + 1) * stride], &dims[1..])
    }).collect())
}
/// `PyC_Tuple_Fill`/`PyC_List_Fill`: every slot the same value.
pub fn tuple_fill(len: usize, value: &PyValue) -> Vec<PyValue> {
    vec![value.clone(); len]
}

/// Strict bool: only 0/1 (bool or int), unlike Python truthiness.
pub fn parse_bool(value: &PyValue) -> Result<bool, String> {
    match value.as_i64() {
        Some(0) => Ok(false),
        Some(1) => Ok(true),
        _ => Err(format!("expected a bool or int (0/1), got {}",
                         value.type_name())),
    }
}
pub fn parse_optional<T>(value: &PyValue,
                         f: impl Fn(&PyValue) -> Result<T, String>)
    -> Result<Option<T>, String>
{
    if matches!(value, PyValue::None) { Ok(None) } else { f(value).map(Some) }
}
pub fn parse_optional_int(value: &PyValue) -> Result<Option<i32>, String> {
    parse_optional(value, |v| v.as_i64().map(|i| i as i32)
        .ok_or_else(|| "expected int".to_string()))
}
pub fn parse_optional_double(value: &PyValue) -> Result<Option<f64>, String> {
    parse_optional(value, |v| v.as_f64()
        .ok_or_else(|| "expected float".to_string()))
}
pub fn parse_optional_float(value: &PyValue) -> Result<Option<f32>, String> {
    parse_optional_double(value).map(|o| o.map(|f| f as f32))
}
pub fn parse_optional_uint(value: &PyValue) -> Result<Option<u32>, String> {
    parse_optional(value, |v| long_as_u32(v).map_err(|e| e.to_string()))
}
pub fn parse_optional_bool(value: &PyValue) -> Result<Option<bool>, String> {
    if matches!(value, PyValue::None) { return Ok(None); }
    parse_bool(value).map(Some).map_err(|_| format!(
        "expected a bool, int (0/1), or None, got {}", value.type_name()))
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RectI { pub xmin: i32, pub ymin: i32, pub xmax: i32, pub ymax: i32 }
/// Parse `((x1, y1), (x2, y2))`.
pub fn parse_rect_i(value: &PyValue) -> Result<RectI, String> {
    let pair = |v: &PyValue| -> Result<(i32, i32), String> {
        match v {
            PyValue::Seq(items) if items.len() == 2 => Ok((
                items[0].as_i64().ok_or("rect: expected int")? as i32,
                items[1].as_i64().ok_or("rect: expected int")? as i32)),
            _ => Err("rect: expected ((x1, y1), (x2, y2))".to_string()),
        }
    };
    match value {
        PyValue::Seq(items) if items.len() == 2 => {
            let (xmin, ymin) = pair(&items[0])?;
            let (xmax, ymax) = pair(&items[1])?;
            Ok(RectI { xmin, ymin, xmax, ymax })
        }
        _ => Err("rect: expected ((x1, y1), (x2, y2))".to_string()),
    }
}
pub fn parse_optional_rect_i(value: &PyValue) -> Result<Option<RectI>, String> {
    parse_optional(value, parse_rect_i)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StringEnumItem { pub value: i32, pub id: &'static str }
pub fn parse_string_enum(items: &[StringEnumItem], value: &PyValue)
    -> Result<i32, String>
{
    let s = match value {
        PyValue::Str(s) => s,
        other => return Err(format!("expected a string, got {}",
                                    other.type_name())),
    };
    items.iter().find(|i| i.id == s).map(|i| i.value).ok_or_else(|| {
        let ids: Vec<&str> = items.iter().map(|i| i.id).collect();
        format!("expected a string in {ids:?}, got '{s}'")
    })
}
pub fn string_enum_find_id(items: &[StringEnumItem], value: i32)
    -> Option<&'static str>
{
    items.iter().find(|i| i.value == value).map(|i| i.id)
}
/// `__deepcopy__` argument check: optional memo dict only.
pub fn check_args_deepcopy(args: &[PyValue]) -> bool {
    args.is_empty() || (args.len() == 1
        && matches!(&args[0], PyValue::Other(t) if t.as_str() == "dict"))
}

/// Debug spit formatting (`<null>` for null).
pub fn ob_spit(name: &str, value: Option<(&str, i32, usize, &str)>) -> String {
    match value {
        None => format!("<{name}> : <null>"),
        Some((repr, refcount, ptr, ty)) =>
            format!("<{name}> : {repr} ref:{refcount}, ptr:{ptr:#x}, type: {ty}"),
    }
}
pub fn ob_spit_str(value: Option<(&str, i32, usize, &str)>) -> String {
    match value {
        None => "<null>".to_string(),
        Some((repr, refcount, ptr, ty)) =>
            format!(" ref={refcount}, ptr={ptr:#x}, type={ty}, value={repr:.200}"),
    }
}

/// Prefix a new exception message with the existing one, when present:
/// `"new, old"`; a non-string old value is shown as `Type(value)`.
pub fn err_format_prefix(new_msg: &str, existing: Option<&PyValue>) -> String {
    match existing {
        None => new_msg.to_string(),
        Some(PyValue::Str(s)) => format!("{new_msg}, {s}"),
        Some(other) => format!("{new_msg}, {}({other:?})", other.type_name()),
    }
}
/// SystemExit code capture: `None`/missing is 0, int is itself, any
/// other object is 1.
pub fn system_exit_code(code: Option<&PyValue>) -> i32 {
    match code {
        None | Some(PyValue::None) => 0,
        Some(PyValue::Int(i)) => *i as i32,
        Some(_) => 1,
    }
}
/// Simple exception buffer: syntax errors show only their first tuple
/// element; unprintable values get a placeholder.
pub fn exception_buffer_simple(is_syntax_error: bool, value: &PyValue) -> String {
    if is_syntax_error {
        if let PyValue::Seq(items) = value {
            if let Some(first) = items.first() {
                return format!("{first:?}");
            }
        }
    }
    match value {
        PyValue::Str(s) => s.clone(),
        other => format!("{other:?}"),
    }
}
pub fn frozen_set_from_strings(strings: &[&str]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for s in strings {
        if !out.iter().any(|o| o == s) { out.push(s.to_string()); }
    }
    out
}

/// Unicode/bytes coercion: UTF-8 first, then raw bytes, then filesystem
/// encoding. Modelled as: strings encode, bytes pass through.
pub fn unicode_as_bytes(value: &PyValue) -> Result<Vec<u8>, String> {
    match value {
        PyValue::Str(s) => Ok(s.as_bytes().to_vec()),
        PyValue::Bytes(b) => Ok(b.clone()),
        other => Err(format!("expected str or bytes, got {}", other.type_name())),
    }
}
pub fn unicode_from_bytes(bytes: &[u8]) -> String {
    // Lossy stand-in for the surrogateescape filesystem decoding.
    String::from_utf8_lossy(bytes).into_owned()
}
/// `O&` unicode-as-bytes converter; cleanup signal when coercion owned
/// the buffer. `OrNone` accepts `None` leaving the data clear.
pub fn parse_unicode_as_bytes(value: &PyValue, or_none: bool)
    -> Result<Option<Vec<u8>>, String>
{
    if or_none && matches!(value, PyValue::None) { return Ok(None); }
    unicode_as_bytes(value).map(Some)
}

/// Default namespace: a fresh `__main__` with `__name__`, `__file__`
/// and `__builtins__`. Backup/restore swap `__main__` in sys.modules.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NameSpace {
    pub name: String,
    pub file: String,
    pub entries: Vec<(String, String)>,
}
pub fn default_namespace(filename: &str) -> NameSpace {
    NameSpace { name: "__main__".to_string(), file: filename.to_string(),
                entries: Vec::new() }
}
pub fn module_add_to_sys_modules(sys_modules: &mut Vec<(String, String)>,
                                 module_name: Option<&str>,
                                 module_id: &str) -> i32 {
    match module_name {
        None => -1,
        Some(name) => {
            sys_modules.retain(|(k, _)| k != name);
            sys_modules.push((name.to_string(), module_id.to_string()));
            0
        }
    }
}

/// Flag-set interchange between int bitfields and sets of strings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FlagSetItem { pub value: i32, pub identifier: &'static str }
pub fn flag_set_as_string(items: &[FlagSetItem]) -> String {
    let ids: Vec<&str> = items.iter().map(|i| i.identifier).collect();
    format!("{ids:?}")
}
pub fn flag_set_value_from_id(items: &[FlagSetItem], identifier: &str,
                              error_prefix: &str) -> Result<i32, String> {
    items.iter().find(|i| i.identifier == identifier).map(|i| i.value)
        .ok_or_else(|| format!("{error_prefix}: '{identifier:.200}' not found \
                                in ({})", flag_set_as_string(items)))
}
pub fn flag_set_to_bitfield(items: &[FlagSetItem], value: &PyValue,
                            error_prefix: &str) -> Result<i32, String> {
    let set = match value {
        PyValue::Set(s) => s,
        other => return Err(format!("{error_prefix:.200} expected a set, not {:.200}",
                                    other.type_name())),
    };
    let mut flag = 0;
    for member in set {
        let id = match member {
            PyValue::Str(s) => s,
            other => return Err(format!(
                "{error_prefix:.200} set must contain strings, not {:.200}",
                other.type_name())),
        };
        flag |= flag_set_value_from_id(items, id, error_prefix)?;
    }
    Ok(flag)
}
pub fn flag_set_from_bitfield(items: &[FlagSetItem], flag: i32) -> Vec<String> {
    items.iter().filter(|i| i.value & flag != 0)
        .map(|i| i.identifier.to_string()).collect()
}

/// Expression-result conversion (`PyC_RunString_As*`): evaluation itself
/// is the omitted interpreter; these model the result handling. Numbers
/// sum tuple items; non-finite results become 0.0.
pub fn run_string_as_number(result: &PyValue) -> Result<f64, String> {
    let val = match result {
        PyValue::Seq(items) => {
            let mut sum = 0.0;
            for item in items {
                sum += item.as_f64().ok_or("expected a number")?;
            }
            sum
        }
        other => other.as_f64().ok_or("expected a number")?,
    };
    Ok(if val.is_finite() { val } else { 0.0 })
}
pub const RUN_STRING_IMPORTS_STAR: &[&str] = &["math"];
pub fn run_string_as_string(result: &PyValue, or_none: bool)
    -> Result<Option<String>, String>
{
    match result {
        PyValue::None if or_none => Ok(None),
        PyValue::Str(s) => Ok(Some(s.clone())),
        other => Err(format!("expected a string, got {}", other.type_name())),
    }
}
/// Flush `sys.stdout`/`sys.stderr`, ignoring errors.
pub const STD_FILES: &[&str] = &["stdout", "stderr"];

/// Overflow-checked integer conversion; -1 (or all-ones) on error
/// upstream, modelled as `Err` with the upstream message.
pub fn long_as_bool(value: &PyValue) -> Result<i32, &'static str> {
    match value.as_i64() {
        Some(v) if (0..=1).contains(&v) => Ok(v as i32),
        Some(_) => Err("Python number not a bool (0/1)"),
        None => Err("expected int"),
    }
}
macro_rules! long_as_signed {
    ($name:ident, $ty:ty, $label:literal) => {
        pub fn $name(value: &PyValue) -> Result<$ty, &'static str> {
            match value.as_i64() {
                Some(v) if v >= <$ty>::MIN as i64 && v <= <$ty>::MAX as i64 =>
                    Ok(v as $ty),
                Some(_) => Err(concat!("Python int too large to convert to C ",
                                       $label)),
                None => Err("expected int"),
            }
        }
    };
}
long_as_signed!(long_as_i8, i8, "int8");
long_as_signed!(long_as_i16, i16, "int16");
macro_rules! long_as_unsigned {
    ($name:ident, $ty:ty, $label:literal) => {
        pub fn $name(value: &PyValue) -> Result<$ty, &'static str> {
            // Unsigned converters fall back to `__index__` upstream,
            // matching the signed ones.
            match value.as_i64() {
                Some(v) if v >= 0 && (v as u64) <= <$ty>::MAX as u64 =>
                    Ok(v as $ty),
                Some(_) => Err(concat!("Python int too large to convert to C ",
                                       $label)),
                None => Err("expected int"),
            }
        }
    };
}
long_as_unsigned!(long_as_u8, u8, "uint8");
long_as_unsigned!(long_as_u16, u16, "uint16");
long_as_unsigned!(long_as_u32, u32, "uint32");
pub fn long_as_u64(value: &PyValue) -> Result<u64, &'static str> {
    match value.as_i64() {
        Some(v) if v >= 0 => Ok(v as u64),
        Some(_) => Err("Python int too large to convert to C uint64"),
        None => Err("expected int"),
    }
}

/// `struct`-module format character helpers.
pub fn struct_fmt_type_from_str(typestr: &str) -> Option<char> {
    let mut chars = typestr.chars();
    match chars.next()? {
        '!' | '<' | '=' | '>' | '@' => chars.next(),
        c => Some(c),
    }
}
pub fn struct_fmt_is_float(format: char) -> bool {
    matches!(format, 'f' | 'd' | 'e')
}
pub fn struct_fmt_is_int(format: char) -> bool {
    matches!(format, 'i' | 'I' | 'l' | 'L' | 'h' | 'H' | 'b' | 'B'
             | 'q' | 'Q' | 'n' | 'N' | 'P')
}
pub fn struct_fmt_is_byte(format: char) -> bool {
    matches!(format, 'c' | 's' | 'p')
}
pub fn struct_fmt_is_bool(format: char) -> bool { format == '?' }
pub fn dict_keys_are_strings(keys: &[PyValue]) -> bool {
    keys.iter().all(|k| matches!(k, PyValue::Str(_)))
}

/// Owned memoryview: shape/strides snapshot, buffer freed on release
/// even when creation fails. Writable requests on read-only buffers
/// fail; format/shape/strides are only exposed when requested.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwnedMemoryView {
    pub bytes: Vec<u8>,
    pub readonly: bool,
    pub format: String,
    pub shape: Vec<isize>,
    pub strides: Vec<isize>,
    pub itemsize: isize,
}
pub const BUF_WRITABLE: i32 = 0x0001;
pub const BUF_FORMAT: i32 = 0x0004;
pub const BUF_ND: i32 = 0x0008;
pub const BUF_STRIDES: i32 = 0x0010 | BUF_ND;
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BufferView {
    pub len: usize,
    pub readonly: bool,
    pub itemsize: isize,
    pub format: Option<String>,
    pub shape: Option<Vec<isize>>,
    pub strides: Option<Vec<isize>>,
}
impl OwnedMemoryView {
    pub fn get_buffer(&self, flags: i32) -> Result<BufferView, &'static str> {
        if self.readonly && flags & BUF_WRITABLE == BUF_WRITABLE {
            return Err("BPyMemoryViewOwned: object is not writable");
        }
        Ok(BufferView {
            len: self.bytes.len(),
            readonly: self.readonly,
            itemsize: self.itemsize,
            format: (flags & BUF_FORMAT == BUF_FORMAT)
                .then(|| self.format.clone()),
            shape: (flags & BUF_ND == BUF_ND).then(|| self.shape.clone()),
            strides: (flags & BUF_STRIDES == BUF_STRIDES)
                .then(|| self.strides.clone()),
        })
    }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn arrays() {
        let v = PyValue::Seq(vec![PyValue::Float(1.0), PyValue::Int(2)]);
        assert_eq!(as_array(&v, 2, ArrayType::Float, 8, "x"),
                   Ok(ArrayData::Floats(vec![1.0, 2.0])));
        assert!(as_array(&v, 3, ArrayType::Float, 8, "x").is_err());
        let nested = PyValue::Seq(vec![
            PyValue::Seq(vec![PyValue::Int(1), PyValue::Int(2)]),
            PyValue::Seq(vec![PyValue::Int(3), PyValue::Int(4)])]);
        assert_eq!(as_array_multi(&nested, &[2, 2], ArrayType::Long, 4, "x"),
                   Ok(ArrayData::Ints(vec![1, 2, 3, 4])));
    }
    #[test] fn parsers() {
        assert_eq!(parse_bool(&PyValue::Int(1)), Ok(true));
        assert!(parse_bool(&PyValue::Int(2)).is_err());
        assert_eq!(parse_optional_int(&PyValue::None), Ok(None));
        let rect = PyValue::Seq(vec![
            PyValue::Seq(vec![PyValue::Int(0), PyValue::Int(1)]),
            PyValue::Seq(vec![PyValue::Int(3), PyValue::Int(4)])]);
        assert_eq!(parse_rect_i(&rect).unwrap().xmax, 3);
        assert!(check_args_deepcopy(&[]));
    }
    #[test] fn flags_and_ints() {
        let items = [FlagSetItem { value: 1, identifier: "A" },
                     FlagSetItem { value: 2, identifier: "B" }];
        let set = PyValue::Set(vec![PyValue::Str("A".into()),
                                    PyValue::Str("B".into())]);
        assert_eq!(flag_set_to_bitfield(&items, &set, "x"), Ok(3));
        assert_eq!(flag_set_from_bitfield(&items, 2), vec!["B"]);
        assert!(long_as_i8(&PyValue::Int(200)).is_err());
        assert_eq!(long_as_u32(&PyValue::Int(7)), Ok(7));
        assert_eq!(system_exit_code(Some(&PyValue::Str("bye".into()))), 1);
        assert_eq!(run_string_as_number(&PyValue::Float(f64::INFINITY)),
                   Ok(0.0));
    }
    #[test] fn struct_fmt() {
        assert_eq!(struct_fmt_type_from_str("<f"), Some('f'));
        assert!(struct_fmt_is_float('e') && struct_fmt_is_int('Q'));
        assert!(struct_fmt_is_byte('s') && struct_fmt_is_bool('?'));
        assert!(dict_keys_are_strings(&[PyValue::Str("a".into())]));
    }
}
