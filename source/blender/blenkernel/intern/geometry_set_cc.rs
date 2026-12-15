//! Rust port of upstream Blender `source/blender/blenkernel/intern/geometry_set.cc`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//!
//! `GeometryComponent` / `GeometrySet`: the fixed array of typed components
//! (mesh, point cloud, instances, volume, curve, edit data, grease pencil),
//! ownership and implicit-sharing handling, bounds merging, attribute
//! gathering, bundle handling and the debug-print format. Component payloads
//! are owned summary structs (counts, bounds, attribute lists, referenced
//! sets) instead of the real `Mesh`/`Curves`/`Volume`/... data-blocks.
//!
//! Omissions: real geometry data-blocks and their bounds/attribute
//! computation (supplied as payload fields), subdivision evaluation, volume
//! grid access, and the node bundle implementation (a name/value map here).

use std::collections::HashMap;
use std::fmt;

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/geometry_set.cc";
pub const ORIGINAL_LINES: u32 = 846;
pub const STATUS: &str = "written-partial";

/// `GeometryComponent::Type`, in upstream index order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ComponentType {
    Mesh = 0,
    PointCloud = 1,
    Instance = 2,
    Volume = 3,
    Curve = 4,
    Edit = 5,
    GreasePencil = 6,
}

impl ComponentType {
    pub const ALL: [ComponentType; 7] = [
        ComponentType::Mesh,
        ComponentType::PointCloud,
        ComponentType::Instance,
        ComponentType::Volume,
        ComponentType::Curve,
        ComponentType::Edit,
        ComponentType::GreasePencil,
    ];
    pub fn from_index(index: usize) -> Option<Self> {
        Self::ALL.get(index).copied()
    }
}

/// `GeometryOwnershipType`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GeometryOwnershipType {
    Owned,
    Editable,
    ReadOnly,
}

/// `bke::AttrDomain`.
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

fn attribute_domain_priority(domain: AttrDomain) -> i32 {
    match domain {
        AttrDomain::Instance => 0,
        AttrDomain::Layer => 1,
        AttrDomain::Curve => 2,
        AttrDomain::Face => 3,
        AttrDomain::Edge => 4,
        AttrDomain::Point => 5,
        AttrDomain::Corner => 6,
    }
}

/// `attribute_domain_highest_priority`.
pub fn attribute_domain_highest_priority(domains: &[AttrDomain]) -> AttrDomain {
    let mut best = AttrDomain::Corner;
    let mut best_priority = i32::MIN;
    for &domain in domains {
        let priority = attribute_domain_priority(domain);
        if priority > best_priority {
            best_priority = priority;
            best = domain;
        }
    }
    best
}

/// `bke::AttrType`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AttrType {
    Bool,
    Int8,
    Int32,
    Float,
    Int16_2d,
    Int32_2d,
    Float2,
    Float3,
    Float4,
    ColorByte,
    Quaternion,
    ColorFloat,
    Float4x4,
    String,
}

fn attribute_data_type_complexity(data_type: AttrType) -> i32 {
    match data_type {
        AttrType::Bool => 0,
        AttrType::Int8 => 1,
        AttrType::Int32 => 2,
        AttrType::Float => 3,
        AttrType::Int16_2d => 4,
        AttrType::Int32_2d => 5,
        AttrType::Float2 => 6,
        AttrType::Float3 => 7,
        AttrType::Float4 => 8,
        AttrType::ColorByte => 9,
        AttrType::Quaternion => 10,
        AttrType::ColorFloat => 11,
        AttrType::Float4x4 => 12,
        AttrType::String => 13,
    }
}

/// `attribute_data_type_highest_complexity`.
pub fn attribute_data_type_highest_complexity(data_types: &[AttrType]) -> AttrType {
    let mut best = AttrType::ColorFloat;
    let mut best_complexity = i32::MIN;
    for &data_type in data_types {
        let complexity = attribute_data_type_complexity(data_type);
        if complexity > best_complexity {
            best_complexity = complexity;
            best = data_type;
        }
    }
    best
}

/// Attribute name/domain/type triple (`AttributeDomainAndType` + name).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AttributeInfo {
    pub name: String,
    pub domain: AttrDomain,
    pub data_type: AttrType,
}

impl AttributeInfo {
    pub fn new(name: impl Into<String>, domain: AttrDomain, data_type: AttrType) -> Self {
        Self {
            name: name.into(),
            domain,
            data_type,
        }
    }
}

/// Axis-aligned bounds (`Bounds<float3>`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bounds {
    pub min: [f32; 3],
    pub max: [f32; 3],
}

impl Bounds {
    pub fn new(min: [f32; 3], max: [f32; 3]) -> Self {
        Self { min, max }
    }
    pub fn merge(a: Option<Bounds>, b: Option<Bounds>) -> Option<Bounds> {
        match (a, b) {
            (None, other) => other,
            (other, None) => other,
            (Some(a), Some(b)) => Some(Bounds {
                min: [
                    a.min[0].min(b.min[0]),
                    a.min[1].min(b.min[1]),
                    a.min[2].min(b.min[2]),
                ],
                max: [
                    a.max[0].max(b.max[0]),
                    a.max[1].max(b.max[1]),
                    a.max[2].max(b.max[2]),
                ],
            }),
        }
    }
}

