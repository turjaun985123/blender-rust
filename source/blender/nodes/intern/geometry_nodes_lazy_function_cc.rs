//! Rust port of `source/blender/nodes/intern/geometry_nodes_lazy_function.cc`
//! (upstream 7d892b4e). Lazy-function wrappers for geometry nodes and the
//! graph builder: node/multi-input/reroute/undefined/conversion/muted/
//! multi-function/implicit/viewer/gizmo/usage/group/zone wrappers, socket
//! usage inference helpers, reference sets, zone wrapper layout, logging and
//! side-effect providers, and graph-build eligibility. Executor/graph data
//! are stand-ins; names, ordering and decision logic mirror upstream.

pub const ORIGINAL_PATH: &str =
    "source/blender/nodes/intern/geometry_nodes_lazy_function.cc";
pub const ORIGINAL_LINES: u32 = 4421;
pub const STATUS: &str =
    "written-partial: real lazy-function graph construction/execution, field/grid evaluation and eval logging omitted (stand-in models)";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ValueUsage {
    Used,
    Maybe,
    Unused,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LfInput {
    pub name: String,
    pub usage: ValueUsage,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LfOutput {
    pub name: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SocketInfo {
    pub name: String,
    pub available: bool,
    pub has_default_value: bool,
    pub index_in_tree: usize,
}

/// Interface from a node: available sockets with a geometry-nodes default
/// value, inputs marked Used. Returns inputs, outputs, lf index by bsocket.
pub fn lazy_function_interface_from_node(
    inputs: &[SocketInfo],
    outputs: &[SocketInfo],
    num_sockets_in_tree: usize,
) -> (Vec<LfInput>, Vec<LfOutput>, Vec<i32>) {
    let mut lf_inputs = Vec::new();
    let mut lf_outputs = Vec::new();
    let mut index_by_bsocket = vec![-1; num_sockets_in_tree];
    for socket in inputs {
        if !socket.available || !socket.has_default_value {
            continue;
        }
        index_by_bsocket[socket.index_in_tree] = lf_inputs.len() as i32;
        lf_inputs.push(LfInput { name: socket.name.clone(), usage: ValueUsage::Used });
    }
    for socket in outputs {
        if !socket.available || !socket.has_default_value {
            continue;
        }
        index_by_bsocket[socket.index_in_tree] = lf_outputs.len() as i32;
        lf_outputs.push(LfOutput { name: socket.name.clone() });
    }
    (lf_inputs, lf_outputs, index_by_bsocket)
}

/// Geometry node wrapper: anonymous-attribute outputs add "Output Used"
/// bool inputs and demote all inputs to Maybe; data-propagation outputs add
/// "Propagate to Output" reference-set inputs (once per output).
#[derive(Clone, Debug, PartialEq)]
pub struct GeometryNodeWrapper {
    pub debug_name: String,
    pub inputs: Vec<LfInput>,
    pub outputs: Vec<LfOutput>,
    pub is_attribute_output: Vec<bool>,
}

pub fn build_geometry_node_wrapper(
    node_name: &str,
    inputs: &[SocketInfo],
    outputs: &[SocketInfo],
    anonymous_attribute_outputs: &[bool],
    data_propagation_outputs: &[usize],
) -> GeometryNodeWrapper {
    let (mut lf_inputs, lf_outputs, _) =
        lazy_function_interface_from_node(inputs, outputs, 0.max(inputs.len() + outputs.len()));
    let mut is_attribute_output = vec![false; outputs.len()];
    let mut has_anonymous = false;
    for (i, &is_anon) in anonymous_attribute_outputs.iter().enumerate() {
        if is_anon && i < outputs.len() {
            has_anonymous = true;
            is_attribute_output[i] = true;
            lf_inputs.push(LfInput { name: "Output Used".into(), usage: ValueUsage::Maybe });
        }
    }
    if has_anonymous {
        for input in &mut lf_inputs {
            input.usage = ValueUsage::Maybe;
        }
    }
    let mut handled: Vec<usize> = Vec::new();
    for &output_i in data_propagation_outputs {
        if output_i < outputs.len() && outputs[output_i].available && !handled.contains(&output_i) {
            handled.push(output_i);
            lf_inputs.push(LfInput {
                name: "Propagate to Output".into(),
                usage: ValueUsage::Maybe,
            });
        }
    }
    GeometryNodeWrapper {
        debug_name: node_name.into(),
        inputs: lf_inputs,
        outputs: lf_outputs,
        is_attribute_output,
    }
}

pub fn geometry_node_input_name(
    wrapper: &GeometryNodeWrapper,
    index: usize,
    output_names: &[String],
    usage_input_indices: &[i32],
    reference_input_indices: &[i32],
) -> String {
    for (i, name) in output_names.iter().enumerate() {
        if usage_input_indices.get(i).copied() == Some(index as i32) {
            return format!("Use Output '{name}'");
        }
        if reference_input_indices.get(i).copied() == Some(index as i32) {
            return format!("Propagate to '{name}'");
        }
    }
    wrapper.inputs[index].name.clone()
}

/// Whether the geometry node body must run: some non-attribute output is
/// Used (attribute outputs are produced as fields without running), and all
/// inputs are available.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GeometryNodeExecDecision {
    Run,
    SkipNoUsedOutput,
    SkipMissingInput,
}

pub fn geometry_node_exec_decision(
    output_usages: &[ValueUsage],
    is_attribute_output: &[bool],
    output_was_set: &[bool],
    inputs_available: &[bool],
) -> GeometryNodeExecDecision {
    let mut used_non_attribute = false;
    for (i, usage) in output_usages.iter().enumerate() {
        if *usage == ValueUsage::Unused {
            continue;
        }
        if is_attribute_output.get(i).copied().unwrap_or(false) {
            if output_was_set.get(i).copied().unwrap_or(false) {
                continue;
            }
            // Anonymous attribute field is output without running the node.
        } else if *usage == ValueUsage::Used {
            used_non_attribute = true;
        }
    }
    if !used_non_attribute {
        return GeometryNodeExecDecision::SkipNoUsedOutput;
    }
    if inputs_available.iter().any(|a| !a) {
        return GeometryNodeExecDecision::SkipMissingInput;
    }
    GeometryNodeExecDecision::Run
}

pub fn make_anonymous_attribute_socket_inspection_string(
    node_name: &str,
    socket_name: &str,
) -> String {
    format!("\"{socket_name}\" from {node_name}")
}

/// Multi-input: collect used, available, non-dangling-reroute links into a list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MultiInputLink {
    pub muted: bool,
    pub from_available: bool,
    pub from_dangling_reroute: bool,
}

pub fn multi_input_link_count(links: &[MultiInputLink]) -> usize {
    links
        .iter()
        .filter(|l| !l.muted && l.from_available && !l.from_dangling_reroute)
        .count()
}

pub const MULTI_INPUT_DEBUG_NAME: &str = "Multi Input";
pub const REROUTE_DEBUG_NAME: &str = "Reroute";
pub const UNDEFINED_DEBUG_NAME: &str = "Undefined";
pub const CONVERT_DEBUG_NAME: &str = "Convert";
pub const MUTED_DEBUG_NAME: &str = "Muted";

/// Undefined node: no inputs, outputs get default values.
pub fn set_default_remaining_outputs(
    lf_index_by_output: &[i32],
    output_was_set: &[bool],
) -> Vec<usize> {
    lf_index_by_output
        .iter()
        .enumerate()
        .filter(|(i, lf)| **lf != -1 && !output_was_set.get(*i).copied().unwrap_or(false))
        .map(|(_, lf)| *lf as usize)
        .collect()
}

/// Multi-function execution dispatch by input value kind:
/// volume grid > list > field > single.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ValueKind {
    Single,
    Field,
    VolumeGrid,
    List,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MultiFunctionPath {
    Single,
    Field,
    VolumeGrid,
    List,
}

pub fn multi_function_path(input_kinds: &[ValueKind]) -> MultiFunctionPath {
    if input_kinds.contains(&ValueKind::VolumeGrid) {
        MultiFunctionPath::VolumeGrid
    } else if input_kinds.contains(&ValueKind::List) {
        MultiFunctionPath::List
    } else if input_kinds.contains(&ValueKind::Field) {
        MultiFunctionPath::Field
    } else {
        MultiFunctionPath::Single
    }
}

/// Implicit conversion wrapper choice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConversionFunction {
    None,
    Reroute,
    Convert,
}

