//! Builtin attribute registry + accessor logic for CurvesGeometry.
//! Omissions (written-partial): GVArray/GList storage internals and
//! multi-function validators (modelled as plain clamp functions),
//! implicit sharing, and the generic AttributeStorage type (a local
//! typed store stands in).
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/curves_attributes.cc";
pub const ORIGINAL_LINES: u32 = 471;
pub const STATUS: &str = "written-partial";

use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttrDomain { Point, Curve, Edge, Face, Corner }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttrType { Bool, Int8, Int32, Float, Float2, Float3, Color }
#[derive(Clone, Debug, PartialEq)]
pub enum AttrValue { Bool(bool), Int8(i8), Int32(i32), Float(f32), Float2([f32;2]), Float3([f32;3]) }
impl AttrValue {
    pub fn default_for(ty: AttrType) -> Self {
        match ty {
            AttrType::Bool => Self::Bool(false), AttrType::Int8 => Self::Int8(0),
            AttrType::Int32 => Self::Int32(0), AttrType::Float => Self::Float(0.0),
            AttrType::Float2 => Self::Float2([0.0;2]),
            AttrType::Float3 | AttrType::Color => Self::Float3([0.0;3]),
        }
    }
    pub fn ty(&self) -> AttrType {
        match self { Self::Bool(_) => AttrType::Bool, Self::Int8(_) => AttrType::Int8,
            Self::Int32(_) => AttrType::Int32, Self::Float(_) => AttrType::Float,
            Self::Float2(_) => AttrType::Float2, Self::Float3(_) => AttrType::Float3 }
    }
}

/// Cache-invalidation tag fired when an attribute changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChangeTag { Topology, CurveTypes, Positions, Radii, Normals, MaterialIndex }
pub fn changed_tag(name: &str) -> Option<ChangeTag> {
    Some(match name {
        "position" | "handle_left" | "handle_right" | "nurbs_weight" => ChangeTag::Positions,
        "radius" => ChangeTag::Radii,
        "tilt" | "normal_mode" | "custom_normal" => ChangeTag::Normals,
        "handle_type_left" | "handle_type_right" | "nurbs_order" | "resolution" | "cyclic" => ChangeTag::Topology,
        "curve_type" => ChangeTag::CurveTypes,
        "material_index" => ChangeTag::MaterialIndex,
        _ => return None,
    })
}

#[derive(Clone, Debug)]
pub struct BuiltinInfo {
    pub domain: AttrDomain,
    pub ty: AttrType,
    pub deletable: bool,
    pub default_value: Option<AttrValue>,
}
fn info(domain: AttrDomain, ty: AttrType) -> BuiltinInfo {
    BuiltinInfo { domain, ty, deletable: true, default_value: None }
}
pub fn builtin_attributes() -> BTreeMap<&'static str, BuiltinInfo> {
    let mut m = BTreeMap::new();
    let mut position = info(AttrDomain::Point, AttrType::Float3);
    position.deletable = false;
    m.insert("position", position);
    m.insert("radius", info(AttrDomain::Point, AttrType::Float));
    m.insert("tilt", info(AttrDomain::Point, AttrType::Float));
    m.insert("handle_left", info(AttrDomain::Point, AttrType::Float3));
    m.insert("handle_right", info(AttrDomain::Point, AttrType::Float3));
    m.insert("handle_type_left", info(AttrDomain::Point, AttrType::Int8));
    m.insert("handle_type_right", info(AttrDomain::Point, AttrType::Int8));
    let mut w = info(AttrDomain::Point, AttrType::Float);
    w.default_value = Some(AttrValue::Float(1.0));
    m.insert("nurbs_weight", w);
    let mut order = info(AttrDomain::Curve, AttrType::Int8);
    order.default_value = Some(AttrValue::Int8(4));
    m.insert("nurbs_order", order);
    m.insert("normal_mode", info(AttrDomain::Curve, AttrType::Int8));
    m.insert("custom_normal", info(AttrDomain::Point, AttrType::Float3));
    m.insert("knots_mode", info(AttrDomain::Curve, AttrType::Int8));
    m.insert("curve_type", info(AttrDomain::Curve, AttrType::Int8));
    let mut res = info(AttrDomain::Curve, AttrType::Int32);
    res.default_value = Some(AttrValue::Int32(12));
    m.insert("resolution", res);
    m.insert("cyclic", info(AttrDomain::Curve, AttrType::Bool));
    m.insert("material_index", info(AttrDomain::Curve, AttrType::Int32));
    m.insert("surface_uv_coordinate", info(AttrDomain::Point, AttrType::Float2));
    m
}
pub fn array_storage_required(name: &str) -> bool {
    matches!(name, "position"|"handle_left"|"handle_right"|"nurbs_weight"|"surface_uv_coordinate")
}
pub fn domain_supported(domain: AttrDomain) -> bool {
    matches!(domain, AttrDomain::Point | AttrDomain::Curve)
}