/// Mesh payload summary.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MeshData {
    pub id: u64,
    pub verts_num: usize,
    pub edges_num: usize,
    pub faces_num: usize,
    pub corners_num: usize,
    pub bounds: Option<Bounds>,
    /// Bounds of the tessellated subdivision mesh (`mesh_eval`), if present.
    pub subdiv_bounds: Option<Bounds>,
    /// Subdivision runtime resolution, if present.
    pub subdiv_resolution: Option<i32>,
    pub attributes: Vec<AttributeInfo>,
    pub domain_sizes: HashMap<AttrDomain, usize>,
}

/// Point cloud payload summary.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PointCloudData {
    pub id: u64,
    pub totpoint: usize,
    pub bounds: Option<Bounds>,
    pub bounds_with_radius: Option<Bounds>,
    pub attributes: Vec<AttributeInfo>,
}

/// Volume payload summary.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VolumeData {
    pub id: u64,
    pub num_grids: usize,
    pub bounds: Option<Bounds>,
}

/// Curves payload summary.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CurvesData {
    pub id: u64,
    pub point_num: usize,
    pub curve_num: usize,
    pub bounds: Option<Bounds>,
    pub bounds_with_radius: Option<Bounds>,
    pub attributes: Vec<AttributeInfo>,
    pub domain_sizes: HashMap<AttrDomain, usize>,
}

/// Instances payload summary, with referenced geometry for recursive walks.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct InstancesData {
    pub id: u64,
    pub instances_num: usize,
    pub attributes: Vec<AttributeInfo>,
    pub referenced: Vec<GeometrySet>,
    /// Whether `ensure_geometry_instances` has been applied.
    pub ensured_geometry_instances: bool,
}

/// Edit-hints payload (`GeometryComponentEditData`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EditData {
    pub curves_edit_hints: bool,
    pub grease_pencil_edit_hints: bool,
    pub gizmo_edit_hints: bool,
}

/// Grease Pencil payload summary.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GreasePencilData {
    pub id: u64,
    pub layers_num: usize,
    pub bounds: Option<Bounds>,
    pub bounds_with_radius: Option<Bounds>,
    /// Layer-domain attributes.
    pub attributes: Vec<AttributeInfo>,
    /// Attributes of each layer's evaluated drawing strokes.
    pub drawing_attributes: Vec<Vec<AttributeInfo>>,
}

/// The data held by a component.
#[derive(Clone, Debug, PartialEq)]
pub enum Payload {
    Mesh(MeshData),
    PointCloud(PointCloudData),
    Instances(InstancesData),
    Volume(VolumeData),
    Curves(CurvesData),
    Edit(EditData),
    GreasePencil(GreasePencilData),
}

impl Payload {
    pub fn component_type(&self) -> ComponentType {
        match self {
            Payload::Mesh(_) => ComponentType::Mesh,
            Payload::PointCloud(_) => ComponentType::PointCloud,
            Payload::Instances(_) => ComponentType::Instance,
            Payload::Volume(_) => ComponentType::Volume,
            Payload::Curves(_) => ComponentType::Curve,
            Payload::Edit(_) => ComponentType::Edit,
            Payload::GreasePencil(_) => ComponentType::GreasePencil,
        }
    }
    pub fn id(&self) -> u64 {
        match self {
            Payload::Mesh(d) => d.id,
            Payload::PointCloud(d) => d.id,
            Payload::Instances(d) => d.id,
            Payload::Volume(d) => d.id,
            Payload::Curves(d) => d.id,
            Payload::Edit(_) => 0,
            Payload::GreasePencil(d) => d.id,
        }
    }
    fn attributes(&self) -> Option<&[AttributeInfo]> {
        match self {
            Payload::Mesh(d) => Some(&d.attributes),
            Payload::PointCloud(d) => Some(&d.attributes),
            Payload::Instances(d) => Some(&d.attributes),
            Payload::Curves(d) => Some(&d.attributes),
            Payload::GreasePencil(d) => Some(&d.attributes),
            Payload::Volume(_) | Payload::Edit(_) => None,
        }
    }
    fn domain_size(&self, domain: AttrDomain) -> usize {
        match self {
            Payload::Mesh(d) => d.domain_sizes.get(&domain).copied().unwrap_or(0),
            Payload::PointCloud(d) => {
                if domain == AttrDomain::Point {
                    d.totpoint
                } else {
                    0
                }
            }
            Payload::Instances(d) => {
                if domain == AttrDomain::Instance {
                    d.instances_num
                } else {
                    0
                }
            }
            Payload::Curves(d) => d.domain_sizes.get(&domain).copied().unwrap_or(0),
            Payload::GreasePencil(d) => {
                if domain == AttrDomain::Layer {
                    d.layers_num
                } else {
                    0
                }
            }
            Payload::Volume(_) | Payload::Edit(_) => 0,
        }
    }
    fn is_empty_data(&self) -> bool {
        match self {
            Payload::Mesh(d) => d.verts_num == 0 && d.faces_num == 0 && d.edges_num == 0,
            Payload::PointCloud(d) => d.totpoint == 0,
            Payload::Instances(d) => d.instances_num == 0,
            Payload::Volume(d) => d.num_grids == 0,
            Payload::Curves(d) => d.curve_num == 0,
            Payload::Edit(_) => false,
            Payload::GreasePencil(d) => d.layers_num == 0,
        }
    }
}

/// One geometry component (`GeometryComponent` + concrete subclass state).
#[derive(Clone, Debug, PartialEq)]
pub struct GeometryComponent {
    component_type: ComponentType,
    pub payload: Option<Payload>,
    pub ownership: GeometryOwnershipType,
    /// Implicitly shared with another set (copy-on-write pending).
    pub shared: bool,
    /// Whether the component owns its direct data.
    pub owns_direct_data_flag: bool,
}

