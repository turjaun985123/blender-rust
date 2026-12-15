// Rust mirror of upstream Blender file `source/blender/gpu/shader_tool/function.cc`.
// Self-contained; not module-wired. Written, not run (write-only program).
// Entry-point lowering: `[[vertex]]`/`[[fragment]]`/`[[compute]]`
// functions, builtin argument attributes -> globals + create-info
// declarations; then signature stripping behind `ENTRY_POINT_<name>`.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shader_tool/function.cc";
pub const ORIGINAL_LINES: u32 = 543;
pub const STATUS: &str = "written-partial: token-pattern parser (text stand-in)";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Stage {
    #[default]
    None,
    Vertex,
    Fragment,
    Compute,
}

#[derive(Clone, Debug, Default)]
pub struct Metadata {
    pub builtins: Vec<String>,
    pub create_infos_declarations: Vec<String>,
}

#[derive(Clone, Debug, Default)]
pub struct SourceProcessor {
    pub errors: Vec<String>,
    pub metadata: Metadata,
}
impl SourceProcessor {
    pub fn report_error(&mut self, message: &str) {
        self.errors.push(message.to_string());
    }
}

#[derive(Clone, Debug, Default)]
pub struct EntryPoint {
    pub stage: Stage,
    pub name: String,
    pub return_type: String,
    pub args: String,
    pub body: String,
    pub local_size: String,
    pub metal_max_threads: String,
    pub early_fragment_tests: bool,
    pub clip_control: bool,
    pub texture_atomic: bool,
    pub start: usize,
    pub end: usize,
    pub args_start: usize,
    pub args_end: usize,
}

/// Builtin argument attribute descriptor.
pub struct BuiltinArg {
    pub attr: &'static str,
    pub stage: Stage,
    pub required_decl: &'static str, // e.g. "const int"
    pub replacement: &'static str,
    pub builtin_hash_name: Option<&'static str>,
    pub create_info: &'static str,
}
pub const BUILTIN_ARGS: &[BuiltinArg] = &[
    BuiltinArg { attr: "vertex_id", stage: Stage::Vertex,
        required_decl: "const int", replacement: "gl_VertexID",
        builtin_hash_name: Some("gl_VertexID"),
        create_info: "BUILTINS(BuiltinBits::VERTEX_ID)\n" },
    BuiltinArg { attr: "instance_id", stage: Stage::Vertex,
        required_decl: "const int", replacement: "gl_InstanceID",
        builtin_hash_name: Some("gl_InstanceID"),
        create_info: "BUILTINS(BuiltinBits::INSTANCE_ID)\n" },
    BuiltinArg { attr: "instance_index", stage: Stage::Vertex,
        required_decl: "const int", replacement: "gpu_InstanceIndex",
        builtin_hash_name: Some("gpu_InstanceIndex"),
        create_info: "BUILTINS(BuiltinBits::INSTANCE_ID)\n" },
    BuiltinArg { attr: "base_instance", stage: Stage::Vertex,
        required_decl: "const int", replacement: "gpu_BaseInstance",
        builtin_hash_name: Some("gpu_BaseInstance"),
        create_info: "BUILTINS(BuiltinBits::INSTANCE_ID)\n" },
    BuiltinArg { attr: "point_size", stage: Stage::Vertex,
        required_decl: "float", replacement: "gl_PointSize",
        builtin_hash_name: None,
        create_info: "BUILTINS(BuiltinBits::POINT_SIZE)\n" },
    BuiltinArg { attr: "position", stage: Stage::Vertex,
        required_decl: "float4", replacement: "gl_Position",
        builtin_hash_name: None, create_info: "" },
    BuiltinArg { attr: "frag_coord", stage: Stage::Fragment,
        required_decl: "const float4", replacement: "gl_FragCoord",
        builtin_hash_name: None,
        create_info: "BUILTINS(BuiltinBits::FRAG_COORD)\n" },
    BuiltinArg { attr: "point_coord", stage: Stage::Fragment,
        required_decl: "const float2", replacement: "gl_PointCoord",
        builtin_hash_name: None,
        create_info: "BUILTINS(BuiltinBits::POINT_COORD)\n" },
    BuiltinArg { attr: "front_facing", stage: Stage::Fragment,
        required_decl: "const bool", replacement: "gl_FrontFacing",
        builtin_hash_name: None,
        create_info: "BUILTINS(BuiltinBits::FRONT_FACING)\n" },
    BuiltinArg { attr: "global_invocation_id", stage: Stage::Compute,
        required_decl: "const uint3", replacement: "gl_GlobalInvocationID",
        builtin_hash_name: None,
        create_info: "BUILTINS(BuiltinBits::GLOBAL_INVOCATION_ID)\n" },
    BuiltinArg { attr: "local_invocation_id", stage: Stage::Compute,
        required_decl: "const uint3", replacement: "gl_LocalInvocationID",
        builtin_hash_name: None,
        create_info: "BUILTINS(BuiltinBits::LOCAL_INVOCATION_ID)\n" },
    BuiltinArg { attr: "local_invocation_index", stage: Stage::Compute,
        required_decl: "const uint", replacement: "gl_LocalInvocationIndex",
        builtin_hash_name: None,
        create_info: "BUILTINS(BuiltinBits::LOCAL_INVOCATION_INDEX)\n" },
    BuiltinArg { attr: "work_group_id", stage: Stage::Compute,
        required_decl: "const uint3", replacement: "gl_WorkGroupID",
        builtin_hash_name: None,
        create_info: "BUILTINS(BuiltinBits::WORK_GROUP_ID)\n" },
    BuiltinArg { attr: "num_work_groups", stage: Stage::Compute,
        required_decl: "const uint3", replacement: "gl_NumWorkGroups",
        builtin_hash_name: None,
        create_info: "BUILTINS(BuiltinBits::NUM_WORK_GROUP)\n" },
];

