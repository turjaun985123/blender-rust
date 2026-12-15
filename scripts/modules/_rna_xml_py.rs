//! Rust conversion of upstream Blender file `scripts/modules/_rna_xml.py`.
//! RNA <-> XML conversion (themes/presets) over stand-in value trees.
//! Written-only conversion: not built or tested (standing program order).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/modules/_rna_xml.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 422;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy.types RNA introspection and xml.dom.minidom omitted (stand-in RNA value/XML trees); typemap building, rna2xml and xml2rna logic implemented";

pub const ALL: &[&str] = &["xml_file_run", "xml_file_write"];

use std::collections::HashMap;

/// Classes skipped by default in `rna2xml`.
pub const DEFAULT_SKIP_CLASSES: &[&str] =
    &["Operator", "Panel", "KeyingSet", "Header", "PropertyGroup"];
/// Referenced-by-name classes (must have unique `name`).
pub const REFERENCED_CLASSES: &[&str] =
    &["ID", "Bone", "ActionGroup", "PoseBone", "Node", "Strip"];

/// Stand-in RNA class description for `build_property_typemap`.
#[derive(Debug, Clone, Default)]
pub struct RnaClassInfo {
    pub name: String,
    pub bases: Vec<String>,
    pub has_bl_rna: bool,
    /// `(prop_id, is_skip_save)`.
    pub properties: Vec<(String, bool)>,
}

/// `build_property_typemap`: class name -> non-skip-save property ids
/// (minus `rna_type`), with skip-typemap blacklist applied. Warnings
/// collected instead of printed.
pub fn build_property_typemap(
    classes: &[RnaClassInfo],
    skip_classes: &[&str],
    skip_typemap: Option<&HashMap<String, Vec<String>>>,
    warnings: &mut Vec<String>,
) -> HashMap<String, Vec<String>> {
    let mut typemap: HashMap<String, Vec<String>> = HashMap::new();
    for cls in classes {
        if cls.name.starts_with('_') { continue; }
        if skip_classes.contains(&cls.name.as_str())
            || cls.bases.iter().any(|b| skip_classes.contains(&b.as_str())) {
            continue;
        }
        if !cls.has_bl_rna { continue; }
        let mut properties: Vec<String> = cls.properties.iter()
            .filter(|(_, skip)| !skip).map(|(id, _)| id.clone()).collect();
        properties.retain(|p| p != "rna_type");
        typemap.insert(cls.name.clone(), properties);
    }
    if let Some(skip) = skip_typemap {
        for (cls_name, blacklist) in skip {
            match typemap.get_mut(cls_name) {
                Some(properties) => {
                    for prop_id in blacklist {
                        if let Some(pos) = properties.iter().position(|p| p == prop_id) {
                            properties.remove(pos);
                        } else {
                            warnings.push(format!(
                                "skip_typemap unknown prop_id '{cls_name}.{prop_id}'"));
                        }
                    }
                }
                None => warnings.push(format!("skip_typemap unknown class '{cls_name}'")),
            }
        }
    }
    typemap
}

pub fn print_ln(data: &str, out: &mut String) { out.push_str(data); }