impl GeometryComponent {
    pub fn new(component_type: ComponentType) -> Self {
        Self {
            component_type,
            payload: None,
            ownership: GeometryOwnershipType::Owned,
            shared: false,
            owns_direct_data_flag: true,
        }
    }

    /// `GeometryComponent::create`.
    pub fn create(component_type: ComponentType) -> Self {
        Self::new(component_type)
    }

    pub fn component_type(&self) -> ComponentType {
        self.component_type
    }

    /// Base `is_empty` is false; concrete components report empty when they
    /// hold no data.
    pub fn is_empty(&self) -> bool {
        match &self.payload {
            None => self.component_type != ComponentType::Edit,
            Some(payload) => payload.is_empty_data(),
        }
    }

    pub fn attributes(&self) -> Option<&[AttributeInfo]> {
        self.payload.as_ref().and_then(|p| p.attributes())
    }

    pub fn attribute_domain_size(&self, domain: AttrDomain) -> usize {
        if self.is_empty() {
            return 0;
        }
        match &self.payload {
            Some(payload) if payload.attributes().is_some() => payload.domain_size(domain),
            _ => 0,
        }
    }

    pub fn owns_direct_data(&self) -> bool {
        self.owns_direct_data_flag
    }

    pub fn ensure_owns_direct_data(&mut self) {
        self.owns_direct_data_flag = true;
        if self.ownership == GeometryOwnershipType::ReadOnly {
            self.ownership = GeometryOwnershipType::Owned;
        }
    }

    /// `delete_data_only` -> `clear`.
    pub fn clear(&mut self) {
        self.payload = None;
    }

    /// Approximate memory footprint for `count_memory`.
    pub fn count_memory(&self) -> usize {
        match &self.payload {
            None => 0,
            Some(Payload::Mesh(d)) => (d.verts_num + d.corners_num) * 12 + d.edges_num * 8,
            Some(Payload::PointCloud(d)) => d.totpoint * 12,
            Some(Payload::Instances(d)) => d.instances_num * 64,
            Some(Payload::Curves(d)) => d.point_num * 12,
            Some(Payload::GreasePencil(d)) => d.layers_num * 128,
            Some(Payload::Volume(d)) => d.num_grids * 1024,
            Some(Payload::Edit(_)) => 64,
        }
    }

    fn replace(&mut self, payload: Payload, ownership: GeometryOwnershipType) {
        self.payload = Some(payload);
        self.ownership = ownership;
        self.owns_direct_data_flag = ownership == GeometryOwnershipType::Owned;
    }
}

/// Node bundle (`nodes::Bundle`): named values, merged by name.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Bundle {
    pub values: HashMap<String, String>,
    pub shared: bool,
}

impl Bundle {
    pub fn create() -> Self {
        Self::default()
    }
    pub fn merge(&mut self, other: &Bundle) {
        for (key, value) in &other.values {
            self.values.insert(key.clone(), value.clone());
        }
    }
}

/// `GeometrySet`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GeometrySet {
    components: [Option<GeometryComponent>; 7],
    name: String,
    bundle: Option<Bundle>,
}

impl GeometrySet {
    pub fn new() -> Self {
        Self::default()
    }

    fn slot(&self, component_type: ComponentType) -> &Option<GeometryComponent> {
        &self.components[component_type as usize]
    }
    fn slot_mut(&mut self, component_type: ComponentType) -> &mut Option<GeometryComponent> {
        &mut self.components[component_type as usize]
    }

    /// `get_component_for_write`: create if missing, make mutable (unshare).
    pub fn get_component_for_write(
        &mut self,
        component_type: ComponentType,
    ) -> &mut GeometryComponent {
        let slot = self.slot_mut(component_type);
        let component = slot.get_or_insert_with(|| GeometryComponent::create(component_type));
        component.shared = false;
        component
    }

    pub fn get_component_for_write_ptr(
        &mut self,
        component_type: ComponentType,
    ) -> Option<&mut GeometryComponent> {
        if self.has(component_type) {
            Some(self.get_component_for_write(component_type))
        } else {
            None
        }
    }

    pub fn get_component(&self, component_type: ComponentType) -> Option<&GeometryComponent> {
        self.slot(component_type).as_ref()
    }

    /// Presence of the component slot regardless of emptiness
    /// (`has_component<T>`).
    pub fn has_component(&self, component_type: ComponentType) -> bool {
        self.slot(component_type).is_some()
    }

    pub fn has(&self, component_type: ComponentType) -> bool {
        self.slot(component_type)
            .as_ref()
            .map(|c| !c.is_empty())
            .unwrap_or(false)
    }

    pub fn remove(&mut self, component_type: ComponentType) {
        *self.slot_mut(component_type) = None;
    }

    pub fn keep_only(&mut self, component_types: &[ComponentType]) {
        for slot in self.components.iter_mut() {
            if let Some(component) = slot {
                if !component_types.contains(&component.component_type()) {
                    *slot = None;
                }
            }
        }
    }

    /// `add`: the slot must be empty upstream (asserted); here an occupied
    /// slot is left unchanged and `false` is returned.
    pub fn add(&mut self, component: GeometryComponent) -> bool {
        let slot = self.slot_mut(component.component_type());
        if slot.is_some() {
            return false;
        }
        *slot = Some(component);
        true
    }

    pub fn get_components(&self) -> Vec<&GeometryComponent> {
        self.components.iter().filter_map(|c| c.as_ref()).collect()
    }

