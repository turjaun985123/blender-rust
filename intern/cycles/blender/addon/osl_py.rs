//! OSL script compilation and node/camera parameter synchronisation.
//! bpy, `_cycles.osl_compile` and `oslquery` are stand-ins; socket and
//! ID-property reconciliation logic runs over those stand-ins.

pub const ORIGINAL_PATH: &str = "intern/cycles/blender/addon/osl.py";
pub const ORIGINAL_LINES: u32 = 375;
pub const STATUS: &str = "written-partial: bpy, _cycles.osl_compile and oslquery are stand-ins";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReportKind { Info, Warning, Error }
pub type Report<'a> = &'a mut dyn FnMut(ReportKind, &str);

pub trait OslCompiler {
    fn osl_compile(&mut self, input_path: &str, output_path: &str) -> bool;
}

/// Compile `.osl` to a temporary `.oso`; returns (ok, oso_path).
/// The caller owns removing the temporary file.
pub fn osl_compile(compiler: &mut dyn OslCompiler, input_path: &str,
                   report: Report) -> (bool, String) {
    let output_path = std::env::temp_dir()
        .join(format!("cycles_osl_{}.oso", std::process::id()))
        .to_string_lossy().into_owned();
    let ok = compiler.osl_compile(input_path, &output_path);
    if ok { report(ReportKind::Info, "OSL shader compilation succeeded"); }
    (ok, output_path)
}

// ---- OSL parameter model (oslquery stand-in) ----------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VecSemantics { None, Color, Point, Vector, Normal }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Aggregate { Scalar, Array, Struct }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BaseType { Int, Float, String, Other }

#[derive(Clone, Debug, PartialEq)]
pub enum ParamValue {
    None,
    Int(i64),
    Float(f64),
    Str(String),
    Tuple(Vec<f64>),
}

