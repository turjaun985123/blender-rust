//! Dump the Python API to JSON, or generate RST changelogs from API dumps.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/sphinx_changelog_gen.py";
pub const ORIGINAL_LINES: u32 = 462;
pub const STATUS: &str = "written-partial: bpy/_rna_info introspection for api_dump (JSON, compare and changelog rendering written)";
use std::collections::BTreeMap;
pub const ALL: &[&str] = &["main"];
/// Field names of a dump entry. NOTE: the original writes
/// `"basic_type" "name"` with no comma, so the first entry is the
/// concatenated "basic_typename" and the tuple has 9 items, not 10.
pub const API_NAMES: &[&str] = &["basic_typename", "type", "range", "length", "default",
    "descr", "f_args", "f_arg_types", "f_ret_types"];
pub const API_BASIC_TYPE: usize = 0; pub const API_F_ARGS: usize = 7;
#[derive(Clone, Debug, PartialEq)]
pub enum Json { Null, Bool(bool), Num(f64), Str(String), Arr(Vec<Json>),
    Obj(Vec<(String, Json)>), Ellipsis, Set(Vec<Json>), Bytes(Vec<u8>) }
impl Json {
    pub fn get(&self, key: &str) -> Option<&Json> { match self {
        Json::Obj(pairs) => pairs.iter().find(|(k, _)| k == key).map(|(_, v)| v), _ => None } }
    pub fn as_obj(&self) -> Option<&Vec<(String, Json)>> { match self {
        Json::Obj(pairs) => Some(pairs), _ => None } }
    pub fn as_arr(&self) -> Option<&Vec<Json>> { match self { Json::Arr(a) => Some(a), _ => None } }
    pub fn as_str(&self) -> Option<&str> { match self { Json::Str(s) => Some(s), _ => None } }
    /// JSONEncoderAPIDump.default: Ellipsis -> "...", set -> tuple (array),
    /// bytes -> repr. Plain values serialize normally.
    pub fn to_json_string(&self) -> String { match self {
        Json::Null => "null".into(), Json::Bool(b) => b.to_string(),
        Json::Num(n) => if n.fract() == 0.0 && n.abs() < 1e15 { format!("{}", *n as i64) }
            else { format!("{}", n) },
        Json::Str(s) => json_escape(s), Json::Ellipsis => json_escape("..."),
        Json::Bytes(b) => json_escape(&format!("b{:?}", String::from_utf8_lossy(b))),
        Json::Arr(items) | Json::Set(items) => format!("[{}]",
            items.iter().map(|i| i.to_json_string()).collect::<Vec<_>>().join(", ")),
        Json::Obj(pairs) => format!("{{{}}}", pairs.iter()
            .map(|(k, v)| format!("{}: {}", json_escape(k), v.to_json_string()))
            .collect::<Vec<_>>().join(", ")), } }
}
fn json_escape(s: &str) -> String { let mut out = String::from("\"");
    for ch in s.chars() { match ch { '"' => out.push_str("\\\""), '\\' => out.push_str("\\\\"),
        '\n' => out.push_str("\\n"), '\r' => out.push_str("\\r"), '\t' => out.push_str("\\t"),
        c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
        c => out.push(c) } } out.push('"'); out }
/// Minimal JSON parser for dump/index files (objects, arrays, strings,
/// numbers, booleans, null).
pub fn parse_json(text: &str) -> Result<Json, String> { let bytes: Vec<char> = text.chars().collect();
    let mut pos = 0usize; let value = parse_value(&bytes, &mut pos)?;
    skip_ws(&bytes, &mut pos);
    if pos != bytes.len() { return Err(format!("trailing data at {}", pos)); } Ok(value) }