    pub fn compute_boundbox_without_instances(
        &self,
        use_radius: bool,
        use_subdiv: bool,
    ) -> Option<Bounds> {
        let mut bounds = None;
        if let Some(Payload::PointCloud(d)) = self.payload(ComponentType::PointCloud) {
            bounds = Bounds::merge(
                bounds,
                if use_radius {
                    d.bounds_with_radius.or(d.bounds)
                } else {
                    d.bounds
                },
            );
        }
        if let Some(Payload::Mesh(d)) = self.payload(ComponentType::Mesh) {
            let mesh_bounds = if use_subdiv && d.subdiv_bounds.is_some() {
                d.subdiv_bounds
            } else {
                d.bounds
            };
            bounds = Bounds::merge(bounds, mesh_bounds);
        }
        if let Some(Payload::Volume(d)) = self.payload(ComponentType::Volume) {
            bounds = Bounds::merge(bounds, d.bounds);
        }
        if let Some(Payload::Curves(d)) = self.payload(ComponentType::Curve) {
            bounds = Bounds::merge(
                bounds,
                if use_radius {
                    d.bounds_with_radius.or(d.bounds)
                } else {
                    d.bounds
                },
            );
        }
        if let Some(Payload::GreasePencil(d)) = self.payload(ComponentType::GreasePencil) {
            bounds = Bounds::merge(
                bounds,
                if use_radius {
                    d.bounds_with_radius.or(d.bounds)
                } else {
                    d.bounds
                },
            );
        }
        bounds
    }

    pub fn clear(&mut self) {
        for slot in self.components.iter_mut() {
            *slot = None;
        }
    }

    pub fn ensure_owns_direct_data(&mut self) {
        for index in 0..self.components.len() {
            let needs = match &self.components[index] {
                Some(component) => !component.owns_direct_data(),
                None => false,
            };
            if needs {
                let component_type = ComponentType::from_index(index).expect("valid index");
                self.get_component_for_write(component_type)
                    .ensure_owns_direct_data();
            }
        }
    }

    pub fn ensure_owns_all_data(&mut self) {
        if let Some(component) = self.get_component_for_write_ptr(ComponentType::Instance) {
            if let Some(Payload::Instances(data)) = component.payload.as_mut() {
                data.ensured_geometry_instances = true;
            }
        }
        self.ensure_owns_direct_data();
    }

    pub fn owns_direct_data(&self) -> bool {
        self.components
            .iter()
            .filter_map(|c| c.as_ref())
            .all(|c| c.owns_direct_data())
    }

    pub fn ensure_no_shared_components(&mut self) {
        for index in 0..self.components.len() {
            if self.components[index].is_some() {
                let component_type = ComponentType::from_index(index).expect("valid index");
                self.get_component_for_write(component_type);
            }
        }
    }

    fn payload(&self, component_type: ComponentType) -> Option<&Payload> {
        self.get_component(component_type)
            .and_then(|c| c.payload.as_ref())
    }
    fn payload_mut(&mut self, component_type: ComponentType) -> Option<&mut Payload> {
        self.get_component_for_write_ptr(component_type)
            .and_then(|c| c.payload.as_mut())
    }

    pub fn get_mesh(&self) -> Option<&MeshData> {
        match self.payload(ComponentType::Mesh) {
            Some(Payload::Mesh(d)) => Some(d),
            _ => None,
        }
    }
    pub fn has_mesh(&self) -> bool {
        self.get_mesh().is_some()
    }
    pub fn get_pointcloud(&self) -> Option<&PointCloudData> {
        match self.payload(ComponentType::PointCloud) {
            Some(Payload::PointCloud(d)) => Some(d),
            _ => None,
        }
    }
    pub fn get_volume(&self) -> Option<&VolumeData> {
        match self.payload(ComponentType::Volume) {
            Some(Payload::Volume(d)) => Some(d),
            _ => None,
        }
    }
    pub fn get_curves(&self) -> Option<&CurvesData> {
        match self.payload(ComponentType::Curve) {
            Some(Payload::Curves(d)) => Some(d),
            _ => None,
        }
    }
    pub fn get_instances(&self) -> Option<&InstancesData> {
        match self.payload(ComponentType::Instance) {
            Some(Payload::Instances(d)) => Some(d),
            _ => None,
        }
    }
    pub fn get_grease_pencil(&self) -> Option<&GreasePencilData> {
        match self.payload(ComponentType::GreasePencil) {
            Some(Payload::GreasePencil(d)) => Some(d),
            _ => None,
        }
    }
    fn edit_data(&self) -> Option<&EditData> {
        match self.payload(ComponentType::Edit) {
            Some(Payload::Edit(d)) => Some(d),
            _ => None,
        }
    }
    pub fn has_curve_edit_hints(&self) -> bool {
        self.edit_data().map(|d| d.curves_edit_hints).unwrap_or(false)
    }
    pub fn has_grease_pencil_edit_hints(&self) -> bool {
        self.edit_data()
            .map(|d| d.grease_pencil_edit_hints)
            .unwrap_or(false)
    }
    pub fn has_gizmo_edit_hints(&self) -> bool {
        self.edit_data().map(|d| d.gizmo_edit_hints).unwrap_or(false)
    }

    pub fn has_pointcloud(&self) -> bool {
        self.get_pointcloud().is_some()
    }
    pub fn has_instances(&self) -> bool {
        self.get_instances()
            .map(|d| d.instances_num >= 1)
            .unwrap_or(false)
    }
    pub fn has_volume(&self) -> bool {
        self.get_volume().is_some()
    }
    pub fn has_curves(&self) -> bool {
        self.get_curves().is_some()
    }
    pub fn has_grease_pencil(&self) -> bool {
        self.get_grease_pencil().is_some()
    }

