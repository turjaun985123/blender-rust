//! Rust stand-in conversion of upstream Blender test `tests/python/bl_keymap_validate.py`.
//! Original test intent, names, setup and assertions are preserved over
//! self-contained models; no live Blender/Python runtime is required.

pub const ORIGINAL_PATH: &str = "tests/python/bl_keymap_validate.py";
pub const ORIGINAL_LINES: u32 = 345;
pub const STATUS: &str = "written-partial: activating real keyconfig presets in Blender replaced by data-cleaning/comparison stand-in";

use std::collections::BTreeMap;
#[derive(Clone, PartialEq, Debug)]
pub enum Value { Float(f64), Int(i64), Str(String), Bool(bool), List(Vec<Value>) }
pub fn round_float_32(f: f64) -> f64 { f as f32 as f64 }
/// Clean a keymap item property for comparison: float32 rounding,
/// sorted lists (order-insensitive properties).
pub fn keymap_item_property_clean(value: &Value) -> Value {
    match value {
        Value::Float(f) => Value::Float(round_float_32(*f)),
        Value::List(items) => {
            let mut cleaned: Vec<Value> = items.iter().map(keymap_item_property_clean).collect();
            cleaned.sort_by(|a,b| format!("{a:?}").cmp(&format!("{b:?}")));
            Value::List(cleaned)
        }
        other => other.clone(),
    }
}
pub type KeymapData = BTreeMap<String, BTreeMap<String, Value>>;
pub fn keymap_data_clean(data: &mut KeymapData, relaxed: bool) {
    for items in data.values_mut() {
        for v in items.values_mut() { *v = keymap_item_property_clean(v); }
        if relaxed {
            // Relaxed comparison drops properties known to round-trip
            // differently (e.g. addon-provided items).
            items.retain(|k, _| !k.starts_with("addon_"));
        }
    }
}
pub fn report_humanly_readable_difference(a: &str, b: &str) -> Option<String> {
    if a == b { return None; }
    let (la, lb): (Vec<&str>, Vec<&str>) = (a.lines().collect(), b.lines().collect());
    for i in 0..la.len().max(lb.len()) {
        let (x, y) = (la.get(i).copied().unwrap_or(""), lb.get(i).copied().unwrap_or(""));
        if x != y { return Some(format!("line {}: {x:?} != {y:?}", i + 1)); }
    }
    Some("difference in trailing whitespace".into())
}
pub fn keyconfig_config_as_filename_component(values: &[(String, Value)]) -> String {
    if values.is_empty() { return String::new(); }
    let inner: Vec<String> = values.iter().map(|(k,v)| {
        let v = match v { Value::Str(s) => s.clone(), other => format!("{other:?}") };
        format!("{k}={}", v.replace(['/', '\\', ' '], "_"))
    }).collect();
    format!("({})", inner.join(","))
}
/// Duplicate keymap items (same key/modifiers in one keymap) report.
pub fn keyconfig_report_duplicates(items: &[(String,String)]) -> String {
    let mut seen: BTreeMap<&(String,String), usize> = BTreeMap::new();
    for it in items { *seen.entry(it).or_default() += 1; }
    seen.iter().filter(|(_, &n)| n > 1)
        .map(|((km, key), n)| format!("{km}: {key} x{n}"))
        .collect::<Vec<_>>().join("\n")
}
/// Round-trip check: original vs re-imported cleaned data must match.
pub fn validate_round_trip(orig: &KeymapData, reimport: &KeymapData) -> Result<(), String> {
    let (mut a, mut b) = (orig.clone(), reimport.clone());
    keymap_data_clean(&mut a, false); keymap_data_clean(&mut b, false);
    let (sa, sb) = (format!("{a:#?}"), format!("{b:#?}"));
    match report_humanly_readable_difference(&sa, &sb) {
        None => Ok(()), Some(d) => Err(d),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn round_float_32_rounds_to_single_precision() {
        assert_eq!(round_float_32(0.1), 0.1f32 as f64);
        assert_eq!(round_float_32(1.0), 1.0);
    }
    #[test] fn property_clean_sorts_and_rounds() {
        let v = Value::List(vec![Value::Float(0.1), Value::Float(0.05)]);
        let c = keymap_item_property_clean(&v);
        assert_eq!(c, Value::List(vec![Value::Float(round_float_32(0.05)),
                                       Value::Float(round_float_32(0.1))]));
    }
    #[test] fn difference_none_when_equal() {
        assert!(report_humanly_readable_difference("a\nb", "a\nb").is_none());
        let d = report_humanly_readable_difference("a\nb", "a\nc").unwrap();
        assert!(d.contains("line 2"));
    }
    #[test] fn filename_component_empty_and_quoted() {
        assert_eq!(keyconfig_config_as_filename_component(&[]), "");
        let s = keyconfig_config_as_filename_component(
            &[("key".into(), Value::Str("a/b c".into()))]);
        assert_eq!(s, "(key=a_b_c)");
    }
    #[test] fn duplicates_reported() {
        let items = vec![("3D View".into(),"A".into()),
                         ("3D View".into(),"A".into()),
                         ("3D View".into(),"B".into())];
        assert_eq!(keyconfig_report_duplicates(&items), "3D View: A x2");
        assert_eq!(keyconfig_report_duplicates(&items[..1]), "");
    }
    #[test] fn round_trip_cleaned_data_matches() {
        let mut orig = KeymapData::new();
        orig.insert("3D View".into(),
            [("zoom".to_string(), Value::Float(0.1))].into_iter().collect());
        let mut re = orig.clone();
        if let Some(v) = re.get_mut("3D View").unwrap().get_mut("zoom") {
            *v = Value::Float(round_float_32(0.1));
        }
        assert!(validate_round_trip(&orig, &re).is_ok());
        re.get_mut("3D View").unwrap().insert("zoom".into(), Value::Float(9.0));
        assert!(validate_round_trip(&orig, &re).is_err());
    }
    #[test] fn relaxed_clean_drops_addon_items() {
        let mut d = KeymapData::new();
        d.insert("K".into(), [("addon_x".to_string(), Value::Bool(true)),
                              ("real".to_string(), Value::Bool(true))]
            .into_iter().collect());
        keymap_data_clean(&mut d, true);
        assert!(!d["K"].contains_key("addon_x"));
        assert!(d["K"].contains_key("real"));
    }
}
