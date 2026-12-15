//! Mixing two geometries by a factor: attributes present in both are
//! blended element-wise (matched by `id` when both sides have ids,
//! otherwise by index), recursively through bundles and socket values.
pub const ORIGINAL_PATH: &str = "source/blender/geometry/intern/mix_geometries.cc";
pub const ORIGINAL_LINES: u32 = 337;
pub const STATUS: &str = "written-partial: socket values limited to float/vec3/geometry/bundle/list variants; sharing-info identity approximated by Rc pointer equality";
use std::collections::HashMap;
use std::rc::Rc;
pub type Vec3 = [f32; 3];
pub fn mix2<T: Mixable>(factor: f32, a: T, b: T) -> T { a.mix(b, factor) }
pub trait Mixable: Copy { fn mix(self, other: Self, factor: f32) -> Self; }
impl Mixable for f32 { fn mix(self, o: Self, f: f32) -> Self { self + (o-self)*f } }
impl Mixable for Vec3 { fn mix(self, o: Self, f: f32) -> Self {
    [self[0].mix(o[0],f), self[1].mix(o[1],f), self[2].mix(o[2],f)] } }
impl Mixable for i32 { fn mix(self, o: Self, f: f32) -> Self {
    (self as f32).mix(o as f32, f).round() as i32 } }
impl Mixable for bool { fn mix(self, o: Self, f: f32) -> Self { if f < 0.5 { self } else { o } } }