fn skip_ws(b: &[char], pos: &mut usize) { while *pos < b.len() && b[*pos].is_whitespace() { *pos += 1; } }
fn parse_value(b: &[char], pos: &mut usize) -> Result<Json, String> { skip_ws(b, pos);
    match b.get(*pos) { Some('{') => { *pos += 1; let mut pairs = Vec::new(); skip_ws(b, pos);
            if b.get(*pos) == Some(&'}') { *pos += 1; return Ok(Json::Obj(pairs)); }
            loop { let key = match parse_value(b, pos)? { Json::Str(s) => s,
                    _ => return Err("object key must be a string".into()) };
                skip_ws(b, pos); if b.get(*pos) != Some(&':') { return Err("expected ':'".into()); }
                *pos += 1; let value = parse_value(b, pos)?; pairs.push((key, value));
                skip_ws(b, pos); match b.get(*pos) { Some(',') => *pos += 1,
                    Some('}') => { *pos += 1; break; } _ => return Err("expected ',' or '}'".into()) } }
            Ok(Json::Obj(pairs)) }
        Some('[') => { *pos += 1; let mut items = Vec::new(); skip_ws(b, pos);
            if b.get(*pos) == Some(&']') { *pos += 1; return Ok(Json::Arr(items)); }
            loop { items.push(parse_value(b, pos)?); skip_ws(b, pos);
                match b.get(*pos) { Some(',') => *pos += 1,
                    Some(']') => { *pos += 1; break; } _ => return Err("expected ',' or ']'".into()) } }
            Ok(Json::Arr(items)) }
        Some('"') => { *pos += 1; let mut s = String::new();
            while let Some(&ch) = b.get(*pos) { *pos += 1; match ch {
                '"' => return Ok(Json::Str(s)),
                '\\' => { let esc = *b.get(*pos).ok_or("bad escape")?; *pos += 1;
                    match esc { 'n' => s.push('\n'), 't' => s.push('\t'), 'r' => s.push('\r'),
                        'u' => { let hex: String = b[*pos..*pos + 4].iter().collect(); *pos += 4;
                            s.push(char::from_u32(u32::from_str_radix(&hex, 16)
                                .map_err(|_| "bad \\u escape")?).unwrap_or('\u{fffd}')); }
                        other => s.push(other) } }
                other => s.push(other) } }
            Err("unterminated string".into()) }
        Some(_) => { let start = *pos;
            while *pos < b.len() && !matches!(b[*pos], ',' | ']' | '}' | ':')
                && !b[*pos].is_whitespace() { *pos += 1; }
            let word: String = b[start..*pos].iter().collect();
            match word.as_str() { "null" => Ok(Json::Null), "true" => Ok(Json::Bool(true)),
                "false" => Ok(Json::Bool(false)),
                _ => word.parse::<f64>().map(Json::Num)
                    .map_err(|_| format!("bad literal {:?}", word)) } }
        None => Err("unexpected end of input".into()) } }
pub fn version_key(version: (i64, i64)) -> String { format!("{}.{}", version.0, version.1) }
/// Walk backwards minor-by-minor (wrapping to x.99) until a version in the index.
pub fn api_version_previous_in_index(index: &BTreeMap<String, String>, version: (i64, i64))
        -> Option<((i64, i64), String)> { let mut prev = version;
    loop { prev = (prev.0, prev.1 - 1);
        if prev.1 < 0 { prev = (prev.0 - 1, 99); }
        if prev.0 < 0 { return None; }
        let key = version_key(prev);
        if index.contains_key(&key) { return Some((prev, key)); } } }
/// One dump entry: 10 fields (basic_type .. f_ret_types), Ellipsis for unknown.
pub type ApiEntry = Vec<Json>;
fn entry(basic: &str, name: Json, ty: Json, range: Json, length: Json, default: Json,
        descr: Json, f_args: Json, f_arg_types: Json, f_ret_types: Json) -> ApiEntry {
    vec![Json::Str(basic.into()), name, ty, range, length, default, descr, f_args, f_arg_types, f_ret_types] }
#[derive(Clone, Debug, Default)] pub struct RnaProp { pub identifier: String, pub name: String,
    pub prop_type: String, pub array_length: i64, pub min: f64, pub max: f64,
    pub default: Json, pub description: String }
#[derive(Clone, Debug, Default)] pub struct RnaFunc { pub identifier: String, pub description: String,
    pub arg_ids: Vec<String>, pub arg_types: Vec<String>, pub ret_types: Vec<String> }
#[derive(Clone, Debug, Default)] pub struct RnaStruct { pub identifier: String,
    pub bases: Vec<String>, pub properties: Vec<RnaProp>,
    pub py_properties: Vec<(String, Option<String>)>, pub functions: Vec<RnaFunc>,
    pub py_functions: Vec<(String, Option<String>, Vec<String>)> }
