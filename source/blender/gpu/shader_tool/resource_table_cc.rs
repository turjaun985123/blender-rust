//! Rust mirror of upstream Blender file `source/blender/gpu/shader_tool/resource_table.cc`.
//!
//! Self-contained; not module-wired. Written, not run (write-only program).
//! Shader resource table (SRT) lowering over a text stand-in for the token
//! parser: `srt_t<T>` accessor-template lint/removal, `srt_access` member
//! access, SRT argument guards, resource-access function guards, `using`
//! lowering, parsing SRT/interface structs into metadata (resources, vertex
//! inputs/outputs, fragment outputs/inputs) with generated `new_()` and
//! `access_*` macros, and resource-macro placeholder expansion.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shader_tool/resource_table.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 844;

/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: SRT accessor/member/argument/access-function/using/resource-table/placeholder lowering mirrored over a text stand-in; token-scope/AST parser and metadata types are local equivalents";

/// Kind of interface struct, from its members' attributes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SrtType {
    Undefined,
    None,
    ResourceTable,
    VertexInput,
    VertexOutput,
    FragmentOutput,
    FragmentInput,
}

impl SrtType {
    pub fn expected_message(self) -> &'static str {
        match self {
            SrtType::ResourceTable => "Structure expected to contain resources...",
            SrtType::VertexInput => "Structure expected to contain vertex inputs...",
            SrtType::VertexOutput => "Structure expected to contain vertex outputs...",
            SrtType::FragmentOutput => "Structure expected to contain fragment outputs...",
            SrtType::FragmentInput => "Structure expected to contain fragment inputs...",
            SrtType::None => "Structure expected to contain plain data...",
            SrtType::Undefined => "",
        }
    }
    pub fn member_message(self) -> &'static str {
        match self {
            SrtType::ResourceTable => "...but member declared as resource.",
            SrtType::VertexInput => "...but member declared as vertex input.",
            SrtType::VertexOutput => "...but member declared as vertex output.",
            SrtType::FragmentOutput => "...but member declared as fragment output.",
            SrtType::FragmentInput => "...but member declared as fragment input.",
            SrtType::None => "...but member declared as plain data.",
            SrtType::Undefined => "",
        }
    }
}

pub const RESOURCE_TABLE_ATTRIBUTES: &[&str] = &[
    "sampler", "image", "uniform", "storage", "acceleration_structure", "shared",
    "push_constant", "compilation_constant", "specialization_constant", "legacy_info",
    "legacy_iface", "resource_table",
];

/// Legacy resource accessor functions guarded by create-info presence.
pub const RESOURCE_ACCESS_FUNCTIONS: &[&str] = &[
    "specialization_constant_get", "shared_variable_get", "push_constant_get", "interface_get",
    "resource_table_get", "attribute_get", "buffer_get", "sampler_get", "image_get",
];

/// One parsed resource member.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct ParsedResource {
    pub line: u32,
    pub var_type: String,
    pub var_name: String,
    pub array: String,
    pub res_type: String,
    pub res_slot: String,
    pub res_qualifier: String,
    pub res_format: String,
    pub res_value: String,
    pub res_condition: String,
    pub res_frequency: String,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct ParsedVertInput {
    pub line: u32,
    pub var_type: String,
    pub var_name: String,
    pub slot: String,
    pub res_condition: String,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct ParsedAttribute {
    pub line: u32,
    pub var_type: String,
    pub var_name: String,
    pub interpolation_mode: String,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct ParsedFragOutput {
    pub line: u32,
    pub var_type: String,
    pub var_name: String,
    pub slot: String,
    pub raster_order_group: String,
    pub dual_source: String,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct ParsedFragInput {
    pub line: u32,
    pub var_type: String,
    pub var_name: String,
    pub slot: String,
    pub image_type: String,
    pub raster_order_group: String,
}

/// Metadata produced by `lower_resource_table`.
#[derive(Debug, Default, Clone)]
pub struct ResourceMetadata {
    pub resource_tables: Vec<(String, Vec<ParsedResource>)>,
    pub vertex_inputs: Vec<(String, Vec<ParsedVertInput>)>,
    pub stage_interfaces: Vec<(String, Vec<ParsedAttribute>)>,
    pub fragment_outputs: Vec<(String, Vec<ParsedFragOutput>)>,
    pub fragment_inputs: Vec<(String, Vec<ParsedFragInput>)>,
}

/// One `[[attr(args)]]` attribute.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attribute {
    pub name: String,
    pub args: Vec<String>,
}

pub fn parse_attributes(text: &str) -> Vec<Attribute> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(open) = rest.find("[[") {
        let Some(close) = rest[open..].find("]]").map(|o| open + o) else { break };
        let inner = &rest[open + 2..close];
        for part in split_top_level(inner, ',') {
            let part = part.trim();
            if part.is_empty() {
                continue;
            }
            match (part.find('('), part.rfind(')')) {
                (Some(a), Some(b)) if b > a => out.push(Attribute {
                    name: part[..a].trim().to_string(),
                    args: split_top_level(&part[a + 1..b], ',')
                        .into_iter()
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty())
                        .collect(),
                }),
                _ => out.push(Attribute { name: part.to_string(), args: Vec::new() }),
            }
        }
        rest = &rest[close + 2..];
    }
    out
}

