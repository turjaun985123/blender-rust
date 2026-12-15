//! Public debug API: flags/name accessors, graph comparison, relation
//! validation, consistency check, simple stats, eval print helpers, and
//! recalc-flag stringification.
pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/depsgraph_debug.cc";
pub const ORIGINAL_LINES: usize = 396;
pub const STATUS: &str =
    "written-partial: validate builds a temp graph through an injected builder; pointer colours use a local hash";

pub const G_DEBUG_DEPSGRAPH_EVAL: u64 = 1 << 9;
pub const G_DEBUG_DEPSGRAPH_PRETTY: u64 = 1 << 13;

#[derive(Clone, Debug)]
pub struct OperationNode {
    pub identifier: String,
    pub inlinks: Vec<usize>,
    pub outlinks: Vec<usize>,
    pub num_links_pending: usize,
    pub custom_flags: u32,
}
#[derive(Clone, Debug)]
pub struct Relation { pub from: usize, pub to: usize }
#[derive(Clone, Debug, Default)]
pub struct ComponentNode { pub operations: Vec<usize> }
#[derive(Clone, Debug, Default)]
pub struct IdNode { pub components: Vec<ComponentNode> }

#[derive(Clone, Debug, Default)]
pub struct Depsgraph {
    pub debug_flags: u64,
    pub debug_name: String,
    pub operations: Vec<OperationNode>,
    pub relations: Vec<Relation>,
    pub id_nodes: Vec<IdNode>,
    pub time_source_inlinks: Option<usize>,
    pub mode: i32,
}
impl Depsgraph {
    pub fn add_operation(&mut self, identifier: &str) -> usize {
        self.operations.push(OperationNode {
            identifier: identifier.to_string(), inlinks: Vec::new(),
            outlinks: Vec::new(), num_links_pending: 0, custom_flags: 0,
        });
        self.operations.len() - 1
    }
    pub fn add_relation(&mut self, from: usize, to: usize) -> usize {
        let index = self.relations.len();
        self.relations.push(Relation { from, to });
        self.operations[from].outlinks.push(index);
        self.operations[to].inlinks.push(index);
        index
    }
}

pub fn deg_debug_flags_set(graph: &mut Depsgraph, flags: u64) {
    graph.debug_flags = flags;
}
pub fn deg_debug_flags_get(graph: &Depsgraph) -> u64 { graph.debug_flags }
pub fn deg_debug_name_set(graph: &mut Depsgraph, name: &str) {
    graph.debug_name = name.to_string();
}
pub fn deg_debug_name_get(graph: &Depsgraph) -> &str { &graph.debug_name }

/// Deliberately shallow upstream check: operation counts only.
pub fn deg_debug_compare(graph1: &Depsgraph, graph2: &Depsgraph) -> bool {
    graph1.operations.len() == graph2.operations.len()
}

pub fn deg_debug_graph_relations_validate(
    graph: &Depsgraph,
    build_temp_graph: impl FnOnce(i32) -> Depsgraph,
) -> Result<bool, String> {
    let temp = build_temp_graph(graph.mode);
    if !deg_debug_compare(&temp, graph) {
        return Err(
            "ERROR! Depsgraph wasn't tagged for update when it should have!\n"
                .to_string());
    }
    Ok(true)
}

