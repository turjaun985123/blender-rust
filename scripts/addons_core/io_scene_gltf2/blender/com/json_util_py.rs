//! Rust port of `blender/com/json_util.py`: a JSON encoder that serializes
//! a Blender ID as `{name, type}`, plus a convertibility probe. The ID
//! case is an explicit value variant here; non-finite floats are rejected
//! (Python would emit invalid `NaN`/`Infinity` tokens for them).

pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/blender/com/json_util.py";
pub const ORIGINAL_LINES: u32 = 27;
pub const STATUS: &str = "written-partial: bpy.types.ID instances (represented as JsonValue::BlenderId)";

use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq)]
pub enum JsonValue {
    Null,
    Bool(bool),
    Int(i64),
    Float(f64),
    Str(String),
    List(Vec<JsonValue>),
    Dict(BTreeMap<String, JsonValue>),
    BlenderId { name: String, type_name: String },
}

fn escape_into(s: &str, out: &mut String) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
}

pub fn encode(value: &JsonValue) -> Result<String, String> {
    let mut out = String::new();
    encode_into(value, &mut out)?;
    Ok(out)
}

fn encode_into(value: &JsonValue, out: &mut String) -> Result<(), String> {
    match value {
        JsonValue::Null => out.push_str("null"),
        JsonValue::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        JsonValue::Int(i) => out.push_str(&i.to_string()),
        JsonValue::Float(f) => {
            if !f.is_finite() {
                return Err(format!("non-finite float {f} is not JSON"));
            }
            if f.fract() == 0.0 && f.abs() < 1e16 {
                out.push_str(&format!("{f:.1}"));
            } else {
                out.push_str(&format!("{f}"));
            }
        }
        JsonValue::Str(s) => escape_into(s, out),
        JsonValue::List(items) => {
            out.push('[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 { out.push_str(", "); }
                encode_into(item, out)?;
            }
            out.push(']');
        }
        JsonValue::Dict(map) => {
            out.push('{');
            for (i, (k, v)) in map.iter().enumerate() {
                if i > 0 { out.push_str(", "); }
                escape_into(k, out);
                out.push_str(": ");
                encode_into(v, out)?;
            }
            out.push('}');
        }
        JsonValue::BlenderId { name, type_name } => {
            out.push_str("{\"name\": ");
            escape_into(name, out);
            out.push_str(", \"type\": ");
            escape_into(type_name, out);
            out.push('}');
        }
    }
    Ok(())
}

pub fn is_json_convertible(value: &JsonValue) -> bool {
    encode(value).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn id_encoding() {
        let v = JsonValue::BlenderId { name: "Cube".into(), type_name: "Object".into() };
        assert_eq!(encode(&v).unwrap(), "{\"name\": \"Cube\", \"type\": \"Object\"}");
        assert!(!is_json_convertible(&JsonValue::Float(f64::NAN)));
        assert_eq!(encode(&JsonValue::Float(2.0)).unwrap(), "2.0");
    }
}