pub fn split_top_level(text: &str, separator: char) -> Vec<String> {
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut start = 0;
    for (i, c) in text.char_indices() {
        match c {
            '(' | '[' | '{' | '<' => depth += 1,
            ')' | ']' | '}' | '>' => depth -= 1,
            _ if c == separator && depth == 0 => {
                out.push(text[start..i].to_string());
                start = i + 1;
            }
            _ => {}
        }
    }
    out.push(text[start..].to_string());
    out
}

/// Condition attribute -> C++ condition function body text.
pub fn condition_body(condition: &str) -> String {
    let mut out = String::new();
    for word in condition.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')) {
        if !word.is_empty() && !word.chars().next().unwrap().is_ascii_digit() {
            out.push_str(&format!(
                "int {word} = ShaderCreateInfo::find_constant(constants, \"{word}\"); "
            ));
        }
    }
    out.push_str(&format!("return ({condition});"));
    out
}

/// Parse one resource member's attributes into a [`ParsedResource`].
pub fn parse_resource(
    attributes: &[Attribute],
    var_type: &str,
    var_name: &str,
    array: &str,
    line: u32,
    errors: &mut Vec<String>,
) -> ParsedResource {
    let mut resource = ParsedResource {
        line,
        var_type: var_type.to_string(),
        var_name: var_name.to_string(),
        array: array.to_string(),
        ..Default::default()
    };
    for attr in attributes {
        let arg = |i: usize| attr.args.get(i).cloned().unwrap_or_default();
        match attr.name.as_str() {
            "sampler" | "uniform" => {
                resource.res_type = attr.name.clone();
                resource.res_slot = arg(0);
            }
            "image" => {
                resource.res_type = attr.name.clone();
                resource.res_slot = arg(0);
                resource.res_qualifier = arg(1);
                resource.res_format = arg(2);
            }
            "storage" | "acceleration_structure" => {
                resource.res_type = attr.name.clone();
                resource.res_slot = arg(0);
                resource.res_qualifier = arg(1);
            }
            "shared" | "push_constant" | "compilation_constant" | "resource_table"
            | "legacy_info" | "legacy_iface" => {
                resource.res_type = attr.name.clone();
            }
            "specialization_constant" => {
                resource.res_type = attr.name.clone();
                resource.res_value = attr.args.join(", ");
            }
            "condition" => {
                resource.res_condition = condition_body(&attr.args.join(", "));
            }
            "frequency" => resource.res_frequency = arg(0),
            _ => errors.push("Invalid attribute in resource table".to_string()),
        }
    }
    resource
}

const MATRIX_TYPES: &[&str] = &["float3x3", "float2x2", "float4x4", "float3x4"];