/// Stand-in RNA value.
#[derive(Debug, Clone, PartialEq)]
pub enum RnaValue {
    Int(i64), Float(f64), Bool(bool), Str(String),
    Set(Vec<String>), None,
    /// Referenced object: `(type_name, name)`.
    Reference(String, String),
    /// Nested RNA struct.
    Struct(Box<RnaStruct>),
    /// bpy_prop_array with RNA metadata.
    Array { values: Vec<f64>, subtype: String, hard_min: f64, hard_max: f64 },
    /// Collection of structs (may contain None entries upstream).
    List(Vec<Option<RnaStruct>>),
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct RnaStruct {
    pub type_name: String,
    pub bases: Vec<String>,
    /// Identity for the `value == parent` cycle guard.
    pub identity: u64,
    pub props: Vec<(String, RnaValue)>,
}

impl RnaStruct {
    fn get(&self, prop: &str) -> Option<&RnaValue> {
        self.props.iter().find(|(n, _)| n == prop).map(|(_, v)| v)
    }
}

/// `xml.sax.saxutils.quoteattr` stand-in.
pub fn quoteattr(value: &str) -> String {
    if !value.contains('"') {
        format!("\"{}\"", value.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;"))
    } else if !value.contains('\'') {
        format!("'{}'", value.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;"))
    } else {
        format!("\"{}\"", value.replace('&', "&amp;").replace('<', "&lt;")
            .replace('>', "&gt;").replace('"', "&quot;"))
    }
}

pub fn number_to_str_int(val: i64) -> String { val.to_string() }
pub fn number_to_str_float(val: f64) -> String {
    // Python "{:.6g}".
    let s = format!("{val:.6e}");
    // Convert scientific mantissa trimming to %g style for common ranges.
    if val != 0.0 && (val.abs() >= 1e-4 && val.abs() < 1e6) {
        let mut t = format!("{val:.6}");
        while t.contains('.') && t.ends_with('0') { t.pop(); }
        if t.ends_with('.') { t.pop(); }
        t
    } else if val == 0.0 {
        "0".to_string()
    } else {
        let (mantissa, exp) = s.split_once('e').unwrap();
        let mut m = mantissa.to_string();
        while m.contains('.') && m.ends_with('0') { m.pop(); }
        if m.ends_with('.') { m.pop(); }
        let exp: i32 = exp.parse().unwrap_or(0);
        format!("{m}e{exp:+03}")
    }
}
pub fn number_to_str_bool(val: bool) -> &'static str { if val { "TRUE" } else { "FALSE" } }

pub struct Rna2XmlOptions {
    pub root_node: String,
    pub root_rna_skip: Vec<String>,
    pub root_ident: String,
    pub ident_val: String,
    pub skip_classes: Vec<String>,
    pub pretty_format: bool,
    pub method: String, // "DATA" or "ATTR"
}

impl Default for Rna2XmlOptions {
    fn default() -> Self {
        Rna2XmlOptions {
            root_node: String::new(), root_rna_skip: Vec::new(),
            root_ident: String::new(), ident_val: "  ".into(),
            skip_classes: DEFAULT_SKIP_CLASSES.iter().map(|s| s.to_string()).collect(),
            pretty_format: true, method: "DATA".into(),
        }
    }
}

fn is_skip(value: &RnaStruct, skip_classes: &[String]) -> bool {
    skip_classes.contains(&value.type_name)
        || value.bases.iter().any(|b| skip_classes.contains(b))
}

fn rna2xml_node(
    fw: &mut String,
    ident: &str,
    value: &RnaStruct,
    parent_identity: Option<u64>,
    typemap: &HashMap<String, Vec<String>>,
    opts: &Rna2XmlOptions,
) {
    let ident_next = format!("{ident}{}", opts.ident_val);
    let mut node_attrs: Vec<String> = Vec::new();
    let mut nodes_items: Vec<(&str, &RnaStruct)> = Vec::new();
    let mut nodes_lists: Vec<(&str, &Vec<Option<RnaStruct>>)> = Vec::new();

    if is_skip(value, &opts.skip_classes) { return; }
    if parent_identity == Some(value.identity) && value.identity != 0 { return; }

    let Some(props) = typemap.get(&value.type_name) else { return };
    for prop in props {
        let Some(subvalue) = value.get(prop) else { continue };
        match subvalue {
            RnaValue::Int(v) => node_attrs.push(format!("{prop}=\"{}\"", number_to_str_int(*v))),
            RnaValue::Float(v) => node_attrs.push(format!("{prop}=\"{}\"", number_to_str_float(*v))),
            RnaValue::Bool(v) => node_attrs.push(format!("{prop}=\"{}\"", number_to_str_bool(*v))),
            RnaValue::Str(v) => node_attrs.push(format!("{prop}={}", quoteattr(v))),
            RnaValue::Set(v) => node_attrs.push(format!("{prop}={}",
                quoteattr(&format!("{{{}}}", v.join(","))))),
            RnaValue::None => node_attrs.push(format!("{prop}=\"NONE\"")),
            RnaValue::Reference(type_name, name) => node_attrs.push(format!(
                "{prop}={}", quoteattr(&format!("{type_name}::{name}")))),
            RnaValue::Struct(s) => nodes_items.push((prop, s)),
            RnaValue::List(items) => nodes_lists.push((prop, items)),
            RnaValue::Array { values, subtype, hard_min, hard_max } => {
                let array_value = if subtype == "COLOR_GAMMA"
                    && *hard_min == 0.0 && *hard_max == 1.0
                    && matches!(values.len(), 3 | 4) {
                    format!("#{}", values.iter()
                        .map(|v| format!("{:02x}", (v * 255.0) as i64)).collect::<String>())
                } else {
                    values.iter().map(|v| number_to_str_float(*v))
                        .collect::<Vec<_>>().join(" ")
                };
                node_attrs.push(format!("{prop}=\"{array_value}\""));
            }
        }
    }

    if opts.pretty_format {
        if !node_attrs.is_empty() {
            fw.push_str(&format!("{ident}<{}\n", value.type_name));
            for attr in &node_attrs {
                fw.push_str(&format!("{ident_next}{attr}\n"));
            }
            fw.push_str(&format!("{ident_next}>\n"));
        } else {
            fw.push_str(&format!("{ident}<{}>\n", value.type_name));
        }
    } else {
        fw.push_str(&format!("{ident}<{} {}>\n", value.type_name, node_attrs.join(" ")));
    }

    for (prop, subvalue) in nodes_items {
        fw.push_str(&format!("{ident_next}<{prop}>\n"));
        rna2xml_node(fw, &format!("{ident_next}{}", opts.ident_val), subvalue,
            Some(value.identity), typemap, opts);
        fw.push_str(&format!("{ident_next}</{prop}>\n"));
    }
    for (prop, items) in nodes_lists {
        fw.push_str(&format!("{ident_next}<{prop}>\n"));
        for item in items.iter().flatten() {
            rna2xml_node(fw, &format!("{ident_next}{}", opts.ident_val), item,
                Some(value.identity), typemap, opts);
        }
        fw.push_str(&format!("{ident_next}</{prop}>\n"));
    }
    fw.push_str(&format!("{ident}</{}>\n", value.type_name));
}

/// `rna2xml`. For method DATA, `root_collections` is
/// `(attr, [id structs])` pairs (dir(root_rna) stand-in); for ATTR,
/// `root_attr` is the single root struct.
pub fn rna2xml(
    typemap: &HashMap<String, Vec<String>>,
    root_collections: &[(String, Vec<RnaStruct>)],
    root_attr: Option<&RnaStruct>,
    opts: &Rna2XmlOptions,
) -> String {
    let mut fw = String::new();
    if !opts.root_node.is_empty() {
        fw.push_str(&format!("{}<{}>\n", opts.root_ident, opts.root_node));
    }
    if opts.method == "DATA" {
        let ident = format!("{}{}", opts.root_ident, opts.ident_val);
        for (attr, ls) in root_collections {
            if attr.starts_with('_') || opts.root_rna_skip.contains(attr) { continue; }
            fw.push_str(&format!("{ident}<{attr}>\n"));
            for blend_id in ls {
                rna2xml_node(&mut fw, &format!("{ident}{}", opts.ident_val), blend_id,
                    None, typemap, opts);
            }
            // Upstream quirk: closing tag uses ident_val, not ident.
            fw.push_str(&format!("{}</{attr}>\n", opts.ident_val));
        }
    } else if opts.method == "ATTR" {
        if let Some(root) = root_attr {
            rna2xml_node(&mut fw, &opts.root_ident, root, None, typemap, opts);
        }
    }
    if !opts.root_node.is_empty() {
        fw.push_str(&format!("{}</{}>\n", opts.root_ident, opts.root_node));
    }
    fw
}

// xml2rna ------------------------------------------------------------------

/// Stand-in XML element.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct XmlNode {
    pub node_name: String,
    pub attributes: Vec<(String, String)>,
    pub children: Vec<XmlNode>,
}

fn coerce_like(current: &RnaValue, value_xml: &str) -> Option<RnaValue> {
    Some(match current {
        RnaValue::Float(_) => RnaValue::Float(value_xml.parse().ok()?),
        RnaValue::Int(_) => RnaValue::Int(value_xml.parse().ok()?),
        RnaValue::Bool(_) => RnaValue::Bool(match value_xml {
            "TRUE" => true, "FALSE" => false, _ => return None,
        }),
        RnaValue::Str(_) => RnaValue::Str(value_xml.to_string()),
        RnaValue::Array { subtype, hard_min, hard_max, .. } => {
            let values: Vec<f64> = if let Some(hex) = value_xml.strip_prefix('#') {
                (0..hex.len()).step_by(2)
                    .map(|i| i64::from_str_radix(&hex[i..i + 2], 16).unwrap_or(0) as f64 / 255.0)
                    .collect()
            } else {
                let parts: Vec<&str> = value_xml.split_whitespace().collect();
                if let Ok(ints) = parts.iter().map(|v| v.parse::<i64>()).collect::<Result<Vec<_>, _>>() {
                    ints.into_iter().map(|v| v as f64).collect()
                } else if let Ok(floats) = parts.iter().map(|v| v.parse::<f64>()).collect::<Result<Vec<_>, _>>() {
                    floats
                } else {
                    parts.iter().map(|v| if *v == "TRUE" { 1.0 } else { 0.0 }).collect()
                }
            };
            RnaValue::Array { values, subtype: subtype.clone(),
                hard_min: *hard_min, hard_max: *hard_max }
        }
        _ => return None,
    })
}

fn xml2rna_node(xml_node: &XmlNode, value: &mut RnaStruct,
    secure_types: Option<&[&str]>, warnings: &mut Vec<String>) {
    if let Some(secure) = secure_types {
        if !secure.contains(&xml_node.node_name.as_str()) {
            warnings.push(format!(
                "Loading the XML with type restrictions, skipping {:?}", xml_node.node_name));
            return;
        }
    }
    for (attr, value_xml) in &xml_node.attributes {
        let Some(pos) = value.props.iter().position(|(n, _)| n == attr) else {
            warnings.push(format!("{}.{attr} not found", value.type_name));
            continue;
        };
        let current = value.props[pos].1.clone();
        if let Some(mut coerced) = coerce_like(&current, value_xml) {
            // Size-mismatch handling for arrays (truncate / pad with old).
            if let (RnaValue::Array { values: old, .. },
                    RnaValue::Array { values: new, .. }) = (&current, &mut coerced) {
                if new.len() > old.len() {
                    new.truncate(old.len());
                } else if new.len() < old.len() {
                    new.extend_from_slice(&old[new.len()..]);
                }
            }
            value.props[pos].1 = coerced;
        }
    }
    for child in &xml_node.children {
        let Some(pos) = value.props.iter().position(|(n, _)| n == &child.node_name) else {
            continue;
        };
        match &mut value.props[pos].1 {
            RnaValue::List(items) => {
                if child.children.len() != items.len() {
                    warnings.push(format!("Size Mismatch! collection: {}", child.node_name));
                } else {
                    for (elem, item) in child.children.iter().zip(items.iter_mut()) {
                        match item {
                            Some(sub) => xml2rna_node(elem, sub, secure_types, warnings),
                            None => warnings.push(format!(
                                "None found {} - collection:", child.node_name)),
                        }
                    }
                }
            }
            RnaValue::Struct(sub) => {
                if child.children.len() == 1 {
                    xml2rna_node(&child.children[0], sub, secure_types, warnings);
                }
            }
            _ => {}
        }
    }
}

/// `xml2rna` with optional secure-type restriction.
pub fn xml2rna(root_xml: &XmlNode, root_rna: &mut RnaStruct,
    secure_types: Option<&[&str]>, warnings: &mut Vec<String>) {
    xml2rna_node(root_xml, root_rna, secure_types, warnings);
}

/// `_get_context_val`: path resolution is caller-supplied.
pub fn get_context_val<'a>(resolved: Option<&'a mut RnaStruct>, path: &str,
    warnings: &mut Vec<String>) -> Option<&'a mut RnaStruct> {
    if resolved.is_none() {
        warnings.push(format!("Error: path {path:?} not found"));
    }
    resolved
}

