//! BSL function symbols: overload match ranking and the metadata carried by
//! each function declaration. Class/scope links are identifier stand-ins;
//! argument defaults are source-text stand-ins (empty = no default).

use std::cmp::Ordering;

pub const ORIGINAL_PATH: &str = "source/blender/gpu/shader_tool/bsl/symbol_function.hh";
pub const ORIGINAL_LINES: u32 = 238;
pub const STATUS: &str = "written";

/// How well one argument matches one parameter during overload resolution.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MatchRank {
    pub rank: Rank,
    /// For class conversion to a base class, distance to that base.
    /// 0 means no conversion.
    pub conversion_depth: u8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u8)]
pub enum Rank {
    #[default]
    None = 0,
    Conversion = 1,
    Promotion = 2,
    Exact = 3,
}

impl MatchRank {
    pub fn new(rank: Rank) -> Self {
        Self { rank, conversion_depth: 0 }
    }
    pub fn with_depth(rank: Rank, conversion_depth: u8) -> Self {
        Self { rank, conversion_depth }
    }
    pub fn is_none(self) -> bool {
        self.rank == Rank::None
    }
}

impl PartialEq<Rank> for MatchRank {
    fn eq(&self, other: &Rank) -> bool {
        self.rank == *other
    }
}

/// Ordering: higher rank wins; among conversions a smaller depth (closer
/// base class) wins, so depth compares inversely.
impl Ord for MatchRank {
    fn cmp(&self, other: &Self) -> Ordering {
        if self.rank == other.rank && self.rank == Rank::Conversion {
            return other.conversion_depth.cmp(&self.conversion_depth);
        }
        self.rank.cmp(&other.rank)
    }
}
impl PartialOrd for MatchRank {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FunctionType {
    Static,
    Member,
    #[default]
    Global,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum EntryPointType {
    Frag,
    Vert,
    Comp,
    #[default]
    None,
}

impl EntryPointType {
    pub fn from_attribute(name: &str) -> Option<Self> {
        match name {
            "vertex" => Some(Self::Vert),
            "fragment" => Some(Self::Frag),
            "compute" => Some(Self::Comp),
            _ => None,
        }
    }
}

/// Declaration stand-in used to build a `SymbolFunction`.
#[derive(Clone, Debug, Default)]
pub struct FuncDeclInfo {
    pub identifier: String,
    pub attributes: Vec<String>,
    pub is_method: bool,
    pub is_static: bool,
    pub has_virtual_qualifier: bool,
    pub has_virtual_specifier: bool,
    pub has_pure_specifier: bool,
    pub is_const: bool,
    pub parent_class: Option<String>,
}

/// Container for a function symbol. All overloads hang off the first
/// declaration (modelled by `overload_next` identifiers in a table).
#[derive(Clone, Debug)]
pub struct SymbolFunction {
    pub identifier: String,
    pub original: String,
    pub parent_scope: String,
    pub overload_next: Option<String>,
    pub has_template_data: bool,
    pub return_type: Option<String>,
    pub has_forward_decl: bool,
    pub has_decl: bool,
    /// If virtual, the last direct override of this method.
    pub override_next: Option<String>,
    pub arg_const: Vec<bool>,
    pub arg_types: Vec<String>,
    /// Default value source text per argument; empty means none.
    pub arg_defaults: Vec<String>,
    pub is_error: bool,
    /// False for a template root that is not a symbol to match on.
    pub is_complete: bool,
    /// If true, vector type casting is allowed.
    pub allow_vector_promotion: bool,
    pub is_builtin: bool,
    /// If true, this builtin function is implemented as constexpr.
    pub is_constexpr: bool,
    /// True for template specialization and instantiation.
    pub is_specialization: bool,
    /// True for force-inlined functions.
    pub is_inline: bool,
    /// False if only forward declared.
    pub is_defined: bool,
    pub is_virtual: bool,
    pub is_pure_virtual: bool,
    pub is_const: bool,
    pub fn_type: FunctionType,
    pub entry_point_type: EntryPointType,
    /// Point of instantiation location text, when a template instantiation.
    pub poi: Option<String>,
    /// Declaration location text (forward decl preferred upstream).
    pub decl_loc: String,
    pub fwd_loc: Option<String>,
}

impl Default for SymbolFunction {
    fn default() -> Self {
        Self {
            identifier: String::new(),
            original: String::new(),
            parent_scope: String::new(),
            overload_next: None,
            has_template_data: false,
            return_type: None,
            has_forward_decl: false,
            has_decl: false,
            override_next: None,
            arg_const: Vec::new(),
            arg_types: Vec::new(),
            arg_defaults: Vec::new(),
            is_error: false,
            is_complete: true,
            allow_vector_promotion: false,
            is_builtin: false,
            is_constexpr: false,
            is_specialization: false,
            is_inline: false,
            is_defined: true,
            is_virtual: false,
            is_pure_virtual: false,
            is_const: false,
            fn_type: FunctionType::Global,
            entry_point_type: EntryPointType::None,
            poi: None,
            decl_loc: String::new(),
            fwd_loc: None,
        }
    }
}

impl SymbolFunction {
    /// Identifier of the temporary return variable for inlined functions.
    pub const INLINE_FN_RET_ID: &'static str = "_r";

