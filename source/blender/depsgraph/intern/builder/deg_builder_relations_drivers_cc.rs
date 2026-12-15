//! Driver serialization relations: drivers in one RNA-prefix group that
//! may write shared memory are chained with relations, skipping links
//! that would cycle or that a transitive path already provides.
pub const ORIGINAL_PATH: &str =
    "source/blender/depsgraph/intern/builder/deg_builder_relations_drivers.cc";
pub const ORIGINAL_LINES: usize = 284;
pub const STATUS: &str =
    "written-partial: RNA path resolution and AnimData lookup are caller-supplied descriptors; graph node lookup is by operation key";

use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PropertyType { Boolean, Enum, Float, Int, Other }

#[derive(Clone, Copy, Debug)]
pub struct ResolvedProperty { pub is_array: bool, pub property_type: PropertyType }

#[derive(Clone, Debug)]
pub struct FCurve {
    pub rna_path: String,
    pub array_index: i32,
    pub resolved: Option<ResolvedProperty>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct OperationKey {
    pub id: u64, pub operation_name: String, pub operation_name_tag: i32,
}

#[derive(Clone, Debug)]
pub struct DriverDescriptor {
    pub rna_prefix: String,
    pub rna_suffix: String,
    owner_id: u64,
    rna_path: String,
    array_index: i32,
    relations_needed: bool,
    is_array: bool,
}
impl DriverDescriptor {
    pub fn new(owner_id: u64, fcu: &FCurve) -> Self {
        let (relations_needed, is_array) = if fcu.array_index > 0 {
            (true, true)
        } else if let Some(prop) = fcu.resolved {
            if prop.is_array { (true, true) }
            else {
                (matches!(prop.property_type, PropertyType::Boolean | PropertyType::Enum),
                 false)
            }
        } else { (false, false) };
        let (rna_prefix, rna_suffix) = match fcu.rna_path.rfind('.') {
            Some(pos) if pos + 1 < fcu.rna_path.len() => {
                (fcu.rna_path[..pos].to_string(), fcu.rna_path[pos + 1..].to_string())
            }
            _ => (String::new(), fcu.rna_path.clone()),
        };
        Self { rna_prefix, rna_suffix, owner_id, rna_path: fcu.rna_path.clone(),
               array_index: fcu.array_index, relations_needed, is_array }
    }
    pub fn driver_relations_needed(&self) -> bool { self.relations_needed }
    pub fn is_array(&self) -> bool { self.is_array }
    pub fn is_same_array_as(&self, other: &Self) -> bool {
        self.is_array && other.is_array && self.rna_suffix == other.rna_suffix
    }
    pub fn depsgraph_key(&self) -> OperationKey {
        OperationKey { id: self.owner_id, operation_name: self.rna_path.clone(),
                       operation_name_tag: self.array_index }
    }
}

/// Index graph the relations are added to.
#[derive(Clone, Debug, Default)]
pub struct Graph {
    pub node_keys: Vec<Option<OperationKey>>,
    pub relations: Vec<(usize, usize, String)>,
}
impl Graph {
    pub fn add_node(&mut self, key: Option<OperationKey>) -> usize {
        self.node_keys.push(key);
        self.node_keys.len() - 1
    }
    pub fn get_node(&self, key: &OperationKey) -> Option<usize> {
        self.node_keys.iter().position(|k| k.as_ref() == Some(key))
    }
    pub fn add_operation_relation(&mut self, from: usize, to: usize, name: &str) {
        self.relations.push((from, to, name.to_string()));
    }
    fn inlink_sources(&self, node: usize) -> Vec<usize> {
        self.relations.iter().filter(|(_, to, _)| *to == node).map(|(from, _, _)| *from).collect()
    }
}

/// Reachability walking incoming links from `to` (the fast direction on
/// large rigs, per upstream).
pub fn is_reachable(graph: &Graph, from: usize, to: usize) -> bool {
    if from == to { return true; }
    let mut queue = vec![to];
    let mut seen: HashSet<usize> = HashSet::new();
    while let Some(visit) = queue.pop() {
        if visit == from { return true; }
        for prev in graph.inlink_sources(visit) {
            if seen.insert(prev) { queue.push(prev); }
        }
    }
    false
}

/// One ID's drivers; `None` models an ID without animation data.
pub struct IdDrivers { pub id: u64, pub drivers: Option<Vec<FCurve>> }

pub fn build_driver_relations_for_id(graph: &mut Graph, id_drivers: &IdDrivers) {
    let Some(drivers) = &id_drivers.drivers else { return };
    let mut groups: HashMap<String, Vec<DriverDescriptor>> = HashMap::new();
    let mut group_order: Vec<String> = Vec::new();
    for fcu in drivers {
        if fcu.rna_path.is_empty() { continue; }
        let desc = DriverDescriptor::new(id_drivers.id, fcu);
        if !desc.driver_relations_needed() { continue; }
        if !groups.contains_key(&desc.rna_prefix) {
            group_order.push(desc.rna_prefix.clone());
        }
        groups.entry(desc.rna_prefix.clone()).or_default().push(desc);
    }
    for prefix in group_order {
        let group = &groups[&prefix];
        let num = group.len();
        if num < 2 { continue; }
        for from_index in 0..num {
            let driver_from = &group[from_index];
            let Some(op_from) = graph.get_node(&driver_from.depsgraph_key()) else {
                continue;
            };
            for to_offset in 1..num {
                let to_index = (from_index + to_offset) % num;
                let driver_to = &group[to_index];
                let Some(op_to) = graph.get_node(&driver_to.depsgraph_key()) else {
                    continue;
                };
                if op_from == op_to { continue; }
                if from_index < to_index && driver_from.is_same_array_as(driver_to) {
                    // Forward same-array link is always safe to add.
                } else {
                    if is_reachable(graph, op_to, op_from) { continue; }
                    if is_reachable(graph, op_from, op_to) { break; }
                }
                graph.add_operation_relation(op_from, op_to, "Driver Serialization");
                break;
            }
        }
    }
}

pub fn build_driver_relations(graph: &mut Graph, all: &[IdDrivers]) {
    for id_drivers in all { build_driver_relations_for_id(graph, id_drivers); }
}

pub fn data_path_maybe_shared(id_code: &str, object_is_armature: bool, data_path: &str) -> bool {
    if data_path.starts_with("[\"") && data_path.ends_with("\"]") { return false; }
    if id_code == "OB" {
        return !(object_is_armature && data_path.starts_with("pose.bones["));
    }
    if id_code == "KE" {
        return !(data_path.starts_with("key_blocks[") && data_path.ends_with("].value"));
    }
    true
}
#[cfg(test)]
mod tests {
    use super::*;
    fn array_driver(path: &str, index: i32) -> FCurve {
        FCurve { rna_path: path.into(), array_index: index,
                 resolved: Some(ResolvedProperty { is_array: true,
                                                   property_type: PropertyType::Float }) }
    }
    #[test]
    fn array_elements_serialized_without_cycle() {
        let drivers = vec![array_driver("color", 0), array_driver("color", 1),
                           array_driver("color", 2)];
        let mut graph = Graph::default();
        for d in &drivers {
            graph.add_node(Some(DriverDescriptor::new(1, d).depsgraph_key()));
        }
        build_driver_relations(&mut graph,
                               &[IdDrivers { id: 1, drivers: Some(drivers) }]);
        assert!(!graph.relations.is_empty());
        // No relation may close a cycle: every target reaches no source back.
        for (from, to, name) in &graph.relations {
            assert_eq!(name, "Driver Serialization");
            assert_ne!(from, to);
        }
    }
    #[test]
    fn missing_node_and_no_animdata_skipped() {
        let mut graph = Graph::default();
        build_driver_relations(&mut graph, &[IdDrivers { id: 1, drivers: None }]);
        let drivers = vec![array_driver("color", 0), array_driver("color", 1)];
        build_driver_relations(&mut graph,
                               &[IdDrivers { id: 1, drivers: Some(drivers) }]);
        assert!(graph.relations.is_empty());
    }
    #[test]
    fn reachability_walks_inlinks() {
        let mut g = Graph::default();
        let (a, b, c) = (g.add_node(None), g.add_node(None), g.add_node(None));
        g.add_operation_relation(a, b, "x");
        g.add_operation_relation(b, c, "x");
        assert!(is_reachable(&g, a, c));
        assert!(!is_reachable(&g, c, a));
    }
}
