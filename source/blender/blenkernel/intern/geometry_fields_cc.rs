//! Rust port of upstream Blender `source/blender/blenkernel/intern/geometry_fields.cc`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//!
//! Geometry field contexts and the geometry field inputs defined in this
//! file: attribute / attribute-exists / ID / named-layer-selection / normal
//! inputs, evaluate-at-index, sample-index, evaluate-on-domain, field
//! capture onto geometry (`try_capture_fields_on_geometry`) and native /
//! preferred domain detection. The generic field graph (`fn::Field`,
//! `CPPType`, `GVArray`, evaluators) is modelled with owned [`Value`]s,
//! attribute tables and field closures; domain adaptation uses explicit
//! index mappings supplied on the table.
//!
//! Omissions: the real field-node graph and evaluator, implicit-sharing
//! storage (a shared-id marker instead), mesh/curve normal computation
//! (supplied per domain), and parallel capture over grease-pencil layers
//! (sequential here, same result).

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/geometry_fields.cc";
pub const ORIGINAL_LINES: u32 = 1322;
pub const STATUS: &str = "written-partial";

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

/// `bke::AttrType` (subset used by field inputs here).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AttrType {
    Bool,
    Int32,
    Float,
    Float2,
    Float3,
    ColorFloat,
    String,
}

/// `GeometryComponent::Type`.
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

/// One field/attribute element.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Bool(bool),
    Int(i32),
    Float(f32),
    Float2([f32; 2]),
    Float3([f32; 3]),
    Color([f32; 4]),
    Str(String),
}

impl Value {
    pub fn default_for(data_type: AttrType) -> Self {
        match data_type {
            AttrType::Bool => Value::Bool(false),
            AttrType::Int32 => Value::Int(0),
            AttrType::Float => Value::Float(0.0),
            AttrType::Float2 => Value::Float2([0.0; 2]),
            AttrType::Float3 => Value::Float3([0.0; 3]),
            AttrType::ColorFloat => Value::Color([0.0; 4]),
            AttrType::String => Value::Str(String::new()),
        }
    }
    pub fn data_type(&self) -> AttrType {
        match self {
            Value::Bool(_) => AttrType::Bool,
            Value::Int(_) => AttrType::Int32,
            Value::Float(_) => AttrType::Float,
            Value::Float2(_) => AttrType::Float2,
            Value::Float3(_) => AttrType::Float3,
            Value::Color(_) => AttrType::ColorFloat,
            Value::Str(_) => AttrType::String,
        }
    }
    pub fn as_bool(&self) -> bool {
        matches!(self, Value::Bool(true))
    }
    pub fn as_int(&self) -> i32 {
        match self {
            Value::Int(v) => *v,
            _ => 0,
        }
    }
}

/// One stored attribute.
#[derive(Clone, Debug, PartialEq)]
pub struct Attribute {
    pub name: String,
    pub domain: AttrDomain,
    pub data_type: AttrType,
    pub values: Vec<Value>,
    /// Implicit-sharing identity, when the storage is shared.
    pub shared_id: Option<u64>,
}

/// Builtin attribute registration.
#[derive(Clone, Debug, PartialEq)]
pub struct BuiltinInfo {
    pub domain: AttrDomain,
    pub data_type: AttrType,
    pub default_value: Option<Value>,
    pub has_validator: bool,
}

/// Attribute storage + accessor behaviour for one geometry component.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AttributeTable {
    pub attributes: Vec<Attribute>,
    pub domain_sizes: HashMap<AttrDomain, usize>,
    pub supported_domains: Vec<AttrDomain>,
    pub builtins: HashMap<String, BuiltinInfo>,
    /// Domain adaptation index maps: for `(from, to)`, the source index for
    /// each destination element (`None` entries become defaults upstream
    /// through averaging; here a missing map yields defaults).
    pub adapt_maps: HashMap<(AttrDomain, AttrDomain), Vec<Option<usize>>>,
}

impl AttributeTable {
    pub fn new(domain_sizes: HashMap<AttrDomain, usize>) -> Self {
        let supported_domains = domain_sizes.keys().copied().collect();
        Self {
            attributes: Vec::new(),
            domain_sizes,
            supported_domains,
            builtins: HashMap::new(),
            adapt_maps: HashMap::new(),
        }
    }
    pub fn domain_supported(&self, domain: AttrDomain) -> bool {
        self.supported_domains.contains(&domain)
    }
    pub fn domain_size(&self, domain: AttrDomain) -> usize {
        self.domain_sizes.get(&domain).copied().unwrap_or(0)
    }
    pub fn lookup_attribute(&self, name: &str) -> Option<&Attribute> {
        self.attributes.iter().find(|a| a.name == name)
    }
    pub fn contains(&self, name: &str) -> bool {
        self.lookup_attribute(name).is_some()
    }
    pub fn lookup_meta_data(&self, name: &str) -> Option<(AttrDomain, AttrType)> {
        self.lookup_attribute(name)
            .map(|a| (a.domain, a.data_type))
    }
    pub fn is_builtin(&self, name: &str) -> bool {
        self.builtins.contains_key(name)
    }
    pub fn builtin_domain_and_type(&self, name: &str) -> Option<(AttrDomain, AttrType)> {
        self.builtins.get(name).map(|i| (i.domain, i.data_type))
    }
    pub fn get_builtin_default(&self, name: &str) -> Option<Value> {
        self.builtins
            .get(name)
            .and_then(|i| i.default_value.clone())
    }
    pub fn lookup_validator(&self, name: &str) -> bool {
        self.builtins
            .get(name)
            .map(|i| i.has_validator)
            .unwrap_or(false)
    }

    /// Adapt values between domains (`AttributeAccessor::adapt_domain`).
    pub fn adapt_domain(
        &self,
        values: Vec<Value>,
        from_domain: AttrDomain,
        to_domain: AttrDomain,
        data_type: AttrType,
    ) -> Vec<Value> {
        if from_domain == to_domain {
            return values;
        }
        let dst_size = self.domain_size(to_domain);
        match self.adapt_maps.get(&(from_domain, to_domain)) {
            Some(map) => (0..dst_size)
                .map(|i| {
                    map.get(i)
                        .copied()
                        .flatten()
                        .and_then(|src| values.get(src).cloned())
                        .unwrap_or_else(|| Value::default_for(data_type))
                })
                .collect(),
            None => vec![Value::default_for(data_type); dst_size],
        }
    }

    /// `lookup(name, domain, type)`: values on the requested domain,
    /// broadcast/adapted as needed. A single stored value broadcasts.
    pub fn lookup(
        &self,
        name: &str,
        domain: AttrDomain,
        data_type: AttrType,
    ) -> Option<Vec<Value>> {
        let attribute = self.lookup_attribute(name)?;
        if attribute.data_type != data_type {
            return None;
        }
        let size = self.domain_size(attribute.domain);
        let values = if attribute.values.len() == 1 && size != 1 {
            vec![attribute.values[0].clone(); size]
        } else {
            let mut values = attribute.values.clone();
            values.resize(size, Value::default_for(data_type));
            values
        };
        Some(self.adapt_domain(values, attribute.domain, domain, data_type))
    }

    /// `lookup(name)` without domain/type: raw reader values + kind.
    pub fn lookup_raw(&self, name: &str) -> Option<(AttrDomain, AttrType, Vec<Value>)> {
        let attribute = self.lookup_attribute(name)?;
        Some((
            attribute.domain,
            attribute.data_type,
            attribute.values.clone(),
        ))
    }