fn round4(v: f64) -> f64 { (v * 10000.0).round() / 10000.0 }
/// Build the `bpy.types` dump module from RNA struct info (sorted structs
/// and properties; ignored identifiers skipped; base chain prefixes the id).
pub fn build_dump_module(structs: &[RnaStruct], ignored: &[&str])
        -> BTreeMap<String, BTreeMap<String, ApiEntry>> {
    let mut sorted: Vec<&RnaStruct> = structs.iter().collect();
    sorted.sort_by(|a, b| a.identifier.cmp(&b.identifier));
    let mut module = BTreeMap::new();
    for info in sorted { if ignored.contains(&info.identifier.as_str()) { continue; }
        let mut struct_id = info.identifier.clone();
        for base in &info.bases { struct_id = format!("{}.{}", base, struct_id); }
        let mut class: BTreeMap<String, ApiEntry> = BTreeMap::new();
        let mut props: Vec<&RnaProp> = info.properties.iter().collect();
        props.sort_by(|a, b| a.identifier.cmp(&b.identifier));
        for prop in props { let range = (round4(prop.min), round4(prop.max));
            let range_json = if range == (-1.0, -1.0) { Json::Null }
                else { Json::Arr(vec![Json::Num(range.0), Json::Num(range.1)]) };
            let default = match &prop.default { Json::Num(n) => Json::Num(round4(*n)),
                other => other.clone() };
            class.insert(prop.identifier.clone(), entry("prop_rna",
                Json::Str(prop.name.clone()), Json::Str(prop.prop_type.clone()), range_json,
                Json::Num(prop.array_length as f64), default,
                Json::Str(prop.description.clone()),
                Json::Ellipsis, Json::Ellipsis, Json::Ellipsis)); }
        for (prop_id, doc) in &info.py_properties {
            class.insert(prop_id.clone(), entry("prop_py", Json::Ellipsis, Json::Ellipsis,
                Json::Ellipsis, Json::Ellipsis, Json::Ellipsis,
                doc.clone().map(Json::Str).unwrap_or(Json::Null),
                Json::Ellipsis, Json::Ellipsis, Json::Ellipsis)); }
        for func in &info.functions {
            let strs = |v: &[String]| Json::Arr(v.iter().map(|s| Json::Str(s.clone())).collect());
            class.insert(func.identifier.clone(), entry("func_rna", Json::Ellipsis, Json::Ellipsis,
                Json::Ellipsis, Json::Ellipsis, Json::Ellipsis,
                Json::Str(func.description.clone()), strs(&func.arg_ids), strs(&func.arg_types),
                strs(&func.ret_types))); }
        for (func_id, doc, arg_ids) in &info.py_functions {
            class.insert(func_id.clone(), entry("func_py", Json::Ellipsis, Json::Ellipsis,
                Json::Ellipsis, Json::Ellipsis, Json::Ellipsis,
                doc.clone().map(Json::Str).unwrap_or(Json::Null),
                Json::Arr(arg_ids.iter().map(|s| Json::Str(s.clone())).collect()),
                Json::Ellipsis, Json::Ellipsis)); }
        module.insert(struct_id, class); }
    module }
pub fn dump_to_json(version: (i64, i64),
        module: &BTreeMap<String, BTreeMap<String, ApiEntry>>) -> Json {
    let classes: Vec<(String, Json)> = module.iter().map(|(id, class)| (id.clone(),
        Json::Obj(class.iter().map(|(k, v)| (k.clone(), Json::Arr(v.clone()))).collect()))).collect();
    Json::Arr(vec![Json::Arr(vec![Json::Num(version.0 as f64), Json::Num(version.1 as f64)]),
        Json::Obj(vec![("bpy.types".into(), Json::Obj(classes))])]) }
/// compare_props: same basic_type, and >= fuzz of the non-Ellipsis fields equal.
pub fn compare_props(a: &[Json], b: &[Json], fuzz: f64) -> bool {
    if a.first() != b.first() { return false; }
    let (mut tot, mut totlen) = (0usize, 0usize);
    for i in 1..a.len().min(b.len()) {
        if !(a[i] == Json::Ellipsis && b[i] == Json::Ellipsis) {
            tot += (a[i] == b[i]) as usize; totlen += 1; } }
    totlen > 0 && (tot as f64 / totlen as f64) >= fuzz }
#[derive(Clone, Debug, Default, PartialEq)] pub struct ApiChange { pub module: String, pub class: String,
    pub moved: Vec<(String, String)>, pub added: Vec<String>, pub removed: Vec<String>,
    pub func_args: Vec<(String, Vec<String>, Vec<String>)> }
