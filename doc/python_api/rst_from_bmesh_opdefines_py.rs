//! Extract BMesh operator docs from bmesh_opdefines.cc into bmesh.ops.rst.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/rst_from_bmesh_opdefines.py";
pub const ORIGINAL_LINES: u32 = 461;
pub const STATUS: &str = "written-partial: exec() evaluation of translated C++ blocks replaced by a direct parser (block extraction, type mapping and RST rendering written)";
pub const SOURCE_REL: &str = "source/blender/bmesh/intern/bmesh_opdefines.cc";
pub const OUT_REL: &str = "rst/bmesh.ops.rst";
pub const HEADER: &str = "\nBMesh Operators (bmesh.ops)\n===========================\n\n.. module:: bmesh.ops\n\nThis module gives access to low level bmesh operations.\n\nMost operators take input and return output, they can be chained together\nto perform useful operations.\n\n\nOperator Example\n++++++++++++++++\nThis script shows how operators can be used to model a link of a chain.\n\n.. literalinclude:: __/examples/bmesh.ops.1.py\n";
/// Namespace-hack flag names, in order; each gets bit `1 << index`.
pub const FLAG_VARS: &[&str] = &["BMO_OP_SLOT_ELEMENT_BUF", "BMO_OP_SLOT_BOOL", "BMO_OP_SLOT_FLT",
    "BMO_OP_SLOT_INT", "BMO_OP_SLOT_MAT", "BMO_OP_SLOT_VEC", "BMO_OP_SLOT_PTR", "BMO_OP_SLOT_MAPPING",
    "BMO_OP_SLOT_SUBTYPE_MAP_ELEM", "BMO_OP_SLOT_SUBTYPE_MAP_BOOL", "BMO_OP_SLOT_SUBTYPE_MAP_INT",
    "BMO_OP_SLOT_SUBTYPE_MAP_FLT", "BMO_OP_SLOT_SUBTYPE_MAP_EMPTY", "BMO_OP_SLOT_SUBTYPE_MAP_INTERNAL",
    "BMO_OP_SLOT_SUBTYPE_PTR_BMESH", "BMO_OP_SLOT_SUBTYPE_PTR_SCENE", "BMO_OP_SLOT_SUBTYPE_PTR_OBJECT",
    "BMO_OP_SLOT_SUBTYPE_PTR_MESH", "BMO_OP_SLOT_SUBTYPE_PTR_STRUCT", "BMO_OP_SLOT_SUBTYPE_INT_ENUM",
    "BMO_OP_SLOT_SUBTYPE_INT_FLAG", "BMO_OP_SLOT_SUBTYPE_ELEM_IS_SINGLE", "BM_VERT", "BM_EDGE",
    "BM_FACE", "BMO_OPTYPE_FLAG_NORMALS_CALC", "BMO_OPTYPE_FLAG_UNTAN_MULTIRES",
    "BMO_OPTYPE_FLAG_SELECT_FLUSH", "BMO_OPTYPE_FLAG_SELECT_VALIDATE", "BMO_OPTYPE_FLAG_NOP"];
pub fn flag_value(name: &str) -> Option<u64> {
    FLAG_VARS.iter().position(|v| *v == name).map(|i| 1u64 << i) }
pub fn flag_name(value: u64) -> Option<&'static str> {
    FLAG_VARS.iter().find(|v| flag_value(v) == Some(value)).copied() }
#[derive(Clone, Debug, Default, PartialEq)] pub struct Block { pub comment: Vec<String>,
    pub lines: Vec<String>, pub is_enum: bool }