/// Validators: clamp a value the way the builtin multi-functions do.
pub fn validate_value(name: &str, value: AttrValue) -> AttrValue {
    match (name, value) {
        ("handle_type_left"|"handle_type_right", AttrValue::Int8(v)) =>
            AttrValue::Int8(v.clamp(0, 4)), // HD_FREE..HD_AUTO_ANIM
        ("nurbs_order", AttrValue::Int8(v)) => AttrValue::Int8(v.max(1)),
        ("normal_mode", AttrValue::Int8(v)) => AttrValue::Int8(v.clamp(0, 2)),
        ("knots_mode", AttrValue::Int8(v)) => AttrValue::Int8(v.clamp(0, 4)),
        ("curve_type", AttrValue::Int8(v)) => AttrValue::Int8(v.clamp(0, 3)),
        ("resolution", AttrValue::Int32(v)) => AttrValue::Int32(v.max(1)),
        ("material_index", AttrValue::Int32(v)) =>
            AttrValue::Int32(v.clamp(0, i16::MAX as i32)),
        (_, v) => v,
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Attribute { pub domain: AttrDomain, pub data: Vec<AttrValue> }
impl Attribute {
    pub fn ty(&self) -> Option<AttrType> { self.data.first().map(|v| v.ty()) }
}

/// Deform vertex: sparse (group index, weight) pairs.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DeformVert { pub weights: Vec<(i32, f32)> }
impl DeformVert {
    pub fn weight(&self, group: i32) -> f32 {
        self.weights.iter().find(|(g,_)| *g == group).map(|(_,w)| *w).unwrap_or(0.0)
    }
    pub fn set_weight(&mut self, group: i32, w: f32) {
        if let Some(e) = self.weights.iter_mut().find(|(g,_)| *g == group) { e.1 = w; }
        else { self.weights.push((group, w)); }
    }
}

/// Minimal owner state the accessor operates on.
#[derive(Clone, Debug, Default)]
pub struct CurvesAttributeOwner {
    pub points_num: usize,
    pub curves_num: usize,
    pub storage: BTreeMap<String, Attribute>,
    pub vertex_group_names: Vec<String>,
    pub deform_verts: Vec<DeformVert>,
    pub fired_tags: Vec<ChangeTag>,
}
impl CurvesAttributeOwner {
    pub fn new(points_num: usize, curves_num: usize) -> Self {
        Self { points_num, curves_num, ..Default::default() }
    }
    pub fn domain_size(&self, domain: AttrDomain) -> usize {
        match domain { AttrDomain::Point => self.points_num, AttrDomain::Curve => self.curves_num, _ => 0 }
    }
    fn fire(&mut self, name: &str) {
        if let Some(tag) = changed_tag(name) { self.fired_tags.push(tag); }
    }
    pub fn defgroup_index(&self, name: &str) -> Option<usize> {
        self.vertex_group_names.iter().position(|n| n == name)
    }
    /// Vertex groups shadow stored attributes of the same name.
    pub fn lookup(&self, name: &str) -> Option<(AttrDomain, Vec<AttrValue>)> {
        if let Some(gi) = self.defgroup_index(name) {
            let values = if self.deform_verts.is_empty() {
                vec![AttrValue::Float(0.0); self.points_num]
            } else {
                self.deform_verts.iter().map(|d| AttrValue::Float(d.weight(gi as i32))).collect()
            };
            return Some((AttrDomain::Point, values));
        }
        self.storage.get(name).map(|a| (a.domain, a.data.clone()))
    }
    pub fn lookup_meta_data(&self, name: &str) -> Option<(AttrDomain, AttrType)> {
        if self.defgroup_index(name).is_some() { return Some((AttrDomain::Point, AttrType::Float)); }
        self.storage.get(name).and_then(|a| a.ty().map(|t| (a.domain, t)))
    }
    pub fn builtin_domain_and_type(&self, name: &str) -> Option<(AttrDomain, AttrType)> {
        builtin_attributes().get(name).map(|i| (i.domain, i.ty))
    }
    pub fn builtin_default(&self, name: &str) -> Option<AttrValue> {
        builtin_attributes().get(name).and_then(|i| i.default_value.clone())
    }
    pub fn contains(&self, name: &str) -> bool {
        self.defgroup_index(name).is_some() || self.storage.contains_key(name)
    }
    /// Add with a fill value (None = construct/default, no change tag fired,
    /// matching AttributeInit::Construct behaviour).
    pub fn add(&mut self, name: &str, domain: AttrDomain, ty: AttrType,
               fill: Option<AttrValue>) -> bool {
        if !domain_supported(domain) { return false; }
        if let Some(info) = builtin_attributes().get(name) {
            if info.domain != domain || info.ty != ty { return false; }
        }
        if self.storage.contains_key(name) { return false; }
        let size = self.domain_size(domain);
        let value = fill.clone().unwrap_or_else(|| {
            self.builtin_default(name).unwrap_or_else(|| AttrValue::default_for(ty))
        });
        let value = validate_value(name, value);
        self.storage.insert(name.to_string(), Attribute { domain, data: vec![value; size] });
        if fill.is_some() { self.fire(name); }
        true
    }
    pub fn add_array(&mut self, name: &str, domain: AttrDomain, data: Vec<AttrValue>) -> bool {
        if data.len() != self.domain_size(domain) { return false; }
        let ty = match data.first() { Some(v) => v.ty(), None => return false };
        if !self.add(name, domain, ty, Some(data[0].clone())) { return false; }
        let data: Vec<_> = data.into_iter().map(|v| validate_value(name, v)).collect();
        self.storage.get_mut(name).unwrap().data = data;
        true
    }
    pub fn remove(&mut self, name: &str) -> bool {
        // Vertex group deletion first.
        if let Some(gi) = self.defgroup_index(name) {
            self.vertex_group_names.remove(gi);
            for d in &mut self.deform_verts {
                d.weights.retain(|(g,_)| *g != gi as i32);
                for (g,_) in &mut d.weights { if *g > gi as i32 { *g -= 1; } }
            }
            return true;
        }
        if let Some(info) = builtin_attributes().get(name) {
            if !info.deletable { return false; }
        }
        if self.storage.remove(name).is_none() { return false; }
        self.fire(name);
        true
    }
    pub fn assign_data(&mut self, name: &str, data: Vec<AttrValue>) -> bool {
        let domain = match self.storage.get(name) { Some(a) => a.domain, None => return false };
        if data.len() != self.domain_size(domain) { return false; }
        let data: Vec<_> = data.into_iter().map(|v| validate_value(name, v)).collect();
        self.storage.get_mut(name).unwrap().data = data;
        self.fire(name);
        true
    }
    /// Write one element (vertex-group aware), firing the change tag.
    pub fn set_element(&mut self, name: &str, index: usize, value: AttrValue) -> bool {
        if let Some(gi) = self.defgroup_index(name) {
            if let AttrValue::Float(w) = value {
                if self.deform_verts.len() < self.points_num {
                    self.deform_verts.resize(self.points_num, DeformVert::default());
                }
                if let Some(d) = self.deform_verts.get_mut(index) {
                    d.set_weight(gi as i32, w); return true;
                }
            }
            return false;
        }
        let value = validate_value(name, value);
        match self.storage.get_mut(name).and_then(|a| a.data.get_mut(index)) {
            Some(slot) => { *slot = value; self.fire(name); true }
            None => false,
        }
    }
    /// Rename map; builtin names cannot be renamed away, targets that are
    /// builtin must match domain/type. `overwrite` replaces existing targets.
    pub fn rename(&mut self, name_map: &BTreeMap<String,String>, overwrite: bool) -> bool {
        let builtins = builtin_attributes();
        // Validate first so a bad rename changes nothing.
        for (old, new) in name_map {
            if old == new { continue; }
            if builtins.contains_key(old.as_str()) { return false; }
            if self.defgroup_index(old).is_none() && !self.storage.contains_key(old) { return false; }
            if !overwrite && self.contains(new) { return false; }
            if let (Some(info), Some(attr)) = (builtins.get(new.as_str()), self.storage.get(old)) {
                if info.domain != attr.domain || Some(info.ty) != attr.ty() { return false; }
            }
        }
        for (old, new) in name_map {
            if old == new { continue; }
            if let Some(gi) = self.defgroup_index(old) {
                self.vertex_group_names[gi] = new.clone();
            } else if let Some(attr) = self.storage.remove(old) {
                self.storage.insert(new.clone(), attr);
            }
        }
        true
    }
    /// Iteration order: vertex groups first, then stored attributes.
    pub fn foreach_attribute(&self) -> Vec<(String, AttrDomain, AttrType, bool)> {
        let builtins = builtin_attributes();
        let mut out: Vec<_> = self.vertex_group_names.iter()
            .map(|n| (n.clone(), AttrDomain::Point, AttrType::Float, false)).collect();
        for (name, attr) in &self.storage {
            if let Some(ty) = attr.ty() {
                out.push((name.clone(), attr.domain, ty, builtins.contains_key(name.as_str())));
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn builtin_registry() {
        let b = builtin_attributes();
        assert_eq!(b["position"].domain, AttrDomain::Point);
        assert!(!b["position"].deletable);
        assert_eq!(b["resolution"].default_value, Some(AttrValue::Int32(12)));
        assert_eq!(b["nurbs_order"].default_value, Some(AttrValue::Int8(4)));
        assert_eq!(b["nurbs_weight"].default_value, Some(AttrValue::Float(1.0)));
        assert!(array_storage_required("position"));
        assert!(!array_storage_required("radius"));
    }
    #[test]
    fn validators_clamp() {
        assert_eq!(validate_value("curve_type", AttrValue::Int8(9)), AttrValue::Int8(3));
        assert_eq!(validate_value("resolution", AttrValue::Int32(0)), AttrValue::Int32(1));
        assert_eq!(validate_value("material_index", AttrValue::Int32(-2)), AttrValue::Int32(0));
        assert_eq!(validate_value("nurbs_order", AttrValue::Int8(0)), AttrValue::Int8(1));
    }
    #[test]
    fn add_remove_and_tags() {
        let mut o = CurvesAttributeOwner::new(4, 2);
        assert!(o.add("position", AttrDomain::Point, AttrType::Float3, None));
        assert!(o.fired_tags.is_empty()); // construct: no tag
        assert!(!o.remove("position")); // not deletable
        assert!(!o.add("radius", AttrDomain::Curve, AttrType::Float, None)); // wrong domain
        assert!(o.add("radius", AttrDomain::Point, AttrType::Float, Some(AttrValue::Float(0.5))));
        assert_eq!(o.fired_tags, vec![ChangeTag::Radii]);
        assert!(!o.add("radius", AttrDomain::Point, AttrType::Float, None)); // exists
        assert!(o.remove("radius"));
        assert_eq!(o.fired_tags.len(), 2);
    }
    #[test]
    fn vertex_group_shadowing_and_delete() {
        let mut o = CurvesAttributeOwner::new(3, 1);
        o.vertex_group_names.push("Group".into());
        let (_, vals) = o.lookup("Group").unwrap();
        assert_eq!(vals, vec![AttrValue::Float(0.0); 3]);
        assert!(o.set_element("Group", 1, AttrValue::Float(0.75)));
        let (_, vals) = o.lookup("Group").unwrap();
        assert_eq!(vals[1], AttrValue::Float(0.75));
        assert!(o.remove("Group"));
        assert!(o.lookup("Group").is_none());
    }
    #[test]
    fn rename_rules() {
        let mut o = CurvesAttributeOwner::new(2, 1);
        assert!(o.add("foo", AttrDomain::Point, AttrType::Float, None));
        let mut map = BTreeMap::new();
        map.insert("foo".to_string(), "bar".to_string());
        assert!(o.rename(&map, false));
        assert!(o.contains("bar") && !o.contains("foo"));
        let mut bad = BTreeMap::new();
        bad.insert("bar".to_string(), "position".to_string()); // type mismatch
        assert!(!o.rename(&bad, true));
        assert!(o.contains("bar"));
    }
}
