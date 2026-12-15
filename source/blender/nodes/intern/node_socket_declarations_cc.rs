//! Rust port of `source/blender/nodes/intern/node_socket_declarations.cc`: per-type socket declarations (build/matches/can-connect).
pub const ORIGINAL_PATH: &str = "source/blender/nodes/intern/node_socket_declarations.cc";
pub const ORIGINAL_LINES: u32 = 1241;
pub const STATUS: &str = "written-partial: DNA socket storage represented by built-socket records; defaults, matching and connect tables implemented";
/// Socket datatypes verified against DNA_node_types.h.
pub mod sock {
    pub const CUSTOM: i32 = -1; pub const FLOAT: i32 = 0; pub const VECTOR: i32 = 1;
    pub const RGBA: i32 = 2; pub const SHADER: i32 = 3; pub const BOOLEAN: i32 = 4;
    pub const INT: i32 = 6; pub const STRING: i32 = 7; pub const OBJECT: i32 = 8;
    pub const IMAGE: i32 = 9; pub const GEOMETRY: i32 = 10; pub const COLLECTION: i32 = 11;
    pub const MATERIAL: i32 = 13; pub const ROTATION: i32 = 14; pub const MENU: i32 = 15;
    pub const MATRIX: i32 = 16; pub const BUNDLE: i32 = 17; pub const CLOSURE: i32 = 18;
    pub const INT_VECTOR: i32 = 24; pub const DYNAMIC: i32 = 25;
    pub const IN: i32 = 1 << 0; pub const OUT: i32 = 1 << 1;
}
pub const PROP_NONE: i32 = 0;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StructureType { Single, Field, Dynamic, Grid }