pub fn parse_vertex_input(
    attributes: &[Attribute],
    var_type: &str,
    var_name: &str,
    is_array: bool,
    line: u32,
    errors: &mut Vec<String>,
) -> ParsedVertInput {
    if is_array {
        errors.push("Array are not supported as vertex attributes".to_string());
    }
    if MATRIX_TYPES.contains(&var_type) {
        errors.push("Matrices are not supported as vertex attributes".to_string());
    }
    let mut vert_in = ParsedVertInput {
        line,
        var_type: var_type.to_string(),
        var_name: var_name.to_string(),
        ..Default::default()
    };
    for attr in attributes {
        match attr.name.as_str() {
            "attribute" => vert_in.slot = attr.args.first().cloned().unwrap_or_default(),
            "condition" => vert_in.res_condition = condition_body(&attr.args.join(", ")),
            _ => errors.push("Invalid attribute in vertex input interface".to_string()),
        }
    }
    vert_in
}

pub fn parse_vertex_output(
    struct_name: &str,
    attributes: &[Attribute],
    var_type: &str,
    var_name: &str,
    is_array: bool,
    line: u32,
    errors: &mut Vec<String>,
) -> ParsedAttribute {
    if is_array {
        errors.push("Array are not supported in stage interface".to_string());
    }
    if MATRIX_TYPES.contains(&var_type) {
        errors.push("Matrices are not supported in stage interface".to_string());
    }
    let interpolation = attributes.first().map(|a| a.name.clone()).unwrap_or_default();
    if !["smooth", "flat", "no_perspective"].contains(&interpolation.as_str()) {
        errors.push("Invalid attribute in shader stage interface".to_string());
    }
    ParsedAttribute {
        line,
        var_type: var_type.to_string(),
        var_name: format!("{struct_name}_{var_name}"),
        interpolation_mode: interpolation,
    }
}

pub fn parse_fragment_output(
    struct_name: &str,
    attributes: &[Attribute],
    var_type: &str,
    var_name: &str,
    line: u32,
    errors: &mut Vec<String>,
) -> ParsedFragOutput {
    let mut frag = ParsedFragOutput {
        line,
        var_type: var_type.to_string(),
        var_name: format!("{struct_name}_{var_name}"),
        ..Default::default()
    };
    for attr in attributes {
        match attr.name.as_str() {
            "frag_color" => frag.slot = attr.args.first().cloned().unwrap_or_default(),
            "raster_order_group" => {
                frag.raster_order_group = attr.args.first().cloned().unwrap_or_default()
            }
            "index" => frag.dual_source = attr.args.first().cloned().unwrap_or_default(),
            _ => errors.push("Invalid attribute in fragment output interface".to_string()),
        }
    }
    frag
}

pub fn parse_fragment_input(
    struct_name: &str,
    attributes: &[Attribute],
    var_type: &str,
    var_name: &str,
    line: u32,
    errors: &mut Vec<String>,
) -> ParsedFragInput {
    let mut frag = ParsedFragInput {
        line,
        var_type: var_type.to_string(),
        var_name: format!("{struct_name}_{var_name}"),
        ..Default::default()
    };
    for attr in attributes {
        match attr.name.as_str() {
            "subpass_input" => {
                frag.slot = attr.args.first().cloned().unwrap_or_default();
                frag.image_type = attr.args.get(1).cloned().unwrap_or_default();
            }
            "raster_order_group" => {
                frag.raster_order_group = attr.args.first().cloned().unwrap_or_default()
            }
            _ => errors.push("Invalid attribute in fragment input interface".to_string()),
        }
    }
    frag
}

pub fn classify_member(attributes: &[Attribute]) -> Option<SrtType> {
    let first = attributes.first()?;
    let name = first.name.as_str();
    if RESOURCE_TABLE_ATTRIBUTES.contains(&name) {
        Some(SrtType::ResourceTable)
    } else if name == "attribute" {
        Some(SrtType::VertexInput)
    } else if ["flat", "smooth", "no_perspective"].contains(&name) {
        Some(SrtType::VertexOutput)
    } else if ["frag_color", "frag_depth", "frag_stencil_ref"].contains(&name) {
        Some(SrtType::FragmentOutput)
    } else if name == "subpass_input" {
        Some(SrtType::FragmentInput)
    } else {
        None
    }
}

/// Create-info placeholder for a resource table (see processor.cc).
pub fn get_create_info_placeholder(name: &str) -> String {
    let mut placeholder = String::new();
    for kind in ["RES_PASS", "RES_BATCH", "RES_GEOMETRY", "RES_SHARED_VARS"] {
        placeholder.push_str(&format!(
            "#ifdef CREATE_INFO_{kind}_{name}\nCREATE_INFO_{kind}_{name}\n#endif\n"
        ));
    }
    placeholder
}

