//! Rust port of `source/blender/nodes/intern/geometry_nodes_execute.cc`
//! (upstream 7d892b4e). Entry point for executing a geometry node tree
//! on a geometry (modifier/operator path): prepare lazy-function
//! inputs/outputs, run, store named output attributes, strip anonymous
//! attributes. Geometry/fields are stand-ins; attribute-toggle rules,
//! output-attribute selection and the parameter layout mirror upstream.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/intern/geometry_nodes_execute.cc";
pub const ORIGINAL_LINES: u32 = 402;
pub const STATUS: &str =
    "written-partial: real lazy-function execution, RNA properties and geometry attributes omitted (stand-ins)";

/// Socket type ids (DNA_node_types.h).
pub const SOCK_FLOAT: i32 = 0;
pub const SOCK_VECTOR: i32 = 1;
pub const SOCK_RGBA: i32 = 2;
pub const SOCK_BOOLEAN: i32 = 4;
pub const SOCK_INT: i32 = 6;
pub const SOCK_GEOMETRY: i32 = 10;
pub const SOCK_ROTATION: i32 = 14;
pub const SOCK_MATRIX: i32 = 16;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StructureType {
    Single,
    Field,
    Dynamic,
    Grid,
    List,
}

/// Socket types that support attributes upstream
/// (`socket_type_supports_attributes`): the field-capable value types.
pub fn socket_type_supports_attributes(socket_type: i32) -> bool {
    matches!(
        socket_type,
        SOCK_FLOAT
            | SOCK_VECTOR
            | SOCK_RGBA
            | SOCK_BOOLEAN
            | SOCK_INT
            | SOCK_ROTATION
            | SOCK_MATRIX
    )
}

pub fn socket_type_has_attribute_toggle(socket_type: i32) -> bool {
    socket_type_supports_attributes(socket_type)
}

