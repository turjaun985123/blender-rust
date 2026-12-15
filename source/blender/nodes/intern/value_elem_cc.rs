//! Rust port of `source/blender/nodes/intern/value_elem.cc`: element-variant lookup/conversion between socket types.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/intern/value_elem.cc";
pub const ORIGINAL_LINES: u32 = 104;
pub const STATUS: &str = "written";

use std::collections::HashMap;

/// Socket datatypes relevant here (values verified against DNA_node_types.h).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum SocketDatatype {
    Float = 0, Vector = 1, Rgba = 2, Shader = 3, Boolean = 4,
    Int = 6, String = 7, Rotation = 14, Matrix = 16,
}

/// Which components of a value are known to vary. `all` mirrors the upstream
/// "every element is affected" state; the default is "nothing varies".
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FloatElem { pub all: bool }
impl FloatElem { pub fn all() -> Self { Self { all: true } } }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IntElem { pub all: bool }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BoolElem { pub all: bool }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VectorElem { pub components: [bool; 3] }
impl VectorElem {
    pub fn all() -> Self { Self { components: [true; 3] } }
    pub fn any(&self) -> bool { self.components.iter().any(|c| *c) }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RotationElem {
    pub euler: VectorElem, pub axis: VectorElem, pub angle: FloatElem,
}
impl RotationElem { pub fn any(&self) -> bool { self.euler.any() || self.axis.any() || self.angle.all } }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MatrixElem {
    pub translation: VectorElem, pub rotation: RotationElem, pub scale: VectorElem,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Elem {
    Float(FloatElem), Int(IntElem), Bool(BoolElem),
    Vector(VectorElem), Rotation(RotationElem), Matrix(MatrixElem),
}

/// Wrapper mirroring the upstream variant plus its "is set" truthiness.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ElemVariant { pub elem: Elem }
impl ElemVariant {
    pub fn is_set(&self) -> bool {
        match &self.elem {
            Elem::Float(e) => e.all, Elem::Int(e) => e.all, Elem::Bool(e) => e.all,
            Elem::Vector(e) => e.any(), Elem::Rotation(e) => e.any(),
            Elem::Matrix(e) => e.translation.any() || e.rotation.any() || e.scale.any(),
        }
    }
    pub fn set_all(&mut self) {
        match &mut self.elem {
            Elem::Float(e) => e.all = true, Elem::Int(e) => e.all = true,
            Elem::Bool(e) => e.all = true,
            Elem::Vector(e) => *e = VectorElem::all(),
            Elem::Rotation(e) => { e.euler = VectorElem::all(); e.axis = VectorElem::all(); e.angle = FloatElem::all(); }
            Elem::Matrix(e) => { e.translation = VectorElem::all(); e.scale = VectorElem::all();
                e.rotation.euler = VectorElem::all(); e.rotation.axis = VectorElem::all();
                e.rotation.angle = FloatElem::all(); }
        }
    }
}

pub fn get_elem_variant_for_socket_type(socket_type: SocketDatatype) -> Option<ElemVariant> {
    let elem = match socket_type {
        SocketDatatype::Float => Elem::Float(FloatElem::default()),
        SocketDatatype::Int => Elem::Int(IntElem::default()),
        SocketDatatype::Boolean => Elem::Bool(BoolElem::default()),
        SocketDatatype::Vector => Elem::Vector(VectorElem::default()),
        SocketDatatype::Rotation => Elem::Rotation(RotationElem::default()),
        SocketDatatype::Matrix => Elem::Matrix(MatrixElem::default()),
        _ => return None,
    };
    Some(ElemVariant { elem })
}

/// Convert an element descriptor when a socket changes type. Scalar types
/// (int/float/bool) convert among themselves, preserving only "is set";
/// matrix/rotation/vector convert through their shared components.
pub fn convert_socket_elem(old_type: SocketDatatype, new_type: SocketDatatype,
                           old_elem: &ElemVariant) -> Option<ElemVariant> {
    if old_type == new_type { return Some(*old_elem); }
    let scalar = |t: SocketDatatype| matches!(t,
        SocketDatatype::Int | SocketDatatype::Float | SocketDatatype::Boolean);
    if scalar(old_type) && scalar(new_type) {
        let mut new_elem = get_elem_variant_for_socket_type(new_type)?;
        if old_elem.is_set() { new_elem.set_all(); }
        return Some(new_elem);
    }
    match (old_type, &old_elem.elem) {
        (SocketDatatype::Matrix, Elem::Matrix(m)) => {
            if new_type == SocketDatatype::Rotation {
                return Some(ElemVariant { elem: Elem::Rotation(m.rotation) });
            }
        }
        (SocketDatatype::Rotation, Elem::Rotation(r)) => {
            if new_type == SocketDatatype::Matrix {
                return Some(ElemVariant { elem: Elem::Matrix(MatrixElem {
                    rotation: *r, ..MatrixElem::default() }) });
            }
            if new_type == SocketDatatype::Vector {
                return Some(ElemVariant { elem: Elem::Vector(r.euler) });
            }
        }
        (SocketDatatype::Vector, Elem::Vector(v)) => {
            if new_type == SocketDatatype::Rotation {
                let mut rotation = RotationElem { euler: *v, ..RotationElem::default() };
                if rotation.any() {
                    rotation.angle = FloatElem::all();
                    rotation.axis = VectorElem::all();
                }
                return Some(ElemVariant { elem: Elem::Rotation(rotation) });
            }
        }
        _ => {}
    }
    None
}

/// Stand-in node/socket records keyed by identifier for the eval params.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NodeRecord { pub name: String }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SocketElem { pub socket_identifier: String, pub elem: ElemVariant }

/// Forward element evaluation: read input elems, record output elems.
pub struct ElemEvalParams<'a> {
    pub node: &'a NodeRecord,
    elem_by_socket: &'a HashMap<String, ElemVariant>,
    pub output_elems: &'a mut Vec<SocketElem>,
}
impl<'a> ElemEvalParams<'a> {
    pub fn new(node: &'a NodeRecord, elem_by_socket: &'a HashMap<String, ElemVariant>,
               output_elems: &'a mut Vec<SocketElem>) -> Self {
        Self { node, elem_by_socket, output_elems }
    }
    pub fn get_input_elem(&self, identifier: &str) -> Option<ElemVariant> {
        self.elem_by_socket.get(identifier).copied()
    }
    pub fn set_output_elem(&mut self, identifier: &str, elem: ElemVariant) {
        self.output_elems.push(SocketElem { socket_identifier: identifier.to_string(), elem });
    }
}
/// Inverse element evaluation: read output elems, record input elems.
pub struct InverseElemEvalParams<'a> {
    pub node: &'a NodeRecord,
    elem_by_socket: &'a HashMap<String, ElemVariant>,
    pub input_elems: &'a mut Vec<SocketElem>,
}
impl<'a> InverseElemEvalParams<'a> {
    pub fn new(node: &'a NodeRecord, elem_by_socket: &'a HashMap<String, ElemVariant>,
               input_elems: &'a mut Vec<SocketElem>) -> Self {
        Self { node, elem_by_socket, input_elems }
    }
    pub fn get_output_elem(&self, identifier: &str) -> Option<ElemVariant> {
        self.elem_by_socket.get(identifier).copied()
    }
    pub fn set_input_elem(&mut self, identifier: &str, elem: ElemVariant) {
        self.input_elems.push(SocketElem { socket_identifier: identifier.to_string(), elem });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn conversions() {
        let set_float = ElemVariant { elem: Elem::Float(FloatElem::all()) };
        let as_int = convert_socket_elem(SocketDatatype::Float, SocketDatatype::Int, &set_float).unwrap();
        assert!(as_int.is_set());
        let vec = ElemVariant { elem: Elem::Vector(VectorElem { components: [true, false, false] }) };
        let rot = convert_socket_elem(SocketDatatype::Vector, SocketDatatype::Rotation, &vec).unwrap();
        match rot.elem { Elem::Rotation(r) => { assert!(r.angle.all); assert!(r.axis.any()); } _ => panic!() }
        assert!(convert_socket_elem(SocketDatatype::Float, SocketDatatype::Vector, &set_float).is_none());
        assert!(get_elem_variant_for_socket_type(SocketDatatype::Shader).is_none());
    }
}