/// Generated `new_()` constructor plus `access_<SRT>_<member>()` macros.
pub fn srt_ctor_and_macros(name: &str, members: &[ParsedResource], end_line: u32) -> (String, String) {
    let has_srt_members = members.iter().any(|m| m.res_type == "resource_table");
    let mut ctor = format!("\nstatic {name} new_()\n{{\n  {name} result;\n");
    if !has_srt_members {
        ctor.push_str("  result._pad = 0;\n");
    }
    for member in members {
        if member.res_type == "resource_table" {
            ctor.push_str(&format!(
                "  result.{} = {}::new_();\n",
                member.var_name, member.var_type
            ));
        }
    }
    ctor.push_str(&format!("  return result;\n#line {end_line}\n}}\n"));

    let mut macros = String::new();
    for member in members {
        if member.res_type == "resource_table" {
            macros.push_str(&format!(
                "#define access_{name}_{}() {}_ctor_()\n",
                member.var_name, member.var_type
            ));
        } else {
            macros.push_str(&format!("#define access_{name}_{}() {}\n", member.var_name, member.var_name));
        }
    }
    (ctor, macros)
}

/// One struct member declaration line, parsed.
#[derive(Debug, Clone)]
pub struct MemberDecl {
    pub attributes: Vec<Attribute>,
    pub var_type: String,
    pub var_name: String,
    pub array: String,
    pub is_reference: bool,
    pub text: String,
}

pub fn parse_member(text: &str) -> Option<MemberDecl> {
    let attributes = parse_attributes(text);
    let mut decl = text.trim().trim_end_matches(';').trim().to_string();
    // Strip attribute groups.
    while let Some(open) = decl.find("[[") {
        let close = decl[open..].find("]]").map(|o| open + o + 2)?;
        decl.replace_range(open..close, " ");
    }
    let decl = decl.split_whitespace().collect::<Vec<_>>().join(" ");
    let (decl, array) = match (decl.find('['), decl.rfind(']')) {
        (Some(a), Some(b)) if b > a => (decl[..a].trim().to_string(), decl[a..=b].to_string()),
        _ => (decl, String::new()),
    };
    let words: Vec<&str> = decl.split_whitespace().collect();
    if words.len() < 2 {
        return None;
    }
    let var_name = words[words.len() - 1].trim_start_matches('&').to_string();
    let is_reference = words[words.len() - 1].starts_with('&')
        || words.get(words.len() - 2) == Some(&"&");
    let var_type = words[..words.len() - 1]
        .iter()
        .filter(|w| **w != "const" && **w != "&")
        .last()
        .copied()
        .unwrap_or("")
        .to_string();
    Some(MemberDecl { attributes, var_type, var_name, array, is_reference, text: text.to_string() })
}

/// Lint/remove `srt_t<T>` wrappers on `[[resource_table]]` members.
/// Both the token and AST variants share this logic upstream.
pub fn lower_srt_accessor_templates(src: &str, errors: &mut Vec<String>) -> String {
    let mut out = String::new();
    for line in src.lines() {
        let mut line = line.to_string();
        if let Some(member) = parse_member(&line) {
            let is_resource_table =
                member.attributes.iter().any(|a| a.name == "resource_table");
            let is_srt = member.var_type.starts_with("srt_t");
            if is_srt && !is_resource_table {
                errors.push(
                    "The srt_t<T> template is only to be used with members declared with the [[resource_table]] attribute."
                        .to_string(),
                );
            }
            if is_resource_table {
                if !is_srt {
                    errors.push(
                        "Members declared with the [[resource_table]] attribute must wrap their type with the srt_t<T> template."
                            .to_string(),
                    );
                }
                if !member.array.is_empty() {
                    errors.push("[[resource_table]] members cannot be arrays.".to_string());
                }
                if member.is_reference {
                    errors.push("[[resource_table]] members cannot be references.".to_string());
                }
            }
            if is_srt && is_resource_table {
                // Remove the template but keep the wrapped type.
                if let Some(open) = line.find("srt_t<") {
                    if let Some(close) = line[open..].rfind('>') {
                        let inner = line[open + 6..open + close].to_string();
                        line.replace_range(open..open + close + 1, &inner);
                    }
                }
            }
        }
        out.push_str(&line);
        out.push('\n');
    }
    out
}