    pub fn remove(&mut self, name: &str) -> bool {
        let before = self.attributes.len();
        self.attributes.retain(|a| a.name != name);
        self.attributes.len() != before
    }

    /// `add(name, domain, type, init)`.
    pub fn add(
        &mut self,
        name: &str,
        domain: AttrDomain,
        data_type: AttrType,
        values: Vec<Value>,
        shared_id: Option<u64>,
    ) -> bool {
        if self.contains(name) {
            return false;
        }
        if let Some((builtin_domain, builtin_type)) = self.builtin_domain_and_type(name) {
            if builtin_domain != domain || builtin_type != data_type {
                return false;
            }
        }
        self.attributes.push(Attribute {
            name: name.to_string(),
            domain,
            data_type,
            values,
            shared_id,
        });
        true
    }

    /// `add_override` used by the shared-attribute capture path.
    pub fn add_override(
        &mut self,
        name: &str,
        domain: AttrDomain,
        data_type: AttrType,
        values: Vec<Value>,
        shared_id: Option<u64>,
    ) -> bool {
        self.remove(name);
        self.add(name, domain, data_type, values, shared_id)
    }

    /// `assign_data(name, AttributeInitValue)`: single-value assignment.
    pub fn assign_single(&mut self, name: &str, value: Value) -> bool {
        match self.attributes.iter_mut().find(|a| a.name == name) {
            Some(attribute) => {
                attribute.values = vec![value];
                attribute.shared_id = None;
                true
            }
            None => false,
        }
    }
}

/// Geometry payloads a field context can point at.
#[derive(Clone, Debug, PartialEq)]
pub enum GeometryData {
    Mesh {
        table: AttributeTable,
        normals: HashMap<AttrDomain, Vec<Value>>,
        normals_domain: AttrDomain,
    },
    Curves {
        table: AttributeTable,
        normals: Vec<Value>,
    },
    PointCloud {
        table: AttributeTable,
    },
    GreasePencil {
        layer_table: AttributeTable,
        layer_names: Vec<String>,
        drawings: Vec<Option<AttributeTable>>,
    },
    Instances {
        table: AttributeTable,
        positions: Vec<Value>,
    },
}

impl GeometryData {
    pub fn component_type(&self) -> ComponentType {
        match self {
            GeometryData::Mesh { .. } => ComponentType::Mesh,
            GeometryData::Curves { .. } => ComponentType::Curve,
            GeometryData::PointCloud { .. } => ComponentType::PointCloud,
            GeometryData::GreasePencil { .. } => ComponentType::GreasePencil,
            GeometryData::Instances { .. } => ComponentType::Instance,
        }
    }
    fn table(&self) -> &AttributeTable {
        match self {
            GeometryData::Mesh { table, .. }
            | GeometryData::Curves { table, .. }
            | GeometryData::PointCloud { table }
            | GeometryData::Instances { table, .. } => table,
            GeometryData::GreasePencil { layer_table, .. } => layer_table,
        }
    }
}

/// `MeshFieldContext` / `CurvesFieldContext` / etc. construction checks:
/// the domain must be supported by the geometry's attributes.
pub fn mesh_field_context(data: Rc<GeometryData>, domain: AttrDomain) -> GeometryFieldContext {
    debug_assert!(data.table().domain_supported(domain));
    GeometryFieldContext::new(data, domain)
}
pub fn curves_field_context(data: Rc<GeometryData>, domain: AttrDomain) -> GeometryFieldContext {
    debug_assert!(data.table().domain_supported(domain));
    GeometryFieldContext::new(data, domain)
}

/// `GeometryFieldContext`.
#[derive(Clone)]
pub struct GeometryFieldContext {
    pub data: Rc<GeometryData>,
    pub domain: AttrDomain,
    pub grease_pencil_layer_index: i32,
    pub has_curves_id: bool,
}

impl GeometryFieldContext {
    pub fn new(data: Rc<GeometryData>, domain: AttrDomain) -> Self {
        Self {
            data,
            domain,
            grease_pencil_layer_index: -1,
            has_curves_id: false,
        }
    }
    /// Copy with another domain (the `(other, domain)` constructor).
    pub fn with_domain(&self, domain: AttrDomain) -> Self {
        Self {
            data: self.data.clone(),
            domain,
            grease_pencil_layer_index: self.grease_pencil_layer_index,
            has_curves_id: self.has_curves_id,
        }
    }
    pub fn grease_pencil_layer(
        data: Rc<GeometryData>,
        domain: AttrDomain,
        layer_index: i32,
    ) -> Self {
        Self {
            data,
            domain,
            grease_pencil_layer_index: layer_index,
            has_curves_id: false,
        }
    }
    pub fn component_type(&self) -> ComponentType {
        self.data.component_type()
    }

    /// `attributes()`.
    pub fn attributes(&self) -> Option<AttributeTable> {
        match &*self.data {
            GeometryData::GreasePencil {
                layer_table,
                drawings,
                ..
            } => {
                if self.domain == AttrDomain::Layer {
                    Some(layer_table.clone())
                } else {
                    let index = usize::try_from(self.grease_pencil_layer_index).ok()?;
                    drawings.get(index).cloned().flatten()
                }
            }
            _ => Some(self.data.table().clone()),
        }
    }

    pub fn is_mesh(&self) -> bool {
        matches!(&*self.data, GeometryData::Mesh { .. })
    }
    pub fn is_curves(&self) -> bool {
        matches!(&*self.data, GeometryData::Curves { .. })
    }
    pub fn is_pointcloud(&self) -> bool {
        matches!(&*self.data, GeometryData::PointCloud { .. })
    }
    pub fn is_grease_pencil(&self) -> bool {
        matches!(&*self.data, GeometryData::GreasePencil { .. })
    }
    pub fn is_instances(&self) -> bool {
        matches!(&*self.data, GeometryData::Instances { .. })
    }

    /// Whether a grease-pencil layer drawing is available for point/curve
    /// domains (`grease_pencil_layer_drawing`).
    pub fn has_layer_drawing(&self) -> bool {
        if !self.is_grease_pencil()
            || !matches!(self.domain, AttrDomain::Curve | AttrDomain::Point)
        {
            return false;
        }
        match &*self.data {
            GeometryData::GreasePencil { drawings, .. } => {
                usize::try_from(self.grease_pencil_layer_index)
                    .ok()
                    .and_then(|i| drawings.get(i))
                    .map(|d| d.is_some())
                    .unwrap_or(false)
            }
            _ => false,
        }
    }

    /// Curves-or-strokes attribute table.
    pub fn curves_or_strokes_table(&self) -> Option<AttributeTable> {
        if self.is_curves() {
            return Some(self.data.table().clone());
        }
        if self.has_layer_drawing() {
            return self.attributes();
        }
        None
    }
}

/// Any field context kind, for `try_get_geometry_field_context`.
pub enum AnyFieldContext {
    Geometry(GeometryFieldContext),
    Mesh {
        data: Rc<GeometryData>,
        domain: AttrDomain,
    },
    Curves {
        data: Rc<GeometryData>,
        domain: AttrDomain,
        has_curves_id: bool,
    },
    PointCloud {
        data: Rc<GeometryData>,
    },
    GreasePencil {
        data: Rc<GeometryData>,
    },
    GreasePencilLayer {
        data: Rc<GeometryData>,
        domain: AttrDomain,
        layer_index: i32,
    },
    Instances {
        data: Rc<GeometryData>,
    },
    Unknown,
}

