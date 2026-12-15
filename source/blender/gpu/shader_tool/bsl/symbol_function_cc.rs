//! BSL overload resolution: argument-type extraction, per-argument match
//! ranks, best-candidate selection with the non-template tie-break, and
//! entry-point resource compatibility. Functions/classes are stand-in
//! records; conversion ranks come from a caller-supplied oracle mirroring
//! the symbol table.

use std::cmp::Ordering;

pub const ORIGINAL_PATH: &str = "source/blender/gpu/shader_tool/bsl/symbol_function.cc";
pub const ORIGINAL_LINES: u32 = 258;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u8)]
pub enum Rank {
    #[default]
    None = 0,
    Conversion = 1,
    Promotion = 2,
    Exact = 3,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MatchRank {
    pub rank: Rank,
    pub conversion_depth: u8,
}

impl MatchRank {
    pub fn new(rank: Rank) -> Self {
        Self { rank, conversion_depth: 0 }
    }
}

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
pub enum EntryPointType {
    Frag,
    Vert,
    Comp,
    #[default]
    None,
}

pub fn entry_point_type_to_str(ty: EntryPointType) -> &'static str {
    match ty {
        EntryPointType::None => "none",
        EntryPointType::Frag => "fragment",
        EntryPointType::Vert => "vertex",
        EntryPointType::Comp => "compute",
    }
}

/// Resource kind stand-in (only the entry-point-relevant names matter here,
/// but the full order mirrors `resource.hh`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum ResourceType {
    #[default]
    None = 0,
    LegacyInfo,
    LegacyIface,
    CompilationConst,
    SpecializationConst,
    PushConst,
    Sampler,
    Image,
    UniformBuf,
    StorageBuf,
    AccelerationStructure,
    ResourceTable,
    Shared,
    VertAttrIn,
    VertAttrOut,
    FragIn,
    FragOut,
    BaseInstance,
    ClipControl,
    ClipDistances,
    FrontFacing,
    GlobalInvocationId,
    In,
    InstanceId,
    InstanceIndex,
    Layer,
    LocalInvocationId,
    LocalInvocationIndex,
    Out,
    PointCoord,
    PointSize,
    Position,
    SubpassIn,
    VertexId,
    ViewportIndex,
    WorkGroupId,
    NumWorkGroup,
    FragDepth,
    FragCoord,
    BaryCoord,
    StencilRef,
    Condition,
    Frequency,
    DualSourceIndex,
    RasterOrderGroup,
    Capacity,
}

/// Function stand-in with its overload chain as indices into a table.
#[derive(Clone, Debug, Default)]
pub struct SymbolFunction {
    pub identifier: String,
    pub original: String,
    pub parent_class: Option<String>,
    pub return_type: String,
    pub overload_next: Option<usize>,
    pub arg_const: Vec<bool>,
    pub arg_types: Vec<String>,
    /// Default value text per argument; empty means no default.
    pub arg_defaults: Vec<String>,
    pub is_complete: bool,
    pub allow_vector_promotion: bool,
    pub is_specialization: bool,
    pub entry_point_type: EntryPointType,
}

impl SymbolFunction {
    pub fn new(identifier: &str, return_type: &str) -> Self {
        Self {
            identifier: identifier.to_string(),
            original: identifier.to_string(),
            return_type: return_type.to_string(),
            is_complete: true,
            ..Self::default()
        }
    }

    pub fn reserve_arguments(&mut self, n: usize) {
        self.arg_const.reserve(n);
        self.arg_types.reserve(n);
        self.arg_defaults.reserve(n);
    }

    pub fn add_argument(&mut self, is_const: bool, ty: &str, default_value: &str) {
        self.arg_const.push(is_const);
        self.arg_types.push(ty.to_string());
        self.arg_defaults.push(default_value.to_string());
    }

    /// Insert `fn_index` directly after this overload in the chain.
    pub fn add_overload(&mut self, table: &mut [SymbolFunction], fn_index: usize) {
        table[fn_index].overload_next = self.overload_next;
        self.overload_next = Some(fn_index);
    }

    /// Whether an entry point of this kind may declare `res_type`.
    pub fn is_compatible(&self, res_type: ResourceType) -> bool {
        use EntryPointType as E;
        use ResourceType as R;
        match res_type {
            R::BaseInstance
            | R::ClipControl
            | R::ClipDistances
            | R::InstanceId
            | R::InstanceIndex
            | R::VertexId
            | R::Position
            | R::PointSize => self.entry_point_type == E::Vert,
            R::FrontFacing
            | R::FragCoord
            | R::BaryCoord
            | R::PointCoord
            | R::SubpassIn
            | R::FragDepth
            | R::StencilRef => self.entry_point_type == E::Frag,
            R::LocalInvocationId
            | R::LocalInvocationIndex
            | R::GlobalInvocationId
            | R::WorkGroupId
            | R::NumWorkGroup => self.entry_point_type == E::Comp,
            R::ViewportIndex | R::Layer | R::In | R::Out => {
                self.entry_point_type == E::Vert || self.entry_point_type == E::Frag
            }
            _ => false,
        }
    }