/// `xml_file_run`: `bpy_xml` is the parsed `<bpy>` element; `resolve`
/// maps an RNA path to its target struct.
pub fn xml_file_run<F>(
    bpy_xml: &XmlNode,
    rna_map: &[(&str, &str)],
    secure_types: Option<&[&str]>,
    resolve: &mut F,
    warnings: &mut Vec<String>,
) where F: FnMut(&str) -> Option<RnaStruct> {
    for (rna_path, xml_tag) in rna_map {
        let Some(xml_node) = bpy_xml.children.iter().find(|c| c.node_name == *xml_tag) else {
            continue;
        };
        if let Some(mut value) = resolve(rna_path) {
            xml2rna(xml_node, &mut value, secure_types, warnings);
        }
    }
}

/// `xml_file_write`: returns file contents (`<bpy>...</bpy>`).
pub fn xml_file_write(
    typemap: &HashMap<String, Vec<String>>,
    values: &[Option<RnaStruct>],
) -> String {
    let mut out = String::from("<bpy>\n");
    let opts = Rna2XmlOptions {
        method: "ATTR".into(), root_ident: "  ".into(), ident_val: "  ".into(),
        ..Default::default()
    };
    for value in values.iter().flatten() {
        out.push_str(&rna2xml(typemap, &[], Some(value), &opts));
    }
    out.push_str("</bpy>\n");
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    fn theme() -> (HashMap<String, Vec<String>>, RnaStruct) {
        let classes = vec![RnaClassInfo {
            name: "Theme".into(), has_bl_rna: true,
            properties: vec![("rna_type".into(), false), ("name".into(), false),
                             ("factor".into(), false), ("hidden".into(), true)],
            ..Default::default()
        }];
        let mut warnings = Vec::new();
        let typemap = build_property_typemap(&classes, DEFAULT_SKIP_CLASSES, None, &mut warnings);
        let value = RnaStruct {
            type_name: "Theme".into(), identity: 1,
            props: vec![
                ("name".into(), RnaValue::Str("Dark".into())),
                ("factor".into(), RnaValue::Float(0.5)),
            ],
            ..Default::default()
        };
        (typemap, value)
    }
    #[test]
    fn typemap_and_write() {
        let (typemap, value) = theme();
        assert_eq!(typemap["Theme"], ["name", "factor"]);
        let text = xml_file_write(&typemap, &[Some(value)]);
        assert!(text.starts_with("<bpy>\n  <Theme\n"));
        assert!(text.contains("name=\"Dark\""));
        assert!(text.contains("factor=\"0.5\""));
        assert!(text.ends_with("</bpy>\n"));
    }
    #[test]
    fn xml2rna_coerces_and_secure() {
        let (_, mut value) = theme();
        let xml = XmlNode {
            node_name: "Theme".into(),
            attributes: vec![("factor".into(), "2.5".into()), ("nope".into(), "x".into())],
            children: Vec::new(),
        };
        let mut warnings = Vec::new();
        xml2rna(&xml, &mut value, None, &mut warnings);
        assert_eq!(value.get("factor"), Some(&RnaValue::Float(2.5)));
        assert_eq!(warnings.len(), 1);
        // Secure types: skipped entirely.
        let mut warnings = Vec::new();
        xml2rna(&xml, &mut value, Some(&["Other"]), &mut warnings);
        assert_eq!(warnings.len(), 1);
    }
    #[test]
    fn numbers() {
        assert_eq!(number_to_str_float(0.5), "0.5");
        assert_eq!(number_to_str_bool(true), "TRUE");
        assert_eq!(quoteattr("a\"b"), "'a\"b'");
    }
}