/// Split the C++ source into BMOpDefine / BMO_FlagSet blocks with their
/// preceding /* */ comment, stripping // comments and the {0, NULL} sentinel.
pub fn extract_blocks(source: &str) -> Vec<Block> { let mut blocks = Vec::new();
    let (mut is_block, mut is_comment) = (false, false);
    let (mut comment_ctx, mut block_ctx): (Vec<String>, Vec<String>) = (Vec::new(), Vec::new());
    let mut have_comment = false;
    for raw in source.lines() { let mut line = raw.to_string();
        let words: Vec<&str> = line.split_whitespace().collect();
        if (line.contains("BMOpDefine") && words.get(1) == Some(&"BMOpDefine")
                && !line.contains("bmo_opdefines[]"))
            || line.contains("static BMO_FlagSet ") {
            is_block = true; block_ctx = Vec::new();
            blocks.push(Block { comment: if have_comment { comment_ctx.clone() } else { Vec::new() },
                lines: Vec::new(), is_enum: line.contains("static BMO_FlagSet ") }); }
        else if line.trim_start().starts_with("/*") { is_comment = true; comment_ctx = Vec::new(); have_comment = true; }
        if is_block { if !line.trim_start().starts_with("//") {
                if let Some(i) = line.find("//") { line.truncate(i); }
                line = line.replace("{0, NULL}", "");
                block_ctx.push(line.clone());
                if let Some(b) = blocks.last_mut() { b.lines.push(line.clone()); } }
            if line.trim_end().ends_with("};") { is_block = false; have_comment = false; comment_ctx = Vec::new(); } }
        if is_comment { let mut l = line.clone();
            if let Some(i) = l.find("/*") { l = l[i + 2..].to_string(); }
            if let Some(i) = l.find("*/") { l.truncate(i); is_comment = false; }
            comment_ctx.push(l); } }
    blocks }
/// Enum flag-set block -> (name, quoted identifiers), as the original's
/// text munging + findall of single-quoted strings produces.
pub fn parse_enum_block(block: &Block) -> Option<(String, Vec<String>)> {
    if !block.is_enum { return None; }
    let text = block.lines.join("").replace("static BMO_FlagSet ", "").replace("[]", "");
    let text = text.trim().trim_end_matches(';');
    let (name, values) = text.split_once('=')?;
    let mut items = Vec::new(); let mut rest = values;
    while let Some(start) = rest.find('"') { let after = &rest[start + 1..];
        match after.find('"') { Some(end) => { items.push(after[..end].to_string());
            rest = &after[end + 1..]; } None => break } }
    Some((name.trim().to_string(), items)) }
#[derive(Clone, Debug, Default, PartialEq)] pub struct Slot { pub name: String, pub slot_type: u64,
    pub subtype: u64, pub enums: Option<String>, pub comment: String }
#[derive(Clone, Debug, Default, PartialEq)] pub struct OperatorDef { pub name: String,
    pub args_in: Vec<Slot>, pub args_out: Vec<Slot> }
fn eval_flag_expr(expr: &str, enums: &std::collections::BTreeMap<String, Vec<String>>) -> (u64, Option<String>) {
    // Handles `A | B`, casts, to_subtype_union(...), eBMOpSlotSubType_Elem(...),
    // and bare enum-set names (which resolve to their identifier list).
    let mut value = 0u64; let mut enum_text = None;
    for part in expr.split('|') { let part = part.trim().trim_start_matches("(int)").trim();
        let inner = part.strip_prefix("to_subtype_union(").and_then(|p| p.strip_suffix(')'))
            .or_else(|| part.strip_prefix("eBMOpSlotSubType_Elem(").and_then(|p| p.strip_suffix(')')))
            .unwrap_or(part).trim();
        if let Some(v) = flag_value(inner) { value |= v; }
        else if let Some(items) = enums.get(inner) {
            enum_text = Some(format!("[{}]", items.iter()
                .map(|i| format!("'{}'", i)).collect::<Vec<_>>().join(", "))); }
        else if inner.chars().all(|c| c.is_ascii_digit()) { value |= inner.parse().unwrap_or(0); } }
    (value, enum_text) }