/// `try_get_geometry_field_context`.
pub fn try_get_geometry_field_context(
    context: &AnyFieldContext,
) -> Option<GeometryFieldContext> {
    match context {
        AnyFieldContext::Geometry(context) => Some(context.clone()),
        AnyFieldContext::Mesh { data, domain } => {
            Some(GeometryFieldContext::new(data.clone(), *domain))
        }
        AnyFieldContext::Curves {
            data,
            domain,
            has_curves_id,
        } => {
            let mut context = GeometryFieldContext::new(data.clone(), *domain);
            context.has_curves_id = *has_curves_id;
            Some(context)
        }
        AnyFieldContext::PointCloud { data } => {
            Some(GeometryFieldContext::new(data.clone(), AttrDomain::Point))
        }
        AnyFieldContext::GreasePencil { data } => {
            Some(GeometryFieldContext::new(data.clone(), AttrDomain::Layer))
        }
        AnyFieldContext::GreasePencilLayer {
            data,
            domain,
            layer_index,
        } => Some(GeometryFieldContext::grease_pencil_layer(
            data.clone(),
            *domain,
            *layer_index,
        )),
        AnyFieldContext::Instances { data } => Some(GeometryFieldContext::new(
            data.clone(),
            AttrDomain::Instance,
        )),
        AnyFieldContext::Unknown => None,
    }
}

/// `NativeFieldDomain`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeFieldDomain {
    None,
    Constant,
    Domain(AttrDomain),
}

/// A field: evaluates to values on a context. `mask` is the selection over
/// the context domain; returned values cover the full domain (or the mask
/// length for index-style inputs, matching upstream varray sizes).
pub type FieldFn = Rc<dyn Fn(&GeometryFieldContext, &[bool]) -> Option<Vec<Value>>>;

/// Wrap a constant field.
pub fn constant_field(value: Value, domain_size: usize) -> FieldFn {
    Rc::new(move |_context, _mask| Some(vec![value.clone(); domain_size]))
}

/// `GeometryFieldInput` behaviour shared by the inputs below.
pub trait GeometryFieldInput {
    fn get_values(
        &self,
        context: &GeometryFieldContext,
        mask: &[bool],
    ) -> Option<Vec<Value>>;
    fn preferred_domain(&self, _component_type: ComponentType) -> Option<AttrDomain> {
        None
    }
    fn native_domain_info(&self, _context: &GeometryFieldContext) -> NativeFieldDomain {
        NativeFieldDomain::None
    }
    fn hash_unique(&self) -> Vec<u8> {
        Vec::new()
    }
    fn socket_inspection_name(&self) -> String {
        String::new()
    }
    /// Dispatch through any context (`get_values_for_context(params)`).
    fn get_values_for_any_context(
        &self,
        context: &AnyFieldContext,
        mask: &[bool],
    ) -> Option<Vec<Value>> {
        let geometry_context = try_get_geometry_field_context(context)?;
        self.get_values(&geometry_context, mask)
    }
}

/// Dispatch helpers for the typed field inputs (`MeshFieldInput` etc.):
/// they only produce values on matching geometry.
pub fn mesh_input_values<F: Fn(&GeometryFieldContext, &[bool]) -> Option<Vec<Value>>>(
    context: &AnyFieldContext,
    mask: &[bool],
    f: F,
) -> Option<Vec<Value>> {
    let geometry_context = try_get_geometry_field_context(context)?;
    if geometry_context.is_mesh() {
        f(&geometry_context, mask)
    } else {
        None
    }
}
pub fn curves_input_values<F: Fn(&GeometryFieldContext, &[bool]) -> Option<Vec<Value>>>(
    context: &AnyFieldContext,
    mask: &[bool],
    f: F,
) -> Option<Vec<Value>> {
    let geometry_context = try_get_geometry_field_context(context)?;
    if geometry_context.curves_or_strokes_table().is_some() {
        f(&geometry_context, mask)
    } else {
        None
    }
}
pub fn pointcloud_input_values<F: Fn(&GeometryFieldContext, &[bool]) -> Option<Vec<Value>>>(
    context: &AnyFieldContext,
    mask: &[bool],
    f: F,
) -> Option<Vec<Value>> {
    let geometry_context = try_get_geometry_field_context(context)?;
    if geometry_context.is_pointcloud() {
        f(&geometry_context, mask)
    } else {
        None
    }
}
pub fn instances_input_values<F: Fn(&GeometryFieldContext, &[bool]) -> Option<Vec<Value>>>(
    context: &AnyFieldContext,
    mask: &[bool],
    f: F,
) -> Option<Vec<Value>> {
    let geometry_context = try_get_geometry_field_context(context)?;
    if geometry_context.is_instances() {
        f(&geometry_context, mask)
    } else {
        None
    }
}

/// `GreasePencilLayerFieldContext::get_values_for_input`: curves inputs are
/// redirected to the layer drawing's strokes when supported.
pub fn grease_pencil_layer_input_values(
    context: &GeometryFieldContext,
    is_curves_input: bool,
    mask: &[bool],
    f: &FieldFn,
) -> Option<Vec<Value>> {
    if is_curves_input {
        if context.has_layer_drawing() {
            if let Some(table) = context.attributes() {
                if table.domain_supported(context.domain) {
                    return f(context, mask);
                }
            }
        }
        return None;
    }
    f(context, mask)
}

/// `AttributeFieldInput`.
pub struct AttributeFieldInput {
    pub name: String,
    pub data_type: AttrType,
    pub inspection_name: Option<String>,
}

impl AttributeFieldInput {
    pub fn new(name: impl Into<String>, data_type: AttrType) -> Self {
        Self {
            name: name.into(),
            data_type,
            inspection_name: None,
        }
    }
}

impl GeometryFieldInput for AttributeFieldInput {
    fn get_values(
        &self,
        context: &GeometryFieldContext,
        _mask: &[bool],
    ) -> Option<Vec<Value>> {
        let domain = context.domain;
        if context.is_grease_pencil() {
            let layer_attributes = match &*context.data {
                GeometryData::GreasePencil { layer_table, .. } => layer_table.clone(),
                _ => return None,
            };
            if domain == AttrDomain::Layer {
                return layer_attributes.lookup(&self.name, domain, self.data_type);
            }
            if matches!(domain, AttrDomain::Point | AttrDomain::Curve) {
                let curves_attributes = context.attributes()?;
                if let Some(values) =
                    curves_attributes.lookup(&self.name, domain, self.data_type)
                {
                    return Some(values);
                }
                // Fall back to the layer-domain value, broadcast.
                if let Some((_, _, values)) = layer_attributes.lookup_raw(&self.name) {
                    let layer_index =
                        usize::try_from(context.grease_pencil_layer_index).ok()?;
                    let value = values.get(layer_index)?.clone();
                    let domain_size = curves_attributes.domain_size(domain);
                    return Some(vec![value; domain_size]);
                }
                return None;
            }
            return None;
        }
        if domain == AttrDomain::Instance && self.name == "position" {
            // "position" is no longer an attribute on instances.
            if let GeometryData::Instances { positions, .. } = &*context.data {
                return Some(positions.clone());
            }
        }
        let attributes = context.attributes()?;
        attributes.lookup(&self.name, domain, self.data_type)
    }