type DumpMap = BTreeMap<String, BTreeMap<String, BTreeMap<String, ApiEntry>>>;
pub fn dump_from_json(value: &Json) -> Option<((i64, i64), DumpMap)> {
    let arr = value.as_arr()?; let version = arr.first()?.as_arr()?;
    let version = (version.first().and_then(|v| if let Json::Num(n) = v { Some(*n as i64) } else { None })?,
        version.get(1).and_then(|v| if let Json::Num(n) = v { Some(*n as i64) } else { None })?);
    let mut dump = DumpMap::new();
    for (module, classes) in arr.get(1)?.as_obj()? { let mut class_map = BTreeMap::new();
        for (class, members) in classes.as_obj()? { let mut member_map = BTreeMap::new();
            for (name, fields) in members.as_obj()? {
                member_map.insert(name.clone(), fields.as_arr()?.clone()); }
            class_map.insert(class.clone(), member_map); }
        dump.insert(module.clone(), class_map); }
    Some((version, dump)) }
/// Diff two dumps: moved (fuzzy-matched rename), added, removed, func-arg changes.
/// New structs are skipped (the original's TODO).
pub fn diff_dumps(from: &DumpMap, to: &DumpMap) -> Vec<ApiChange> { let mut changes = Vec::new();
    for (module, classes) in to { let Some(classes_other) = from.get(module) else { continue };
        for (class, members) in classes { let Some(members_other) = classes_other.get(class)
                else { continue };
            let mut set_new: Vec<&String> = members.keys()
                .filter(|k| !members_other.contains_key(*k)).collect();
            let mut set_old: Vec<&String> = members_other.keys()
                .filter(|k| !members.contains_key(*k)).collect();
            let mut moved = Vec::new();
            let mut i = 0; while i < set_old.len() { let old = set_old[i];
                if let Some(pos) = set_new.iter().position(|new|
                        compare_props(&members_other[old], &members[*new], 0.75)) {
                    moved.push((old.clone(), set_new[pos].clone()));
                    set_new.remove(pos); set_old.remove(i); } else { i += 1; } }
            let mut func_args = Vec::new();
            for (name, fields) in members { if let Some(other) = members_other.get(name) {
                if fields.first() == other.first()
                    && fields.first().and_then(|f| f.as_str()).map(|s| s.starts_with("func")) == Some(true) {
                    let args = |e: &ApiEntry| e.get(API_F_ARGS).and_then(|v| v.as_arr())
                        .map(|a| a.iter().filter_map(|x| x.as_str().map(|s| s.to_string())).collect())
                        .unwrap_or_default();
                    let (args_new, args_old) = (args(fields), args(other));
                    if args_new != args_old { func_args.push((name.clone(), args_old, args_new)); } } } }
            let mut added: Vec<String> = set_new.iter().map(|s| s.to_string()).collect();
            let mut removed: Vec<String> = set_old.iter().map(|s| s.to_string()).collect();
            moved.sort(); added.sort(); removed.sort(); func_args.sort();
            if !moved.is_empty() || !added.is_empty() || !removed.is_empty() || !func_args.is_empty() {
                changes.push(ApiChange { module: module.clone(), class: class.clone(),
                    moved, added, removed, func_args }); } } }
    changes }
pub fn render_changelog(version_from_key: &str, version_key: &str, changes: &[ApiChange]) -> String {
    let mut out = format!(":tocdepth: 2\n\nChange Log\n**********\n\nChanges in Blender's Python API between releases.\n\n.. note, this document is auto generated by sphinx_changelog_gen.py\n\n\n{} to {}\n============\n\n",
        version_from_key, version_key);
    let title = |out: &mut String, text: &str, ch: char| {
        out.push_str(&format!("{}\n{}\n\n", text, ch.to_string().repeat(text.len()))); };
    for change in changes { let class_name = change.class.rsplit('.').next().unwrap_or(&change.class);
        title(&mut out, &format!("{}.{}", change.module, class_name), '-');
        if !change.added.is_empty() { title(&mut out, "Added", '^');
            for prop in &change.added { out.push_str(&format!("* :class:`{}.{}.{}`\n",
                change.module, class_name, prop)); } out.push('\n'); }
        if !change.removed.is_empty() { title(&mut out, "Removed", '^');
            for prop in &change.removed { out.push_str(&format!("* **{}**\n", prop)); } out.push('\n'); }
        if !change.moved.is_empty() { title(&mut out, "Renamed", '^');
            for (old, new) in &change.moved { out.push_str(&format!("* **{}** -> :class:`{}.{}.{}`\n",
                old, change.module, class_name, new)); } out.push('\n'); }
        if !change.func_args.is_empty() { title(&mut out, "Function Arguments", '^');
            for (func, old, new) in &change.func_args {
                out.push_str(&format!("* :class:`{}.{}.{}` ({}), *was ({})*\n",
                    change.module, class_name, func, new.join(", "), old.join(", "))); }
            out.push('\n'); } }
    out }