    pub fn has_realized_data(&self) -> bool {
        self.components.iter().filter_map(|c| c.as_ref()).any(|c| {
            !matches!(
                c.component_type(),
                ComponentType::Instance | ComponentType::Edit
            )
        })
    }

    pub fn is_empty(&self) -> bool {
        !(self.has_mesh()
            || self.has_curves()
            || self.has_pointcloud()
            || self.has_volume()
            || self.has_instances()
            || self.has_grease_pencil())
    }

    fn replace_payload(
        &mut self,
        component_type: ComponentType,
        payload: Option<Payload>,
        ownership: GeometryOwnershipType,
    ) {
        let Some(payload) = payload else {
            self.remove(component_type);
            return;
        };
        if let Some(existing) = self.payload(component_type) {
            if existing.id() == payload.id() && payload.id() != 0 {
                return;
            }
        }
        self.remove(component_type);
        self.get_component_for_write(component_type)
            .replace(payload, ownership);
    }

    pub fn replace_mesh(
        &mut self,
        mesh: Option<MeshData>,
        ownership: GeometryOwnershipType,
    ) {
        self.replace_payload(
            ComponentType::Mesh,
            mesh.map(Payload::Mesh),
            ownership,
        );
    }
    pub fn replace_curves(
        &mut self,
        curves: Option<CurvesData>,
        ownership: GeometryOwnershipType,
    ) {
        self.replace_payload(
            ComponentType::Curve,
            curves.map(Payload::Curves),
            ownership,
        );
    }
    pub fn replace_instances(
        &mut self,
        instances: Option<InstancesData>,
        ownership: GeometryOwnershipType,
    ) {
        self.replace_payload(
            ComponentType::Instance,
            instances.map(Payload::Instances),
            ownership,
        );
    }
    pub fn replace_pointcloud(
        &mut self,
        pointcloud: Option<PointCloudData>,
        ownership: GeometryOwnershipType,
    ) {
        self.replace_payload(
            ComponentType::PointCloud,
            pointcloud.map(Payload::PointCloud),
            ownership,
        );
    }
    pub fn replace_volume(
        &mut self,
        volume: Option<VolumeData>,
        ownership: GeometryOwnershipType,
    ) {
        self.replace_payload(
            ComponentType::Volume,
            volume.map(Payload::Volume),
            ownership,
        );
    }
    pub fn replace_grease_pencil(
        &mut self,
        grease_pencil: Option<GreasePencilData>,
        ownership: GeometryOwnershipType,
    ) {
        self.replace_payload(
            ComponentType::GreasePencil,
            grease_pencil.map(Payload::GreasePencil),
            ownership,
        );
    }
    pub fn replace_edit_data(&mut self, edit: Option<EditData>) {
        self.replace_payload(
            ComponentType::Edit,
            edit.map(Payload::Edit),
            GeometryOwnershipType::Owned,
        );
    }

    pub fn from_mesh(mesh: MeshData, ownership: GeometryOwnershipType) -> Self {
        let mut set = Self::new();
        set.replace_mesh(Some(mesh), ownership);
        set
    }
    pub fn from_volume(volume: VolumeData, ownership: GeometryOwnershipType) -> Self {
        let mut set = Self::new();
        set.replace_volume(Some(volume), ownership);
        set
    }
    pub fn from_pointcloud(
        pointcloud: PointCloudData,
        ownership: GeometryOwnershipType,
    ) -> Self {
        let mut set = Self::new();
        set.replace_pointcloud(Some(pointcloud), ownership);
        set
    }
    pub fn from_curves(curves: CurvesData, ownership: GeometryOwnershipType) -> Self {
        let mut set = Self::new();
        set.replace_curves(Some(curves), ownership);
        set
    }
    pub fn from_instances(instances: InstancesData, ownership: GeometryOwnershipType) -> Self {
        let mut set = Self::new();
        set.replace_instances(Some(instances), ownership);
        set
    }
    /// `from_instances(std::unique_ptr<Instances>)`: owned.
    pub fn from_instances_owned(instances: InstancesData) -> Self {
        Self::from_instances(instances, GeometryOwnershipType::Owned)
    }
    pub fn from_grease_pencil(
        grease_pencil: GreasePencilData,
        ownership: GeometryOwnershipType,
    ) -> Self {
        let mut set = Self::new();
        set.replace_grease_pencil(Some(grease_pencil), ownership);
        set
    }