#[derive(Clone, Debug)]
pub struct OslParam {
    pub name: String,
    pub is_closure: bool,
    pub is_output: bool,
    pub varlen_array: bool,
    pub is_struct: bool,
    pub array_len: i32,
    pub vec_semantics: VecSemantics,
    pub aggregate: Aggregate,
    pub base_type: BaseType,
    pub value: ParamValue,
    pub metadata: Vec<(String, MetadataValue)>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum MetadataValue { Str(String), Float(f64), Int(i64) }

impl OslParam {
    pub fn metadata_str(&self, name: &str) -> Option<&str> {
        self.metadata.iter().find(|(n, _)| n == name).and_then(|(_, v)| {
            if let MetadataValue::Str(s) = v { Some(s.as_str()) } else { None }
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum SocketDefault {
    None,
    Bool(bool),
    Int(i64),
    Float(f64),
    Str(String),
    Color([f64; 4]),
    Vector(Vec<f64>),
}

/// (socket type, default) for a parameter; None type = unsupported.
pub fn shader_param_type_default(param: &OslParam, is_bool: bool)
    -> (Option<&'static str>, SocketDefault) {
    if param.is_closure {
        return (Some("NodeSocketShader"), SocketDefault::None);
    }
    match param.vec_semantics {
        VecSemantics::Color => {
            let v = if let ParamValue::Tuple(t) = &param.value {
                [t.first().copied().unwrap_or(0.0),
                 t.get(1).copied().unwrap_or(0.0),
                 t.get(2).copied().unwrap_or(0.0), 1.0]
            } else { [0.0, 0.0, 0.0, 1.0] };
            return (Some("NodeSocketColor"), SocketDefault::Color(v));
        }
        VecSemantics::Point | VecSemantics::Vector | VecSemantics::Normal => {
            let v = if let ParamValue::Tuple(t) = &param.value {
                t.clone()
            } else { Vec::new() };
            return (Some("NodeSocketVector"), SocketDefault::Vector(v));
        }
        VecSemantics::None => {}
    }
    if param.aggregate == Aggregate::Scalar {
        match param.base_type {
            BaseType::Int => {
                let v = if let ParamValue::Int(i) = param.value { i } else { 0 };
                if is_bool {
                    return (Some("NodeSocketBool"), SocketDefault::Bool(v != 0));
                }
                return (Some("NodeSocketInt"), SocketDefault::Int(v));
            }
            BaseType::Float => {
                let v = if let ParamValue::Float(f) = param.value { f } else { 0.0 };
                return (Some("NodeSocketFloat"), SocketDefault::Float(v));
            }
            BaseType::String => {
                let v = if let ParamValue::Str(s) = &param.value {
                    s.clone()
                } else { String::new() };
                return (Some("NodeSocketString"), SocketDefault::Str(v));
            }
            BaseType::Other => {}
        }
    }
    (None, SocketDefault::None)
}

#[derive(Clone, Debug, PartialEq)]
pub struct Socket {
    pub identifier: String,
    pub name: String,
    pub bl_idname: String,
    pub hide_value: bool,
    pub default_value: SocketDefault,
}

#[derive(Clone, Debug, Default)]
pub struct ShaderNode {
    pub inputs: Vec<Socket>,
    pub outputs: Vec<Socket>,
}

/// Ensure a socket matching `param` exists; returns its identifier.
/// Existing sockets of the right type are relabelled in place;
/// wrong-type sockets are removed and recreated.
pub fn shader_param_ensure(node: &mut ShaderNode, param: &OslParam)
    -> Option<String> {
    if param.varlen_array || param.is_struct || param.array_len > 1 {
        return None;
    }
    let is_bool = matches!(param.metadata_str("widget"),
        Some("boolean") | Some("checkBox"));
    let hide_value = param.value == ParamValue::None
        || param.metadata_str("widget") == Some("null");
    let label = param.metadata_str("label")
        .unwrap_or(&param.name).to_string();
    let (socket_type, default) = shader_param_type_default(param, is_bool);
    let socket_type = socket_type?;
    let sockets = if param.is_output { &mut node.outputs } else { &mut node.inputs };
    if let Some(pos) = sockets.iter().position(|s| s.identifier == param.name) {
        if sockets[pos].bl_idname != socket_type {
            sockets.remove(pos);
        } else {
            if sockets[pos].name != label { sockets[pos].name = label; }
            if !param.is_output { sockets[pos].hide_value = hide_value; }
            return Some(param.name.clone());
        }
    }
    sockets.push(Socket {
        identifier: param.name.clone(), name: label,
        bl_idname: socket_type.to_string(), hide_value,
        default_value: default,
    });
    Some(param.name.clone())
}

// ---- Custom camera ID properties ----------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DataType { Int, Float, Str, Bool }

#[derive(Clone, Debug, PartialEq)]
pub enum IdPropertyValue {
    Int(i64), Float(f64), Str(String), Bool(bool),
    IntArray(Vec<i64>), FloatArray(Vec<f64>),
    StrArray(Vec<String>), BoolArray(Vec<bool>),
}

impl IdPropertyValue {
    pub fn data_type(&self) -> DataType {
        match self {
            Self::Int(_) | Self::IntArray(_) => DataType::Int,
            Self::Float(_) | Self::FloatArray(_) => DataType::Float,
            Self::Str(_) | Self::StrArray(_) => DataType::Str,
            Self::Bool(_) | Self::BoolArray(_) => DataType::Bool,
        }
    }
    pub fn len(&self) -> usize {
        match self {
            Self::IntArray(v) => v.len(), Self::FloatArray(v) => v.len(),
            Self::StrArray(v) => v.len(), Self::BoolArray(v) => v.len(),
            _ => 1,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct IdPropertyUi {
    pub default: Option<IdPropertyValue>,
    pub subtype: Option<String>,
    pub description: Option<String>,
    pub step: Option<f64>,
    pub precision: Option<f64>,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub soft_min: Option<f64>,
    pub soft_max: Option<f64>,
    /// Mapper widget enum items: (identifier, display name, description).
    pub items: Vec<(String, String, String)>,
}

#[derive(Clone, Debug, Default)]
pub struct CustomCameraProps {
    pub values: Vec<(String, IdPropertyValue)>,
    pub ui: Vec<(String, IdPropertyUi)>,
}

impl CustomCameraProps {
    pub fn get(&self, name: &str) -> Option<&IdPropertyValue> {
        self.values.iter().find(|(n, _)| n == name).map(|(_, v)| v)
    }
    pub fn set(&mut self, name: &str, value: IdPropertyValue) {
        if let Some(slot) = self.values.iter_mut().find(|(n, _)| n == name) {
            slot.1 = value;
        } else {
            self.values.push((name.to_string(), value));
        }
    }
    pub fn remove(&mut self, name: &str) {
        self.values.retain(|(n, _)| n != name);
        self.ui.retain(|(n, _)| n != name);
    }
    pub fn keys(&self) -> Vec<String> {
        self.values.iter().map(|(n, _)| n.clone()).collect()
    }
}

fn display_name(item: &str) -> String {
    // bpy.path.display_name stand-in: title-case words, underscores out.
    item.split('_').filter(|w| !w.is_empty()).map(|word| {
        let mut chars = word.chars();
        match chars.next() {
            Some(first) => first.to_uppercase().collect::<String>()
                + &chars.as_str().to_lowercase(),
            None => String::new(),
        }
    }).collect::<Vec<_>>().join(" ")
}

/// Ensure an ID property for a camera-shader parameter; returns name.
pub fn osl_param_ensure_property(props: &mut CustomCameraProps,
                                 param: &OslParam) -> Option<String> {
    if param.is_output || param.is_closure { return None; }
    let mut datatype = match param.base_type {
        BaseType::Int => DataType::Int,
        BaseType::Float => DataType::Float,
        BaseType::String => DataType::Str,
        BaseType::Other => return None,
    };
    if datatype == DataType::Int
        && matches!(param.metadata_str("widget"),
            Some("boolean") | Some("checkBox")) {
        datatype = DataType::Bool;
    }
    let raw: Vec<ParamValue> = match &param.value {
        ParamValue::Tuple(t) => t.iter().map(|v| ParamValue::Float(*v)).collect(),
        other => vec![other.clone()],
    };
    let converted: Vec<IdPropertyValue> = raw.iter().map(|v| match datatype {
        DataType::Int => IdPropertyValue::Int(match v {
            ParamValue::Int(i) => *i,
            ParamValue::Float(f) => *f as i64,
            _ => 0,
        }),
        DataType::Float => IdPropertyValue::Float(match v {
            ParamValue::Float(f) => *f,
            ParamValue::Int(i) => *i as f64,
            _ => 0.0,
        }),
        DataType::Bool => IdPropertyValue::Bool(match v {
            ParamValue::Int(i) => *i != 0,
            ParamValue::Float(f) => *f != 0.0,
            _ => false,
        }),
        DataType::Str => IdPropertyValue::Str(match v {
            ParamValue::Str(s) => s.clone(),
            _ => String::new(),
        }),
    }).collect();
    let default = if converted.len() > 1 {
        match datatype {
            DataType::Int => IdPropertyValue::IntArray(converted.iter()
                .map(|v| if let IdPropertyValue::Int(i) = v { *i } else { 0 }).collect()),
            DataType::Float => IdPropertyValue::FloatArray(converted.iter()
                .map(|v| if let IdPropertyValue::Float(f) = v { *f } else { 0.0 }).collect()),
            DataType::Bool => IdPropertyValue::BoolArray(converted.iter()
                .map(|v| matches!(v, IdPropertyValue::Bool(true))).collect()),
            DataType::Str => IdPropertyValue::StrArray(converted.iter()
                .map(|v| if let IdPropertyValue::Str(s) = v { s.clone() }
                    else { String::new() }).collect()),
        }
    } else {
        converted.into_iter().next().unwrap_or(IdPropertyValue::Int(0))
    };
    let do_replace = match props.get(&param.name) {
        Some(current) => current.data_type() != datatype
            || current.len() != default.len(),
        None => true,
    };
    if do_replace { props.set(&param.name, default.clone()); }

    let mut ui = IdPropertyUi { default: Some(default), ..Default::default() };
    let widget = param.metadata_str("widget");
    match param.vec_semantics {
        VecSemantics::Color => ui.subtype = Some("COLOR".into()),
        VecSemantics::Point => ui.subtype = Some("TRANSLATION".into()),
        VecSemantics::Normal => ui.subtype = Some("DIRECTION".into()),
        _ => {
            if datatype == DataType::Str && widget == Some("filename") {
                ui.subtype = Some("FILE_PATH".into());
            } else if datatype == DataType::Float
                && param.metadata_str("units") == Some("radians") {
                ui.subtype = Some("ANGLE".into());
            } else if datatype == DataType::Float
                && param.metadata_str("units") == Some("m") {
                ui.subtype = Some("DISTANCE".into());
            } else if datatype == DataType::Float
                && param.metadata_str("units") == Some("mm") {
                ui.subtype = Some("DISTANCE_CAMERA".into());
            } else if datatype == DataType::Float
                && matches!(param.metadata_str("units"), Some("s") | Some("sec")) {
                ui.subtype = Some("TIME_ABSOLUTE".into());
            } else if param.metadata.iter().any(|(n, _)| n == "slider") {
                ui.subtype = Some("FACTOR".into());
            } else if datatype == DataType::Int && widget == Some("mapper") {
                let options = param.metadata_str("options").unwrap_or("");
                for option in options.split('|') {
                    let Some((item, index)) = option.split_once(':') else { continue };
                    if index.parse::<i64>().is_err() { continue; }
                    ui.items.push((index.to_string(), display_name(item),
                        String::new()));
                }
            }
        }
    }
    // Map OSL metadata names to Blender UI names.
    for (name, value) in &param.metadata {
        let number = match value {
            MetadataValue::Float(f) => Some(*f),
            MetadataValue::Int(i) => Some(*i as f64),
            MetadataValue::Str(_) => None,
        };
        match name.as_str() {
            "help" => if let MetadataValue::Str(s) = value {
                ui.description = Some(s.clone());
            },
            // Blender divides step by 100 by convention; counteract.
            "sensitivity" => ui.step = number.map(|v| v * 100.0),
            "digits" => ui.precision = number,
            "min" => ui.min = number,
            "max" => ui.max = number,
            "slidermin" => ui.soft_min = number,
            "slidermax" => ui.soft_max = number,
            _ => {}
        }
    }
    if let Some(slot) = props.ui.iter_mut().find(|(n, _)| *n == param.name) {
        slot.1 = ui;
    } else {
        props.ui.push((param.name.clone(), ui));
    }
    Some(param.name.clone())
}

// ---- Script update flows --------------------------------------------------

pub trait OslQuery {
    /// Parameters of the compiled shader; None = query failed to open.
    fn query(&mut self, oso_path: &str) -> Option<Vec<OslParam>>;
}

/// (ok, oso_path, oso_file_remove)
pub fn update_external_script(compiler: &mut dyn OslCompiler,
    report: Report, filepath: &str, script_path: &str,
    copy_file: &dyn Fn(&str, &str) -> bool) -> (bool, String, bool) {
    let (noext, ext) = match script_path.rfind('.') {
        Some(dot) => (&script_path[..dot], &script_path[dot..]),
        None => (script_path, ""),
    };
    if ext == ".oso" {
        (true, script_path.to_string(), false)
    } else if ext == ".osl" {
        let (ok, oso_path) = osl_compile(compiler, script_path, report);
        if ok {
            let dst = format!("{noext}.oso");
            if !copy_file(&oso_path, &dst) {
                report(ReportKind::Error, &format!(
                    "Failed to write .oso file next to external .osl file at {dst}"));
            }
        }
        (ok, oso_path, true)
    } else if !filepath.contains(['/', '\\']) {
        // Module in search path.
        (true, filepath.to_string(), false)
    } else {
        report(ReportKind::Error,
            "External shader script must have .osl or .oso extension, or be a module name");
        (false, String::new(), false)
    }
}

#[derive(Clone, Debug, Default)]
pub struct TextScript {
    pub filepath: String,
    pub is_in_memory: bool,
    pub is_dirty: bool,
    pub is_modified: bool,
    pub exists_on_disk: bool,
    pub contents: String,
}

/// (ok, oso_path, bytecode, bytecode_hash)
pub fn update_internal_script(compiler: &mut dyn OslCompiler,
    report: Report, script: &TextScript,
    read_file: &dyn Fn(&str) -> Option<String>)
    -> (bool, String, Option<String>, Option<String>) {
    let needs_temp = script.is_in_memory || script.is_dirty
        || script.is_modified || !script.exists_on_disk;
    let input_path = if needs_temp {
        // Text datablock contents (+ trailing newline) to a temp file.
        let path = std::env::temp_dir()
            .join(format!("cycles_osl_{}.osl", std::process::id()));
        let _ = std::fs::write(&path, format!("{}\n", script.contents));
        path.to_string_lossy().into_owned()
    } else {
        script.filepath.clone()
    };
    let (mut ok, oso_path) = osl_compile(compiler, &input_path, report);
    if needs_temp { let _ = std::fs::remove_file(&input_path); }
    let mut bytecode = None;
    let mut bytecode_hash = None;
    if ok {
        match read_file(&oso_path) {
            Some(text) => {
                bytecode_hash = Some(md5_hex(text.as_bytes()));
                bytecode = Some(text);
            }
            None => {
                report(ReportKind::Error, &format!(
                    "Cannot read OSO bytecode to store in node at '{oso_path}'"));
                ok = false;
            }
        }
    }
    (ok, oso_path, bytecode, bytecode_hash)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScriptMode { External, Internal }

pub struct ScriptNodeState {
    pub node: ShaderNode,
    pub mode: ScriptMode,
    pub filepath: String,
    pub script: Option<TextScript>,
    pub bytecode: String,
    pub bytecode_hash: String,
}

pub fn update_script_node(compiler: &mut dyn OslCompiler,
    query: &mut dyn OslQuery, report: Report, state: &mut ScriptNodeState,
    script_path: &str, copy_file: &dyn Fn(&str, &str) -> bool,
    read_file: &dyn Fn(&str) -> Option<String>,
    remove_file: &dyn Fn(&str)) -> Option<bool> {
    let (ok, oso_path, oso_file_remove) = match state.mode {
        ScriptMode::External => {
            let result = update_external_script(compiler, report,
                &state.filepath.clone(), script_path, copy_file);
            if result.0 {
                state.bytecode.clear();
                state.bytecode_hash.clear();
            }
            result
        }
        ScriptMode::Internal if state.script.is_some() => {
            let script = state.script.clone().unwrap();
            let (ok, oso_path, bytecode, hash) =
                update_internal_script(compiler, report, &script, read_file);
            if let Some(bytecode) = bytecode {
                state.bytecode = bytecode;
                state.bytecode_hash = hash.unwrap_or_default();
            }
            (ok, oso_path, false)
        }
        _ => {
            report(ReportKind::Warning,
                "No text or file specified in node, nothing to compile");
            return None;
        }
    };
    let mut ok = ok;
    if ok {
        match query.query(&oso_path) {
            Some(params) => {
                let mut used: Vec<(bool, String)> = Vec::new();
                for param in &params {
                    if let Some(id) = shader_param_ensure(&mut state.node, param) {
                        used.push((param.is_output, id));
                    }
                }
                state.node.inputs.retain(|s|
                    used.contains(&(false, s.identifier.clone())));
                state.node.outputs.retain(|s|
                    used.contains(&(true, s.identifier.clone())));
            }
            None => {
                ok = false;
                report(ReportKind::Error, &format!(
                    "OSL query failed to open {oso_path}"));
            }
        }
    } else {
        report(ReportKind::Error,
            "OSL script compilation failed, see console for errors");
    }
    if oso_file_remove { remove_file(&oso_path); }
    Some(ok)
}

pub struct CustomCameraState {
    pub props: CustomCameraProps,
    pub mode: ScriptMode,
    pub custom_filepath: String,
    pub custom_shader: Option<TextScript>,
    pub custom_bytecode: String,
    pub custom_bytecode_hash: String,
    pub update_tagged: bool,
}

pub fn update_custom_camera_shader(compiler: &mut dyn OslCompiler,
    query: &mut dyn OslQuery, report: Report,
    state: &mut CustomCameraState, script_path: &str,
    copy_file: &dyn Fn(&str, &str) -> bool,
    read_file: &dyn Fn(&str) -> Option<String>,
    remove_file: &dyn Fn(&str)) -> Option<bool> {
    let (ok, oso_path, oso_file_remove) = match state.mode {
        ScriptMode::External => update_external_script(compiler, report,
            &state.custom_filepath.clone(), script_path, copy_file),
        ScriptMode::Internal if state.custom_shader.is_some() => {
            let script = state.custom_shader.clone().unwrap();
            let (ok, oso_path, bytecode, hash) =
                update_internal_script(compiler, report, &script, read_file);
            if let Some(bytecode) = bytecode {
                state.custom_bytecode = bytecode;
                state.custom_bytecode_hash = hash.unwrap_or_default();
                state.update_tagged = true;
            }
            (ok, oso_path, false)
        }
        _ => {
            report(ReportKind::Warning,
                "No text or file specified in node, nothing to compile");
            return None;
        }
    };
    let mut ok = ok;
    if ok {
        match query.query(&oso_path) {
            Some(params) => {
                let mut used = Vec::new();
                for param in &params {
                    if let Some(name) =
                        osl_param_ensure_property(&mut state.props, param) {
                        used.push(name);
                    }
                }
                for key in state.props.keys() {
                    if !used.contains(&key) { state.props.remove(&key); }
                }
            }
            None => {
                ok = false;
                report(ReportKind::Error, &format!(
                    "OSL query failed to open {oso_path}"));
            }
        }
    } else {
        report(ReportKind::Error,
            "Custom Camera shader compilation failed, see console for errors");
    }
    if oso_file_remove { remove_file(&oso_path); }
    Some(ok)
}

/// MD5 hex digest (bytecode change detection, not security).
pub fn md5_hex(data: &[u8]) -> String {
    const SHIFTS: [u32; 64] = [
        7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22,
        5, 9, 14, 20, 5, 9, 14, 20, 5, 9, 14, 20, 5, 9, 14, 20,
        4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23,
        6, 10, 15, 21, 6, 10, 15, 21, 6, 10, 15, 21, 6, 10, 15, 21,
    ];
    let mut message = data.to_vec();
    let bit_len = (data.len() as u64).wrapping_mul(8);
    message.push(0x80);
    while message.len() % 64 != 56 { message.push(0); }
    message.extend_from_slice(&bit_len.to_le_bytes());
    let (mut a0, mut b0, mut c0, mut d0) =
        (0x67452301u32, 0xefcdab89u32, 0x98badcfeu32, 0x10325476u32);
    for chunk in message.chunks_exact(64) {
        let mut words = [0u32; 16];
        for i in 0..16 {
            words[i] = u32::from_le_bytes(
                [chunk[i * 4], chunk[i * 4 + 1], chunk[i * 4 + 2], chunk[i * 4 + 3]]);
        }
        let (mut a, mut b, mut c, mut d) = (a0, b0, c0, d0);
        for i in 0..64 {
            let (f, g) = match i / 16 {
                0 => ((b & c) | (!b & d), i),
                1 => ((d & b) | (!d & c), (5 * i + 1) % 16),
                2 => (b ^ c ^ d, (3 * i + 5) % 16),
                _ => (c ^ (b | !d), (7 * i) % 16),
            };
            let k = (((i as f64 + 1.0).sin().abs()) * 4294967296.0) as u32;
            let tmp = d;
            d = c; c = b;
            b = b.wrapping_add(
                a.wrapping_add(f).wrapping_add(k).wrapping_add(words[g])
                    .rotate_left(SHIFTS[i]));
            a = tmp;
        }
        a0 = a0.wrapping_add(a); b0 = b0.wrapping_add(b);
        c0 = c0.wrapping_add(c); d0 = d0.wrapping_add(d);
    }
    [a0, b0, c0, d0].iter()
        .flat_map(|w| w.to_le_bytes())
        .map(|byte| format!("{byte:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn param(name: &str, base: BaseType, value: ParamValue) -> OslParam {
        OslParam { name: name.into(), is_closure: false, is_output: false,
            varlen_array: false, is_struct: false, array_len: 0,
            vec_semantics: VecSemantics::None, aggregate: Aggregate::Scalar,
            base_type: base, value, metadata: Vec::new() }
    }
    #[test]
    fn socket_ensure_and_cleanup() {
        let mut node = ShaderNode::default();
        let mut p = param("roughness", BaseType::Float, ParamValue::Float(0.5));
        assert_eq!(shader_param_ensure(&mut node, &p).as_deref(),
            Some("roughness"));
        assert_eq!(node.inputs[0].bl_idname, "NodeSocketFloat");
        p.base_type = BaseType::Int;
        p.value = ParamValue::Int(2);
        shader_param_ensure(&mut node, &p);
        assert_eq!(node.inputs.len(), 1);
        assert_eq!(node.inputs[0].bl_idname, "NodeSocketInt");
        let mut closure = param("surface", BaseType::Other, ParamValue::None);
        closure.is_closure = true; closure.is_output = true;
        shader_param_ensure(&mut node, &closure);
        assert_eq!(node.outputs[0].bl_idname, "NodeSocketShader");
    }
    #[test]
    fn property_ensure() {
        let mut props = CustomCameraProps::default();
        let mut p = param("fov", BaseType::Float, ParamValue::Float(1.0));
        p.metadata = vec![
            ("units".into(), MetadataValue::Str("radians".into())),
            ("sensitivity".into(), MetadataValue::Float(0.01)),
            ("min".into(), MetadataValue::Float(0.1)),
        ];
        assert_eq!(osl_param_ensure_property(&mut props, &p).as_deref(),
            Some("fov"));
        let ui = &props.ui[0].1;
        assert_eq!(ui.subtype.as_deref(), Some("ANGLE"));
        assert_eq!(ui.step, Some(1.0));
        assert_eq!(ui.min, Some(0.1));
    }
    #[test]
    fn md5_known_vector() {
        assert_eq!(md5_hex(b"abc"), "900150983cd24fb0d6963f7d28e17f72");
        assert_eq!(md5_hex(b""), "d41d8cd98f00b204e9800998ecf8427e");
    }
}
