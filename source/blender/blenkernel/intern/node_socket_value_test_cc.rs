//! Tests for socket-value variants, mirroring the upstream cases:
//! scalar/field/list conversions, bundles, volume grids, and
//! unpacking lists of variants (shared, single-data, empty, and
//! bundle-element ownership).
//!
//! Self-contained: a compact local variant model implements the
//! conversion rules the tests exercise.

use std::collections::BTreeMap;
use std::rc::Rc;

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/node_socket_value_test.cc";
pub const ORIGINAL_LINES: usize = 371;
pub const STATUS: &str = "written-partial: tests run against a local variant/field/list/bundle/grid model instead of CPPType registry, FN fields, GList and OpenVDB grids";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Base {
    Int,
    Float,
    String,
    Bundle,
    Geometry,
    GridFloat,
    GridInt,
    AnyGrid,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Single {
    Int(i32),
    Float(f32),
    Text(String),
    Bundle(Rc<Bundle>),
    Geometry,
    Grid { base: Base, background: f64 },
}
impl Single {
    fn base(&self) -> Base {
        match self {
            Single::Int(_) => Base::Int,
            Single::Float(_) => Base::Float,
            Single::Text(_) => Base::String,
            Single::Bundle(_) => Base::Bundle,
            Single::Geometry => Base::Geometry,
            Single::Grid { base, .. } => *base,
        }
    }
    fn convert(&self, dst: Base) -> Option<Single> {
        if self.base() == dst || (dst == Base::AnyGrid && matches!(self, Single::Grid { .. })) {
            return Some(self.clone());
        }
        Some(match (self, dst) {
            (Single::Float(v), Base::Int) => Single::Int(*v as i32),
            (Single::Int(v), Base::Float) => Single::Float(*v as f32),
            (Single::Grid { background, .. }, Base::GridFloat) => {
                Single::Grid { base: Base::GridFloat, background: *background }
            }
            (Single::Grid { background, .. }, Base::GridInt) => {
                Single::Grid { base: Base::GridInt, background: *background }
            }
            _ => return None,
        })
    }
    fn default_for(base: Base) -> Single {
        match base {
            Base::Int => Single::Int(0),
            Base::Float => Single::Float(0.0),
            Base::String => Single::Text(String::new()),
            Base::Bundle => Single::Bundle(Rc::new(Bundle::default())),
            Base::Geometry => Single::Geometry,
            Base::GridFloat | Base::AnyGrid => {
                Single::Grid { base: Base::GridFloat, background: 0.0 }
            }
            Base::GridInt => Single::Grid { base: Base::GridInt, background: 0.0 },
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Bundle {
    pub items: BTreeMap<String, Variant>,
}
impl Bundle {
    pub fn lookup_int(&self, key: &str) -> Option<i32> {
        match self.items.get(key).map(|v| &v.storage) {
            Some(Storage::Single(Single::Int(v))) => Some(*v),
            _ => None,
        }
    }
    pub fn lookup_float(&self, key: &str) -> Option<f32> {
        match self.items.get(key).map(|v| &v.storage) {
            Some(Storage::Single(Single::Float(v))) => Some(*v),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Field {
    Constant(Single),
    Index,
    ConvertedIndex { base: Base },
}
impl Field {
    pub fn depends_on_input(&self) -> bool {
        !matches!(self, Field::Constant(_))
    }
    pub fn base(&self) -> Base {
        match self {
            Field::Constant(single) => single.base(),
            Field::Index => Base::Int,
            Field::ConvertedIndex { base } => *base,
        }
    }
    pub fn evaluate(&self, size: usize) -> Vec<Single> {
        (0..size)
            .map(|i| match self {
                Field::Constant(single) => single.clone(),
                Field::Index => Single::Int(i as i32),
                Field::ConvertedIndex { base } => {
                    Single::Int(i as i32).convert(*base).unwrap_or(Single::Int(i as i32))
                }
            })
            .collect()
    }
    fn evaluate_constant(&self) -> Single {
        match self {
            Field::Constant(single) => single.clone(),
            Field::Index => Single::Int(0),
            Field::ConvertedIndex { base } => Single::default_for(*base),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ListData {
    Empty,
    Single { element: Variant, size: usize },
    Array { elements: Vec<Variant>, shared: bool },
}

#[derive(Clone, Debug, PartialEq)]
pub struct List {
    pub element_base: Option<Base>, // None = list of variants
    pub data: ListData,
}
impl List {
    pub fn from_singles(singles: Vec<Single>) -> Self {
        let base = singles.first().map(|s| s.base());
        Self {
            element_base: base,
            data: ListData::Array {
                elements: singles.into_iter().map(Variant::from_single).collect(),
                shared: false,
            },
        }
    }
    pub fn from_variants(variants: Vec<Variant>) -> Self {
        Self {
            element_base: None,
            data: ListData::Array { elements: variants, shared: false },
        }
    }
    pub fn from_single_variant(element: Variant, size: usize) -> Self {
        Self { element_base: None, data: ListData::Single { element, size } }
    }
    pub fn empty_variant_list() -> Self {
        Self { element_base: None, data: ListData::Empty }
    }
    pub fn size(&self) -> usize {
        match &self.data {
            ListData::Empty => 0,
            ListData::Single { size, .. } => *size,
            ListData::Array { elements, .. } => elements.len(),
        }
    }
    pub fn is_mutable(&self) -> bool {
        !matches!(&self.data, ListData::Array { shared: true, .. })
    }
    fn elements(&self) -> Vec<Variant> {
        match &self.data {
            ListData::Empty => Vec::new(),
            ListData::Single { element, size } => vec![element.clone(); *size],
            ListData::Array { elements, .. } => elements.clone(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Storage {
    Empty,
    Single(Single),
    Field(Field),
    List(Option<Box<List>>),
    Grid(Option<Single>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Request {
    Single(Base),
    Field(Base),
    AnyField,
    List(Base),
    Grid(Base),
    AnyGrid,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Variant {
    pub storage: Storage,
}
impl Default for Variant {
    fn default() -> Self {
        Self { storage: Storage::Empty }
    }
}
impl Variant {
    pub fn from_single(single: Single) -> Self {
        Self { storage: Storage::Single(single) }
    }
    pub fn from_int(value: i32) -> Self {
        Self::from_single(Single::Int(value))
    }
    pub fn from_list(list: List) -> Self {
        Self { storage: Storage::List(Some(Box::new(list))) }
    }
    pub fn is_field(&self) -> bool {
        matches!(self.storage, Storage::Field(_))
    }
    pub fn get_int(&self) -> Option<i32> {
        match &self.storage {
            Storage::Single(Single::Int(v)) => Some(*v),
            _ => None,
        }
    }
    pub fn get_float(&self) -> Option<f32> {
        match &self.storage {
            Storage::Single(Single::Float(v)) => Some(*v),
            _ => None,
        }
    }

    fn try_convert(&mut self, request: Request) -> bool {
        let converted = match (&self.storage, request) {
            (Storage::Single(single), Request::Single(base)) => {
                single.convert(base).map(Storage::Single)
            }
            (Storage::Single(single), Request::AnyField) => {
                Some(Storage::Field(Field::Constant(single.clone())))
            }
            (Storage::Single(single), Request::Field(base)) => single
                .convert(base)
                .map(|s| Storage::Field(Field::Constant(s))),
            (Storage::Field(field), Request::Single(base)) => {
                field.evaluate_constant().convert(base).map(Storage::Single)
            }
            (Storage::Field(Field::Constant(single)), Request::Field(base)) => single
                .convert(base)
                .map(|s| Storage::Field(Field::Constant(s))),
            (Storage::Field(Field::Index), Request::Field(Base::Int)) => {
                Some(Storage::Field(Field::Index))
            }
            (Storage::Field(Field::Index), Request::Field(base)) => {
                Some(Storage::Field(Field::ConvertedIndex { base }))
            }
            (Storage::Field(field), Request::AnyField) => {
                Some(Storage::Field(field.clone()))
            }
            (Storage::List(None), Request::List(_)) => Some(Storage::List(None)),
            (Storage::List(Some(list)), Request::List(base)) => {
                convert_list(list, base).map(|l| Storage::List(Some(Box::new(l))))
            }
            (Storage::Grid(grid), Request::AnyGrid) => Some(Storage::Grid(grid.clone())),
            (Storage::Grid(Some(single)), Request::Grid(base)) => {
                single.convert(base).map(|s| Storage::Grid(Some(s)))
            }
            (Storage::Grid(None), Request::Grid(_)) => Some(Storage::Grid(None)),
            (Storage::Single(single @ Single::Grid { .. }), Request::Grid(base)) => {
                single.convert(base).map(|s| Storage::Grid(Some(s)))
            }
            (Storage::Single(single @ Single::Grid { .. }), Request::AnyGrid) => {
                Some(Storage::Grid(Some(single.clone())))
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

    /// Convert or fall back to the destination default.
    pub fn ensure(&mut self, request: Request) {
        if !self.try_convert(request) {
            self.storage = match request {
                Request::Single(base) => Storage::Single(Single::default_for(base)),
                Request::Field(base) => {
                    Storage::Field(Field::Constant(Single::default_for(base)))
                }
                Request::AnyField => {
                    Storage::Field(Field::Constant(Single::Float(0.0)))
                }
                Request::List(_) => Storage::List(None),
                Request::Grid(_) | Request::AnyGrid => Storage::Grid(None),
            };
        }
    }

    pub fn extract_list(&mut self, base: Base) -> Option<List> {
        self.ensure(Request::List(base));
        match std::mem::replace(&mut self.storage, Storage::Empty) {
            Storage::List(list) => list.map(|l| *l),
            _ => None,
        }
    }
}

fn convert_list(list: &List, base: Base) -> Option<List> {
    if list.element_base == Some(base) {
        return Some(list.clone());
    }
    if list.size() == 0 {
        return Some(List { element_base: Some(base), data: ListData::Empty });
    }
    let mut elements = Vec::with_capacity(list.size());
    for mut element in list.elements() {
        element.ensure(Request::Single(base));
        elements.push(element);
    }
    Some(List {
        element_base: Some(base),
        data: ListData::Array { elements, shared: !list.is_mutable() },
    })
}

fn list_singles(list: &List) -> Vec<Single> {
    list.elements()
        .into_iter()
        .map(|v| match v.storage {
            Storage::Single(single) => single,
            _ => Single::Int(0),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simple_int() {
        let mut value = Variant::default();
        value.ensure(Request::Single(Base::Int));
        value.storage = Storage::Single(Single::Int(5));
        assert_eq!(value.get_int(), Some(5));
    }

    #[test]
    fn float_to_int() {
        let mut value = Variant::from_single(Single::Float(5.3));
        assert_eq!(value.get_int(), None);
        value.ensure(Request::Single(Base::Int));
        assert_eq!(value.get_int(), Some(5));
    }

    #[test]
    fn int_to_fields() {
        let mut value = Variant::from_int(23);
        value.ensure(Request::Field(Base::Int));
        let Storage::Field(field) = &value.storage else { panic!() };
        assert!(!field.depends_on_input());
        assert_eq!(field.evaluate(1), vec![Single::Int(23)]);

        let mut value = Variant::from_int(23);
        value.ensure(Request::Field(Base::Float));
        let Storage::Field(field) = &value.storage else { panic!() };
        assert_eq!(field.evaluate(1), vec![Single::Float(23.0)]);

        let mut value = Variant::from_int(23);
        value.ensure(Request::AnyField);
        let Storage::Field(field) = &value.storage else { panic!() };
        assert_eq!(field.base(), Base::Int);
        assert_eq!(field.evaluate(1), vec![Single::Int(23)]);
    }

    #[test]
    fn constant_field_to_single() {
        let mut value = Variant {
            storage: Storage::Field(Field::Constant(Single::Int(42))),
        };
        value.ensure(Request::Single(Base::Int));
        assert_eq!(value.get_int(), Some(42));
        let mut value = Variant {
            storage: Storage::Field(Field::Constant(Single::Int(42))),
        };
        value.ensure(Request::Single(Base::Float));
        assert_eq!(value.get_float(), Some(42.0));
        let mut value = Variant {
            storage: Storage::Field(Field::Constant(Single::Int(42))),
        };
        value.ensure(Request::Field(Base::Float));
        let Storage::Field(field) = &value.storage else { panic!() };
        assert!(!field.depends_on_input());
        assert_eq!(field.evaluate(1), vec![Single::Float(42.0)]);
    }

    #[test]
    fn index_field_to_float_field() {
        let mut value = Variant { storage: Storage::Field(Field::Index) };
        value.ensure(Request::Field(Base::Float));
        let Storage::Field(field) = &value.storage else { panic!() };
        assert!(field.depends_on_input());
        assert_eq!(
            field.evaluate(5),
            vec![
                Single::Float(0.0),
                Single::Float(1.0),
                Single::Float(2.0),
                Single::Float(3.0),
                Single::Float(4.0)
            ]
        );
    }

    #[test]
    fn lists() {
        let mut value = Variant::from_list(List::from_singles(vec![
            Single::Int(1),
            Single::Int(2),
            Single::Int(3),
            Single::Int(4),
            Single::Int(5),
        ]));
        let list = value.extract_list(Base::Int).unwrap();
        assert_eq!(list.size(), 5);
        assert_eq!(list_singles(&list)[4], Single::Int(5));

        let mut value = Variant::from_list(List::from_singles(vec![
            Single::Int(1),
            Single::Int(2),
        ]));
        let list = value.extract_list(Base::Float).unwrap();
        assert_eq!(list_singles(&list), vec![Single::Float(1.0), Single::Float(2.0)]);

        // No implicit single -> list conversion.
        let mut value = Variant::from_int(42);
        assert!(value.extract_list(Base::Int).is_none());
    }

    #[test]
    fn simple_string_and_bundle() {
        let mut value = Variant::from_single(Single::Text("Hello World!".into()));
        value.ensure(Request::Single(Base::String));
        assert_eq!(value.storage, Storage::Single(Single::Text("Hello World!".into())));

        let mut bundle = Bundle::default();
        bundle.items.insert("A".into(), Variant::from_int(42));
        bundle.items.insert("B".into(), Variant::from_single(Single::Float(42.0)));
        let mut value = Variant::from_single(Single::Bundle(Rc::new(bundle)));
        value.ensure(Request::Single(Base::Bundle));
        let Storage::Single(Single::Bundle(bundle)) = &value.storage else { panic!() };
        assert_eq!(bundle.lookup_int("A"), Some(42));
        assert_eq!(bundle.lookup_float("B"), Some(42.0));
    }

    #[test]
    fn volume_grids() {
        let mut value = Variant {
            storage: Storage::Grid(Some(Single::Grid { base: Base::GridFloat, background: 0.0 })),
        };
        value.ensure(Request::AnyGrid);
        assert!(matches!(value.storage, Storage::Grid(Some(_))));

        // Grid -> single has no conversion: default 0.
        let mut value = Variant {
            storage: Storage::Grid(Some(Single::Grid { base: Base::GridFloat, background: 1.0 })),
        };
        value.ensure(Request::Single(Base::Int));
        assert_eq!(value.get_int(), Some(0));

        // Single -> grid has no conversion: null grid.
        let mut value = Variant::from_int(42);
        value.ensure(Request::AnyGrid);
        assert_eq!(value.storage, Storage::Grid(None));

        // Int grid -> float grid keeps the background.
        let mut value = Variant {
            storage: Storage::Grid(Some(Single::Grid { base: Base::GridInt, background: 42.0 })),
        };
        value.ensure(Request::Grid(Base::GridFloat));
        assert_eq!(
            value.storage,
            Storage::Grid(Some(Single::Grid { base: Base::GridFloat, background: 42.0 }))
        );
    }

    #[test]
    fn variant_list_to_int_list_shared_and_owned() {
        let items = vec![
            Variant::from_int(2),
            Variant::from_single(Single::Float(3.8)),
            Variant { storage: Storage::Field(Field::Constant(Single::Int(5))) },
        ];
        let mut shared = Variant::from_list(List::from_variants(items));
        if let Storage::List(Some(list)) = &mut shared.storage {
            if let ListData::Array { shared: flag, .. } = &mut list.data {
                *flag = true;
            }
        }
        let mut copy = shared.clone();
        let list = copy.extract_list(Base::Int).unwrap();
        assert_eq!(
            list_singles(&list),
            vec![Single::Int(2), Single::Int(3), Single::Int(5)]
        );
        // Shared source untouched.
        let Storage::List(Some(orig)) = &shared.storage else { panic!() };
        assert_eq!(orig.element_base, None);
        assert_eq!(orig.size(), 3);
        assert_eq!(orig.elements()[0].get_int(), Some(2));
        assert_eq!(orig.elements()[1].get_float(), Some(3.8));
        assert!(orig.elements()[2].is_field());
        // Owned unpack also works.
        let list = shared.extract_list(Base::Int).unwrap();
        assert_eq!(list_singles(&list)[1], Single::Int(3));
    }

    #[test]
    fn variant_list_single_data_and_empty() {
        let element = Variant::from_single(Single::Text("hi".into()));
        let mut value = Variant::from_list(List::from_single_variant(element, 3));
        let list = value.extract_list(Base::String).unwrap();
        assert_eq!(list.size(), 3);
        assert!(list_singles(&list).iter().all(|s| *s == Single::Text("hi".into())));

        let mut value = Variant::from_list(List::empty_variant_list());
        let list = value.extract_list(Base::Geometry).unwrap();
        assert_eq!(list.size(), 0);
    }

    #[test]
    fn variant_list_to_bundle_list_preserves_ownership() {
        let mut bundle = Bundle::default();
        bundle.items.insert("A".into(), Variant::from_int(42));
        let items = vec![Variant::from_single(Single::Bundle(Rc::new(bundle)))];
        let mut value = Variant::from_list(List::from_variants(items));
        let list = value.extract_list(Base::Bundle).unwrap();
        assert_eq!(list.size(), 1);
        assert!(list.is_mutable());
        let singles = list_singles(&list);
        let Single::Bundle(bundle) = &singles[0] else { panic!() };
        assert_eq!(bundle.lookup_int("A"), Some(42));
    }
}
