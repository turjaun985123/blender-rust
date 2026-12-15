//! Type-erased socket values passed between nodes: a single value, a
//! field, a list, or a volume grid, with implicit conversions between
//! compatible base types (int/float/vector/colour/bool/string...),
//! conversion to/from fields and lists, ownership of direct data, and
//! memory accounting.
//!
//! The upstream implementation is built on a runtime type registry;
//! here the value kinds are an explicit enum and conversions are a
//! match, which keeps the same observable behaviour for the supported
//! types in a self-contained file.

use std::collections::BTreeMap;
use std::rc::Rc;

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/node_socket_value.cc";
pub const ORIGINAL_LINES: usize = 750;
pub const STATUS: &str = "written-partial: OpenVDB volume-grid element conversion, full implicit-conversion registry (matrix/quaternion/menu/id-pointer types are carried opaquely), and field multi-function evaluation beyond constant/index fields need their subsystems";

/// Base (element) types that can be stored in a socket value.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BaseType {
    Float,
    Int,
    Float2,
    Float3,
    Float4,
    Int2,
    Bool,
    Int8,
    Short2,
    Color4f,
    Color4b,
    Quaternion,
    Matrix4x4,
    Menu,
    String,
    Bundle,
    Closure,
    Geometry,
    Object,
    Material,
    Image,
    Font,
    Scene,
    Sound,
    Collection,
    Texture,
    Text,
    Mask,
    SocketValue,
    VolumeGrid,
}

impl BaseType {
    /// Types that also support being wrapped in a field.
    pub fn supports_field(self) -> bool {
        matches!(
            self,
            BaseType::Float
                | BaseType::Int
                | BaseType::Float2
                | BaseType::Float3
                | BaseType::Float4
                | BaseType::Int2
                | BaseType::Bool
                | BaseType::Int8
                | BaseType::Short2
                | BaseType::Color4f
                | BaseType::Color4b
                | BaseType::Quaternion
                | BaseType::Matrix4x4
                | BaseType::Menu
                | BaseType::String
        )
    }
    pub fn size_bytes(self) -> usize {
        match self {
            BaseType::Float | BaseType::Int | BaseType::Menu => 4,
            BaseType::Bool | BaseType::Int8 => 1,
            BaseType::Float2 | BaseType::Int2 => 8,
            BaseType::Short2 => 4,
            BaseType::Float3 => 12,
            BaseType::Float4 | BaseType::Color4f | BaseType::Quaternion => 16,
            BaseType::Color4b => 4,
            BaseType::Matrix4x4 => 64,
            BaseType::String => 32,
            _ => 8,
        }
    }
}

/// The requested storage shape for a conversion.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ValueType {
    Single(BaseType),
    Field(BaseType),
    /// Field of unknown base type.
    AnyField,
    List(BaseType),
    AnyList,
    Grid(BaseType),
    AnyGrid,
}

/// One concrete element value. Opaque kinds (geometry, bundle, closure,
/// id pointers, grids) carry an ownership flag and a byte size so that
/// ownership/memory queries behave like upstream.
#[derive(Clone, Debug, PartialEq)]
pub enum Element {
    Float(f32),
    Int(i32),
    Float2([f32; 2]),
    Float3([f32; 3]),
    Float4([f32; 4]),
    Int2([i32; 2]),
    Bool(bool),
    Int8(i8),
    Short2([i16; 2]),
    Color4f([f32; 4]),
    Color4b([u8; 4]),
    Quaternion([f32; 4]),
    Matrix4x4(Box<[f32; 16]>),
    Menu(i32),
    String(String),
    Bundle(Rc<Bundle>),
    Closure { captured: Vec<SocketValueVariant>, owns_direct_data: bool },
    Geometry { owns_direct_data: bool, memory_bytes: usize },
    IdPointer { base: BaseType, id: Option<u64> },
    Grid { base: BaseType, background: f64, memory_bytes: usize },
    SocketValue(Box<SocketValueVariant>),
}

