//! Recursive visiting of everything nested inside a socket value:
//! geometry components and their attributes, instances, grease-pencil
//! layers, bundles, closures, fields and lists.
//!
//! Two passes mirror upstream: a read-only `check_recursive` that
//! reports whether anything needs editing (so shared data is only
//! copied when necessary), and `edit_recursive` that applies the
//! edit callbacks, descending only into branches the check approved
//! for geometry sets.

use std::collections::BTreeMap;

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/node_socket_value_iter.cc";
pub const ORIGINAL_LINES: usize = 445;
pub const STATUS: &str = "written-partial: real GeometrySet/component/attribute storage, instance reference conversion to geometry sets, and closure/field internals are modelled with local types instead of the geometry and nodes subsystems";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ComponentType {
    Mesh,
    PointCloud,
    Instance,
    Volume,
    Curve,
    Edit,
    GreasePencil,
}

/// Attribute storage of one component: name -> domain/type tag.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AttributeAccessor {
    pub attributes: BTreeMap<String, String>,
}
impl AttributeAccessor {
    pub fn add(&mut self, name: impl Into<String>, tag: impl Into<String>) {
        self.attributes.insert(name.into(), tag.into());
    }
    pub fn contains(&self, name: &str) -> bool {
        self.attributes.contains_key(name)
    }
    pub fn names(&self) -> Vec<&str> {
        self.attributes.keys().map(String::as_str).collect()
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GreasePencilLayer {
    pub name: String,
    /// Attributes of the evaluated drawing's strokes, if any.
    pub stroke_attributes: Option<AttributeAccessor>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum InstanceReference {
    GeometrySet(Box<GeometrySet>),
    /// Object/collection reference; converting it to a geometry set is
    /// represented by the precomputed `as_geometry` snapshot.
    Other { as_geometry: Option<Box<GeometrySet>> },
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GeometryComponent {
    pub component_type: ComponentType,
    pub attributes: Option<AttributeAccessor>,
    pub instance_references: Vec<InstanceReference>,
    pub grease_pencil_layers: Vec<GreasePencilLayer>,
}
impl Default for ComponentType {
    fn default() -> Self {
        ComponentType::Mesh
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GeometrySet {
    pub components: Vec<GeometryComponent>,
    pub bundle: Option<Box<Bundle>>,
}
impl GeometrySet {
    pub fn from_mesh(attributes: AttributeAccessor) -> Self {
        Self {
            components: vec![GeometryComponent {
                component_type: ComponentType::Mesh,
                attributes: Some(attributes),
                ..Default::default()
            }],
            bundle: None,
        }
    }
    pub fn has(&self, component_type: ComponentType) -> bool {
        self.components.iter().any(|c| c.component_type == component_type)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Bundle {
    pub items: BTreeMap<String, SocketValue>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Closure {
    pub captured_values: Vec<SocketValue>,
    pub default_input_values: Vec<SocketValue>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ListElement {
    SocketValue(SocketValue),
    Geometry(GeometrySet),
    Bundle(Option<Bundle>),
    Closure(Option<Closure>),
    Other,
}

/// The subset of socket-value shapes the visitor descends into.
#[derive(Clone, Debug, PartialEq)]
pub enum SocketValue {
    SingleGeometry(GeometrySet),
    SingleBundle(Option<Box<Bundle>>),
    SingleClosure(Option<Box<Closure>>),
    Field { depends_on_input: bool, tag: String },
    List(Option<Vec<ListElement>>),
    Other,
}
impl Default for SocketValue {
    fn default() -> Self {
        SocketValue::Other
    }
}

/// Visitor callbacks. `check_*` returning true means "this branch
/// needs editing"; edit callbacks then mutate in place.
pub struct VisitParams<'a> {
    pub check_attribute_accessor: Option<&'a dyn Fn(&AttributeAccessor) -> bool>,
    pub edit_attribute_accessor: Option<&'a dyn Fn(&mut AttributeAccessor)>,
    pub check_field: Option<&'a dyn Fn(&str, bool) -> bool>,
    pub edit_field: Option<&'a dyn Fn(&mut String, &mut bool)>,
    /// Also descend into closures (they cannot be edited, only checked).
    pub check_non_editable: bool,
    /// Skip instance references that are not geometry sets.
    pub ignore_non_geometry_instances: bool,
}
impl Default for VisitParams<'_> {
    fn default() -> Self {
        Self {
            check_attribute_accessor: None,
            edit_attribute_accessor: None,
            check_field: None,
            edit_field: None,
            check_non_editable: false,
            ignore_non_geometry_instances: false,
        }
    }
}
impl VisitParams<'_> {
    /// Helper mirroring upstream: keep checking and report `found`.
    pub fn continue_check(found: bool) -> bool {
        found
    }
}

struct RecursiveVisitor<'a> {
    params: &'a VisitParams<'a>,
}

impl RecursiveVisitor<'_> {
    fn check_socket_value(&self, value: &SocketValue) -> bool {
        match value {
            SocketValue::SingleGeometry(geometry) => self.check_geometry_set(geometry),
            SocketValue::SingleBundle(Some(bundle)) => self.check_bundle(bundle),
            SocketValue::SingleBundle(None) => false,
            SocketValue::SingleClosure(closure) => {
                if self.params.check_non_editable {
                    if let Some(closure) = closure {
                        return self.check_closure(closure);
                    }
                }
                false
            }
            SocketValue::Field { depends_on_input, tag } => self
                .params
                .check_field
                .is_some_and(|check| check(tag, *depends_on_input)),
            SocketValue::List(Some(elements)) => self.check_list(elements),
            SocketValue::List(None) | SocketValue::Other => false,
        }
    }

    fn edit_socket_value(&self, value: &mut SocketValue) {
        match value {
            SocketValue::SingleGeometry(geometry) => self.edit_geometry_set(geometry),
            SocketValue::SingleBundle(Some(bundle)) => self.edit_bundle(bundle),
            SocketValue::SingleClosure(_) => {} // closures cannot be edited
            SocketValue::Field { depends_on_input, tag } => {
                if let Some(edit) = self.params.edit_field {
                    edit(tag, depends_on_input);
                }
            }
            SocketValue::List(Some(elements)) => self.edit_list(elements),
            SocketValue::SingleBundle(None) | SocketValue::List(None) | SocketValue::Other => {}
        }
    }

    fn check_geometry_set(&self, geometry: &GeometrySet) -> bool {
        // Fixed component order, as upstream.
        for component_type in [
            ComponentType::Mesh,
            ComponentType::PointCloud,
            ComponentType::Instance,
            ComponentType::Volume,
            ComponentType::Curve,
            ComponentType::Edit,
            ComponentType::GreasePencil,
        ] {
            for component in geometry.components.iter().filter(|c| c.component_type == component_type)
            {
                if self.check_component(component) {
                    return true;
                }
            }
        }
        if let Some(bundle) = &geometry.bundle {
            if self.check_bundle(bundle) {
                return true;
            }
        }
        false
    }

    fn edit_geometry_set(&self, geometry: &mut GeometrySet) {
        if let Some(bundle) = &geometry.bundle {
            if self.check_bundle(bundle) {
                if let Some(bundle) = &mut geometry.bundle {
                    self.edit_bundle(bundle);
                }
            }
        }
        for component in &mut geometry.components {
            if self.check_component(component) {
                self.edit_component(component);
            }
        }
    }

    fn check_component(&self, component: &GeometryComponent) -> bool {
        if let Some(attributes) = &component.attributes {
            if self.check_attributes(attributes) {
                return true;
            }
        }
        if component.component_type == ComponentType::Instance {
            for reference in &component.instance_references {
                if self.check_instance_reference(reference) {
                    return true;
                }
            }
        }
        if component.component_type == ComponentType::GreasePencil {
            for layer in &component.grease_pencil_layers {
                if let Some(attributes) = &layer.stroke_attributes {
                    if self.check_attributes(attributes) {
                        return true;
                    }
                }
            }
        }
        false
    }

    fn edit_component(&self, component: &mut GeometryComponent) {
        if let Some(attributes) = &mut component.attributes {
            self.edit_attributes(attributes);
        }
        if component.component_type == ComponentType::Instance {
            for reference in &mut component.instance_references {
                if let InstanceReference::GeometrySet(geometry) = reference {
                    self.edit_geometry_set(geometry);
                }
            }
        }
        if component.component_type == ComponentType::GreasePencil {
            for layer in &mut component.grease_pencil_layers {
                if let Some(attributes) = &mut layer.stroke_attributes {
                    self.edit_attributes(attributes);
                }
            }
        }
    }

    fn check_attributes(&self, attributes: &AttributeAccessor) -> bool {
        self.params.check_attribute_accessor.is_some_and(|check| check(attributes))
    }
    fn edit_attributes(&self, attributes: &mut AttributeAccessor) {
        if let Some(edit) = self.params.edit_attribute_accessor {
            edit(attributes);
        }
    }

    fn check_instance_reference(&self, reference: &InstanceReference) -> bool {
        match reference {
            InstanceReference::GeometrySet(geometry) => self.check_geometry_set(geometry),
            InstanceReference::Other { as_geometry } => {
                if self.params.ignore_non_geometry_instances {
                    return false;
                }
                as_geometry.as_ref().is_some_and(|g| self.check_geometry_set(g))
            }
        }
    }

    fn check_bundle(&self, bundle: &Bundle) -> bool {
        bundle.items.values().any(|value| self.check_socket_value(value))
    }
    fn edit_bundle(&self, bundle: &mut Bundle) {
        for value in bundle.items.values_mut() {
            self.edit_socket_value(value);
        }
    }

    fn check_closure(&self, closure: &Closure) -> bool {
        closure.captured_values.iter().any(|v| self.check_socket_value(v))
            || closure.default_input_values.iter().any(|v| self.check_socket_value(v))
    }

    fn check_list(&self, elements: &[ListElement]) -> bool {
        elements.iter().any(|element| match element {
            ListElement::SocketValue(value) => self.check_socket_value(value),
            ListElement::Geometry(geometry) => self.check_geometry_set(geometry),
            ListElement::Bundle(Some(bundle)) => self.check_bundle(bundle),
            ListElement::Bundle(None) => false,
            ListElement::Closure(Some(closure)) => self.check_closure(closure),
            ListElement::Closure(None) | ListElement::Other => false,
        })
    }

    fn edit_list(&self, elements: &mut [ListElement]) {
        for element in elements {
            match element {
                ListElement::SocketValue(value) => self.edit_socket_value(value),
                ListElement::Geometry(geometry) => self.edit_geometry_set(geometry),
                ListElement::Bundle(Some(bundle)) => self.edit_bundle(bundle),
                // Closures in lists are checked but never edited.
                ListElement::Bundle(None)
                | ListElement::Closure(_)
                | ListElement::Other => {}
            }
        }
    }
}

pub fn edit_recursive(value: &mut SocketValue, params: &VisitParams) {
    RecursiveVisitor { params }.edit_socket_value(value);
}
pub fn edit_recursive_geometry(value: &mut GeometrySet, params: &VisitParams) {
    RecursiveVisitor { params }.edit_geometry_set(value);
}
pub fn check_recursive(value: &SocketValue, params: &VisitParams) -> bool {
    RecursiveVisitor { params }.check_socket_value(value)
}
pub fn check_recursive_geometry(value: &GeometrySet, params: &VisitParams) -> bool {
    RecursiveVisitor { params }.check_geometry_set(value)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    fn mesh_with_position() -> GeometrySet {
        let mut attributes = AttributeAccessor::default();
        attributes.add("position", "float3");
        GeometrySet::from_mesh(attributes)
    }

    #[test]
    fn check_finds_attribute_names() {
        let names = RefCell::new(Vec::new());
        let check = |attributes: &AttributeAccessor| {
            names.borrow_mut().extend(attributes.names().iter().map(|s| s.to_string()));
            VisitParams::continue_check(true)
        };
        let params = VisitParams { check_attribute_accessor: Some(&check), ..Default::default() };
        assert!(check_recursive_geometry(&mesh_with_position(), &params));
        assert!(names.borrow().iter().any(|n| n == "position"));
    }

    #[test]
    fn edit_descends_bundle_list_instance_mesh() {
        let instance = GeometryComponent {
            component_type: ComponentType::Instance,
            instance_references: vec![InstanceReference::GeometrySet(Box::new(
                mesh_with_position(),
            ))],
            ..Default::default()
        };
        let geometry = GeometrySet { components: vec![instance], bundle: None };
        let mut bundle = Bundle::default();
        bundle.items.insert(
            "test".to_owned(),
            SocketValue::List(Some(vec![ListElement::Geometry(geometry)])),
        );
        let mut value = SocketValue::SingleBundle(Some(Box::new(bundle)));
        let check = |_: &AttributeAccessor| true;
        let edit = |attributes: &mut AttributeAccessor| {
            attributes.add("my attribute", "float");
        };
        let params = VisitParams {
            check_attribute_accessor: Some(&check),
            edit_attribute_accessor: Some(&edit),
            ..Default::default()
        };
        assert!(check_recursive(&value, &params));
        edit_recursive(&mut value, &params);
        // Walk back down and confirm the nested mesh gained the attribute.
        let SocketValue::SingleBundle(Some(bundle)) = &value else { panic!() };
        let SocketValue::List(Some(elements)) = &bundle.items["test"] else { panic!() };
        let ListElement::Geometry(geometry) = &elements[0] else { panic!() };
        let InstanceReference::GeometrySet(inner) =
            &geometry.components[0].instance_references[0]
        else {
            panic!()
        };
        assert!(inner.components[0].attributes.as_ref().unwrap().contains("my attribute"));
    }

    #[test]
    fn closure_only_checked_when_requested() {
        let closure = Closure {
            captured_values: vec![SocketValue::SingleGeometry(mesh_with_position())],
            default_input_values: vec![],
        };
        let value = SocketValue::SingleClosure(Some(Box::new(closure)));
        let check = |_: &AttributeAccessor| true;
        let params = VisitParams { check_attribute_accessor: Some(&check), ..Default::default() };
        assert!(!check_recursive(&value, &params));
        let params = VisitParams { check_non_editable: true, ..params };
        assert!(check_recursive(&value, &params));
    }
}
