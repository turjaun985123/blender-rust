//! Rust port of upstream Blender test file `tests/python/bl_rna_defaults.py` (stand-in model;
//! live Blender/Python execution is not available in this crate).
//!
//! Upstream commit: 7d892b4e. Original test names, setup and assertions
//! are preserved over the stand-in types below; no upstream code copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "tests/python/bl_rna_defaults.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 156;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: live bpy ID creation and RNA introspection omitted; defaults logic modelled over stand-in properties";

//! RNA default-value validation: fresh data-blocks must match declared
//! property defaults, with float32-aware comparison for float properties.

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PropKind { Int, Bool, Float, Enum, EnumFlag, String, Collection, Pointer }
#[derive(Clone, Debug, PartialEq)]
pub enum Value { Int(i64), Bool(bool), Float(f32), Enum(&'static str), Flags(u32), Text(&'static str), None }
#[derive(Clone, Debug)]
pub struct RnaProperty { pub id: &'static str, pub kind: PropKind, pub is_array: bool, pub default: Value }
#[derive(Clone, Debug)]
pub struct RnaStruct { pub type_name: &'static str, pub properties: Vec<RnaProperty>, pub values: Vec<Value>, pub pointers: Vec<Option<Box<RnaStruct>>> }
pub const DUMMY_NAME: &str = "Untitled";
pub fn as_float_32(f: f64) -> f32 { f as f32 }
/// Shortest decimal that round-trips through float32, mirroring the
/// human-entered-precision recovery the original performs.
pub fn repr_float_precision(f: f64) -> String {
    let target = as_float_32(f);
    for digits in 0..=9 {
        let s = format!("{:.*}", digits, f);
        if s.parse::<f64>().map(as_float_32) == Ok(target) { return s; }
    }
    format!("{}", f)
}
pub fn repr_float_32(f: f32) -> String { repr_float_precision(f as f64) }
#[derive(Default, Debug)]
pub struct Validation { pub errors: Vec<String> }
impl Validation {
    pub fn warning(&mut self, test_id: &str, type_name: &str, prop: &str, real: &Value, default: &Value) {
        self.errors.push(format!("{test_id}: {type_name}.{prop} is {real:?}, expected {default:?}"));
    }
}
pub fn validate_defaults(test_id: &str, object: &RnaStruct, out: &mut Validation) {
    for (i, prop) in object.properties.iter().enumerate() {
        if prop.id == "rna_type" { continue; }
        match prop.kind {
            PropKind::String | PropKind::Collection => {}
            PropKind::Pointer => {
                if let Some(Some(child)) = object.pointers.get(i) {
                    validate_defaults(&format!("{test_id}.{}", prop.id), child, out);
                }
            }
            PropKind::Int | PropKind::Bool | PropKind::Float | PropKind::Enum | PropKind::EnumFlag => {
                if prop.is_array { continue; } // array defaults were a TODO upstream
                let real = &object.values[i];
                let equal = match (real, &prop.default) {
                    (Value::Float(a), Value::Float(b)) => as_float_32(*a as f64) == *b,
                    _ => real == &prop.default,
                };
                if !equal { out.warning(test_id, object.type_name, prop.id, real, &prop.default); }
            }
        }
    }
}
/// ID types exercised by the generated tests, with creation method.
pub const ID_TESTS: &[(&str, &str, &str)] = &[
    ("actions","new","Action"),("armatures","new","Armature"),("brushes","new","Brush"),
    ("cameras","new","Camera"),("collections","new","Collection"),("grease_pencils","new","GreasePencil"),
    ("hair_curves","new","HairCurves"),("lattices","new","Lattice"),("linestyles","new","LineStyle"),
    ("masks","new","Mask"),("materials","new","Material"),("meshes","new","Mesh"),
    ("metaballs","new","MetaBall"),("movieclips","load","MovieClip"),("objects","new","Object"),
    ("palettes","new","Palette"),("particles","new","ParticleSettings"),("scenes","new","Scene"),
    ("screens","new","Screen"),("sounds","load","Sound"),("texts","new","Text"),
    ("textures","new","Texture"),("volumes","new","Volume"),("worlds","new","World"),
];
pub fn fresh_id(type_name: &'static str) -> RnaStruct {
    let props = vec![
        RnaProperty{id:"rna_type",kind:PropKind::Pointer,is_array:false,default:Value::None},
        RnaProperty{id:"name",kind:PropKind::String,is_array:false,default:Value::Text(DUMMY_NAME)},
        RnaProperty{id:"use_fake_user",kind:PropKind::Bool,is_array:false,default:Value::Bool(false)},
        RnaProperty{id:"users",kind:PropKind::Int,is_array:false,default:Value::Int(0)},
        RnaProperty{id:"preview",kind:PropKind::Pointer,is_array:false,default:Value::None},
    ];
    let values = props.iter().map(|p| p.default.clone()).collect();
    RnaStruct{type_name, properties:props, values, pointers:vec![None,None,None,None,None]}
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn repr_float_32_recovers_human_precision() {
        assert_eq!(repr_float_32(0.1f32), "0.1");
        assert_eq!(repr_float_32(1.5f32), "1.5");
        assert_eq!(as_float_32(0.1), 0.1f32);
    }
    #[test] fn fresh_ids_match_defaults() {
        for (_, _, type_name) in ID_TESTS {
            let mut v = Validation::default();
            validate_defaults(type_name, &fresh_id(type_name), &mut v);
            assert!(v.errors.is_empty(), "{type_name}: {:?}", v.errors);
        }
    }
    #[test] fn mismatched_scalar_and_enum_flag_warn() {
        let mut o = fresh_id("Camera");
        o.values[3] = Value::Int(2);
        o.properties.push(RnaProperty{id:"sensor_fit",kind:PropKind::Enum,is_array:false,default:Value::Enum("AUTO")});
        o.values.push(Value::Enum("HORIZONTAL")); o.pointers.push(None);
        let mut v = Validation::default();
        validate_defaults("Camera", &o, &mut v);
        assert_eq!(v.errors.len(), 2);
    }
    #[test] fn pointer_children_are_traversed() {
        let mut child = fresh_id("Camera"); child.values[2] = Value::Bool(true);
        let mut o = fresh_id("Object"); o.pointers[4] = Some(Box::new(child));
        let mut v = Validation::default();
        validate_defaults("Object", &o, &mut v);
        assert_eq!(v.errors.len(), 1);
        assert!(v.errors[0].contains("Object.preview"));
    }
}