pub fn build_implicit_conversion(
    from_has_default: bool,
    to_has_default: bool,
    same_type: bool,
    convertible: bool,
) -> ConversionFunction {
    if !from_has_default || !to_has_default {
        return ConversionFunction::None;
    }
    if same_type {
        return ConversionFunction::Reroute;
    }
    if convertible {
        return ConversionFunction::Convert;
    }
    ConversionFunction::None
}

/// Muted node: an output is forwarded from its mapped input only when the
/// output is Used, not already set, and conversion succeeds; otherwise the
/// output keeps its default.
pub fn muted_output_source(
    output_usage: ValueUsage,
    output_was_set: bool,
    mapped_input: Option<usize>,
    input_available: bool,
    conversion_succeeds: bool,
) -> Option<usize> {
    if output_was_set || output_usage != ValueUsage::Used {
        return None;
    }
    let input = mapped_input?;
    if !input_available || !conversion_succeeds {
        return None;
    }
    Some(input)
}

/// Multi-function node runs only when some output is not Unused; errors are
/// logged as node warnings.
pub fn multi_function_node_should_run(output_usages: &[ValueUsage]) -> bool {
    output_usages.iter().any(|u| *u != ValueUsage::Unused)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImplicitKind {
    Input,
    SceneTime,
    SelfObject,
}

pub fn implicit_debug_name(kind: ImplicitKind) -> &'static str {
    match kind {
        ImplicitKind::Input => "Input",
        ImplicitKind::SceneTime => "Scene Time",
        ImplicitKind::SelfObject => "Self Object",
    }
}

