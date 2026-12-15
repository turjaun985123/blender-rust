//! Rust conversion of `idprop_utils.cc`: Python-literal representation
//! (`IDP_repr*`) and type naming (`IDP_type_str`) for ID properties.
//! Self-contained: property model and ID plural table duplicated locally.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/idprop_utils.cc";
pub const ORIGINAL_LINES: u32 = 365;
pub const STATUS: &str = "written";

// eIDPropertyType values (DNA_ID_enums.h).
pub const IDP_STRING: i8 = 0;
pub const IDP_INT: i8 = 1;
pub const IDP_FLOAT: i8 = 2;
pub const IDP_ARRAY: i8 = 5;
pub const IDP_GROUP: i8 = 6;
pub const IDP_ID: i8 = 7;
pub const IDP_DOUBLE: i8 = 8;
pub const IDP_IDPARRAY: i8 = 9;
pub const IDP_BOOLEAN: i8 = 10;
pub const IDP_STRUCT_BASE: i8 = 11;
pub const IDP_CURVE_MAPPING: i8 = IDP_STRUCT_BASE;
pub const IDP_COLOR_BAND: i8 = IDP_STRUCT_BASE + 1;
pub const IDP_CURVE_PROFILE: i8 = IDP_STRUCT_BASE + 2;
pub const IDP_STRING_SUB_UTF8: i8 = 0;
pub const IDP_STRING_SUB_BYTE: i8 = 1;

/// Local stand-in for an ID reference; name starts with the 2-letter code.
#[derive(Clone, Debug, PartialEq)]
pub struct IdRef {
    pub name: String,
}

#[derive(Clone, Debug, PartialEq)]
pub enum IdPropValue {
    Str(String),
    Bytes(Vec<u8>),
    Int(i32),
    Float(f32),
    Double(f64),
    Bool(bool),
    IntArray(Vec<i32>),
    FloatArray(Vec<f32>),
    DoubleArray(Vec<f64>),
    BoolArray(Vec<bool>),
    Group(Vec<IdProperty>),
    Id(Option<IdRef>),
    IdpArray(Vec<IdProperty>),
    /// Struct-typed property; payload is the RNA identifier, if known.
    Struct(Option<&'static str>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct IdProperty {
    pub name: String,
    pub value: IdPropValue,
    /// Matching enum UI item name for Int properties, if any.
    pub enum_item_name: Option<String>,
}

impl IdProperty {
    pub fn new(name: &str, value: IdPropValue) -> Self {
        Self { name: name.to_string(), value, enum_item_name: None }
    }
    pub fn type_code(&self) -> i8 {
        match &self.value {
            IdPropValue::Str(_) | IdPropValue::Bytes(_) => IDP_STRING,
            IdPropValue::Int(_) => IDP_INT,
            IdPropValue::Float(_) => IDP_FLOAT,
            IdPropValue::Double(_) => IDP_DOUBLE,
            IdPropValue::Bool(_) => IDP_BOOLEAN,
            IdPropValue::IntArray(_)
            | IdPropValue::FloatArray(_)
            | IdPropValue::DoubleArray(_)
            | IdPropValue::BoolArray(_) => IDP_ARRAY,
            IdPropValue::Group(_) => IDP_GROUP,
            IdPropValue::Id(_) => IDP_ID,
            IdPropValue::IdpArray(_) => IDP_IDPARRAY,
            IdPropValue::Struct(_) => IDP_CURVE_MAPPING,
        }
    }
    pub fn subtype_code(&self) -> i8 {
        match &self.value {
            IdPropValue::Bytes(_) => IDP_STRING_SUB_BYTE,
            IdPropValue::IntArray(_) => IDP_INT,
            IdPropValue::FloatArray(_) => IDP_FLOAT,
            IdPropValue::DoubleArray(_) => IDP_DOUBLE,
            IdPropValue::BoolArray(_) => IDP_BOOLEAN,
            _ => 0,
        }
    }
}

fn idcode_to_name_plural(code: &[u8]) -> Option<&'static str> {
    Some(match code {
        b"AC" => "actions", b"AR" => "armatures", b"BR" => "brushes",
        b"CA" => "cameras", b"CF" => "cache_files", b"CU" => "curves",
        b"CV" => "hair_curves", b"GD" => "annotations", b"GP" => "grease_pencils",
        b"GR" => "collections", b"IM" => "images", b"KE" => "shape_keys",
        b"LA" => "lights", b"LI" => "libraries", b"LP" => "lightprobes",
        b"LS" => "linestyles", b"LT" => "lattices", b"MA" => "materials",
        b"MB" => "metaballs", b"MC" => "movieclips", b"ME" => "meshes",
        b"MS" => "masks", b"NT" => "node_groups", b"OB" => "objects",
        b"OV" => "dynamic_overrides", b"PA" => "particles", b"PL" => "palettes",
        b"PC" => "paint_curves", b"PT" => "pointclouds", b"SC" => "scenes",
        b"SR" => "screens", b"SO" => "sounds", b"SK" => "speakers",
        b"TE" => "textures", b"TX" => "texts", b"VF" => "fonts",
        b"VO" => "volumes", b"WO" => "worlds", b"WS" => "workspaces",
        b"WM" => "window_managers", b"ID" => "link_placeholders",
        _ => return None,
    })
}

