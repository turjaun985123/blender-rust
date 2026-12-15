//! Rust equivalent of upstream `extern/volk/generate.py` (part of the
//! volk library, MIT, Arseny Kapoulkine): the generator that turns the
//! Khronos Vulkan registry (`vk.xml`) into the marked blocks inside
//! `volk.h`, `volk.c` and `CMakeLists.txt`.
//!
//! What it does, faithfully to the script:
//!
//! * groups every Vulkan command by the preprocessor condition under
//!   which it exists — core feature (`VK_VERSION_x_y`) or extension,
//!   honouring old-style `feature`/`extension` attributes and new-style
//!   `depends` expressions, plus a small table of commands that only
//!   appeared in a later spec revision of their extension;
//! * merges commands that exist under several conditions into one
//!   disjunctive group, so each command is emitted exactly once;
//! * classifies commands as loader / instance / device level by walking
//!   the registry type-parent chain of the first parameter's type
//!   (device commands of instance extensions stay instance level), with
//!   the two proc-addr entry points special-cased;
//! * renders the eight generated blocks (device table with CRC-named
//!   padding slots for the disabled branch, prototypes, and the four
//!   loader bodies) and splices them between `VOLK_GENERATE_*` markers.
//!
//! Self-contained: a small XML reader covers the registry subset the
//! script uses (elements, attributes, text/tails, comments, processing
//! instructions, entity references). Fetching the spec over HTTP is left
//! to the caller — [`generate_blocks`] takes the XML text — so no network
//! or FFI is involved.

use std::collections::{BTreeMap, HashMap, HashSet};

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/volk/generate.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 216;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: HTTP fetch of vk.xml left to caller (generate_blocks takes XML text); file patching provided as pure transform plus std::fs wrapper";

/// Default registry location the script downloads when no argument is
/// given.
pub const DEFAULT_SPEC_PATH: &str =
    "https://raw.githubusercontent.com/KhronosGroup/Vulkan-Docs/main/xml/vk.xml";

/// Commands that only exist from a given spec revision of their
/// extension onwards; the generated guard adds a `_SPEC_VERSION` test.
pub const COMMAND_MIN_SPEC_VERSIONS: &[(&str, u32)] = &[
    ("vkCmdSetDiscardRectangleEnableEXT", 2),
    ("vkCmdSetDiscardRectangleModeEXT", 2),
    ("vkCmdSetExclusiveScissorEnableNV", 2),
    ("vkGetImageViewAddressNVX", 2),
    ("vkGetImageViewHandle64NVX", 3),
    ("vkGetDeviceSubpassShadingMaxWorkgroupSizeHUAWEI", 2),
];

/// The generated block keys spliced into the target files, in the order
/// the script initialises them.
pub const BLOCK_KEYS: &[&str] = &[
    "DEVICE_TABLE",
    "PROTOTYPES_H",
    "PROTOTYPES_H_DEVICE",
    "PROTOTYPES_C",
    "LOAD_LOADER",
    "LOAD_INSTANCE",
    "LOAD_DEVICE",
    "LOAD_DEVICE_TABLE",
];

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum GenerateError {
    Xml(String),
    MissingVersion,
    UnknownCommand(String),
    UnknownBlock(String),
    DuplicatePaddingHash(u32),
    Io(String),
}

impl std::fmt::Display for GenerateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            GenerateError::Xml(m) => write!(f, "XML parse error: {m}"),
            GenerateError::MissingVersion => write!(f, "VK_HEADER_VERSION not found in registry"),
            GenerateError::UnknownCommand(n) => write!(f, "command {n} referenced but not defined"),
            GenerateError::UnknownBlock(n) => write!(f, "no generated block named {n}"),
            GenerateError::DuplicatePaddingHash(h) => {
                write!(f, "device-table padding hash collision: {h:x}")
            }
            GenerateError::Io(m) => write!(f, "I/O error: {m}"),
        }
    }
}
impl std::error::Error for GenerateError {}

pub type GenerateResult<T> = Result<T, GenerateError>;

// ---------------------------------------------------------------------------
// Minimal XML tree, mirroring the ElementTree surface the script uses.
// ---------------------------------------------------------------------------

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct XmlNode {
    pub tag: String,
    pub attrs: Vec<(String, String)>,
    pub children: Vec<XmlNode>,
    /// Text before the first child.
    pub text: String,
    /// Text after this element, inside its parent (ElementTree `tail`).
    pub tail: String,
}