    pub fn get_mesh_for_write(&mut self) -> Option<&mut MeshData> {
        match self.payload_mut(ComponentType::Mesh) {
            Some(Payload::Mesh(d)) => Some(d),
            _ => None,
        }
    }
    pub fn get_pointcloud_for_write(&mut self) -> Option<&mut PointCloudData> {
        match self.payload_mut(ComponentType::PointCloud) {
            Some(Payload::PointCloud(d)) => Some(d),
            _ => None,
        }
    }
    pub fn get_volume_for_write(&mut self) -> Option<&mut VolumeData> {
        match self.payload_mut(ComponentType::Volume) {
            Some(Payload::Volume(d)) => Some(d),
            _ => None,
        }
    }
    pub fn get_curves_for_write(&mut self) -> Option<&mut CurvesData> {
        match self.payload_mut(ComponentType::Curve) {
            Some(Payload::Curves(d)) => Some(d),
            _ => None,
        }
    }
    pub fn get_instances_for_write(&mut self) -> Option<&mut InstancesData> {
        match self.payload_mut(ComponentType::Instance) {
            Some(Payload::Instances(d)) => Some(d),
            _ => None,
        }
    }
    pub fn get_grease_pencil_for_write(&mut self) -> Option<&mut GreasePencilData> {
        match self.payload_mut(ComponentType::GreasePencil) {
            Some(Payload::GreasePencil(d)) => Some(d),
            _ => None,
        }
    }
    fn edit_data_for_write(&mut self) -> Option<&mut EditData> {
        if !self.has(ComponentType::Edit) {
            return None;
        }
        match self
            .get_component_for_write(ComponentType::Edit)
            .payload
            .as_mut()
        {
            Some(Payload::Edit(d)) => Some(d),
            _ => None,
        }
    }
    pub fn curve_edit_hints_for_write(&mut self) -> Option<&mut bool> {
        self.edit_data_for_write().map(|d| &mut d.curves_edit_hints)
    }
    pub fn grease_pencil_edit_hints_for_write(&mut self) -> Option<&mut bool> {
        self.edit_data_for_write()
            .map(|d| &mut d.grease_pencil_edit_hints)
    }
    pub fn gizmo_edit_hints_for_write(&mut self) -> Option<&mut bool> {
        self.edit_data_for_write().map(|d| &mut d.gizmo_edit_hints)
    }

    pub fn count_memory(&self) -> usize {
        self.components
            .iter()
            .filter_map(|c| c.as_ref())
            .map(|c| c.count_memory())
            .sum()
    }

    /// `attribute_foreach`.
    pub fn attribute_foreach<F: FnMut(&str, AttrDomain, AttrType, ComponentType)>(
        &self,
        component_types: &[ComponentType],
        include_instances: bool,
        callback: &mut F,
    ) {
        for &component_type in component_types {
            if !self.has(component_type) {
                continue;
            }
            if let Some(attributes) = self
                .get_component(component_type)
                .and_then(|c| c.attributes())
            {
                for attribute in attributes {
                    callback(
                        &attribute.name,
                        attribute.domain,
                        attribute.data_type,
                        component_type,
                    );
                }
            }
            if component_type == ComponentType::GreasePencil {
                if let Some(grease_pencil) = self.get_grease_pencil() {
                    for drawing_attributes in &grease_pencil.drawing_attributes {
                        for attribute in drawing_attributes {
                            callback(
                                &attribute.name,
                                attribute.domain,
                                attribute.data_type,
                                component_type,
                            );
                        }
                    }
                }
            }
        }
        if include_instances && self.has_instances() {
            if let Some(instances) = self.get_instances() {
                for referenced in &instances.referenced {
                    referenced.attribute_foreach(component_types, include_instances, callback);
                }
            }
        }
    }

    /// `gather_component_types`.
    pub fn gather_component_types(
        &self,
        include_instances: bool,
        ignore_empty: bool,
    ) -> Vec<ComponentType> {
        let mut types = Vec::new();
        self.gather_component_types_recursive(include_instances, ignore_empty, &mut types);
        types
    }

    fn gather_component_types_recursive(
        &self,
        include_instances: bool,
        ignore_empty: bool,
        types: &mut Vec<ComponentType>,
    ) {
        for component in self.get_components() {
            if ignore_empty && component.is_empty() {
                continue;
            }
            if !types.contains(&component.component_type()) {
                types.push(component.component_type());
            }
        }
        if !include_instances {
            return;
        }
        if let Some(instances) = self.get_instances() {
            for referenced in &instances.referenced {
                referenced.gather_component_types_recursive(
                    include_instances,
                    ignore_empty,
                    types,
                );
            }
        }
    }

    pub fn has_bundle(&self) -> bool {
        self.bundle.is_some()
    }
    pub fn bundle(&self) -> Option<&Bundle> {
        self.bundle.as_ref()
    }
    pub fn bundle_for_write(&mut self) -> &mut Bundle {
        let bundle = self.bundle.get_or_insert_with(Bundle::create);
        bundle.shared = false;
        bundle
    }
    pub fn copy_bundle_from(&mut self, other: &GeometrySet) {
        self.bundle = other.bundle.clone();
    }
    pub fn merge_bundle_from(&mut self, other: &GeometrySet) {
        let Some(other_bundle) = other.bundle() else {
            return;
        };
        if self.bundle.is_some() {
            let other_bundle = other_bundle.clone();
            self.bundle_for_write().merge(&other_bundle);
        } else {
            self.copy_bundle_from(other);
        }
    }

    pub fn set_name(&mut self, name: impl Into<String>) {
        self.name = name.into();
    }
    pub fn name(&self) -> &str {
        &self.name
    }
}

