//! Rust mirror of upstream Blender file `source/blender/gpu/shader_tool/enums.hh`.
//! Self-contained; not module-wired. Written, not run (write-only program).
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shader_tool/enums.hh";
pub const ORIGINAL_LINES: u32 = 79;
pub const STATUS: &str = "written";

/// Source language of a shader file.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Language {
    #[default]
    Unknown = 0,
    Cpp,          // Shared header.
    Msl,          // Metal Shading Language.
    Glsl,         // OpenGL Shading Language.
    Bsl,          // Blender Shading Language.
    Info,         // Legacy Create Info files.
    BlenderGlsl,  // GLSL + partial C++ (templates, references, includes).
    Il,           // Output Intermediate Language.
}
impl Language {
    pub fn from_u8(v: u8) -> Self {
        match v { 1=>Self::Cpp,2=>Self::Msl,3=>Self::Glsl,4=>Self::Bsl,
            5=>Self::Info,6=>Self::BlenderGlsl,7=>Self::Il,_=>Self::Unknown }
    }
}

/// Scope kinds stored as readable ASCII chars, so scope sequences fit in
/// a string for debugging and pattern matching.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ScopeType {
    #[default]
    Invalid = 0,
    Global=b'G', Namespace=b'N', Struct=b'S', Function=b'F',
    LoopArgs=b'l', LoopBody=b'p', SwitchArg=b'w', SwitchBody=b'W',
    FunctionArgs=b'f', FunctionCall=b'c', Template=b'T', TemplateArg=b't',
    Subscript=b'A', Preprocessor=b'P', Assignment=b'a', Attributes=b'B',
    Attribute=b'b', Local=b'L', FunctionArg=b'g', FunctionParam=b'm',
    LoopArg=b'r', Statement=b's', Separator=b'o',
}
impl ScopeType {
    pub const ANGLE: Self = Self::Template;
    pub const BRACKET: Self = Self::Local;
    pub const PARENTHESIS: Self = Self::FunctionArgs;
    pub const SQUARE: Self = Self::Subscript;
    pub fn as_char(self) -> char { self as u8 as char }
    pub fn from_byte(b: u8) -> Self {
        match b {
            b'G'=>Self::Global,b'N'=>Self::Namespace,b'S'=>Self::Struct,
            b'F'=>Self::Function,b'l'=>Self::LoopArgs,b'p'=>Self::LoopBody,
            b'w'=>Self::SwitchArg,b'W'=>Self::SwitchBody,b'f'=>Self::FunctionArgs,
            b'c'=>Self::FunctionCall,b'T'=>Self::Template,b't'=>Self::TemplateArg,
            b'A'=>Self::Subscript,b'P'=>Self::Preprocessor,b'a'=>Self::Assignment,
            b'B'=>Self::Attributes,b'b'=>Self::Attribute,b'L'=>Self::Local,
            b'g'=>Self::FunctionArg,b'm'=>Self::FunctionParam,b'r'=>Self::LoopArg,
            b's'=>Self::Statement,b'o'=>Self::Separator,_=>Self::Invalid,
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn roundtrip() {
        for b in b"GNSFlpwWfcTtAPaBbLgmrs o".iter().filter(|c| **c != b' ') {
            assert_eq!(ScopeType::from_byte(*b) as u8, *b);
        }
        assert_eq!(ScopeType::ANGLE, ScopeType::Template);
        assert_eq!(Language::from_u8(4), Language::Bsl);
        assert_eq!(Language::from_u8(99), Language::Unknown);
    }
}