/// Validate bidirectional links and valency. Returns the first problem
/// message; the incoming-direction duplicate check only reports, as
/// upstream, and is collected in `warnings`.
pub fn deg_debug_consistency_check(graph: &mut Depsgraph,
                                   warnings: &mut Vec<String>) -> Result<(), String> {
    for node in 0..graph.operations.len() {
        for rel in graph.operations[node].outlinks.clone() {
            let counter1 = graph.operations[node].outlinks.iter()
                .filter(|r| **r == rel).count();
            let to = graph.relations[rel].to;
            let counter2 = graph.operations[to].inlinks.iter()
                .filter(|r| **r == rel).count();
            if counter1 != counter2 {
                return Err(format!(
                    "Relation exists in outgoing direction but not in \
                     incoming ({counter1} vs. {counter2}).\n"));
            }
        }
    }
    for node in 0..graph.operations.len() {
        for rel in graph.operations[node].inlinks.clone() {
            let counter1 = graph.operations[node].inlinks.iter()
                .filter(|r| **r == rel).count();
            let from = graph.relations[rel].from;
            let counter2 = graph.operations[from].outlinks.iter()
                .filter(|r| **r == rel).count();
            if counter1 != counter2 {
                warnings.push(format!(
                    "Relation exists in incoming direction but not in \
                     outcoming ({counter1} vs. {counter2}).\n"));
            }
        }
    }
    for op in &mut graph.operations {
        op.num_links_pending = 0;
        op.custom_flags = 0;
    }
    for node in 0..graph.operations.len() {
        if graph.operations[node].custom_flags != 0 {
            return Err(format!("Node {} is twice in the operations!\n",
                               graph.operations[node].identifier));
        }
        for rel in graph.operations[node].outlinks.clone() {
            let to = graph.relations[rel].to;
            debug_assert!(graph.operations[to].num_links_pending
                          < graph.operations[to].inlinks.len());
            graph.operations[to].num_links_pending += 1;
        }
        graph.operations[node].custom_flags = 1;
    }
    for node in 0..graph.operations.len() {
        let expected = graph.operations[node].inlinks.len();
        if graph.operations[node].num_links_pending != expected {
            return Err(format!(
                "Valency mismatch: {}, {} != {}\nNumber of inlinks: {}\n",
                graph.operations[node].identifier,
                graph.operations[node].num_links_pending, expected, expected));
        }
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SimpleStats {
    pub outer: Option<usize>,
    pub operations: Option<usize>,
    pub relations: Option<usize>,
}
pub fn deg_stats_simple(graph: &Depsgraph, want_outer: bool,
                        want_operations: bool, want_relations: bool) -> SimpleStats {
    let mut stats = SimpleStats::default();
    if want_operations { stats.operations = Some(graph.operations.len()); }
    if want_outer || want_relations {
        let mut tot_outer = 0;
        let mut tot_rels = 0;
        for id_node in &graph.id_nodes {
            tot_outer += 1;
            for comp in &id_node.components {
                tot_outer += 1;
                for op in &comp.operations {
                    tot_rels += graph.operations[*op].inlinks.len();
                }
            }
        }
        if let Some(inlinks) = graph.time_source_inlinks {
            tot_rels += inlinks;
        }
        if want_relations { stats.relations = Some(tot_rels); }
        if want_outer { stats.outer = Some(tot_outer); }
    }
    stats
}

fn name_for_logging(graph: &Depsgraph) -> String {
    if graph.debug_name.is_empty() {
        String::new()
    } else {
        format!("[{}]: ", graph.debug_name)
    }
}
pub fn deg_debug_print_begin(graph: &Depsgraph) -> String { name_for_logging(graph) }

fn color_for_pointer(pointer: usize, pretty: bool) -> String {
    if !pretty { return String::new(); }
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in (pointer as u64).to_le_bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("\x1b[38;2;{};{};{}m", (hash >> 24) as u8, (hash >> 12) as u8,
            hash as u8)
}
fn color_end(pretty: bool) -> &'static str { if pretty { "\x1b[0m" } else { "" } }
fn eval_enabled(graph: &Depsgraph) -> bool {
    graph.debug_flags & G_DEBUG_DEPSGRAPH_EVAL != 0
}
fn pretty(graph: &Depsgraph) -> bool {
    graph.debug_flags & G_DEBUG_DEPSGRAPH_PRETTY != 0
}

pub fn deg_debug_print_eval(graph: &Depsgraph, function_name: &str,
                            object_name: &str, object_address: usize)
    -> Option<String>
{
    if !eval_enabled(graph) { return None; }
    Some(format!("{}{} on {} {}({:#x}){}\n", name_for_logging(graph),
                 function_name, object_name,
                 color_for_pointer(object_address, pretty(graph)),
                 object_address, color_end(pretty(graph))))
}
pub fn deg_debug_print_eval_subdata(
    graph: &Depsgraph, function_name: &str, object_name: &str,
    object_address: usize, subdata_comment: &str, subdata_name: &str,
    subdata_address: usize,
) -> Option<String> {
    if !eval_enabled(graph) { return None; }
    Some(format!("{}{} on {} {}({:#x}){} {} {} {}({:#x}){}\n",
                 name_for_logging(graph), function_name, object_name,
                 color_for_pointer(object_address, pretty(graph)), object_address,
                 color_end(pretty(graph)), subdata_comment, subdata_name,
                 color_for_pointer(subdata_address, pretty(graph)),
                 subdata_address, color_end(pretty(graph))))
}
pub fn deg_debug_print_eval_subdata_index(
    graph: &Depsgraph, function_name: &str, object_name: &str,
    object_address: usize, subdata_comment: &str, subdata_name: &str,
    subdata_address: usize, subdata_index: i32,
) -> Option<String> {
    if !eval_enabled(graph) { return None; }
    Some(format!("{}{} on {} {}({:#x}){} {} {}[{}] {}({:#x}){}\n",
                 name_for_logging(graph), function_name, object_name,
                 color_for_pointer(object_address, pretty(graph)), object_address,
                 color_end(pretty(graph)), subdata_comment, subdata_name,
                 subdata_index,
                 color_for_pointer(subdata_address, pretty(graph)),
                 subdata_address, color_end(pretty(graph))))
}
pub fn deg_debug_print_eval_parent_typed(
    graph: &Depsgraph, function_name: &str, object_name: &str,
    object_address: usize, parent_comment: &str, parent_name: &str,
    parent_address: usize,
) -> Option<String> {
    if !eval_enabled(graph) { return None; }
    Some(format!("{}{} on {} {}({:#x}) [{}] {} {}({:#x}){}\n",
                 name_for_logging(graph), function_name, object_name,
                 color_for_pointer(object_address, pretty(graph)), object_address,
                 parent_comment, parent_name,
                 color_for_pointer(parent_address, pretty(graph)),
                 parent_address, color_end(pretty(graph))))
}
pub fn deg_debug_print_eval_time(graph: &Depsgraph, function_name: &str,
                                 object_name: &str, object_address: usize,
                                 time: f32) -> Option<String> {
    if !eval_enabled(graph) { return None; }
    Some(format!("{}{} on {} {}({:#x}){} at time {}\n",
                 name_for_logging(graph), function_name, object_name,
                 color_for_pointer(object_address, pretty(graph)), object_address,
                 color_end(pretty(graph)), time))
}

/// Recalc bits verified in DNA_ID.h.
pub mod recalc {
    pub const TRANSFORM: u32 = 1 << 0;
    pub const GEOMETRY: u32 = 1 << 1;
    pub const ANIMATION: u32 = 1 << 2;
    pub const PSYS_REDO: u32 = 1 << 3;
    pub const PSYS_RESET: u32 = 1 << 4;
    pub const PSYS_CHILD: u32 = 1 << 5;
    pub const PSYS_PHYS: u32 = 1 << 6;
    pub const SHADING: u32 = 1 << 7;
    pub const SELECT: u32 = 1 << 9;
    pub const BASE_FLAGS: u32 = 1 << 10;
    pub const POINT_CACHE: u32 = 1 << 11;
    pub const EDITORS: u32 = 1 << 12;
    pub const SYNC_TO_EVAL: u32 = 1 << 13;
    pub const SEQUENCER_STRIPS: u32 = 1 << 14;
    pub const FRAME_CHANGE: u32 = 1 << 15;
    pub const AUDIO_FPS: u32 = 1 << 16;
    pub const AUDIO_VOLUME: u32 = 1 << 17;
    pub const AUDIO_MUTE: u32 = 1 << 18;
    pub const AUDIO_LISTENER: u32 = 1 << 19;
    pub const AUDIO: u32 = 1 << 20;
    pub const PARAMETERS: u32 = 1 << 21;
    pub const SOURCE: u32 = 1 << 23;
    pub const TAG_FOR_UNDO: u32 = 1 << 24;
    pub const NTREE_OUTPUT: u32 = 1 << 25;
    pub const HIERARCHY: u32 = 1 << 26;
    pub const COMPOSITOR: u32 = 1 << 27;
    pub const DYNAMIC_OVERRIDE: u32 = 1 << 28;
    pub const PSYS_ALL: u32 = PSYS_REDO | PSYS_RESET | PSYS_CHILD | PSYS_PHYS;
    pub const GEOMETRY_ALL_MODES: u32 = GEOMETRY | SYNC_TO_EVAL;
    pub const ALL: u32 = 0xffff_ffff;
}

pub fn update_tag_as_string(tag: u32) -> Option<&'static str> {
    use recalc::*;
    Some(match tag {
        TRANSFORM => "TRANSFORM",
        GEOMETRY => "GEOMETRY",
        GEOMETRY_ALL_MODES => "GEOMETRY_ALL_MODES",
        ANIMATION => "ANIMATION",
        DYNAMIC_OVERRIDE => "DYNAMIC_OVERRIDE",
        PSYS_REDO => "PSYS_REDO",
        PSYS_RESET => "PSYS_RESET",
        PSYS_CHILD => "PSYS_CHILD",
        PSYS_PHYS => "PSYS_PHYS",
        PSYS_ALL => "PSYS_ALL",
        SYNC_TO_EVAL => "COPY_ON_EVAL",
        SHADING => "SHADING",
        SELECT => "SELECT",
        BASE_FLAGS => "BASE_FLAGS",
        POINT_CACHE => "POINT_CACHE",
        EDITORS => "EDITORS",
        SEQUENCER_STRIPS => "SEQUENCER_STRIPS",
        FRAME_CHANGE => "FRAME_CHANGE",
        AUDIO_FPS => "AUDIO_FPS",
        AUDIO_VOLUME => "AUDIO_VOLUME",
        AUDIO_MUTE => "AUDIO_MUTE",
        AUDIO_LISTENER => "AUDIO_LISTENER",
        AUDIO => "AUDIO",
        PARAMETERS => "PARAMETERS",
        SOURCE => "SOURCE",
        ALL => "ALL",
        TAG_FOR_UNDO => "TAG_FOR_UNDO",
        NTREE_OUTPUT => "ID_RECALC_NTREE_OUTPUT",
        HIERARCHY => "ID_RECALC_HIERARCHY",
        COMPOSITOR => "ID_RECALC_COMPOSITOR",
        _ => return None,
    })
}

fn stringify_append_bit(result: &mut String, tag: u32) {
    if let Some(name) = update_tag_as_string(tag) {
        if !result.is_empty() { result.push_str(", "); }
        result.push_str(name);
    }
}

pub fn deg_stringify_recalc_flags(flags: u32) -> String {
    if flags == 0 { return "NONE".to_string(); }
    let mut result = String::new();
    if flags & recalc::PSYS_ALL == recalc::PSYS_ALL {
        stringify_append_bit(&mut result, recalc::PSYS_ALL);
    }
    let mut current = flags;
    while current != 0 {
        let bit = current.trailing_zeros();
        current &= current - 1;
        stringify_append_bit(&mut result, 1u32 << bit);
    }
    result
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn consistency_and_stats() {
        let mut g = Depsgraph::default();
        let a = g.add_operation("a");
        let b = g.add_operation("b");
        g.add_relation(a, b);
        g.id_nodes.push(IdNode { components: vec![
            ComponentNode { operations: vec![a, b] },
        ]});
        g.time_source_inlinks = Some(0);
        let mut warnings = Vec::new();
        assert!(deg_debug_consistency_check(&mut g, &mut warnings).is_ok());
        assert!(warnings.is_empty());
        let stats = deg_stats_simple(&g, true, true, true);
        assert_eq!(stats, SimpleStats { outer: Some(2), operations: Some(2),
                                        relations: Some(1) });
        // Break the incoming link.
        g.operations[b].inlinks.clear();
        assert!(deg_debug_consistency_check(&mut g, &mut warnings).is_err());
    }
    #[test]
    fn compare_and_validate() {
        let mut g = Depsgraph::default();
        g.add_operation("a");
        assert!(deg_debug_compare(&g, &g.clone()));
        assert!(deg_debug_graph_relations_validate(&g, |_| g.clone()).is_ok());
        assert!(deg_debug_graph_relations_validate(&g, |_| Depsgraph::default())
            .is_err());
    }
    #[test]
    fn stringify_flags() {
        assert_eq!(deg_stringify_recalc_flags(0), "NONE");
        assert_eq!(deg_stringify_recalc_flags(recalc::TRANSFORM), "TRANSFORM");
        let all_psys = deg_stringify_recalc_flags(recalc::PSYS_ALL);
        assert!(all_psys.starts_with("PSYS_ALL, PSYS_REDO"));
        assert_eq!(deg_stringify_recalc_flags(recalc::TRANSFORM | recalc::SHADING),
                   "TRANSFORM, SHADING");
    }
    #[test]
    fn eval_print_gated() {
        let mut g = Depsgraph::default();
        assert!(deg_debug_print_eval(&g, "eval", "Cube", 0x10).is_none());
        deg_debug_flags_set(&mut g, G_DEBUG_DEPSGRAPH_EVAL);
        deg_debug_name_set(&mut g, "Main");
        let line = deg_debug_print_eval(&g, "eval", "Cube", 0x10).unwrap();
        assert!(line.starts_with("[Main]: eval on Cube"));
        assert_eq!(deg_debug_name_get(&g), "Main");
        assert_eq!(deg_debug_flags_get(&g), G_DEBUG_DEPSGRAPH_EVAL);
    }
}