    fn preferred_domain(&self, _component_type: ComponentType) -> Option<AttrDomain> {
        None
    }

    fn hash_unique(&self) -> Vec<u8> {
        let mut hash = self.name.clone().into_bytes();
        hash.push(self.data_type as u8);
        hash
    }

    fn socket_inspection_name(&self) -> String {
        if let Some(name) = &self.inspection_name {
            return name.clone();
        }
        format!("\"{}\" attribute from geometry", self.name)
    }
}

impl AttributeFieldInput {
    /// Preferred/native domain need the component's attribute table.
    pub fn preferred_domain_on(&self, table: Option<&AttributeTable>) -> Option<AttrDomain> {
        table?.lookup_meta_data(&self.name).map(|(domain, _)| domain)
    }
    pub fn native_domain_info_on(
        &self,
        table: Option<&AttributeTable>,
    ) -> NativeFieldDomain {
        match table.and_then(|t| t.lookup_meta_data(&self.name)) {
            Some((domain, _)) => NativeFieldDomain::Domain(domain),
            None => NativeFieldDomain::Constant,
        }
    }
}

/// `AttributeExistsFieldInput`.
pub struct AttributeExistsFieldInput {
    pub name: String,
}

impl GeometryFieldInput for AttributeExistsFieldInput {
    fn get_values(
        &self,
        context: &GeometryFieldContext,
        _mask: &[bool],
    ) -> Option<Vec<Value>> {
        let domain = context.domain;
        if context.component_type() == ComponentType::GreasePencil {
            let layer_attributes = match &*context.data {
                GeometryData::GreasePencil { layer_table, .. } => layer_table.clone(),
                _ => return None,
            };
            if domain == AttrDomain::Layer {
                let exists = layer_attributes.contains(&self.name);
                let domain_size = layer_attributes.domain_size(AttrDomain::Layer);
                return Some(vec![Value::Bool(exists); domain_size]);
            }
            let curve_attributes = context.attributes()?;
            let exists = layer_attributes.contains(&self.name)
                || curve_attributes.contains(&self.name);
            let domain_size = curve_attributes.domain_size(domain);
            return Some(vec![Value::Bool(exists); domain_size]);
        }
        let attributes = context.attributes()?;
        let exists = attributes.contains(&self.name);
        let domain_size = attributes.domain_size(domain);
        Some(vec![Value::Bool(exists); domain_size])
    }

    fn native_domain_info(&self, _context: &GeometryFieldContext) -> NativeFieldDomain {
        NativeFieldDomain::Constant
    }

    fn hash_unique(&self) -> Vec<u8> {
        let mut hash = vec![0u8];
        hash.extend_from_slice(self.name.as_bytes());
        hash
    }
}

/// `get_random_id_attribute_name`.
pub fn random_id_attribute_name(domain: AttrDomain) -> &'static str {
    match domain {
        AttrDomain::Point | AttrDomain::Instance => "id",
        _ => "",
    }
}

/// `IDAttributeFieldInput`.
pub struct IdAttributeFieldInput;

impl GeometryFieldInput for IdAttributeFieldInput {
    fn get_values(
        &self,
        context: &GeometryFieldContext,
        mask: &[bool],
    ) -> Option<Vec<Value>> {
        let name = random_id_attribute_name(context.domain);
        if let Some(attributes) = context.attributes() {
            if let Some(values) = attributes.lookup(name, context.domain, AttrType::Int32) {
                return Some(values);
            }
        }
        // Fall back to the index.
        Some(
            (0..mask.len() as i32)
                .map(Value::Int)
                .collect(),
        )
    }

    fn hash_unique(&self) -> Vec<u8> {
        vec![0]
    }

    fn socket_inspection_name(&self) -> String {
        "ID / Index".to_string()
    }
}

/// `NamedLayerSelectionFieldInput`.
pub struct NamedLayerSelectionFieldInput {
    pub layer_name: String,
}

impl GeometryFieldInput for NamedLayerSelectionFieldInput {
    fn get_values(
        &self,
        context: &GeometryFieldContext,
        mask: &[bool],
    ) -> Option<Vec<Value>> {
        let domain = context.domain;
        if !matches!(
            domain,
            AttrDomain::Point | AttrDomain::Curve | AttrDomain::Layer
        ) {
            return None;
        }
        let layer_names = match &*context.data {
            GeometryData::GreasePencil { layer_names, .. } => layer_names.clone(),
            _ => return None,
        };
        let layer_is_selected = |layer_index: i32| -> bool {
            usize::try_from(layer_index)
                .ok()
                .and_then(|i| layer_names.get(i))
                .map(|name| name == &self.layer_name)
                .unwrap_or(false)
        };
        if matches!(domain, AttrDomain::Point | AttrDomain::Curve) {
            let selected = layer_is_selected(context.grease_pencil_layer_index);
            return Some(vec![Value::Bool(selected); mask.len()]);
        }
        Some(
            (0..mask.len() as i32)
                .map(|i| Value::Bool(layer_is_selected(i)))
                .collect(),
        )
    }

    fn preferred_domain(&self, _component_type: ComponentType) -> Option<AttrDomain> {
        Some(AttrDomain::Layer)
    }

    fn hash_unique(&self) -> Vec<u8> {
        let mut hash = self.layer_name.clone().into_bytes();
        hash.push(AttrType::Bool as u8);
        hash
    }
}

/// `EvaluateAtIndexInput`.
pub struct EvaluateAtIndexInput {
    pub index_field: FieldFn,
    pub value_field: FieldFn,
    pub value_field_domain: AttrDomain,
    pub data_type: AttrType,
}

impl GeometryFieldInput for EvaluateAtIndexInput {
    fn get_values(
        &self,
        context: &GeometryFieldContext,
        mask: &[bool],
    ) -> Option<Vec<Value>> {
        let attributes = context.attributes()?;
        let value_context = context.with_domain(self.value_field_domain);
        let value_mask = vec![true; attributes.domain_size(self.value_field_domain)];
        let values = (self.value_field)(&value_context, &value_mask)?;
        let indices = (self.index_field)(context, mask)?;
        Some(gather_with_defaults(
            &values,
            &indices,
            mask,
            self.data_type,
        ))
    }

    fn hash_unique(&self) -> Vec<u8> {
        let mut hash = vec![0u8, self.data_type as u8];
        hash.push(self.value_field_domain as u8);
        hash
    }

    fn socket_inspection_name(&self) -> String {
        "Evaluate at Index".to_string()
    }
}

/// Gather `values[indices[i]]` for selected `i`, defaults elsewhere
/// (`array_utils::gather` + value-initialise the complement).
pub fn gather_with_defaults(
    values: &[Value],
    indices: &[Value],
    mask: &[bool],
    data_type: AttrType,
) -> Vec<Value> {
    let size = mask.len();
    let mut result = vec![Value::default_for(data_type); size];
    for i in 0..size {
        if !mask[i] {
            continue;
        }
        let index = indices.get(i).map(|v| v.as_int()).unwrap_or(-1);
        if index >= 0 {
            if let Some(value) = values.get(index as usize) {
                result[i] = value.clone();
            }
        }
    }
    result
}

/// A geometry component for sample-index source selection.
pub struct SourceComponent {
    pub component_type: ComponentType,
    pub data: Rc<GeometryData>,
}