impl Element {
    pub fn base_type(&self) -> BaseType {
        match self {
            Element::Float(_) => BaseType::Float,
            Element::Int(_) => BaseType::Int,
            Element::Float2(_) => BaseType::Float2,
            Element::Float3(_) => BaseType::Float3,
            Element::Float4(_) => BaseType::Float4,
            Element::Int2(_) => BaseType::Int2,
            Element::Bool(_) => BaseType::Bool,
            Element::Int8(_) => BaseType::Int8,
            Element::Short2(_) => BaseType::Short2,
            Element::Color4f(_) => BaseType::Color4f,
            Element::Color4b(_) => BaseType::Color4b,
            Element::Quaternion(_) => BaseType::Quaternion,
            Element::Matrix4x4(_) => BaseType::Matrix4x4,
            Element::Menu(_) => BaseType::Menu,
            Element::String(_) => BaseType::String,
            Element::Bundle(_) => BaseType::Bundle,
            Element::Closure { .. } => BaseType::Closure,
            Element::Geometry { .. } => BaseType::Geometry,
            Element::IdPointer { base, .. } => *base,
            Element::Grid { .. } => BaseType::VolumeGrid,
            Element::SocketValue(_) => BaseType::SocketValue,
        }
    }

    pub fn default_for(base: BaseType) -> Element {
        match base {
            BaseType::Float => Element::Float(0.0),
            BaseType::Int => Element::Int(0),
            BaseType::Float2 => Element::Float2([0.0; 2]),
            BaseType::Float3 => Element::Float3([0.0; 3]),
            BaseType::Float4 => Element::Float4([0.0; 4]),
            BaseType::Int2 => Element::Int2([0; 2]),
            BaseType::Bool => Element::Bool(false),
            BaseType::Int8 => Element::Int8(0),
            BaseType::Short2 => Element::Short2([0; 2]),
            BaseType::Color4f => Element::Color4f([0.0, 0.0, 0.0, 1.0]),
            BaseType::Color4b => Element::Color4b([0, 0, 0, 255]),
            BaseType::Quaternion => Element::Quaternion([1.0, 0.0, 0.0, 0.0]),
            BaseType::Matrix4x4 => {
                let mut m = [0.0f32; 16];
                m[0] = 1.0;
                m[5] = 1.0;
                m[10] = 1.0;
                m[15] = 1.0;
                Element::Matrix4x4(Box::new(m))
            }
            BaseType::Menu => Element::Menu(0),
            BaseType::String => Element::String(String::new()),
            BaseType::Bundle => Element::Bundle(Rc::new(Bundle::default())),
            BaseType::Closure => {
                Element::Closure { captured: Vec::new(), owns_direct_data: true }
            }
            BaseType::Geometry => Element::Geometry { owns_direct_data: true, memory_bytes: 0 },
            BaseType::VolumeGrid => {
                Element::Grid { base: BaseType::Float, background: 0.0, memory_bytes: 0 }
            }
            BaseType::SocketValue => {
                Element::SocketValue(Box::new(SocketValueVariant::default()))
            }
            other => Element::IdPointer { base: other, id: None },
        }
    }

    fn as_scalar_f32(&self) -> Option<f32> {
        Some(match self {
            Element::Float(v) => *v,
            Element::Int(v) => *v as f32,
            Element::Bool(v) => {
                if *v {
                    1.0
                } else {
                    0.0
                }
            }
            Element::Int8(v) => *v as f32,
            Element::Menu(v) => *v as f32,
            Element::Float2(v) => v[0],
            Element::Float3(v) => v[0],
            Element::Float4(v) | Element::Color4f(v) => v[0],
            Element::Int2(v) => v[0] as f32,
            Element::Short2(v) => v[0] as f32,
            Element::Color4b(v) => v[0] as f32 / 255.0,
            _ => return None,
        })
    }