/// Scene time needs a depsgraph from modifier or operator data.
pub fn scene_time_available(has_modifier_data: bool, has_operator_data: bool, has_depsgraph: bool) -> bool {
    (has_modifier_data || has_operator_data) && has_depsgraph
}

pub const VIEWER_DEBUG_NAME: &str = "Viewer";
pub const VIEWER_USAGE_DEBUG_NAME: &str = "Viewer Input Usage";
pub const VIEWER_USED_OUTPUT: &str = "Viewer is Used";

/// Viewer usage: used when side-effect tracking knows the viewer node.
pub fn viewer_is_used(has_side_effect_nodes: bool, viewer_in_side_effects: bool) -> bool {
    has_side_effect_nodes && viewer_in_side_effects
}

pub fn gizmo_is_used(has_side_effect_nodes: bool, gizmo_in_side_effects: bool) -> bool {
    has_side_effect_nodes && gizmo_in_side_effects
}

/// Gizmo node outputs: socket outputs plus a trailing "Transform" for the
/// transform gizmo; execution is skipped when the gizmo is not used.
pub fn gizmo_output_names(socket_names: &[String], is_transform_gizmo: bool) -> Vec<String> {
    let mut names = socket_names.to_vec();
    if is_transform_gizmo {
        names.push("Transform".into());
    }
    names
}

pub const GIZMO_USAGE_OUTPUT: &str = "Need Inputs";
pub const SIMULATION_USAGE_DEBUG_NAME: &str = "Simulation Inputs Usage";
pub const SIMULATION_USAGE_OUTPUTS: [&str; 2] = ["Need Input Inputs", "Need Output Inputs"];
pub const BAKE_USAGE_DEBUG_NAME: &str = "Bake Inputs Usage";
pub const BAKE_USAGE_OUTPUT: &str = "Used";

/// Simulation inputs usage decision.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ZoneUsageDecision {
    /// No params / unknown id / in loop: outputs left unset (defaults).
    Unset,
    NeedInputs,
    NoNeed,
}

pub fn simulation_inputs_usage(
    has_simulation_params: bool,
    found: bool,
    is_in_loop: bool,
    behavior_needs_inputs: Option<bool>,
    in_side_effects: bool,
) -> ZoneUsageDecision {
    if !has_simulation_params || !found || is_in_loop {
        return ZoneUsageDecision::Unset;
    }
    match behavior_needs_inputs {
        None => ZoneUsageDecision::Unset,
        Some(true) => ZoneUsageDecision::NeedInputs,
        Some(false) => {
            if in_side_effects {
                ZoneUsageDecision::NeedInputs
            } else {
                ZoneUsageDecision::NoNeed
            }
        }
    }
}