impl fmt::Display for GeometrySet {
    /// The `operator<<` debug format.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut parts: Vec<String> = Vec::new();
        if !self.name.is_empty() {
            parts.push(format!("\"{}\"", self.name));
        }
        if let Some(mesh) = self.get_mesh() {
            parts.push(format!("{} verts", mesh.verts_num));
            parts.push(format!("{} edges", mesh.edges_num));
            parts.push(format!("{} faces", mesh.faces_num));
            parts.push(format!("{} corners", mesh.corners_num));
            if let Some(resolution) = mesh.subdiv_resolution {
                let level = resolution - 1;
                if level > 0 && (level & (level - 1)) == 0 {
                    parts.push(format!("{} subdiv levels", level.ilog2()));
                } else {
                    parts.push(format!("{} subdiv resolution", resolution));
                }
            }
        }
        if let Some(curves) = self.get_curves() {
            parts.push(format!("{} control points", curves.point_num));
            parts.push(format!("{} curves", curves.curve_num));
        }
        if let Some(grease_pencil) = self.get_grease_pencil() {
            parts.push(format!(
                "{} Grease Pencil layers",
                grease_pencil.layers_num
            ));
        }
        if let Some(pointcloud) = self.get_pointcloud() {
            parts.push(format!("{} points", pointcloud.totpoint));
        }
        if let Some(volume) = self.get_volume() {
            parts.push(format!("{} volume grids", volume.num_grids));
        }
        if self.has_instances() {
            if let Some(instances) = self.get_instances() {
                parts.push(format!("{} instances", instances.instances_num));
            }
        }
        if self.has_curve_edit_hints() {
            parts.push("curve edit hints".to_string());
        }
        write!(f, "<GeometrySet: {}>", parts.join(", "))
    }
}

/// Builtin attribute names per component type, for
/// `attribute_is_builtin_on_component_type`. Volume/Edit have none.
fn builtin_attribute_names(component_type: ComponentType) -> &'static [&'static str] {
    match component_type {
        ComponentType::Mesh => &["position", ".edge_verts", ".corner_vert", ".corner_edge"],
        ComponentType::PointCloud => &["position", "radius", "id"],
        ComponentType::Instance => &["instance_transform", "instance_reference_index"],
        ComponentType::Curve => &["position", "curve_type", "cyclic"],
        ComponentType::GreasePencil => &[],
        ComponentType::Volume | ComponentType::Edit => &[],
    }
}

/// `attribute_is_builtin_on_component_type`. Grease Pencil also checks the
/// curve component's builtins (drawing strokes).
pub fn attribute_is_builtin_on_component_type(
    component_type: ComponentType,
    name: &str,
) -> bool {
    match component_type {
        ComponentType::Volume | ComponentType::Edit => false,
        ComponentType::GreasePencil => {
            builtin_attribute_names(ComponentType::GreasePencil).contains(&name)
                || builtin_attribute_names(ComponentType::Curve).contains(&name)
        }
        _ => builtin_attribute_names(component_type).contains(&name),
    }
}

/// `GeometrySet::GatheredAttributes`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GatheredAttributes {
    pub names: Vec<String>,
    pub kinds: Vec<(AttrDomain, AttrType)>,
}

impl GatheredAttributes {
    pub fn add(&mut self, name: &str, domain: AttrDomain, data_type: AttrType) {
        if let Some(index) = self.names.iter().position(|n| n == name) {
            let (old_domain, old_type) = self.kinds[index];
            self.kinds[index] = (
                attribute_domain_highest_priority(&[old_domain, domain]),
                attribute_data_type_highest_complexity(&[old_type, data_type]),
            );
        } else {
            self.names.push(name.to_string());
            self.kinds.push((domain, data_type));
        }
    }

    pub fn gather(
        geometry_set: &GeometrySet,
        component_types: &[ComponentType],
        include_instances: bool,
    ) -> Self {
        let mut gathered = Self::default();
        geometry_set.attribute_foreach(
            component_types,
            include_instances,
            &mut |name, domain, data_type, _component| {
                gathered.add(name, domain, data_type);
            },
        );
        gathered
    }
}

/// Object types for `object_has_geometry_set_instances` (`OB_*` subset).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObjectType {
    Mesh,
    PointCloud,
    Volume,
    CurvesLegacy,
    Font,
    GreasePencil,
    Other,
}

