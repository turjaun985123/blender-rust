//! Rust port of `source/blender/nodes/intern/geometry_nodes_repeat_zone.cc`
//! (upstream 7d892b4e). Repeat-zone lazy function: unrolls the body once per
//! iteration into a graph, chains main items, ORs border-link usages, and
//! provides per-iteration compute contexts / side-effect nodes. Graph model
//! is a stand-in; the wiring/index arithmetic mirrors upstream.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/intern/geometry_nodes_repeat_zone.cc";
pub const ORIGINAL_LINES: u32 = 433;
pub const STATUS: &str =
    "written-partial: real lazy-function graph executor and compute contexts omitted (wiring-model stand-ins)";

pub const DEBUG_NAME: &str = "Repeat Zone";
/// At/above this many iterations upstream sends a lazy-threading hint.
pub const LAZY_THREADING_HINT_ITERATIONS: i32 = 10;
/// Grain size for parallel index-value initialization upstream.
pub const INDEX_VALUES_GRAIN: i64 = 1024;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GraphLink {
    InputToBody { graph_input: usize, body: usize, body_input: usize },
    BodyToBody { from_body: usize, from_output: usize, to_body: usize, to_input: usize },
    BodyToOutput { body: usize, body_output: usize, graph_output: usize },
    InputToOutput { graph_input: usize, graph_output: usize },
    BorderUsageToOr { body: usize, border: usize, or_input: usize },
    OrToOutput { border: usize, graph_output: usize },
    ReferenceSetToBody { graph_input: usize, body: usize, body_input: usize },
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RepeatGraphPlan {
    pub iterations: i32,
    pub body_nodes: usize,
    pub or_nodes: usize,
    pub links: Vec<GraphLink>,
    /// Default value for each body node's index input (-1 when unused).
    pub index_defaults: Vec<i32>,
    /// Border-link usage outputs default to false when there are no iterations.
    pub border_usage_defaults: Vec<bool>,
    pub iterations_usage_default: bool,
    pub send_lazy_threading_hint: bool,
    pub inspection_index_out_of_range: bool,
}

/// Index layout of the zone wrapper (main inputs start after Iterations).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ZoneIndices {
    pub main_inputs_offset: usize, // 1 (iterations first)
    pub body_inputs_offset: usize, // 1 (index first)
    pub num_repeat_items: usize,
    pub num_border_links: usize,
    pub num_reference_sets: usize,
}

/// Build the unrolled graph plan. `main_input_graph_indices[i]` etc. are the
/// wrapper input/output positions for repeat item `i`; border/reference
/// positions likewise. Body socket positions follow upstream offsets:
/// body main inputs at `1 + i`, main outputs at `i`.
#[allow(clippy::too_many_arguments)]
pub fn build_repeat_graph_plan(
    iterations_input: i32,
    inspection_index: i32,
    use_index_values: bool,
    indices: ZoneIndices,
    main_input_graph_indices: &[usize],
    main_output_graph_indices: &[usize],
    input_usage_graph_indices: &[usize],
    output_usage_graph_indices: &[usize],
    border_input_graph_indices: &[usize],
    border_usage_graph_indices: &[usize],
    reference_set_graph_inputs: &[usize],
    body_border_input_indices: &[usize],
    body_border_usage_indices: &[usize],
    body_reference_input_indices: &[usize],
    body_input_usage_indices: &[usize],
    body_output_usage_indices: &[usize],
) -> RepeatGraphPlan {
    let iterations = iterations_input.max(0);
    let n = iterations as usize;
    let items = indices.num_repeat_items;
    let mut plan = RepeatGraphPlan {
        iterations,
        body_nodes: n,
        or_nodes: indices.num_border_links,
        send_lazy_threading_hint: iterations >= LAZY_THREADING_HINT_ITERATIONS,
        inspection_index_out_of_range: inspection_index > 0 && inspection_index >= iterations,
        iterations_usage_default: true,
        border_usage_defaults: vec![iterations == 0; indices.num_border_links]
            .into_iter()
            .map(|_| false)
            .collect(),
        ..Default::default()
    };
    if iterations > 0 {
        plan.border_usage_defaults.clear();
    }
    for iter in 0..n {
        plan.index_defaults.push(if use_index_values { iter as i32 } else { -1 });
        for (b, (&gi, &bi)) in border_input_graph_indices
            .iter()
            .zip(body_border_input_indices)
            .enumerate()
        {
            plan.links.push(GraphLink::InputToBody { graph_input: gi, body: iter, body_input: bi });
            plan.links.push(GraphLink::BorderUsageToOr {
                body: iter,
                border: b,
                or_input: iter,
            });
            let _ = body_border_usage_indices.get(b);
        }
        for (&gi, &bi) in reference_set_graph_inputs.iter().zip(body_reference_input_indices) {
            plan.links.push(GraphLink::ReferenceSetToBody {
                graph_input: gi,
                body: iter,
                body_input: bi,
            });
        }
    }
    // Chain bodies pairwise; intermediate output-usages default to true upstream.
    for iter in 0..n.saturating_sub(1) {
        for i in 0..items {
            plan.links.push(GraphLink::BodyToBody {
                from_body: iter,
                from_output: i,
                to_body: iter + 1,
                to_input: i + indices.body_inputs_offset,
            });
        }
    }
    for (b, &go) in border_usage_graph_indices.iter().enumerate() {
        plan.links.push(GraphLink::OrToOutput { border: b, graph_output: go });
    }
    if iterations > 0 {
        for i in 0..items {
            plan.links.push(GraphLink::InputToBody {
                graph_input: main_input_graph_indices[i],
                body: 0,
                body_input: i + indices.body_inputs_offset,
            });
            plan.links.push(GraphLink::BodyToOutput {
                body: 0,
                body_output: body_input_usage_indices[i + indices.body_inputs_offset],
                graph_output: input_usage_graph_indices[i + indices.main_inputs_offset],
            });
            plan.links.push(GraphLink::BodyToOutput {
                body: n - 1,
                body_output: i,
                graph_output: main_output_graph_indices[i],
            });
            plan.links.push(GraphLink::InputToBody {
                graph_input: output_usage_graph_indices[i],
                body: n - 1,
                body_input: body_output_usage_indices[i],
            });
        }
    } else {
        for i in 0..items {
            plan.links.push(GraphLink::InputToOutput {
                graph_input: main_input_graph_indices[i],
                graph_output: main_output_graph_indices[i],
            });
            plan.links.push(GraphLink::InputToOutput {
                graph_input: output_usage_graph_indices[i],
                graph_output: input_usage_graph_indices[i + indices.main_inputs_offset],
            });
        }
    }
    plan
}

