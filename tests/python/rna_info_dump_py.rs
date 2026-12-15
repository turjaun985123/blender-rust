//! RNA API dump for release diffs: sorted property/function signature lines.
pub const ORIGINAL_PATH: &str = "tests/python/rna_info_dump.py";
pub const ORIGINAL_LINES: u32 = 122;
pub const STATUS: &str = "written-partial: _rna_info.BuildRNAInfo replaced by stand-in struct records";
#[derive(Clone, Debug, Default)]
pub struct Prop { pub identifier: String, pub prop_type: String,
    pub fixed_type: Option<String>, pub array_length: usize,
    pub is_required: bool, pub default_str: String,
    pub collection_type: Option<Box<Struct>> }
#[derive(Clone, Debug, Default)]
pub struct Func { pub identifier: String, pub args: Vec<Prop>,
    pub return_values: Vec<Prop> }
#[derive(Clone, Debug, Default)]
pub struct Struct { pub identifier: String, pub bases: Vec<String>,
    pub properties: Vec<Prop>, pub functions: Vec<Func> }

pub fn prop_type(prop: &Prop) -> String {
    if prop.prop_type == "pointer" {
        prop.fixed_type.clone().unwrap_or_default()
    } else {
        prop.prop_type.clone()
    }
}
pub fn func_to_str(struct_id_str: &str, func_id: &str, func: &Func) -> String {
    let args: Vec<String> = func.args.iter().map(|prop| {
        let mut s = format!("{} {}", prop_type(prop), prop.identifier);
        if prop.array_length > 0 { s += &format!("[{}]", prop.array_length); }
        if !prop.is_required { s += &format!("={}", prop.default_str); }
        s
    }).collect();
    let mut data = format!("{struct_id_str}.{func_id}({})", args.join(", "));
    if !func.return_values.is_empty() {
        let return_args: Vec<String> =
            func.return_values.iter().map(prop_type).collect();
        if func.return_values.len() > 1 {
            data += &format!("  -->  ({})", return_args.join(", "));
        } else {
            data += &format!("  -->  {}", return_args.join(", "));
        }
    }
    data
}
pub fn prop_to_str(struct_id_str: &str, prop_id: &str, prop: &Prop) -> String {
    let mut prop_str = format!("  <--  {}", prop_type(prop));
    if prop.array_length > 0 { prop_str += &format!("[{}]", prop.array_length); }
    format!("{struct_id_str}.{prop_id} {prop_str}")
}
pub fn struct_full_id(v: &Struct) -> String {
    let mut id = v.identifier.clone();
    for base in &v.bases { id = format!("{base}|{id}"); }
    id
}
fn sorted_structs(structs: &[Struct]) -> Vec<&Struct> {
    let mut sorted: Vec<&Struct> = structs.iter().collect();
    sorted.sort_by(|a, b| a.identifier.cmp(&b.identifier));
    sorted
}
pub fn dump_funcs(structs: &[Struct]) -> Vec<String> {
    let mut data = Vec::new();
    for v in sorted_structs(structs) {
        let struct_id_str = struct_full_id(v);
        for func in &v.functions {
            data.push(func_to_str(&struct_id_str, &func.identifier, func));
        }
        for prop in &v.properties {
            if let Some(collection) = &prop.collection_type {
                for func in &collection.functions {
                    data.push(func_to_str(&struct_id_str,
                        &format!("{}.{}", prop.identifier, func.identifier), func));
                }
            }
        }
    }
    data.sort();
    data.push("# * functions *".to_string());
    data
}
pub fn dump_props(structs: &[Struct]) -> Vec<String> {
    let mut data = Vec::new();
    for v in sorted_structs(structs) {
        let struct_id_str = struct_full_id(v);
        for prop in &v.properties {
            data.push(prop_to_str(&struct_id_str, &prop.identifier, prop));
        }
        for prop in &v.properties {
            if let Some(collection) = &prop.collection_type {
                for sub in &collection.properties {
                    data.push(prop_to_str(&struct_id_str,
                        &format!("{}.{}", prop.identifier, sub.identifier), sub));
                }
            }
        }
    }
    data.sort();
    data.insert(0, "# * properties *".to_string());
    data
}
/// api_dump: functions first, then properties; background mode writes to
/// stderr with an EOF marker, otherwise a text block named api.py.
pub fn api_dump(structs: &[Struct], use_properties: bool,
                use_functions: bool, background: bool) -> (String, String) {
    let mut data = Vec::new();
    if use_functions { data.extend(dump_funcs(structs)); }
    if use_properties { data.extend(dump_props(structs)); }
    if background {
        (format!("{}\n\nEOF\n", data.join("\n")), "END".to_string())
    } else {
        (data.join("\n"), "END".to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample() -> Vec<Struct> {
        let collection = Struct { identifier: "Collection".into(),
            properties: vec![Prop { identifier: "active".into(),
                prop_type: "pointer".into(), fixed_type: Some("Object".into()),
                ..Default::default() }],
            functions: vec![Func { identifier: "link".into(),
                args: vec![Prop { identifier: "object".into(),
                    prop_type: "pointer".into(),
                    fixed_type: Some("Object".into()), is_required: true,
                    ..Default::default() }],
                return_values: vec![] }],
            ..Default::default() };
        vec![Struct { identifier: "Scene".into(), bases: vec!["ID".into()],
            properties: vec![
                Prop { identifier: "frame_current".into(), prop_type: "int".into(),
                       ..Default::default() },
                Prop { identifier: "objects".into(), prop_type: "collection".into(),
                       collection_type: Some(Box::new(collection)),
                       ..Default::default() },
                Prop { identifier: "gravity".into(), prop_type: "float".into(),
                       array_length: 3, ..Default::default() },
            ],
            functions: vec![Func { identifier: "frame_set".into(),
                args: vec![Prop { identifier: "frame".into(),
                    prop_type: "int".into(), is_required: false,
                    default_str: "0".into(), ..Default::default() }],
                return_values: vec![
                    Prop { prop_type: "int".into(), ..Default::default() },
                    Prop { prop_type: "float".into(), ..Default::default() }] }],
        }]
    }
    #[test] fn dump_lines_sorted_with_markers() {
        let structs = sample();
        let funcs = dump_funcs(&structs);
        assert_eq!(funcs.last().unwrap(), "# * functions *");
        assert!(funcs.iter().any(|l|
            l == "ID|Scene.frame_set(int frame=0)  -->  (int, float)"));
        assert!(funcs.iter().any(|l|
            l == "ID|Scene.objects.link(Object object)"));
        let props = dump_props(&structs);
        assert_eq!(props[0], "# * properties *");
        assert!(props.iter().any(|l| l == "ID|Scene.gravity   <--  float[3]"));
        assert!(props.iter().any(|l| l == "ID|Scene.objects.active   <--  Object"));
    }
    #[test] fn api_dump_modes() {
        let structs = sample();
        let (out, end) = api_dump(&structs, true, true, true);
        assert!(out.ends_with("\n\nEOF\n"));
        assert_eq!(end, "END");
        let (props_only, _) = api_dump(&structs, true, false, false);
        assert!(!props_only.contains("# * functions *"));
    }
}