    /// Per-argument match ranks, or `None` when not a viable candidate:
    /// too many arguments, a `None` rank, or a missing required argument.
    /// Defaulted trailing parameters are not ranked, keeping candidates
    /// comparable rank-for-rank.
    pub fn get_match_ranks(
        &self,
        param_types: &[String],
        conversion_rank: &dyn Fn(&str, &str, bool) -> MatchRank,
    ) -> Option<Vec<MatchRank>> {
        if param_types.len() > self.arg_types.len() {
            return None;
        }
        let mut ranks = Vec::with_capacity(param_types.len());
        for (i, param) in param_types.iter().enumerate() {
            let rank = conversion_rank(param, &self.arg_types[i], self.allow_vector_promotion);
            if rank.rank == Rank::None {
                return None;
            }
            ranks.push(rank);
        }
        for i in param_types.len()..self.arg_types.len() {
            if self.arg_defaults.get(i).map(|d| d.is_empty()).unwrap_or(true) {
                return None; // Missing required argument.
            }
        }
        Some(ranks)
    }
}

/// Argument types of a call: expression types in order. The oracle mirrors
/// `expr_type_analysis`; errors are collected into `err`.
pub fn arg_types_from_expressions(
    exprs: &[String],
    expr_type: &dyn Fn(&str) -> Result<String, String>,
    err: &mut Option<String>,
) -> Vec<String> {
    let mut arg_types = Vec::new();
    for expr in exprs {
        match expr_type(expr) {
            Ok(ty) => arg_types.push(ty),
            Err(e) => {
                if err.is_none() {
                    *err = Some(e);
                }
                arg_types.push("err".to_string());
            }
        }
    }
    arg_types
}

/// Argument types of a declaration: `decltype` parameters resolve through
/// expression analysis, named types through class lookup.
pub fn arg_types_from_params(
    params: &[(String, Option<String>)],
    expr_type: &dyn Fn(&str) -> Result<String, String>,
    lookup_class: &dyn Fn(&str) -> String,
    err: &mut Option<String>,
) -> Vec<String> {
    let mut arg_types = Vec::new();
    for (type_name, decltype_expr) in params {
        if let Some(expr) = decltype_expr {
            match expr_type(expr) {
                Ok(ty) => arg_types.push(ty),
                Err(e) => {
                    if err.is_none() {
                        *err = Some(e);
                    }
                    arg_types.push("err".to_string());
                }
            }
        } else {
            arg_types.push(lookup_class(type_name));
        }
    }
    arg_types
}

/// `(float, int)` rendering used in overload diagnostics.
pub fn types_to_str(types: &[String]) -> String {
    let mut parameters = if types.is_empty() { ", ".to_string() } else { String::new() };
    for ty in types {
        parameters.push_str(", ");
        parameters.push_str(ty);
    }
    format!("({})", &parameters[2..])
}

fn is_strictly_better(candidate: &[MatchRank], best: &[MatchRank]) -> bool {
    let mut has_strictly_better_arg = false;
    for (c, b) in candidate.iter().zip(best) {
        if c < b {
            return false;
        }
        if c > b {
            has_strictly_better_arg = true;
        }
    }
    has_strictly_better_arg
}

/// Overload lookup failure: diagnostic name plus formatted parameters.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OverloadError {
    pub diag: &'static str,
    pub name: String,
    pub arg_types: String,
    pub candidates: String,
}