pub fn sharing_info_equal<T>(a: Option<&Rc<T>>, b: Option<&Rc<T>>) -> bool {
    match (a, b) { (Some(a), Some(b)) => Rc::ptr_eq(a, b), (None, None) => true, _ => false }
}
pub fn mix_with_indices<T: Mixable>(a: &mut [T], b: &[T], index_map: &[i32], factor: f32) {
    for (i, value) in a.iter_mut().enumerate() {
        let j = index_map[i];
        if j >= 0 { *value = mix2(factor, *value, b[j as usize]); }
    }
}
pub fn mix_multiple<T: Mixable>(a: &mut [T], b: &[T], factor: f32) {
    for (value, &other) in a.iter_mut().zip(b) { *value = mix2(factor, *value, other); }
}
/// For each element of A, index of the element of B with the same id (-1).
pub fn create_id_index_map(ids_a: &[i32], ids_b: &[i32]) -> Vec<i32> {
    let map: HashMap<i32,i32> = ids_b.iter().enumerate().map(|(i,&id)| (id, i as i32)).collect();
    ids_a.iter().map(|id| map.get(id).cloned().unwrap_or(-1)).collect()
}
#[derive(Clone, Default, Debug)]
pub struct AttributeSet {
    pub domain_size: usize,
    pub float_attrs: Vec<(String, Vec<f32>)>,
    pub vec3_attrs: Vec<(String, Vec<Vec3>)>,
    pub ids: Option<Vec<i32>>,
}
pub fn mix_attributes(a: &mut AttributeSet, b: &AttributeSet, factor: f32) {
    let index_map = match (&a.ids, &b.ids) {
        (Some(ids_a), Some(ids_b)) if ids_a.len() == a.domain_size && ids_b.len() == b.domain_size =>
            Some(create_id_index_map(ids_a, ids_b)),
        _ => None,
    };
    for (name, data_a) in &mut a.float_attrs {
        if let Some((_, data_b)) = b.float_attrs.iter().find(|(n,_)| n == name) {
            match &index_map {
                Some(map) => mix_with_indices(data_a, data_b, map, factor),
                None => mix_multiple(data_a, data_b, factor),
            }
        }
    }
    for (name, data_a) in &mut a.vec3_attrs {
        if let Some((_, data_b)) = b.vec3_attrs.iter().find(|(n,_)| n == name) {
            match &index_map {
                Some(map) => mix_with_indices(data_a, data_b, map, factor),
                None => mix_multiple(data_a, data_b, factor),
            }
        }
    }
    // Positions are just a vec3 attribute named "position" in this stand-in.
}
#[derive(Clone, Default, Debug)]
pub struct Geometry {
    pub mesh: Option<AttributeSet>,       // vertex domain (position attr inside)
    pub pointcloud: Option<AttributeSet>,
    pub curves: Option<AttributeSet>,     // point domain
    pub instances: Option<AttributeSet>,
    pub bundle: Bundle,
}
#[derive(Clone, Debug)]
pub enum SocketValue {
    Float(f32), Vec3(Vec3), Int(i32), Bool(bool),
    Geometry(Box<Geometry>), Bundle(Bundle),
    FloatList(Vec<f32>), Vec3List(Vec<Vec3>),
}
#[derive(Clone, Default, Debug)]
pub struct Bundle { pub items: Vec<(String, SocketValue)> }
impl Bundle {
    pub fn lookup(&self, name: &str) -> Option<&SocketValue> {
        self.items.iter().find(|(n,_)| n == name).map(|(_,v)| v) }
}
fn convert_to_type(value: &SocketValue, target: &SocketValue) -> Option<SocketValue> {
    match (value, target) {
        (SocketValue::Int(i), SocketValue::Float(_)) => Some(SocketValue::Float(*i as f32)),
        (SocketValue::Float(f), SocketValue::Int(_)) => Some(SocketValue::Int(f.round() as i32)),
        (SocketValue::Float(f), SocketValue::Vec3(_)) => Some(SocketValue::Vec3([*f,*f,*f])),
        (SocketValue::Vec3(v), SocketValue::Float(_)) => Some(SocketValue::Float(v[0])),
        _ => None,
    }
}
pub fn mix_socket_values_same_type(a: &mut SocketValue, b: &SocketValue, factor: f32) {
    match (a, b) {
        (SocketValue::Float(x), SocketValue::Float(y)) => *x = mix2(factor, *x, *y),
        (SocketValue::Vec3(x), SocketValue::Vec3(y)) => *x = mix2(factor, *x, *y),
        (SocketValue::Int(x), SocketValue::Int(y)) => *x = mix2(factor, *x, *y),
        (SocketValue::Bool(x), SocketValue::Bool(y)) => *x = mix2(factor, *x, *y),
        (SocketValue::Geometry(x), SocketValue::Geometry(y)) => mix_geometries(x, y, factor),
        (SocketValue::Bundle(x), SocketValue::Bundle(y)) => mix_bundles(x, y, factor),
        (SocketValue::FloatList(x), SocketValue::FloatList(y)) => mix_multiple(x, y, factor),
        (SocketValue::Vec3List(x), SocketValue::Vec3List(y)) => mix_multiple(x, y, factor),
        _ => {}
    }
}
pub fn mix_socket_values(a: &mut SocketValue, b: &SocketValue, factor: f32) {
    if std::mem::discriminant(a) == std::mem::discriminant(b) {
        mix_socket_values_same_type(a, b, factor);
    } else if let Some(converted) = convert_to_type(b, a) {
        mix_socket_values_same_type(a, &converted, factor);
    }
    // Incompatible types leave `a` unchanged.
}
pub fn mix_bundles(a: &mut Bundle, b: &Bundle, factor: f32) {
    for (name, value_a) in &mut a.items {
        if let Some(value_b) = b.lookup(name) {
            mix_socket_values(value_a, value_b, factor);
        }
    }
}
pub fn mix_geometries(a: &mut Geometry, b: &Geometry, factor: f32) {
    if let (Some(x), Some(y)) = (&mut a.mesh, &b.mesh) { mix_attributes(x, y, factor); }
    if let (Some(x), Some(y)) = (&mut a.pointcloud, &b.pointcloud) { mix_attributes(x, y, factor); }
    if let (Some(x), Some(y)) = (&mut a.curves, &b.curves) { mix_attributes(x, y, factor); }
    if let (Some(x), Some(y)) = (&mut a.instances, &b.instances) { mix_attributes(x, y, factor); }
    mix_bundles(&mut a.bundle, &b.bundle, factor);
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn mix_by_id_and_bundle() {
        let mut a = Geometry { pointcloud: Some(AttributeSet { domain_size: 2,
            float_attrs: vec![("w".into(), vec![0., 10.])], vec3_attrs: vec![],
            ids: Some(vec![5, 6]) }),
            bundle: Bundle { items: vec![("f".into(), SocketValue::Float(0.))] },
            ..Default::default() };
        let b = Geometry { pointcloud: Some(AttributeSet { domain_size: 2,
            float_attrs: vec![("w".into(), vec![20., 100.])], vec3_attrs: vec![],
            ids: Some(vec![6, 5]) }),
            bundle: Bundle { items: vec![("f".into(), SocketValue::Int(4))] },
            ..Default::default() };
        mix_geometries(&mut a, &b, 0.5);
        // id 5 mixes with 100, id 6 with 20.
        assert_eq!(a.pointcloud.unwrap().float_attrs[0].1, vec![50., 15.]);
        match a.bundle.items[0].1 { SocketValue::Float(f) => assert_eq!(f, 2.0), _ => panic!() }
    }
}