impl XmlNode {
    pub fn get(&self, attr: &str) -> Option<&str> {
        self.attrs.iter().find(|(k, _)| k == attr).map(|(_, v)| v.as_str())
    }

    /// Direct children with the given tag (`findall(tag)`).
    pub fn children_named<'a>(&'a self, tag: &'a str) -> impl Iterator<Item = &'a XmlNode> + 'a {
        self.children.iter().filter(move |c| c.tag == tag)
    }

    /// Descendants matching a `/`-separated path of tags, like the
    /// simple ElementPath expressions the script uses
    /// (`extensions/extension`, `require/command`, `param[1]/type` is
    /// handled by [`XmlNode::find_path`]).
    pub fn find_all_path(&self, path: &str) -> Vec<&XmlNode> {
        let mut current = vec![self];
        for step in path.split('/') {
            let mut next = Vec::new();
            for node in current {
                next.extend(node.children_named(step));
            }
            current = next;
        }
        current
    }

    /// First node matching a path whose steps may carry a 1-based
    /// `[n]` index, e.g. `param[1]/type`.
    pub fn find_path(&self, path: &str) -> Option<&XmlNode> {
        let mut current = self;
        for step in path.split('/') {
            let (tag, index) = match step.split_once('[') {
                Some((tag, rest)) => {
                    let n: usize = rest.trim_end_matches(']').parse().ok()?;
                    (tag, Some(n))
                }
                None => (step, None),
            };
            let mut matches = current.children_named(tag);
            current = match index {
                Some(n) => matches.nth(n.checked_sub(1)?)?,
                None => matches.next()?,
            };
        }
        Some(current)
    }

    pub fn find_text(&self, path: &str) -> Option<&str> {
        self.find_path(path).map(|n| n.text.as_str())
    }
}

