//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_geometry_set.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! GeometrySet: one component per type (mesh, point cloud, instances, volume, curve, edit, grease pencil) plus name and bundle.
//! Omissions: implicit sharing, real DNA component data and attribute accessors; components hold counts, positions and attribute names.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_geometry_set.hh";
pub const ORIGINAL_LINES: u32 = 852;
pub const STATUS: &str = "written-partial";

use std::collections::HashMap;

pub const GEO_COMPONENT_TYPE_ENUM_SIZE: usize = 7;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GeometryOwnershipType { Owned = 0, Editable = 1, ReadOnly = 2 }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GeometryComponentType {
    Mesh = 0, PointCloud = 1, Instance = 2, Volume = 3,
    Curve = 4, Edit = 5, GreasePencil = 6,
}
impl GeometryComponentType {
    pub const ALL: [Self; GEO_COMPONENT_TYPE_ENUM_SIZE] = [
        Self::Mesh, Self::PointCloud, Self::Instance, Self::Volume,
        Self::Curve, Self::Edit, Self::GreasePencil,
    ];
    pub fn index(self) -> usize { self as usize }
}

/// Payload shared by every component kind in this port.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ComponentData {
    pub element_count: usize,
    pub positions: Vec<[f32; 3]>,
    pub attribute_names: Vec<String>,
    pub ownership: GeometryOwnershipType,
}
impl Default for GeometryOwnershipType {
    fn default() -> Self { Self::Owned }
}
impl ComponentData {
    pub fn is_empty(&self) -> bool { self.element_count == 0 && self.positions.is_empty() }
    pub fn owns_direct_data(&self) -> bool { self.ownership == GeometryOwnershipType::Owned }
    pub fn ensure_owns_direct_data(&mut self) { self.ownership = GeometryOwnershipType::Owned; }
    pub fn count_memory(&self) -> usize {
        self.positions.len() * 12 + self.attribute_names.iter().map(|n| n.len()).sum::<usize>()
    }
    pub fn bounds(&self) -> Option<([f32; 3], [f32; 3])> {
        let first = *self.positions.first()?;
        let (mut lo, mut hi) = (first, first);
        for p in &self.positions {
            for i in 0..3 { lo[i] = lo[i].min(p[i]); hi[i] = hi[i].max(p[i]); }
        }
        Some((lo, hi))
    }
}