/// AST variant of the accessor-template lint.
pub fn lower_srt_accessor_templates_ast(src: &str, errors: &mut Vec<String>) -> String {
    lower_srt_accessor_templates(src, errors)
}

/// `srt.member` -> `srt_access(Type, member)` for SRT variables; the
/// attribute is erased and reference arguments become copies.
pub fn lower_srt_member_access(
    src: &str,
    srt_type: &str,
    srt_var: &str,
    errors: &mut Vec<String>,
) -> String {
    let _ = errors;
    let mut out = String::new();
    let mut rest = src;
    let needle = format!("{srt_var}.");
    while let Some(pos) = rest.find(&needle) {
        let before_ok = pos == 0
            || !(rest.as_bytes()[pos - 1] as char).is_ascii_alphanumeric()
                && rest.as_bytes()[pos - 1] != b'_' && rest.as_bytes()[pos - 1] != b'.';
        let member_start = pos + needle.len();
        let member_end = rest[member_start..]
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
            .map(|o| member_start + o)
            .unwrap_or(rest.len());
        out.push_str(&rest[..pos]);
        if before_ok && member_end > member_start {
            out.push_str(&format!("srt_access({srt_type}, {})", &rest[member_start..member_end]));
        } else {
            out.push_str(&rest[pos..member_end]);
        }
        rest = &rest[member_end..];
    }
    out.push_str(rest);
    out
}

/// Guard condition for a function using SRT arguments:
/// `defined(CREATE_INFO_<Type>)`, optionally
/// `(!(SRT_CONSTANT_<cond>) || defined(...))`, joined with ` && `.
pub fn srt_arguments_condition(args: &[(String, Option<String>)]) -> String {
    let mut condition = String::new();
    for (ty, cond) in args {
        condition.push_str(" && ");
        if let Some(cond) = cond {
            condition.push_str(&format!("(!(SRT_CONSTANT_{cond}) ||"));
        }
        condition.push_str(&format!("defined(CREATE_INFO_{ty})"));
        if cond.is_some() {
            condition.push(')');
        }
    }
    condition.trim_start_matches(" && ").to_string()
}

/// Wrap a function using SRT arguments in `#if`/`#endif`.
pub fn lower_srt_arguments(src: &str, args: &[(String, Option<String>)]) -> String {
    let condition = srt_arguments_condition(args);
    if condition.is_empty() {
        return src.to_string();
    }
    format!("#if {condition}\n{src}\n#endif\n")
}

/// Guard for a scope using a legacy resource accessor:
/// `defined(CREATE_INFO_<info>)`; validates the symbol name argument.
pub fn resource_access_condition(
    src: &str,
    errors: &mut Vec<String>,
) -> Option<String> {
    for func in RESOURCE_ACCESS_FUNCTIONS {
        if let Some(pos) = src.find(&format!("{func}(")) {
            let rest = src[pos + func.len() + 1..].trim_start();
            let name: String = rest
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect();
            if name.is_empty() {
                errors.push("Expecting symbol name".to_string());
                return None;
            }
            return Some(format!("defined(CREATE_INFO_{name})"));
        }
    }
    None
}