pub fn bake_inputs_usage(
    has_bake_params: bool,
    found: bool,
    is_in_loop: bool,
    is_in_simulation: bool,
    behavior_needs_inputs: Option<bool>,
) -> ZoneUsageDecision {
    if !has_bake_params || !found || is_in_loop || is_in_simulation {
        return ZoneUsageDecision::Unset;
    }
    match behavior_needs_inputs {
        None => ZoneUsageDecision::Unset,
        Some(true) => ZoneUsageDecision::NeedInputs,
        Some(false) => ZoneUsageDecision::NoNeed,
    }
}

/// Verbose logging: explicit context set wins; operator data disables;
/// otherwise verbose.
pub fn should_log_verbose_in_context(
    verbose_contexts: Option<&[u64]>,
    hash: u64,
    has_operator_data: bool,
) -> bool {
    if let Some(contexts) = verbose_contexts {
        return contexts.contains(&hash);
    }
    if has_operator_data {
        return false;
    }
    true
}

/// Group node: stack-limit check produces a warning and default outputs.
pub fn group_node_should_run(stack_limit_reached: bool) -> bool {
    !stack_limit_reached
}

/// Logical OR over Maybe inputs: true as soon as any input is true; false
/// only when all inputs are known false; otherwise request missing inputs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LogicalOrResult {
    True,
    False,
    RequestInputs,
}

pub fn logical_or(inputs: &[Option<bool>]) -> LogicalOrResult {
    let mut unavailable = false;
    for input in inputs {
        match input {
            Some(true) => return LogicalOrResult::True,
            Some(false) => {}
            None => unavailable = true,
        }
    }
    if unavailable {
        LogicalOrResult::RequestInputs
    } else {
        LogicalOrResult::False
    }
}

pub const LOGICAL_OR_DEBUG_NAME: &str = "Logical Or";
pub const SWITCH_USAGE_DEBUG_NAME: &str = "Switch Socket Usage";
pub const ENABLE_OUTPUT_USAGE_DEBUG_NAME: &str = "Enable Output Socket Usage";
pub const INDEX_SWITCH_USAGE_DEBUG_NAME: &str = "Index Switch Socket Usage";

/// Switch usage: field condition uses both branches; single condition picks one.
/// Returns (false_used, true_used).
pub fn switch_socket_usage(condition_is_field: bool, condition: bool) -> (bool, bool) {
    if condition_is_field {
        (true, true)
    } else if condition {
        (false, true)
    } else {
        (true, false)
    }
}

pub fn enable_output_usage(enable_is_single: bool, enable: bool) -> bool {
    // Non-single (field) enable conservatively marks the output used.
    !enable_is_single || enable
}

/// Index switch usage: field index uses all; single index uses the clamped
/// selection only.
pub fn index_switch_usage(count: usize, index_is_field: bool, index: i32) -> Vec<bool> {
    if index_is_field {
        return vec![true; count];
    }
    let mut used = vec![false; count];
    if count > 0 {
        let selected = index.clamp(0, count as i32 - 1) as usize;
        used[selected] = true;
    }
    used
}

pub const EXTRACT_REFERENCES_DEBUG_NAME: &str = "Extract References";
pub const JOIN_REFERENCE_SETS_DEBUG_NAME: &str = "Join Reference Sets";

/// Reference set: anonymous attribute names extracted from a value.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ReferenceSet {
    pub names: Option<Vec<String>>,
}

/// Extract references only when used and the value is present; only
/// anonymous attribute names are collected.
pub fn extract_references(
    use_input: bool,
    value_present: bool,
    attribute_names: &[String],
    is_anonymous: impl Fn(&str) -> bool,
) -> Option<ReferenceSet> {
    if !use_input || !value_present {
        return None;
    }
    let names: Vec<String> = attribute_names
        .iter()
        .filter(|n| is_anonymous(n))
        .cloned()
        .collect();
    Some(ReferenceSet { names: if names.is_empty() { None } else { Some(names) } })
}

/// Join reference sets: input layout is (Use, Set) pairs; a missing used set
/// blocks output; zero sets -> empty, one set passes through, many merge.
pub fn join_reference_sets(sets: &[Option<ReferenceSet>], use_flags: &[bool]) -> Option<ReferenceSet> {
    let mut used: Vec<&ReferenceSet> = Vec::new();
    for (i, set) in sets.iter().enumerate() {
        if use_flags.get(i).copied().unwrap_or(false) {
            match set {
                Some(s) => used.push(s),
                None => return None,
            }
        }
    }
    match used.len() {
        0 => Some(ReferenceSet::default()),
        1 => Some(used[0].clone()),
        _ => {
            let mut names: Vec<String> = Vec::new();
            for set in used {
                if let Some(set_names) = &set.names {
                    for name in set_names {
                        if !names.contains(name) {
                            names.push(name.clone());
                        }
                    }
                }
            }
            Some(ReferenceSet { names: if names.is_empty() { None } else { Some(names) } })
        }
    }
}