macro_rules! component {
    ($name:ident, $ty:expr) => {
        #[derive(Clone, Debug, Default, PartialEq)]
        pub struct $name { pub data: Option<ComponentData> }
        impl $name {
            pub const STATIC_TYPE: GeometryComponentType = $ty;
            pub fn new(data: Option<ComponentData>) -> Self { Self { data } }
            pub fn has_data(&self) -> bool { self.data.is_some() }
            pub fn get(&self) -> Option<&ComponentData> { self.data.as_ref() }
            pub fn get_for_write(&mut self) -> Option<&mut ComponentData> { self.data.as_mut() }
            pub fn replace(&mut self, data: Option<ComponentData>) { self.data = data; }
            pub fn release(&mut self) -> Option<ComponentData> { self.data.take() }
            pub fn clear(&mut self) { self.data = None; }
            pub fn is_empty(&self) -> bool {
                self.data.as_ref().map(|d| d.is_empty()).unwrap_or(true)
            }
            pub fn owns_direct_data(&self) -> bool {
                self.data.as_ref().map(|d| d.owns_direct_data()).unwrap_or(true)
            }
            pub fn ensure_owns_direct_data(&mut self) {
                if let Some(d) = &mut self.data { d.ensure_owns_direct_data(); }
            }
            pub fn count_memory(&self) -> usize {
                self.data.as_ref().map(|d| d.count_memory()).unwrap_or(0)
            }
        }
    };
}
component!(MeshComponent, GeometryComponentType::Mesh);
component!(PointCloudComponent, GeometryComponentType::PointCloud);
component!(CurveComponent, GeometryComponentType::Curve);
component!(InstancesComponent, GeometryComponentType::Instance);
component!(VolumeComponent, GeometryComponentType::Volume);
component!(GreasePencilComponent, GeometryComponentType::GreasePencil);

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MeshEditHints {
    pub has_mesh_deform: bool,
    pub has_mesh_cage: bool,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GeometryComponentEditData {
    pub has_curves_edit_hints: bool,
    pub has_grease_pencil_edit_hints: bool,
    pub has_gizmo_edit_hints: bool,
    pub mesh_edit_hints: Option<MeshEditHints>,
}
impl GeometryComponentEditData {
    pub const STATIC_TYPE: GeometryComponentType = GeometryComponentType::Edit;
    pub fn clear(&mut self) { *self = Self::default(); }
    pub fn owns_direct_data(&self) -> bool { true }
    pub fn ensure_owns_direct_data(&mut self) {}
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GeometrySet {
    components: [Option<ComponentData>; GEO_COMPONENT_TYPE_ENUM_SIZE],
    pub bundle: HashMap<String, String>,
    name: String,
}
impl GeometrySet {
    pub fn new() -> Self { Self::default() }
    fn from_component(ty: GeometryComponentType, data: ComponentData) -> Self {
        let mut set = Self::new();
        set.components[ty.index()] = Some(data);
        set
    }
    pub fn from_mesh(data: ComponentData) -> Self { Self::from_component(GeometryComponentType::Mesh, data) }
    pub fn from_pointcloud(data: ComponentData) -> Self { Self::from_component(GeometryComponentType::PointCloud, data) }
    pub fn from_curves(data: ComponentData) -> Self { Self::from_component(GeometryComponentType::Curve, data) }
    pub fn from_volume(data: ComponentData) -> Self { Self::from_component(GeometryComponentType::Volume, data) }
    pub fn from_instances(data: ComponentData) -> Self { Self::from_component(GeometryComponentType::Instance, data) }
    pub fn from_grease_pencil(data: ComponentData) -> Self { Self::from_component(GeometryComponentType::GreasePencil, data) }

    pub fn has(&self, ty: GeometryComponentType) -> bool {
        self.components[ty.index()].as_ref().map(|d| !d.is_empty()).unwrap_or(false)
    }
    pub fn has_component(&self, ty: GeometryComponentType) -> bool {
        self.components[ty.index()].is_some()
    }
    pub fn get_component(&self, ty: GeometryComponentType) -> Option<&ComponentData> {
        self.components[ty.index()].as_ref()
    }
    pub fn get_component_for_write(&mut self, ty: GeometryComponentType) -> &mut ComponentData {
        self.components[ty.index()].get_or_insert_with(ComponentData::default)
    }
    pub fn remove(&mut self, ty: GeometryComponentType) { self.components[ty.index()] = None; }
    pub fn keep_only(&mut self, types: &[GeometryComponentType]) {
        for ty in GeometryComponentType::ALL {
            if !types.contains(&ty) { self.remove(ty); }
        }
    }
    pub fn add(&mut self, ty: GeometryComponentType, data: ComponentData) {
        self.components[ty.index()] = Some(data);
    }
    pub fn get_components(&self) -> Vec<GeometryComponentType> {
        GeometryComponentType::ALL.into_iter().filter(|&t| self.has_component(t)).collect()
    }
    pub fn gather_component_types(&self, include_instances: bool, ignore_empty: bool)
        -> Vec<GeometryComponentType>
    {
        GeometryComponentType::ALL.into_iter().filter(|&t| {
            (include_instances || t != GeometryComponentType::Instance)
                && if ignore_empty { self.has(t) } else { self.has_component(t) }
        }).collect()
    }
    pub fn clear(&mut self) { self.components = Default::default(); self.bundle.clear(); }
    pub fn is_empty(&self) -> bool {
        GeometryComponentType::ALL.into_iter().all(|t| !self.has(t))
    }
    pub fn has_mesh(&self) -> bool { self.has(GeometryComponentType::Mesh) }
    pub fn has_pointcloud(&self) -> bool { self.has(GeometryComponentType::PointCloud) }
    pub fn has_instances(&self) -> bool { self.has(GeometryComponentType::Instance) }
    pub fn has_volume(&self) -> bool { self.has(GeometryComponentType::Volume) }
    pub fn has_curves(&self) -> bool { self.has(GeometryComponentType::Curve) }
    pub fn has_grease_pencil(&self) -> bool { self.has(GeometryComponentType::GreasePencil) }
    pub fn has_realized_data(&self) -> bool {
        self.has_mesh() || self.has_pointcloud() || self.has_curves()
            || self.has_volume() || self.has_grease_pencil()
    }
    pub fn get_mesh(&self) -> Option<&ComponentData> { self.get_component(GeometryComponentType::Mesh) }
    pub fn get_instances(&self) -> Option<&ComponentData> { self.get_component(GeometryComponentType::Instance) }
    pub fn replace_mesh(&mut self, data: ComponentData) { self.add(GeometryComponentType::Mesh, data); }
    pub fn replace_instances(&mut self, data: ComponentData) { self.add(GeometryComponentType::Instance, data); }
    pub fn replace_curves(&mut self, data: ComponentData) { self.add(GeometryComponentType::Curve, data); }
    pub fn replace_grease_pencil(&mut self, data: ComponentData) { self.add(GeometryComponentType::GreasePencil, data); }

    pub fn owns_direct_data(&self) -> bool {
        self.components.iter().flatten().all(|d| d.owns_direct_data())
    }
    pub fn ensure_owns_direct_data(&mut self) {
        for d in self.components.iter_mut().flatten() { d.ensure_owns_direct_data(); }
    }
    pub fn ensure_owns_all_data(&mut self) { self.ensure_owns_direct_data(); }
    pub fn count_memory(&self) -> usize {
        self.components.iter().flatten().map(|d| d.count_memory()).sum()
    }
    /// Bounds over realized components (instances excluded), optionally
    /// expanded by a uniform radius.
    pub fn compute_boundbox_without_instances(&self, radius: f32) -> Option<([f32; 3], [f32; 3])> {
        let mut result: Option<([f32; 3], [f32; 3])> = None;
        for ty in GeometryComponentType::ALL {
            if ty == GeometryComponentType::Instance { continue; }
            if let Some((lo, hi)) = self.get_component(ty).and_then(|d| d.bounds()) {
                result = Some(match result {
                    None => (lo, hi),
                    Some((mut a, mut b)) => {
                        for i in 0..3 { a[i] = a[i].min(lo[i]); b[i] = b[i].max(hi[i]); }
                        (a, b)
                    }
                });
            }
        }
        result.map(|(mut lo, mut hi)| {
            for i in 0..3 { lo[i] -= radius; hi[i] += radius; }
            (lo, hi)
        })
    }
    pub fn attribute_foreach(&self, types: &[GeometryComponentType],
        mut callback: impl FnMut(&str, GeometryComponentType))
    {
        for &ty in types {
            if let Some(data) = self.get_component(ty) {
                for name in &data.attribute_names { callback(name, ty); }
            }
        }
    }
    pub fn has_bundle(&self) -> bool { !self.bundle.is_empty() }
    pub fn copy_bundle_from(&mut self, other: &GeometrySet) { self.bundle = other.bundle.clone(); }
    pub fn merge_bundle_from(&mut self, other: &GeometrySet) {
        for (k, v) in &other.bundle { self.bundle.entry(k.clone()).or_insert_with(|| v.clone()); }
    }
    pub fn set_name(&mut self, name: impl Into<String>) { self.name = name.into(); }
    pub fn name(&self) -> &str { &self.name }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn data(n: usize) -> ComponentData {
        ComponentData { element_count: n, positions: vec![[0.0; 3], [2.0, 1.0, 0.0]],
            attribute_names: vec!["position".into()], ownership: GeometryOwnershipType::ReadOnly }
    }
    #[test]
    fn set_operations() {
        let mut set = GeometrySet::from_mesh(data(2));
        set.replace_instances(data(5));
        assert!(set.has_mesh() && set.has_instances() && set.has_realized_data());
        assert_eq!(set.gather_component_types(false, true), vec![GeometryComponentType::Mesh]);
        let (lo, hi) = set.compute_boundbox_without_instances(0.5).unwrap();
        assert_eq!(lo, [-0.5; 3]); assert_eq!(hi, [2.5, 1.5, 0.5]);
        assert!(!set.owns_direct_data());
        set.ensure_owns_all_data();
        assert!(set.owns_direct_data());
        set.keep_only(&[GeometryComponentType::Instance]);
        assert!(!set.has_mesh() && set.has_instances());
    }
}