/// Parse one operator block: name from the /*opname*/ string, then the two
/// slot tuples (in, out). Slot lines are `{"name", TYPE, SUBTYPE[, enums]}`
/// optionally preceded by an own-line /* comment */.
pub fn parse_operator_block(block: &Block,
        enums: &std::collections::BTreeMap<String, Vec<String>>) -> Option<OperatorDef> {
    let mut op = OperatorDef::default(); let mut pending_comment = String::new();
    let mut section = 0usize; // 0 = header, 1 = args_in, 2 = args_out
    let mut brace_depth = 0i64;
    for (i, raw) in block.lines.iter().enumerate() { let line = raw.trim();
        if i == 0 { continue; } // static BMOpDefine <name> = {
        if let Some(rest) = line.strip_prefix("/*opname*/") {
            op.name = rest.trim().trim_matches(|c| c == '"' || c == ',').to_string(); continue; }
        if line.starts_with("/*exec*/") || line.starts_with("/*init*/") { continue; }
        if line.starts_with("/*") && line.ends_with("*/") || line.starts_with("/*") && !line.contains('{') {
            pending_comment = line.trim_start_matches("/*").trim_end_matches("*/").trim().to_string();
            continue; }
        // Section openers are bare `{` lines at operator level.
        if line == "{" || line == "}," { if brace_depth == 0 { section += 1; } continue; }
        if line.starts_with('{') && line.contains('"') {
            let inner = line.trim_start_matches('{').trim_end_matches(|c| c == '}' || c == ',');
            let mut parts: Vec<&str> = Vec::new(); let mut depth = 0i64; let mut start = 0;
            for (j, ch) in inner.char_indices() { match ch { '(' | '{' => depth += 1,
                ')' | '}' => depth -= 1, ',' if depth == 0 => { parts.push(&inner[start..j]); start = j + 1; }
                _ => {} } }
            parts.push(&inner[start..]);
            if parts.len() < 2 { continue; }
            let name = parts[0].trim().trim_matches('"').to_string();
            let (slot_type, _) = eval_flag_expr(parts[1], enums);
            let (subtype, mut enum_text) = if parts.len() > 2 {
                eval_flag_expr(parts[2], enums) } else { (0, None) };
            if parts.len() > 3 { let (_, e) = eval_flag_expr(parts[3], enums);
                if e.is_some() { enum_text = e; } }
            let slot = Slot { name, slot_type, subtype, enums: enum_text,
                comment: std::mem::take(&mut pending_comment) };
            match section { 1 => op.args_in.push(slot), 2 => op.args_out.push(slot), _ => {} }
            continue; }
        brace_depth += line.matches('{').count() as i64 - line.matches('}').count() as i64; }
    if op.name.is_empty() { None } else { Some(op) } }
#[derive(Clone, Debug, PartialEq)] pub struct WashedArg { pub name: String,
    pub default_value: Option<String>, pub type_str: String, pub comment: String }
fn wash_comment(comment: &str) -> String { let mut c = comment.trim().to_string();
    if c.contains('\n') { c = c.lines().map(|l| if l.trim() == "*" { String::new() }
        else { l.trim_start().strip_prefix("* ").unwrap_or(l.trim_start()).to_string() })
        .collect::<Vec<_>>().join("\n"); }
    if c.starts_with("NOTE") { return String::new(); }
    c.replace('`', "``") }