fn stage_name(stage: Stage) -> &'static str {
    match stage {
        Stage::Vertex => "vertex",
        Stage::Fragment => "fragment",
        Stage::Compute => "compute",
        Stage::None => "",
    }
}

#[derive(Clone, Debug, Default)]
pub struct Argument {
    pub attrs: Vec<String>,
    pub is_const: bool,
    pub is_ref: bool,
    pub ty: String,
    pub name: String,
    pub condition: String,
}

pub fn parse_arguments(args: &str) -> Vec<Argument> {
    let mut out = Vec::new();
    for part in split_top_level(args, ',') {
        let part = part.trim();
        if part.is_empty() { continue; }
        let mut arg = Argument::default();
        let mut rest = part;
        while let Some(attr) = rest.strip_prefix("[[") {
            let Some(end) = attr.find("]]") else { break };
            let inner = attr[..end].trim();
            if let Some(cond) = inner.strip_prefix("condition(") {
                arg.condition = cond.trim_end_matches(')').trim().to_string();
            }
            arg.attrs.push(inner.split('(').next().unwrap_or(inner)
                .trim().to_string());
            rest = attr[end + 2..].trim();
        }
        let words: Vec<&str> = rest.split_whitespace().collect();
        let mut idx = 0;
        if words.get(idx) == Some(&"const") {
            arg.is_const = true;
            idx += 1;
        }
        if let Some(ty) = words.get(idx) {
            arg.ty = ty.trim_end_matches('&').to_string();
            arg.is_ref = ty.ends_with('&')
                || words.get(idx + 1).map_or(false, |w| w.starts_with('&'));
            idx += 1;
        }
        if let Some(name) = words.get(idx) {
            arg.name = name.trim_start_matches('&')
                .trim_end_matches(|c| c == '(' || c == ')').to_string();
        }
        out.push(arg);
    }
    out
}

fn split_top_level(s: &str, sep: char) -> Vec<String> {
    let mut parts = Vec::new();
    let mut depth = 0i32;
    let mut start = 0;
    for (i, c) in s.char_indices() {
        match c {
            '(' | '[' | '{' | '<' => depth += 1,
            ')' | ']' | '}' | '>' => depth -= 1,
            _ if c == sep && depth == 0 => {
                parts.push(s[start..i].to_string());
                start = i + 1;
            }
            _ => {}
        }
    }
    parts.push(s[start..].to_string());
    parts
}

/// Condition attribute -> lambda over compilation constants.
pub fn parse_condition(condition: &str) -> String {
    if condition.is_empty() { return String::new(); }
    let mut cond = String::new();
    for word in condition.split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
        .filter(|w| !w.is_empty() && !w.chars().next().unwrap().is_ascii_digit()) {
        cond += &format!(
            "int {word} = ShaderCreateInfo::find_constant(constants, \"{word}\"); ");
    }
    cond += &format!("return {condition};");
    format!(", [](blender::Span<CompilationConstant> constants) {{ {cond}}}")
}