/// Lower `using` directives inside a scope: replace later occurrences of
/// the brought-in symbol with its qualified name and erase the directive.
/// `using namespace` and global-scope `using` are errors.
pub fn lower_using(
    src: &str,
    scope_kind: &str,
    namespace_name: &str,
    errors: &mut Vec<String>,
) -> String {
    if src.contains("using namespace") {
        errors.push(
            "Unsupported `using namespace`. Add individual `using` directives for each needed symbol."
                .to_string(),
        );
    }
    let mut out = String::new();
    let mut replacements: Vec<(String, String, bool)> = Vec::new(); // (from, to, replace_fn)
    for line in src.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("using ") {
            if scope_kind == "global" {
                errors.push("The `using` keyword is not allowed in global scope.".to_string());
                out.push_str(line);
                out.push('\n');
                continue;
            }
            let rest = rest.trim_end_matches(';').trim();
            let (from, to) = match rest.split_once('=') {
                Some((alias, target)) => (alias.trim().to_string(), target.trim().to_string()),
                None => {
                    let target = rest.to_string();
                    let from = target.rsplit("::").next().unwrap_or(&target).to_string();
                    (from, target)
                }
            };
            if scope_kind == "namespace" {
                let prefix = to.rsplit_once("::").map(|(p, _)| p).unwrap_or("");
                if prefix != namespace_name {
                    errors.push(
                        "The `using` keyword is only allowed in namespace scope to make visible symbols from the same namespace declared in another scope, potentially from another file."
                            .to_string(),
                    );
                    out.push_str(line);
                    out.push('\n');
                    continue;
                }
            }
            let use_alias = from != to.rsplit("::").next().unwrap_or(&to);
            replacements.push((from, to.replace("::", "_"), !use_alias));
            continue; // erase directive
        }
        let mut line = line.to_string();
        for (from, to, replace_fn) in &replacements {
            line = replace_symbol(&line, from, to, *replace_fn);
        }
        out.push_str(&line);
        out.push('\n');
    }
    if out.contains("using ") && !out.contains("using namespace") {
        // Any using we could not process.
        for line in out.lines() {
            if line.trim_start().starts_with("using ") {
                errors.push("Unsupported `using` keyword usage.".to_string());
                break;
            }
        }
    }
    out
}

fn replace_symbol(src: &str, from: &str, to: &str, replace_fn: bool) -> String {
    let mut out = String::new();
    let mut rest = src;
    while let Some(pos) = rest.find(from) {
        let before_ok = pos == 0
            || !(rest.as_bytes()[pos - 1] as char).is_ascii_alphanumeric()
                && rest.as_bytes()[pos - 1] != b'_' && rest.as_bytes()[pos - 1] != b':';
        let after = pos + from.len();
        let after_ok = after >= rest.len()
            || !(rest.as_bytes()[after] as char).is_ascii_alphanumeric()
                && rest.as_bytes()[after] != b'_';
        let is_call = rest[after..].trim_start().starts_with('(');
        out.push_str(&rest[..pos]);
        if before_ok && after_ok && (replace_fn || !is_call) {
            out.push_str(to);
        } else {
            out.push_str(from);
        }
        rest = &rest[after..];
    }
    out.push_str(rest);
    out
}