/// Existing socket a declaration is matched/connected against.
#[derive(Clone, Debug, PartialEq)]
pub struct ExistingSocket {
    pub name: String, pub identifier: String, pub idname: String,
    pub in_out: i32, pub socket_type: i32, pub subtype: i32, pub dimensions: i32,
    pub structure_type: Option<StructureType>,
    pub float_value: FloatStorage, pub int_value: IntStorage,
    pub vector_value: VectorStorage,
}
impl Default for ExistingSocket {
    fn default() -> Self { Self { name: String::new(), identifier: String::new(),
        idname: String::new(), in_out: sock::IN, socket_type: sock::FLOAT,
        subtype: PROP_NONE, dimensions: 3, structure_type: None,
        float_value: FloatStorage::default(), int_value: IntStorage::default(),
        vector_value: VectorStorage::default() } }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FloatStorage { pub value: f32, pub min: f32, pub max: f32,
    pub step: f32, pub precision: i32, pub subtype: i32 }
impl Default for FloatStorage {
    fn default() -> Self { Self { value: 0.0, min: f32::MIN, max: f32::MAX,
        step: 0.1, precision: 3, subtype: PROP_NONE } }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IntStorage { pub value: i32, pub min: i32, pub max: i32, pub step: i32, pub subtype: i32 }
impl Default for IntStorage {
    fn default() -> Self { Self { value: 0, min: i32::MIN, max: i32::MAX,
        step: 1, subtype: PROP_NONE } }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VectorStorage { pub value: [f32;4], pub min: f32, pub max: f32,
    pub step: f32, pub precision: i32, pub subtype: i32, pub dimensions: i32 }
impl Default for VectorStorage {
    fn default() -> Self { Self { value: [0.0;4], min: f32::MIN, max: f32::MAX,
        step: 0.1, precision: 3, subtype: PROP_NONE, dimensions: 3 } }
}

/// Field output may only feed field/dynamic inputs.
pub fn field_types_are_compatible(input: StructureType, output: StructureType) -> bool {
    if output == StructureType::Field {
        matches!(input, StructureType::Field | StructureType::Dynamic)
    } else { true }
}
/// Direction + field compatibility gate shared by all declarations.
pub fn sockets_can_connect(decl_in_out: i32, decl_structure: StructureType,
    other: &ExistingSocket) -> bool {
    if decl_in_out == other.in_out { return false; }
    if let Some(other_structure) = other.structure_type {
        if decl_in_out == sock::IN {
            if !field_types_are_compatible(decl_structure, other_structure) { return false; }
        } else if !field_types_are_compatible(other_structure, decl_structure) {
            return false;
        }
    }
    true
}
pub fn basic_types_can_connect(other_type: i32) -> bool {
    matches!(other_type, sock::FLOAT | sock::INT | sock::BOOLEAN | sock::VECTOR |
             sock::RGBA | sock::INT_VECTOR | sock::DYNAMIC)
}

#[derive(Clone, Debug, PartialEq)]
pub enum DeclDefault {
    Float(FloatStorage), Int(IntStorage), Vector(VectorStorage),
    IntVector { value: [i32;3], min: i32, max: i32, dimensions: i32, subtype: i32 },
    Bool(bool), Color([f32;4]), Rotation([f32;3]), Matrix,
    String { value: String, subtype: i32, path_filter: Option<String> },
    Menu { value: i32, static_items: Vec<(i32, String)> },
    Bundle { pass_through_input_index: Option<i32> },
    Closure { has_default_curve_mapping: bool, has_default_color_ramp: bool },
    Id { idname: String }, Geometry { supported_types: Vec<String>,
        only_realized_data: bool, only_instances: bool },
    Shader, Extend, Dynamic, Custom { idname: String },
}
impl DeclDefault {
    pub fn socket_type(&self) -> i32 {
        match self {
            Self::Float(_) => sock::FLOAT, Self::Int(_) => sock::INT,
            Self::Vector(_) => sock::VECTOR, Self::IntVector{..} => sock::INT_VECTOR,
            Self::Bool(_) => sock::BOOLEAN, Self::Color(_) => sock::RGBA,
            Self::Rotation(_) => sock::ROTATION, Self::Matrix => sock::MATRIX,
            Self::String{..} => sock::STRING, Self::Menu{..} => sock::MENU,
            Self::Bundle{..} => sock::BUNDLE, Self::Closure{..} => sock::CLOSURE,
            Self::Id{..} => sock::OBJECT, Self::Geometry{..} => sock::GEOMETRY,
            Self::Shader => sock::SHADER, Self::Extend => sock::CUSTOM,
            Self::Dynamic => sock::DYNAMIC, Self::Custom{..} => sock::CUSTOM,
        }
    }
    pub fn idname(&self) -> &'static str {
        match self {
            Self::Shader => "NodeSocketShader", Self::Extend => "NodeSocketVirtual",
            Self::Dynamic => "NodeSocketDynamic", Self::Geometry{..} => "NodeSocketGeometry",
            _ => "",
        }
    }
}
/// Constructors with upstream default values.
pub fn float_decl() -> DeclDefault { DeclDefault::Float(FloatStorage::default()) }
pub fn int_decl() -> DeclDefault { DeclDefault::Int(IntStorage::default()) }
pub fn vector_decl() -> DeclDefault { DeclDefault::Vector(VectorStorage::default()) }
pub fn int_vector_decl() -> DeclDefault {
    DeclDefault::IntVector { value: [0;3], min: i32::MIN, max: i32::MAX,
        dimensions: 3, subtype: PROP_NONE } }
pub fn bool_decl() -> DeclDefault { DeclDefault::Bool(false) }
pub fn color_decl() -> DeclDefault { DeclDefault::Color([0.8, 0.8, 0.8, 1.0]) }
pub fn rotation_decl() -> DeclDefault { DeclDefault::Rotation([0.0;3]) }
pub fn string_decl() -> DeclDefault {
    DeclDefault::String { value: String::new(), subtype: PROP_NONE, path_filter: None } }

#[derive(Clone, Debug, PartialEq)]
pub struct SocketDeclaration {
    pub name: String, pub identifier: String, pub in_out: i32,
    pub structure_type: StructureType, pub default: DeclDefault,
    pub hide_value: bool, pub is_multi_input: bool, pub is_available: bool,
}
impl SocketDeclaration {
    pub fn new(name: &str, identifier: &str, in_out: i32, default: DeclDefault) -> Self {
        Self { name: name.into(), identifier: identifier.into(), in_out,
            structure_type: StructureType::Single, default,
            hide_value: false, is_multi_input: false, is_available: true }
    }
    pub fn socket_type(&self) -> i32 { self.default.socket_type() }
    /// Build a fresh socket record from this declaration.
    pub fn build(&self) -> ExistingSocket {
        let mut s = ExistingSocket { name: self.name.clone(),
            identifier: self.identifier.clone(), in_out: self.in_out,
            socket_type: self.socket_type(),
            idname: self.default.idname().to_string(),
            structure_type: Some(self.structure_type), ..Default::default() };
        match &self.default {
            DeclDefault::Float(v) => { s.float_value = *v; s.subtype = v.subtype; }
            DeclDefault::Int(v) => { s.int_value = *v; s.subtype = v.subtype; }
            DeclDefault::Vector(v) => { s.vector_value = *v; s.subtype = v.subtype;
                s.dimensions = v.dimensions; }
            DeclDefault::IntVector { dimensions, subtype, .. } => {
                s.dimensions = *dimensions; s.subtype = *subtype; }
            DeclDefault::Custom { idname } | DeclDefault::Id { idname } => {
                s.idname = idname.clone(); }
            _ => {}
        }
        s
    }
    fn matches_common(&self, socket: &ExistingSocket) -> bool {
        socket.name == self.name && socket.identifier == self.identifier
    }
    pub fn matches(&self, socket: &ExistingSocket) -> bool {
        if matches!(self.default, DeclDefault::Extend) {
            return socket.identifier == self.identifier;
        }
        if !self.matches_common(socket) { return false; }
        match &self.default {
            DeclDefault::Float(v) => socket.socket_type == sock::FLOAT &&
                socket.subtype == v.subtype && socket.float_value.min == v.min &&
                socket.float_value.max == v.max && socket.float_value.step == v.step &&
                socket.float_value.precision == v.precision,
            DeclDefault::Int(v) => socket.socket_type == sock::INT &&
                socket.subtype == v.subtype && socket.int_value.min == v.min &&
                socket.int_value.max == v.max,
            DeclDefault::Vector(v) => socket.socket_type == sock::VECTOR &&
                socket.subtype == v.subtype && socket.dimensions == v.dimensions &&
                socket.vector_value.min == v.min && socket.vector_value.max == v.max,
            DeclDefault::Custom { idname } => socket.socket_type == sock::CUSTOM &&
                &socket.idname == idname,
            DeclDefault::Id { idname } => &socket.idname == idname,
            _ => socket.socket_type == self.socket_type(),
        }
    }
    pub fn can_connect(&self, socket: &ExistingSocket) -> bool {
        if matches!(self.default, DeclDefault::Extend) { return false; }
        if !sockets_can_connect(self.in_out, self.structure_type, socket) { return false; }
        let t = socket.socket_type;
        match &self.default {
            DeclDefault::Float(_) => (self.in_out == sock::OUT && t == sock::ROTATION)
                || basic_types_can_connect(t),
            DeclDefault::Vector(_) => t == sock::ROTATION || basic_types_can_connect(t),
            DeclDefault::Int(_) | DeclDefault::IntVector{..} | DeclDefault::Bool(_)
                | DeclDefault::Color(_) => basic_types_can_connect(t),
            DeclDefault::Rotation(_) => if self.in_out == sock::IN {
                    matches!(t, sock::ROTATION | sock::FLOAT | sock::VECTOR | sock::MATRIX)
                } else { matches!(t, sock::ROTATION | sock::VECTOR | sock::MATRIX) },
            DeclDefault::Matrix => if self.in_out == sock::IN {
                    matches!(t, sock::MATRIX | sock::FLOAT | sock::VECTOR | sock::ROTATION)
                } else { matches!(t, sock::MATRIX | sock::VECTOR | sock::ROTATION) },
            DeclDefault::String{..} => t == sock::STRING,
            DeclDefault::Menu{..} => t == sock::MENU,
            DeclDefault::Bundle{..} => t == sock::BUNDLE,
            DeclDefault::Closure{..} => t == sock::CLOSURE,
            DeclDefault::Geometry{..} => t == sock::GEOMETRY,
            DeclDefault::Shader => if self.in_out == sock::IN {
                    matches!(t, sock::VECTOR | sock::RGBA | sock::FLOAT | sock::INT |
                             sock::BOOLEAN | sock::SHADER)
                } else { t == sock::SHADER },
            DeclDefault::Dynamic => true,
            DeclDefault::Custom { idname } | DeclDefault::Id { idname } =>
                &socket.idname == idname,
            DeclDefault::Extend => false,
        }
    }
    /// Update in place when the type already matches (subtype may change
    /// without touching storage); otherwise rebuild. Returns true if rebuilt.
    pub fn update_or_build(&self, socket: &mut ExistingSocket) -> bool {
        if matches!(self.default, DeclDefault::Extend) { return false; }
        let same = match &self.default {
            DeclDefault::Custom { idname } => &socket.idname == idname,
            _ => socket.socket_type == self.socket_type(),
        };
        if !same { *socket = self.build(); return true; }
        // modify_subtype_except_for_storage + refresh storage ranges.
        match &self.default {
            DeclDefault::Float(v) => { socket.subtype = v.subtype;
                socket.float_value.min = v.min; socket.float_value.max = v.max;
                socket.float_value.subtype = v.subtype;
                socket.float_value.precision = v.precision;
                socket.float_value.step = v.step; }
            DeclDefault::Int(v) => { socket.subtype = v.subtype;
                socket.int_value.min = v.min; socket.int_value.max = v.max;
                socket.int_value.subtype = v.subtype; }
            DeclDefault::Vector(v) => { socket.subtype = v.subtype;
                socket.dimensions = v.dimensions;
                socket.vector_value.min = v.min; socket.vector_value.max = v.max; }
            _ => {}
        }
        socket.name = self.name.clone();
        socket.identifier = self.identifier.clone();
        false
    }
    /// Copy UI/default data from another declaration of the same kind.
    pub fn try_copy_ui_data(&mut self, other: &SocketDeclaration) -> bool {
        if std::mem::discriminant(&self.default) != std::mem::discriminant(&other.default) {
            return false;
        }
        self.default = other.default.clone();
        true
    }
}
/// Geometry declaration helpers.
impl SocketDeclaration {
    pub fn geometry_supported_types(&self) -> &[String] {
        match &self.default { DeclDefault::Geometry { supported_types, .. } => supported_types,
            _ => &[] }
    }
    pub fn geometry_only_realized_data(&self) -> bool {
        matches!(&self.default, DeclDefault::Geometry { only_realized_data: true, .. })
    }
    pub fn geometry_only_instances(&self) -> bool {
        matches!(&self.default, DeclDefault::Geometry { only_instances: true, .. })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn other(t: i32) -> ExistingSocket {
        ExistingSocket { socket_type: t, in_out: sock::OUT, ..Default::default() }
    }
    #[test] fn defaults_and_connect() {
        assert_eq!(color_decl(), DeclDefault::Color([0.8, 0.8, 0.8, 1.0]));
        let f = SocketDeclaration::new("Value", "Value", sock::IN, float_decl());
        assert!(f.can_connect(&other(sock::INT)));
        assert!(!f.can_connect(&other(sock::ROTATION))); // input float: no rotation
        let f_out = SocketDeclaration::new("Value", "Value", sock::OUT, float_decl());
        let mut rot_in = other(sock::ROTATION); rot_in.in_out = sock::IN;
        assert!(f_out.can_connect(&rot_in));
        let shader_in = SocketDeclaration::new("Shader", "Shader", sock::IN, DeclDefault::Shader);
        assert!(shader_in.can_connect(&other(sock::FLOAT)));
        let shader_out = SocketDeclaration::new("Shader", "Shader", sock::OUT, DeclDefault::Shader);
        let mut float_in = other(sock::FLOAT); float_in.in_out = sock::IN;
        assert!(!shader_out.can_connect(&float_in));
        let extend = SocketDeclaration::new("", "", sock::OUT, DeclDefault::Extend);
        assert!(!extend.can_connect(&float_in));
        // Same direction never connects; field into single never connects.
        assert!(!f.can_connect(&float_in));
        let mut field_out = other(sock::FLOAT);
        field_out.structure_type = Some(StructureType::Field);
        assert!(!f.can_connect(&field_out));
    }
    #[test] fn build_match_update() {
        let decl = SocketDeclaration::new("Value", "Value", sock::IN, float_decl());
        let mut socket = decl.build();
        assert!(decl.matches(&socket));
        socket.float_value.value = 5.0; // value itself is not part of matching
        assert!(decl.matches(&socket));
        assert!(!decl.update_or_build(&mut socket));
        socket.socket_type = sock::INT;
        assert!(decl.update_or_build(&mut socket));
        assert_eq!(socket.socket_type, sock::FLOAT);
        let mut copy = SocketDeclaration::new("X", "X", sock::IN, float_decl());
        assert!(copy.try_copy_ui_data(&decl));
        assert!(!copy.try_copy_ui_data(
            &SocketDeclaration::new("Y", "Y", sock::IN, int_decl())));
    }
}