impl SourceProcessor {
    pub fn lower_entry_points(&mut self, source: &str) -> String {
        let mut out = source.to_string();
        // Process last-to-first so byte ranges stay valid.
        let entries = find_entry_points(source);
        for entry in entries.iter().rev() {
            if entry.return_type != "void" {
                self.report_error("Entry point function must return void.");
                continue;
            }
            let mut create_info = String::new();
            if !entry.local_size.is_empty() {
                if entry.stage != Stage::Compute {
                    self.report_error(
                        "Only compute entry point function can use \
                         [[local_size(x,y,z)]].");
                } else {
                    create_info += &format!("LOCAL_GROUP_SIZE{}\n", entry.local_size);
                }
            }
            if entry.early_fragment_tests {
                if entry.stage != Stage::Fragment {
                    self.report_error(
                        "Only fragment entry point function can use \
                         [[use_early_frag_test]].");
                } else {
                    create_info += "EARLY_FRAGMENT_TEST(true)\n";
                }
            }
            if entry.clip_control {
                if entry.stage != Stage::Vertex {
                    self.report_error(
                        "Only vertex entry point function can use [[clip_control]].");
                } else {
                    create_info += "BUILTINS(BuiltinBits::CLIP_CONTROL)\n";
                }
            }
            if entry.texture_atomic {
                create_info += "BUILTINS(BuiltinBits::TEXTURE_ATOMIC)\n";
            }
            if !entry.metal_max_threads.is_empty() {
                if entry.stage != Stage::Compute {
                    self.report_error(
                        "Only compute entry point function can use \
                         [[metal_max_total_threads_per_threadgroup(x)]].");
                } else {
                    create_info += &format!(
                        "MTL_MAX_TOTAL_THREADS_PER_THREADGROUP{}\n",
                        entry.metal_max_threads);
                }
            }

            let mut body = entry.body.clone();
            for arg in parse_arguments(&entry.args) {
                self.process_argument(entry, &arg, &mut body, &mut create_info);
            }
            if create_info.is_empty() {
                create_info += "DEFINE(\"EMPTY_CREATE_INFO\")\n";
            }
            let decl = format!(
                "GPU_SHADER_CREATE_INFO({}_infos_)\n{create_info}GPU_SHADER_CREATE_END()\n",
                entry.name);
            self.metadata.create_infos_declarations.push(decl);

            // Splice the rewritten body back.
            let body_start = entry.end - entry.body.len() - 1;
            out.replace_range(body_start..body_start + entry.body.len(), &body);
        }
        out
    }