/// Parse interface structs into metadata, strip resource attributes, and
/// generate SRT constructors/macros/placeholders. Returns rewritten source.
pub fn lower_resource_table(
    src: &str,
    metadata: &mut ResourceMetadata,
    errors: &mut Vec<String>,
) -> String {
    let mut out = String::new();
    let mut rest = src;
    loop {
        let Some(struct_pos) = rest.find("struct ") else {
            out.push_str(rest);
            break;
        };
        let Some(open) = rest[struct_pos..].find('{').map(|o| struct_pos + o) else {
            out.push_str(rest);
            break;
        };
        let name = rest[struct_pos + 7..open].trim().trim_end_matches(':').trim().to_string();
        let Some(close) = matching_brace(rest, open) else {
            out.push_str(rest);
            break;
        };
        let body = &rest[open + 1..close];
        let end_line = rest[..close].matches('\n').count() as u32 + 1;

        let mut srt_type = SrtType::Undefined;
        let mut resources = Vec::new();
        let mut vertex_in = Vec::new();
        let mut vertex_out = Vec::new();
        let mut fragment_out = Vec::new();
        let mut fragment_in = Vec::new();
        let mut kept_body = String::new();

        for stmt in body.split(';') {
            let text = stmt.trim();
            if text.is_empty() {
                continue;
            }
            let Some(member) = parse_member(text) else {
                kept_body.push_str(text);
                kept_body.push_str(";\n");
                continue;
            };
            let decl_type = if member.attributes.is_empty() {
                SrtType::None
            } else {
                match classify_member(&member.attributes) {
                    Some(t) => t,
                    None => {
                        kept_body.push_str(text);
                        kept_body.push_str(";\n");
                        continue;
                    }
                }
            };
            if srt_type == SrtType::Undefined {
                srt_type = decl_type;
            } else if srt_type != decl_type {
                errors.push(srt_type.expected_message().to_string());
                errors.push(decl_type.member_message().to_string());
            }
            let line = end_line;
            match decl_type {
                SrtType::ResourceTable => {
                    let resource = parse_resource(
                        &member.attributes,
                        &member.var_type,
                        &member.var_name,
                        &member.array,
                        line,
                        errors,
                    );
                    let is_nested = resource.res_type == "resource_table";
                    resources.push(resource);
                    if is_nested {
                        // Keep the member, strip attribute/const.
                        kept_body.push_str(&format!("{} {};\n", member.var_type, member.var_name));
                    }
                    // Other resources are erased from the struct.
                }
                SrtType::VertexInput => {
                    vertex_in.push(parse_vertex_input(
                        &member.attributes,
                        &member.var_type,
                        &member.var_name,
                        !member.array.is_empty(),
                        line,
                        errors,
                    ));
                    kept_body.push_str(&format!("{} {};\n", member.var_type, member.var_name));
                }
                SrtType::VertexOutput => {
                    vertex_out.push(parse_vertex_output(
                        &name,
                        &member.attributes,
                        &member.var_type,
                        &member.var_name,
                        !member.array.is_empty(),
                        line,
                        errors,
                    ));
                    kept_body.push_str(&format!("{} {};\n", member.var_type, member.var_name));
                }
                SrtType::FragmentOutput => {
                    fragment_out.push(parse_fragment_output(
                        &name,
                        &member.attributes,
                        &member.var_type,
                        &member.var_name,
                        line,
                        errors,
                    ));
                    kept_body.push_str(&format!("{} {};\n", member.var_type, member.var_name));
                }
                SrtType::FragmentInput => {
                    fragment_in.push(parse_fragment_input(
                        &name,
                        &member.attributes,
                        &member.var_type,
                        &member.var_name,
                        line,
                        errors,
                    ));
                    kept_body.push_str(&format!("{} {};\n", member.var_type, member.var_name));
                }
                SrtType::Undefined | SrtType::None => {
                    kept_body.push_str(text);
                    kept_body.push_str(";\n");
                }
            }
        }

        out.push_str(&rest[..struct_pos]);
        match srt_type {
            SrtType::ResourceTable => {
                let (ctor, macros) = srt_ctor_and_macros(&name, &resources, end_line);
                out.push_str(&macros);
                out.push_str(&get_create_info_placeholder(&name));
                out.push('\n');
                out.push_str(&format!(
                    "[[resource_table]] struct {name} {{\n{kept_body}{ctor}}};"
                ));
                metadata.resource_tables.push((name.clone(), resources));
            }
            SrtType::VertexInput => {
                out.push_str(&format!("struct {name} {{\n{kept_body}}};"));
                metadata.vertex_inputs.push((name.clone(), vertex_in));
            }
            SrtType::VertexOutput => {
                out.push_str(&format!("struct {name} {{\n{kept_body}}};"));
                metadata.stage_interfaces.push((name.clone(), vertex_out));
            }
            SrtType::FragmentOutput => {
                out.push_str(&format!("struct {name} {{\n{kept_body}}};"));
                metadata.fragment_outputs.push((name.clone(), fragment_out));
            }
            SrtType::FragmentInput => {
                out.push_str(&format!("struct {name} {{\n{kept_body}}};"));
                metadata.fragment_inputs.push((name.clone(), fragment_in));
            }
            SrtType::Undefined | SrtType::None => {
                out.push_str(&rest[struct_pos..=close]);
                if rest[close + 1..].starts_with(';') {
                    out.push(';');
                    rest = &rest[close + 2..];
                    continue;
                }
            }
        }
        rest = &rest[close + 1..];
        if rest.starts_with(';') {
            rest = &rest[1..];
        }
    }
    out
}

fn matching_brace(src: &str, open: usize) -> Option<usize> {
    let mut depth = 0i32;
    for (i, c) in src.char_indices().skip(open) {
        match c {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
            }
            _ => {}
        }
    }
    None
}