/// Parameter index maps: graph params skip the iterations input (index 0)
/// and its usage output.
pub fn input_index_map(num_inputs: usize) -> Vec<i32> {
    (1..num_inputs as i32).collect()
}
pub fn output_index_map(num_outputs: usize, iterations_usage_index: usize) -> Vec<i32> {
    (0..num_outputs as i32)
        .filter(|&i| i as usize != iterations_usage_index)
        .collect()
}

/// Execute wrapper: body nodes run under a per-iteration compute context;
/// non-body nodes (index -1) run normally.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeExecution {
    Normal,
    InIteration { iteration: usize, verbose_log: bool },
}

pub fn plan_node_execution(
    body_index: Option<usize>,
    verbose_in_context: bool,
) -> NodeExecution {
    match body_index {
        None => NodeExecution::Normal,
        Some(iteration) => NodeExecution::InIteration { iteration, verbose_log: verbose_in_context },
    }
}

/// Side-effect provider: keep only in-range iteration indices.
pub fn nodes_with_side_effects(
    iterations_with_side_effects: Option<&[i32]>,
    body_nodes: usize,
) -> Vec<usize> {
    let Some(iterations) = iterations_with_side_effects else {
        return Vec::new();
    };
    iterations
        .iter()
        .filter(|&&i| i >= 0 && (i as usize) < body_nodes)
        .map(|&i| i as usize)
        .collect()
}

/// Direct semantic execution of a repeat zone over stand-in values:
/// apply `body(index, state)` `iterations` times (clamped at 0).
pub fn execute_repeat<T, F: FnMut(i32, T) -> T>(iterations: i32, initial: T, mut body: F) -> T {
    let mut state = initial;
    for i in 0..iterations.max(0) {
        state = body(i, state);
    }
    state
}

#[cfg(test)]
mod tests {
    use super::*;
    fn plan(iterations: i32) -> RepeatGraphPlan {
        build_repeat_graph_plan(
            iterations,
            0,
            true,
            ZoneIndices {
                main_inputs_offset: 1,
                body_inputs_offset: 1,
                num_repeat_items: 1,
                num_border_links: 1,
                num_reference_sets: 0,
            },
            &[1],
            &[0],
            &[0, 1],
            &[0],
            &[2],
            &[2],
            &[],
            &[2],
            &[1],
            &[],
            &[0, 1],
            &[0],
        )
    }
    #[test]
    fn unrolls_and_chains() {
        let p = plan(3);
        assert_eq!(p.body_nodes, 3);
        assert_eq!(p.index_defaults, vec![0, 1, 2]);
        assert_eq!(
            p.links.iter().filter(|l| matches!(l, GraphLink::BodyToBody { .. })).count(),
            2
        );
        assert!(!p.send_lazy_threading_hint);
        assert!(plan(10).send_lazy_threading_hint);
    }
    #[test]
    fn zero_iterations_passthrough() {
        let p = plan(0);
        assert_eq!(p.body_nodes, 0);
        assert!(p.links.iter().any(|l| matches!(l, GraphLink::InputToOutput { .. })));
        assert_eq!(p.border_usage_defaults, vec![false]);
        assert_eq!(execute_repeat(-2, 5, |_, s| s + 1), 5);
        assert_eq!(execute_repeat(3, 0, |i, s| s + i), 3);
    }
    #[test]
    fn maps_and_side_effects() {
        assert_eq!(input_index_map(4), vec![1, 2, 3]);
        assert_eq!(output_index_map(4, 1), vec![0, 2, 3]);
        assert_eq!(nodes_with_side_effects(Some(&[-1, 0, 5, 2]), 3), vec![0, 2]);
        assert_eq!(nodes_with_side_effects(None, 3), Vec::<usize>::new());
        assert_eq!(plan_node_execution(None, true), NodeExecution::Normal);
    }
    #[test]
    fn inspection_warning() {
        let p = build_repeat_graph_plan(
            2, 2, false,
            ZoneIndices { main_inputs_offset: 1, body_inputs_offset: 1, num_repeat_items: 0, num_border_links: 0, num_reference_sets: 0 },
            &[], &[], &[0], &[], &[], &[], &[], &[], &[], &[], &[0], &[],
        );
        assert!(p.inspection_index_out_of_range);
    }
}