    fn process_argument(&mut self, entry: &EntryPoint, arg: &Argument,
                        body: &mut String, create_info: &mut String) {
        let Some(attr) = arg.attrs.first() else { return };
        let decl = if arg.is_const {
            format!("const {}", arg.ty)
        } else { arg.ty.clone() };
        if let Some(spec) = BUILTIN_ARGS.iter().find(|b| b.attr == attr) {
            if entry.stage != spec.stage {
                self.report_error(&format!(
                    "[[{}]] is only supported in {} functions.",
                    spec.attr, stage_name(spec.stage)));
            } else if decl != spec.required_decl
                && !(spec.required_decl == "float" && arg.ty == "float")
                && !(spec.required_decl == "float4" && arg.ty == "float4") {
                self.report_error(&format!(
                    "[[{}]] must be declared as `{}`.",
                    spec.attr, spec.required_decl));
            }
            *body = replace_word(body, &arg.name, spec.replacement);
            if let Some(hash_name) = spec.builtin_hash_name {
                self.metadata.builtins.push(hash_name.to_string());
            }
            *create_info += spec.create_info;
            return;
        }
        let lambda = parse_condition(&arg.condition);
        match attr.as_str() {
            "clip_distance" | "layer" | "viewport_index" => {
                let (replacement, bit) = match attr.as_str() {
                    "clip_distance" => ("gl_ClipDistance", "CLIP_DISTANCES"),
                    "layer" => ("gl_Layer", "LAYER"),
                    _ => ("gpu_ViewportIndex", "VIEWPORT_INDEX"),
                };
                if entry.stage != Stage::Vertex {
                    self.report_error(&format!(
                        "[[{attr}]] is only supported in vertex functions."));
                }
                *body = replace_word(body, &arg.name, replacement);
                *create_info += &format!(".builtins(BuiltinBits::{bit}{lambda})\n");
            }
            "in" => {
                if entry.stage == Stage::Compute {
                    self.report_error(
                        "[[in]] is only supported in vertex and fragment functions.");
                } else if !arg.is_const {
                    self.report_error("[[in]] must be declared as const reference.");
                } else if entry.stage == Stage::Vertex {
                    *body = replace_word_and_accessor(body, &arg.name, "");
                    *create_info += &format!("ADDITIONAL_INFO({})\n", arg.ty);
                } else if entry.stage == Stage::Fragment {
                    *body = replace_word_and_accessor(
                        body, &arg.name, &format!("{}_", arg.ty));
                }
            }
            "subpass_in" => {
                if entry.stage != Stage::Fragment {
                    self.report_error(
                        "[[subpass_in]] is only supported in fragment functions.");
                } else if !arg.is_const {
                    self.report_error(
                        "[[subpass_in]] must be declared as const reference.");
                } else {
                    *body = replace_word_and_accessor(
                        body, &arg.name, &format!("{}_", arg.ty));
                    *create_info += &format!("ADDITIONAL_INFO({})\n", arg.ty);
                }
            }
            "out" => {
                if entry.stage == Stage::Compute {
                    self.report_error(
                        "[[out]] is only supported in vertex and fragment functions.");
                } else if arg.is_const {
                    self.report_error("[[out]] must be declared as non-const reference.");
                } else if entry.stage == Stage::Vertex {
                    *body = replace_word_and_accessor(
                        body, &arg.name, &format!("{}_", arg.ty));
                    *create_info += &format!(".vertex_out({}_t{lambda})\n", arg.ty);
                } else if entry.stage == Stage::Fragment {
                    *body = replace_word_and_accessor(
                        body, &arg.name, &format!("{}_", arg.ty));
                    *create_info += &format!(
                        ".additional_info_with_condition(\"{}\"{lambda})\n", arg.ty);
                }
            }
            "resource_table" => {
                *body = format!(" {} {}{{}};{body}", arg.ty, arg.name);
                *create_info += &format!(
                    ".additional_info_with_condition(\"{}\"{lambda})\n", arg.ty);
            }
            "frag_depth" => {
                if arg.ty != "float" {
                    self.report_error("[[frag_depth]] needs to be declared as float");
                }
                let mode = arg.attrs.get(1).cloned().unwrap_or_default();
                if !matches!(mode.as_str(), "any" | "greater" | "less") {
                    self.report_error(
                        "unrecognized mode, expecting 'any', 'greater' or 'less'");
                } else {
                    *create_info += &format!(
                        "DEPTH_WRITE(DepthWrite::{})\n", mode.to_uppercase());
                    *body = replace_word(body, &arg.name, "gl_FragDepth");
                }
            }
            "frag_stencil_ref" => {
                if arg.ty != "int" {
                    self.report_error("[[frag_stencil_ref]] needs to be declared as int");
                } else {
                    *create_info += "BUILTINS(BuiltinBits::STENCIL_REF)\n";
                    *body = replace_word(body, &arg.name, "gl_FragStencilRefARB");
                }
            }
            _ => self.report_error("Invalid attribute."),
        }
    }

    /// Remove entry-point arguments; mute behind `ENTRY_POINT_<name>`.
    pub fn lower_entry_points_signature(&mut self, source: &str) -> String {
        let mut out = source.to_string();
        let entries = find_entry_points(source);
        for entry in entries.iter().rev() {
            let mut replacement = String::new();
            replacement += &format!("#if defined(ENTRY_POINT_{})\n", entry.name);
            let original = &source[entry.start..entry.end];
            if entry.args.trim().is_empty() {
                replacement += original;
            } else {
                // Blank the argument list, keep `()`.
                let rel_args_start = entry.args_start - entry.start;
                let rel_args_end = entry.args_end - entry.start;
                replacement += &original[..rel_args_start];
                replacement += &original[rel_args_end..];
            }
            replacement += "\n#endif";
            out.replace_range(entry.start..entry.end, &replacement);
        }
        out
    }
}

