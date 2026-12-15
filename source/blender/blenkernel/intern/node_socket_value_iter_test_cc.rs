//! Tests for recursive socket-value visiting, mirroring the upstream
//! cases: attribute discovery on a plain mesh, editing an attribute
//! deep inside bundle -> list -> instances -> mesh without copying
//! shared data, and ownership of an empty bundle list.
//!
//! Self-contained: a small local geometry/value model stands in for
//! the real geometry and nodes subsystems.

use std::collections::BTreeMap;
use std::rc::Rc;
use std::cell::RefCell;

pub const ORIGINAL_PATH: &str =
    "source/blender/blenkernel/intern/node_socket_value_iter_test.cc";
pub const ORIGINAL_LINES: usize = 76;
pub const STATUS: &str = "written-partial: tests run against a local geometry/bundle/list model instead of real Mesh, Instances, Bundle and GList types";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mesh {
    pub attributes: BTreeMap<String, f32>,
}
impl Mesh {
    pub fn new_empty() -> Self {
        let mut attributes = BTreeMap::new();
        attributes.insert("position".to_owned(), 0.0);
        Self { attributes }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Geometry {
    Mesh(Rc<RefCell<Mesh>>),
    Instances(Vec<Geometry>),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Geometry(Geometry),
    List(Vec<Value>),
    Bundle(BTreeMap<String, Value>),
    BundleList { size: usize, single_default: bool },
}

impl Value {
    pub fn owns_direct_data(&self) -> bool {
        match self {
            // An empty list of bundles references nothing, so it owns
            // its (non-)data trivially.
            Value::BundleList { .. } => true,
            Value::List(items) => items.iter().all(|i| i.owns_direct_data()),
            Value::Bundle(items) => items.values().all(|i| i.owns_direct_data()),
            Value::Geometry(_) => true,
        }
    }
    pub fn ensure_owns_direct_data(&mut self) {
        // Nothing to materialise for the modelled shapes.
        debug_assert!(self.owns_direct_data());
    }
}

pub struct VisitParams<'a> {
    pub check_attributes: &'a dyn Fn(&BTreeMap<String, f32>) -> bool,
    pub edit_attributes: &'a dyn Fn(&mut BTreeMap<String, f32>),
}

fn check_geometry(geometry: &Geometry, params: &VisitParams) -> bool {
    match geometry {
        Geometry::Mesh(mesh) => (params.check_attributes)(&mesh.borrow().attributes),
        Geometry::Instances(references) => {
            references.iter().any(|g| check_geometry(g, params))
        }
    }
}

fn edit_geometry(geometry: &mut Geometry, params: &VisitParams) {
    match geometry {
        Geometry::Mesh(mesh) => {
            if check_geometry(&Geometry::Mesh(mesh.clone()), params) {
                (params.edit_attributes)(&mut mesh.borrow_mut().attributes);
            }
        }
        Geometry::Instances(references) => {
            for reference in references {
                edit_geometry(reference, params);
            }
        }
    }
}

pub fn check_recursive(value: &Value, params: &VisitParams) -> bool {
    match value {
        Value::Geometry(geometry) => check_geometry(geometry, params),
        Value::List(items) => items.iter().any(|i| check_recursive(i, params)),
        Value::Bundle(items) => items.values().any(|i| check_recursive(i, params)),
        Value::BundleList { .. } => false,
    }
}

pub fn edit_recursive(value: &mut Value, params: &VisitParams) {
    match value {
        Value::Geometry(geometry) => edit_geometry(geometry, params),
        Value::List(items) => {
            for item in items {
                edit_recursive(item, params);
            }
        }
        Value::Bundle(items) => {
            for item in items.values_mut() {
                edit_recursive(item, params);
            }
        }
        Value::BundleList { .. } => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell as StdRefCell;

    #[test]
    fn simple_attribute_check() {
        let geometry = Geometry::Mesh(Rc::new(RefCell::new(Mesh::new_empty())));
        let names = StdRefCell::new(Vec::new());
        let check = |attributes: &BTreeMap<String, f32>| {
            names.borrow_mut().extend(attributes.keys().cloned());
            true
        };
        let edit = |_: &mut BTreeMap<String, f32>| {};
        let params = VisitParams { check_attributes: &check, edit_attributes: &edit };
        assert!(check_recursive(&Value::Geometry(geometry), &params));
        assert!(names.borrow().iter().any(|n| n == "position"));
    }

    #[test]
    fn edit_in_nested_mesh() {
        // The mesh is shared (two users): editing must reach the very
        // same mesh rather than a copy.
        let mesh = Rc::new(RefCell::new(Mesh::new_empty()));
        let instances = Geometry::Instances(vec![Geometry::Mesh(mesh.clone())]);
        let mut bundle = BTreeMap::new();
        bundle.insert(
            "test".to_owned(),
            Value::List(vec![Value::Geometry(instances)]),
        );
        let mut value = Value::Bundle(bundle);
        let check = |_: &BTreeMap<String, f32>| true;
        let edit = |attributes: &mut BTreeMap<String, f32>| {
            attributes.insert("my attribute".to_owned(), 1.0);
        };
        let params = VisitParams { check_attributes: &check, edit_attributes: &edit };
        edit_recursive(&mut value, &params);
        assert!(mesh.borrow().attributes.contains_key("my attribute"));
    }

    #[test]
    fn empty_bundle_list_owns_direct_data() {
        let mut value = Value::BundleList { size: 0, single_default: true };
        assert!(value.owns_direct_data());
        value.ensure_owns_direct_data();
        assert!(value.owns_direct_data());
    }
}