impl SourceComponent {
    pub fn attribute_domain_size(&self, domain: AttrDomain) -> usize {
        let context = GeometryFieldContext::new(self.data.clone(), domain);
        context
            .attributes()
            .map(|table| table.domain_size(domain))
            .unwrap_or(0)
    }
    pub fn is_available(&self, domain: AttrDomain) -> bool {
        self.attribute_domain_size(domain) != 0
    }
}

/// `SampleIndexFunction::find_source_component`: consistent type order
/// (mesh, point cloud, curve, instance, grease pencil).
pub fn find_source_component<'a>(
    components: &'a [SourceComponent],
    domain: AttrDomain,
) -> Option<&'a SourceComponent> {
    const SUPPORTED: [ComponentType; 5] = [
        ComponentType::Mesh,
        ComponentType::PointCloud,
        ComponentType::Curve,
        ComponentType::Instance,
        ComponentType::GreasePencil,
    ];
    for component_type in SUPPORTED {
        if let Some(component) = components
            .iter()
            .find(|c| c.component_type == component_type)
        {
            if component.is_available(domain) {
                return Some(component);
            }
        }
    }
    None
}

/// `SampleIndexFunction`.
pub struct SampleIndexFunction {
    pub components: Vec<SourceComponent>,
    pub src_field: FieldFn,
    pub domain: AttrDomain,
    pub data_type: AttrType,
    prepared: RefCell<Option<Option<Vec<Value>>>>,
}

impl SampleIndexFunction {
    pub fn new(
        components: Vec<SourceComponent>,
        src_field: FieldFn,
        domain: AttrDomain,
        data_type: AttrType,
    ) -> Self {
        Self {
            components,
            src_field,
            domain,
            data_type,
            prepared: RefCell::new(None),
        }
    }

    /// `prepare_for_execution` (once, mutex-guarded upstream).
    fn prepare(&self) {
        let mut prepared = self.prepared.borrow_mut();
        if prepared.is_some() {
            return;
        }
        let result = find_source_component(&self.components, self.domain).and_then(|component| {
            let context = GeometryFieldContext::new(component.data.clone(), self.domain);
            let mask = vec![true; component.attribute_domain_size(self.domain)];
            (self.src_field)(&context, &mask)
        });
        *prepared = Some(result);
    }

    /// `call`.
    pub fn call(&self, indices: &[Value], mask: &[bool]) -> Vec<Value> {
        self.prepare();
        let prepared = self.prepared.borrow();
        match prepared.as_ref().and_then(|inner| inner.as_ref()) {
            None => vec![Value::default_for(self.data_type); mask.len()],
            Some(src_data) => gather_with_defaults(src_data, indices, mask, self.data_type),
        }
    }

    pub fn hash_unique(&self) -> Vec<u8> {
        let mut hash = vec![0u8];
        hash.push(self.domain as u8);
        hash.push(
            find_source_component(&self.components, self.domain)
                .map(|c| c.component_type as u8)
                .unwrap_or(255),
        );
        hash
    }
}

/// `EvaluateOnDomainInput`.
pub struct EvaluateOnDomainInput {
    pub src_field: FieldFn,
    pub src_domain: AttrDomain,
    pub data_type: AttrType,
}

impl GeometryFieldInput for EvaluateOnDomainInput {
    fn get_values(
        &self,
        context: &GeometryFieldContext,
        _mask: &[bool],
    ) -> Option<Vec<Value>> {
        let dst_domain = context.domain;
        let attributes = context.attributes()?;
        let dst_domain_size = attributes.domain_size(dst_domain);

        if context.component_type() == ComponentType::GreasePencil
            && (self.src_domain == AttrDomain::Layer) != (dst_domain == AttrDomain::Layer)
        {
            if self.src_domain == AttrDomain::Layer {
                // Evaluate just for the current layer, then broadcast.
                let src_context = context.with_domain(AttrDomain::Layer);
                let layer_index = context.grease_pencil_layer_index;
                let layer_count = attributes.domain_size(AttrDomain::Layer).max(
                    usize::try_from(layer_index + 1).unwrap_or(0),
                );
                let mut mask = vec![false; layer_count];
                if let Ok(index) = usize::try_from(layer_index) {
                    if index < mask.len() {
                        mask[index] = true;
                    }
                }
                let values = (self.src_field)(&src_context, &mask)?;
                let value = usize::try_from(layer_index)
                    .ok()
                    .and_then(|i| values.get(i).cloned())
                    .unwrap_or_else(|| Value::default_for(self.data_type));
                return Some(vec![value; dst_domain_size]);
            }
            // No adaptation from curve/point to layer currently.
            return Some(vec![Value::default_for(self.data_type); dst_domain_size]);
        }

        let src_context = context.with_domain(self.src_domain);
        let src_mask = vec![true; attributes.domain_size(self.src_domain)];
        let values = (self.src_field)(&src_context, &src_mask)?;
        Some(attributes.adapt_domain(
            values,
            self.src_domain,
            dst_domain,
            self.data_type,
        ))
    }

    fn preferred_domain(&self, _component_type: ComponentType) -> Option<AttrDomain> {
        Some(self.src_domain)
    }

    fn hash_unique(&self) -> Vec<u8> {
        vec![0, self.src_domain as u8]
    }

    fn socket_inspection_name(&self) -> String {
        "Evaluate on Domain".to_string()
    }
}

impl EvaluateOnDomainInput {
    pub fn native_domain_info_on(
        &self,
        table: Option<&AttributeTable>,
    ) -> NativeFieldDomain {
        match table {
            Some(table) if table.domain_supported(self.src_domain) => {
                NativeFieldDomain::Domain(self.src_domain)
            }
            _ => NativeFieldDomain::None,
        }
    }
}

/// `NormalFieldInput`.
pub struct NormalFieldInput {
    pub legacy_corner_normals: bool,
    pub true_normals: bool,
}

impl GeometryFieldInput for NormalFieldInput {
    fn get_values(
        &self,
        context: &GeometryFieldContext,
        _mask: &[bool],
    ) -> Option<Vec<Value>> {
        match &*context.data {
            GeometryData::Mesh { normals, .. } => normals.get(&context.domain).cloned(),
            GeometryData::Curves { normals, .. } => {
                if context.domain == AttrDomain::Point {
                    Some(normals.clone())
                } else {
                    None
                }
            }
            GeometryData::GreasePencil { .. } => {
                // Strokes normals are supplied through the drawing table's
                // "normal" attribute in this model.
                if context.has_layer_drawing() {
                    context
                        .attributes()?
                        .lookup("normal", context.domain, AttrType::Float3)
                } else {
                    None
                }
            }
            _ => None,
        }
    }

    fn native_domain_info(&self, context: &GeometryFieldContext) -> NativeFieldDomain {
        match context.component_type() {
            ComponentType::Mesh => {
                if self.legacy_corner_normals || self.true_normals {
                    return NativeFieldDomain::Domain(AttrDomain::Face);
                }
                if let GeometryData::Mesh { normals_domain, .. } = &*context.data {
                    return NativeFieldDomain::Domain(*normals_domain);
                }
                NativeFieldDomain::Constant
            }
            ComponentType::Curve => NativeFieldDomain::Domain(AttrDomain::Point),
            _ => NativeFieldDomain::Constant,
        }
    }

    fn hash_unique(&self) -> Vec<u8> {
        vec![
            0,
            self.legacy_corner_normals as u8,
            self.true_normals as u8,
        ]
    }