    fn components_f32(&self) -> Option<Vec<f32>> {
        Some(match self {
            Element::Float2(v) => v.to_vec(),
            Element::Float3(v) => v.to_vec(),
            Element::Float4(v) | Element::Color4f(v) | Element::Quaternion(v) => v.to_vec(),
            Element::Int2(v) => v.iter().map(|&x| x as f32).collect(),
            Element::Short2(v) => v.iter().map(|&x| x as f32).collect(),
            Element::Color4b(v) => v.iter().map(|&x| x as f32 / 255.0).collect(),
            _ => vec![self.as_scalar_f32()?],
        })
    }

    /// Implicit single-value conversion; `None` when no conversion exists.
    pub fn convert_to(&self, dst: BaseType) -> Option<Element> {
        if self.base_type() == dst {
            return Some(self.clone());
        }
        if let Element::SocketValue(inner) = self {
            let mut copy = (**inner).clone();
            return copy.try_convert(ValueType::Single(dst)).then(|| match copy.storage {
                Storage::Single(element) => element,
                _ => Element::default_for(dst),
            });
        }
        let scalar = self.as_scalar_f32();
        let converted = match dst {
            BaseType::Float => Element::Float(scalar?),
            BaseType::Int => Element::Int(scalar? as i32),
            BaseType::Bool => Element::Bool(scalar? != 0.0),
            BaseType::Int8 => Element::Int8(scalar? as i8),
            BaseType::Menu => Element::Menu(scalar? as i32),
            BaseType::Float2 | BaseType::Float3 | BaseType::Float4 | BaseType::Color4f => {
                let components = self.components_f32()?;
                let mut out = [0.0f32; 4];
                if components.len() == 1 {
                    out = [components[0]; 4];
                } else {
                    for (i, c) in components.iter().take(4).enumerate() {
                        out[i] = *c;
                    }
                }
                if dst == BaseType::Color4f && components.len() < 4 {
                    out[3] = 1.0;
                }
                match dst {
                    BaseType::Float2 => Element::Float2([out[0], out[1]]),
                    BaseType::Float3 => Element::Float3([out[0], out[1], out[2]]),
                    BaseType::Color4f => Element::Color4f(out),
                    _ => Element::Float4(out),
                }
            }
            BaseType::Int2 => {
                let c = self.components_f32()?;
                let y = if c.len() > 1 { c[1] } else { c[0] };
                Element::Int2([c[0] as i32, y as i32])
            }
            BaseType::Short2 => {
                let c = self.components_f32()?;
                let y = if c.len() > 1 { c[1] } else { c[0] };
                Element::Short2([c[0] as i16, y as i16])
            }
            BaseType::Color4b => {
                let c = self.components_f32()?;
                let mut out = [0u8; 4];
                for i in 0..4 {
                    let v = if c.len() == 1 { c[0] } else { *c.get(i).unwrap_or(&0.0) };
                    out[i] = (v.clamp(0.0, 1.0) * 255.0).round() as u8;
                }
                if c.len() < 4 {
                    out[3] = 255;
                }
                Element::Color4b(out)
            }
            BaseType::String => match self {
                Element::String(s) => Element::String(s.clone()),
                _ => return None,
            },
            _ => return None,
        };
        Some(converted)
    }

    pub fn owns_direct_data(&self) -> bool {
        match self {
            Element::Bundle(bundle) => bundle.owns_direct_data(),
            Element::Geometry { owns_direct_data, .. } => *owns_direct_data,
            Element::Closure { owns_direct_data, .. } => *owns_direct_data,
            Element::SocketValue(inner) => inner.owns_direct_data(),
            _ => true,
        }
    }

    pub fn ensure_owns_direct_data(&mut self) {
        match self {
            Element::Bundle(bundle) => {
                // Copy-on-write: only clone when shared.
                if let Some(bundle) = Rc::get_mut(bundle) {
                    bundle.ensure_owns_direct_data();
                } else {
                    let mut owned = (**bundle).clone();
                    owned.ensure_owns_direct_data();
                    *bundle = Rc::new(owned);
                }
            }
            Element::Geometry { owns_direct_data, .. } => *owns_direct_data = true,
            Element::Closure { owns_direct_data, captured } => {
                for value in captured {
                    value.ensure_owns_direct_data();
                }
                *owns_direct_data = true;
            }
            Element::SocketValue(inner) => inner.ensure_owns_direct_data(),
            _ => {}
        }
    }

