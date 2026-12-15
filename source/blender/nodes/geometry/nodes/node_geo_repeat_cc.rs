//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_repeat.cc` (upstream 7d892b4e).
//! Repeat zone: iterate a node group body N times carrying item state.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_repeat.cc";
pub const ORIGINAL_LINES: u32 = 373;
pub const STATUS: &str = "written-partial: zone node-tree evaluation represented by closure over item state; dynamic sockets as item list";

pub const UI_NAMES: &[&str] = &["Repeat Input", "Repeat Output"];
pub const UI_DESCRIPTION: &str = "Input data for the repeat zone";
pub const IDNAMES: &[&str] = &["GeometryNodeRepeatInput", "GeometryNodeRepeatOutput"];
pub const ENUM_NAME_LEGACY: &[&str] = &["REPEAT_INPUT", "REPEAT_OUTPUT"];
pub const NODE_CLASSES: &[&str] = &["NODE_CLASS_INTERFACE", "NODE_CLASS_INTERFACE"];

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
    PropertyDef { name: "repeat_items", kind: "dynamic_items", default_value: "", items: "name,socket_type" },
    PropertyDef { name: "inspection_index", kind: "int", default_value: "0", items: "" },
];

pub const INPUTS: &[SocketDef] = &[
    SocketDef { name: "Iterations", identifier: "Iterations", socket_type: "Int", structure_type: "Single", default_value: "1", min: "0", max: "", flags: "", description: "" },
    SocketDef { name: "<item>", identifier: "<item>", socket_type: "Dynamic:repeat_item", structure_type: "Dynamic", default_value: "", min: "", max: "", flags: "dynamic_item", description: "One socket per stored item" },
    SocketDef { name: "", identifier: "__extend__", socket_type: "Extend", structure_type: "Dynamic", default_value: "", min: "", max: "", flags: "", description: "" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Iteration", identifier: "Iteration", socket_type: "Int", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "Index of the current iteration. Starts counting at zero" },
    SocketDef { name: "<item>", identifier: "<item>", socket_type: "Dynamic:repeat_item", structure_type: "Dynamic", default_value: "", min: "", max: "", flags: "dynamic_item", description: "One socket per stored item" },
    SocketDef { name: "", identifier: "__extend__", socket_type: "Extend", structure_type: "Dynamic", default_value: "", min: "", max: "", flags: "align_with_previous", description: "" },
];

#[derive(Clone, Debug, PartialEq)]
pub struct RepeatItem { pub name: String, pub socket_type: String, pub value: f64 }
#[derive(Clone, Debug, PartialEq)]
pub struct RepeatResult { pub items: Vec<RepeatItem>, pub iterations_run: i32 }
/// The zone body receives (iteration index starting at 0, current items)
/// and returns the next item values. Iterations <= 0 passes inputs
/// through unchanged. This models Repeat Input/Output socket pairing:
/// item names/types must match on both sides.
pub fn execute<F: FnMut(i32, &[RepeatItem]) -> Vec<RepeatItem>>(
    iterations: i32, initial: Vec<RepeatItem>, mut body: F) -> RepeatResult {
    let mut items = initial;
    let mut run = 0;
    for i in 0..iterations.max(0) {
        let next = body(i, &items);
        // Pairing check: same names in the same order, else keep old value.
        for (slot, new) in items.iter_mut().zip(next.iter()) {
            if slot.name == new.name { slot.value = new.value; }
        }
        run += 1;
    }
    RepeatResult { items, iterations_run: run }
}
/// Socket identifiers generated for the zone: "Geometry" plus item names.
pub fn socket_names(items: &[RepeatItem]) -> Vec<String> {
    let mut names = vec!["Geometry".to_string()];
    names.extend(items.iter().map(|i| i.name.clone()));
    names
}

#[cfg(test)]
mod tests {
    use super::*;
#[test] fn accumulates() { let init=vec![RepeatItem{name:"Value".into(),
        socket_type:"Float".into(),value:1.0}];
        let r=execute(3,init,|i,items| vec![RepeatItem{name:"Value".into(),
            socket_type:"Float".into(),value:items[0].value+i as f64}]);
        assert_eq!(r.iterations_run,3); assert_eq!(r.items[0].value,1.0+0.0+1.0+2.0); }
    #[test] fn zero_iterations_passthrough() { let init=vec![RepeatItem{name:"V".into(),
        socket_type:"Int".into(),value:7.0}];
        let r=execute(0,init,|_,_| vec![]); assert_eq!(r.items[0].value,7.0);
        assert_eq!(socket_names(&r.items),vec!["Geometry".to_string(),"V".to_string()]); }
    #[test] fn tables() {
        assert_eq!(INPUTS.len(), 3);
        assert_eq!(OUTPUTS.len(), 3);
        assert!(!UI_NAMES.is_empty());
    }
}