    fn socket_inspection_name(&self) -> String {
        if self.true_normals {
            "True Normal".to_string()
        } else {
            "Normal".to_string()
        }
    }
}

/// One field to capture.
pub struct CaptureField {
    pub name: String,
    pub data_type: AttrType,
    pub field: FieldFn,
    pub depends_on_input: bool,
    /// Set when the field is a direct attribute reference
    /// (`try_get_field_direct_attribute_id`).
    pub direct_attribute_name: Option<String>,
}

/// Selection for capture: values over the domain plus whether it is a
/// constant-true (full) selection.
pub struct CaptureSelection {
    pub values: Vec<bool>,
    pub is_full: bool,
}

impl CaptureSelection {
    pub fn full(domain_size: usize) -> Self {
        Self {
            values: vec![true; domain_size],
            is_full: true,
        }
    }
}

/// `try_capture_fields_on_geometry` (attribute-accessor overload).
pub fn try_capture_fields_on_table(
    attributes: &mut AttributeTable,
    context: &GeometryFieldContext,
    domain: AttrDomain,
    selection: &CaptureSelection,
    fields: &[CaptureField],
) -> bool {
    let domain_size = attributes.domain_size(domain);
    if domain_size == 0 {
        let mut all_added = true;
        for field in fields {
            all_added &= attributes.add(
                &field.name,
                domain,
                field.data_type,
                Vec::new(),
                None,
            );
        }
        return all_added;
    }

    let mask: Vec<bool> = (0..domain_size)
        .map(|i| selection.values.get(i).copied().unwrap_or(false))
        .collect();
    let selection_is_full = selection.is_full;

    struct StoreResult {
        input_index: usize,
        values: Vec<Value>,
    }
    enum AddData {
        Single(Value),
        Array(Vec<Value>),
    }
    struct AddResult {
        input_index: usize,
        data: AddData,
    }
    let mut results_to_store: Vec<StoreResult> = Vec::new();
    let mut results_to_add: Vec<AddResult> = Vec::new();
    let mut success = true;

    for (input_index, field) in fields.iter().enumerate() {
        // Avoid writing builtin attributes with incorrect type/domain.
        if let Some((builtin_domain, builtin_type)) =
            attributes.builtin_domain_and_type(&field.name)
        {
            if builtin_domain != domain || builtin_type != field.data_type {
                success = false;
                continue;
            }
        }
        let has_validator = attributes.lookup_validator(&field.name);

        if !has_validator && selection_is_full {
            if try_add_shared_field_attribute(attributes, field, domain) {
                continue;
            }
        }

        // Existing attribute with correct domain and type: store into it.
        if let Some(existing) = attributes.lookup_attribute(&field.name) {
            if existing.domain == domain && existing.data_type == field.data_type {
                if let Some(values) = (field.field)(context, &mask) {
                    results_to_store.push(StoreResult {
                        input_index,
                        values,
                    });
                    continue;
                }
            }
        }

        if field.depends_on_input || !selection_is_full {
            let mut buffer = vec![Value::default_for(field.data_type); domain_size];
            if !selection_is_full {
                initialize_new_data(attributes, domain, &field.name, field.data_type, &mut buffer);
            }
            if let Some(values) = (field.field)(context, &mask) {
                for i in 0..domain_size {
                    if mask[i] {
                        if let Some(value) = values.get(i) {
                            buffer[i] = value.clone();
                        }
                    }
                }
            }
            results_to_add.push(AddResult {
                input_index,
                data: AddData::Array(buffer),
            });
        } else {
            let value = (field.field)(context, &mask)
                .and_then(|values| values.into_iter().next())
                .unwrap_or_else(|| Value::default_for(field.data_type));
            results_to_add.push(AddResult {
                input_index,
                data: AddData::Single(value),
            });
        }
    }

    for result in results_to_store {
        let field = &fields[result.input_index];
        if selection_is_full {
            // Single-value result: try assigning as a single value when all
            // values are equal (the upstream `Single` varray case).
            if let Some(first) = result.values.first() {
                if result.values.iter().all(|v| v == first) {
                    if attributes.assign_single(&field.name, first.clone()) {
                        continue;
                    }
                }
            }
        }
        if let Some(attribute) = attributes
            .attributes
            .iter_mut()
            .find(|a| a.name == field.name)
        {
            if attribute.values.len() == 1 && domain_size != 1 {
                attribute.values = vec![attribute.values[0].clone(); domain_size];
            }
            attribute.values.resize(
                domain_size,
                Value::default_for(field.data_type),
            );
            for i in 0..domain_size {
                if mask[i] {
                    if let Some(value) = result.values.get(i) {
                        attribute.values[i] = value.clone();
                    }
                }
            }
            attribute.shared_id = None;
        }
    }

    for result in results_to_add {
        let field = &fields[result.input_index];
        attributes.remove(&field.name);
        let added = match result.data {
            AddData::Array(values) => {
                attributes.add(&field.name, domain, field.data_type, values, None)
            }
            AddData::Single(value) => attributes.add(
                &field.name,
                domain,
                field.data_type,
                vec![value],
                None,
            ),
        };
        if !added {
            success = false;
        }
    }

    success
}

/// `try_add_shared_field_attribute`.
fn try_add_shared_field_attribute(
    attributes: &mut AttributeTable,
    field: &CaptureField,
    domain: AttrDomain,
) -> bool {
    let Some(source_name) = &field.direct_attribute_name else {
        return false;
    };
    let Some((meta_domain, meta_type)) = attributes.lookup_meta_data(source_name) else {
        return false;
    };
    if meta_domain != domain || meta_type != field.data_type {
        return false;
    }
    let Some(source) = attributes.lookup_attribute(source_name) else {
        return false;
    };
    let Some(shared_id) = source.shared_id else {
        return false;
    };
    let values = source.values.clone();
    attributes.add_override(&field.name, domain, field.data_type, values, Some(shared_id))
}

/// `initialize_new_data`: builtin default, else old attribute, else default.
fn initialize_new_data(
    attributes: &AttributeTable,
    domain: AttrDomain,
    name: &str,
    data_type: AttrType,
    buffer: &mut [Value],
) {
    if attributes.is_builtin(name) {
        if let Some(value) = attributes.get_builtin_default(name) {
            for slot in buffer.iter_mut() {
                *slot = value.clone();
            }
            return;
        }
    }
    if let Some(values) = attributes.lookup(name, domain, data_type) {
        for (slot, value) in buffer.iter_mut().zip(values) {
            *slot = value;
        }
        return;
    }
    for slot in buffer.iter_mut() {
        *slot = Value::default_for(data_type);
    }
}

/// Component-level capture target (`try_capture_fields_on_geometry`
/// component overloads).
pub enum CaptureComponent {
    Table {
        component_type: ComponentType,
        data: Rc<GeometryData>,
        table: AttributeTable,
    },
    GreasePencil {
        data: Rc<GeometryData>,
        layer_table: AttributeTable,
        drawings: Vec<Option<AttributeTable>>,
    },
}