pub fn join_reference_set_use_input(i: usize) -> usize {
    2 * i
}
pub fn join_reference_set_set_input(i: usize) -> usize {
    2 * i + 1
}

pub const SIMULATION_ZONE_DEBUG_NAME: &str = "Simulation Zone";

/// Zone wrapper layout indices.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ZoneWrapperIndices {
    pub inputs_main: Vec<usize>,
    pub inputs_border_links: Vec<usize>,
    pub inputs_output_usages: Vec<usize>,
    pub inputs_reference_sets: Vec<usize>,
    pub outputs_main: Vec<usize>,
    pub outputs_input_usages: Vec<usize>,
    pub outputs_border_link_usages: Vec<usize>,
}

/// Inputs: main, border links, output usages (Maybe), reference sets.
/// Outputs: main, input usages, border-link usages.
pub fn initialize_zone_wrapper(
    main_input_names: &[String],
    border_link_names: &[String],
    num_output_usages: usize,
    reference_set_names: &[String],
    main_output_names: &[String],
    num_input_usages: usize,
) -> (Vec<LfInput>, Vec<LfOutput>, ZoneWrapperIndices) {
    let mut inputs: Vec<LfInput> = Vec::new();
    let mut outputs: Vec<LfOutput> = Vec::new();
    let mut indices = ZoneWrapperIndices::default();
    for name in main_input_names {
        indices.inputs_main.push(inputs.len());
        inputs.push(LfInput { name: name.clone(), usage: ValueUsage::Maybe });
    }
    for name in border_link_names {
        indices.inputs_border_links.push(inputs.len());
        inputs.push(LfInput { name: name.clone(), usage: ValueUsage::Maybe });
    }
    for _ in 0..num_output_usages {
        indices.inputs_output_usages.push(inputs.len());
        inputs.push(LfInput { name: "Usage".into(), usage: ValueUsage::Maybe });
    }
    for name in reference_set_names {
        indices.inputs_reference_sets.push(inputs.len());
        inputs.push(LfInput { name: name.clone(), usage: ValueUsage::Maybe });
    }
    for name in main_output_names {
        indices.outputs_main.push(outputs.len());
        outputs.push(LfOutput { name: name.clone() });
    }
    for _ in 0..num_input_usages {
        indices.outputs_input_usages.push(outputs.len());
        outputs.push(LfOutput { name: "Usage".into() });
    }
    for _ in border_link_names {
        indices.outputs_border_link_usages.push(outputs.len());
        outputs.push(LfOutput { name: "Border Link Usage".into() });
    }
    (inputs, outputs, indices)
}

pub fn zone_wrapper_usage_name(socket_name: &str) -> String {
    format!("Usage: {socket_name}")
}

/// Zone sockets ignored in the wrapper: unavailable and extend sockets.
pub fn ignore_zone_bsocket(available: bool, is_extend: bool) -> bool {
    !available || is_extend
}

/// Logger: enabled by verbose flag; thread debug message format.
pub fn logger_enabled(verbose_log: bool) -> bool {
    verbose_log
}
pub fn thread_debug_message(thread_id: u64) -> String {
    format!("Thread: {thread_id}")
}

/// Side-effect provider: empty without side-effect tracking.
pub fn side_effect_nodes(has_side_effect_nodes: bool, nodes: &[usize]) -> Vec<usize> {
    if has_side_effect_nodes {
        nodes.to_vec()
    } else {
        Vec::new()
    }
}

/// Zones are built deepest-first.
pub fn zone_build_order(depths: &[usize]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..depths.len()).collect();
    order.sort_by_key(|&i| std::cmp::Reverse(depths[i]));
    order
}

/// Graph-build eligibility checks (any failure -> no graph).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GraphEligibility {
    pub has_link_cycle: bool,
    pub is_geometry_tree: bool,
    pub zones_present: bool,
    pub all_zones_have_input_output: bool,
    pub original_missing: bool,
    pub interface_sockets_have_defaults: bool,
}