    pub fn count_memory(&self, counter: &mut MemoryCounter) {
        counter.add(self.base_type().size_bytes());
        match self {
            Element::String(s) => counter.add(s.len()),
            Element::Bundle(bundle) => bundle.count_memory(counter),
            Element::Geometry { memory_bytes, .. } => counter.add(*memory_bytes),
            Element::Grid { memory_bytes, .. } => counter.add(*memory_bytes),
            Element::Closure { captured, .. } => {
                for value in captured {
                    value.count_memory(counter);
                }
            }
            Element::SocketValue(inner) => inner.count_memory(counter),
            _ => {}
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Bundle {
    pub items: BTreeMap<String, SocketValueVariant>,
}
impl Bundle {
    pub fn owns_direct_data(&self) -> bool {
        self.items.values().all(|v| v.owns_direct_data())
    }
    pub fn ensure_owns_direct_data(&mut self) {
        for value in self.items.values_mut() {
            value.ensure_owns_direct_data();
        }
    }
    pub fn count_memory(&self, counter: &mut MemoryCounter) {
        for (key, value) in &self.items {
            counter.add(key.len());
            value.count_memory(counter);
        }
    }
}

/// A field: either a constant, the index input, or an opaque
/// context-dependent expression identified by a name.
#[derive(Clone, Debug, PartialEq)]
pub enum Field {
    Constant(Element),
    Index,
    ContextDependent { base: BaseType, name: String },
}
impl Field {
    pub fn base_type(&self) -> BaseType {
        match self {
            Field::Constant(element) => element.base_type(),
            Field::Index => BaseType::Int,
            Field::ContextDependent { base, .. } => *base,
        }
    }
    pub fn depends_on_input(&self) -> bool {
        !matches!(self, Field::Constant(_))
    }
    /// Evaluate a constant field; context-dependent fields fall back to
    /// the default value, matching constant-field evaluation upstream.
    pub fn evaluate_constant(&self) -> Element {
        match self {
            Field::Constant(element) => element.clone(),
            Field::Index => Element::Int(0),
            Field::ContextDependent { base, .. } => Element::default_for(*base),
        }
    }
    pub fn evaluate_at(&self, index: usize) -> Element {
        match self {
            Field::Index => Element::Int(index as i32),
            _ => self.evaluate_constant(),
        }
    }
}

/// List storage: empty, one repeated element, or an array. The shared
/// flag models shared ownership of the array data.
#[derive(Clone, Debug, PartialEq)]
pub enum ListData {
    Empty,
    Single { element: Element, size: usize },
    Array { elements: Vec<Element>, shared: bool },
}

#[derive(Clone, Debug, PartialEq)]
pub struct List {
    pub base: BaseType,
    pub data: ListData,
}
impl List {
    pub fn new(base: BaseType) -> Self {
        Self { base, data: ListData::Empty }
    }
    pub fn from_elements(elements: Vec<Element>) -> Self {
        let base = elements.first().map_or(BaseType::Float, |e| e.base_type());
        Self { base, data: ListData::Array { elements, shared: false } }
    }
    pub fn from_single(element: Element, size: usize) -> Self {
        let base = element.base_type();
        Self { base, data: ListData::Single { element, size } }
    }
    pub fn size(&self) -> usize {
        match &self.data {
            ListData::Empty => 0,
            ListData::Single { size, .. } => *size,
            ListData::Array { elements, .. } => elements.len(),
        }
    }
    pub fn is_empty(&self) -> bool {
        self.size() == 0
    }
    pub fn elements(&self) -> Vec<Element> {
        match &self.data {
            ListData::Empty => Vec::new(),
            ListData::Single { element, size } => vec![element.clone(); *size],
            ListData::Array { elements, .. } => elements.clone(),
        }
    }
    pub fn is_mutable(&self) -> bool {
        !matches!(&self.data, ListData::Array { shared: true, .. })
    }
    pub fn owns_direct_data(&self) -> bool {
        self.elements().iter().all(|e| e.owns_direct_data())
    }
    pub fn ensure_owns_direct_data(&mut self) {
        if self.owns_direct_data() {
            return;
        }
        let mut elements = self.elements();
        for element in &mut elements {
            element.ensure_owns_direct_data();
        }
        self.data = ListData::Array { elements, shared: false };
    }
    pub fn count_memory(&self, counter: &mut MemoryCounter) {
        counter.add(self.size() * self.base.size_bytes());
        for element in self.elements() {
            element.count_memory(counter);
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub enum Storage {
    #[default]
    Empty,
    Single(Element),
    Field(Field),
    List(Option<Box<List>>),
    Grid(Option<Element>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StorageKind {
    Empty,
    Single,
    Field,
    List,
    Grid,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SocketValueVariant {
    pub storage: Storage,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct MemoryCounter {
    pub bytes: usize,
}
impl MemoryCounter {
    pub fn add(&mut self, bytes: usize) {
        self.bytes += bytes;
    }
}

impl SocketValueVariant {
    pub fn from_element(element: Element) -> Self {
        Self { storage: Storage::Single(element) }
    }
    pub fn from_field(field: Field) -> Self {
        Self { storage: Storage::Field(field) }
    }
    pub fn from_list(list: List) -> Self {
        Self { storage: Storage::List(Some(Box::new(list))) }
    }

    pub fn storage_kind(&self) -> StorageKind {
        match self.storage {
            Storage::Empty => StorageKind::Empty,
            Storage::Single(_) => StorageKind::Single,
            Storage::Field(_) => StorageKind::Field,
            Storage::List(_) => StorageKind::List,
            Storage::Grid(_) => StorageKind::Grid,
        }
    }
    pub fn is_single(&self) -> bool {
        matches!(self.storage, Storage::Single(_))
    }
    pub fn is_field(&self) -> bool {
        matches!(self.storage, Storage::Field(_))
    }
    pub fn is_list(&self) -> bool {
        matches!(self.storage, Storage::List(_))
    }
    pub fn is_volume_grid(&self) -> bool {
        matches!(self.storage, Storage::Grid(_))
    }
    pub fn has_value(&self) -> bool {
        !matches!(self.storage, Storage::Empty)
    }

    /// Initialise with the default value of the requested type.
    pub fn init_default(&mut self, value_type: ValueType) {
        self.storage = match value_type {
            ValueType::Single(base) => Storage::Single(Element::default_for(base)),
            ValueType::Field(base) => {
                Storage::Field(Field::Constant(Element::default_for(base)))
            }
            // Generic field defaults to a float field upstream.
            ValueType::AnyField => Storage::Field(Field::Constant(Element::Float(0.0))),
            ValueType::List(_) | ValueType::AnyList => Storage::List(None),
            ValueType::Grid(_) | ValueType::AnyGrid => Storage::Grid(None),
        };
    }

    pub fn is_interpretable_as(&self, value_type: ValueType) -> bool {
        match (&self.storage, value_type) {
            (Storage::Single(element), ValueType::Single(base)) => element.base_type() == base,
            (Storage::Field(_), ValueType::AnyField) => true,
            (Storage::Field(field), ValueType::Field(base)) => field.base_type() == base,
            (Storage::List(_), ValueType::AnyList) => true,
            (Storage::List(None), ValueType::List(_)) => true,
            (Storage::List(Some(list)), ValueType::List(base)) => list.base == base,
            (Storage::Grid(_), ValueType::AnyGrid) => true,
            (Storage::Grid(None), ValueType::Grid(_)) => true,
            (Storage::Grid(Some(Element::Grid { base: grid_base, .. })), ValueType::Grid(base)) => {
                *grid_base == base
            }
            _ => false,
        }
    }

    /// Convert in place; returns false (leaving the value unchanged in
    /// spirit) when no implicit conversion exists.
    pub fn try_convert(&mut self, dst: ValueType) -> bool {
        if self.is_interpretable_as(dst) {
            return true;
        }
        let converted: Option<Storage> = match (&self.storage, dst) {
            (Storage::Empty, _) => None,
            (Storage::Single(element), ValueType::Single(base)) => {
                element.convert_to(base).map(Storage::Single)
            }
            (Storage::Single(element), ValueType::AnyField) => {
                Some(Storage::Field(Field::Constant(element.clone())))
            }
            (Storage::Single(element), ValueType::Field(base)) => element
                .convert_to(base)
                .map(|e| Storage::Field(Field::Constant(e))),
            (Storage::Field(field), ValueType::Single(base)) => {
                field.evaluate_constant().convert_to(base).map(Storage::Single)
            }
            (Storage::Field(field), ValueType::Field(base)) => {
                if let Field::Constant(element) = field {
                    element.convert_to(base).map(|e| Storage::Field(Field::Constant(e)))
                } else if field.base_type().supports_field() && base.supports_field() {
                    // Non-constant fields convert lazily through an
                    // operation node; modelled as a context-dependent
                    // field of the destination type (index stays index
                    // only for int, otherwise it becomes an expression).
                    match field {
                        Field::Index if base == BaseType::Int => {
                            Some(Storage::Field(Field::Index))
                        }
                        Field::Index => Some(Storage::Field(Field::ContextDependent {
                            base,
                            name: "index".to_owned(),
                        })),
                        Field::ContextDependent { name, .. } => {
                            Some(Storage::Field(Field::ContextDependent {
                                base,
                                name: name.clone(),
                            }))
                        }
                        Field::Constant(_) => unreachable!(),
                    }
                } else {
                    None
                }
            }
            (Storage::List(None), ValueType::List(_)) => Some(Storage::List(None)),
            (Storage::List(Some(list)), ValueType::List(base)) => {
                convert_list(list, base).map(|l| Storage::List(Some(Box::new(l))))
            }
            (Storage::Grid(None), ValueType::Grid(_)) => Some(Storage::Grid(None)),
            (Storage::Grid(Some(Element::Grid { base: src, background, memory_bytes })),
             ValueType::Grid(base)) => {
                // Element conversion of grids needs OpenVDB evaluation;
                // the background value conversion is modelled here.
                let _ = src;
                Some(Storage::Grid(Some(Element::Grid {
                    base,
                    background: *background,
                    memory_bytes: *memory_bytes,
                })))
            }
            _ => None,
        };
        match converted {
            Some(storage) => {
                self.storage = storage;
                true
            }
            None => false,
        }
    }

    /// Convert, or fall back to the default value of the destination
    /// type when conversion is impossible (upstream `ensure_type`).
    pub fn ensure_type(&mut self, dst: ValueType) {
        if !self.try_convert(dst) {
            self.init_default(dst);
        }
    }

    pub fn get_if_single(&self, base: BaseType) -> Option<&Element> {
        match &self.storage {
            Storage::Single(element) if element.base_type() == base => Some(element),
            _ => None,
        }
    }

    pub fn is_context_dependent_field(&self) -> bool {
        match &self.storage {
            Storage::Field(field) => field.depends_on_input(),
            _ => false,
        }
    }

    pub fn owns_direct_data(&self) -> bool {
        match &self.storage {
            Storage::Single(element) => element.owns_direct_data(),
            Storage::List(Some(list)) => list.owns_direct_data(),
            Storage::List(None) => true,
            _ => true,
        }
    }

    pub fn ensure_owns_direct_data(&mut self) {
        if self.owns_direct_data() {
            return;
        }
        match &mut self.storage {
            Storage::Single(element) => element.ensure_owns_direct_data(),
            Storage::List(Some(list)) => list.ensure_owns_direct_data(),
            _ => {}
        }
        debug_assert!(self.owns_direct_data());
    }

    pub fn count_memory(&self, counter: &mut MemoryCounter) {
        match &self.storage {
            Storage::Empty => {}
            Storage::Single(element) => element.count_memory(counter),
            Storage::Field(field) => {
                counter.add(field.base_type().size_bytes());
            }
            Storage::List(Some(list)) => list.count_memory(counter),
            Storage::List(None) => counter.add(8),
            Storage::Grid(Some(element)) => element.count_memory(counter),
            Storage::Grid(None) => counter.add(8),
        }
    }
}

fn convert_list(list: &List, base: BaseType) -> Option<List> {
    if list.base == base {
        return Some(list.clone());
    }
    if list.is_empty() {
        return Some(List::new(base));
    }
    // Lists of socket values unpack element by element.
    let mut elements = Vec::with_capacity(list.size());
    for element in list.elements() {
        elements.push(element.convert_to(base)?);
    }
    let mut converted = List::from_elements(elements);
    converted.base = base;
    if let ListData::Array { shared, .. } = &mut converted.data {
        *shared = !list.is_mutable();
    }
    Some(converted)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn float_to_int_truncates() {
        let mut value = SocketValueVariant::from_element(Element::Float(5.3));
        assert!(value.get_if_single(BaseType::Int).is_none());
        value.ensure_type(ValueType::Single(BaseType::Int));
        assert_eq!(value.get_if_single(BaseType::Int), Some(&Element::Int(5)));
    }

    #[test]
    fn single_to_field_and_back() {
        let mut value = SocketValueVariant::from_element(Element::Int(23));
        value.ensure_type(ValueType::Field(BaseType::Float));
        assert!(value.is_field());
        assert!(!value.is_context_dependent_field());
        value.ensure_type(ValueType::Single(BaseType::Float));
        assert_eq!(value.get_if_single(BaseType::Float), Some(&Element::Float(23.0)));
    }

    #[test]
    fn int_list_to_float_list_and_no_single_to_list() {
        let list = List::from_elements(vec![Element::Int(1), Element::Int(2), Element::Int(3)]);
        let mut value = SocketValueVariant::from_list(list);
        value.ensure_type(ValueType::List(BaseType::Float));
        match &value.storage {
            Storage::List(Some(list)) => {
                assert_eq!(list.elements()[1], Element::Float(2.0));
            }
            _ => panic!("expected list"),
        }
        let mut single = SocketValueVariant::from_element(Element::Int(42));
        single.ensure_type(ValueType::List(BaseType::Int));
        assert_eq!(single.storage, Storage::List(None));
    }

    #[test]
    fn variant_list_unpacks() {
        let items = vec![
            Element::SocketValue(Box::new(SocketValueVariant::from_element(Element::Int(2)))),
            Element::SocketValue(Box::new(SocketValueVariant::from_element(Element::Float(3.8)))),
            Element::SocketValue(Box::new(SocketValueVariant::from_field(Field::Constant(
                Element::Int(5),
            )))),
        ];
        let mut value = SocketValueVariant::from_list(List::from_elements(items));
        value.ensure_type(ValueType::List(BaseType::Int));
        match &value.storage {
            Storage::List(Some(list)) => {
                assert_eq!(
                    list.elements(),
                    vec![Element::Int(2), Element::Int(3), Element::Int(5)]
                );
            }
            _ => panic!("expected list"),
        }
    }

    #[test]
    fn ownership_and_memory() {
        let mut value = SocketValueVariant::from_element(Element::Geometry {
            owns_direct_data: false,
            memory_bytes: 128,
        });
        assert!(!value.owns_direct_data());
        value.ensure_owns_direct_data();
        assert!(value.owns_direct_data());
        let mut counter = MemoryCounter::default();
        value.count_memory(&mut counter);
        assert!(counter.bytes >= 128);
    }
}
