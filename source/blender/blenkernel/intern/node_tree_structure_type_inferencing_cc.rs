//! Structure-type inferencing: decides for every socket whether its
//! value is a single, a field, a grid, a list, or dynamic. Declared
//! types come from node declarations; `Auto` interface sockets (group
//! and closure inputs/outputs, bundle items) are inferred from how
//! they are used: data requirements propagate right-to-left from
//! consumers, concrete structure types propagate left-to-right from
//! producers, and simulation/repeat zone in/out sockets are kept in
//! sync in both directions.

use std::collections::HashSet;

pub const ORIGINAL_PATH: &str =
    "source/blender/blenkernel/intern/node_tree_structure_type_inferencing.cc";
pub const ORIGINAL_LINES: usize = 1001;
pub const STATUS: &str = "written-partial: node declarations, group/closure/bundle item storages and zone pairing are supplied as model data instead of being read from declarations, DNA storages and the zone registry";

// Socket datatypes (DNA eNodeSocketDatatype subset).
pub const SOCK_FLOAT: i16 = 0;
pub const SOCK_VECTOR: i16 = 1;
pub const SOCK_RGBA: i16 = 2;
pub const SOCK_BOOLEAN: i16 = 4;
pub const SOCK_INT: i16 = 6;
pub const SOCK_STRING: i16 = 7;
pub const SOCK_GEOMETRY: i16 = 10;
pub const SOCK_ROTATION: i16 = 14;
pub const SOCK_MENU: i16 = 15;
pub const SOCK_MATRIX: i16 = 16;
pub const SOCK_INT_VECTOR: i16 = 24;
pub const SOCK_DYNAMIC: i16 = 25;

pub fn socket_type_supports_fields(datatype: i16) -> bool {
    matches!(
        datatype,
        SOCK_FLOAT
            | SOCK_VECTOR
            | SOCK_RGBA
            | SOCK_BOOLEAN
            | SOCK_INT
            | SOCK_STRING
            | SOCK_ROTATION
            | SOCK_MENU
            | SOCK_MATRIX
            | SOCK_INT_VECTOR
    )
}
pub fn socket_type_supports_grids(datatype: i16) -> bool {
    matches!(datatype, SOCK_FLOAT | SOCK_INT | SOCK_VECTOR | SOCK_BOOLEAN)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum StructureType {
    Single = 1,
    Dynamic = 2,
    Field = 3,
    Grid = 4,
    List = 5,
}

/// Interface declaration, which may additionally be `Auto`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InterfaceStructureType {
    Auto,
    Concrete(StructureType),
}

