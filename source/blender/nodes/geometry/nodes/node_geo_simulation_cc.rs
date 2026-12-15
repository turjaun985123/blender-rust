//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_simulation.cc` (upstream 7d892b4e).
//! Simulation Input/Output zone pair: dynamic state items, delta time, skip, bake state.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_simulation.cc";
pub const ORIGINAL_LINES: u32 = 839;
pub const STATUS: &str = "written-partial: bake cache storage, zone lazy-function evaluation and UI panels omitted";

pub const UI_NAMES: &[&str] = &["Simulation Input", "Simulation Output"];
pub const UI_DESCRIPTION: &str = "Input data for the simulation zone Output data from the simulation zone";
pub const IDNAMES: &[&str] = &["GeometryNodeSimulationInput", "GeometryNodeSimulationOutput"];
pub const NODE_CLASSES: &[&str] = &["NODE_CLASS_INTERFACE", "NODE_CLASS_INTERFACE"];
pub const DEFAULT_WIDTH: u32 = 0;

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

];

pub const INPUTS: &[SocketDef] = &[
    SocketDef { name: "<simulation item>", identifier: "<simulation item>", socket_type: "Dynamic", structure_type: "Dynamic", default_value: "", min: "", max: "", flags: "", description: "" },
    SocketDef { name: "", identifier: "__extend__", socket_type: "Extend", structure_type: "Dynamic", default_value: "", min: "", max: "", flags: "", description: "" },
    SocketDef { name: "Skip", identifier: "Skip", socket_type: "Bool", structure_type: "Single", default_value: "", min: "", max: "", flags: "hide_value", description: "" },
    SocketDef { name: "<simulation item>", identifier: "<simulation item>", socket_type: "Dynamic", structure_type: "Dynamic", default_value: "", min: "", max: "", flags: "", description: "" },
    SocketDef { name: "", identifier: "__extend__", socket_type: "Extend", structure_type: "Dynamic", default_value: "", min: "", max: "", flags: "", description: "" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Delta Time", identifier: "Delta Time", socket_type: "Float", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "" },
    SocketDef { name: "<simulation item>", identifier: "<simulation item>", socket_type: "Dynamic", structure_type: "Dynamic", default_value: "", min: "", max: "", flags: "", description: "" },
    SocketDef { name: "", identifier: "__extend__", socket_type: "Extend", structure_type: "Dynamic", default_value: "", min: "", max: "", flags: "", description: "" },
    SocketDef { name: "<simulation item>", identifier: "<simulation item>", socket_type: "Dynamic", structure_type: "Dynamic", default_value: "", min: "", max: "", flags: "", description: "" },
    SocketDef { name: "", identifier: "__extend__", socket_type: "Extend", structure_type: "Dynamic", default_value: "", min: "", max: "", flags: "", description: "" },
];

#[derive(Clone, Debug, PartialEq)]
pub struct SimulationItem {
    pub name: String,
    pub identifier: i32,
    pub socket_type: &'static str, // Geometry/Float/Int/Bool/Vector/Color/Bundle/...
    /// Attribute domain for field-like items; empty when unsupported.
    pub attribute_domain: &'static str,
}
#[derive(Clone, Debug, PartialEq)]
pub struct SimulationOutputStorage {
    pub items: Vec<SimulationItem>,
    pub active_index: usize,
    pub next_identifier: i32,
}
impl Default for SimulationOutputStorage {
    /// Init: one Geometry item named "Geometry", identifier 0.
    fn default() -> Self {
        Self { items: vec![SimulationItem { name: "Geometry".into(), identifier: 0,
                                            socket_type: "Geometry", attribute_domain: "" }],
               active_index: 0, next_identifier: 1 }
    }
}
pub fn socket_type_supports_attributes(socket_type: &str) -> bool {
    matches!(socket_type, "Float" | "Int" | "Bool" | "Vector" | "Color" | "Rotation")
}
pub fn supports_socket_type(socket_type: &str) -> bool {
    matches!(socket_type, "Geometry" | "Bundle" | "Float" | "Int" | "Bool" | "Vector"
             | "Color" | "Rotation" | "Matrix" | "String" | "List" | "Grid")
}
/// Declare order: Delta Time output first on Input; Skip input first on
/// Output; then one in/out pair per item (geometry items after the first
/// are hidden), then the __extend__ sockets. Bundle items propagate.
pub fn declared_pairs(storage: &SimulationOutputStorage, is_input_node: bool)
    -> Vec<(&'static str, String)> {
    let mut out = vec![if is_input_node { ("output", "Delta Time".to_string()) }
                       else { ("input", "Skip".to_string()) }];
    for (i, item) in storage.items.iter().enumerate() {
        if item.socket_type == "Geometry" && i > 0 { continue; }
        out.push(("input", item.name.clone()));
        out.push(("output", item.name.clone()));
    }
    out.push(("input", "__extend__".into()));
    out.push(("output", "__extend__".into()));
    out
}
#[derive(Clone, Debug, PartialEq)]
pub enum ZoneState { NotStarted, Running { frame: i32 }, Baked, Invalid }
/// Output execution: Skip (or missing simulation params / self object)
/// forwards input values unchanged; otherwise the previous frame state
/// (or baked values) is output and inputs become the next state.
pub fn execute_output<T: Clone>(skip: bool, has_params: bool,
                                inputs: &[T], previous_state: Option<&[T]>) -> Vec<T> {
    if skip || !has_params { return inputs.to_vec(); }
    match previous_state {
        Some(state) if state.len() == inputs.len() => state.to_vec(),
        _ => inputs.to_vec(),
    }
}
/// Input execution outputs Delta Time plus the current state values.
pub fn execute_input<T: Clone>(delta_time: f32, state: &[T]) -> (f32, Vec<T>) {
    (delta_time, state.to_vec())
}
pub fn add_item(storage: &mut SimulationOutputStorage, name: &str, socket_type: &'static str) -> bool {
    if !supports_socket_type(socket_type) { return false; }
    let id = storage.next_identifier;
    storage.next_identifier += 1;
    storage.items.push(SimulationItem { name: name.into(), identifier: id, socket_type,
        attribute_domain: if socket_type_supports_attributes(socket_type) { "Point" } else { "" } });
    storage.active_index = storage.items.len() - 1;
    true
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn default_storage_and_declare() {
        let s = SimulationOutputStorage::default();
        assert_eq!(s.items[0].name, "Geometry");
        let pairs = declared_pairs(&s, true);
        assert_eq!(pairs[0], ("output", "Delta Time".to_string()));
        assert_eq!(pairs.last().unwrap().1, "__extend__");
    }
    #[test] fn skip_forwards_inputs() {
        assert_eq!(execute_output(true, true, &[1, 2], Some(&[9, 9][..])), vec![1, 2]);
        assert_eq!(execute_output(false, true, &[1, 2], Some(&[9, 9][..])), vec![9, 9]);
        assert_eq!(execute_output(false, false, &[1], Some(&[9][..])), vec![1]);
    }
    #[test] fn add_item_ids() {
        let mut s = SimulationOutputStorage::default();
        assert!(add_item(&mut s, "Velocity", "Vector"));
        assert_eq!(s.items[1].identifier, 1);
        assert!(!add_item(&mut s, "Bad", "Material"));
    }
}