/// Resolve the best overload in the chain starting at `first`. Returns the
/// table index, or an ambiguity/not-found error listing every complete
/// candidate. Ties prefer non-template (non-specialization) functions.
pub fn lookup_overload(
    table: &[SymbolFunction],
    first: usize,
    name: &str,
    arg_types: &[String],
    conversion_rank: &dyn Fn(&str, &str, bool) -> MatchRank,
) -> Result<usize, OverloadError> {
    let mut best_fn: Option<usize> = None;
    let mut best_ranks: Vec<MatchRank> = Vec::new();
    let mut is_ambiguous = false;

    let mut cursor = Some(first);
    while let Some(index) = cursor {
        let func = &table[index];
        cursor = func.overload_next;
        if !func.is_complete {
            continue;
        }
        let Some(current_ranks) = func.get_match_ranks(arg_types, conversion_rank) else {
            continue;
        };
        match best_fn {
            None => {
                best_fn = Some(index);
                best_ranks = current_ranks;
            }
            Some(best_index) => {
                let current_is_better = is_strictly_better(&current_ranks, &best_ranks);
                let best_is_better = is_strictly_better(&best_ranks, &current_ranks);
                if current_is_better {
                    best_fn = Some(index);
                    best_ranks = current_ranks;
                    is_ambiguous = false;
                } else if best_is_better {
                    // Best remains.
                } else {
                    // Tie-break: prefer non-template over template.
                    let current_is_template = func.is_specialization;
                    let best_is_template = table[best_index].is_specialization;
                    if !current_is_template && best_is_template {
                        best_fn = Some(index);
                        best_ranks = current_ranks;
                        is_ambiguous = false;
                    } else if current_is_template && !best_is_template {
                        // Best maintains its win, keeping earlier ambiguity.
                    } else {
                        is_ambiguous = true;
                    }
                }
            }
        }
    }

    if let (Some(index), false) = (best_fn, is_ambiguous) {
        return Ok(index);
    }
    let mut candidates = String::new();
    let mut cursor = Some(first);
    while let Some(index) = cursor {
        let func = &table[index];
        cursor = func.overload_next;
        if func.is_complete {
            let cls_name = func
                .parent_class
                .as_ref()
                .map(|c| format!("{c}::"))
                .unwrap_or_default();
            candidates.push_str(&format!(
                "\ncandidate: {} {}{}",
                func.return_type,
                cls_name,
                func.original
            ));
            candidates.push_str(&types_to_str(&func.arg_types));
        }
    }
    Err(OverloadError {
        diag: if is_ambiguous { "OverloadAmbiguous" } else { "OverloadNotFound" },
        name: name.to_string(),
        arg_types: types_to_str(arg_types),
        candidates,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn exact_or_none(from: &str, to: &str, _vec: bool) -> MatchRank {
        if from == to {
            MatchRank::new(Rank::Exact)
        } else if from == "int" && to == "float" {
            MatchRank::new(Rank::Promotion)
        } else {
            MatchRank::new(Rank::None)
        }
    }

    fn table() -> Vec<SymbolFunction> {
        let mut a = SymbolFunction::new("f", "float");
        a.add_argument(false, "float", "");
        a.overload_next = Some(1);
        let mut b = SymbolFunction::new("f", "int");
        b.add_argument(false, "int", "");
        b.overload_next = Some(2);
        let mut c = SymbolFunction::new("f", "void");
        c.add_argument(false, "float", "");
        c.add_argument(false, "int", "0");
        vec![a, b, c]
    }

    #[test]
    fn picks_exact_over_promotion() {
        let t = table();
        let args = vec!["int".to_string()];
        assert_eq!(lookup_overload(&t, 0, "f", &args, &exact_or_none), Ok(1));
        let args = vec!["float".to_string(), "int".to_string()];
        assert_eq!(lookup_overload(&t, 0, "f", &args, &exact_or_none), Ok(2));
    }

    #[test]
    fn ambiguous_and_not_found() {
        let mut t = table();
        t[2].arg_types = vec!["float".into()];
        t[2].arg_defaults = vec![String::new()];
        let args = vec!["float".to_string()];
        let err = lookup_overload(&t, 0, "f", &args, &exact_or_none).unwrap_err();
        assert_eq!(err.diag, "OverloadAmbiguous");
        assert!(err.candidates.contains("candidate: float f(float)"));
        let args = vec!["bool".to_string()];
        let err = lookup_overload(&t, 0, "f", &args, &exact_or_none).unwrap_err();
        assert_eq!(err.diag, "OverloadNotFound");
        assert_eq!(err.arg_types, "(bool)");
    }

    #[test]
    fn template_tie_break_and_incomplete_skip() {
        let mut t = table();
        t[0].is_specialization = true;
        t[2].arg_types = vec!["float".into()];
        t[2].arg_defaults = vec![String::new()];
        let args = vec!["float".to_string()];
        // Non-template candidate 2 wins the tie over specialization 0.
        assert_eq!(lookup_overload(&t, 0, "f", &args, &exact_or_none), Ok(2));
        t[2].is_complete = false;
        assert_eq!(lookup_overload(&t, 0, "f", &args, &exact_or_none), Ok(0));
    }

    #[test]
    fn compatibility_and_rendering() {
        let mut f = SymbolFunction::new("main", "void");
        f.entry_point_type = EntryPointType::Vert;
        assert!(f.is_compatible(ResourceType::Position));
        assert!(f.is_compatible(ResourceType::Layer));
        assert!(!f.is_compatible(ResourceType::FragCoord));
        assert!(!f.is_compatible(ResourceType::Sampler));
        f.entry_point_type = EntryPointType::Comp;
        assert!(f.is_compatible(ResourceType::WorkGroupId));
        assert_eq!(entry_point_type_to_str(EntryPointType::Frag), "fragment");
        assert_eq!(types_to_str(&[]), "()");
        assert_eq!(types_to_str(&["float".into(), "int".into()]), "(float, int)");
    }
}