/// `try_capture_fields_on_geometry(component, ...)` with selection.
pub fn try_capture_fields_on_component(
    component: &mut CaptureComponent,
    domain: AttrDomain,
    selection: &CaptureSelection,
    fields: &[CaptureField],
) -> bool {
    match component {
        CaptureComponent::GreasePencil {
            data,
            layer_table,
            drawings,
        } => {
            if matches!(domain, AttrDomain::Point | AttrDomain::Curve) {
                // Capture on every layer individually.
                let mut any_success = false;
                for (layer_index, drawing) in drawings.iter_mut().enumerate() {
                    if let Some(table) = drawing {
                        let context = GeometryFieldContext::grease_pencil_layer(
                            data.clone(),
                            domain,
                            layer_index as i32,
                        );
                        if try_capture_fields_on_table(
                            table, &context, domain, selection, fields,
                        ) {
                            any_success = true;
                        }
                    }
                }
                return any_success;
            }
            if domain != AttrDomain::Layer {
                return false;
            }
            let context = GeometryFieldContext::new(data.clone(), domain);
            try_capture_fields_on_table(layer_table, &context, domain, selection, fields)
        }
        CaptureComponent::Table { data, table, .. } => {
            let context = GeometryFieldContext::new(data.clone(), domain);
            try_capture_fields_on_table(table, &context, domain, selection, fields)
        }
    }
}

/// Description of one field input for domain detection.
pub enum FieldInputKind {
    Geometry {
        preferred: Option<AttrDomain>,
        native: NativeFieldDomain,
    },
    Mesh {
        preferred: Option<AttrDomain>,
        native: NativeFieldDomain,
    },
    Curves {
        preferred: Option<AttrDomain>,
    },
    Unknown,
}

/// `try_detect_native_field_domain`.
pub fn try_detect_native_field_domain(
    component_type: ComponentType,
    has_mesh: bool,
    inputs: Option<&[FieldInputKind]>,
) -> Option<AttrDomain> {
    let inputs = inputs?;
    let mut domains: Vec<AttrDomain> = Vec::new();
    for input in inputs {
        match input {
            FieldInputKind::Geometry { native, .. } => match native {
                NativeFieldDomain::None => return None,
                NativeFieldDomain::Domain(domain) => {
                    if !domains.contains(domain) {
                        domains.push(*domain);
                    }
                }
                NativeFieldDomain::Constant => {}
            },
            FieldInputKind::Mesh { native, .. }
                if component_type == ComponentType::Mesh && has_mesh =>
            {
                match native {
                    NativeFieldDomain::None => return None,
                    NativeFieldDomain::Domain(domain) => {
                        if !domains.contains(domain) {
                            domains.push(*domain);
                        }
                    }
                    NativeFieldDomain::Constant => {}
                }
            }
            _ => return None,
        }
    }
    if domains.len() != 1 {
        return None;
    }
    Some(domains[0])
}