/// Split a pragma payload into word pairs.
pub fn split_into_pairs(text: &str) -> Vec<(String, String)> {
    let words: Vec<&str> = text.split(' ').filter(|w| !w.is_empty()).collect();
    words
        .chunks(2)
        .filter(|c| c.len() == 2)
        .map(|c| (c[0].to_string(), c[1].to_string()))
        .collect()
}

/// `#pragma resource_access a b c d` -> `#define a b` + `#define c d`;
/// `#pragma resource_defines Name` -> create-info placeholder.
pub fn lower_resource_macro_placeholder_ast(src: &str) -> String {
    let mut out = String::new();
    for line in src.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("#pragma resource_access ") {
            for (first, second) in split_into_pairs(trimmed) {
                if first != "#pragma" {
                    out.push_str(&format!("#define {first} {second}\n"));
                }
            }
        } else if let Some(rest) = trimmed.strip_prefix("#pragma resource_defines ") {
            let name = rest.split_whitespace().last().unwrap_or("");
            out.push_str(&get_create_info_placeholder(name));
        } else {
            out.push_str(line);
            out.push('\n');
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accessor_template_lint_and_removal() {
        let mut errors = Vec::new();
        let out = lower_srt_accessor_templates(
            "[[resource_table]] srt_t<Inner> inner;\n[[resource_table]] Inner bad;\nsrt_t<Inner> orphan;",
            &mut errors,
        );
        assert!(out.contains("[[resource_table]] Inner inner;"), "{out}");
        assert_eq!(errors.len(), 2);
    }

    #[test]
    fn member_access_and_guards() {
        let mut errors = Vec::new();
        assert_eq!(
            lower_srt_member_access("x = srt.color + other.color;", "Res", "srt", &mut errors),
            "x = srt_access(Res, color) + other.color;"
        );
        assert_eq!(
            srt_arguments_condition(&[("Res".into(), Some("USE".into()))]),
            "(!(SRT_CONSTANT_USE) ||defined(CREATE_INFO_Res))"
        );
        assert_eq!(
            resource_access_condition("buffer_get(MyInfo, x);", &mut errors).as_deref(),
            Some("defined(CREATE_INFO_MyInfo)")
        );
    }

    #[test]
    fn using_lowering() {
        let mut errors = Vec::new();
        let out = lower_using("using B::test;\nreturn test(a);", "function", "", &mut errors);
        assert!(out.contains("return B_test(a);"), "{out}");
        let mut errors = Vec::new();
        lower_using("using B = A::T;", "global", "", &mut errors);
        assert_eq!(errors[0], "The `using` keyword is not allowed in global scope.");
    }

    #[test]
    fn resource_table_parse_and_generate() {
        let mut metadata = ResourceMetadata::default();
        let mut errors = Vec::new();
        let out = lower_resource_table(
            "struct Res { [[sampler(0)]] sampler2D tex; [[resource_table]] Inner inner; };",
            &mut metadata,
            &mut errors,
        );
        assert!(errors.is_empty(), "{errors:?}");
        assert_eq!(metadata.resource_tables.len(), 1);
        assert_eq!(metadata.resource_tables[0].1[0].res_type, "sampler");
        assert!(out.contains("#define access_Res_tex() tex"), "{out}");
        assert!(out.contains("#define access_Res_inner() Inner_ctor_()"), "{out}");
        assert!(out.contains("result.inner = Inner::new_();"), "{out}");
        assert!(out.contains("CREATE_INFO_RES_PASS_Res"), "{out}");
    }

    #[test]
    fn mixed_members_error_and_placeholder() {
        let mut metadata = ResourceMetadata::default();
        let mut errors = Vec::new();
        lower_resource_table(
            "struct Bad { [[sampler(0)]] sampler2D tex; int plain; };",
            &mut metadata,
            &mut errors,
        );
        assert!(errors.iter().any(|e| e.contains("expected to contain resources")));
        let out = lower_resource_macro_placeholder_ast(
            "#pragma resource_access access_Res_tex tex\n#pragma resource_defines Res\n",
        );
        assert!(out.contains("#define access_Res_tex tex"), "{out}");
        assert!(out.contains("CREATE_INFO_RES_PASS_Res"), "{out}");
    }
}
