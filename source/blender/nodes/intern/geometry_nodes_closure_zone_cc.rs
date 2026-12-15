//! Rust port of `source/blender/nodes/intern/geometry_nodes_closure_zone.cc`
//! (upstream 7d892b4e). Closure zone (captures border links, builds the
//! closure graph) and evaluate-closure node (name-based input/output
//! mapping, implicit conversion or default fallback, compatibility
//! warnings, recursion guard, pass-through when no closure). Graph and
//! values are stand-ins; mapping/warning logic mirrors upstream.

pub const ORIGINAL_PATH: &str =
    "source/blender/nodes/intern/geometry_nodes_closure_zone.cc";
pub const ORIGINAL_LINES: u32 = 911;
pub const STATUS: &str =
    "written-partial: real lazy-function graph executor, reference sets and compute contexts omitted (mapping-model stand-ins)";

pub const CLOSURE_ZONE_DEBUG_NAME: &str = "Closure Zone";
pub const CLOSURE_GRAPH_NAME: &str = "Closure Graph";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SignatureItem {
    pub key: String,
    pub socket_type: i32,
    pub type_label: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ClosureSignature {
    pub inputs: Vec<SignatureItem>,
    pub outputs: Vec<SignatureItem>,
}

impl ClosureSignature {
    pub fn find_input_index(&self, key: &str) -> Option<usize> {
        self.inputs.iter().position(|i| i.key == key)
    }
    pub fn find_output_index(&self, key: &str) -> Option<usize> {
        self.outputs.iter().position(|i| i.key == key)
    }
}

/// Side-effect provider rule: the wrapper body node is a side-effect node
/// only when side effects are requested and the closure context has some.
pub fn wrapper_has_side_effects(
    side_effects_requested: bool,
    closure_side_effect_count: usize,
) -> bool {
    side_effects_requested && closure_side_effect_count > 0
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GraphLink {
    GraphInputToBody { graph_input: usize, body_input: usize },
    BodyToGraphOutput { body_output: usize, graph_output: usize },
    BodyInputUsageToGraphOutput { body_output: usize, graph_output: usize },
    GraphInputToBodyOutputUsage { graph_input: usize, body_input: usize },
    ReferenceSetToBody { graph_input: usize, body_input: usize },
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ClosureZonePlan {
    pub debug_name: &'static str,
    pub graph_name: &'static str,
    pub signature: ClosureSignature,
    pub links: Vec<GraphLink>,
    pub graph_input_names: Vec<String>,
    pub graph_output_names: Vec<String>,
    /// All border links are captured: every border usage output is true.
    pub border_link_usages: Vec<bool>,
    pub captured_border_links: usize,
    pub default_input_count: usize,
}

/// Build the closure-zone graph plan. Reference sets of closure-output
/// data owned by the output node become graph inputs; the rest are
/// captured. `output_data_reference_sets` lists their socket indices.
pub fn build_closure_zone_plan(
    input_items: &[SignatureItem],
    output_items: &[SignatureItem],
    border_link_count: usize,
    captured_reference_sets: usize,
    output_data_reference_sets: &[usize],
) -> ClosureZonePlan {
    let mut plan = ClosureZonePlan {
        debug_name: CLOSURE_ZONE_DEBUG_NAME,
        graph_name: CLOSURE_GRAPH_NAME,
        signature: ClosureSignature {
            inputs: input_items.to_vec(),
            outputs: output_items.to_vec(),
        },
        border_link_usages: vec![true; border_link_count],
        captured_border_links: border_link_count,
        default_input_count: input_items.len(),
        ..Default::default()
    };
    for (i, item) in input_items.iter().enumerate() {
        let graph_input = plan.graph_input_names.len();
        plan.graph_input_names.push(item.key.clone());
        plan.links.push(GraphLink::GraphInputToBody { graph_input, body_input: i });
        let graph_output = plan.graph_output_names.len();
        plan.graph_output_names.push(format!("Usage: {}", item.key));
        plan.links.push(GraphLink::BodyInputUsageToGraphOutput {
            body_output: i,
            graph_output,
        });
    }
    for (i, item) in output_items.iter().enumerate() {
        let graph_output = plan.graph_output_names.len();
        plan.graph_output_names.push(item.key.clone());
        plan.links.push(GraphLink::BodyToGraphOutput { body_output: i, graph_output });
        let graph_input = plan.graph_input_names.len();
        plan.graph_input_names.push(format!("Usage: {}", item.key));
        plan.links.push(GraphLink::GraphInputToBodyOutputUsage {
            graph_input,
            body_input: i,
        });
    }
    for &socket_index in output_data_reference_sets {
        let graph_input = plan.graph_input_names.len();
        plan.graph_input_names.push(format!("Reference Set: {socket_index}"));
        plan.links.push(GraphLink::ReferenceSetToBody {
            graph_input,
            body_input: socket_index,
        });
    }
    let _ = captured_reference_sets;
    plan
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WarningType {
    Info,
    Warning,
    Error,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NodeWarning {
    pub node_id: i32,
    pub warning_type: WarningType,
    pub message: String,
}

/// Triangle separator used in conversion messages upstream (U+25B8).
pub const CONVERSION_ARROW: char = '\u{25b8}';

/// Compatibility warnings for evaluating `signature` through a node with
/// the given input/output items. `validate_link(from, to)` decides
/// whether a conversion exists.
pub fn closure_compatibility_warnings(
    node_id: i32,
    signature: &ClosureSignature,
    node_inputs: &[SignatureItem],
    node_outputs: &[SignatureItem],
    validate_link: &dyn Fn(i32, i32) -> bool,
) -> Vec<NodeWarning> {
    let mut warnings = Vec::new();
    for item in node_inputs {
        match signature.find_input_index(&item.key) {
            Some(i) => {
                let closure_item = &signature.inputs[i];
                if !validate_link(item.socket_type, closure_item.socket_type) {
                    warnings.push(NodeWarning {
                        node_id,
                        warning_type: WarningType::Error,
                        message: format!(
                            "Conversion not supported when evaluating closure: Input \"{}\" ({} {} {})",
                            item.key, item.type_label, CONVERSION_ARROW, closure_item.type_label
                        ),
                    });
                } else if item.socket_type != closure_item.socket_type {
                    warnings.push(NodeWarning {
                        node_id,
                        warning_type: WarningType::Info,
                        message: format!(
                            "Implicit type conversion when evaluating closure: Input \"{}\" ({} {} {})",
                            item.key, item.type_label, CONVERSION_ARROW, closure_item.type_label
                        ),
                    });
                }
            }
            None => warnings.push(NodeWarning {
                node_id,
                warning_type: WarningType::Error,
                message: format!("Closure does not have input: \"{}\"", item.key),
            }),
        }
    }
    for item in node_outputs {
        match signature.find_output_index(&item.key) {
            Some(i) => {
                let closure_item = &signature.outputs[i];
                if !validate_link(closure_item.socket_type, item.socket_type) {
                    warnings.push(NodeWarning {
                        node_id,
                        warning_type: WarningType::Error,
                        message: format!(
                            "Conversion not supported when evaluating closure: Output \"{}\" ({} {} {})",
                            item.key, closure_item.type_label, CONVERSION_ARROW, item.type_label
                        ),
                    });
                } else if item.socket_type != closure_item.socket_type {
                    warnings.push(NodeWarning {
                        node_id,
                        warning_type: WarningType::Info,
                        message: format!(
                            "Implicit type conversion when evaluating closure: Output \"{}\" ({} {} {})",
                            item.key, closure_item.type_label, CONVERSION_ARROW, item.type_label
                        ),
                    });
                }
            }
            None => warnings.push(NodeWarning {
                node_id,
                warning_type: WarningType::Error,
                message: format!("Closure does not have output: \"{}\"", item.key),
            }),
        }
    }
    warnings
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputMapping {
    /// Feed node input i (converted if needed) into closure input.
    FromNode { node_input: usize, needs_conversion: bool },
    /// Missing/incompatible: closure default value, usage false.
    Default,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OutputMapping {
    ToNode { node_output: usize, needs_conversion: bool },
    /// Not produced by the closure: node output gets its default.
    Default,
}

/// Name-based mapping between evaluate-node items and closure signature.
pub fn map_evaluate_inputs(
    signature: &ClosureSignature,
    node_inputs: &[SignatureItem],
    validate_link: &dyn Fn(i32, i32) -> bool,
) -> Vec<InputMapping> {
    signature
        .inputs
        .iter()
        .map(|closure_item| {
            match node_inputs.iter().position(|i| i.key == closure_item.key) {
                Some(node_input)
                    if validate_link(
                        node_inputs[node_input].socket_type,
                        closure_item.socket_type,
                    ) =>
                {
                    InputMapping::FromNode {
                        node_input,
                        needs_conversion: node_inputs[node_input].socket_type
                            != closure_item.socket_type,
                    }
                }
                _ => InputMapping::Default,
            }
        })
        .collect()
}

pub fn map_evaluate_outputs(
    signature: &ClosureSignature,
    node_outputs: &[SignatureItem],
    validate_link: &dyn Fn(i32, i32) -> bool,
) -> Vec<OutputMapping> {
    node_outputs
        .iter()
        .enumerate()
        .map(|(node_output, item)| match signature.find_output_index(&item.key) {
            Some(i)
                if validate_link(signature.outputs[i].socket_type, item.socket_type) =>
            {
                OutputMapping::ToNode {
                    node_output,
                    needs_conversion: signature.outputs[i].socket_type != item.socket_type,
                }
            }
            _ => OutputMapping::Default,
        })
        .collect()
}

/// Eager evaluation over f64 stand-in values: mapped inputs (converted
/// by identity here) or closure defaults go in; mapped outputs or node
/// defaults come out. Input usages: closure socket always used, node
/// inputs used only when actually fed through.
pub fn evaluate_closure_eagerly(
    signature: &ClosureSignature,
    node_inputs: &[SignatureItem],
    node_outputs: &[SignatureItem],
    input_values: &[f64],
    closure_defaults: &[f64],
    node_output_defaults: &[f64],
    validate_link: &dyn Fn(i32, i32) -> bool,
    run: &dyn Fn(&[f64]) -> Vec<f64>,
) -> (Vec<f64>, Vec<bool>) {
    let input_map = map_evaluate_inputs(signature, node_inputs, validate_link);
    let closure_inputs: Vec<f64> = input_map
        .iter()
        .enumerate()
        .map(|(i, mapping)| match mapping {
            InputMapping::FromNode { node_input, .. } => {
                input_values.get(*node_input).copied().unwrap_or(0.0)
            }
            InputMapping::Default => closure_defaults.get(i).copied().unwrap_or(0.0),
        })
        .collect();
    let closure_outputs = run(&closure_inputs);
    let output_map = map_evaluate_outputs(signature, node_outputs, validate_link);
    let outputs: Vec<f64> = node_outputs
        .iter()
        .enumerate()
        .map(|(node_output, item)| match output_map[node_output] {
            OutputMapping::ToNode { .. } => signature
                .find_output_index(&item.key)
                .and_then(|i| closure_outputs.get(i).copied())
                .unwrap_or(0.0),
            OutputMapping::Default => {
                node_output_defaults.get(node_output).copied().unwrap_or(0.0)
            }
        })
        .collect();
    let mut input_usages = vec![true]; // The closure socket itself.
    for item in node_inputs {
        let used = input_map.iter().any(|mapping| {
            matches!(mapping, InputMapping::FromNode { node_input, .. }
                if node_inputs[*node_input].key == item.key)
        });
        input_usages.push(used);
    }
    (outputs, input_usages)
}

/// Default outputs when there is no closure or the call is recursive:
/// node defaults out, all input usages false.
pub fn default_evaluate_outputs(
    node_output_defaults: &[f64],
    node_input_count: usize,
) -> (Vec<f64>, Vec<bool>) {
    (node_output_defaults.to_vec(), vec![false; node_input_count + 1])
}

/// Pass-through graph (no closure linked): internally linked inputs feed
/// outputs directly where types validate, else defaults; usages false.
pub fn pass_through_outputs(
    internally_linked: &[Option<usize>],
    input_values: &[f64],
    node_output_defaults: &[f64],
    convertible: &[bool],
) -> (Vec<f64>, Vec<bool>) {
    let outputs = internally_linked
        .iter()
        .enumerate()
        .map(|(i, linked)| match linked {
            Some(input) if convertible.get(i).copied().unwrap_or(false) => {
                input_values.get(*input).copied().unwrap_or(0.0)
            }
            _ => node_output_defaults.get(i).copied().unwrap_or(0.0),
        })
        .collect();
    (outputs, vec![false; internally_linked.len()])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(key: &str, socket_type: i32) -> SignatureItem {
        SignatureItem { key: key.into(), socket_type, type_label: format!("T{socket_type}") }
    }

    #[test]
    fn zone_plan_captures_border_links() {
        let plan = build_closure_zone_plan(
            &[item("Value", 0)],
            &[item("Result", 0)],
            2,
            0,
            &[],
        );
        assert_eq!(plan.debug_name, "Closure Zone");
        assert_eq!(plan.border_link_usages, vec![true, true]);
        assert!(plan.graph_output_names.contains(&"Usage: Value".to_string()));
        assert!(plan.graph_input_names.contains(&"Usage: Result".to_string()));
    }

    #[test]
    fn warnings_for_missing_and_conversion() {
        let signature = ClosureSignature {
            inputs: vec![item("Value", 0)],
            outputs: vec![item("Result", 0)],
        };
        let warnings = closure_compatibility_warnings(
            7,
            &signature,
            &[item("Value", 6), item("Extra", 0)],
            &[item("Result", 0), item("Missing", 0)],
            &|from, to| from == to || (from == 6 && to == 0),
        );
        assert_eq!(warnings.len(), 3);
        assert_eq!(warnings[0].warning_type, WarningType::Info);
        assert!(warnings[1].message.contains("does not have input"));
        assert!(warnings[2].message.contains("does not have output"));
    }

    #[test]
    fn eager_evaluation_mapping() {
        let signature = ClosureSignature {
            inputs: vec![item("Value", 0)],
            outputs: vec![item("Result", 0)],
        };
        let (outputs, usages) = evaluate_closure_eagerly(
            &signature,
            &[item("Value", 0)],
            &[item("Result", 0), item("Other", 0)],
            &[2.0],
            &[0.0],
            &[0.0, 9.0],
            &|a, b| a == b,
            &|inputs| vec![inputs[0] * 3.0],
        );
        assert_eq!(outputs, vec![6.0, 9.0]);
        assert_eq!(usages, vec![true, true]);
    }

    #[test]
    fn side_effect_rule() {
        assert!(wrapper_has_side_effects(true, 1));
        assert!(!wrapper_has_side_effects(true, 0));
        assert!(!wrapper_has_side_effects(false, 3));
    }
}