#[derive(Clone, Debug, PartialEq)] pub enum Command { Dump { filepath_out: String },
    Changelog { filepath_in_from: Option<String>, filepath_in_to: Option<String>, filepath_out: String } }
#[derive(Clone, Debug, PartialEq)] pub struct Args { pub indexpath: String, pub command: Command }
/// main() argument handling: everything after `--`; --indexpath required,
/// then a required dump|changelog subcommand.
pub fn parse_args(argv: &[&str]) -> Result<Args, String> {
    let argv: Vec<&str> = match argv.iter().position(|a| *a == "--") {
        Some(i) => argv[i + 1..].to_vec(), None => Vec::new() };
    let mut indexpath = None; let mut command = None; let mut i = 0;
    let take = |argv: &[&str], i: &mut usize| -> Result<String, String> { *i += 1;
        argv.get(*i).map(|s| s.to_string()).ok_or_else(|| "expected a value".to_string()) };
    while i < argv.len() { match argv[i] {
        "--indexpath" => indexpath = Some(take(&argv, &mut i)?),
        "dump" => { let mut out = None; while i + 1 < argv.len() { i += 1;
                if argv[i] == "--filepath-out" { out = Some(take(&argv, &mut i)?); } }
            command = Some(Command::Dump { filepath_out: out
                .ok_or("--filepath-out is required")? }); }
        "changelog" => { let (mut from, mut to, mut out) = (None, None, None);
            while i + 1 < argv.len() { i += 1; match argv[i] {
                "--filepath-in-from" => from = Some(take(&argv, &mut i)?),
                "--filepath-in-to" => to = Some(take(&argv, &mut i)?),
                "--filepath-out" => out = Some(take(&argv, &mut i)?),
                other => return Err(format!("unrecognized arguments: {}", other)) } }
            command = Some(Command::Changelog { filepath_in_from: from, filepath_in_to: to,
                filepath_out: out.ok_or("--filepath-out is required")? }); }
        other => return Err(format!("unrecognized arguments: {}", other)) } i += 1; }
    Ok(Args { indexpath: indexpath.ok_or("--indexpath is required")?,
        command: command.ok_or("a subcommand is required")? }) }
#[cfg(test)] mod tests { use super::*;
    #[test] fn json_and_previous() { let v = parse_json("{\"4.3\": \"4.3/api_dump.json\"}").unwrap();
        assert_eq!(v.get("4.3").unwrap().as_str(), Some("4.3/api_dump.json"));
        let mut index = BTreeMap::new(); index.insert("4.3".into(), "x".into());
        assert_eq!(api_version_previous_in_index(&index, (4, 4)).unwrap().1, "4.3");
        assert_eq!(Json::Ellipsis.to_json_string(), "\"...\""); }
    #[test] fn diff_and_render() { let mk = |members: Vec<(&str, &str)>| { let mut dump = DumpMap::new();
            let mut class = BTreeMap::new();
            for (name, basic) in members { class.insert(name.to_string(),
                entry(basic, Json::Str(name.into()), Json::Str("float".into()), Json::Null,
                    Json::Num(0.0), Json::Num(0.0), Json::Str("d".into()),
                    Json::Ellipsis, Json::Ellipsis, Json::Ellipsis)); }
            dump.insert("bpy.types".into(), BTreeMap::from([("Object".into(), class)])); dump };
        let changes = diff_dumps(&mk(vec![("old", "prop_rna")]), &mk(vec![("new", "prop_rna")]));
        assert_eq!(changes[0].moved, vec![("old".to_string(), "new".to_string())]);
        assert!(render_changelog("4.3", "4.4", &changes).contains("Renamed")); }
    #[test] fn args() { let args = parse_args(&["--", "--indexpath", "i.json", "dump",
            "--filepath-out", "d.json"]).unwrap();
        assert_eq!(args.indexpath, "i.json"); assert!(parse_args(&["dump"]).is_err()); } }
