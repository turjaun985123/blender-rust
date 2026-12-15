//! Type stub for GDB's Python API (types, values, commands, codes) used to type-check the Blender extension.
//!
//! Converted from upstream Blender `tools/debug/gdb/gdb/gdb.py` (commit 7d892b4e).
//! Execution (subprocesses, network, external tools) is recorded as
//! action/command values or supplied by caller closures; the decision
//! logic itself is implemented here.

pub const ORIGINAL_PATH: &str = "tools/debug/gdb/gdb/gdb.py";
pub const ORIGINAL_LINES: u32 = 224;
pub const STATUS: &str = "written";


use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TypeCode {
    Ptr,
    Array,
    Struct,
    Union,
    Enum,
    Flags,
    Func,
    Int,
    Flt,
    Void,
    Set,
    Range,
    String,
    BitString,
    Error,
    Method,
    MethodPtr,
    MemberPtr,
    Ref,
    RValueRef,
    Char,
    Bool,
    Complex,
    Typedef,
    Namespace,
    DecFloat,
    InternalFunction,
}

impl TypeCode {
    pub fn gdb_name(self) -> &'static str {
        match self {
            Self::Ptr => "TYPE_CODE_PTR",
            Self::Array => "TYPE_CODE_ARRAY",
            Self::Struct => "TYPE_CODE_STRUCT",
            Self::Union => "TYPE_CODE_UNION",
            Self::Enum => "TYPE_CODE_ENUM",
            Self::Flags => "TYPE_CODE_FLAGS",
            Self::Func => "TYPE_CODE_FUNC",
            Self::Int => "TYPE_CODE_INT",
            Self::Flt => "TYPE_CODE_FLT",
            Self::Void => "TYPE_CODE_VOID",
            Self::Set => "TYPE_CODE_SET",
            Self::Range => "TYPE_CODE_RANGE",
            Self::String => "TYPE_CODE_STRING",
            Self::BitString => "TYPE_CODE_BITSTRING",
            Self::Error => "TYPE_CODE_ERROR",
            Self::Method => "TYPE_CODE_METHOD",
            Self::MethodPtr => "TYPE_CODE_METHODPTR",
            Self::MemberPtr => "TYPE_CODE_MEMBERPTR",
            Self::Ref => "TYPE_CODE_REF",
            Self::RValueRef => "TYPE_CODE_RVALUE_REF",
            Self::Char => "TYPE_CODE_CHAR",
            Self::Bool => "TYPE_CODE_BOOL",
            Self::Complex => "TYPE_CODE_COMPLEX",
            Self::Typedef => "TYPE_CODE_TYPEDEF",
            Self::Namespace => "TYPE_CODE_NAMESPACE",
            Self::DecFloat => "TYPE_CODE_DECFLOAT",
            Self::InternalFunction => "TYPE_CODE_INTERNAL_FUNCTION",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Objfile {
    pub filename: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Field {
    pub bitpos: i64,
    pub enumval: i64,
    pub name: Option<String>,
    pub artificial: bool,
    pub is_base_class: bool,
    pub bitsize: i64,
    pub type_name: Option<String>,
    pub parent_type_name: Option<String>,
}

impl Default for Field {
    fn default() -> Self {
        Self {
            bitpos: 0,
            enumval: 0,
            name: None,
            artificial: false,
            is_base_class: false,
            bitsize: 0,
            type_name: None,
            parent_type_name: None,
        }
    }
}

/// A GDB type. Derived types (pointer/array/const/...) are modelled
/// by wrapping: `target` holds the pointee/element/underlying type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Type {
    pub alignof: i64,
    pub sizeof: i64,
    pub code: TypeCode,
    pub dynamic: bool,
    pub name: Option<String>,
    pub tag: Option<String>,
    pub objfile: Option<Objfile>,
    pub fields_list: Vec<Field>,
    pub target_type: Option<Box<Type>>,
    pub template_args: Vec<TemplateArgument>,
    pub range_bounds: Option<(i64, i64)>,
    pub is_const: bool,
    pub is_volatile: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TemplateArgument {
    Type(Box<Type>),
    Value(i64),
}

impl Type {
    pub fn new(code: TypeCode, name: Option<&str>) -> Self {
        Self {
            alignof: 0,
            sizeof: 0,
            code,
            dynamic: false,
            name: name.map(|s| s.to_string()),
            tag: None,
            objfile: None,
            fields_list: Vec::new(),
            target_type: None,
            template_args: Vec::new(),
            range_bounds: None,
            is_const: false,
            is_volatile: false,
        }
    }

    pub fn fields(&self) -> &[Field] {
        &self.fields_list
    }

    fn wrap(&self, code: TypeCode) -> Type {
        let mut wrapped = Type::new(code, None);
        wrapped.target_type = Some(Box::new(self.clone()));
        wrapped
    }

    pub fn array(&self, n1: i64, n2: Option<i64>) -> Type {
        let mut ty = self.wrap(TypeCode::Array);
        ty.range_bounds = Some((n1, n2.unwrap_or(n1)));
        ty
    }

    pub fn vector(&self, n1: i64, n2: Option<i64>) -> Type {
        self.array(n1, n2)
    }

    pub fn const_(&self) -> Type {
        let mut ty = self.clone();
        ty.is_const = true;
        ty
    }

    pub fn volatile(&self) -> Type {
        let mut ty = self.clone();
        ty.is_volatile = true;
        ty
    }

    pub fn unqualified(&self) -> Type {
        let mut ty = self.clone();
        ty.is_const = false;
        ty.is_volatile = false;
        ty
    }

    pub fn range(&self) -> Option<(i64, i64)> {
        self.range_bounds
    }

    pub fn reference(&self) -> Type {
        self.wrap(TypeCode::Ref)
    }

    pub fn pointer(&self) -> Type {
        self.wrap(TypeCode::Ptr)
    }

    pub fn strip_typedefs(&self) -> Type {
        if self.code == TypeCode::Typedef {
            if let Some(target) = &self.target_type {
                return target.strip_typedefs();
            }
        }
        self.clone()
    }

    pub fn target(&self) -> Option<Type> {
        self.target_type.as_ref().map(|t| (**t).clone())
    }

    pub fn template_argument(&self, n: usize) -> Option<TemplateArgument> {
        self.template_args.get(n).cloned()
    }

    pub fn optimized_out(&self) -> Value {
        let mut value = Value::new(self.clone());
        value.is_optimized_out = true;
        value
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Value {
    pub ty: Type,
    pub address: Option<Box<Value>>,
    pub is_optimized_out: bool,
    pub dynamic_type: Option<Type>,
    pub is_lazy: bool,
    pub int: i64,
    pub text: Option<String>,
    pub fields: BTreeMap<String, Value>,
    pub elements: Vec<Value>,
}

impl Value {
    pub fn new(ty: Type) -> Self {
        Self {
            ty,
            address: None,
            is_optimized_out: false,
            dynamic_type: None,
            is_lazy: false,
            int: 0,
            text: None,
            fields: BTreeMap::new(),
            elements: Vec::new(),
        }
    }

    pub fn dereference(&self) -> Option<Value> {
        self.elements.first().cloned().or_else(|| self.address.as_ref().map(|a| (**a).clone()))
    }

    pub fn referenced_value(&self) -> Option<Value> {
        self.dereference()
    }

    pub fn reference_value(&self) -> Value {
        let mut value = Value::new(self.ty.reference());
        value.address = Some(Box::new(self.clone()));
        value
    }

    pub fn const_value(&self) -> Value {
        let mut value = self.clone();
        value.ty = value.ty.const_();
        value
    }

    pub fn format_string(&self) -> String {
        self.text.clone().unwrap_or_else(|| self.int.to_string())
    }

    pub fn string(&self, length: Option<usize>) -> String {
        let text = self.text.clone().unwrap_or_default();
        match length {
            Some(n) => text.chars().take(n).collect(),
            None => text.split('\0').next().unwrap_or("").to_string(),
        }
    }

    pub fn lazy_string(&self, length: Option<usize>) -> String {
        self.string(length)
    }

    pub fn fetch_lazy(&mut self) {
        self.is_lazy = false;
    }

    pub fn cast(&self, ty: Type) -> Value {
        let mut value = self.clone();
        value.ty = ty;
        value
    }

    pub fn reinterpret_cast(&self, ty: Type) -> Value {
        self.cast(ty)
    }

    pub fn get_field(&self, name: &str) -> Option<Value> {
        self.fields.get(name).cloned()
    }

    pub fn get_index(&self, index: usize) -> Option<Value> {
        self.elements.get(index).cloned()
    }
}

/// Session state the stub functions act on (real GDB owns this).
#[derive(Debug, Default)]
pub struct Session {
    pub types: BTreeMap<String, Type>,
    pub symbols: BTreeMap<String, Value>,
    pub convenience: BTreeMap<String, Option<Value>>,
    pub executed: Vec<String>,
}

impl Session {
    pub fn lookup_type(&self, name: &str) -> Option<Type> {
        self.types.get(name).cloned()
    }

    pub fn lookup_global_symbol(&self, name: &str) -> Option<Value> {
        self.symbols.get(name).cloned()
    }

    /// `execute`: records the command; returns output only when
    /// `to_string` is requested (empty in the stub).
    pub fn execute(&mut self, command: &str, to_string: bool) -> Option<String> {
        self.executed.push(command.to_string());
        if to_string {
            Some(String::new())
        } else {
            None
        }
    }

    pub fn parse_and_eval(&self, expression: &str) -> Option<Value> {
        // `$name` reads a convenience variable; anything else is the
        // real evaluator's job and yields nothing in the stub.
        expression
            .strip_prefix('$')
            .and_then(|name| self.convenience.get(name).cloned().flatten())
    }

    pub fn set_convenience_variable(&mut self, name: &str, value: Option<Value>) {
        self.convenience.insert(name.to_string(), value);
    }

    pub fn convenience_variable(&self, name: &str) -> Option<Value> {
        self.convenience.get(name).cloned().flatten()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemoryError(pub String);

impl std::fmt::Display for MemoryError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommandCode {
    None,
    Running,
    Data,
    Stack,
    Files,
    Support,
    Status,
    Breakpoints,
    Tracepoints,
    Tui,
    User,
    Obscure,
    Maintenance,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompleteCode {
    None,
    Filename,
    Location,
    Command,
    Symbol,
    Expression,
}

/// A user-defined GDB command stub.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Command {
    pub name: String,
    pub command_class: CommandCode,
    pub complete_class: Option<CompleteCode>,
    pub prefix: bool,
    pub repeat: bool,
}

impl Command {
    pub fn new(
        name: &str,
        command_class: CommandCode,
        complete_class: Option<CompleteCode>,
        prefix: bool,
    ) -> Self {
        Self {
            name: name.to_string(),
            command_class,
            complete_class,
            prefix,
            repeat: true,
        }
    }

    pub fn dont_repeat(&mut self) {
        self.repeat = false;
    }

    /// Stub invocation: records nothing, subclasses override.
    pub fn invoke(&self, _argument: &str, _from_tty: bool) {}

    pub fn complete(&self, _text: &str, _word: &str) -> CompleteCode {
        self.complete_class.unwrap_or(CompleteCode::None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn type_wrapping() {
        let int_type = Type::new(TypeCode::Int, Some("int"));
        assert_eq!(int_type.pointer().code, TypeCode::Ptr);
        assert_eq!(int_type.pointer().target().unwrap().name.as_deref(), Some("int"));
        let mut alias = Type::new(TypeCode::Typedef, Some("MyInt"));
        alias.target_type = Some(Box::new(int_type.clone()));
        assert_eq!(alias.strip_typedefs().name.as_deref(), Some("int"));
        assert!(int_type.const_().is_const);
        assert!(!int_type.const_().unqualified().is_const);
        assert_eq!(TypeCode::Ptr.gdb_name(), "TYPE_CODE_PTR");
    }
    #[test]
    fn session_and_command() {
        let mut session = Session::default();
        let value = Value::new(Type::new(TypeCode::Int, Some("int")));
        session.set_convenience_variable("x", Some(value));
        assert!(session.parse_and_eval("$x").is_some());
        session.set_convenience_variable("x", None);
        assert!(session.convenience_variable("x").is_none());
        assert_eq!(session.execute("show unwindonsignal", true), Some(String::new()));
        let mut cmd = Command::new("hello", CommandCode::User, None, false);
        cmd.dont_repeat();
        assert!(!cmd.repeat);
        assert_eq!(cmd.complete("", ""), CompleteCode::None);
    }
}