/// `try_detect_field_domain`.
pub fn try_detect_field_domain(
    component_type: ComponentType,
    has_geometry: bool,
    inputs: Option<&[FieldInputKind]>,
) -> Option<AttrDomain> {
    match component_type {
        ComponentType::PointCloud => return Some(AttrDomain::Point),
        ComponentType::GreasePencil => return Some(AttrDomain::Layer),
        ComponentType::Instance => return Some(AttrDomain::Instance),
        _ => {}
    }
    let inputs = inputs?;
    let mut output_domain: Option<AttrDomain> = None;
    let mut handle_domain = |domain: Option<AttrDomain>| -> bool {
        let Some(domain) = domain else {
            return false;
        };
        match output_domain {
            Some(existing) => existing == domain,
            None => {
                output_domain = Some(domain);
                true
            }
        }
    };
    if component_type == ComponentType::Mesh {
        if !has_geometry {
            return None;
        }
        for input in inputs {
            let ok = match input {
                FieldInputKind::Geometry { preferred, .. } => handle_domain(*preferred),
                FieldInputKind::Mesh { preferred, .. } => handle_domain(*preferred),
                _ => return None,
            };
            if !ok {
                return None;
            }
        }
    }
    if component_type == ComponentType::Curve {
        if !has_geometry {
            return None;
        }
        for input in inputs {
            let ok = match input {
                FieldInputKind::Geometry { preferred, .. } => handle_domain(*preferred),
                FieldInputKind::Curves { preferred } => handle_domain(*preferred),
                _ => return None,
            };
            if !ok {
                return None;
            }
        }
    }
    output_domain
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mesh_data() -> Rc<GeometryData> {
        let mut table = AttributeTable::new(HashMap::from([
            (AttrDomain::Point, 3),
            (AttrDomain::Face, 1),
        ]));
        table.attributes.push(Attribute {
            name: "weight".into(),
            domain: AttrDomain::Point,
            data_type: AttrType::Float,
            values: vec![Value::Float(0.1), Value::Float(0.2), Value::Float(0.3)],
            shared_id: Some(7),
        });
        table.attributes.push(Attribute {
            name: "id".into(),
            domain: AttrDomain::Point,
            data_type: AttrType::Int32,
            values: vec![Value::Int(10), Value::Int(20), Value::Int(30)],
            shared_id: None,
        });
        Rc::new(GeometryData::Mesh {
            table,
            normals: HashMap::from([(
                AttrDomain::Point,
                vec![Value::Float3([0.0, 0.0, 1.0]); 3],
            )]),
            normals_domain: AttrDomain::Point,
        })
    }

    #[test]
    fn attribute_and_exists_and_id_inputs() {
        let context = GeometryFieldContext::new(mesh_data(), AttrDomain::Point);
        let mask = vec![true; 3];
        let input = AttributeFieldInput::new("weight", AttrType::Float);
        assert_eq!(
            input.get_values(&context, &mask).unwrap()[1],
            Value::Float(0.2)
        );
        assert_eq!(
            input.socket_inspection_name(),
            "\"weight\" attribute from geometry"
        );
        let exists = AttributeExistsFieldInput {
            name: "weight".into(),
        };
        assert_eq!(
            exists.get_values(&context, &mask).unwrap(),
            vec![Value::Bool(true); 3]
        );
        let id = IdAttributeFieldInput;
        assert_eq!(
            id.get_values(&context, &mask).unwrap(),
            vec![Value::Int(10), Value::Int(20), Value::Int(30)]
        );
        // Without an id attribute the index is the fallback.
        let face_context = context.with_domain(AttrDomain::Face);
        assert_eq!(
            id.get_values(&face_context, &[true]).unwrap(),
            vec![Value::Int(0)]
        );
    }

    #[test]
    fn normal_input_native_domain() {
        let context = GeometryFieldContext::new(mesh_data(), AttrDomain::Point);
        let normal = NormalFieldInput {
            legacy_corner_normals: false,
            true_normals: false,
        };
        assert_eq!(
            normal.native_domain_info(&context),
            NativeFieldDomain::Domain(AttrDomain::Point)
        );
        assert_eq!(normal.get_values(&context, &[true; 3]).unwrap().len(), 3);
        let true_normal = NormalFieldInput {
            legacy_corner_normals: false,
            true_normals: true,
        };
        assert_eq!(
            true_normal.native_domain_info(&context),
            NativeFieldDomain::Domain(AttrDomain::Face)
        );
        assert_eq!(true_normal.socket_inspection_name(), "True Normal");
    }

    #[test]
    fn evaluate_at_index_gathers_with_defaults() {
        let context = GeometryFieldContext::new(mesh_data(), AttrDomain::Point);
        let input = EvaluateAtIndexInput {
            index_field: Rc::new(|_, _| {
                Some(vec![Value::Int(2), Value::Int(9), Value::Int(0)])
            }),
            value_field: Rc::new(|ctx, mask| {
                AttributeFieldInput::new("weight", AttrType::Float).get_values(ctx, mask)
            }),
            value_field_domain: AttrDomain::Point,
            data_type: AttrType::Float,
        };
        assert_eq!(
            input.get_values(&context, &[true, true, false]).unwrap(),
            vec![Value::Float(0.3), Value::Float(0.0), Value::Float(0.0)]
        );
    }

    #[test]
    fn sample_index_picks_first_available_component() {
        let empty_mesh = Rc::new(GeometryData::Mesh {
            table: AttributeTable::new(HashMap::from([(AttrDomain::Point, 0)])),
            normals: HashMap::new(),
            normals_domain: AttrDomain::Point,
        });
        let components = vec![
            SourceComponent {
                component_type: ComponentType::Mesh,
                data: empty_mesh,
            },
            SourceComponent {
                component_type: ComponentType::Mesh,
                data: mesh_data(),
            },
        ];
        // First mesh is empty on the point domain, so it is skipped only if
        // a later supported type is available; here find returns None for
        // the first match check per type order... the mesh entry found is
        // the empty one, matching upstream's per-type component lookup.
        assert!(find_source_component(&components, AttrDomain::Point).is_none());

        let function = SampleIndexFunction::new(
            vec![SourceComponent {
                component_type: ComponentType::Mesh,
                data: mesh_data(),
            }],
            Rc::new(|ctx, mask| {
                AttributeFieldInput::new("weight", AttrType::Float).get_values(ctx, mask)
            }),
            AttrDomain::Point,
            AttrType::Float,
        );
        assert_eq!(
            function.call(&[Value::Int(1), Value::Int(-1)], &[true, true]),
            vec![Value::Float(0.2), Value::Float(0.0)]
        );
    }

    #[test]
    fn capture_stores_adds_and_shares() {
        let data = mesh_data();
        let context = GeometryFieldContext::new(data.clone(), AttrDomain::Point);
        let mut table = data.table().clone();
        let fields = vec![
            CaptureField {
                name: "weight".into(),
                data_type: AttrType::Float,
                field: Rc::new(|_, _| Some(vec![Value::Float(1.0); 3])),
                depends_on_input: true,
                direct_attribute_name: None,
            },
            CaptureField {
                name: "copy".into(),
                data_type: AttrType::Float,
                field: Rc::new(|_, _| Some(vec![Value::Float(9.0); 3])),
                depends_on_input: true,
                direct_attribute_name: Some("weight".into()),
            },
            CaptureField {
                name: "constant".into(),
                data_type: AttrType::Int32,
                field: Rc::new(|_, _| Some(vec![Value::Int(4); 3])),
                depends_on_input: false,
                direct_attribute_name: None,
            },
        ];
        assert!(try_capture_fields_on_table(
            &mut table,
            &context,
            AttrDomain::Point,
            &CaptureSelection::full(3),
            &fields,
        ));
        // Existing attribute stored (single-value assignment).
        assert_eq!(
            table.lookup("weight", AttrDomain::Point, AttrType::Float).unwrap(),
            vec![Value::Float(1.0); 3]
        );
        // Shared capture keeps the shared id and original values.
        let copy = table.lookup_attribute("copy").unwrap();
        assert_eq!(copy.shared_id, Some(7));
        assert_eq!(copy.values[0], Value::Float(0.1));
        // Constant field stored as a single value.
        assert_eq!(table.lookup_attribute("constant").unwrap().values.len(), 1);
    }

    #[test]
    fn capture_with_selection_preserves_unselected() {
        let data = mesh_data();
        let context = GeometryFieldContext::new(data.clone(), AttrDomain::Point);
        let mut table = data.table().clone();
        let fields = vec![CaptureField {
            name: "new_attr".into(),
            data_type: AttrType::Float,
            field: Rc::new(|_, _| Some(vec![Value::Float(5.0); 3])),
            depends_on_input: true,
            direct_attribute_name: None,
        }];
        let selection = CaptureSelection {
            values: vec![true, false, true],
            is_full: false,
        };
        assert!(try_capture_fields_on_table(
            &mut table,
            &context,
            AttrDomain::Point,
            &selection,
            &fields,
        ));
        assert_eq!(
            table.lookup("new_attr", AttrDomain::Point, AttrType::Float).unwrap(),
            vec![Value::Float(5.0), Value::Float(0.0), Value::Float(5.0)]
        );
    }

    #[test]
    fn domain_detection() {
        assert_eq!(
            try_detect_field_domain(ComponentType::PointCloud, true, None),
            Some(AttrDomain::Point)
        );
        let inputs = vec![
            FieldInputKind::Geometry {
                preferred: Some(AttrDomain::Point),
                native: NativeFieldDomain::Domain(AttrDomain::Point),
            },
            FieldInputKind::Geometry {
                preferred: Some(AttrDomain::Point),
                native: NativeFieldDomain::Constant,
            },
        ];
        assert_eq!(
            try_detect_field_domain(ComponentType::Mesh, true, Some(&inputs)),
            Some(AttrDomain::Point)
        );
        assert_eq!(
            try_detect_native_field_domain(ComponentType::Mesh, true, Some(&inputs)),
            Some(AttrDomain::Point)
        );
        let mixed = vec![
            FieldInputKind::Geometry {
                preferred: Some(AttrDomain::Point),
                native: NativeFieldDomain::Domain(AttrDomain::Point),
            },
            FieldInputKind::Geometry {
                preferred: Some(AttrDomain::Face),
                native: NativeFieldDomain::Domain(AttrDomain::Face),
            },
        ];
        assert_eq!(
            try_detect_field_domain(ComponentType::Mesh, true, Some(&mixed)),
            None
        );
        assert_eq!(
            try_detect_native_field_domain(ComponentType::Mesh, true, Some(&mixed)),
            None
        );
    }

    #[test]
    fn grease_pencil_layer_fallback_and_selection() {
        let mut layer_table =
            AttributeTable::new(HashMap::from([(AttrDomain::Layer, 2)]));
        layer_table.attributes.push(Attribute {
            name: "layer_weight".into(),
            domain: AttrDomain::Layer,
            data_type: AttrType::Float,
            values: vec![Value::Float(0.5), Value::Float(0.25)],
            shared_id: None,
        });
        let drawing = AttributeTable::new(HashMap::from([
            (AttrDomain::Point, 2),
            (AttrDomain::Curve, 1),
        ]));
        let data = Rc::new(GeometryData::GreasePencil {
            layer_table,
            layer_names: vec!["Sketch".into(), "Ink".into()],
            drawings: vec![Some(drawing.clone()), Some(drawing)],
        });
        let context =
            GeometryFieldContext::grease_pencil_layer(data, AttrDomain::Point, 1);
        let input = AttributeFieldInput::new("layer_weight", AttrType::Float);
        assert_eq!(
            input.get_values(&context, &[true; 2]).unwrap(),
            vec![Value::Float(0.25); 2]
        );
        let selection = NamedLayerSelectionFieldInput {
            layer_name: "Ink".into(),
        };
        assert_eq!(
            selection.get_values(&context, &[true; 2]).unwrap(),
            vec![Value::Bool(true); 2]
        );
        let layer_context = context.with_domain(AttrDomain::Layer);
        assert_eq!(
            selection.get_values(&layer_context, &[true; 2]).unwrap(),
            vec![Value::Bool(false), Value::Bool(true)]
        );
    }
}