    pub fn from_decl(parent_scope: &str, return_type: &str, decl: &FuncDeclInfo, suffix: &str) -> Self {
        let mut entry_point_type = EntryPointType::None;
        for attr in &decl.attributes {
            if let Some(kind) = EntryPointType::from_attribute(attr) {
                entry_point_type = kind;
            }
        }
        Self {
            identifier: format!("{}{}", decl.identifier, suffix),
            original: decl.identifier.clone(),
            // Methods take the enclosing class as their location scope.
            parent_scope: decl
                .parent_class
                .clone()
                .filter(|_| decl.is_method)
                .unwrap_or_else(|| parent_scope.to_string()),
            return_type: Some(return_type.to_string()),
            has_decl: true,
            is_inline: decl.attributes.iter().any(|a| a == "force_inline"),
            // Invalid keyword usage is left to the C++ linting stage.
            is_virtual: decl.has_virtual_qualifier || decl.has_virtual_specifier,
            is_pure_virtual: decl.has_pure_specifier,
            is_const: decl.is_const,
            fn_type: if decl.is_method {
                if decl.is_static { FunctionType::Static } else { FunctionType::Member }
            } else {
                FunctionType::Global
            },
            entry_point_type,
            ..Self::default()
        }
    }

    /// For builtins or constructors.
    pub fn builtin(parent_scope: &str, return_type: &str, id: &str, fn_type: FunctionType) -> Self {
        Self {
            identifier: id.to_string(),
            original: id.to_string(),
            parent_scope: parent_scope.to_string(),
            return_type: Some(return_type.to_string()),
            fn_type,
            ..Self::default()
        }
    }

    /// Enclosing class identifier, when this is a method.
    pub fn parent_class(&self) -> Option<&str> {
        if self.is_method() {
            Some(&self.parent_scope)
        } else {
            None
        }
    }
    pub fn is_entry_point(&self) -> bool {
        self.entry_point_type != EntryPointType::None
    }
    pub fn is_method(&self) -> bool {
        self.fn_type != FunctionType::Global
    }
    pub fn is_builtin_ctor(&self) -> bool {
        self.is_builtin && self.allow_vector_promotion
    }
    pub fn is_overridden(&self) -> bool {
        self.override_next.is_some()
    }

    /// GLSL signature comparison: references/pointers and array extents are
    /// not taken into account, only constness and argument types.
    pub fn has_same_signature(&self, other: &SymbolFunction) -> bool {
        self.is_const == other.is_const && self.arg_types == other.arg_types
    }

    /// Unique location for sorting: POI for template instantiations, else
    /// the forward declaration when present, else the declaration.
    pub fn decl_location(&self) -> &str {
        if let (Some(poi), true) = (&self.poi, self.has_template_data) {
            return poi;
        }
        self.fwd_loc.as_deref().unwrap_or(&self.decl_loc)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rank_values_and_ordering() {
        assert_eq!(Rank::None as u8, 0);
        assert_eq!(Rank::Conversion as u8, 1);
        assert_eq!(Rank::Promotion as u8, 2);
        assert_eq!(Rank::Exact as u8, 3);
        assert!(MatchRank::new(Rank::Exact) > MatchRank::new(Rank::Promotion));
        assert!(MatchRank::default().is_none());
        assert_eq!(MatchRank::new(Rank::Exact), Rank::Exact);
        // Closer base class (smaller depth) is the better conversion.
        assert!(
            MatchRank::with_depth(Rank::Conversion, 1)
                > MatchRank::with_depth(Rank::Conversion, 3)
        );
        assert_eq!(
            MatchRank::with_depth(Rank::Conversion, 2)
                .cmp(&MatchRank::with_depth(Rank::Conversion, 2)),
            Ordering::Equal
        );
    }

    #[test]
    fn from_decl_entry_point_and_flags() {
        let decl = FuncDeclInfo {
            identifier: "main".into(),
            attributes: vec!["fragment".into(), "force_inline".into()],
            is_method: true,
            parent_class: Some("Pipeline".into()),
            has_pure_specifier: true,
            is_const: true,
            ..Default::default()
        };
        let f = SymbolFunction::from_decl("root", "void", &decl, "");
        assert!(f.is_entry_point());
        assert_eq!(f.entry_point_type, EntryPointType::Frag);
        assert!(f.is_inline && f.is_pure_virtual && f.is_const);
        assert_eq!(f.fn_type, FunctionType::Member);
        assert_eq!(f.parent_class(), Some("Pipeline"));
        assert_eq!(SymbolFunction::INLINE_FN_RET_ID, "_r");
    }

    #[test]
    fn signature_and_decl_location() {
        let mut a = SymbolFunction::builtin("root", "float", "f", FunctionType::Global);
        a.arg_types = vec!["float".into()];
        a.decl_loc = "decl".into();
        a.fwd_loc = Some("fwd".into());
        let mut b = a.clone();
        assert!(a.has_same_signature(&b));
        b.is_const = true;
        assert!(!a.has_same_signature(&b));
        assert_eq!(a.decl_location(), "fwd");
        a.poi = Some("poi".into());
        a.has_template_data = true;
        assert_eq!(a.decl_location(), "poi");
    }
}
