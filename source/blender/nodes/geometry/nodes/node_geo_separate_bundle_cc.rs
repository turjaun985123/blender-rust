//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_separate_bundle.cc` (upstream 7d892b4e).
//! Separate Bundle: split a bundle into typed item sockets.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_separate_bundle.cc";
pub const ORIGINAL_LINES: u32 = 366;
pub const STATUS: &str = "written-partial: dynamic socket sync represented by item list; implicit conversions limited to numeric widening";

pub const UI_NAMES: &[&str] = &["Separate Bundle"];
pub const UI_DESCRIPTION: &str = "Split a bundle into multiple sockets.";
pub const IDNAMES: &[&str] = &["NodeSeparateBundle"];
pub const NODE_CLASSES: &[&str] = &["NODE_CLASS_CONVERTER"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SocketDef {
    pub name: &'static str,
    pub identifier: &'static str,
    pub socket_type: &'static str,
    pub structure_type: &'static str,
    pub default_value: &'static str,
    pub min: &'static str,
    pub max: &'static str,
    pub flags: &'static str,
    pub description: &'static str,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PropertyDef {
    pub name: &'static str,
    pub kind: &'static str,
    pub default_value: &'static str,
    pub items: &'static str,
}

pub const PROPERTIES: &[PropertyDef] = &[
    PropertyDef { name: "bundle_items", kind: "dynamic_items", default_value: "", items: "name,socket_type,structure_type" },
];

pub const INPUTS: &[SocketDef] = &[
    SocketDef { name: "Bundle", identifier: "Bundle", socket_type: "Bundle", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "<item>", identifier: "<item>", socket_type: "Dynamic:bundle_item", structure_type: "Dynamic", default_value: "", min: "", max: "", flags: "dynamic_item", description: "One socket per stored item" },
    SocketDef { name: "", identifier: "__extend__", socket_type: "Extend", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "" },
];

#[derive(Clone, Debug, PartialEq)]
pub struct BundleItem { pub name: String, pub socket_type: String, pub value: f64 }
#[derive(Clone, Debug, PartialEq)]
pub struct RequestedItem { pub name: String, pub socket_type: String }
#[derive(Clone, Debug, PartialEq)]
pub struct Separated { pub name: String, pub value: Option<f64>, pub warning: Option<String> }
/// Implicit conversions supported upstream include int->float and
/// float->vector (splat); others warn "Conversion not supported".
pub fn convert(value: f64, from: &str, to: &str) -> Option<f64> {
    if from == to { return Some(value); }
    match (from, to) {
        ("Int", "Float") | ("Float", "Vector") | ("Int", "Vector")
        | ("Bool", "Float") | ("Bool", "Int") => Some(value),
        _ => None,
    }
}
/// Each requested item looks up the bundle by name; missing items warn
/// "Value not found in bundle" and output the default (None here).
pub fn execute(bundle: &[BundleItem], requested: &[RequestedItem]) -> Vec<Separated> {
    requested.iter().map(|req| {
        match bundle.iter().find(|b| b.name == req.name) {
            None => Separated { name: req.name.clone(), value: None,
                warning: Some(format!("Value not found in bundle: \"{}\"", req.name)) },
            Some(item) => match convert(item.value, &item.socket_type, &req.socket_type) {
                Some(v) => Separated { name: req.name.clone(), value: Some(v),
                    warning: if item.socket_type != req.socket_type {
                        Some("Implicit type conversion when separating bundle".into())
                    } else { None } },
                None => Separated { name: req.name.clone(), value: None,
                    warning: Some("Conversion not supported when separating bundle".into()) },
            },
        }
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
#[test] fn separate_items() {
        let bundle=vec![BundleItem{name:"Size".into(),socket_type:"Int".into(),value:3.0},
                        BundleItem{name:"Geo".into(),socket_type:"Geometry".into(),value:0.0}];
        let req=vec![RequestedItem{name:"Size".into(),socket_type:"Float".into()},
                     RequestedItem{name:"Missing".into(),socket_type:"Float".into()},
                     RequestedItem{name:"Geo".into(),socket_type:"Float".into()}];
        let out=execute(&bundle,&req);
        assert_eq!(out[0].value,Some(3.0)); assert!(out[0].warning.is_some());
        assert_eq!(out[1].value,None); assert!(out[1].warning.is_some());
        assert_eq!(out[2].value,None); }
    #[test] fn tables() {
        assert_eq!(INPUTS.len(), 1);
        assert_eq!(OUTPUTS.len(), 2);
        assert!(!UI_NAMES.is_empty());
    }
}