/// Downgrade field/grid to single for socket types that cannot hold
/// them; dynamic-datatype sockets accept anything.
pub fn ensure_supported_structure_type(
    datatype: i16,
    structure_type: StructureType,
) -> StructureType {
    if datatype == SOCK_DYNAMIC {
        return structure_type;
    }
    if structure_type == StructureType::Field && !socket_type_supports_fields(datatype) {
        return StructureType::Single;
    }
    if structure_type == StructureType::Grid && !socket_type_supports_grids(datatype) {
        return StructureType::Single;
    }
    structure_type
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DataRequirement {
    None,
    Field,
    Single,
    Grid,
    List,
    Invalid,
}

pub fn merge_requirement(a: DataRequirement, b: DataRequirement) -> DataRequirement {
    use DataRequirement::*;
    if a == b {
        return a;
    }
    if a == None {
        return b;
    }
    if b == None {
        return a;
    }
    // Single beats field: fields can accept single values too.
    if matches!((a, b), (Field, Single) | (Single, Field)) {
        return Single;
    }
    Invalid
}

pub fn data_requirement_to_auto_structure_type(
    requirement: DataRequirement,
) -> StructureType {
    match requirement {
        DataRequirement::None | DataRequirement::Invalid => StructureType::Dynamic,
        DataRequirement::Field => StructureType::Field,
        DataRequirement::Single => StructureType::Single,
        DataRequirement::Grid => StructureType::Grid,
        DataRequirement::List => StructureType::List,
    }
}

fn requirement_of(structure_type: StructureType) -> DataRequirement {
    match structure_type {
        StructureType::Dynamic => DataRequirement::None,
        StructureType::Single => DataRequirement::Single,
        StructureType::Grid => DataRequirement::Grid,
        StructureType::Field => DataRequirement::Field,
        StructureType::List => DataRequirement::List,
    }
}

/// Merge two producer structure types for a dynamic output.
pub fn left_to_right_merge(a: StructureType, b: StructureType) -> StructureType {
    use StructureType::*;
    if a == b {
        return a;
    }
    if a == Dynamic || b == Dynamic {
        return Dynamic;
    }
    match (a, b) {
        (Field, Grid) | (Grid, Field) => Grid,
        (Single, Field) | (Field, Single) => Field,
        (Single, Grid) | (Grid, Single) => Grid,
        (Single, List) | (List, Single) => List,
        (Field, List) | (List, Field) => List,
        // Invalid combination (grid/list): keep the first.
        _ => a,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeKind {
    Normal,
    Undefined,
    Reroute,
    Group,
    GroupInput,
    GroupOutput,
    SimulationInput,
    SimulationOutput,
    RepeatInput,
    RepeatOutput,
}

#[derive(Clone, Debug)]
pub struct Socket {
    pub node: usize,
    pub is_input: bool,
    pub datatype: i16,
    pub available: bool,
    pub linked: Vec<usize>,
    /// Declared structure type; `None` when there is no declaration.
    pub declared: Option<StructureType>,
    /// For dynamic outputs: input indices this output depends on.
    pub output_linked_inputs: Vec<usize>,
    /// Default input is a field (position/index/...).
    pub default_input_is_field: bool,
}

#[derive(Clone, Debug)]
pub struct Node {
    pub kind: NodeKind,
    pub inputs: Vec<usize>,
    pub outputs: Vec<usize>,
    /// For group nodes: the referenced tree's inferred interface.
    pub group_interface: Option<StructureTypeInterface>,
    /// Paired zone node index, for simulation/repeat nodes.
    pub zone_pair: Option<usize>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct OutputDependency {
    pub structure_type: StructureType,
    pub linked_inputs: Vec<usize>,
}
impl Default for StructureType {
    fn default() -> Self {
        StructureType::Dynamic
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct StructureTypeInterface {
    pub inputs: Vec<StructureType>,
    pub outputs: Vec<OutputDependency>,
}

#[derive(Clone, Debug)]
pub struct InterfaceSocket {
    pub datatype: i16,
    pub structure_type: InterfaceStructureType,
}

#[derive(Clone, Debug, Default)]
pub struct Tree {
    pub nodes: Vec<Node>,
    pub sockets: Vec<Socket>,
    pub interface_inputs: Vec<InterfaceSocket>,
    pub interface_outputs: Vec<InterfaceSocket>,
    /// Extra auto sockets from closure/bundle item storages.
    pub extra_auto_sockets: HashSet<usize>,
    /// Inferred interface from the previous update, if any.
    pub previous_interface: Option<StructureTypeInterface>,
}

impl Tree {
    pub fn add_node(
        &mut self,
        kind: NodeKind,
        inputs: Vec<(i16, Option<StructureType>)>,
        outputs: Vec<(i16, Option<StructureType>, Vec<usize>)>,
    ) -> usize {
        let node_index = self.nodes.len();
        let mut input_indices = Vec::new();
        for (datatype, declared) in inputs {
            input_indices.push(self.sockets.len());
            self.sockets.push(Socket {
                node: node_index,
                is_input: true,
                datatype,
                available: true,
                linked: Vec::new(),
                declared,
                output_linked_inputs: Vec::new(),
                default_input_is_field: false,
            });
        }
        let mut output_indices = Vec::new();
        for (datatype, declared, linked_inputs) in outputs {
            output_indices.push(self.sockets.len());
            self.sockets.push(Socket {
                node: node_index,
                is_input: false,
                datatype,
                available: true,
                linked: Vec::new(),
                declared,
                output_linked_inputs: linked_inputs,
                default_input_is_field: false,
            });
        }
        self.nodes.push(Node {
            kind,
            inputs: input_indices,
            outputs: output_indices,
            group_interface: None,
            zone_pair: None,
        });
        node_index
    }
    pub fn add_link(&mut self, from_socket: usize, to_socket: usize) {
        self.sockets[from_socket].linked.push(to_socket);
        self.sockets[to_socket].linked.push(from_socket);
    }
    pub fn group_input_nodes(&self) -> Vec<usize> {
        self.nodes
            .iter()
            .enumerate()
            .filter(|(_, n)| n.kind == NodeKind::GroupInput)
            .map(|(i, _)| i)
            .collect()
    }
    pub fn group_output_node(&self) -> Option<usize> {
        self.nodes.iter().position(|n| n.kind == NodeKind::GroupOutput)
    }
    fn input_sockets(&self) -> Vec<usize> {
        self.nodes.iter().flat_map(|n| n.inputs.iter().copied()).collect()
    }
}

pub fn calc_node_interface(tree: &Tree, node_index: usize) -> StructureTypeInterface {
    let node = &tree.nodes[node_index];
    if node.kind == NodeKind::Group {
        if let Some(interface) = &node.group_interface {
            return interface.clone();
        }
    }
    let mut interface = StructureTypeInterface {
        inputs: vec![StructureType::Dynamic; node.inputs.len()],
        outputs: vec![OutputDependency::default(); node.outputs.len()],
    };
    if node.kind == NodeKind::Undefined {
        return interface;
    }
    if node.kind == NodeKind::Reroute {
        if !interface.inputs.is_empty() {
            interface.inputs[0] = StructureType::Dynamic;
        }
        if !interface.outputs.is_empty() {
            interface.outputs[0] = OutputDependency {
                structure_type: StructureType::Dynamic,
                linked_inputs: vec![0],
            };
        }
        return interface;
    }
    for (i, &socket) in node.inputs.iter().enumerate() {
        if let Some(declared) = tree.sockets[socket].declared {
            interface.inputs[i] = declared;
        }
    }
    for (i, &socket) in node.outputs.iter().enumerate() {
        let declared = tree.sockets[socket].declared.unwrap_or(StructureType::Dynamic);
        interface.outputs[i].structure_type = declared;
        if declared == StructureType::Dynamic {
            interface.outputs[i].linked_inputs =
                tree.sockets[socket].output_linked_inputs.clone();
        }
    }
    interface
}

pub fn calc_node_interfaces(tree: &Tree) -> Vec<StructureTypeInterface> {
    (0..tree.nodes.len()).map(|i| calc_node_interface(tree, i)).collect()
}

/// Sockets whose structure type is inferred rather than declared.
pub fn find_auto_structure_type_sockets(tree: &Tree) -> HashSet<usize> {
    let mut auto: HashSet<usize> = tree.extra_auto_sockets.clone();
    for (i, io_socket) in tree.interface_inputs.iter().enumerate() {
        if io_socket.structure_type != InterfaceStructureType::Auto {
            continue;
        }
        for node in tree.group_input_nodes() {
            if let Some(&socket) = tree.nodes[node].outputs.get(i) {
                auto.insert(socket);
            }
        }
    }
    if let Some(output_node) = tree.group_output_node() {
        let inputs = &tree.nodes[output_node].inputs;
        // Last input is the implicit "is active" style socket upstream.
        for &socket in inputs.iter().take(inputs.len().saturating_sub(1)) {
            auto.insert(socket);
        }
    }
    auto
}

fn init_input_requirements(
    tree: &Tree,
    auto: &HashSet<usize>,
) -> std::collections::HashMap<usize, DataRequirement> {
    let mut requirements = std::collections::HashMap::new();
    for socket_index in tree.input_sockets() {
        let requirement = if auto.contains(&socket_index) {
            DataRequirement::None
        } else {
            match tree.sockets[socket_index].declared {
                None => DataRequirement::None,
                Some(declared) => requirement_of(declared),
            }
        };
        requirements.insert(socket_index, requirement);
    }
    requirements
}

fn calc_output_socket_requirement(
    tree: &Tree,
    output_socket: usize,
    requirements: &std::collections::HashMap<usize, DataRequirement>,
) -> DataRequirement {
    let mut requirement = DataRequirement::None;
    if !tree.sockets[output_socket].available {
        return requirement;
    }
    for &linked in &tree.sockets[output_socket].linked {
        if !tree.sockets[linked].available {
            continue;
        }
        requirement =
            merge_requirement(requirement, requirements.get(&linked).copied().unwrap_or(DataRequirement::None));
    }
    requirement
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZoneInOutChange {
    pub input_changed: bool,
    pub output_changed: bool,
}
impl ZoneInOutChange {
    pub fn any(&self) -> bool {
        self.input_changed || self.output_changed
    }
}

/// Sync requirements between paired simulation/repeat zone sockets.
/// Item sockets start at output index 1 of the input node (after
/// delta-time / iterations) and index 0 of the output node.
fn zone_requirements_propagate(
    tree: &Tree,
    input_node: usize,
    output_node: usize,
    requirements: &mut std::collections::HashMap<usize, DataRequirement>,
) -> ZoneInOutChange {
    let mut change = ZoneInOutChange::default();
    let output_outputs = tree.nodes[output_node].outputs.clone();
    for (i, &output_socket) in output_outputs.iter().enumerate() {
        let Some(&input_socket) = tree.nodes[input_node].outputs.get(i + 1) else {
            break;
        };
        let input_requirement =
            calc_output_socket_requirement(tree, input_socket, requirements);
        let output_requirement =
            calc_output_socket_requirement(tree, output_socket, requirements);
        let merged = merge_requirement(input_requirement, output_requirement);
        // Feed the merged requirement back into the zone item inputs:
        // output node's item input i, input node's item input i+1.
        if let Some(&item_input) = tree.nodes[output_node].inputs.get(i) {
            let entry = requirements.entry(item_input).or_insert(DataRequirement::None);
            let new = merge_requirement(*entry, merged);
            if new != *entry {
                *entry = new;
                change.output_changed = true;
            }
        }
        if let Some(&item_input) = tree.nodes[input_node].inputs.get(i + 1) {
            let entry = requirements.entry(item_input).or_insert(DataRequirement::None);
            let new = merge_requirement(*entry, merged);
            if new != *entry {
                *entry = new;
                change.input_changed = true;
            }
        }
    }
    change
}

fn propagate_zone_data_requirements(
    tree: &Tree,
    node_index: usize,
    requirements: &mut std::collections::HashMap<usize, DataRequirement>,
) -> bool {
    let node = &tree.nodes[node_index];
    let Some(pair) = node.zone_pair else {
        return false;
    };
    match node.kind {
        NodeKind::SimulationInput | NodeKind::RepeatInput => {
            zone_requirements_propagate(tree, node_index, pair, requirements).output_changed
        }
        NodeKind::SimulationOutput | NodeKind::RepeatOutput => {
            zone_requirements_propagate(tree, pair, node_index, requirements).input_changed
        }
        _ => false,
    }
}

fn propagate_right_to_left(
    tree: &Tree,
    interfaces: &[StructureTypeInterface],
    requirements: &mut std::collections::HashMap<usize, DataRequirement>,
) {
    loop {
        let mut need_update = false;
        // Right-to-left: consumers before producers (reverse node
        // order is the model's toposort approximation).
        for node_index in (0..tree.nodes.len()).rev() {
            let node = &tree.nodes[node_index];
            let interface = &interfaces[node_index];
            for (output_i, dependency) in interface.outputs.iter().enumerate() {
                let Some(&output_socket) = node.outputs.get(output_i) else {
                    continue;
                };
                let output_requirement =
                    calc_output_socket_requirement(tree, output_socket, requirements);
                match output_requirement {
                    DataRequirement::Invalid | DataRequirement::None => {}
                    DataRequirement::Single => {
                        // A single output needs single inputs.
                        for &input_i in &dependency.linked_inputs {
                            if let Some(&input_socket) = node.inputs.get(input_i) {
                                requirements.insert(input_socket, DataRequirement::Single);
                            }
                        }
                    }
                    DataRequirement::Field
                    | DataRequirement::Grid
                    | DataRequirement::List => {
                        // Only propagate when exactly one linked input
                        // could provide the requirement.
                        let mut inputs_with_links = Vec::new();
                        for &input_i in &dependency.linked_inputs {
                            let Some(&input_socket) = node.inputs.get(input_i) else {
                                continue;
                            };
                            if requirements.get(&input_socket)
                                == Some(&DataRequirement::Single)
                            {
                                continue;
                            }
                            if !tree.sockets[input_socket].linked.is_empty() {
                                inputs_with_links.push(input_socket);
                            }
                        }
                        if inputs_with_links.len() == 1 {
                            requirements.insert(inputs_with_links[0], output_requirement);
                        } else {
                            for input_socket in inputs_with_links {
                                requirements.insert(input_socket, DataRequirement::None);
                            }
                        }
                    }
                }
            }
            if propagate_zone_data_requirements(tree, node_index, requirements) {
                need_update = true;
            }
        }
        if !need_update {
            break;
        }
    }
}

fn store_group_input_structure_types(
    tree: &Tree,
    requirements: &std::collections::HashMap<usize, DataRequirement>,
    derived: &mut StructureTypeInterface,
) {
    let mut interface_requirements =
        vec![DataRequirement::None; tree.interface_inputs.len()];
    for node in tree.group_input_nodes() {
        let outputs = &tree.nodes[node].outputs;
        for (i, &output_socket) in outputs
            .iter()
            .take(outputs.len().saturating_sub(1))
            .enumerate()
        {
            if i >= interface_requirements.len() {
                break;
            }
            interface_requirements[i] = merge_requirement(
                interface_requirements[i],
                calc_output_socket_requirement(tree, output_socket, requirements),
            );
        }
    }
    derived.inputs = tree
        .interface_inputs
        .iter()
        .enumerate()
        .map(|(i, io_socket)| {
            let structure_type = match io_socket.structure_type {
                InterfaceStructureType::Concrete(concrete) => concrete,
                InterfaceStructureType::Auto => {
                    data_requirement_to_auto_structure_type(interface_requirements[i])
                }
            };
            ensure_supported_structure_type(io_socket.datatype, structure_type)
        })
        .collect();
}

fn zone_status_propagate(
    tree: &Tree,
    input_node: usize,
    output_node: usize,
    structure_types: &mut [StructureType],
) -> ZoneInOutChange {
    let mut change = ZoneInOutChange::default();
    let output_outputs = tree.nodes[output_node].outputs.clone();
    for (i, &output_socket) in output_outputs.iter().enumerate() {
        let Some(&input_socket) = tree.nodes[input_node].outputs.get(i + 1) else {
            break;
        };
        let merged = left_to_right_merge(
            structure_types[input_socket],
            structure_types[output_socket],
        );
        let new_input = ensure_supported_structure_type(
            tree.sockets[input_socket].datatype,
            merged,
        );
        let new_output = ensure_supported_structure_type(
            tree.sockets[output_socket].datatype,
            merged,
        );
        if structure_types[input_socket] != new_input {
            structure_types[input_socket] = new_input;
            change.input_changed = true;
        }
        if structure_types[output_socket] != new_output {
            structure_types[output_socket] = new_output;
            change.output_changed = true;
        }
    }
    change
}

fn propagate_zone_status(
    tree: &Tree,
    node_index: usize,
    structure_types: &mut [StructureType],
) -> bool {
    let node = &tree.nodes[node_index];
    let Some(pair) = node.zone_pair else {
        return false;
    };
    match node.kind {
        NodeKind::SimulationInput | NodeKind::RepeatInput => {
            zone_status_propagate(tree, node_index, pair, structure_types).output_changed
        }
        NodeKind::SimulationOutput | NodeKind::RepeatOutput => {
            zone_status_propagate(tree, pair, node_index, structure_types).input_changed
        }
        _ => false,
    }
}

fn get_unconnected_input_structure_type(socket: &Socket) -> StructureType {
    if socket.default_input_is_field {
        StructureType::Field
    } else {
        StructureType::Single
    }
}

fn propagate_left_to_right(
    tree: &Tree,
    interfaces: &[StructureTypeInterface],
    group_input_types: &[StructureType],
    auto: &HashSet<usize>,
    requirements: &std::collections::HashMap<usize, DataRequirement>,
    structure_types: &mut [StructureType],
) {
    // Seed group input outputs from the derived interface.
    for node in tree.group_input_nodes() {
        for (i, &socket) in tree.nodes[node].outputs.iter().enumerate() {
            if let Some(&structure_type) = group_input_types.get(i) {
                structure_types[socket] = structure_type;
            }
        }
    }
    // Auto output sockets take their type from consumer requirements.
    for &socket in auto {
        if !tree.sockets[socket].is_input {
            let requirement =
                calc_output_socket_requirement(tree, socket, requirements);
            structure_types[socket] = ensure_supported_structure_type(
                tree.sockets[socket].datatype,
                data_requirement_to_auto_structure_type(requirement),
            );
        }
    }
    loop {
        let mut need_update = false;
        for node_index in 0..tree.nodes.len() {
            let node = &tree.nodes[node_index];
            if node.kind == NodeKind::Undefined {
                continue;
            }
            // Inputs: declared, auto-derived, or from linked output.
            for (input_i, &input_socket) in node.inputs.iter().enumerate() {
                let socket = &tree.sockets[input_socket];
                let new_type = if auto.contains(&input_socket) {
                    match socket.linked.first() {
                        Some(&linked) => structure_types[linked],
                        None => get_unconnected_input_structure_type(socket),
                    }
                } else if socket.linked.is_empty() {
                    match interfaces[node_index].inputs.get(input_i) {
                        Some(StructureType::Dynamic) | None => {
                            get_unconnected_input_structure_type(socket)
                        }
                        Some(&declared) => declared,
                    }
                } else {
                    structure_types[socket.linked[0]]
                };
                let new_type =
                    ensure_supported_structure_type(socket.datatype, new_type);
                if structure_types[input_socket] != new_type {
                    structure_types[input_socket] = new_type;
                    need_update = true;
                }
            }
            // Outputs: declared, or merged from linked inputs.
            for (output_i, &output_socket) in node.outputs.iter().enumerate() {
                if node.kind == NodeKind::GroupInput {
                    continue;
                }
                let dependency = &interfaces[node_index].outputs[output_i];
                let new_type = if dependency.structure_type != StructureType::Dynamic {
                    dependency.structure_type
                } else if auto.contains(&output_socket) {
                    structure_types[output_socket]
                } else {
                    let mut merged = StructureType::Single;
                    let mut first = true;
                    for &input_i in &dependency.linked_inputs {
                        if let Some(&input_socket) = node.inputs.get(input_i) {
                            if first {
                                merged = structure_types[input_socket];
                                first = false;
                            } else {
                                merged =
                                    left_to_right_merge(merged, structure_types[input_socket]);
                            }
                        }
                    }
                    if first {
                        StructureType::Dynamic
                    } else {
                        merged
                    }
                };
                let new_type = ensure_supported_structure_type(
                    tree.sockets[output_socket].datatype,
                    new_type,
                );
                if structure_types[output_socket] != new_type {
                    structure_types[output_socket] = new_type;
                    need_update = true;
                }
            }
            if propagate_zone_status(tree, node_index, structure_types) {
                need_update = true;
            }
        }
        if !need_update {
            break;
        }
    }
}

/// Inputs of a dynamic output that are linked, for dependency
/// reporting.
pub fn find_dynamic_output_linked_inputs(
    tree: &Tree,
    node_index: usize,
    output_i: usize,
    interfaces: &[StructureTypeInterface],
) -> Vec<usize> {
    let node = &tree.nodes[node_index];
    interfaces[node_index].outputs[output_i]
        .linked_inputs
        .iter()
        .copied()
        .filter(|&input_i| {
            node.inputs
                .get(input_i)
                .is_some_and(|&s| !tree.sockets[s].linked.is_empty())
        })
        .collect()
}

fn store_group_output_structure_types(
    tree: &Tree,
    structure_types: &[StructureType],
    derived: &mut StructureTypeInterface,
) {
    derived.outputs = tree
        .interface_outputs
        .iter()
        .enumerate()
        .map(|(i, io_socket)| {
            let structure_type = match io_socket.structure_type {
                InterfaceStructureType::Concrete(concrete) => concrete,
                InterfaceStructureType::Auto => tree
                    .group_output_node()
                    .and_then(|node| tree.nodes[node].inputs.get(i).copied())
                    .map_or(StructureType::Dynamic, |socket| structure_types[socket]),
            };
            OutputDependency {
                structure_type: ensure_supported_structure_type(
                    io_socket.datatype,
                    structure_type,
                ),
                linked_inputs: Vec::new(),
            }
        })
        .collect();
}

#[derive(Clone, Debug)]
pub struct StructureTypeInferenceResult {
    pub group_interface: StructureTypeInterface,
    pub structure_types: Vec<StructureType>,
    pub auto_sockets: HashSet<usize>,
}

pub fn calc_structure_type_interface(tree: &Tree) -> StructureTypeInferenceResult {
    let interfaces = calc_node_interfaces(tree);
    let auto = find_auto_structure_type_sockets(tree);
    let mut requirements = init_input_requirements(tree, &auto);
    propagate_right_to_left(tree, &interfaces, &mut requirements);

    let mut derived = StructureTypeInterface::default();
    store_group_input_structure_types(tree, &requirements, &mut derived);

    let mut structure_types = vec![StructureType::Dynamic; tree.sockets.len()];
    propagate_left_to_right(
        tree,
        &interfaces,
        &derived.inputs.clone(),
        &auto,
        &requirements,
        &mut structure_types,
    );
    store_group_output_structure_types(tree, &structure_types, &mut derived);
    StructureTypeInferenceResult {
        group_interface: derived,
        structure_types,
        auto_sockets: auto,
    }
}

/// Recompute and report whether the interface changed.
pub fn update_structure_type_interface(
    tree: &mut Tree,
) -> (StructureTypeInferenceResult, bool) {
    let result = calc_structure_type_interface(tree);
    let changed = tree.previous_interface.as_ref() != Some(&result.group_interface);
    tree.previous_interface = Some(result.group_interface.clone());
    (result, changed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requirement_merge_rules() {
        use DataRequirement::*;
        assert_eq!(merge_requirement(None, Field), Field);
        assert_eq!(merge_requirement(Field, Single), Single);
        assert_eq!(merge_requirement(Field, Grid), Invalid);
        assert_eq!(
            data_requirement_to_auto_structure_type(Invalid),
            StructureType::Dynamic
        );
    }

    #[test]
    fn left_to_right_merge_rules() {
        use StructureType::*;
        assert_eq!(left_to_right_merge(Single, Field), Field);
        assert_eq!(left_to_right_merge(Field, Grid), Grid);
        assert_eq!(left_to_right_merge(Field, List), List);
        assert_eq!(left_to_right_merge(Dynamic, Single), Dynamic);
        assert_eq!(ensure_supported_structure_type(SOCK_GEOMETRY, Field), Single);
        assert_eq!(ensure_supported_structure_type(SOCK_DYNAMIC, Grid), Grid);
    }

    fn group_tree(consumer_declared: StructureType) -> Tree {
        // Group input (auto float) -> math (dynamic out) -> consumer,
        // and math -> group output (auto).
        let mut tree = Tree {
            interface_inputs: vec![InterfaceSocket {
                datatype: SOCK_FLOAT,
                structure_type: InterfaceStructureType::Auto,
            }],
            interface_outputs: vec![InterfaceSocket {
                datatype: SOCK_FLOAT,
                structure_type: InterfaceStructureType::Auto,
            }],
            ..Default::default()
        };
        let group_in = tree.add_node(
            NodeKind::GroupInput,
            vec![],
            vec![(SOCK_FLOAT, Some(StructureType::Dynamic), vec![]), (SOCK_FLOAT, None, vec![])],
        );
        let math = tree.add_node(
            NodeKind::Normal,
            vec![(SOCK_FLOAT, Some(StructureType::Dynamic))],
            vec![(SOCK_FLOAT, Some(StructureType::Dynamic), vec![0])],
        );
        let consumer = tree.add_node(
            NodeKind::Normal,
            vec![(SOCK_FLOAT, Some(consumer_declared))],
            vec![],
        );
        let group_out = tree.add_node(
            NodeKind::GroupOutput,
            vec![(SOCK_FLOAT, None), (SOCK_FLOAT, None)],
            vec![],
        );
        tree.add_link(tree.nodes[group_in].outputs[0], tree.nodes[math].inputs[0]);
        tree.add_link(tree.nodes[math].outputs[0], tree.nodes[consumer].inputs[0]);
        tree.add_link(tree.nodes[math].outputs[0], tree.nodes[group_out].inputs[0]);
        tree
    }

    #[test]
    fn auto_input_inferred_from_single_consumer() {
        let tree = group_tree(StructureType::Single);
        let result = calc_structure_type_interface(&tree);
        assert_eq!(result.group_interface.inputs, vec![StructureType::Single]);
        assert_eq!(
            result.group_interface.outputs[0].structure_type,
            StructureType::Single
        );
    }

    #[test]
    fn auto_input_inferred_from_field_consumer() {
        let tree = group_tree(StructureType::Field);
        let result = calc_structure_type_interface(&tree);
        assert_eq!(result.group_interface.inputs, vec![StructureType::Field]);
        assert_eq!(
            result.group_interface.outputs[0].structure_type,
            StructureType::Field
        );
    }

    #[test]
    fn concrete_interface_type_is_kept_and_change_reported() {
        let mut tree = group_tree(StructureType::Field);
        tree.interface_inputs[0].structure_type =
            InterfaceStructureType::Concrete(StructureType::Single);
        let (result, changed) = update_structure_type_interface(&mut tree);
        assert!(changed);
        assert_eq!(result.group_interface.inputs, vec![StructureType::Single]);
        let (_, changed_again) = update_structure_type_interface(&mut tree);
        assert!(!changed_again);
    }
}