fn decode_entities(s: &str) -> String {
    if !s.contains('&') {
        return s.to_string();
    }
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(pos) = rest.find('&') {
        out.push_str(&rest[..pos]);
        let after = &rest[pos + 1..];
        match after.find(';') {
            Some(end) => {
                let entity = &after[..end];
                let decoded = match entity {
                    "amp" => Some('&'),
                    "lt" => Some('<'),
                    "gt" => Some('>'),
                    "quot" => Some('"'),
                    "apos" => Some('\''),
                    _ => entity
                        .strip_prefix("#x")
                        .and_then(|h| u32::from_str_radix(h, 16).ok())
                        .or_else(|| entity.strip_prefix('#').and_then(|d| d.parse().ok()))
                        .and_then(char::from_u32),
                };
                match decoded {
                    Some(c) => out.push(c),
                    None => {
                        out.push('&');
                        out.push_str(entity);
                        out.push(';');
                    }
                }
                rest = &after[end + 1..];
            }
            None => {
                out.push('&');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

/// Parse XML text into a tree. The script's `parse_xml` also accepts a
/// URL or a file path; here the caller supplies the text (see
/// [`parse_xml_file`] for the local-file half).
pub fn parse_xml(xml: &str) -> GenerateResult<XmlNode> {
    struct Parser<'a> {
        bytes: &'a [u8],
        pos: usize,
    }
    impl<'a> Parser<'a> {
        fn err(&self, msg: &str) -> GenerateError {
            GenerateError::Xml(format!("{msg} at byte {}", self.pos))
        }
        fn starts_with(&self, s: &str) -> bool {
            self.bytes[self.pos..].starts_with(s.as_bytes())
        }
        fn skip_until(&mut self, end: &str) -> GenerateResult<()> {
            match self.bytes[self.pos..]
                .windows(end.len())
                .position(|w| w == end.as_bytes())
            {
                Some(i) => {
                    self.pos += i + end.len();
                    Ok(())
                }
                None => Err(self.err("unterminated markup")),
            }
        }
        fn skip_ws(&mut self) {
            while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_whitespace() {
                self.pos += 1;
            }
        }
        fn name(&mut self) -> GenerateResult<String> {
            let start = self.pos;
            while self.pos < self.bytes.len() {
                let b = self.bytes[self.pos];
                if b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.' | b':') {
                    self.pos += 1;
                } else {
                    break;
                }
            }
            if start == self.pos {
                return Err(self.err("expected a name"));
            }
            Ok(String::from_utf8_lossy(&self.bytes[start..self.pos]).into_owned())
        }
        /// Skip comments, processing instructions, doctype and CDATA
        /// outside element content. Returns true if something was eaten.
        fn skip_misc(&mut self) -> GenerateResult<bool> {
            if self.starts_with("<!--") {
                self.pos += 4;
                self.skip_until("-->")?;
                Ok(true)
            } else if self.starts_with("<?") {
                self.pos += 2;
                self.skip_until("?>")?;
                Ok(true)
            } else if self.starts_with("<!") {
                // DOCTYPE and friends; the registry has no internal subset
                // that matters here, but tolerate one bracketed block.
                self.skip_until(">")?;
                Ok(true)
            } else {
                Ok(false)
            }
        }
        fn element(&mut self) -> GenerateResult<XmlNode> {
            // At '<' of an opening tag.
            self.pos += 1;
            let tag = self.name()?;
            let mut node = XmlNode { tag, ..Default::default() };
            loop {
                self.skip_ws();
                if self.starts_with("/>") {
                    self.pos += 2;
                    return Ok(node);
                }
                if self.starts_with(">") {
                    self.pos += 1;
                    break;
                }
                let attr = self.name()?;
                self.skip_ws();
                let mut value = String::new();
                if self.starts_with("=") {
                    self.pos += 1;
                    self.skip_ws();
                    let quote = *self.bytes.get(self.pos).ok_or_else(|| self.err("eof in attribute"))?;
                    if quote != b'"' && quote != b'\'' {
                        return Err(self.err("attribute value must be quoted"));
                    }
                    self.pos += 1;
                    let start = self.pos;
                    while self.pos < self.bytes.len() && self.bytes[self.pos] != quote {
                        self.pos += 1;
                    }
                    value = decode_entities(&String::from_utf8_lossy(&self.bytes[start..self.pos]));
                    self.pos += 1; // closing quote
                }
                node.attrs.push((attr, value));
            }
            // Content: text, child elements (each capturing its tail),
            // comments/PIs/CDATA, then the closing tag.
            loop {
                if self.pos >= self.bytes.len() {
                    return Err(self.err("unterminated element"));
                }
                if self.starts_with("</") {
                    self.pos += 2;
                    let closing = self.name()?;
                    self.skip_ws();
                    if !self.starts_with(">") {
                        return Err(self.err("malformed closing tag"));
                    }
                    self.pos += 1;
                    if closing != node.tag {
                        return Err(self.err("mismatched closing tag"));
                    }
                    return Ok(node);
                }
                if self.starts_with("<![CDATA[") {
                    self.pos += 9;
                    let start = self.pos;
                    self.skip_until("]]>")?;
                    let raw = String::from_utf8_lossy(&self.bytes[start..self.pos - 3]).into_owned();
                    push_text(&mut node, &raw);
                    continue;
                }
                if self.skip_misc()? {
                    continue;
                }
                if self.starts_with("<") {
                    let mut child = self.element()?;
                    // The child's tail is the text up to the next markup.
                    let tail = self.text_run();
                    child.tail = decode_entities(&tail);
                    node.children.push(child);
                    continue;
                }
                let text = self.text_run();
                push_text(&mut node, &decode_entities(&text));
            }
        }
        fn text_run(&mut self) -> String {
            let start = self.pos;
            while self.pos < self.bytes.len() && self.bytes[self.pos] != b'<' {
                self.pos += 1;
            }
            String::from_utf8_lossy(&self.bytes[start..self.pos]).into_owned()
        }
    }
    fn push_text(node: &mut XmlNode, text: &str) {
        // ElementTree keeps only the text before the first child in
        // `.text`; later runs belong to the last child's tail, which the
        // caller has already captured. Leading content lands here.
        if node.children.is_empty() {
            node.text.push_str(text);
        }
    }

    let mut parser = Parser { bytes: xml.as_bytes(), pos: 0 };
    loop {
        parser.skip_ws();
        if !parser.skip_misc()? {
            break;
        }
    }
    if !parser.starts_with("<") {
        return Err(parser.err("expected root element"));
    }
    parser.element()
}

/// The local-file half of the script's `parse_xml`.
pub fn parse_xml_file(path: &str) -> GenerateResult<XmlNode> {
    let text = std::fs::read_to_string(path).map_err(|e| GenerateError::Io(e.to_string()))?;
    parse_xml(&text)
}

// ---------------------------------------------------------------------------
// Small helpers, same names/semantics as the script.
// ---------------------------------------------------------------------------

/// `defined(KEY)` preprocessor test.
pub fn defined(key: &str) -> String {
    format!("defined({key})")
}

/// Turn a registry `depends` expression (`A+B,C`) into a preprocessor
/// condition: identifiers become `defined(...)`, `,` is OR, `+` is AND.
pub fn cdepends(key: &str) -> String {
    let mut out = String::with_capacity(key.len() * 2);
    let mut chars = key.chars().peekable();
    while let Some(c) = chars.next() {
        if c.is_ascii_alphanumeric() || c == '_' {
            let mut ident = String::new();
            ident.push(c);
            while let Some(&n) = chars.peek() {
                if n.is_ascii_alphanumeric() || n == '_' {
                    ident.push(n);
                    chars.next();
                } else {
                    break;
                }
            }
            out.push_str(&defined(&ident));
        } else if c == ',' {
            out.push_str(" || ");
        } else if c == '+' {
            out.push_str(" && ");
        } else {
            out.push(c);
        }
    }
    out
}

/// Registry type-parent map: type name -> comma-separated parents.
pub type TypeParents<'a> = HashMap<&'a str, Option<&'a str>>;

/// Is `name` the type `base` or derived from it through `parent`
/// attributes? (A visited set guards against parent cycles, which the
/// script would recurse on forever.)
pub fn is_descendant_type(types: &TypeParents<'_>, name: &str, base: &str) -> bool {
    fn walk(types: &TypeParents<'_>, name: &str, base: &str, seen: &mut HashSet<String>) -> bool {
        if name == base {
            return true;
        }
        if !seen.insert(name.to_string()) {
            return false;
        }
        match types.get(name) {
            Some(Some(parents)) => parents
                .split(',')
                .any(|parent| walk(types, parent, base, seen)),
            _ => false,
        }
    }
    walk(types, name, base, &mut HashSet::new())
}

/// CRC-32 (IEEE, as `zlib.crc32`) used to name device-table padding.
pub fn crc32(data: &[u8]) -> u32 {
    let mut table = [0u32; 256];
    for (i, entry) in table.iter_mut().enumerate() {
        let mut c = i as u32;
        for _ in 0..8 {
            c = if c & 1 != 0 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 };
        }
        *entry = c;
    }
    let mut crc = 0xFFFF_FFFFu32;
    for &b in data {
        crc = table[((crc ^ b as u32) & 0xFF) as usize] ^ (crc >> 8);
    }
    crc ^ 0xFFFF_FFFF
}

// ---------------------------------------------------------------------------
// Block generation.
// ---------------------------------------------------------------------------

/// All generated blocks plus the registry header version, keyed as in
/// the script (`VERSION`, `VERSION_DEFINE`, and [`BLOCK_KEYS`]).
pub type Blocks = BTreeMap<String, String>;

/// Insertion-ordered map of guard condition -> command names, mirroring
/// the script's `OrderedDict`.
#[derive(Default)]
struct CommandGroups {
    order: Vec<String>,
    map: HashMap<String, Vec<String>>,
}

impl CommandGroups {
    fn entry(&mut self, key: &str) -> &mut Vec<String> {
        if !self.map.contains_key(key) {
            self.order.push(key.to_string());
            self.map.insert(key.to_string(), Vec::new());
        }
        self.map.get_mut(key).expect("just inserted")
    }
    fn set(&mut self, key: String, names: Vec<String>) {
        if !self.map.contains_key(&key) {
            self.order.push(key.clone());
        }
        self.map.insert(key, names);
    }
}

/// Generate every block from registry XML text. This is the body of the
/// script's `__main__` minus argument handling and file patching.
pub fn generate_blocks(spec_xml: &str) -> GenerateResult<Blocks> {
    let spec = parse_xml(spec_xml)?;
    generate_blocks_from(&spec)
}

pub fn generate_blocks_from(spec: &XmlNode) -> GenerateResult<Blocks> {
    let mut blocks: Blocks = BTreeMap::new();

    // Header version: the tail text of <name> inside the VK_HEADER_VERSION
    // type element, e.g. " 326".
    let version = spec
        .find_all_path("types/type")
        .into_iter()
        .find(|t| t.get("name") == Some("VK_HEADER_VERSION"))
        .and_then(|t| t.find_path("name"))
        .map(|name| name.tail.trim().to_string())
        .filter(|v| !v.is_empty())
        .ok_or(GenerateError::MissingVersion)?;
    blocks.insert("VERSION".to_string(), format!("{version}\n"));
    blocks.insert(
        "VERSION_DEFINE".to_string(),
        format!("#define VOLK_HEADER_VERSION {version}\n"),
    );

    let mut command_groups = CommandGroups::default();
    let mut instance_commands: HashSet<String> = HashSet::new();

    // Core features.
    for feature in spec.children_named("feature") {
        let api = feature.get("api").unwrap_or("");
        if !api.split(',').any(|a| a == "vulkan") {
            continue;
        }
        let key = defined(feature.get("name").unwrap_or(""));
        let names: Vec<String> = feature
            .find_all_path("require/command")
            .iter()
            .filter_map(|c| c.get("name").map(str::to_string))
            .collect();
        command_groups.set(key, names);
    }

    // Extensions, sorted by name.
    let mut extensions: Vec<&XmlNode> = spec.find_all_path("extensions/extension");
    extensions.sort_by_key(|ext| ext.get("name").unwrap_or(""));
    for ext in extensions {
        let supported = ext.get("supported").unwrap_or("");
        if !supported.split(',').any(|a| a == "vulkan") {
            continue;
        }
        let name = ext.get("name").unwrap_or("");
        let ext_type = ext.get("type").unwrap_or("");
        for req in ext.children_named("require") {
            let mut key = defined(name);
            if let Some(features) = req.get("feature") {
                for f in features.split(',') {
                    key.push_str(" && ");
                    key.push_str(&defined(f));
                }
            }
            if let Some(deps) = req.get("extension") {
                for d in deps.split(',') {
                    key.push_str(" && ");
                    key.push_str(&defined(d));
                }
            }
            if let Some(depends) = req.get("depends") {
                let dep = cdepends(depends);
                key.push_str(" && ");
                if dep.contains("||") {
                    key.push_str(&format!("({dep})"));
                } else {
                    key.push_str(&dep);
                }
            }
            for cmdref in req.children_named("command") {
                let cmd_name = match cmdref.get("name") {
                    Some(n) => n,
                    None => continue,
                };
                match COMMAND_MIN_SPEC_VERSIONS.iter().find(|(n, _)| *n == cmd_name) {
                    Some((_, ver)) => {
                        let gated = format!(
                            "{key} && {}_SPEC_VERSION >= {ver}",
                            name.to_uppercase()
                        );
                        command_groups.entry(&gated).push(cmd_name.to_string());
                    }
                    None => command_groups.entry(&key).push(cmd_name.to_string()),
                }
                if ext_type == "instance" {
                    instance_commands.insert(cmd_name.to_string());
                }
            }
        }
    }

    // Commands reachable under several conditions move to a single
    // disjunctive group so they are emitted once.
    let mut commands_to_groups: Vec<(String, Vec<String>)> = Vec::new();
    for group in &command_groups.order {
        for name in &command_groups.map[group] {
            match commands_to_groups.iter_mut().find(|(n, _)| n == name) {
                Some((_, groups)) => groups.push(group.clone()),
                None => commands_to_groups.push((name.clone(), vec![group.clone()])),
            }
        }
    }
    for group in command_groups.order.clone() {
        let names = command_groups.map[&group]
            .iter()
            .filter(|name| {
                commands_to_groups
                    .iter()
                    .find(|(n, _)| n == *name)
                    .map(|(_, g)| g.len() == 1)
                    .unwrap_or(false)
            })
            .cloned()
            .collect();
        command_groups.map.insert(group, names);
    }
    for (name, groups) in &commands_to_groups {
        if groups.len() == 1 {
            continue;
        }
        let key = groups
            .iter()
            .map(|g| format!("({g})"))
            .collect::<Vec<_>>()
            .join(" || ");
        command_groups.entry(&key).push(name.clone());
    }

    // Command definitions, with aliases resolved to their target.
    let mut commands: HashMap<String, &XmlNode> = HashMap::new();
    for cmd in spec.find_all_path("commands/command") {
        if cmd.get("alias").is_none() {
            if let Some(name) = cmd.find_text("proto/name") {
                commands.insert(name.to_string(), cmd);
            }
        }
    }
    for cmd in spec.find_all_path("commands/command") {
        if let (Some(alias), Some(name)) = (cmd.get("alias"), cmd.get("name")) {
            if let Some(target) = commands.get(alias).copied() {
                commands.insert(name.to_string(), target);
            }
        }
    }

    // Type parents for the descendant tests.
    let mut types: TypeParents<'_> = HashMap::new();
    for ty in spec.find_all_path("types/type") {
        if let Some(name) = ty.find_text("name") {
            types.insert(name, ty.get("parent"));
        }
    }

    for key in BLOCK_KEYS {
        blocks.insert(key.to_string(), String::new());
    }

    let mut padding_hashes: HashSet<u32> = HashSet::new();
    for group in &command_groups.order {
        let cmdnames = &command_groups.map[group];
        let ifdef = format!("#if {group}\n");
        for key in BLOCK_KEYS {
            blocks.get_mut(*key).expect("initialised").push_str(&ifdef);
        }
        let mut device_count = 0usize;
        let device_table_start = blocks["DEVICE_TABLE"].len();

        let mut sorted: Vec<&String> = cmdnames.iter().collect();
        sorted.sort();
        for name in sorted {
            let cmd = commands
                .get(name.as_str())
                .ok_or_else(|| GenerateError::UnknownCommand(name.clone()))?;
            let mut first_param_type = cmd.find_text("param[1]/type").unwrap_or("").to_string();
            if name == "vkGetInstanceProcAddr" {
                first_param_type = String::new();
            }
            if name == "vkGetDeviceProcAddr" {
                first_param_type = "VkInstance".to_string();
            }

            if is_descendant_type(&types, &first_param_type, "VkDevice")
                && !instance_commands.contains(name.as_str())
            {
                blocks.get_mut("LOAD_DEVICE").expect("initialised").push_str(&format!(
                    "\t{name} = (PFN_{name})load(context, \"{name}\");\n"
                ));
                blocks
                    .get_mut("DEVICE_TABLE")
                    .expect("initialised")
                    .push_str(&format!("\tPFN_{name} {name};\n"));
                blocks.get_mut("LOAD_DEVICE_TABLE").expect("initialised").push_str(&format!(
                    "\ttable->{name} = (PFN_{name})load(context, \"{name}\");\n"
                ));
                blocks
                    .get_mut("PROTOTYPES_H_DEVICE")
                    .expect("initialised")
                    .push_str(&format!("extern PFN_{name} {name};\n"));
                device_count += 1;
            } else if is_descendant_type(&types, &first_param_type, "VkInstance") {
                blocks.get_mut("LOAD_INSTANCE").expect("initialised").push_str(&format!(
                    "\t{name} = (PFN_{name})load(context, \"{name}\");\n"
                ));
                blocks
                    .get_mut("PROTOTYPES_H")
                    .expect("initialised")
                    .push_str(&format!("extern PFN_{name} {name};\n"));
            } else if !first_param_type.is_empty() {
                blocks.get_mut("LOAD_LOADER").expect("initialised").push_str(&format!(
                    "\t{name} = (PFN_{name})load(context, \"{name}\");\n"
                ));
                blocks
                    .get_mut("PROTOTYPES_H")
                    .expect("initialised")
                    .push_str(&format!("extern PFN_{name} {name};\n"));
            } else {
                blocks
                    .get_mut("PROTOTYPES_H")
                    .expect("initialised")
                    .push_str(&format!("extern PFN_{name} {name};\n"));
            }
            blocks
                .get_mut("PROTOTYPES_C")
                .expect("initialised")
                .push_str(&format!("PFN_{name} {name};\n"));
        }

        for key in BLOCK_KEYS {
            let block = blocks.get_mut(*key).expect("initialised");
            if block.ends_with(&ifdef) {
                // Nothing was emitted for this group; drop the guard.
                block.truncate(block.len() - ifdef.len());
            } else if *key == "DEVICE_TABLE" {
                // The disabled branch keeps the table layout stable with
                // padding slots named by the CRC of the enabled text.
                let hash = crc32(block[device_table_start..].as_bytes());
                if !padding_hashes.insert(hash) {
                    return Err(GenerateError::DuplicatePaddingHash(hash));
                }
                block.push_str("#else\n");
                block.push_str(&format!("\tPFN_vkVoidFunction padding_{hash:x}[{device_count}];\n"));
                block.push_str(&format!("#endif /* {group} */\n"));
            } else {
                block.push_str(&format!("#endif /* {group} */\n"));
            }
        }
    }

    Ok(blocks)
}

// ---------------------------------------------------------------------------
// Marker splicing (`patch_file`).
// ---------------------------------------------------------------------------

/// Which marker syntax a line carries, and the block key it names.
/// C markers look like `/* VOLK_GENERATE_KEY */`, shell/CMake markers
/// like `# VOLK_GENERATE_KEY`.
fn marker_key(line: &str) -> Option<String> {
    let stripped = line.trim();
    if let Some(rest) = stripped.strip_prefix("/* VOLK_GENERATE_") {
        // The script slices off the trailing " */" (3 chars).
        let key = rest.get(..rest.len().checked_sub(3)?)?;
        Some(key.to_string())
    } else if let Some(rest) = stripped.strip_prefix("# VOLK_GENERATE_") {
        Some(rest.to_string())
    } else {
        None
    }
}

/// Splice generated blocks between matching marker lines: the opening
/// marker is kept, the block inserted, the old content skipped, and the
/// closing marker kept. Pure equivalent of the script's `patch_file`.
pub fn patch_content(content: &str, blocks: &Blocks) -> GenerateResult<String> {
    let mut result: Vec<String> = Vec::new();
    let mut open_marker: Option<String> = None;
    for line in content.split_inclusive('\n') {
        match &open_marker {
            Some(marker) => {
                if line == marker {
                    result.push(line.to_string());
                    open_marker = None;
                }
            }
            None => {
                result.push(line.to_string());
                if let Some(key) = marker_key(line) {
                    let block = blocks
                        .get(&key)
                        .ok_or_else(|| GenerateError::UnknownBlock(key.clone()))?;
                    result.push(block.clone());
                    open_marker = Some(line.to_string());
                }
            }
        }
    }
    Ok(result.concat())
}

/// The script's `patch_file`: read, splice, write back with `\n`
/// newlines.
pub fn patch_file(path: &str, blocks: &Blocks) -> GenerateResult<()> {
    let content = std::fs::read_to_string(path).map_err(|e| GenerateError::Io(e.to_string()))?;
    let patched = patch_content(&content, blocks)?;
    std::fs::write(path, patched).map_err(|e| GenerateError::Io(e.to_string()))
}

/// The script's main flow for a local registry file: generate blocks,
/// patch the three target files in the working directory, and return
/// the header version it prints.
pub fn run(spec_path: &str) -> GenerateResult<String> {
    let spec = parse_xml_file(spec_path)?;
    let blocks = generate_blocks_from(&spec)?;
    patch_file("volk.h", &blocks)?;
    patch_file("volk.c", &blocks)?;
    patch_file("CMakeLists.txt", &blocks)?;
    Ok(blocks["VERSION"].trim().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    const MINI_SPEC: &str = r#"<?xml version="1.0"?>
<registry>
  <types>
    <type name="VK_HEADER_VERSION"><name>VK_HEADER_VERSION</name> 326</type>
    <type><name>VkInstance</name></type>
    <type><name>VkPhysicalDevice</name></type>
    <type parent="VkPhysicalDevice"><name>VkDevice</name></type>
    <type parent="VkDevice"><name>VkQueue</name></type>
    <type><name>VkResult</name></type>
  </types>
  <commands>
    <command><proto><type>VkResult</type><name>vkCreateInstance</name></proto>
      <param><type>VkInstanceCreateInfo</type><name>pCreateInfo</name></param></command>
    <command><proto><type>PFN_vkVoidFunction</type><name>vkGetInstanceProcAddr</name></proto>
      <param><type>VkInstance</type><name>instance</name></param></command>
    <command><proto><type>void</type><name>vkQueueSubmit</name></proto>
      <param><type>VkQueue</type><name>queue</name></param></command>
    <command><proto><type>void</type><name>vkDestroyInstance</name></proto>
      <param><type>VkInstance</type><name>instance</name></param></command>
  </commands>
  <feature api="vulkan" name="VK_VERSION_1_0">
    <require>
      <command name="vkCreateInstance"/>
      <command name="vkGetInstanceProcAddr"/>
      <command name="vkQueueSubmit"/>
      <command name="vkDestroyInstance"/>
    </require>
  </feature>
  <extensions>
    <extension name="VK_EXT_debug_utils" type="instance" supported="vulkan">
      <require depends="VK_VERSION_1_0+VK_KHR_surface,VK_EXT_headless">
        <command name="vkDestroyInstance"/>
      </require>
    </extension>
  </extensions>
</registry>"#;

    #[test]
    fn helpers_match_script() {
        assert_eq!(defined("VK_VERSION_1_0"), "defined(VK_VERSION_1_0)");
        assert_eq!(
            cdepends("A+B,C"),
            "defined(A) && defined(B) || defined(C)"
        );
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
    }

    #[test]
    fn descendant_walks_parents() {
        let mut types: TypeParents<'_> = HashMap::new();
        types.insert("VkQueue", Some("VkDevice"));
        types.insert("VkDevice", Some("VkPhysicalDevice"));
        assert!(is_descendant_type(&types, "VkQueue", "VkDevice"));
        assert!(is_descendant_type(&types, "VkDevice", "VkDevice"));
        assert!(!is_descendant_type(&types, "VkDevice", "VkQueue"));
        assert!(!is_descendant_type(&types, "VkMissing", "VkDevice"));
    }

    #[test]
    fn blocks_classify_commands() {
        let blocks = generate_blocks(MINI_SPEC).expect("mini spec");
        assert_eq!(blocks["VERSION"], "326\n");
        assert_eq!(blocks["VERSION_DEFINE"], "#define VOLK_HEADER_VERSION 326\n");
        // Loader-level: first parameter is not instance/device derived.
        assert!(blocks["LOAD_LOADER"].contains("vkCreateInstance"));
        // Instance-level.
        assert!(blocks["LOAD_INSTANCE"].contains("vkDestroyInstance"));
        // Device-level (via VkQueue -> VkDevice), also in the table with
        // a padding branch; the extension re-reference merges into a
        // disjunctive guard instead of duplicating the command.
        assert!(blocks["DEVICE_TABLE"].contains("PFN_vkQueueSubmit vkQueueSubmit;"));
        assert!(blocks["DEVICE_TABLE"].contains("padding_"));
        // The duplicated instance command merged into a disjunctive guard.
        assert!(blocks["LOAD_INSTANCE"].contains("||"));
        assert_eq!(blocks["PROTOTYPES_C"].matches("vkQueueSubmit").count(), 2);
        // Proc-addr is declared but never loaded through a loader body.
        assert!(blocks["PROTOTYPES_H"].contains("extern PFN_vkGetInstanceProcAddr"));
        assert!(!blocks["LOAD_INSTANCE"].contains("vkGetInstanceProcAddr ="));
    }

    #[test]
    fn patch_splices_between_markers() {
        let mut blocks = Blocks::new();
        blocks.insert("VERSION_DEFINE".to_string(), "#define VOLK_HEADER_VERSION 326\n".to_string());
        blocks.insert("VERSION".to_string(), "326\n".to_string());
        let src = "/* VOLK_GENERATE_VERSION_DEFINE */\nold\n/* VOLK_GENERATE_VERSION_DEFINE */\n# VOLK_GENERATE_VERSION\nold\n# VOLK_GENERATE_VERSION\n";
        let out = patch_content(src, &blocks).expect("patch");
        assert!(out.contains("#define VOLK_HEADER_VERSION 326\n/* VOLK_GENERATE_VERSION_DEFINE */"));
        assert!(out.contains("# VOLK_GENERATE_VERSION\n326\n# VOLK_GENERATE_VERSION\n"));
        assert!(!out.contains("old"));
    }
}