pub fn find_entry_points(s: &str) -> Vec<EntryPoint> {
    let mut out = Vec::new();
    let mut search = 0;
    while let Some(rel) = s[search..].find("[[") {
        let start = search + rel;
        let Some(attr_end) = s[start..].find("]]").map(|p| start + p + 2)
        else { break };
        let attr_text = &s[start + 2..attr_end - 2];
        let stage = if attr_text.contains("vertex") {
            Stage::Vertex
        } else if attr_text.contains("fragment") {
            Stage::Fragment
        } else if attr_text.contains("compute") {
            Stage::Compute
        } else {
            search = attr_end;
            continue;
        };
        let mut entry = EntryPoint { stage, start, ..Default::default() };
        entry.early_fragment_tests = attr_text.contains("early_fragment_tests");
        entry.clip_control = attr_text.contains("clip_control");
        entry.texture_atomic = attr_text.contains("texture_atomic");
        if let Some(p) = attr_text.find("local_size") {
            if let Some(open) = attr_text[p..].find('(') {
                if let Some(close) = attr_text[p + open..].find(')') {
                    entry.local_size =
                        attr_text[p + open..p + open + close + 1].to_string();
                }
            }
        }
        if let Some(p) = attr_text.find("metal_max_total_threads_per_threadgroup") {
            if let Some(open) = attr_text[p..].find('(') {
                if let Some(close) = attr_text[p + open..].find(')') {
                    entry.metal_max_threads =
                        attr_text[p + open..p + open + close + 1].to_string();
                }
            }
        }
        // void name(args) { body }
        let rest = s[attr_end..].trim_start();
        let rest_off = s.len() - rest.len();
        let mut words = rest.splitn(3, |c: char| c.is_whitespace() || c == '(');
        entry.return_type = words.next().unwrap_or("").to_string();
        entry.name = words.next().unwrap_or("").to_string();
        let Some(args_open) = s[rest_off..].find('(').map(|p| rest_off + p)
        else { break };
        let Some(args_close) = matching(s, args_open, b'(', b')') else { break };
        entry.args = s[args_open + 1..args_close].to_string();
        entry.args_start = args_open + 1;
        entry.args_end = args_close;
        let Some(body_open) = s[args_close..].find('{').map(|p| args_close + p)
        else { break };
        let Some(body_close) = matching(s, body_open, b'{', b'}') else { break };
        entry.body = s[body_open + 1..body_close].to_string();
        entry.end = body_close + 1;
        search = entry.end;
        out.push(entry);
    }
    out
}

fn matching(s: &str, open: usize, open_c: u8, close_c: u8) -> Option<usize> {
    let bytes = s.as_bytes();
    let mut depth = 0i32;
    for i in open..bytes.len() {
        if bytes[i] == open_c { depth += 1; }
        if bytes[i] == close_c {
            depth -= 1;
            if depth == 0 { return Some(i); }
        }
    }
    None
}
fn is_ident(c: u8) -> bool { c.is_ascii_alphanumeric() || c == b'_' }
pub fn replace_word(s: &str, word: &str, replacement: &str) -> String {
    if word.is_empty() { return s.to_string(); }
    let bytes = s.as_bytes();
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    while i < s.len() {
        if s[i..].starts_with(word)
            && (i == 0 || !is_ident(bytes[i - 1]))
            && (i + word.len() == s.len() || !is_ident(bytes[i + word.len()])) {
            out.push_str(replacement);
            i += word.len();
        } else {
            out.push(bytes[i] as char);
            i += 1;
        }
    }
    out
}
/// Replace `word.` with `replacement` (accessor flattening).
/// Upstream replaces the word token through the following Dot token
/// (function.cc `replace_word_and_accessor`); the member name after the
/// dot is kept, so no trailing word-boundary check applies to `word.`.
pub fn replace_word_and_accessor(s: &str, word: &str, replacement: &str) -> String {
    if word.is_empty() { return s.to_string(); }
    let bytes = s.as_bytes();
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    while i < s.len() {
        if s[i..].starts_with(word)
            && (i == 0 || !is_ident(bytes[i - 1])) {
            let mut j = i + word.len();
            while j < s.len() && bytes[j].is_ascii_whitespace() { j += 1; }
            if bytes.get(j) == Some(&b'.') {
                j += 1;
                while j < s.len() && bytes[j].is_ascii_whitespace() { j += 1; }
                out.push_str(replacement);
                i = j;
                continue;
            }
        }
        let ch_len = s[i..].chars().next().map_or(1, |c| c.len_utf8());
        out.push_str(&s[i..i + ch_len]);
        i += ch_len;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lowers_entry_point() {
        let mut proc = SourceProcessor::default();
        let src = "[[vertex]] void main([[vertex_id]] const int vid, \
                   [[out]] MyOut &out) { out.pos = float(vid); }";
        let out = proc.lower_entry_points(src);
        assert!(out.contains("gl_VertexID"), "{out}");
        assert!(out.contains("MyOut_pos"));
        assert_eq!(proc.metadata.builtins, ["gl_VertexID"]);
        assert!(proc.metadata.create_infos_declarations[0]
            .contains("GPU_SHADER_CREATE_INFO(main_infos_)"));
        assert!(proc.metadata.create_infos_declarations[0]
            .contains(".vertex_out(MyOut_t)"));
        let sig = proc.lower_entry_points_signature(src);
        assert!(sig.contains("#if defined(ENTRY_POINT_main)"));
        assert!(sig.contains("void main()"));
        assert!(sig.contains("#endif"));
    }
}