/// `get_args_wash`: map each slot to (name, default, RST type, comment).
pub fn wash_args(slots: &[Slot], is_ret: bool) -> Result<Vec<WashedArg>, String> {
    let mut out = Vec::new();
    for slot in slots { let (mut type_str, mut default): (String, Option<String>) =
        if slot.slot_type == flag_value("BMO_OP_SLOT_FLT").unwrap() { ("float".into(), Some("0".into())) }
        else if slot.slot_type == flag_value("BMO_OP_SLOT_INT").unwrap() {
            if slot.subtype == flag_value("BMO_OP_SLOT_SUBTYPE_INT_ENUM").unwrap() {
                let enums = slot.enums.clone().unwrap_or_default();
                (format!("Literal{}", enums),
                 Some(enums.split(',').next().unwrap_or("").trim_start_matches('[').trim().to_string())) }
            else if slot.subtype == flag_value("BMO_OP_SLOT_SUBTYPE_INT_FLAG").unwrap() {
                (format!("set[Literal{}]", slot.enums.clone().unwrap_or_default()), Some("set()".into())) }
            else { ("int".into(), Some("0".into())) } }
        else if slot.slot_type == flag_value("BMO_OP_SLOT_BOOL").unwrap() { ("bool".into(), Some("False".into())) }
        else if slot.slot_type == flag_value("BMO_OP_SLOT_MAT").unwrap() {
            (":class:`mathutils.Matrix`".into(),
             Some("((1, 0, 0, 0), (0, 1, 0, 0), (0, 0, 1, 0), (0, 0, 0, 1))".into())) }
        else if slot.slot_type == flag_value("BMO_OP_SLOT_VEC").unwrap() {
            (if is_ret { ":class:`mathutils.Vector`" } else { "Sequence[float]" }.into(),
             Some("(0.0, 0.0, 0.0)".into())) }
        else if slot.slot_type == flag_value("BMO_OP_SLOT_PTR").unwrap() {
            let comment = wash_comment(&slot.comment);
            let default = if comment.contains("if None") { Some("None".into()) } else { None };
            let type_str = [("BMO_OP_SLOT_SUBTYPE_PTR_BMESH", ":class:`bmesh.types.BMesh`"),
                ("BMO_OP_SLOT_SUBTYPE_PTR_SCENE", ":class:`bpy.types.Scene`"),
                ("BMO_OP_SLOT_SUBTYPE_PTR_OBJECT", ":class:`bpy.types.Object`"),
                ("BMO_OP_SLOT_SUBTYPE_PTR_MESH", ":class:`bpy.types.Mesh`"),
                ("BMO_OP_SLOT_SUBTYPE_PTR_STRUCT", ":class:`bpy.types.bpy_struct`")]
                .iter().find(|(n, _)| flag_value(n) == Some(slot.subtype))
                .map(|(_, t)| t.to_string())
                .ok_or_else(|| format!("unreachable, unknown type {:?}", flag_name(slot.subtype)))?;
            (type_str, default) }
        else if slot.slot_type == flag_value("BMO_OP_SLOT_ELEMENT_BUF").unwrap() {
            let mut ls = Vec::new();
            for (n, t) in [("BM_VERT", ":class:`bmesh.types.BMVert`"),
                    ("BM_EDGE", ":class:`bmesh.types.BMEdge`"), ("BM_FACE", ":class:`bmesh.types.BMFace`")] {
                if slot.subtype & flag_value(n).unwrap() != 0 { ls.push(t); } }
            if ls.is_empty() { return Err("element buffer with no element types".into()); }
            if slot.subtype & flag_value("BMO_OP_SLOT_SUBTYPE_ELEM_IS_SINGLE").unwrap() != 0 {
                (ls.join(" | "), Some("None".into())) }
            else { (format!("list[{}]", ls.join(" | ")), Some("[]".into())) } }
        else if slot.slot_type == flag_value("BMO_OP_SLOT_MAPPING").unwrap() {
            let elem = ":class:`bmesh.types.BMVert` | :class:`bmesh.types.BMEdge` | :class:`bmesh.types.BMFace`";
            if slot.subtype & flag_value("BMO_OP_SLOT_SUBTYPE_MAP_EMPTY").unwrap() != 0 {
                (format!("set[{}]", elem), Some("set()".into())) }
            else { let type_str = [("BMO_OP_SLOT_SUBTYPE_MAP_BOOL", "bool"),
                    ("BMO_OP_SLOT_SUBTYPE_MAP_INT", "int"), ("BMO_OP_SLOT_SUBTYPE_MAP_FLT", "float")]
                    .iter().find(|(n, _)| flag_value(n) == Some(slot.subtype))
                    .map(|(_, t)| format!("dict[{}, {}]", elem, t))
                    .or_else(|| if slot.subtype == flag_value("BMO_OP_SLOT_SUBTYPE_MAP_ELEM").unwrap() {
                        Some(format!("dict[{}, {}]", elem, elem)) } else { None })
                    .or_else(|| if slot.subtype == flag_value("BMO_OP_SLOT_SUBTYPE_MAP_INTERNAL").unwrap() {
                        Some("dict".into()) } else { None })
                    .ok_or_else(|| format!("unreachable, unknown type {:?}", flag_name(slot.subtype)))?;
                (type_str, Some("{}".into())) } }
        else { return Err(format!("unreachable, unknown type {:?}", flag_name(slot.slot_type))); };
        if default.as_deref() == Some("None") { type_str = format!("{} | None", type_str); }
        out.push(WashedArg { name: slot.name.clone(), default_value: default, type_str,
            comment: wash_comment(&slot.comment) }); }
    Ok(out) }