pub fn can_build_lazy_function_graph(e: GraphEligibility) -> bool {
    !e.has_link_cycle
        && e.is_geometry_tree
        && e.zones_present
        && e.all_zones_have_input_output
        && !e.original_missing
        && e.interface_sockets_have_defaults
}

/// Multi-function warning reporting goes to shader warnings or node warnings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WarningSink {
    ShaderWarnings,
    NodeWarnings,
    Dropped,
}

pub fn report_from_multi_function(
    has_shader_user_data: bool,
    has_tree_logger: bool,
) -> WarningSink {
    if has_shader_user_data {
        WarningSink::ShaderWarnings
    } else if has_tree_logger {
        WarningSink::NodeWarnings
    } else {
        WarningSink::Dropped
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sock(name: &str, available: bool, has_default: bool, index: usize) -> SocketInfo {
        SocketInfo { name: name.into(), available, has_default_value: has_default, index_in_tree: index }
    }
    #[test]
    fn interface_skips_unavailable_and_defaultless() {
        let inputs = vec![sock("A", true, true, 0), sock("B", false, true, 1), sock("C", true, false, 2)];
        let outputs = vec![sock("Out", true, true, 3)];
        let (ins, outs, map) = lazy_function_interface_from_node(&inputs, &outputs, 4);
        assert_eq!(ins.len(), 1);
        assert_eq!(outs.len(), 1);
        assert_eq!(map, vec![0, -1, -1, 0]);
        assert_eq!(ins[0].usage, ValueUsage::Used);
    }
    #[test]
    fn dispatch_and_conversion() {
        assert_eq!(
            multi_function_path(&[ValueKind::Field, ValueKind::List]),
            MultiFunctionPath::List
        );
        assert_eq!(
            multi_function_path(&[ValueKind::List, ValueKind::VolumeGrid]),
            MultiFunctionPath::VolumeGrid
        );
        assert_eq!(build_implicit_conversion(true, true, true, false), ConversionFunction::Reroute);
        assert_eq!(build_implicit_conversion(false, true, false, true), ConversionFunction::None);
    }
    #[test]
    fn usage_helpers() {
        assert_eq!(logical_or(&[Some(false), None]), LogicalOrResult::RequestInputs);
        assert_eq!(logical_or(&[Some(false), Some(false)]), LogicalOrResult::False);
        assert_eq!(logical_or(&[None, Some(true)]), LogicalOrResult::True);
        assert_eq!(switch_socket_usage(true, false), (true, true));
        assert_eq!(index_switch_usage(3, false, 9), vec![false, false, true]);
        assert!(enable_output_usage(false, false));
    }
    #[test]
    fn zone_wrapper_layout() {
        let (inputs, outputs, indices) = initialize_zone_wrapper(
            &["Geometry".into()],
            &["Border".into()],
            1,
            &[],
            &["Geometry".into()],
            1,
        );
        assert_eq!(inputs.len(), 3);
        assert_eq!(outputs.len(), 3);
        assert_eq!(indices.inputs_output_usages, vec![2]);
        assert_eq!(outputs[2].name, "Border Link Usage");
        assert_eq!(zone_wrapper_usage_name("Value"), "Usage: Value");
    }
    #[test]
    fn reference_sets_and_eligibility() {
        let joined = join_reference_sets(
            &[
                Some(ReferenceSet { names: Some(vec!["a".into()]) }),
                Some(ReferenceSet { names: Some(vec!["a".into(), "b".into()]) }),
            ],
            &[true, true],
        )
        .unwrap();
        assert_eq!(joined.names, Some(vec!["a".to_string(), "b".to_string()]));
        assert!(join_reference_sets(&[None], &[true]).is_none());
        assert!(can_build_lazy_function_graph(GraphEligibility {
            has_link_cycle: false,
            is_geometry_tree: true,
            zones_present: true,
            all_zones_have_input_output: true,
            original_missing: false,
            interface_sockets_have_defaults: true,
        }));
        assert_eq!(zone_build_order(&[0, 2, 1]), vec![1, 2, 0]);
        assert!(should_log_verbose_in_context(None, 1, false));
        assert!(!should_log_verbose_in_context(None, 1, true));
    }
}