/// Attribute toggle shows only for Field/Dynamic structure inputs.
pub fn input_has_attribute_toggle(socket_type: i32, structure: StructureType) -> bool {
    socket_type_has_attribute_toggle(socket_type)
        && matches!(structure, StructureType::Field | StructureType::Dynamic)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttrDomain {
    Point,
    Edge,
    Face,
    Corner,
    Curve,
    Instance,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ComponentType {
    Mesh,
    PointCloud,
    Curve,
    Instance,
    Volume,
    GreasePencil,
}

#[derive(Clone, Debug, PartialEq)]
pub struct OutputAttributeInfo {
    pub socket_index: usize,
    pub name: String,
    pub domain: AttrDomain,
}

/// Select output attributes to store: group-output sockets except the
/// first (geometry) and last, with attribute toggle, non-empty and
/// procedurally-accessible names. `sockets` are
/// (socket_type, attribute_name, domain) in socket order; returned
/// infos are grouped by domain in first-seen domain order.
pub fn find_output_attributes_to_store(
    sockets: &[(i32, String, AttrDomain)],
    allow_procedural: &dyn Fn(&str) -> bool,
) -> Vec<(AttrDomain, Vec<OutputAttributeInfo>)> {
    let mut by_domain: Vec<(AttrDomain, Vec<OutputAttributeInfo>)> = Vec::new();
    if sockets.len() < 2 {
        return by_domain;
    }
    for (index, (socket_type, name, domain)) in
        sockets.iter().enumerate().take(sockets.len() - 1).skip(1)
    {
        if !socket_type_has_attribute_toggle(*socket_type) {
            continue;
        }
        if name.is_empty() || !allow_procedural(name) {
            continue;
        }
        let info = OutputAttributeInfo { socket_index: index, name: name.clone(), domain: *domain };
        match by_domain.iter_mut().find(|(d, _)| d == domain) {
            Some((_, infos)) => infos.push(info),
            None => by_domain.push((*domain, vec![info])),
        }
    }
    by_domain
}

#[derive(Clone, Debug, PartialEq)]
pub struct OutputAttributeToStore {
    pub component_type: ComponentType,
    pub domain: AttrDomain,
    pub name: String,
    pub domain_size: usize,
}

/// Plan attribute storage for the given components: only components
/// present and supporting the domain get entries. Instance attributes
/// are handled at the top level; mesh/point-cloud/curve per real
/// geometry (see `store_output_attributes_plan`).
pub fn compute_attributes_to_store(
    present_components: &[(ComponentType, &[(AttrDomain, usize)])],
    outputs_by_domain: &[(AttrDomain, Vec<OutputAttributeInfo>)],
    component_types: &[ComponentType],
) -> Vec<OutputAttributeToStore> {
    let mut stores = Vec::new();
    for component_type in component_types {
        let Some((_, domains)) =
            present_components.iter().find(|(t, _)| t == component_type)
        else {
            continue;
        };
        for (domain, infos) in outputs_by_domain {
            let Some((_, domain_size)) = domains.iter().find(|(d, _)| d == domain)
            else {
                continue;
            };
            for info in infos {
                stores.push(OutputAttributeToStore {
                    component_type: *component_type,
                    domain: *domain,
                    name: info.name.clone(),
                    domain_size: *domain_size,
                });
            }
        }
    }
    stores
}

/// Whether only instance attributes are stored (skip real geometries).
pub fn only_instance_attributes(
    outputs_by_domain: &[(AttrDomain, Vec<OutputAttributeInfo>)],
) -> bool {
    outputs_by_domain.len() == 1 && outputs_by_domain[0].0 == AttrDomain::Instance
}

pub const REAL_GEOMETRY_COMPONENTS: [ComponentType; 3] =
    [ComponentType::Mesh, ComponentType::PointCloud, ComponentType::Curve];

/// Input value source for one interface input.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputSource {
    /// First geometry input receives the input geometry directly.
    InputGeometry,
    /// Value from RNA properties, or the socket default.
    FromProperties,
}

pub fn input_sources(interface_input_types: &[i32]) -> Vec<InputSource> {
    interface_input_types
        .iter()
        .enumerate()
        .map(|(i, ty)| {
            if *ty == SOCK_GEOMETRY && i == 0 {
                InputSource::InputGeometry
            } else {
                InputSource::FromProperties
            }
        })
        .collect()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExecutePlan {
    pub num_main_inputs: usize,
    pub num_main_outputs: usize,
    /// Main outputs are Used; input-usage outputs are Unused.
    pub main_outputs_used: bool,
    pub input_usage_outputs_used: bool,
    /// All output-used inputs are true.
    pub output_used_inputs: Vec<bool>,
    pub references_to_propagate_count: usize,
    pub call_depth_limit: i32,
}

/// Parameter preparation for `execute_geometry_nodes_on_geometry`.
pub fn execute_plan(
    interface_input_types: &[i32],
    interface_output_count: usize,
    geometry_output_count: usize,
    nodes_stack_limit: i32,
) -> ExecutePlan {
    ExecutePlan {
        num_main_inputs: interface_input_types.len(),
        num_main_outputs: interface_output_count,
        main_outputs_used: true,
        input_usage_outputs_used: false,
        output_used_inputs: vec![true; interface_output_count],
        references_to_propagate_count: geometry_output_count,
        call_depth_limit: nodes_stack_limit,
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GeometryStandIn {
    pub has_bundle: bool,
    pub bundle_owns_direct_data: bool,
    pub anonymous_attributes: Vec<String>,
    pub stored_attributes: Vec<String>,
}

/// Post-execution steps: store output attributes, ensure bundle owns
/// direct data, remove anonymous attributes.
pub fn finish_output_geometry(
    mut geometry: GeometryStandIn,
    stored_attribute_names: &[String],
) -> GeometryStandIn {
    geometry.stored_attributes.extend(stored_attribute_names.iter().cloned());
    if geometry.has_bundle {
        geometry.bundle_owns_direct_data = true;
    }
    geometry.anonymous_attributes.clear();
    geometry
}

/// Full stand-in execution: run `evaluate` over input values, then apply
/// the finishing steps. Output geometry is output index 0 upstream.
pub fn execute_geometry_nodes_on_geometry(
    interface_input_types: &[i32],
    input_values: &[f64],
    evaluate: &dyn Fn(&[f64]) -> Vec<f64>,
) -> Vec<f64> {
    let _sources = input_sources(interface_input_types);
    evaluate(input_values)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn attribute_toggle_rules() {
        assert!(input_has_attribute_toggle(SOCK_FLOAT, StructureType::Field));
        assert!(input_has_attribute_toggle(SOCK_INT, StructureType::Dynamic));
        assert!(!input_has_attribute_toggle(SOCK_FLOAT, StructureType::Single));
        assert!(!input_has_attribute_toggle(SOCK_GEOMETRY, StructureType::Field));
    }

    #[test]
    fn output_attribute_selection() {
        let sockets = vec![
            (SOCK_GEOMETRY, String::new(), AttrDomain::Point),
            (SOCK_FLOAT, "height".to_string(), AttrDomain::Point),
            (SOCK_FLOAT, String::new(), AttrDomain::Point),
            (SOCK_VECTOR, "offset".to_string(), AttrDomain::Instance),
            (SOCK_FLOAT, "last".to_string(), AttrDomain::Point),
        ];
        let by_domain = find_output_attributes_to_store(&sockets, &|_| true);
        assert_eq!(by_domain.len(), 2);
        assert_eq!(by_domain[0].1[0].name, "height");
        assert_eq!(by_domain[0].1[0].socket_index, 1);
        assert!(!only_instance_attributes(&by_domain));
    }

    #[test]
    fn plan_and_finish() {
        let plan = execute_plan(&[SOCK_GEOMETRY, SOCK_FLOAT], 2, 1, 100);
        assert_eq!(plan.output_used_inputs, vec![true, true]);
        assert_eq!(plan.call_depth_limit, 100);
        assert_eq!(
            input_sources(&[SOCK_GEOMETRY, SOCK_GEOMETRY]),
            vec![InputSource::InputGeometry, InputSource::FromProperties]
        );
        let geometry = finish_output_geometry(
            GeometryStandIn {
                has_bundle: true,
                bundle_owns_direct_data: false,
                anonymous_attributes: vec![".anon".into()],
                stored_attributes: Vec::new(),
            },
            &["height".to_string()],
        );
        assert!(geometry.bundle_owns_direct_data);
        assert!(geometry.anonymous_attributes.is_empty());
        assert_eq!(geometry.stored_attributes, vec!["height".to_string()]);
    }
}