pub fn arg_name_with_default(arg: &WashedArg) -> String { match &arg.default_value {
    None => arg.name.clone(), Some(d) => format!("{}={}", arg.name, d) } }
fn indent(text: &str, prefix: &str) -> String {
    text.lines().map(|l| format!("{}{}", prefix, l)).collect::<Vec<_>>().join("\n") }
/// Render one operator's RST (function directive, washed comment, params, return).
pub fn render_operator(comment: &[String], op: &OperatorDef) -> Result<String, String> {
    let args_in = wash_args(&op.args_in, false)?;
    let mut out = format!(".. function:: {}(bm, {})\n\n", op.name,
        args_in.iter().map(arg_name_with_default).collect::<Vec<_>>().join(", "));
    let mut washed: Vec<String> = Vec::new();
    for (i, l) in comment.iter().enumerate() { let l = if l.len() >= 3 { &l[3.min(l.len())..] } else { "" };
        if i == 0 && l.trim().is_empty() { continue; }
        let l = if l.trim().is_empty() { l.to_string() } else { format!("   {}", l) };
        washed.push(l.replace('`', "``")); }
    out.push_str(&washed.join("\n")); out.push('\n');
    out.push_str("   :param bm: The bmesh to operate on.\n   :type bm: :class:`bmesh.types.BMesh`\n");
    for arg in &args_in { let comment = if arg.comment.is_empty() { "Undocumented." } else { &arg.comment };
        out.push_str(&format!("   :param {}:\n{}\n   :type {}: {}\n",
            arg.name, indent(comment, "      "), arg.name, arg.type_str)); }
    let args_out = wash_args(&op.args_out, true)?;
    if !args_out.is_empty() { out.push_str("   :return:\n\n");
        for arg in &args_out { let name = arg.name.strip_suffix(".out").unwrap_or(&arg.name);
            out.push_str(&format!("      - ``{}``:\n{}", name,
                if arg.comment.is_empty() { String::new() }
                else { format!("{}\n", indent(&arg.comment, "        ")) }));
            out.push_str(&format!("        **type** {}\n", arg.type_str)); }
        out.push_str("\n   :rtype: dict[str, Any]\n"); }
    out.push_str("\n\n"); Ok(out) }
/// Whole conversion: source text -> bmesh.ops.rst text.
pub fn generate_rst(source: &str) -> Result<String, String> {
    let blocks = extract_blocks(source);
    let mut enums = std::collections::BTreeMap::new();
    for block in &blocks { if let Some((name, items)) = parse_enum_block(block) {
        enums.insert(name, items); } }
    let mut out = format!("{}\n\n", HEADER.trim_end_matches('\n'));
    for block in &blocks { if block.is_enum { continue; }
        if let Some(op) = parse_operator_block(block, &enums) {
            out.push_str(&render_operator(&block.comment, &op)?); } }
    Ok(out) }
#[cfg(test)] mod tests { use super::*;
    #[test] fn flags_and_wash() { assert_eq!(flag_value("BMO_OP_SLOT_BOOL"), Some(2));
        let slots = vec![Slot { name: "verts".into(),
            slot_type: flag_value("BMO_OP_SLOT_ELEMENT_BUF").unwrap(),
            subtype: flag_value("BM_VERT").unwrap() | flag_value("BM_EDGE").unwrap(),
            enums: None, comment: "Input `verts`.".into() }];
        let washed = wash_args(&slots, false).unwrap();
        assert_eq!(washed[0].type_str, "list[:class:`bmesh.types.BMVert` | :class:`bmesh.types.BMEdge`]");
        assert_eq!(arg_name_with_default(&washed[0]), "verts=[]");
        assert_eq!(washed[0].comment, "Input ``verts``."); }
    #[test] fn header() { assert!(generate_rst("").unwrap().starts_with("\nBMesh Operators")); } }