/// C `printf("%g", v)`: 6 significant digits, zeros trimmed, exponent
/// form outside [1e-4, 1e6).
pub fn format_g(v: f64) -> String {
    if v.is_nan() {
        return if v.is_sign_negative() { "-nan".into() } else { "nan".into() };
    }
    if v.is_infinite() {
        return if v < 0.0 { "-inf".into() } else { "inf".into() };
    }
    if v == 0.0 {
        return if v.is_sign_negative() { "-0".into() } else { "0".into() };
    }
    let exp = v.abs().log10().floor() as i32;
    if exp < -4 || exp >= 6 {
        let s = format!("{:.5e}", v);
        let (mant, e) = s.split_once('e').unwrap();
        let mant = mant.trim_end_matches('0').trim_end_matches('.');
        let e: i32 = e.parse().unwrap();
        format!("{}e{}{:02}", mant, if e < 0 { "-" } else { "+" }, e.abs())
    } else {
        let s = format!("{:.*}", (5 - exp).max(0) as usize, v);
        if s.contains('.') {
            s.trim_end_matches('0').trim_end_matches('.').to_string()
        } else {
            s
        }
    }
}

/// Escape for a double-quoted Python string: `"` and `\` backslash-escaped,
/// control bytes as `\xHH`, everything else (incl. UTF-8) passed through.
fn append_escaped(out: &mut Vec<u8>, bytes: &[u8], quote: bool) {
    if quote {
        out.push(b'"');
    }
    for &c in bytes {
        match c {
            b'"' => out.extend_from_slice(b"\\\""),
            b'\\' => out.extend_from_slice(b"\\\\"),
            0..=31 => out.extend_from_slice(format!("\\x{:02x}", c).as_bytes()),
            _ => out.push(c),
        }
    }
    if quote {
        out.push(b'"');
    }
}

fn append_bytes_repr(out: &mut Vec<u8>, bytes: &[u8]) {
    out.extend_from_slice(b"b'");
    for &c in bytes {
        if (32..127).contains(&c) {
            if c == b'\\' || c == b'\'' {
                out.push(b'\\');
            }
            out.push(c);
        } else {
            out.extend_from_slice(format!("\\x{:02x}", c).as_bytes());
        }
    }
    out.push(b'\'');
}

fn join_repr(out: &mut Vec<u8>, items: impl Iterator<Item = String>) {
    out.push(b'[');
    for (i, s) in items.enumerate() {
        if i > 0 {
            out.extend_from_slice(b", ");
        }
        out.extend_from_slice(s.as_bytes());
    }
    out.push(b']');
}

