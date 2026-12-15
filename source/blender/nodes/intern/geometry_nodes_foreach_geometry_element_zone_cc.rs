//! Rust port of `source/blender/nodes/intern/geometry_nodes_foreach_geometry_element_zone.cc`
//! (upstream 7d892b4e). For-each-geometry-element zone: component discovery,
//! per-element body unrolling, index/input wiring, and the reduce step
//! (main items written back as attributes, generation items joined).
//! Geometry/attribute data are stand-ins; index arithmetic mirrors upstream.

pub const ORIGINAL_PATH: &str =
    "source/blender/nodes/intern/geometry_nodes_foreach_geometry_element_zone.cc";
pub const ORIGINAL_LINES: u32 = 1278;
pub const STATUS: &str =
    "written-partial: real geometry extraction/joining, attribute storage and lazy-function executor omitted (stand-in models)";

pub const DEBUG_NAME: &str = "Foreach Geometry Element";
pub const EMPTY_DOMAIN_WARNING: &str = "Input geometry has no elements in the iteration domain.";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AttrDomain {
    Point,
    Edge,
    Face,
    Corner,
    Curve,
    Instance,
    Layer,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ComponentType {
    Mesh,
    PointCloud,
    Curve,
    Instances,
    GreasePencil,
    Volume,
    Edit,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ForeachElementComponentId {
    pub component_type: ComponentType,
    pub domain: AttrDomain,
    pub layer_index: Option<usize>,
}

/// Grease-pencil field context is per-layer for point/curve domains.
pub fn uses_grease_pencil_layer_context(id: ForeachElementComponentId) -> bool {
    id.component_type == ComponentType::GreasePencil
        && matches!(id.domain, AttrDomain::Point | AttrDomain::Curve)
}

#[derive(Clone, Debug, PartialEq)]
pub struct ComponentInfo {
    pub component_type: ComponentType,
    pub domain_size: usize,
    /// Grease pencil: (layer index, drawing present, curves empty) per layer.
    pub grease_pencil_layers: Vec<(usize, bool, bool)>,
}

/// Discover components to iterate: grease pencil expands to non-empty layers
/// (point/curve domains); others need a non-zero domain size.
pub fn prepare_component_ids(
    components: &[ComponentInfo],
    domain: AttrDomain,
) -> Vec<ForeachElementComponentId> {
    let mut ids = Vec::new();
    for component in components {
        if component.component_type == ComponentType::GreasePencil
            && matches!(domain, AttrDomain::Point | AttrDomain::Curve)
        {
            for &(layer_i, drawing_present, curves_empty) in &component.grease_pencil_layers {
                if drawing_present && !curves_empty {
                    ids.push(ForeachElementComponentId {
                        component_type: component.component_type,
                        domain,
                        layer_index: Some(layer_i),
                    });
                }
            }
        } else if component.domain_size > 0 {
            ids.push(ForeachElementComponentId {
                component_type: component.component_type,
                domain,
                layer_index: None,
            });
        }
    }
    ids
}

/// Whether element geometries can be extracted for a component/domain.
pub fn can_extract_element_geometry(id: ForeachElementComponentId) -> bool {
    match id.component_type {
        ComponentType::Mesh | ComponentType::Curve | ComponentType::GreasePencil => true,
        ComponentType::PointCloud => id.domain == AttrDomain::Point,
        ComponentType::Instances => id.domain == AttrDomain::Instance,
        _ => false,
    }
}

/// Attribute propagation target domain for generated geometry.
pub fn get_foreach_attribute_propagation_target_domain(
    component_type: ComponentType,
) -> Option<AttrDomain> {
    match component_type {
        ComponentType::Mesh | ComponentType::PointCloud => Some(AttrDomain::Point),
        ComponentType::Curve => Some(AttrDomain::Curve),
        ComponentType::Instances => Some(AttrDomain::Instance),
        ComponentType::GreasePencil => Some(AttrDomain::Layer),
        _ => None,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IndexRange {
    pub start: usize,
    pub size: usize,
}

impl IndexRange {
    pub fn from_begin_size(start: usize, size: usize) -> Self {
        Self { start, size }
    }
    pub fn get(&self, i: usize) -> usize {
        self.start + i
    }
    pub fn contains(&self, i: usize) -> bool {
        i >= self.start && i < self.start + self.size
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ItemIndices {
    pub lf_outer: IndexRange,
    pub lf_inner: IndexRange,
    pub bsocket_outer: IndexRange,
    pub bsocket_inner: IndexRange,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ZoneItemIndices {
    pub inputs: ItemIndices,
    pub main: ItemIndices,
    pub generation: ItemIndices,
}

/// Socket index layout. Corner domain has no element-geometry inner socket,
/// shifting inner input indices by one.
pub fn zone_item_indices(
    domain: AttrDomain,
    input_items_num: usize,
    main_items_num: usize,
    generation_items_num: usize,
) -> ZoneItemIndices {
    let inputs = ItemIndices {
        lf_outer: IndexRange::from_begin_size(2, input_items_num),
        lf_inner: IndexRange::from_begin_size(
            if domain == AttrDomain::Corner { 1 } else { 2 },
            input_items_num,
        ),
        bsocket_outer: IndexRange::from_begin_size(2, input_items_num),
        bsocket_inner: IndexRange::from_begin_size(
            if domain == AttrDomain::Corner { 1 } else { 2 },
            input_items_num,
        ),
    };
    let main = ItemIndices {
        lf_outer: IndexRange::from_begin_size(1, main_items_num),
        lf_inner: IndexRange::from_begin_size(0, main_items_num),
        bsocket_outer: IndexRange::from_begin_size(1, main_items_num),
        bsocket_inner: IndexRange::from_begin_size(0, main_items_num),
    };
    let generation = ItemIndices {
        lf_outer: IndexRange::from_begin_size(1 + main_items_num, generation_items_num),
        lf_inner: IndexRange::from_begin_size(main_items_num, generation_items_num),
        bsocket_outer: IndexRange::from_begin_size(2 + main_items_num, generation_items_num),
        bsocket_inner: IndexRange::from_begin_size(1 + main_items_num, generation_items_num),
    };
    ZoneItemIndices { inputs, main, generation }
}

/// Element-geometry inner socket is available except in the corner domain.
pub fn element_geometry_socket_available(domain: AttrDomain) -> bool {
    domain != AttrDomain::Corner
}

#[derive(Clone, Debug, PartialEq)]
pub struct ForeachElementComponent {
    pub id: ForeachElementComponentId,
    pub domain_size: usize,
    /// Selected element indices (selection mask), in order.
    pub selected: Vec<usize>,
    pub body_nodes_range: IndexRange,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ForeachEvalStorage {
    pub components: Vec<ForeachElementComponent>,
    pub total_iterations_num: usize,
    pub main_geometry_empty: bool,
}

/// Assign body-node ranges: bodies are laid out component by component,
/// one per selected element.
pub fn assign_body_ranges(
    components: &mut [ForeachElementComponent],
) -> usize {
    let mut offset = 0;
    for component in components.iter_mut() {
        component.body_nodes_range =
            IndexRange::from_begin_size(offset, component.selected.len());
        offset += component.selected.len();
    }
    offset
}

pub fn empty_domain_warning(storage: &ForeachEvalStorage) -> Option<&'static str> {
    if storage.total_iterations_num == 0 && !storage.main_geometry_empty {
        Some(EMPTY_DOMAIN_WARNING)
    } else {
        None
    }
}

/// Side-effect provider: in-range iteration indices only.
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

/// Reduce function signature layout: per body, main outputs then generation
/// outputs; then zone outputs (geometry, main fields, generation fields).
pub fn reduce_input_index(body: usize, item: usize, main_items: usize, generation_items: usize) -> usize {
    body * (main_items + generation_items) + item
}

/// Main-item reduce: values for selected elements come from body outputs,
/// unselected elements keep the input attribute value (or default).
pub fn reduce_main_item<T: Clone>(
    domain_size: usize,
    selected: &[usize],
    body_values: &[T],
    input_values: Option<&[T]>,
    default: T,
) -> Vec<T> {
    let mut out: Vec<T> = (0..domain_size)
        .map(|i| {
            input_values
                .and_then(|v| v.get(i).cloned())
                .unwrap_or_else(|| default.clone())
        })
        .collect();
    for (pos, &element) in selected.iter().enumerate() {
        if element < domain_size {
            if let Some(v) = body_values.get(pos) {
                out[element] = v.clone();
            }
        }
    }
    out
}

/// Generation items are grouped by geometry item: leading non-geometry items
/// before the first geometry item are invalid (defaulted). Returns the index
/// of the first valid (geometry) item, or `items.len()` if none.
pub fn handle_invalid_generation_items(
    is_geometry: &[bool],
    output_was_set: &[bool],
) -> (usize, Vec<usize>) {
    let mut defaulted = Vec::new();
    for (i, &geo) in is_geometry.iter().enumerate() {
        if geo {
            return (i, defaulted);
        }
        if !output_was_set.get(i).copied().unwrap_or(false) {
            defaulted.push(i);
        }
    }
    (is_geometry.len(), defaulted)
}

/// Split generation items into (geometry item, following field items) groups.
pub fn generation_item_groups(is_geometry: &[bool], first_valid: usize) -> Vec<(usize, IndexRange)> {
    let mut groups = Vec::new();
    let mut previous = first_valid;
    for i in (first_valid + 1)..is_geometry.len() {
        if is_geometry[i] {
            groups.push((
                previous,
                IndexRange::from_begin_size(previous + 1, i - previous - 1),
            ));
            previous = i;
        }
    }
    if first_valid < is_geometry.len() {
        groups.push((
            previous,
            IndexRange::from_begin_size(
                previous + 1,
                is_geometry.len().saturating_sub(previous + 1),
            ),
        ));
    }
    groups
}

/// Lazyness: a generation group is only evaluated when its geometry output
/// is used and not already set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ValueUsage {
    Used,
    Maybe,
    Unused,
}

pub fn generation_group_should_evaluate(output_was_set: bool, usage: ValueUsage) -> bool {
    !output_was_set && usage != ValueUsage::Unused
}

/// Attribute propagation filter for generated geometry: skip string
/// attributes, filtered-out names, builtin mismatches and existing names.
pub fn should_propagate_attribute(
    is_string: bool,
    filter_allows_skip: bool,
    src_is_builtin: bool,
    dst_is_builtin: bool,
    dst_contains: bool,
) -> bool {
    if is_string || filter_allows_skip {
        return false;
    }
    if src_is_builtin && !dst_is_builtin {
        return false;
    }
    !dst_contains
}

/// Direct semantic execution over stand-in elements: run `body` for each
/// selected element of each component, collecting outputs in body order.
pub fn execute_foreach<T, F: FnMut(usize, &ForeachElementComponentId, usize) -> T>(
    components: &[ForeachElementComponent],
    mut body: F,
) -> Vec<T> {
    let mut out = Vec::new();
    let mut body_i = 0;
    for component in components {
        for &element in &component.selected {
            out.push(body(body_i, &component.id, element));
            body_i += 1;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn component_discovery() {
        let components = vec![
            ComponentInfo { component_type: ComponentType::Mesh, domain_size: 8, grease_pencil_layers: vec![] },
            ComponentInfo { component_type: ComponentType::PointCloud, domain_size: 0, grease_pencil_layers: vec![] },
            ComponentInfo {
                component_type: ComponentType::GreasePencil,
                domain_size: 0,
                grease_pencil_layers: vec![(0, true, false), (1, true, true), (2, false, false)],
            },
        ];
        let ids = prepare_component_ids(&components, AttrDomain::Point);
        assert_eq!(ids.len(), 2);
        assert_eq!(ids[1].layer_index, Some(0));
        assert!(uses_grease_pencil_layer_context(ids[1]));
    }
    #[test]
    fn indices_corner_shift() {
        let idx = zone_item_indices(AttrDomain::Corner, 2, 1, 3);
        assert_eq!(idx.inputs.lf_inner.start, 1);
        assert_eq!(idx.generation.lf_outer.start, 2);
        assert_eq!(idx.generation.bsocket_outer.start, 3);
        let idx = zone_item_indices(AttrDomain::Face, 2, 1, 3);
        assert_eq!(idx.inputs.lf_inner.start, 2);
        assert!(!element_geometry_socket_available(AttrDomain::Corner));
    }
    #[test]
    fn reduce_and_groups() {
        let out = reduce_main_item(4, &[1, 3], &[10, 30], Some(&[0, 0, 2, 0]), -1);
        assert_eq!(out, vec![0, 10, 2, 30]);
        let (first, defaulted) =
            handle_invalid_generation_items(&[false, true, false, true], &[false, false, false, false]);
        assert_eq!(first, 1);
        assert_eq!(defaulted, vec![0]);
        let groups = generation_item_groups(&[false, true, false, true, false], 1);
        assert_eq!(groups.len(), 2);
        assert_eq!(groups[0], (1, IndexRange::from_begin_size(2, 1)));
        assert_eq!(groups[1], (3, IndexRange::from_begin_size(4, 1)));
        assert!(!generation_group_should_evaluate(false, ValueUsage::Unused));
        assert!(generation_group_should_evaluate(false, ValueUsage::Maybe));
    }
    #[test]
    fn propagation_domains() {
        assert_eq!(
            get_foreach_attribute_propagation_target_domain(ComponentType::Curve),
            Some(AttrDomain::Curve)
        );
        assert_eq!(get_foreach_attribute_propagation_target_domain(ComponentType::Volume), None);
        assert!(!should_propagate_attribute(true, false, false, false, false));
        assert!(should_propagate_attribute(false, false, false, false, false));
    }
}
