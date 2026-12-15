//! Populate a POT template from Blender RNA / Python / C data.
//! Check/report/process_msg logic, Python-UI string extraction tables,
//! preset/catalog/addon/extension/OCIO/asset message shaping, and the
//! dump orchestration order are ported over stand-in data; live bpy
//! RNA walking, template/asset .blend loading, PyOpenColorIO, the
//! Python AST, and C regex scanning are the named omissions.
pub const ORIGINAL_PATH: &str = "scripts/modules/_bl_i18n_utils/bl_extract_messages.py";
pub const ORIGINAL_LINES: u32 = 1395;
pub const STATUS: &str = "written-partial: bpy RNA walk, template/asset blend loading, PyOpenColorIO, Python AST, C keyword regex scan";
pub const ALL: &[&str] = &["dump_addon_messages"];
pub const IGNORE_REG: &str = r"^(?:[-*.()/\\+%°0-9]|%d|%f|%s|%r|\s)*$";
pub const DEFAULT_CONTEXT: &str = "*";
/// filter_message: strings made only of punctuation/numbers/format codes.
pub fn filter_message(msgid: &str) -> bool {
    let s: Vec<char> = msgid.chars().collect();
    let mut i = 0;
    while i < s.len() {
        if s[i] == '%' && i + 1 < s.len() && "dfs r".contains(s[i + 1]) && s[i + 1] != ' ' {
            i += 2;
            continue;
        }
        if "-*.()/\\+%°0123456789".contains(s[i]) || s[i].is_whitespace() {
            i += 1;
            continue;
        }
        return false;
    }
    true
}
pub type MsgKey = (String, String);
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtractedMessage {
    pub msgctxt: String,
    pub msgid: String,
    pub comment_lines: Vec<String>,
}
#[derive(Clone, Debug, Default)]
pub struct CheckContext {
    pub multi_rnatip: std::collections::HashSet<MsgKey>,
    pub multi_lines: std::collections::HashSet<MsgKey>,
    pub py_in_rna: std::collections::HashSet<MsgKey>,
    pub not_capitalized: std::collections::HashSet<MsgKey>,
    pub end_point: std::collections::HashSet<MsgKey>,
    pub undoc_ops: std::collections::HashSet<MsgKey>,
    pub spell_errors: std::collections::HashMap<MsgKey, Vec<(String, Vec<String>)>>,
    pub has_spell_checker: bool,
}
#[derive(Clone, Debug, Default)]
pub struct Reports {
    pub check_ctxt: Option<CheckContext>,
    pub rna_structs: Vec<String>,
    pub rna_structs_skipped: Vec<String>,
    pub rna_props: Vec<String>,
    pub rna_props_skipped: Vec<String>,
    pub py_messages: Vec<(String, String, String)>,
    pub py_messages_skipped: Vec<String>,
    pub src_messages: Vec<(String, String, String)>,
    pub src_messages_skipped: Vec<String>,
    pub messages_skipped: std::collections::HashSet<(String, String)>,
}
pub fn gen_check_ctxt(has_spell_checker: bool) -> CheckContext {
    CheckContext { has_spell_checker, ..Default::default() }
}
pub fn diff_check_ctxt(check_ctxt: &mut CheckContext, minus: &CheckContext) {
    for k in &minus.multi_rnatip { check_ctxt.multi_rnatip.remove(k); }
    for k in &minus.multi_lines { check_ctxt.multi_lines.remove(k); }
    for k in &minus.py_in_rna { check_ctxt.py_in_rna.remove(k); }
    for k in &minus.not_capitalized { check_ctxt.not_capitalized.remove(k); }
    for k in &minus.end_point { check_ctxt.end_point.remove(k); }
    for k in &minus.undoc_ops { check_ctxt.undoc_ops.remove(k); }
    for k in minus.spell_errors.keys() { check_ctxt.spell_errors.remove(k); }
}
pub fn gen_reports(check_ctxt: Option<CheckContext>) -> Reports {
    Reports { check_ctxt, ..Default::default() }
}
pub struct CheckSettings<'a> {
    pub warn_not_capitalized_allowed: &'a [&'a str],
    pub warn_end_point_allowed: &'a [&'a str],
    pub undoc_ops_str: &'a str,
}
/// check(): warning classification for one (context, message) key.
/// `spell_check` stands in for the SpellChecker.
pub fn check<F: Fn(&str) -> Vec<(String, Vec<String>)>>(
    check_ctxt: &mut CheckContext, msgs: &[MsgKey], key: &MsgKey,
    py_keys: Option<&std::collections::HashSet<MsgKey>>,
    settings: &CheckSettings, spell_check: Option<F>,
) {
    if msgs.contains(key) {
        check_ctxt.multi_rnatip.insert(key.clone());
    }
    if key.1.contains('\n') {
        check_ctxt.multi_lines.insert(key.clone());
    }
    if let Some(py) = py_keys {
        if py.contains(key) { check_ctxt.py_in_rna.insert(key.clone()); }
    }
    if !settings.warn_not_capitalized_allowed.contains(&key.1.as_str())
        && key.1.chars().next().is_some_and(|c| c.is_alphabetic() && !c.is_uppercase()) {
        check_ctxt.not_capitalized.insert(key.clone());
    }
    let trimmed = key.1.trim();
    if trimmed.ends_with('.') && !trimmed.ends_with("...")
        && !settings.warn_end_point_allowed.contains(&key.1.as_str()) {
        check_ctxt.end_point.insert(key.clone());
    }
    if key.1 == settings.undoc_ops_str {
        check_ctxt.undoc_ops.insert(key.clone());
    }
    if let Some(spell) = spell_check {
        let err = spell(&key.1);
        if !err.is_empty() {
            check_ctxt.spell_errors.insert(key.clone(), err);
        }
    }
}
pub fn print_info(reports: &Reports, pot_stats: &str,
                  sources_of: &dyn Fn(&MsgKey) -> Vec<String>) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "{} RNA structs were processed (among which {} were skipped), containing {} RNA properties (among which {} were skipped).\n",
        reports.rna_structs.len(), reports.rna_structs_skipped.len(),
        reports.rna_props.len(), reports.rna_props_skipped.len()));
    out.push_str(&format!(
        "{} messages were extracted from Python UI code (among which {} were skipped), and {} from C source code (among which {} were skipped).\n",
        reports.py_messages.len(), reports.py_messages_skipped.len(),
        reports.src_messages.len(), reports.src_messages_skipped.len()));
    out.push_str(&format!("{} messages were rejected.\n\n", reports.messages_skipped.len()));
    out.push_str("Current POT stats:\n");
    out.push_str(pot_stats);
    let Some(ctxt) = &reports.check_ctxt else { return out };
    let mut keys: std::collections::HashSet<MsgKey> = Default::default();
    keys.extend(ctxt.not_capitalized.iter().cloned());
    keys.extend(ctxt.end_point.iter().cloned());
    keys.extend(ctxt.undoc_ops.iter().cloned());
    keys.extend(ctxt.spell_errors.keys().cloned());
    if !keys.is_empty() {
        out.push_str("WARNINGS:\n");
        let mut sorted: Vec<MsgKey> = keys.into_iter().collect();
        sorted.sort();
        for key in sorted {
            if ctxt.undoc_ops.contains(&key) {
                out.push_str("\tThe following operators are undocumented!\n");
            } else {
                out.push_str(&format!("\t\u{201c}{}\u{201d}|\u{201c}{}\u{201d}:\n", key.0, key.1));
                if ctxt.not_capitalized.contains(&key) {
                    out.push_str("\t\t-> message not capitalized!\n");
                }
                if ctxt.end_point.contains(&key) {
                    out.push_str("\t\t-> message with endpoint!\n");
                }
                if let Some(errs) = ctxt.spell_errors.get(&key) {
                    for (w, suggestions) in errs {
                        out.push_str(&format!(
                            "\t\t-> {w}: misspelled, suggestions are ('{}')\n",
                            suggestions.join("', '")));
                    }
                }
            }
            out.push_str(&format!("\t\t{}\n", sources_of(&key).join("\n\t\t")));
        }
    }
    out
}
pub fn do_unescape(txt: &str) -> String {
    txt.replace("\\n", "\n").replace("\\t", "\t").replace("\\\"", "\"")
}
/// process_msg(): filter, default context, unescape, check, insert/append source.
pub fn process_msg(
    msgs: &mut Vec<(MsgKey, ExtractedMessage)>, msgctxt: &str, msgid: &str,
    msgsrc: &str, reports: &mut Reports, settings: &CheckSettings,
    spell_check: Option<&dyn Fn(&str) -> Vec<(String, Vec<String>)>>,
) {
    if filter_message(msgid) {
        reports.messages_skipped.insert((msgid.to_string(), msgsrc.to_string()));
        return;
    }
    let msgctxt = if msgctxt.is_empty() { DEFAULT_CONTEXT } else { msgctxt };
    let msgctxt = do_unescape(msgctxt);
    let msgid = do_unescape(msgid);
    let key = (msgctxt.clone(), msgid.clone());
    if let Some(ctxt) = &mut reports.check_ctxt {
        let existing: Vec<MsgKey> = msgs.iter().map(|(k, _)| k.clone()).collect();
        check(ctxt, &existing, &key, None, settings,
            spell_check.map(|f| move |s: &str| f(s)));
    }
    let src_line = format!("#. :src: {msgsrc}");
    if let Some((_, msg)) = msgs.iter_mut().find(|(k, _)| *k == key) {
        msg.comment_lines.push(src_line);
    } else {
        msgs.push((key, ExtractedMessage {
            msgctxt, msgid, comment_lines: vec![src_line] }));
    }
}
// ----- RNA stand-in walk -----
pub const RNA_CLASS_BLACKLIST: &[&str] = &[
    "Context", "Event", "Function", "UILayout", "UnknownType", "Struct",
    "Panel", "Menu", "Header", "RenderEngine", "Operator",
    "OperatorProperties", "OperatorMacro", "Macro", "KeyingSetInfo",
];
#[derive(Clone, Debug, Default)]
pub struct RnaEnumItem {
    pub identifier: String, pub name: String, pub description: String,
}
#[derive(Clone, Debug, Default)]
pub struct RnaProperty {
    pub identifier: String, pub name: String, pub description: String,
    pub translation_context: Option<String>,
    pub enum_items: Vec<RnaEnumItem>,
    pub enum_items_static: Vec<RnaEnumItem>,
    pub in_base: bool,
}
#[derive(Clone, Debug, Default)]
pub struct RnaClass {
    pub identifier: String,
    pub name: String,
    pub description: String,
    pub doc: String,
    pub translation_context: Option<String>,
    pub bl_category: Option<String>,
    pub bl_label: Option<String>,
    pub is_operator_properties: bool,
    pub is_registered_operator: bool,
    pub properties: Vec<RnaProperty>,
    pub subclasses: Vec<RnaClass>,
    /// (tool_context, [(idname, label, description)])
    pub tools: Vec<(String, Vec<(String, String, String)>)>,
}
pub fn prop_name_validate(cls: &RnaClass, prop_name: &str, prop_identifier: &str) -> bool {
    if prop_name != prop_identifier { return true; }
    if cls.is_operator_properties && cls.identifier.contains("_OT_") { return false; }
    if !prop_name.is_empty()
        && !prop_name.chars().next().is_some_and(|c| c.is_uppercase()) {
        return false;
    }
    true
}
pub fn full_class_id(cls: &RnaClass, parents: &[String]) -> String {
    let mut id = String::new();
    for p in parents { id.push_str(p); id.push('.'); }
    id.push_str(&cls.identifier);
    id.push('.');
    id
}
/// walk_class + walk_properties + walk_tools_definitions over stand-ins.
pub fn walk_class(
    cls: &RnaClass, msgs: &mut Vec<(MsgKey, ExtractedMessage)>,
    reports: &mut Reports, settings: &CheckSettings, operator_context: &str,
) {
    let msgsrc = format!("bpy.types.{}", cls.identifier);
    let msgctxt = cls.translation_context.as_deref().unwrap_or(DEFAULT_CONTEXT);
    if !cls.name.is_empty()
        && (cls.name != cls.identifier
            || (msgctxt != DEFAULT_CONTEXT && cls.bl_label.is_none())) {
        process_msg(msgs, msgctxt, &cls.name, &msgsrc, reports, settings, None);
    }
    if !cls.description.is_empty() {
        process_msg(msgs, DEFAULT_CONTEXT, &cls.description, &msgsrc, reports, settings, None);
    } else if !cls.doc.is_empty() {
        process_msg(msgs, DEFAULT_CONTEXT, &cls.doc, &msgsrc, reports, settings, None);
    }
    if let Some(category) = &cls.bl_category {
        if !category.is_empty() {
            process_msg(msgs, DEFAULT_CONTEXT, category, &msgsrc, reports, settings, None);
        }
    }
    if let Some(label) = &cls.bl_label {
        if !label.is_empty() {
            process_msg(msgs, msgctxt, label, &msgsrc, reports, settings, None);
        }
    }
    for (tool_context, tools) in &cls.tools {
        for (idname, label, description) in tools {
            let src = format!("bpy.types.{} Tools: '{}', '{}'",
                cls.identifier, tool_context, idname);
            if !label.is_empty() {
                process_msg(msgs, operator_context, label, &src, reports, settings, None);
            }
            if !description.is_empty() {
                process_msg(msgs, DEFAULT_CONTEXT, description, &src, reports, settings, None);
            }
        }
    }
    let mut props: Vec<&RnaProperty> = cls.properties.iter().collect();
    props.sort_by(|a, b| a.identifier.cmp(&b.identifier));
    for prop in props {
        if prop.in_base { continue; }
        if ["rna_type", "bl_icon", "icon"].contains(&prop.identifier.as_str()) { continue; }
        reports.rna_props.push(format!("{}.{}", cls.identifier, prop.identifier));
        let src = format!("bpy.types.{}.{}", cls.identifier, prop.identifier);
        let ctxt = prop.translation_context.as_deref().unwrap_or(DEFAULT_CONTEXT);
        if !prop.name.is_empty() && prop_name_validate(cls, &prop.name, &prop.identifier) {
            process_msg(msgs, ctxt, &prop.name, &src, reports, settings, None);
        }
        if !prop.description.is_empty() {
            process_msg(msgs, DEFAULT_CONTEXT, &prop.description, &src, reports, settings, None);
        }
        let mut done: std::collections::HashSet<String> = Default::default();
        for item in prop.enum_items.iter().chain(prop.enum_items_static.iter()) {
            if done.contains(&item.identifier) { continue; }
            done.insert(item.identifier.clone());
            let src = format!("bpy.types.{}.{}:'{}'",
                cls.identifier, prop.identifier, item.identifier);
            if !item.name.is_empty() && prop_name_validate(cls, &item.name, &item.identifier) {
                process_msg(msgs, ctxt, &item.name, &src, reports, settings, None);
            }
            if !item.description.is_empty() {
                process_msg(msgs, DEFAULT_CONTEXT, &item.description, &src,
                    reports, settings, None);
            }
        }
    }
}
/// cls_set_generate_recurse + sorted walk; blacklisted classes are
/// skipped but their children still processed; unregistered operators
/// are dropped entirely.
pub fn dump_rna_messages(
    roots: &[RnaClass], msgs: &mut Vec<(MsgKey, ExtractedMessage)>,
    reports: &mut Reports, settings: &CheckSettings, operator_context: &str,
) {
    fn collect<'a>(cls: &'a RnaClass, parents: Vec<String>,
                   out: &mut Vec<(String, &'a RnaClass)>, reports: &mut Reports) {
        if RNA_CLASS_BLACKLIST.contains(&cls.identifier.as_str()) {
            reports.rna_structs_skipped.push(cls.identifier.clone());
        } else if cls.is_operator_properties && !cls.is_registered_operator
            && cls.identifier.contains("_OT_") {
            return; // unregistered operator: skip subtree as original `continue`
        } else {
            reports.rna_structs.push(cls.identifier.clone());
            out.push((full_class_id(cls, &parents), cls));
        }
        let mut child_parents = parents;
        child_parents.push(cls.identifier.clone());
        for sub in &cls.subclasses {
            collect(sub, child_parents.clone(), out, reports);
        }
    }
    let mut classes: Vec<(String, &RnaClass)> = Vec::new();
    for root in roots {
        collect(root, Vec::new(), &mut classes, reports);
    }
    classes.sort_by(|a, b| a.0.cmp(&b.0));
    for (_, cls) in classes {
        walk_class(cls, msgs, reports, settings, operator_context);
    }
}
/// Keymap hierarchy walk: (name, children) nodes with modal events.
#[derive(Clone, Debug, Default)]
pub struct KeymapNode {
    pub name: Option<String>,
    pub modal_events: Vec<(String, String, String)>, // id, name, description
    pub children: Vec<KeymapNode>,
}
pub fn walk_keymap_hierarchy(
    hier: &[KeymapNode], msgsrc_prev: &str,
    msgs: &mut Vec<(MsgKey, ExtractedMessage)>, reports: &mut Reports,
    settings: &CheckSettings, km_context: &str,
) {
    for node in hier {
        if let Some(name) = &node.name {
            let msgsrc = format!("{msgsrc_prev}.{name}");
            process_msg(msgs, km_context, name, &msgsrc, reports, settings, None);
            for (id, ev_name, ev_desc) in &node.modal_events {
                let src = format!("{msgsrc}:'{id}'");
                if !ev_name.is_empty() {
                    process_msg(msgs, km_context, ev_name, &src, reports, settings, None);
                }
                if !ev_desc.is_empty() {
                    process_msg(msgs, DEFAULT_CONTEXT, ev_desc, &src, reports, settings, None);
                }
            }
            walk_keymap_hierarchy(&node.children, &msgsrc, msgs, reports, settings, km_context);
        } else {
            walk_keymap_hierarchy(&node.children, msgsrc_prev, msgs, reports, settings, km_context);
        }
    }
}
// ----- Python UI source extraction tables -----
pub const PGETTEXT_VARIANTS: &[(&str, &[&str])] = &[
    ("pgettext", &["_"]),
    ("pgettext_n", &["n_"]),
    ("pgettext_iface", &["iface_"]),
    ("pgettext_tip", &["tip_"]),
    ("pgettext_rpt", &["rpt_"]),
    ("pgettext_data", &["data_"]),
    ("poll_message_set", &[]),
];
/// translate_kw: msgid keyword -> context keywords in priority order.
pub const TRANSLATE_KW: &[(&str, &[&str])] = &[
    ("text", &["text_ctxt", "operator"]),
    ("cancel_text", &["text_ctxt"]),
    ("msgid", &["msgctxt"]),
    ("message", &[]),
    ("label", &[]),
    ("heading", &["heading_ctxt"]),
    ("placeholder", &["text_ctxt"]),
];
pub const NODE_LABEL_FUNCS: &[(&str, usize)] = &[
    ("node_operator", 4),
    ("node_operator_with_outputs", 6),
    ("simulation_zone", 2),
    ("repeat_zone", 2),
    ("for_each_element_zone", 2),
    ("closure_zone", 2),
];
/// Extract string literals from a Python expression fragment, merging
/// adjacent/concatenated strings and splitting on IfExp-like `else`
/// branches in the simplified scanner (AST omitted).
pub fn extract_strings_split(fragment: &str) -> Vec<String> {
    let mut groups: Vec<String> = vec![String::new()];
    let chars: Vec<char> = fragment.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == '\'' || c == '"' {
            let quote = c;
            i += 1;
            let mut s = String::new();
            while i < chars.len() && chars[i] != quote {
                if chars[i] == '\\' && i + 1 < chars.len() {
                    i += 1;
                    s.push(match chars[i] {
                        'n' => '\n', 't' => '\t', other => other,
                    });
                } else {
                    s.push(chars[i]);
                }
                i += 1;
            }
            i += 1;
            groups.last_mut().unwrap().push_str(&s);
        } else if chars[i..].starts_with(&['e', 'l', 's', 'e']) && i > 0
            && !chars[i - 1].is_alphanumeric() {
            groups.push(String::new());
            i += 4;
        } else if c == '[' {
            // Subscript stopper: skip to matching ].
            let mut depth = 0;
            while i < chars.len() {
                if chars[i] == '[' { depth += 1; }
                if chars[i] == ']' { depth -= 1; if depth == 0 { i += 1; break; } }
                i += 1;
            }
        } else {
            i += 1;
        }
    }
    groups
}
/// dump_py_messages_from_files over (path, source) pairs with a
/// func->[(msgid_kw, arg_pos, context_kw)] table stand-in for UILayout.
pub fn dump_py_messages_from_files(
    files: &[(String, String)],
    func_args: &std::collections::HashMap<String, Vec<(String, usize, Vec<(String, usize)>)>>,
    msgs: &mut Vec<(MsgKey, ExtractedMessage)>, reports: &mut Reports,
    settings: &CheckSettings,
) {
    for (fp, source) in files {
        for (lineno, line) in source.lines().enumerate() {
            // Find call sites: name( ... ) on one line (simplified scanner).
            for (func_id, args_spec) in func_args {
                let needle = format!("{func_id}(");
                let Some(pos) = line.find(&needle) else { continue };
                if line.contains("translate=False") { continue; }
                let call = &line[pos + needle.len()..];
                for (arg_kw, _arg_pos, _ctx) in args_spec {
                    let kw_needle = format!("{arg_kw}=");
                    if let Some(kpos) = call.find(&kw_needle) {
                        let fragment = &call[kpos + kw_needle.len()..];
                        for estr in extract_strings_split(fragment) {
                            if !estr.is_empty() {
                                let msgsrc = format!("{fp}:{}", lineno + 1);
                                process_msg(msgs, "", &estr, &msgsrc,
                                    reports, settings, None);
                                reports.py_messages.push(
                                    (String::new(), estr, msgsrc));
                            }
                        }
                    }
                }
            }
            // pgettext variants: first string argument is the msgid.
            for (func_id, short_names) in PGETTEXT_VARIANTS {
                for name in std::iter::once(func_id).chain(short_names.iter()) {
                    let needle = format!("{name}(");
                    if let Some(pos) = line.find(&needle) {
                        if pos > 0 && line[..pos].chars().last()
                            .is_some_and(|c| c.is_alphanumeric() || c == '_') {
                            continue;
                        }
                        let fragment = &line[pos + needle.len()..];
                        for estr in extract_strings_split(fragment) {
                            if !estr.is_empty() {
                                let msgsrc = format!("{fp}:{}", lineno + 1);
                                process_msg(msgs, "", &estr, &msgsrc,
                                    reports, settings, None);
                                reports.py_messages.push(
                                    (String::new(), estr, msgsrc));
                            }
                        }
                        break;
                    }
                }
            }
        }
    }
}
pub fn get_py_files(path: &str, listing: &[(String, bool)]) -> Vec<String> {
    // listing: (relative path, is_dir) walk stand-in.
    let mut out: Vec<String> = listing.iter()
        .filter(|(p, is_dir)| !is_dir && p.ends_with(".py"))
        .filter(|(p, _)| {
            let base = p.rsplit('/').next().unwrap_or(p);
            base == "__init__.py" || !base.starts_with('_')
        })
        .map(|(p, _)| format!("{path}/{p}"))
        .collect();
    out.sort();
    out
}
// ----- C source / presets / templates / OCIO / assets / addons -----
pub fn clean_str(s: &str) -> String {
    // Join quoted segments, decoding \uXXXX-style escapes.
    let mut out = String::new();
    let chars: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '"' || chars[i] == '\'' {
            let quote = chars[i];
            i += 1;
            while i < chars.len() && chars[i] != quote {
                if chars[i] == '\\' && i + 1 < chars.len() {
                    if chars[i + 1] == 'u' && i + 5 < chars.len() {
                        let hex: String = chars[i + 2..i + 6].iter().collect();
                        if let Some(c) = u32::from_str_radix(&hex, 16).ok()
                            .and_then(char::from_u32) {
                            out.push(c);
                            i += 6;
                            continue;
                        }
                    }
                    out.push(chars[i]);
                    out.push(chars[i + 1]);
                    i += 2;
                } else {
                    out.push(chars[i]);
                    i += 1;
                }
            }
            i += 1;
        } else {
            i += 1;
        }
    }
    out
}
pub fn process_src_entry(
    raw_ctxt: Option<&str>, raw_msgid: Option<&str>,
    contexts: &std::collections::HashMap<String, String>,
    context_override: Option<&str>,
) -> (String, String, Vec<String>) {
    let mut warnings = Vec::new();
    let mut msgctxt = DEFAULT_CONTEXT.to_string();
    let ctxt_in = raw_ctxt.or(context_override);
    if let Some(ctxt) = ctxt_in {
        if let Some(resolved) = contexts.get(ctxt) {
            msgctxt = resolved.clone();
        } else if ctxt.contains('"') || ctxt.contains('\'') {
            msgctxt = clean_str(ctxt);
        } else {
            warnings.push(format!("WARNING: raw context \u{201c}{ctxt}\u{201d} couldn't be resolved!"));
        }
    }
    let mut msgid = String::new();
    if let Some(raw) = raw_msgid {
        if raw.contains('"') || raw.contains('\'') {
            msgid = clean_str(raw);
        } else {
            warnings.push(format!("WARNING: raw message \u{201c}{raw}\u{201d} couldn't be resolved!"));
        }
    }
    (msgctxt, msgid, warnings)
}
/// SRC_POTFILES parsing + forced/forbidden file selection.
pub fn select_src_files(
    potfiles_content: Option<&str>, walked: &[String], allowed_exts: &[&str],
) -> Vec<String> {
    let mut forbidden: std::collections::HashSet<String> = Default::default();
    let mut forced: std::collections::HashSet<String> = Default::default();
    if let Some(content) = potfiles_content {
        for line in content.lines() {
            if line.starts_with('-') {
                forbidden.insert(line[1..].to_string());
            } else if !line.starts_with('#') && !line.is_empty() {
                forced.insert(line.to_string());
            }
        }
    }
    for rel_path in walked {
        if rel_path.contains("/.git") { continue; }
        let ext = rel_path.rsplit_once('.').map(|(_, e)| format!(".{e}"))
            .unwrap_or_default();
        if !allowed_exts.contains(&ext.as_str()) { continue; }
        if forbidden.contains(rel_path) { continue; }
        forced.insert(rel_path.clone());
    }
    let mut out: Vec<String> = forced.into_iter().collect();
    out.sort();
    out
}
pub fn dump_preset_messages(
    preset_files: &[String], msgs: &mut Vec<(MsgKey, ExtractedMessage)>,
    reports: &mut Reports, settings: &CheckSettings,
    display_name: &dyn Fn(&str) -> String,
) {
    let mut files: Vec<&String> = preset_files.iter()
        .filter(|f| {
            let base = f.rsplit('/').next().unwrap_or(f);
            !base.starts_with('_') && base.ends_with(".py")
        })
        .collect();
    files.sort();
    for rel_path in files {
        let (dir, file) = rel_path.rsplit_once('/').unwrap_or(("", rel_path));
        let msgsrc = format!("Preset from {dir}");
        let msgid = display_name(file);
        process_msg(msgs, DEFAULT_CONTEXT, &msgid, &msgsrc, reports, settings, None);
    }
}
pub fn dump_template_messages(
    workspace_names: &std::collections::HashMap<String, Vec<String>>,
    msgs: &mut Vec<(MsgKey, ExtractedMessage)>, reports: &mut Reports,
    settings: &CheckSettings, workspace_context: &str,
) {
    let mut names: Vec<&String> = workspace_names.keys().collect();
    names.sort();
    for name in names {
        let mut templates = workspace_names[name].clone();
        templates.sort();
        for template in templates {
            let msgsrc = format!("Workspace from template {template}");
            process_msg(msgs, workspace_context, name, &msgsrc, reports, settings, None);
        }
    }
}
#[derive(Clone, Debug, Default)]
pub struct OcioData {
    pub displays: Vec<(String, Vec<(String, String)>)>, // display, [(view, desc)]
    pub view_transforms: Vec<(String, String)>,
    pub looks: Vec<(String, String)>, // (name possibly "view - look", desc)
    pub colorspaces: Vec<(String, String, String)>, // name, desc, family
    pub family_separator: String,
}
pub fn dump_ocio_config(
    config: &OcioData, msgs: &mut Vec<(MsgKey, ExtractedMessage)>,
    reports: &mut Reports, settings: &CheckSettings, cm_context: &str,
) {
    for (display, views) in &config.displays {
        process_msg(msgs, cm_context, display, "Display name from OCIO config",
            reports, settings, None);
        for (view, description) in views {
            process_msg(msgs, cm_context, view,
                &format!("View name from OCIO display {display}"), reports, settings, None);
            process_msg(msgs, DEFAULT_CONTEXT, description,
                &format!("View description from OCIO display {display}"),
                reports, settings, None);
        }
    }
    for (name, description) in &config.view_transforms {
        process_msg(msgs, cm_context, name, "View transform name from OCIO config",
            reports, settings, None);
        process_msg(msgs, DEFAULT_CONTEXT, description,
            "View transform description from OCIO config", reports, settings, None);
    }
    for (look, description) in &config.looks {
        let (name, source) = match look.split_once(" - ") {
            Some((view, name)) => (name, format!("OCIO view {view}")),
            None => (look.as_str(), "OCIO config".to_string()),
        };
        process_msg(msgs, cm_context, name, &format!("Look name from {source}"),
            reports, settings, None);
        process_msg(msgs, DEFAULT_CONTEXT, description,
            &format!("Look description from {source}"), reports, settings, None);
    }
    for (name, description, family) in &config.colorspaces {
        process_msg(msgs, cm_context, name, "Colorspace name from OCIO config",
            reports, settings, None);
        process_msg(msgs, DEFAULT_CONTEXT, description,
            "Colorspace description from OCIO config", reports, settings, None);
        if !config.family_separator.is_empty() {
            for part in family.split(&config.family_separator) {
                process_msg(msgs, cm_context, part,
                    "Colorspace family from OCIO config", reports, settings, None);
            }
        }
    }
}
pub fn parse_asset_catalogs(catalog_file_text: &str) -> Vec<String> {
    let mut catalogs: std::collections::HashSet<String> = Default::default();
    for line in catalog_file_text.lines() {
        if line.is_empty() || line.starts_with("VERSION") || line.starts_with('#') {
            continue;
        }
        let parts: Vec<&str> = line.split(':').collect();
        if parts.len() >= 2 {
            for part in parts[1].split('/') {
                catalogs.insert(part.to_string());
            }
        }
    }
    let mut out: Vec<String> = catalogs.into_iter().collect();
    out.sort();
    out
}
#[derive(Clone, Debug, Default)]
pub struct AssetInfo {
    pub name: String,
    pub description: String,
    pub sockets: Vec<(String, String)>,
    pub warnings: Vec<String>,
    pub menu_items: Vec<(String, String)>,
}
pub fn dump_asset_messages(
    catalogs: &[String], catalog_file: &str,
    asset_files: &std::collections::HashMap<String, Vec<AssetInfo>>,
    msgs: &mut Vec<(MsgKey, ExtractedMessage)>, reports: &mut Reports,
    settings: &CheckSettings,
) {
    let msgsrc = format!("Asset catalog from {catalog_file}");
    for catalog in catalogs {
        process_msg(msgs, DEFAULT_CONTEXT, catalog, &msgsrc, reports, settings, None);
    }
    let mut files: Vec<&String> = asset_files.keys().collect();
    files.sort();
    for asset_file in files {
        let mut assets: Vec<&AssetInfo> = asset_files[asset_file].iter().collect();
        assets.sort_by(|a, b| a.name.cmp(&b.name));
        for asset in assets {
            process_msg(msgs, DEFAULT_CONTEXT, &asset.name,
                &format!("Asset name from file {asset_file}"), reports, settings, None);
            process_msg(msgs, DEFAULT_CONTEXT, &asset.description,
                &format!("Asset description from file {asset_file}"), reports, settings, None);
            let mut sockets = asset.sockets.clone();
            sockets.sort();
            for (name, description) in sockets {
                process_msg(msgs, DEFAULT_CONTEXT, &name,
                    &format!("Socket name from node group {}, file {asset_file}", asset.name),
                    reports, settings, None);
                process_msg(msgs, DEFAULT_CONTEXT, &description,
                    &format!("Socket description from node group {}, file {asset_file}", asset.name),
                    reports, settings, None);
            }
            let mut warnings = asset.warnings.clone();
            warnings.sort();
            for warning in warnings {
                process_msg(msgs, DEFAULT_CONTEXT, &warning,
                    &format!("Warning from node group {}, file {asset_file}", asset.name),
                    reports, settings, None);
            }
            let mut menu_items = asset.menu_items.clone();
            menu_items.sort();
            for (name, description) in menu_items {
                process_msg(msgs, DEFAULT_CONTEXT, &name,
                    &format!("Menu item name from node group {}, file {asset_file}", asset.name),
                    reports, settings, None);
                process_msg(msgs, DEFAULT_CONTEXT, &description,
                    &format!("Menu item description from node group {}, file {asset_file}", asset.name),
                    reports, settings, None);
            }
        }
    }
}
pub fn dump_addon_bl_info(
    bl_info: &std::collections::HashMap<String, String>,
    msgs: &mut Vec<(MsgKey, ExtractedMessage)>, reports: &mut Reports,
    settings: &CheckSettings,
) {
    for prop in ["name", "description"] {
        if let Some(value) = bl_info.get(prop) {
            let addon_name = bl_info.get("name").cloned().unwrap_or_default();
            process_msg(msgs, DEFAULT_CONTEXT, value,
                &format!("Add-on {addon_name} info: {prop}"), reports, settings, None);
        }
    }
}
pub fn dump_extension_metadata(
    addon_tags: &[String], theme_tags: &[String], permissions: &[String],
    msgs: &mut Vec<(MsgKey, ExtractedMessage)>, reports: &mut Reports,
    settings: &CheckSettings, prefs_context: &str,
) {
    let mut tags = addon_tags.to_vec();
    tags.sort();
    for tag in tags {
        process_msg(msgs, prefs_context, &tag, "Add-on extension tag",
            reports, settings, None);
    }
    let mut tags = theme_tags.to_vec();
    tags.sort();
    for tag in tags {
        process_msg(msgs, prefs_context, &tag, "Theme extension tag",
            reports, settings, None);
    }
    let mut perms = permissions.to_vec();
    perms.sort();
    for permission in perms {
        process_msg(msgs, DEFAULT_CONTEXT, &permission, "Extension permission",
            reports, settings, None);
    }
}
/// dump_messages orchestration order.
pub const DUMP_MESSAGES_ORDER: &[&str] = &[
    "gen_empty_messages", "enable_addons(OFFICIAL)", "dump_rna_messages",
    "dump_py_messages", "dump_src_messages", "dump_preset_messages",
    "dump_template_messages", "dump_addon_bl_info(all official)",
    "addon categories", "dump_extension_metadata", "language labels",
    "dump_ocio_config", "dump_asset_messages", "unescape", "print_info",
    "write PO (if do_messages)",
];
/// dump_addon_messages diff: remove minus_msgs keys from msgs.
pub fn addon_diff(
    msgs: &mut Vec<(MsgKey, ExtractedMessage)>, minus_keys: &[MsgKey],
    header_key: &MsgKey,
) -> Vec<String> {
    let mut warnings = Vec::new();
    for key in minus_keys {
        if key == header_key { continue; }
        if msgs.iter().any(|(k, _)| k == key) {
            msgs.retain(|(k, _)| k != key);
        } else {
            warnings.push(format!("Key not found in msgs: {key:?}"));
        }
    }
    warnings
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MainArgs {
    pub do_checks: bool,
    pub do_messages: bool,
    pub output: Option<String>,
    pub settings: Option<String>,
}
pub const CLI_TABLE: &[(&str, &str)] = &[
    ("-c/--no_checks", "No checks over UI messages."),
    ("-m/--no_messages", "No export of UI messages."),
    ("-o/--output", "Output POT file path."),
    ("-s/--settings", "Override (some) default settings. Either a JSON file name, or a JSON string."),
];
/// main(): argv after "--" (Blender args stripped).
pub fn parse_main_args(argv: &[String]) -> Result<MainArgs, String> {
    let argv: Vec<String> = match argv.iter().position(|a| a == "--") {
        Some(pos) => argv[pos + 1..].to_vec(),
        None => Vec::new(),
    };
    let mut args = MainArgs { do_checks: true, do_messages: true,
        output: None, settings: None };
    let mut i = 0;
    while i < argv.len() {
        match argv[i].as_str() {
            "-c" | "--no_checks" => args.do_checks = false,
            "-m" | "--no_messages" => args.do_messages = false,
            "-o" | "--output" => {
                i += 1;
                args.output = Some(argv.get(i).cloned().ok_or("missing output")?);
            }
            "-s" | "--settings" => {
                i += 1;
                args.settings = Some(argv.get(i).cloned().ok_or("missing settings")?);
            }
            other => return Err(format!("unknown argument {other}")),
        }
        i += 1;
    }
    Ok(args)
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn filter_and_process() {
        assert!(filter_message("+%f°"));
        assert!(filter_message("123"));
        assert!(!filter_message("Hello"));
        let settings = CheckSettings { warn_not_capitalized_allowed: &[],
            warn_end_point_allowed: &[], undoc_ops_str: "(undocumented operator)" };
        let mut msgs = Vec::new();
        let mut reports = gen_reports(Some(gen_check_ctxt(false)));
        process_msg(&mut msgs, "", "hello world.", "src.py:1", &mut reports, &settings, None);
        process_msg(&mut msgs, "", "hello world.", "src.py:2", &mut reports, &settings, None);
        assert_eq!(msgs.len(), 1);
        assert_eq!(msgs[0].1.comment_lines.len(), 2);
        let ctxt = reports.check_ctxt.unwrap();
        assert!(ctxt.not_capitalized.contains(&("*".into(), "hello world.".into())));
        assert!(ctxt.end_point.contains(&("*".into(), "hello world.".into())));
    }
    #[test] fn catalogs_and_args() {
        let cats = parse_asset_catalogs("VERSION 1\n# comment\nuuid-1:Animals/Cats:Cats\n");
        assert_eq!(cats, vec!["Animals", "Cats"]);
        let args = parse_main_args(&["blender".into(), "--".into(), "-c".into(),
            "-o".into(), "out.pot".into()]).unwrap();
        assert!(!args.do_checks && args.do_messages);
        assert_eq!(args.output.as_deref(), Some("out.pot"));
    } }