fn repr_recursive(prop: &IdProperty, out: &mut Vec<u8>) {
    match &prop.value {
        IdPropValue::Str(s) => append_escaped(out, s.as_bytes(), true),
        IdPropValue::Bytes(b) => append_bytes_repr(out, b),
        IdPropValue::Int(v) => match &prop.enum_item_name {
            Some(item) => append_escaped(out, item.as_bytes(), true),
            None => out.extend_from_slice(v.to_string().as_bytes()),
        },
        IdPropValue::Float(v) => out.extend_from_slice(format_g(*v as f64).as_bytes()),
        IdPropValue::Double(v) => out.extend_from_slice(format_g(*v).as_bytes()),
        IdPropValue::Bool(v) => out.extend_from_slice(if *v { b"True" } else { b"False" }),
        IdPropValue::IntArray(a) => join_repr(out, a.iter().map(|v| v.to_string())),
        IdPropValue::FloatArray(a) => join_repr(out, a.iter().map(|v| format_g(*v as f64))),
        IdPropValue::DoubleArray(a) => join_repr(out, a.iter().map(|v| format_g(*v))),
        IdPropValue::BoolArray(a) => join_repr(
            out,
            a.iter().map(|v| if *v { "True".into() } else { "False".into() }),
        ),
        IdPropValue::IdpArray(a) => {
            out.push(b'[');
            for (i, sub) in a.iter().enumerate() {
                if i > 0 {
                    out.extend_from_slice(b", ");
                }
                repr_recursive(sub, out);
            }
            out.push(b']');
        }
        IdPropValue::Group(children) => {
            out.push(b'{');
            for (i, sub) in children.iter().enumerate() {
                if i > 0 {
                    out.extend_from_slice(b", ");
                }
                append_escaped(out, sub.name.as_bytes(), true);
                out.extend_from_slice(b": ");
                repr_recursive(sub, out);
            }
            out.push(b'}');
        }
        IdPropValue::Id(None) => out.extend_from_slice(b"None"),
        IdPropValue::Id(Some(id)) => {
            let bytes = id.name.as_bytes();
            let (code, rest) =
                if bytes.len() >= 2 { (&bytes[..2], &bytes[2..]) } else { (&bytes[..], &[][..]) };
            out.extend_from_slice(b"bpy.data.");
            out.extend_from_slice(idcode_to_name_plural(code).unwrap_or("").as_bytes());
            out.push(b'[');
            append_escaped(out, rest, true);
            out.push(b']');
        }
        IdPropValue::Struct(rna_id) => {
            out.push(b'<');
            out.extend_from_slice(rna_id.unwrap_or("Unknown Struct").as_bytes());
            out.push(b'>');
        }
    }
}

/// `IDP_repr_fn`: stream the repr through a caller supplied sink.
pub fn idp_repr_fn(prop: &IdProperty, sink: &mut dyn FnMut(&[u8])) {
    let mut buf = Vec::new();
    repr_recursive(prop, &mut buf);
    sink(&buf);
}

/// `IDP_reprN`: owned repr string.
pub fn idp_repr(prop: &IdProperty) -> String {
    let mut buf = Vec::new();
    repr_recursive(prop, &mut buf);
    String::from_utf8_lossy(&buf).into_owned()
}

/// `IDP_print`.
pub fn idp_print(prop: &IdProperty) {
    println!("IDProperty({:p}): {}", prop, idp_repr(prop));
}

/// `IDP_type_str(type, sub_type)`.
pub fn idp_type_str(type_code: i8, sub_type: i16) -> &'static str {
    match type_code {
        IDP_STRING => {
            if sub_type as i8 == IDP_STRING_SUB_BYTE {
                "Bytes"
            } else {
                "String"
            }
        }
        IDP_INT => "Int",
        IDP_FLOAT => "Float",
        IDP_ARRAY => match sub_type as i8 {
            IDP_INT => "Array (Int)",
            IDP_FLOAT => "Array (Float)",
            IDP_DOUBLE => "Array (Double)",
            IDP_BOOLEAN => "Array (Boolean)",
            _ => "Array",
        },
        IDP_GROUP => "Group",
        IDP_ID => "ID",
        IDP_DOUBLE => "Double",
        IDP_IDPARRAY => "Array of Properties",
        IDP_BOOLEAN => "Boolean",
        IDP_CURVE_MAPPING => "CurveMapping",
        IDP_COLOR_BAND => "ColorRamp",
        IDP_CURVE_PROFILE => "CurveProfile",
        _ => "Unknown",
    }
}