/// `object_has_geometry_set_instances`.
pub fn object_has_geometry_set_instances(
    object_type: ObjectType,
    geometry_set: Option<&GeometrySet>,
) -> bool {
    let Some(geometry_set) = geometry_set else {
        return false;
    };
    if geometry_set.has_component(ComponentType::Instance) {
        return true;
    }
    if object_type != ObjectType::Mesh && geometry_set.has_component(ComponentType::Mesh) {
        return true;
    }
    if object_type != ObjectType::PointCloud
        && geometry_set.has_component(ComponentType::PointCloud)
    {
        return true;
    }
    if object_type != ObjectType::Volume && geometry_set.has_component(ComponentType::Volume) {
        return true;
    }
    if !matches!(object_type, ObjectType::CurvesLegacy | ObjectType::Font)
        && geometry_set.has_component(ComponentType::Curve)
    {
        return true;
    }
    if object_type != ObjectType::GreasePencil
        && geometry_set.has_component(ComponentType::GreasePencil)
    {
        return true;
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mesh(id: u64) -> MeshData {
        MeshData {
            id,
            verts_num: 8,
            edges_num: 12,
            faces_num: 6,
            corners_num: 24,
            bounds: Some(Bounds::new([-1.0; 3], [1.0; 3])),
            ..MeshData::default()
        }
    }

    #[test]
    fn replace_and_remove_mesh() {
        let mut set = GeometrySet::new();
        assert!(set.is_empty());
        set.replace_mesh(Some(mesh(1)), GeometryOwnershipType::Owned);
        assert!(set.has_mesh());
        assert!(set.has(ComponentType::Mesh));
        // Replacing with the same data is a no-op.
        set.replace_mesh(Some(mesh(1)), GeometryOwnershipType::ReadOnly);
        assert_eq!(
            set.get_component(ComponentType::Mesh).map(|c| c.ownership),
            Some(GeometryOwnershipType::Owned)
        );
        set.replace_mesh(None, GeometryOwnershipType::Owned);
        assert!(!set.has_mesh());
        assert!(set.is_empty());
    }

    #[test]
    fn keep_only_and_clear() {
        let mut set = GeometrySet::from_mesh(mesh(1), GeometryOwnershipType::Owned);
        set.replace_pointcloud(
            Some(PointCloudData {
                id: 2,
                totpoint: 5,
                ..PointCloudData::default()
            }),
            GeometryOwnershipType::Owned,
        );
        set.keep_only(&[ComponentType::PointCloud]);
        assert!(!set.has_mesh());
        assert!(set.has_pointcloud());
        set.clear();
        assert!(set.is_empty());
        assert!(set.get_components().is_empty());
    }

    #[test]
    fn bounds_merge_without_instances() {
        let mut set = GeometrySet::from_mesh(mesh(1), GeometryOwnershipType::Owned);
        set.replace_pointcloud(
            Some(PointCloudData {
                id: 2,
                totpoint: 1,
                bounds: Some(Bounds::new([0.0; 3], [3.0, 1.0, 1.0])),
                bounds_with_radius: Some(Bounds::new([-2.0; 3], [4.0; 3])),
                ..PointCloudData::default()
            }),
            GeometryOwnershipType::Owned,
        );
        let bounds = set.compute_boundbox_without_instances(false, false).unwrap();
        assert_eq!(bounds.min, [-1.0; 3]);
        assert_eq!(bounds.max, [3.0, 1.0, 1.0]);
        let bounds = set.compute_boundbox_without_instances(true, false).unwrap();
        assert_eq!(bounds.min, [-2.0; 3]);
        assert_eq!(bounds.max, [4.0; 3]);
    }

    #[test]
    fn display_format() {
        let mut data = mesh(1);
        data.subdiv_resolution = Some(5);
        let mut set = GeometrySet::from_mesh(data, GeometryOwnershipType::Owned);
        set.set_name("Cube");
        assert_eq!(
            set.to_string(),
            "<GeometrySet: \"Cube\", 8 verts, 12 edges, 6 faces, 24 corners, 2 subdiv levels>"
        );
        assert_eq!(GeometrySet::new().to_string(), "<GeometrySet: >");
    }

    #[test]
    fn ownership_and_sharing() {
        let mut set = GeometrySet::from_mesh(mesh(1), GeometryOwnershipType::ReadOnly);
        assert!(!set.owns_direct_data());
        set.ensure_owns_direct_data();
        assert!(set.owns_direct_data());
        set.replace_instances(
            Some(InstancesData {
                id: 3,
                instances_num: 2,
                ..InstancesData::default()
            }),
            GeometryOwnershipType::Owned,
        );
        set.ensure_owns_all_data();
        assert!(set.get_instances().unwrap().ensured_geometry_instances);
        assert!(set.has_instances());
        assert!(set.has_realized_data());
    }

    #[test]
    fn gathered_attributes_merge_kinds() {
        let mut gathered = GatheredAttributes::default();
        gathered.add("a", AttrDomain::Point, AttrType::Float);
        gathered.add("a", AttrDomain::Corner, AttrType::Float3);
        gathered.add("b", AttrDomain::Face, AttrType::Bool);
        assert_eq!(gathered.names, vec!["a".to_string(), "b".to_string()]);
        assert_eq!(gathered.kinds[0], (AttrDomain::Corner, AttrType::Float3));
    }

    #[test]
    fn gather_types_recurses_into_instances() {
        let inner = GeometrySet::from_curves(
            CurvesData {
                id: 4,
                point_num: 4,
                curve_num: 1,
                ..CurvesData::default()
            },
            GeometryOwnershipType::Owned,
        );
        let mut set = GeometrySet::from_mesh(mesh(1), GeometryOwnershipType::Owned);
        set.replace_instances(
            Some(InstancesData {
                id: 5,
                instances_num: 1,
                referenced: vec![inner],
                ..InstancesData::default()
            }),
            GeometryOwnershipType::Owned,
        );
        assert_eq!(
            set.gather_component_types(false, true),
            vec![ComponentType::Mesh, ComponentType::Instance]
        );
        assert_eq!(
            set.gather_component_types(true, true),
            vec![
                ComponentType::Mesh,
                ComponentType::Instance,
                ComponentType::Curve
            ]
        );
    }

    #[test]
    fn bundle_merge_and_object_check() {
        let mut a = GeometrySet::new();
        a.bundle_for_write()
            .values
            .insert("x".into(), "1".into());
        let mut b = GeometrySet::new();
        b.bundle_for_write()
            .values
            .insert("y".into(), "2".into());
        a.merge_bundle_from(&b);
        assert_eq!(a.bundle().unwrap().values.len(), 2);

        let mesh_set = GeometrySet::from_mesh(mesh(1), GeometryOwnershipType::Owned);
        assert!(!object_has_geometry_set_instances(
            ObjectType::Mesh,
            Some(&mesh_set)
        ));
        assert!(object_has_geometry_set_instances(
            ObjectType::Other,
            Some(&mesh_set)
        ));
        assert!(!object_has_geometry_set_instances(ObjectType::Mesh, None));
    }

    #[test]
    fn builtin_lookup() {
        assert!(attribute_is_builtin_on_component_type(
            ComponentType::Mesh,
            "position"
        ));
        assert!(attribute_is_builtin_on_component_type(
            ComponentType::GreasePencil,
            "position"
        ));
        assert!(!attribute_is_builtin_on_component_type(
            ComponentType::Volume,
            "position"
        ));
    }
}