/// `IDP_type_str(prop)` overload.
pub fn idp_type_str_prop(prop: &IdProperty) -> &'static str {
    if let IdPropValue::Struct(Some(rna)) = &prop.value {
        return rna;
    }
    idp_type_str(prop.type_code(), prop.subtype_code() as i16)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(name: &str, v: IdPropValue) -> IdProperty {
        IdProperty::new(name, v)
    }

    #[test]
    fn scalars() {
        assert_eq!(idp_repr(&p("a", IdPropValue::Int(-3))), "-3");
        assert_eq!(idp_repr(&p("a", IdPropValue::Float(0.5))), "0.5");
        assert_eq!(idp_repr(&p("a", IdPropValue::Double(2.0))), "2");
        assert_eq!(idp_repr(&p("a", IdPropValue::Bool(true))), "True");
        assert_eq!(idp_repr(&p("a", IdPropValue::Bool(false))), "False");
    }

    #[test]
    fn string_and_bytes_escapes() {
        assert_eq!(
            idp_repr(&p("e", IdPropValue::Str("ABC (escape \" \\)".into()))),
            "\"ABC (escape \\\" \\\\)\""
        );
        assert_eq!(idp_repr(&p("e", IdPropValue::Str("a\u{1}b".into()))), "\"a\\x01b\"");
        assert_eq!(
            idp_repr(&p("bytes", IdPropValue::Bytes(b"A ~'\\\x7f\x00\xff".to_vec()))),
            "b'A ~\\'\\\\\\x7f\\x00\\xff'"
        );
    }

    #[test]
    fn group_repr() {
        let group = p(
            "test",
            IdPropValue::Group(vec![
                p("a", IdPropValue::Int(1)),
                p("b", IdPropValue::Float(0.5)),
                p("c", IdPropValue::Bool(true)),
                p("f", IdPropValue::IntArray(vec![-1, 0, 1])),
                p("g", IdPropValue::FloatArray(vec![-0.5, 0.0, 0.5])),
                p("h", IdPropValue::Group(vec![])),
                p("bools", IdPropValue::BoolArray(vec![true, false, true])),
            ]),
        );
        assert_eq!(
            idp_repr(&group),
            "{\"a\": 1, \"b\": 0.5, \"c\": True, \"f\": [-1, 0, 1], \
             \"g\": [-0.5, 0, 0.5], \"h\": {}, \"bools\": [True, False, True]}"
        );
    }

    #[test]
    fn id_and_enum_repr() {
        assert_eq!(idp_repr(&p("x", IdPropValue::Id(None))), "None");
        let cube = p("x", IdPropValue::Id(Some(IdRef { name: "OBCube".into() })));
        assert_eq!(idp_repr(&cube), "bpy.data.objects[\"Cube\"]");
        let mut prop = p("mode", IdPropValue::Int(2));
        prop.enum_item_name = Some("Fast".into());
        assert_eq!(idp_repr(&prop), "\"Fast\"");
    }

    #[test]
    fn g_format() {
        assert_eq!(format_g(0.0001), "0.0001");
        assert_eq!(format_g(0.00001), "1e-05");
        assert_eq!(format_g(123456.0), "123456");
        assert_eq!(format_g(1234567.0), "1.23457e+06");
        assert_eq!(format_g(-0.5), "-0.5");
        assert_eq!(format_g(f64::INFINITY), "inf");
    }

    #[test]
    fn type_names() {
        assert_eq!(idp_type_str(IDP_STRING, 0), "String");
        assert_eq!(idp_type_str(IDP_STRING, 1), "Bytes");
        assert_eq!(idp_type_str(IDP_ARRAY, IDP_FLOAT as i16), "Array (Float)");
        assert_eq!(idp_type_str(IDP_ARRAY, 99), "Array");
        assert_eq!(idp_type_str(99, 0), "Unknown");
        assert_eq!(idp_type_str_prop(&p("x", IdPropValue::Group(vec![]))), "Group");
    }
}
