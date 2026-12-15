//! Rust equivalent of upstream Blender script `scripts/startup/bl_ui/space_toolsystem_common.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order), comparisons and call sequences are preserved as data
//! over local stand-in types; no Blender host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_ui/space_toolsystem_common.py";
pub const ORIGINAL_LINES: u32 = 1268;
pub const STATUS: &str = "written-partial: tool registry/flatten/lookup/cycle/keymap logic implemented over stand-ins and draw bodies captured as layout data; bpy keymap creation, tool.setup, cursor draw handles and icon file loading are plans/callbacks, not host calls";

/// One node of a draw/layout tree, in source order. `args` keeps the full
/// argument list of the layout call as written in the source expression.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LayoutNode {
    pub kind: &'static str,
    pub receiver: &'static str,
    pub target: &'static str,
    pub text: &'static str,
    pub icon: &'static str,
    pub args: &'static str,
}

/// A declared RNA-style property with its declaration expression.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PropertyDef {
    pub name: &'static str,
    pub kind: &'static str,
    pub args: &'static str,
}

/// A function or method: signature, ordered call sequence, layout tree,
/// comparisons, assignments, returns, control-flow constructs, nested
/// function names and every distinct string literal it mentions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MethodDef {
    pub owner: &'static str,
    pub name: &'static str,
    pub args: &'static [&'static str],
    pub decorators: &'static [&'static str],
    pub calls: &'static [&'static str],
    pub layout: &'static [LayoutNode],
    pub checks: &'static [(&'static str, &'static str)],
    pub assignments: &'static [(&'static str, &'static str)],
    pub returns: &'static [&'static str],
    pub control_flow: &'static [&'static str],
    pub nested: &'static [&'static str],
    pub strings: &'static [&'static str],
}

/// Registration record for one declared class. The `bl_*` fields are the
/// effective values after in-file base classes are taken into account;
/// `attrs` keeps the class's own assignments verbatim as expressions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClassDef {
    pub name: &'static str,
    pub bases: &'static [&'static str],
    pub bl_idname: &'static str,
    pub bl_label: &'static str,
    pub bl_space_type: &'static str,
    pub bl_region_type: &'static str,
    pub bl_context: &'static str,
    pub bl_category: &'static str,
    pub bl_parent_id: &'static str,
    pub bl_description: &'static str,
    pub bl_translation_context: &'static str,
    pub bl_options: &'static [&'static str],
    pub attrs: &'static [(&'static str, &'static str)],
    pub properties: &'static [PropertyDef],
    pub nested_classes: &'static [&'static str],
    pub methods: &'static [MethodDef],
}

pub fn class_by_name(name: &str) -> Option<&'static ClassDef> {
    CLASSES.iter().find(|c| c.name == name)
}

/// Panels and menus are usually addressed by class name, which doubles as
/// the idname when no explicit `bl_idname` is declared.
pub fn class_by_idname(idname: &str) -> Option<&'static ClassDef> {
    CLASSES.iter().find(|c| {
        c.name == idname || (!c.bl_idname.is_empty() && c.bl_idname == idname)
    })
}

pub fn classes_in_space(space_type: &str) -> Vec<&'static ClassDef> {
    CLASSES.iter().filter(|c| c.bl_space_type == space_type).collect()
}

pub fn classes_with_base(base: &str) -> Vec<&'static ClassDef> {
    CLASSES.iter().filter(|c| c.bases.contains(&base)).collect()
}

pub fn child_panels(parent_id: &str) -> Vec<&'static ClassDef> {
    CLASSES.iter().filter(|c| c.bl_parent_id == parent_id).collect()
}

pub fn method_of<'a>(class: &'a ClassDef, name: &str) -> Option<&'a MethodDef> {
    class.methods.iter().find(|m| m.name == name)
}

pub fn function_by_name(name: &str) -> Option<&'static MethodDef> {
    FUNCTIONS.iter().find(|m| m.name == name)
}

/// Every operator idname referenced from any layout tree, in source order.
pub fn layout_operator_targets() -> Vec<&'static str> {
    let mut out = Vec::new();
    for method in CLASSES.iter().flat_map(|c| c.methods.iter()).chain(FUNCTIONS.iter()) {
        for node in method.layout {
            if node.kind.starts_with("operator") && !node.target.is_empty() {
                out.push(node.target);
            }
        }
    }
    out
}

pub fn layout_node_count() -> usize {
    CLASSES.iter().flat_map(|c| c.methods.iter()).map(|m| m.layout.len()).sum::<usize>()
        + FUNCTIONS.iter().map(|m| m.layout.len()).sum::<usize>()
}

pub fn is_registered(name: &str) -> bool {
    REGISTERED_CLASSES.contains(&name)
}


use std::collections::HashMap;

/// Prefix of key-map names shared between spaces.
pub const KEYMAP_PREFIX_GENERIC: &str = "Generic Tool:";

/// Field names of the tool definition record, in declaration order.
pub const TOOLDEF_FIELDS: &[&str] = &[
    "idname", "label", "description", "icon", "cursor", "widget_properties",
    "widget", "keymap", "brush_type", "data_block", "operator",
    "draw_settings", "draw_cursor", "options",
];

/// How a tool's key-map is specified before registration resolves it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeymapSpec<'a> {
    /// No key-map.
    None,
    /// Name of a key-map in the default key configuration.
    Name(&'a str),
    /// Empty tuple in the source: a name is generated from space, mode
    /// and tool label at registration time.
    Generated,
    /// Inline `(operator, properties, keymap-item args)` triples, kept as
    /// the source expression.
    Sequence(&'a str),
    /// A callback that populates a key-map, named here.
    Callback(&'a str),
}

/// The one-element container the source wraps key-maps in so registration
/// can swap a callback for the created key-map name in place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeymapContainer<'a> {
    None,
    /// Holds a name (declared, or written back by registration).
    Name(&'a str),
    /// Holds a callback / sequence that registration turns into a name.
    Pending(KeymapSpec<'a>),
}

impl<'a> KeymapContainer<'a> {
    /// Wrapping rule applied when a tool definition is built: no key-map
    /// stays empty, a tuple becomes a sequence callback, anything else is
    /// stored as-is in the container.
    pub fn wrap(spec: KeymapSpec<'a>) -> Self {
        match spec {
            KeymapSpec::None => KeymapContainer::None,
            KeymapSpec::Name(name) => KeymapContainer::Name(name),
            other => KeymapContainer::Pending(other),
        }
    }

    pub fn name(&self) -> Option<&'a str> {
        match self {
            KeymapContainer::Name(name) => Some(name),
            _ => None,
        }
    }

    pub fn is_callable(&self) -> bool {
        matches!(self, KeymapContainer::Pending(_))
    }
}

/// A tool definition. Optional text fields are `None` when unset;
/// `description_fn`, `draw_settings` and `draw_cursor` name callbacks
/// instead of carrying text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ToolDef<'a> {
    pub idname: &'a str,
    pub label: &'a str,
    pub description: Option<&'a str>,
    pub description_fn: Option<&'a str>,
    pub icon: Option<&'a str>,
    pub cursor: Option<&'a str>,
    pub widget_properties: Option<&'a str>,
    pub widget: Option<&'a str>,
    pub keymap: KeymapContainer<'a>,
    pub brush_type: Option<&'a str>,
    pub data_block: Option<&'a str>,
    pub operator: Option<&'a str>,
    pub draw_settings: Option<&'a str>,
    pub draw_cursor: Option<&'a str>,
    pub options: &'a [&'a str],
}

impl<'a> ToolDef<'a> {
    /// Build from the keyword dictionary form: every field except
    /// `idname`/`label` defaults to unset, and the key-map is wrapped.
    pub fn from_dict(kw: ToolDict<'a>) -> Self {
        ToolDef {
            idname: kw.idname,
            label: kw.label,
            description: kw.description,
            description_fn: kw.description_fn,
            icon: kw.icon,
            cursor: kw.cursor,
            widget_properties: kw.widget_properties,
            widget: kw.widget,
            keymap: KeymapContainer::wrap(kw.keymap),
            brush_type: kw.brush_type,
            data_block: kw.data_block,
            operator: kw.operator,
            draw_settings: kw.draw_settings,
            draw_cursor: kw.draw_cursor,
            options: kw.options,
        }
    }
}

/// Keyword arguments for [`ToolDef::from_dict`], with the same defaults.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ToolDict<'a> {
    pub idname: &'a str,
    pub label: &'a str,
    pub description: Option<&'a str>,
    pub description_fn: Option<&'a str>,
    pub icon: Option<&'a str>,
    pub cursor: Option<&'a str>,
    pub widget_properties: Option<&'a str>,
    pub widget: Option<&'a str>,
    pub keymap: KeymapSpec<'a>,
    pub brush_type: Option<&'a str>,
    pub data_block: Option<&'a str>,
    pub operator: Option<&'a str>,
    pub draw_settings: Option<&'a str>,
    pub draw_cursor: Option<&'a str>,
    pub options: &'a [&'a str],
}

impl<'a> ToolDict<'a> {
    pub fn new(idname: &'a str, label: &'a str) -> Self {
        ToolDict {
            idname,
            label,
            description: None,
            description_fn: None,
            icon: None,
            cursor: None,
            widget_properties: None,
            widget: None,
            keymap: KeymapSpec::None,
            brush_type: None,
            data_block: None,
            operator: None,
            draw_settings: None,
            draw_cursor: None,
            options: &[],
        }
    }
}

/// One entry of a toolbar sequence: a tool, a separator, a click-drag
/// group of tools, or a dynamic callable expanded from the context
/// (named here; expansion is supplied by the caller).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolItem<'a> {
    Tool(&'a ToolDef<'a>),
    Separator,
    Group(&'a [Option<&'a ToolDef<'a>>]),
    Dynamic(&'a str),
}

impl<'a> ToolItem<'a> {
    pub fn is_fn(&self) -> bool {
        matches!(self, ToolItem::Dynamic(_))
    }
}

/// Flatten a toolbar sequence. Separators and dynamic items become
/// `None`; note a top-level separator yields `None` twice, matching the
/// source generator, which falls through to iterating the separator
/// itself after yielding for it.
pub fn tools_flatten<'a>(tools: &[ToolItem<'a>]) -> Vec<Option<&'a ToolDef<'a>>> {
    let mut out = Vec::new();
    for item_parent in tools {
        if matches!(item_parent, ToolItem::Separator) {
            out.push(None);
        }
        match item_parent {
            ToolItem::Group(group) => {
                for item in *group {
                    out.push(*item);
                }
            }
            ToolItem::Tool(tool) => out.push(Some(tool)),
            ToolItem::Separator | ToolItem::Dynamic(_) => out.push(None),
        }
    }
    out
}

/// Flatten, keeping each tool's index inside its group (`-1` outside a
/// group, and for separators/dynamic items).
pub fn tools_flatten_with_tool_index<'a>(
    tools: &[ToolItem<'a>],
) -> Vec<(Option<&'a ToolDef<'a>>, i64)> {
    let mut out = Vec::new();
    for item_parent in tools {
        if matches!(item_parent, ToolItem::Separator) {
            out.push((None, -1));
        }
        match item_parent {
            ToolItem::Group(group) => {
                let mut i: i64 = 0;
                for item in *group {
                    match item {
                        Some(tool) => {
                            out.push((Some(tool), i));
                            i += 1;
                        }
                        None => out.push((None, -1)),
                    }
                }
            }
            ToolItem::Tool(tool) => out.push((Some(tool), 0)),
            ToolItem::Separator | ToolItem::Dynamic(_) => out.push((None, -1)),
        }
    }
    out
}

/// Flatten while expanding dynamic items through `expand`. Indices are
/// not aligned with the other flatten functions.
pub fn tools_flatten_with_dynamic<'a, F>(
    tools: &[ToolItem<'a>],
    expand: &F,
) -> Vec<Option<&'a ToolDef<'a>>>
where
    F: Fn(&'a str) -> Vec<ToolItem<'a>>,
{
    let mut out = Vec::new();
    for item_parent in tools {
        if matches!(item_parent, ToolItem::Separator) {
            out.push(None);
        }
        match item_parent {
            ToolItem::Group(group) => {
                for item in *group {
                    out.push(*item);
                }
            }
            ToolItem::Tool(tool) => out.push(Some(tool)),
            ToolItem::Separator => out.push(None),
            ToolItem::Dynamic(name) => {
                out.extend(tools_flatten_with_dynamic(&expand(name), expand));
            }
        }
    }
    out
}

/// State a toolbar panel class carries: its tools for the current
/// context, the last-used index per tool group, and its fallback tool.
#[derive(Debug, Clone)]
pub struct ToolRegistry<'a> {
    pub bl_space_type: &'a str,
    pub keymap_prefix: &'a str,
    pub tool_fallback_id: &'a str,
    pub tools: Vec<ToolItem<'a>>,
    pub group_active: HashMap<String, usize>,
    pub has_keymap_data: bool,
}

impl<'a> ToolRegistry<'a> {
    pub fn new(
        bl_space_type: &'a str,
        keymap_prefix: &'a str,
        tool_fallback_id: &'a str,
        tools: Vec<ToolItem<'a>>,
    ) -> Self {
        ToolRegistry {
            bl_space_type,
            keymap_prefix,
            tool_fallback_id,
            tools,
            group_active: HashMap::new(),
            has_keymap_data: false,
        }
    }

    pub fn tool_get_active(&self, active_id: Option<&str>) -> Option<&'a ToolDef<'a>> {
        let active_id = active_id?;
        tools_flatten(&self.tools)
            .into_iter()
            .flatten()
            .find(|item| item.idname == active_id)
    }

    /// Tool and its group index (`-1` when not in a group).
    pub fn tool_get_by_id(&self, idname: &str) -> (Option<&'a ToolDef<'a>>, i64) {
        for (item, index) in tools_flatten_with_tool_index(&self.tools) {
            if let Some(item) = item {
                if item.idname == idname {
                    // Note: a lone tool reports index 0 here (the flatten
                    // helper counts it as the first of a one-item run),
                    // despite the source docstring promising -1.
                    return (Some(item), index);
                }
            }
        }
        (None, -1)
    }


    /// When `idname` names a group (its first tool), return the group's
    /// currently selected tool and index; a lone tool returns itself, -1.
    pub fn tool_get_by_id_active(&self, idname: &str) -> (Option<&'a ToolDef<'a>>, i64) {
        let (item, index, _group) = self.tool_get_by_id_active_with_group(idname);
        (item, index)
    }

    pub fn tool_get_by_id_active_with_group(
        &self,
        idname: &str,
    ) -> (Option<&'a ToolDef<'a>>, i64, Option<&'a [Option<&'a ToolDef<'a>>]>) {
        for item in &self.tools {
            match item {
                ToolItem::Group(group) => {
                    if let Some(Some(first)) = group.first() {
                        if first.idname == idname {
                            let index = self.tool_group_active_get_from_item(group);
                            return (group[index], index as i64, Some(group));
                        }
                    }
                }
                ToolItem::Tool(tool) => {
                    if tool.idname == idname {
                        return (Some(tool), -1, None);
                    }
                }
                _ => {}
            }
        }
        (None, -1, None)
    }

    /// The group containing `idname`; with `coerce`, a lone tool is
    /// returned as a one-tool group.
    pub fn tool_get_group_by_id(
        &self,
        idname: &str,
        coerce: bool,
    ) -> Option<Vec<Option<&'a ToolDef<'a>>>> {
        for item in &self.tools {
            match item {
                ToolItem::Group(group) => {
                    if group.iter().flatten().any(|sub| sub.idname == idname) {
                        return Some(group.to_vec());
                    }
                }
                ToolItem::Tool(tool) => {
                    if tool.idname == idname {
                        return if coerce { Some(vec![Some(tool)]) } else { None };
                    }
                }
                _ => {}
            }
        }
        None
    }

    /// Tool by position in the flattened sequence, counting only tools.
    pub fn tool_get_by_flat_index(&self, tool_index: usize) -> (Option<&'a ToolDef<'a>>, i64) {
        let mut i = 0usize;
        for (item, index) in tools_flatten_with_tool_index(&self.tools) {
            if let Some(item) = item {
                if i == tool_index {
                    return (Some(item), index);
                }
                i += 1;
            }
        }
        (None, -1)
    }

    /// Tool by position in the unexpanded sequence (separators skipped),
    /// resolving groups to their selected tool.
    pub fn tool_get_active_by_index(&self, tool_index: usize) -> (Option<&'a ToolDef<'a>>, i64) {
        let mut i = 0usize;
        for item in &self.tools {
            match item {
                ToolItem::Separator => continue,
                ToolItem::Group(group) => {
                    if i == tool_index {
                        let index = self.tool_group_active_get_from_item(group);
                        return (group[index], index as i64);
                    }
                    i += 1;
                }
                ToolItem::Tool(tool) => {
                    if i == tool_index {
                        return (Some(tool), -1);
                    }
                    i += 1;
                }
                ToolItem::Dynamic(_) => {
                    i += 1;
                }
            }
        }
        (None, -1)
    }

    /// Selected index of a group, clamped back to 0 when a dynamic group
    /// shrank under the stored index.
    pub fn tool_group_active_get_from_item(
        &self,
        group: &[Option<&'a ToolDef<'a>>],
    ) -> usize {
        let first_id = group.first().copied().flatten().map(|t| t.idname).unwrap_or("");
        let index = self.group_active.get(first_id).copied().unwrap_or(0);
        if index >= group.len() {
            0
        } else {
            index
        }
    }

    pub fn tool_group_active_set_by_id(
        &mut self,
        idname_group: &str,
        idname: &str,
    ) -> bool {
        if let Some(group) = self.tool_get_group_by_id(idname_group, true) {
            for (i, item) in group.iter().enumerate() {
                if let Some(item) = item {
                    if item.idname == idname {
                        let first_id = group[0].map(|t| t.idname).unwrap_or("");
                        self.group_active.insert(first_id.to_owned(), i);
                        return true;
                    }
                }
            }
        }
        false
    }

    /// Generated key-map name for a tool in a context description.
    pub fn km_idname(&self, context_descr: &str, label: &str) -> String {
        format!("{} {}, {}", self.keymap_prefix, context_descr, label)
    }

    /// Context description used in generated key-map names.
    pub fn context_descr(context_mode: Option<&str>) -> String {
        match context_mode {
            None => "All".to_owned(),
            Some(mode) => mode
                .replace('_', " ")
                .split(' ')
                .map(|word| {
                    let mut chars = word.chars();
                    match chars.next() {
                        Some(first) => {
                            first.to_uppercase().collect::<String>()
                                + &chars.as_str().to_lowercase()
                        }
                        None => String::new(),
                    }
                })
                .collect::<Vec<_>>()
                .join(" "),
        }
    }

    /// Key-maps registration must create: `(keymap name, context
    /// description, tool label)` for every tool whose key-map is still a
    /// callback/sequence, across all modes.
    pub fn keymap_registrations(
        &self,
        modes: &[(Option<&str>, Vec<ToolItem<'a>>)],
    ) -> Vec<(String, String, &'a str)> {
        let mut out = Vec::new();
        for (mode, tools) in modes {
            let descr = Self::context_descr(*mode);
            for item in tools_flatten_with_dynamic(tools, &|_| Vec::new()) {
                if let Some(item) = item {
                    if item.keymap.is_callable() {
                        out.push((self.km_idname(&descr, item.label), descr.clone(), item.label));
                    }
                }
            }
        }
        out
    }

    /// Entries for the key-config hierarchy: `(name, space, region,
    /// children)`, de-duplicated, skipping shared generic key-maps and
    /// adding a fallback entry for named key-maps.
    pub fn keymap_ui_hierarchy(
        &self,
        tools: &[ToolItem<'a>],
    ) -> Vec<(String, &'a str, &'static str)> {
        let mut visited: Vec<String> = Vec::new();
        let mut out = Vec::new();
        for item in tools_flatten(tools).into_iter().flatten() {
            let Some(km_name) = item.keymap.name() else {
                continue;
            };
            if visited.iter().any(|v| v == km_name) {
                continue;
            }
            visited.push(km_name.to_owned());
            if km_name.starts_with(KEYMAP_PREFIX_GENERIC) {
                continue;
            }
            out.push((km_name.to_owned(), self.bl_space_type, "WINDOW"));
            out.push((format!("{km_name} (fallback)"), self.bl_space_type, "WINDOW"));
        }
        out
    }

    /// Decision behind activating a tool by id, possibly cycling within
    /// its group when the already-active tool is activated again.
    /// Returns the tool to activate and its group index.
    pub fn activate_by_id_or_cycle_plan(
        &self,
        idname: &str,
        active_id: Option<&str>,
        active_index: i64,
        offset: i64,
    ) -> Option<(&'a ToolDef<'a>, i64)> {
        let (item, _index) = self.tool_get_by_id(idname);
        item?;
        let mut id_current = "";
        let mut found_group: Option<&'a [Option<&'a ToolDef<'a>>]> = None;
        for entry in &self.tools {
            if let ToolItem::Group(group) = entry {
                if group.iter().flatten().any(|sub| sub.idname == idname) {
                    let index_current = self.tool_group_active_get_from_item(group);
                    if let Some(Some(current)) = group.get(index_current) {
                        id_current = current.idname;
                        found_group = Some(group);
                    }
                    break;
                }
            }
        }
        if id_current.is_empty() {
            let (item, index) = self.tool_get_by_id(idname);
            return item.map(|item| (item, index));
        }
        if active_id != Some(id_current) {
            let (item, index) = self.tool_get_by_id(id_current);
            return item.map(|item| (item, index));
        }
        let group = found_group?;
        let len = group.len() as i64;
        let index_found = (active_index + offset).rem_euclid(len);
        group[index_found as usize].map(|item| (item, index_found))
    }
}

/// Arguments the host tool setup call receives for an activation,
/// with the source defaults applied.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolSetup<'a> {
    pub idname: &'a str,
    pub keymap: &'a str,
    pub cursor: &'a str,
    pub options: &'a [&'a str],
    pub gizmo_group: &'a str,
    pub brush_type: &'a str,
    pub data_block: &'a str,
    pub operator: &'a str,
    pub index: i64,
    pub idname_fallback: &'a str,
    pub keymap_fallback: String,
}

pub fn tool_setup_plan<'a>(
    item: &ToolDef<'a>,
    index: i64,
    item_fallback: Option<&ToolDef<'a>>,
) -> ToolSetup<'a> {
    let keymap_fallback = match item_fallback.and_then(|f| f.keymap.name()) {
        Some(name) if !name.is_empty() => format!("{name} (fallback)"),
        _ => String::new(),
    };
    ToolSetup {
        idname: item.idname,
        keymap: item.keymap.name().unwrap_or(""),
        cursor: item.cursor.unwrap_or("DEFAULT"),
        options: item.options,
        gizmo_group: item.widget.unwrap_or(""),
        brush_type: item.brush_type.unwrap_or("ANY"),
        data_block: item.data_block.unwrap_or(""),
        operator: item.operator.unwrap_or(""),
        index,
        idname_fallback: item_fallback.map(|f| f.idname).unwrap_or(""),
        keymap_fallback,
    }
}

/// Where a tooltip description comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Description<'a> {
    /// The tool's own text.
    Text(&'a str),
    /// A callback computing the text from context, item and key-map.
    Callback(&'a str),
    /// The named operator's description.
    Operator(&'a str),
    /// No description available (also the result for an unknown tool
    /// when the caller maps the source's `False` here).
    Empty,
}

pub fn description_plan<'a>(
    item: Option<&ToolDef<'a>>,
    use_operator: bool,
    first_active_keymap_operator: Option<&'a str>,
) -> Description<'a> {
    let Some(item) = item else {
        return Description::Empty;
    };
    if let Some(name) = item.description_fn {
        return Description::Callback(name);
    }
    if let Some(text) = item.description {
        return Description::Text(text);
    }
    if use_operator {
        let operator = item.operator.or(first_active_keymap_operator);
        if let Some(operator) = operator {
            return Description::Operator(operator);
        }
    }
    Description::Empty
}

/// `(space_type, mode)` key identifying a workspace tool slot.
pub fn tool_key_from_context<'a>(
    space_type: Option<&'a str>,
    context_mode: Option<&'a str>,
    space_mode: Option<&'a str>,
    view_type: Option<&'a str>,
) -> (Option<&'a str>, Option<&'a str>) {
    match space_type {
        Some("VIEW_3D") => (space_type, context_mode),
        Some("IMAGE_EDITOR") => (space_type, space_mode),
        Some("NODE_EDITOR") => (space_type, None),
        Some("SEQUENCE_EDITOR") => (space_type, view_type),
        _ => (None, None),
    }
}

/// Which workspace-tool accessor a space type uses, and which mode
/// value feeds it when no explicit mode is given.
pub fn tool_accessor(space_type: &str) -> Option<(&'static str, &'static str)> {
    match space_type {
        "VIEW_3D" | "PROPERTIES" => Some(("from_space_view3d_mode", "context.mode")),
        "IMAGE_EDITOR" => Some(("from_space_image_mode", "space_data.mode or VIEW")),
        "NODE_EDITOR" => Some(("from_space_node", "none")),
        "SEQUENCE_EDITOR" => Some(("from_space_sequencer", "space_data.view_type")),
        _ => None,
    }
}

/// Toolbar layout choice from the region width scale:
/// `(column_count, show_text)`.
pub fn layout_mode(width_scale: f64) -> (usize, bool) {
    if width_scale > 120.0 {
        (1, true)
    } else if width_scale > 80.0 {
        (2, false)
    } else {
        (1, false)
    }
}

/// Icon handle cache with the source fallback chain: a missing or
/// corrupt icon falls back to the `none` icon, and `none` itself
/// falls back to handle 0. `load` returns `None` on failure.
#[derive(Debug, Default)]
pub struct IconCache {
    cache: HashMap<String, i64>,
}

impl IconCache {
    pub fn new() -> Self {
        IconCache { cache: HashMap::new() }
    }

    pub fn icon_value<F>(&mut self, icon_name: Option<&str>, load: &F) -> i64
    where
        F: Fn(&str) -> Option<i64>,
    {
        let Some(icon_name) = icon_name else {
            return 0;
        };
        if let Some(value) = self.cache.get(icon_name) {
            return *value;
        }
        let value = match load(icon_name) {
            Some(value) => value,
            None => {
                if icon_name != "none" {
                    self.icon_value(Some("none"), load)
                } else {
                    0
                }
            }
        };
        self.cache.insert(icon_name.to_owned(), value);
        value
    }

    /// Handles to release when the module reloads (non-zero, unique).
    pub fn release_handles(&self) -> Vec<i64> {
        let mut out: Vec<i64> = Vec::new();
        for value in self.cache.values() {
            if *value != 0 && !out.contains(value) {
                out.push(*value);
            }
        }
        out
    }
}

pub const IMPORTS: &[&str] = &[
    "bpy", "bpy.types: Menu",
    "bpy.app.translations: pgettext_iface as iface_, pgettext_tip as tip_, contexts as i18n_contexts",
    "collections: namedtuple",
];
pub const MODULE_ATTRS: &[(&str, &str)] = &[
    ("__all__", "('ToolDef', 'ToolSelectPanelHelper', 'activate_by_id', 'activate_by_id_or_cycle', 'description_from_id', 'keymap_from_id')"),
    ("_icon_cache", "{}"),
    ("_KEYMAP_PREFIX_GENERIC", "'Generic Tool:'"),
    ("ToolDef", "namedtuple('ToolDef', ('idname', 'label', 'description', 'icon', 'cursor', 'widget_properties', 'widget', 'keymap', 'brush_type', 'data_block', 'operator', 'draw_settings', 'draw_cursor', 'options'))"),
    ("from_fn.with_args", "with_args"),
    ("ToolDef.from_dict", "from_dict"),
    ("ToolDef.from_fn", "from_fn"),
    ("_activate_by_item._cursor_draw_handle", "{}"),
];
pub const REGISTERED_CLASSES: &[&str] = &["WM_MT_toolsystem_submenu"];

pub const CLASSES: &[ClassDef] = &[
    ClassDef {
        name: "ToolActivePanelHelper", bases: &[],
        bl_idname: "",
        bl_label: "Active Tool",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[("bl_label", "'Active Tool'")],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "ToolActivePanelHelper", name: "draw",
                args: &["self", "context"],
                decorators: &[],
                calls: &[
                    "ToolSelectPanelHelper.draw_active_tool_header", "layout.column",
                    "ToolSelectPanelHelper._tool_key_from_context",
                ],
                layout: &[
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"),
                    ("layout.use_property_split", "True"),
                    ("layout.use_property_decorate", "False"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[],
            },
        ],
    },
    ClassDef {
        name: "ToolSelectPanelHelper", bases: &[],
        bl_idname: "",
        bl_label: "",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "ToolSelectPanelHelper", name: "tools_all",
                args: &["cls"],
                decorators: &["classmethod"],
                calls: &["Exception", "'Sub-class {!r} must implement this method!'.format"],
                layout: &[],
                checks: &[],
                assignments: &[],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "\n        Return all tools for this toolbar, this must include all available tools ignoring the current context.\n        The value is must be a sequence of (mode, tool_list) pairs, where mode may be object-mode edit-mode etc.\n        The mode may be None for tool-bars that don't make use of sub-modes.\n        ",
                    "Sub-class {!r} must implement this method!",
                ],
            },
            MethodDef {
                owner: "ToolSelectPanelHelper", name: "tools_from_context",
                args: &["cls", "context", "mode=None"],
                decorators: &["classmethod"],
                calls: &["Exception", "'Sub-class {!r} must implement this method!'.format"],
                layout: &[],
                checks: &[],
                assignments: &[],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "\n        Return all tools for the current context,\n        this result is used at run-time and may filter out tools to display.\n        ",
                    "Sub-class {!r} must implement this method!",
                ],
            },
            MethodDef {
                owner: "ToolSelectPanelHelper", name: "_tool_class_from_space_type",
                args: &["space_type"],
                decorators: &["staticmethod"],
                calls: &["next", "ToolSelectPanelHelper.__subclasses__"],
                layout: &[],
                checks: &[("cls.bl_space_type", "Eq space_type")],
                assignments: &[],
                returns: &[
                    "next((cls for cls in ToolSelectPanelHelper.__subclasses__() if cls.bl_space_type == space_type), None)",
                ],
                control_flow: &["GeneratorExp"],
                nested: &[],
                strings: &[],
            },
            MethodDef {
                owner: "ToolSelectPanelHelper", name: "_icon_value_from_icon_handle",
                args: &["icon_name"],
                decorators: &["staticmethod"],
                calls: &[
                    "type", "_icon_cache.get", "bpy.utils.system_resource", "os.path.join",
                    "bpy.app.icons.new_triangles_from_file", "os.path.exists", "print", "print",
                    "ToolSelectPanelHelper._icon_value_from_icon_handle",
                ],
                layout: &[],
                checks: &[
                    ("icon_name", "IsNot None"),
                    ("type(icon_name)", "Is str"),
                    ("icon_value", "Is None"),
                    ("icon_name", "NotEq 'none'"),
                ],
                assignments: &[
                    ("icon_value", "_icon_cache.get(icon_name)"),
                    ("dirname", "bpy.utils.system_resource('DATAFILES', path='icons')"),
                    ("filepath", "os.path.join(dirname, icon_name + '.dat')"),
                    ("icon_value", "bpy.app.icons.new_triangles_from_file(filepath)"),
                    ("icon_value", "ToolSelectPanelHelper._icon_value_from_icon_handle('none')"),
                    ("icon_value", "0"),
                    ("_icon_cache[icon_name]", "icon_value"),
                ],
                returns: &["icon_value", "0"],
                control_flow: &["If", "Try"],
                nested: &[],
                strings: &["DATAFILES", "icons", ".dat", "Missing icons:", "Corrupt icon:", "none"],
            },
            MethodDef {
                owner: "ToolSelectPanelHelper", name: "_tools_flatten",
                args: &["tools"],
                decorators: &["staticmethod"],
                calls: &["type", "_item_is_fn"],
                layout: &[],
                checks: &[
                    ("item_parent", "Is None"),
                    ("type(item_parent)", "Is tuple"),
                    ("item", "Is None"),
                ],
                assignments: &[],
                returns: &[],
                control_flow: &["For", "If", "Yield", "IfExp", "BoolOp"],
                nested: &[],
                strings: &[],
            },
            MethodDef {
                owner: "ToolSelectPanelHelper", name: "_tools_flatten_with_tool_index",
                args: &["tools"],
                decorators: &["staticmethod"],
                calls: &["type", "_item_is_fn"],
                layout: &[],
                checks: &[
                    ("item_parent", "Is None"),
                    ("type(item_parent)", "Is tuple"),
                    ("item", "Is None"),
                ],
                assignments: &[
                    ("i", "0"),
                    ("i Add=", "1"),
                ],
                returns: &[],
                control_flow: &["For", "If", "Yield", "IfExp", "BoolOp"],
                nested: &[],
                strings: &[],
            },
            MethodDef {
                owner: "ToolSelectPanelHelper", name: "_tools_flatten_with_dynamic",
                args: &["tools", "context"],
                decorators: &["staticmethod"],
                calls: &["type", "_item_is_fn", "ToolSelectPanelHelper._tools_flatten_with_dynamic", "item"],
                layout: &[],
                checks: &[
                    ("item_parent", "Is None"),
                    ("type(item_parent)", "Is tuple"),
                    ("item", "Is None"),
                ],
                assignments: &[],
                returns: &[],
                control_flow: &["For", "If", "Yield", "IfExp", "YieldFrom"],
                nested: &[],
                strings: &[
                    "\n        Expands dynamic items, indices aren't aligned with other flatten functions.\n        The context may be None, use as signal to return all items.\n        ",
                ],
            },
            MethodDef {
                owner: "ToolSelectPanelHelper", name: "_tool_get_active",
                args: &["cls", "context", "space_type", "mode", "with_icon=False"],
                decorators: &["classmethod"],
                calls: &[
                    "ToolSelectPanelHelper._tool_active_from_context", "getattr", "ToolSelectPanelHelper._tools_flatten",
                    "cls.tools_from_context", "ToolSelectPanelHelper._icon_value_from_icon_handle",
                ],
                layout: &[],
                checks: &[
                    ("item", "IsNot None"),
                    ("item.idname", "Eq tool_active_id"),
                ],
                assignments: &[
                    ("tool_active", "ToolSelectPanelHelper._tool_active_from_context(context, space_type, mode)"),
                    ("tool_active_id", "getattr(tool_active, 'idname', None)"),
                    ("icon_value", "ToolSelectPanelHelper._icon_value_from_icon_handle(item.icon)"),
                    ("icon_value", "0"),
                ],
                returns: &["(item, tool_active, icon_value)", "(None, None, 0)"],
                control_flow: &["For", "If"],
                nested: &[],
                strings: &["\n        Return the active Python tool definition and icon name.\n        ", "idname"],
            },
            MethodDef {
                owner: "ToolSelectPanelHelper", name: "_tool_get_by_id",
                args: &["cls", "context", "idname"],
                decorators: &["classmethod"],
                calls: &["ToolSelectPanelHelper._tools_flatten_with_tool_index", "cls.tools_from_context"],
                layout: &[],
                checks: &[
                    ("item", "IsNot None"),
                    ("item.idname", "Eq idname"),
                ],
                assignments: &[],
                returns: &["(item, index)", "(None, -1)"],
                control_flow: &["For", "If"],
                nested: &[],
                strings: &[
                    "\n        Return the active Python tool definition and index (if in sub-group, else -1).\n        ",
                ],
            },
            MethodDef {
                owner: "ToolSelectPanelHelper", name: "_tool_get_by_id_active",
                args: &["cls", "context", "idname"],
                decorators: &["classmethod"],
                calls: &["cls.tools_from_context", "type", "cls._tool_group_active_get_from_item"],
                layout: &[],
                checks: &[
                    ("item", "IsNot None"),
                    ("type(item)", "Is tuple"),
                    ("item[0].idname", "Eq idname"),
                    ("item.idname", "Eq idname"),
                ],
                assignments: &[("index", "cls._tool_group_active_get_from_item(item)")],
                returns: &["(item[index], index)", "(item, -1)", "(None, -1)"],
                control_flow: &["For", "If"],
                nested: &[],
                strings: &[
                    "\n        Return the active Python tool definition and index (if in sub-group, else -1).\n        ",
                ],
            },
            MethodDef {
                owner: "ToolSelectPanelHelper", name: "_tool_get_by_id_active_with_group",
                args: &["cls", "context", "idname"],
                decorators: &["classmethod"],
                calls: &["cls.tools_from_context", "type", "cls._tool_group_active_get_from_item"],
                layout: &[],
                checks: &[
                    ("item", "IsNot None"),
                    ("type(item)", "Is tuple"),
                    ("item[0].idname", "Eq idname"),
                    ("item.idname", "Eq idname"),
                ],
                assignments: &[("index", "cls._tool_group_active_get_from_item(item)")],
                returns: &["(item[index], index, item)", "(item, -1, None)", "(None, -1, None)"],
                control_flow: &["For", "If"],
                nested: &[],
                strings: &[
                    "\n        Return the active Python tool definition and index (if in sub-group, else -1).\n        ",
                ],
            },
            MethodDef {
                owner: "ToolSelectPanelHelper", name: "_tool_get_group_by_id",
                args: &["cls", "context", "idname", "coerce=False"],
                decorators: &["classmethod"],
                calls: &["cls.tools_from_context", "type"],
                layout: &[],
                checks: &[
                    ("item", "IsNot None"),
                    ("type(item)", "Is tuple"),
                    ("subitem.idname", "Eq idname"),
                    ("item.idname", "Eq idname"),
                ],
                assignments: &[],
                returns: &["item", "(item,)", "None", "None"],
                control_flow: &["For", "If"],
                nested: &[],
                strings: &["\n        Return the group which contains idname, or None.\n        "],
            },
            MethodDef {
                owner: "ToolSelectPanelHelper", name: "_tool_get_by_flat_index",
                args: &["cls", "context", "tool_index"],
                decorators: &["classmethod"],
                calls: &["ToolSelectPanelHelper._tools_flatten_with_tool_index", "cls.tools_from_context"],
                layout: &[],
                checks: &[
                    ("item", "IsNot None"),
                    ("i", "Eq tool_index"),
                ],
                assignments: &[
                    ("i", "0"),
                    ("i Add=", "1"),
                ],
                returns: &["(item, index)", "(None, -1)"],
                control_flow: &["For", "If"],
                nested: &[],
                strings: &[
                    "\n        Return the active Python tool definition and index (if in sub-group, else -1).\n\n        Return the index of the expanded list.\n        ",
                ],
            },
            MethodDef {
                owner: "ToolSelectPanelHelper", name: "_tool_get_active_by_index",
                args: &["cls", "context", "tool_index"],
                decorators: &["classmethod"],
                calls: &["cls.tools_from_context", "type", "cls._tool_group_active_get_from_item"],
                layout: &[],
                checks: &[
                    ("item", "IsNot None"),
                    ("i", "Eq tool_index"),
                    ("type(item)", "Is tuple"),
                ],
                assignments: &[
                    ("i", "0"),
                    ("index", "cls._tool_group_active_get_from_item(item)"),
                    ("item", "item[index]"),
                    ("index", "-1"),
                    ("i Add=", "1"),
                ],
                returns: &["(item, index)", "(None, -1)"],
                control_flow: &["For", "If"],
                nested: &[],
                strings: &[
                    "\n        Return the active Python tool definition and index (if in sub-group, else -1).\n\n        Return the index of the list without expanding.\n        ",
                ],
            },
            MethodDef {
                owner: "ToolSelectPanelHelper", name: "_tool_group_active_get_from_item",
                args: &["cls", "item"],
                decorators: &["classmethod"],
                calls: &["cls._tool_group_active.get", "len"],
                layout: &[],
                checks: &[("index", "GtE len(item)")],
                assignments: &[
                    ("index", "cls._tool_group_active.get(item[0].idname, 0)"),
                    ("index", "0"),
                ],
                returns: &["index"],
                control_flow: &["If"],
                nested: &[],
                strings: &[],
            },
            MethodDef {
                owner: "ToolSelectPanelHelper", name: "_tool_group_active_set_by_id",
                args: &["cls", "context", "idname_group", "idname"],
                decorators: &["classmethod"],
                calls: &["cls._tool_get_group_by_id", "enumerate"],
                layout: &[],
                checks: &[("item.idname", "Eq idname")],
                assignments: &[
                    ("item_group", "cls._tool_get_group_by_id(context, idname_group, coerce=True)"),
                    ("cls._tool_group_active[item_group[0].idname]", "i"),
                ],
                returns: &["True", "False"],
                control_flow: &["If", "For", "BoolOp"],
                nested: &[],
                strings: &[],
            },
            MethodDef {
                owner: "ToolSelectPanelHelper", name: "_tool_active_from_context",
                args: &["context", "space_type", "mode=None", "create=False"],
                decorators: &["staticmethod"],
                calls: &[
                    "context.workspace.tools.from_space_view3d_mode", "tool.refresh_from_context",
                    "context.workspace.tools.from_space_image_mode", "tool.refresh_from_context",
                    "context.workspace.tools.from_space_node", "tool.refresh_from_context",
                    "context.workspace.tools.from_space_sequencer", "tool.refresh_from_context",
                ],
                layout: &[],
                checks: &[
                    ("space_type", "In {'VIEW_3D', 'PROPERTIES'}"),
                    ("mode", "Is None"),
                    ("tool", "IsNot None"),
                    ("space_type", "Eq 'IMAGE_EDITOR'"),
                    ("mode", "Is None"),
                    ("space_data", "Is None"),
                    ("tool", "IsNot None"),
                    ("space_type", "Eq 'NODE_EDITOR'"),
                    ("tool", "IsNot None"),
                    ("space_type", "Eq 'SEQUENCE_EDITOR'"),
                    ("mode", "Is None"),
                    ("tool", "IsNot None"),
                ],
                assignments: &[
                    ("mode", "context.mode"),
                    ("tool", "context.workspace.tools.from_space_view3d_mode(mode, create=create)"),
                    ("space_data", "context.space_data"),
                    ("mode", "'VIEW'"),
                    ("mode", "space_data.mode"),
                    ("tool", "context.workspace.tools.from_space_image_mode(mode, create=create)"),
                    ("space_data", "context.space_data"),
                    ("tool", "context.workspace.tools.from_space_node(create=create)"),
                    ("space_data", "context.space_data"),
                    ("mode", "space_data.view_type"),
                    ("tool", "context.workspace.tools.from_space_sequencer(mode, create=create)"),
                ],
                returns: &["tool", "tool", "tool", "tool", "None"],
                control_flow: &["If"],
                nested: &[],
                strings: &["VIEW_3D", "PROPERTIES", "IMAGE_EDITOR", "VIEW", "NODE_EDITOR", "SEQUENCE_EDITOR"],
            },
            MethodDef {
                owner: "ToolSelectPanelHelper", name: "_tool_identifier_from_button",
                args: &["context"],
                decorators: &["staticmethod"],
                calls: &[],
                layout: &[],
                checks: &[],
                assignments: &[],
                returns: &["context.button_operator.name"],
                control_flow: &[],
                nested: &[],
                strings: &[],
            },
            MethodDef {
                owner: "ToolSelectPanelHelper", name: "_km_action_simple",
                args: &["cls", "kc_default", "kc", "context_descr", "label", "keymap_fn"],
                decorators: &["classmethod"],
                calls: &[
                    "'{:s} {:s}, {:s}'.format", "kc.keymaps.get", "dict", "kc.keymaps.new", "keymap_fn[0]",
                    "kc_default.keymaps.new",
                ],
                layout: &[],
                checks: &[
                    ("km", "Is None"),
                    ("kc_default", "IsNot kc"),
                ],
                assignments: &[
                    ("km_idname", "'{:s} {:s}, {:s}'.format(cls.keymap_prefix, context_descr, label)"),
                    ("km", "kc.keymaps.get(km_idname)"),
                    ("km_kwargs", "dict(space_type=cls.bl_space_type, region_type='WINDOW', tool=True)"),
                    ("km", "kc.keymaps.new(km_idname, **km_kwargs)"),
                    ("keymap_fn[0]", "km.name"),
                ],
                returns: &[],
                control_flow: &["If"],
                nested: &[],
                strings: &["{:s} {:s}, {:s}", "WINDOW"],
            },
            MethodDef {
                owner: "ToolSelectPanelHelper", name: "register_ensure",
                args: &["cls"],
                decorators: &["classmethod"],
                calls: &["cls.register"],
                layout: &[],
                checks: &[],
                assignments: &[],
                returns: &[""],
                control_flow: &["If"],
                nested: &[],
                strings: &[
                    "\n        Ensure register has created key-map data, needed when key-map data is needed in background mode.\n        ",
                ],
            },
            MethodDef {
                owner: "ToolSelectPanelHelper", name: "register",
                args: &["cls"],
                decorators: &["classmethod"],
                calls: &[
                    "cls.tools_all", "context_mode.replace('_', ' ').title", "context_mode.replace",
                    "cls._tools_flatten_with_dynamic", "callable", "cls._km_action_simple",
                ],
                layout: &[],
                checks: &[
                    ("kc_default", "Is None"),
                    ("context_mode", "Is None"),
                    ("item", "Is None"),
                    ("keymap_data", "Is None"),
                ],
                assignments: &[
                    ("wm", "bpy.context.window_manager"),
                    ("kc_default", "wm.keyconfigs.default"),
                    ("cls._tool_group_active", "{}"),
                    ("cls._has_keymap_data", "False"),
                    ("context_descr", "'All'"),
                    ("context_descr", "context_mode.replace('_', ' ').title()"),
                    ("keymap_data", "item.keymap"),
                    ("cls._has_keymap_data", "True"),
                ],
                returns: &[""],
                control_flow: &["If", "For"],
                nested: &[],
                strings: &["All", "_", " "],
            },
            MethodDef {
                owner: "ToolSelectPanelHelper", name: "keymap_ui_hierarchy",
                args: &["cls", "context_mode"],
                decorators: &["classmethod"],
                calls: &["set", "cls.tools_all", "cls._tools_flatten", "visited.add", "isinstance", "km_name.startswith"],
                layout: &[],
                checks: &[
                    ("context_mode_test", "Eq context_mode"),
                    ("item", "Is None"),
                    ("keymap_data", "Is None"),
                    ("km_name", "In visited"),
                ],
                assignments: &[
                    ("visited", "set()"),
                    ("keymap_data", "item.keymap"),
                    ("km_name", "keymap_data[0]"),
                ],
                returns: &[],
                control_flow: &["For", "If", "Yield"],
                nested: &[],
                strings: &["WINDOW", " (fallback)"],
            },
            MethodDef {
                owner: "ToolSelectPanelHelper", name: "_layout_generator_single_column",
                args: &["layout", "scale_y"],
                decorators: &["staticmethod"],
                calls: &["layout.column", "layout.column"],
                layout: &[
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                ],
                checks: &[
                    ("is_sep", "Is True"),
                    ("is_sep", "Is None"),
                ],
                assignments: &[
                    ("col", "layout.column(align=True)"),
                    ("col.scale_y", "scale_y"),
                    ("is_sep", "False"),
                    ("col", "layout.column(align=True)"),
                    ("col.scale_y", "scale_y"),
                    ("is_sep", "(yield col)"),
                ],
                returns: &[""],
                control_flow: &["While", "If", "Yield"],
                nested: &[],
                strings: &[],
            },
            MethodDef {
                owner: "ToolSelectPanelHelper", name: "_layout_generator_multi_columns",
                args: &["layout", "column_count", "scale_y"],
                decorators: &["staticmethod"],
                calls: &["layout.column", "col.row", "row.label", "layout.column", "col.row", "row.label", "col.row"],
                layout: &[
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "label", receiver: "row", target: "", text: "", icon: "", args: "(text='')" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "label", receiver: "row", target: "", text: "", icon: "", args: "(text='')" },
                    LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                ],
                checks: &[
                    ("is_sep", "Is True"),
                    ("column_index", "NotEq column_last"),
                    ("is_sep", "Is None"),
                    ("column_index", "Eq column_last"),
                    ("column_index", "Eq column_count"),
                ],
                assignments: &[
                    ("scale_x", "scale_y * 1.1"),
                    ("column_last", "column_count - 1"),
                    ("col", "layout.column(align=True)"),
                    ("row", "col.row(align=True)"),
                    ("row.scale_x", "scale_x"),
                    ("row.scale_y", "scale_y"),
                    ("is_sep", "False"),
                    ("column_index", "0"),
                    ("col", "layout.column(align=True)"),
                    ("row", "col.row(align=True)"),
                    ("row.scale_x", "scale_x"),
                    ("row.scale_y", "scale_y"),
                    ("column_index", "0"),
                    ("is_sep", "(yield row)"),
                    ("column_index", "0"),
                    ("row", "col.row(align=True)"),
                    ("row.scale_x", "scale_x"),
                    ("row.scale_y", "scale_y"),
                    ("column_index Add=", "1"),
                ],
                returns: &[""],
                control_flow: &["While", "If", "Yield"],
                nested: &[],
                strings: &[""],
            },
            MethodDef {
                owner: "ToolSelectPanelHelper", name: "_layout_generator_detect_from_region",
                args: &["layout", "region", "scale_y"],
                decorators: &["staticmethod"],
                calls: &[
                    "view2d.region_to_view", "view2d.region_to_view", "ToolSelectPanelHelper._layout_generator_single_column",
                    "ToolSelectPanelHelper._layout_generator_multi_columns",
                ],
                layout: &[],
                checks: &[
                    ("width_scale", "Gt 120.0"),
                    ("width_scale", "Gt 80.0"),
                    ("column_count", "Eq 1"),
                ],
                assignments: &[
                    ("system", "bpy.context.preferences.system"),
                    ("view2d", "region.view2d"),
                    ("view2d_scale", "view2d.region_to_view(1.0, 0.0)[0] - view2d.region_to_view(0.0, 0.0)[0]"),
                    ("width_scale", "region.width * view2d_scale / system.ui_scale"),
                    ("show_text", "True"),
                    ("column_count", "1"),
                    ("show_text", "False"),
                    ("column_count", "2"),
                    ("column_count", "1"),
                    ("ui_gen", "ToolSelectPanelHelper._layout_generator_single_column(layout, scale_y=scale_y)"),
                    ("ui_gen", "ToolSelectPanelHelper._layout_generator_multi_columns(layout, column_count=column_count, scale_y=scale_y)"),
                ],
                returns: &["(ui_gen, show_text)"],
                control_flow: &["If"],
                nested: &[],
                strings: &["\n        Choose an appropriate layout for the toolbar.\n        "],
            },
            MethodDef {
                owner: "ToolSelectPanelHelper", name: "draw_cls",
                args: &["cls", "layout", "context", "detect_layout=True", "scale_y=1.75"],
                decorators: &["classmethod"],
                calls: &[
                    "getattr", "ToolSelectPanelHelper._tool_active_from_context", "cls._layout_generator_detect_from_region",
                    "ToolSelectPanelHelper._layout_generator_single_column", "ui_gen.send", "cls.tools_from_context",
                    "ui_gen.send", "type", "enumerate", "cls._tool_group_active_get_from_item",
                    "ToolSelectPanelHelper._icon_value_from_icon_handle", "ui_gen.send", "sub.operator_menu_hold", "sub.operator",
                    "ui_gen.send",
                ],
                layout: &[
                    LayoutNode { kind: "operator_menu_hold", receiver: "sub", target: "wm.tool_set_by_id", text: "item.label if show_text else ''", icon: "", args: "('wm.tool_set_by_id', text=item.label if show_text else '', depress=is_active, menu='WM_MT_toolsystem_submenu', icon_value=icon_value)" },
                    LayoutNode { kind: "operator", receiver: "sub", target: "wm.tool_set_by_id", text: "item.label if show_text else ''", icon: "", args: "('wm.tool_set_by_id', text=item.label if show_text else '', depress=is_active, icon_value=icon_value)" },
                ],
                checks: &[
                    ("item", "Is None"),
                    ("type(item)", "Is tuple"),
                    ("sub_item", "Is None"),
                    ("sub_item.idname", "Eq tool_active_id"),
                    ("item.idname", "Eq tool_active_id"),
                ],
                assignments: &[
                    ("space_type", "context.space_data.type"),
                    ("tool_active_id", "getattr(ToolSelectPanelHelper._tool_active_from_context(context, space_type), 'idname', None)"),
                    ("(ui_gen, show_text)", "cls._layout_generator_detect_from_region(layout, context.region, scale_y)"),
                    ("ui_gen", "ToolSelectPanelHelper._layout_generator_single_column(layout, scale_y)"),
                    ("show_text", "True"),
                    ("is_active", "False"),
                    ("i", "0"),
                    ("is_active", "sub_item.idname == tool_active_id"),
                    ("index", "i"),
                    ("cls._tool_group_active[item[0].idname]", "index"),
                    ("index", "cls._tool_group_active_get_from_item(item)"),
                    ("item", "item[index]"),
                    ("use_menu", "True"),
                    ("index", "-1"),
                    ("use_menu", "False"),
                    ("is_active", "item.idname == tool_active_id"),
                    ("icon_value", "ToolSelectPanelHelper._icon_value_from_icon_handle(item.icon)"),
                    ("sub", "ui_gen.send(False)"),
                    ("sub.operator_menu_hold('wm.tool_set_by_id', text=item.label if show_text else '', depress=is_active, menu='WM_MT_toolsystem_submenu', icon_value=icon_value).name", "item.idname"),
                    ("sub.operator('wm.tool_set_by_id', text=item.label if show_text else '', depress=is_active, icon_value=icon_value).name", "item.idname"),
                ],
                returns: &[],
                control_flow: &["If", "For", "IfExp"],
                nested: &[],
                strings: &["idname", "wm.tool_set_by_id", "", "WM_MT_toolsystem_submenu"],
            },
            MethodDef {
                owner: "ToolSelectPanelHelper", name: "draw",
                args: &["self", "context"],
                decorators: &[],
                calls: &["self.draw_cls"],
                layout: &[],
                checks: &[],
                assignments: &[],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[],
            },
            MethodDef {
                owner: "ToolSelectPanelHelper", name: "_tool_key_from_context",
                args: &["context", "space_type=None"],
                decorators: &["staticmethod"],
                calls: &[],
                layout: &[],
                checks: &[
                    ("space_type", "Is None"),
                    ("space_type", "Eq 'VIEW_3D'"),
                    ("space_type", "Eq 'IMAGE_EDITOR'"),
                    ("space_data", "Is None"),
                    ("space_type", "Eq 'NODE_EDITOR'"),
                    ("space_type", "Eq 'SEQUENCE_EDITOR'"),
                ],
                assignments: &[
                    ("space_data", "context.space_data"),
                    ("space_type", "space_data.type"),
                    ("space_data", "None"),
                    ("space_data", "context.space_data"),
                ],
                returns: &[
                    "(space_type, context.mode)", "(space_type, space_data.mode)", "(space_type, None)",
                    "(space_type, context.space_data.view_type)", "(None, None)",
                ],
                control_flow: &["If"],
                nested: &[],
                strings: &["VIEW_3D", "IMAGE_EDITOR", "NODE_EDITOR", "SEQUENCE_EDITOR"],
            },
            MethodDef {
                owner: "ToolSelectPanelHelper", name: "tool_active_from_context",
                args: &["context", "space_type=None"],
                decorators: &["staticmethod"],
                calls: &["ToolSelectPanelHelper._tool_active_from_context"],
                layout: &[],
                checks: &[("space_type", "Is None")],
                assignments: &[("space_type", "context.space_data.type")],
                returns: &["ToolSelectPanelHelper._tool_active_from_context(context, space_type)"],
                control_flow: &["If"],
                nested: &[],
                strings: &[],
            },
            MethodDef {
                owner: "ToolSelectPanelHelper", name: "draw_active_tool_fallback",
                args: &["context", "layout", "tool", "is_horizontal_layout=False"],
                decorators: &["staticmethod"],
                calls: &[
                    "ToolSelectPanelHelper._tool_class_from_space_type", "cls._tool_get_by_id", "layout.separator",
                    "draw_settings",
                ],
                layout: &[
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                ],
                checks: &[
                    ("item_fallback", "IsNot None"),
                    ("draw_settings", "IsNot None"),
                ],
                assignments: &[
                    ("idname_fallback", "tool.idname_fallback"),
                    ("space_type", "tool.space_type"),
                    ("cls", "ToolSelectPanelHelper._tool_class_from_space_type(space_type)"),
                    ("(item_fallback, _index)", "cls._tool_get_by_id(context, idname_fallback)"),
                    ("draw_settings", "item_fallback.draw_settings"),
                ],
                returns: &[],
                control_flow: &["If"],
                nested: &[],
                strings: &[],
            },
            MethodDef {
                owner: "ToolSelectPanelHelper", name: "draw_active_tool_header",
                args: &["context", "layout", "show_tool_icon_always=False", "tool_key=None"],
                decorators: &["staticmethod"],
                calls: &[
                    "ToolSelectPanelHelper._tool_key_from_context", "ToolSelectPanelHelper._tool_class_from_space_type",
                    "cls._tool_get_active", "layout.label", "iface_", "layout.separator", "layout.template_icon",
                    "layout.separator", "draw_settings", "cls._tool_get_by_id_active", "layout.row", "row.context_pointer_set",
                    "row.popover", "iface_",
                ],
                layout: &[
                    LayoutNode { kind: "label", receiver: "layout", target: "", text: "'    ' + iface_(item.label, i18n_contexts.operator_default)", icon: "", args: "(text='    ' + iface_(item.label, i18n_contexts.operator_default), icon_value=icon_value, translate=False)" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "template_icon", receiver: "layout", target: "", text: "", icon: "", args: "(icon_value=icon_value, scale=0.5)" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(heading='Drag', heading_ctxt=i18n_contexts.editor_view3d)" },
                    LayoutNode { kind: "context_pointer_set", receiver: "row", target: "tool", text: "", icon: "", args: "('tool', tool)" },
                    LayoutNode { kind: "popover", receiver: "row", target: "TOPBAR_PT_tool_fallback", text: "iface_(label, i18n_contexts.operator_default)", icon: "", args: "(panel='TOPBAR_PT_tool_fallback', text=iface_(label, i18n_contexts.operator_default), translate=False)" },
                ],
                checks: &[
                    ("tool_key", "Is None"),
                    ("space_type", "Is None"),
                    ("item", "Is None"),
                    ("draw_settings", "IsNot None"),
                    ("idname_fallback", "NotEq item.idname"),
                    ("tool_settings.workspace_tool_type", "Eq 'FALLBACK'"),
                ],
                assignments: &[
                    ("(space_type, mode)", "ToolSelectPanelHelper._tool_key_from_context(context)"),
                    ("(space_type, mode)", "tool_key"),
                    ("cls", "ToolSelectPanelHelper._tool_class_from_space_type(space_type)"),
                    ("(item, tool, icon_value)", "cls._tool_get_active(context, space_type, mode, with_icon=True)"),
                    ("draw_settings", "item.draw_settings"),
                    ("idname_fallback", "tool.idname_fallback"),
                    ("tool_settings", "context.tool_settings"),
                    ("tool_fallback_id", "cls.tool_fallback_id"),
                    ("(item, _select_index)", "cls._tool_get_by_id_active(context, tool_fallback_id)"),
                    ("label", "item.label"),
                    ("label", "'Active Tool'"),
                    ("row", "layout.row(heading='Drag', heading_ctxt=i18n_contexts.editor_view3d)"),
                ],
                returns: &["None", "None", "tool"],
                control_flow: &["If", "BoolOp"],
                nested: &[],
                strings: &["    ", "FALLBACK", "Active Tool", "Drag", "tool", "TOPBAR_PT_tool_fallback"],
            },
            MethodDef {
                owner: "ToolSelectPanelHelper", name: "draw_fallback_tool_items",
                args: &["layout", "context"],
                decorators: &["staticmethod"],
                calls: &[
                    "ToolSelectPanelHelper._tool_class_from_space_type", "cls._tool_get_by_id_active_with_group", "Exception",
                    "layout.column", "col.prop_enum", "layout.column", "cls._tool_group_active_get_from_item", "enumerate",
                    "col.operator",
                ],
                layout: &[
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "prop_enum", receiver: "col <- tool_settings", target: "workspace_tool_type", text: "Active Tool", icon: "", args: "(tool_settings, 'workspace_tool_type', value='DEFAULT', text='Active Tool')" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "operator", receiver: "col", target: "wm.tool_set_by_id", text: "sub_item.label", icon: "", args: "('wm.tool_set_by_id', text=sub_item.label, depress=is_active)" },
                ],
                checks: &[
                    ("space_type", "Eq 'PROPERTIES'"),
                    ("item_group", "Is None"),
                    ("tool_settings.workspace_tool_type", "Eq 'DEFAULT'"),
                    ("i", "Eq index_current"),
                ],
                assignments: &[
                    ("space_type", "context.space_data.type"),
                    ("space_type", "'VIEW_3D'"),
                    ("cls", "ToolSelectPanelHelper._tool_class_from_space_type(space_type)"),
                    ("tool_fallback_id", "cls.tool_fallback_id"),
                    ("(_item, _select_index, item_group)", "cls._tool_get_by_id_active_with_group(context, tool_fallback_id)"),
                    ("col", "layout.column(align=True)"),
                    ("tool_settings", "context.tool_settings"),
                    ("is_active_tool", "tool_settings.workspace_tool_type == 'DEFAULT'"),
                    ("col", "layout.column(align=True)"),
                    ("index_current", "-1"),
                    ("index_current", "cls._tool_group_active_get_from_item(item_group)"),
                    ("is_active", "i == index_current"),
                    ("props", "col.operator('wm.tool_set_by_id', text=sub_item.label, depress=is_active)"),
                    ("props.name", "sub_item.idname"),
                    ("props.as_fallback", "True"),
                    ("props.space_type", "space_type"),
                ],
                returns: &[],
                control_flow: &["If", "For"],
                nested: &[],
                strings: &[
                    "PROPERTIES", "VIEW_3D", "Fallback tool doesn't exist", "workspace_tool_type", "DEFAULT", "Active Tool",
                    "wm.tool_set_by_id",
                ],
            },
            MethodDef {
                owner: "ToolSelectPanelHelper", name: "draw_fallback_tool_items_for_pie_menu",
                args: &["layout", "context"],
                decorators: &["staticmethod"],
                calls: &[
                    "ToolSelectPanelHelper._tool_class_from_space_type", "cls._tool_get_by_id_active_with_group", "Exception",
                    "getattr", "ToolSelectPanelHelper._tool_active_from_context", "layout.menu_pie", "pie.prop_enum",
                    "cls._tool_group_active_get_from_item", "enumerate", "pie.operator",
                    "ToolSelectPanelHelper._icon_value_from_icon_handle",
                ],
                layout: &[
                    LayoutNode { kind: "menu_pie", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop_enum", receiver: "pie <- tool_settings", target: "workspace_tool_type", text: "Active Tool", icon: "TOOL_SETTINGS", args: "(tool_settings, 'workspace_tool_type', value='DEFAULT', text='Active Tool', icon='TOOL_SETTINGS')" },
                    LayoutNode { kind: "operator", receiver: "pie", target: "wm.tool_set_by_id", text: "sub_item.label", icon: "", args: "('wm.tool_set_by_id', text=sub_item.label, depress=is_active, icon_value=ToolSelectPanelHelper._icon_value_from_icon_handle(sub_item.icon))" },
                ],
                checks: &[
                    ("space_type", "Eq 'PROPERTIES'"),
                    ("item_group", "Is None"),
                    ("getattr(ToolSelectPanelHelper._tool_active_from_context(context, space_type), 'idname', None)", "In (item.idname for item in item_group)"),
                    ("tool_settings.workspace_tool_type", "Eq 'DEFAULT'"),
                    ("i", "Eq index_current"),
                ],
                assignments: &[
                    ("space_type", "context.space_data.type"),
                    ("space_type", "'VIEW_3D'"),
                    ("cls", "ToolSelectPanelHelper._tool_class_from_space_type(space_type)"),
                    ("tool_fallback_id", "cls.tool_fallback_id"),
                    ("(_item, _select_index, item_group)", "cls._tool_get_by_id_active_with_group(context, tool_fallback_id)"),
                    ("is_fallback_group_active", "getattr(ToolSelectPanelHelper._tool_active_from_context(context, space_type), 'idname', None) in (item.idname for item in item_group)"),
                    ("pie", "layout.menu_pie()"),
                    ("tool_settings", "context.tool_settings"),
                    ("is_active_tool", "tool_settings.workspace_tool_type == 'DEFAULT'"),
                    ("index_current", "-1"),
                    ("index_current", "cls._tool_group_active_get_from_item(item_group)"),
                    ("is_active", "i == index_current"),
                    ("props", "pie.operator('wm.tool_set_by_id', text=sub_item.label, depress=is_active, icon_value=ToolSelectPanelHelper._icon_value_from_icon_handle(sub_item.icon))"),
                    ("props.name", "sub_item.idname"),
                    ("props.space_type", "space_type"),
                    ("props.as_fallback", "True"),
                ],
                returns: &[],
                control_flow: &["If", "GeneratorExp", "For"],
                nested: &[],
                strings: &[
                    "PROPERTIES", "VIEW_3D", "Fallback tool doesn't exist", "idname", "workspace_tool_type", "DEFAULT",
                    "Active Tool", "TOOL_SETTINGS", "wm.tool_set_by_id",
                ],
            },
        ],
    },
    ClassDef {
        name: "WM_MT_toolsystem_submenu", bases: &["Menu"],
        bl_idname: "",
        bl_label: "",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[("bl_label", "''")],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "WM_MT_toolsystem_submenu", name: "_tool_group_from_button",
                args: &["context"],
                decorators: &["staticmethod"],
                calls: &[
                    "ToolSelectPanelHelper._tool_class_from_space_type", "ToolSelectPanelHelper._tool_identifier_from_button",
                    "cls.tools_from_context", "type",
                ],
                layout: &[],
                checks: &[
                    ("cls", "IsNot None"),
                    ("type(item_group)", "Is tuple"),
                    ("sub_item", "IsNot None"),
                    ("sub_item.idname", "Eq button_identifier"),
                ],
                assignments: &[
                    ("cls", "ToolSelectPanelHelper._tool_class_from_space_type(context.space_data.type)"),
                    ("button_identifier", "ToolSelectPanelHelper._tool_identifier_from_button(context)"),
                ],
                returns: &["(cls, item_group)", "(None, None)"],
                control_flow: &["If", "For", "BoolOp"],
                nested: &[],
                strings: &[],
            },
            MethodDef {
                owner: "WM_MT_toolsystem_submenu", name: "draw",
                args: &["self", "context"],
                decorators: &[],
                calls: &[
                    "self._tool_group_from_button", "layout.label", "layout.separator",
                    "ToolSelectPanelHelper._icon_value_from_icon_handle", "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "label", receiver: "layout", target: "", text: "Unable to find toolbar group", icon: "", args: "(text='Unable to find toolbar group')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "wm.tool_set_by_id", text: "item.label", icon: "", args: "('wm.tool_set_by_id', text=item.label, icon_value=icon_value)" },
                ],
                checks: &[
                    ("item_group", "Is None"),
                    ("item", "Is None"),
                ],
                assignments: &[
                    ("layout", "self.layout"),
                    ("layout.scale_y", "2.0"),
                    ("(_cls, item_group)", "self._tool_group_from_button(context)"),
                    ("icon_value", "ToolSelectPanelHelper._icon_value_from_icon_handle(item.icon)"),
                    ("layout.operator('wm.tool_set_by_id', text=item.label, icon_value=icon_value).name", "item.idname"),
                ],
                returns: &[""],
                control_flow: &["If", "For"],
                nested: &[],
                strings: &["Unable to find toolbar group", "wm.tool_set_by_id"],
            },
        ],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
    MethodDef {
        owner: "", name: "_keymap_fn_from_seq",
        args: &["keymap_data"],
        decorators: &[],
        calls: &["keymap_init_from_data"],
        layout: &[],
        checks: &[],
        assignments: &[("keymap_fn.keymap_data", "keymap_data")],
        returns: &["keymap_fn"],
        control_flow: &["If"],
        nested: &["keymap_fn"],
        strings: &[],
    },
    MethodDef {
        owner: "", name: "_item_is_fn",
        args: &["item"],
        decorators: &[],
        calls: &["type", "callable"],
        layout: &[],
        checks: &[("type(item)", "IsNot ToolDef")],
        assignments: &[],
        returns: &["type(item) is not ToolDef and callable(item)"],
        control_flow: &["BoolOp"],
        nested: &[],
        strings: &[],
    },
    MethodDef {
        owner: "", name: "from_dict",
        args: &["kw_args"],
        decorators: &[],
        calls: &["kw.update", "type", "_keymap_fn_from_seq", "ToolDef"],
        layout: &[],
        checks: &[
            ("keymap", "Is None"),
            ("type(keymap)", "Is tuple"),
        ],
        assignments: &[
            ("kw", "{'description': None, 'icon': None, 'cursor': None, 'options': None, 'widget': None, 'widget_properties': None, 'keymap': None, 'brush_type': None, 'data_block': None, 'operator': None, 'draw_settings': None, 'draw_cursor': None}"),
            ("keymap", "kw['keymap']"),
            ("keymap", "[_keymap_fn_from_seq(keymap)]"),
            ("keymap", "[keymap]"),
            ("kw['keymap']", "keymap"),
        ],
        returns: &["ToolDef(**kw)"],
        control_flow: &["If"],
        nested: &[],
        strings: &[
            "\n    Use so each tool can avoid defining all members of the named tuple.\n    Also convert the keymap from a tuple into a function\n    (since keymap is a callback).\n    ",
            "description", "icon", "cursor", "options", "widget", "widget_properties", "keymap", "brush_type",
            "data_block", "operator", "draw_settings", "draw_cursor",
        ],
    },
    MethodDef {
        owner: "", name: "from_fn",
        args: &["fn"],
        decorators: &[],
        calls: &["ToolDef.from_dict", "fn"],
        layout: &[],
        checks: &[],
        assignments: &[],
        returns: &["ToolDef.from_dict(fn())"],
        control_flow: &[],
        nested: &[],
        strings: &["\n    Use as decorator so we can define functions.\n    "],
    },
    MethodDef {
        owner: "", name: "with_args",
        args: &["**kw"],
        decorators: &[],
        calls: &["ToolDef.from_dict", "fn"],
        layout: &[],
        checks: &[],
        assignments: &[],
        returns: &["ToolDef.from_dict(fn(**kw))", "from_fn"],
        control_flow: &[],
        nested: &["from_fn"],
        strings: &[],
    },
    MethodDef {
        owner: "", name: "_activate_by_item",
        args: &["context", "space_type", "item", "index", "as_fallback=False"],
        decorators: &[],
        calls: &[
            "ToolSelectPanelHelper._tool_class_from_space_type", "ToolSelectPanelHelper._tool_active_from_context",
            "cls._tool_get_by_id_active_with_group", "Exception", "enumerate", "Exception",
            "ToolSelectPanelHelper._tool_active_from_context", "cls._tool_get_by_id", "getattr",
            "cls._tool_group_active_set_by_id", "cls._tool_get_by_id", "cls._tool_get_active_by_index", "tool.setup",
            "set", "tool.gizmo_group_properties", "print", "isinstance", "Exception",
            "'expected a list, not a {!r}'.format", "type", "_init_properties_from_data", "getattr", "handle_map.pop",
            "WindowManager.draw_cursor_remove", "item.draw_cursor", "WindowManager.draw_cursor_add",
            "WindowManager.draw_cursor_add",
        ],
        layout: &[],
        checks: &[
            ("item_group", "Is None"),
            ("sub_item.idname", "Eq item.idname"),
            ("index_new", "Eq -1"),
            ("select_index", "NotEq -1"),
            ("item.keymap", "IsNot None"),
            ("gizmo_group", "NotEq ''"),
            ("props", "Is None"),
            ("gizmo_properties", "IsNot None"),
            ("handle", "IsNot None"),
            ("item.draw_cursor", "IsNot None"),
            ("view_type", "Eq 'PREVIEW'"),
        ],
        assignments: &[
            ("cls", "ToolSelectPanelHelper._tool_class_from_space_type(space_type)"),
            ("tool", "ToolSelectPanelHelper._tool_active_from_context(context, space_type, create=True)"),
            ("tool_fallback_id", "cls.tool_fallback_id"),
            ("(_item, _select_index, item_group)", "cls._tool_get_by_id_active_with_group(context, tool_fallback_id)"),
            ("index_new", "-1"),
            ("index_new", "i"),
            ("cls._tool_group_active[tool_fallback_id]", "index_new"),
            ("tool_active", "ToolSelectPanelHelper._tool_active_from_context(context, space_type)"),
            ("(item, index)", "cls._tool_get_by_id(context, getattr(tool_active, 'idname', None))"),
            ("stored_idname_fallback", "tool.idname_fallback"),
            ("item_fallback", "None"),
            ("(_item, select_index)", "cls._tool_get_by_id(context, tool_fallback_id)"),
            ("(item_fallback, _index)", "cls._tool_get_active_by_index(context, select_index)"),
            ("gizmo_group", "item.widget or ''"),
            ("idname_fallback", "item_fallback and item_fallback.idname or ''"),
            ("keymap_fallback", "item_fallback and item_fallback.keymap and item_fallback.keymap[0] or ''"),
            ("keymap_fallback", "keymap_fallback + ' (fallback)'"),
            ("gizmo_properties", "item.widget_properties"),
            ("WindowManager", "bpy.types.WindowManager"),
            ("handle_map", "_activate_by_item._cursor_draw_handle"),
            ("view_type", "getattr(context.space_data, 'view_type', None)"),
            ("handle", "handle_map.pop((space_type, view_type), None)"),
            ("handle", "WindowManager.draw_cursor_add(handle_fn, (context, item, tool), space_type, 'PREVIEW')"),
            ("handle", "WindowManager.draw_cursor_add(handle_fn, (context, item, tool), space_type, 'WINDOW')"),
            ("handle_map[space_type, view_type]", "handle"),
        ],
        returns: &[],
        control_flow: &["If", "For", "BoolOp", "IfExp"],
        nested: &["handle_fn"],
        strings: &[
            "Fallback tool doesn't exist", "Fallback tool not found in group", "idname", "", " (fallback)", "DEFAULT",
            "ANY", "Error:", "could not access properties!", "expected a list, not a {!r}", "view_type", "PREVIEW",
            "WINDOW",
        ],
    },
    MethodDef {
        owner: "", name: "activate_by_id",
        args: &["context", "space_type", "idname", "as_fallback=False"],
        decorators: &[],
        calls: &["ToolSelectPanelHelper._tool_class_from_space_type", "cls._tool_get_by_id", "_activate_by_item"],
        layout: &[],
        checks: &[
            ("cls", "Is None"),
            ("item", "Is None"),
        ],
        assignments: &[
            ("cls", "ToolSelectPanelHelper._tool_class_from_space_type(space_type)"),
            ("(item, index)", "cls._tool_get_by_id(context, idname)"),
        ],
        returns: &["False", "False", "True"],
        control_flow: &["If"],
        nested: &[],
        strings: &[],
    },
    MethodDef {
        owner: "", name: "activate_by_id_or_cycle",
        args: &["context", "space_type", "idname", "offset=1", "as_fallback=False"],
        decorators: &[],
        calls: &[
            "ToolSelectPanelHelper._tool_class_from_space_type", "cls._tool_get_by_id",
            "ToolSelectPanelHelper._tool_active_from_context", "getattr", "cls.tools_from_context", "type",
            "cls._tool_group_active_get_from_item", "activate_by_id", "activate_by_id", "len", "_activate_by_item",
        ],
        layout: &[],
        checks: &[
            ("item", "Is None"),
            ("type(item_group)", "Is tuple"),
            ("sub_item.idname", "Eq idname"),
            ("id_current", "Eq ''"),
            ("id_active", "NotEq id_current"),
        ],
        assignments: &[
            ("cls", "ToolSelectPanelHelper._tool_class_from_space_type(space_type)"),
            ("(item, _index)", "cls._tool_get_by_id(context, idname)"),
            ("tool_active", "ToolSelectPanelHelper._tool_active_from_context(context, space_type)"),
            ("id_active", "getattr(tool_active, 'idname', None)"),
            ("id_current", "''"),
            ("index_current", "cls._tool_group_active_get_from_item(item_group)"),
            ("id_current", "item_group[index_current].idname"),
            ("index_found", "(tool_active.index + offset) % len(item_group)"),
            ("cls._tool_group_active[item_group[0].idname]", "index_found"),
            ("item_found", "item_group[index_found]"),
        ],
        returns: &[
            "False", "activate_by_id(context, space_type, idname)", "activate_by_id(context, space_type, id_current)",
            "True",
        ],
        control_flow: &["If", "For"],
        nested: &[],
        strings: &["idname", ""],
    },
    MethodDef {
        owner: "", name: "description_from_id",
        args: &["context", "space_type", "idname", "use_operator=True"],
        decorators: &[],
        calls: &[
            "ToolSelectPanelHelper._tool_class_from_space_type", "cls._tool_get_by_id", "callable", "_keymap_from_item",
            "description", "tip_", "_keymap_from_item", "tip_", "_bpy.ops.get_rna_type",
        ],
        layout: &[],
        checks: &[
            ("item", "Is None"),
            ("description", "IsNot None"),
            ("operator", "Is None"),
            ("item.keymap", "IsNot None"),
            ("km", "IsNot None"),
            ("operator", "IsNot None"),
        ],
        assignments: &[
            ("cls", "ToolSelectPanelHelper._tool_class_from_space_type(space_type)"),
            ("(item, _index)", "cls._tool_get_by_id(context, idname)"),
            ("description", "item.description"),
            ("km", "_keymap_from_item(context, item)"),
            ("operator", "item.operator"),
            ("km", "_keymap_from_item(context, item)"),
            ("operator", "kmi.idname"),
        ],
        returns: &[
            "False", "description(context, item, km)", "tip_(description)",
            "tip_(_bpy.ops.get_rna_type(operator).description)", "''",
        ],
        control_flow: &["If", "For"],
        nested: &[],
        strings: &[""],
    },
    MethodDef {
        owner: "", name: "item_from_id",
        args: &["context", "space_type", "idname"],
        decorators: &[],
        calls: &["ToolSelectPanelHelper._tool_class_from_space_type", "cls._tool_get_by_id"],
        layout: &[],
        checks: &[("cls", "Is None")],
        assignments: &[
            ("cls", "ToolSelectPanelHelper._tool_class_from_space_type(space_type)"),
            ("(item, _index)", "cls._tool_get_by_id(context, idname)"),
        ],
        returns: &["None", "item"],
        control_flow: &["If"],
        nested: &[],
        strings: &[],
    },
    MethodDef {
        owner: "", name: "item_from_id_active",
        args: &["context", "space_type", "idname"],
        decorators: &[],
        calls: &["ToolSelectPanelHelper._tool_class_from_space_type", "cls._tool_get_by_id_active"],
        layout: &[],
        checks: &[("cls", "Is None")],
        assignments: &[
            ("cls", "ToolSelectPanelHelper._tool_class_from_space_type(space_type)"),
            ("(item, _index)", "cls._tool_get_by_id_active(context, idname)"),
        ],
        returns: &["None", "item"],
        control_flow: &["If"],
        nested: &[],
        strings: &[],
    },
    MethodDef {
        owner: "", name: "item_from_id_active_with_group",
        args: &["context", "space_type", "idname"],
        decorators: &[],
        calls: &["ToolSelectPanelHelper._tool_class_from_space_type", "cls._tool_get_by_id_active_with_group"],
        layout: &[],
        checks: &[("cls", "Is None")],
        assignments: &[
            ("cls", "ToolSelectPanelHelper._tool_class_from_space_type(space_type)"),
            ("(cls, item, _index)", "cls._tool_get_by_id_active_with_group(context, idname)"),
        ],
        returns: &["None", "item"],
        control_flow: &["If"],
        nested: &[],
        strings: &[],
    },
    MethodDef {
        owner: "", name: "item_group_from_id",
        args: &["context", "space_type", "idname", "coerce=False"],
        decorators: &[],
        calls: &["ToolSelectPanelHelper._tool_class_from_space_type", "cls._tool_get_group_by_id"],
        layout: &[],
        checks: &[("cls", "Is None")],
        assignments: &[("cls", "ToolSelectPanelHelper._tool_class_from_space_type(space_type)")],
        returns: &["None", "cls._tool_get_group_by_id(context, idname, coerce=coerce)"],
        control_flow: &["If"],
        nested: &[],
        strings: &[],
    },
    MethodDef {
        owner: "", name: "item_from_flat_index",
        args: &["context", "space_type", "index"],
        decorators: &[],
        calls: &["ToolSelectPanelHelper._tool_class_from_space_type", "cls._tool_get_by_flat_index"],
        layout: &[],
        checks: &[("cls", "Is None")],
        assignments: &[
            ("cls", "ToolSelectPanelHelper._tool_class_from_space_type(space_type)"),
            ("(item, _index)", "cls._tool_get_by_flat_index(context, index)"),
        ],
        returns: &["None", "item"],
        control_flow: &["If"],
        nested: &[],
        strings: &[],
    },
    MethodDef {
        owner: "", name: "item_from_index_active",
        args: &["context", "space_type", "index"],
        decorators: &[],
        calls: &["ToolSelectPanelHelper._tool_class_from_space_type", "cls._tool_get_active_by_index"],
        layout: &[],
        checks: &[("cls", "Is None")],
        assignments: &[
            ("cls", "ToolSelectPanelHelper._tool_class_from_space_type(space_type)"),
            ("(item, _index)", "cls._tool_get_active_by_index(context, index)"),
        ],
        returns: &["None", "item"],
        control_flow: &["If"],
        nested: &[],
        strings: &[],
    },
    MethodDef {
        owner: "", name: "keymap_from_id",
        args: &["context", "space_type", "idname"],
        decorators: &[],
        calls: &["ToolSelectPanelHelper._tool_class_from_space_type", "cls._tool_get_by_id"],
        layout: &[],
        checks: &[
            ("cls", "Is None"),
            ("item", "Is None"),
        ],
        assignments: &[
            ("cls", "ToolSelectPanelHelper._tool_class_from_space_type(space_type)"),
            ("(item, _index)", "cls._tool_get_by_id(context, idname)"),
            ("keymap", "item.keymap"),
        ],
        returns: &["None", "False", "keymap[0]", "''"],
        control_flow: &["If"],
        nested: &[],
        strings: &[""],
    },
    MethodDef {
        owner: "", name: "_keymap_from_item",
        args: &["context", "item"],
        decorators: &[],
        calls: &["keyconf.keymaps.get"],
        layout: &[],
        checks: &[("item.keymap", "IsNot None")],
        assignments: &[
            ("wm", "context.window_manager"),
            ("keyconf", "wm.keyconfigs.user"),
        ],
        returns: &["keyconf.keymaps.get(item.keymap[0])", "None"],
        control_flow: &["If"],
        nested: &[],
        strings: &[],
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    fn tool(idname: &'static str, label: &'static str) -> ToolDef<'static> {
        ToolDef::from_dict(ToolDict::new(idname, label))
    }

    #[test]
    fn from_dict_defaults_and_keymap_wrap() {
        let plain = tool("builtin.cursor", "Cursor");
        assert_eq!(plain.description, None);
        assert_eq!(plain.keymap, KeymapContainer::None);
        let mut kw = ToolDict::new("builtin.measure", "Measure");
        kw.keymap = KeymapSpec::Name("3D View Tool: Measure");
        kw.widget = Some("VIEW3D_GGT_ruler");
        let ruler = ToolDef::from_dict(kw);
        assert_eq!(ruler.keymap.name(), Some("3D View Tool: Measure"));
        let mut kw = ToolDict::new("builtin.none", "None");
        kw.keymap = KeymapSpec::Generated;
        assert!(ToolDef::from_dict(kw).keymap.is_callable());
        assert_eq!(TOOLDEF_FIELDS.len(), 14);
    }

    #[test]
    fn flatten_semantics() {
        let a = tool("a", "A");
        let b = tool("b", "B");
        let c = tool("c", "C");
        let group: &[Option<&ToolDef>] = &[Some(&b), None, Some(&c)];
        let tools = vec![
            ToolItem::Tool(&a),
            ToolItem::Separator,
            ToolItem::Group(group),
            ToolItem::Dynamic("generate"),
        ];
        let flat: Vec<Option<&str>> = tools_flatten(&tools)
            .iter().map(|t| t.map(|t| t.idname)).collect();
        // Top-level separator yields None twice, as in the source.
        assert_eq!(flat, vec![Some("a"), None, None, Some("b"), None, Some("c"), None]);
        let indexed = tools_flatten_with_tool_index(&tools);
        assert_eq!(indexed[3], (Some(&b), 0));
        assert_eq!(indexed[5], (Some(&c), 1));
        let expanded = tools_flatten_with_dynamic(&tools, &|_| vec![ToolItem::Tool(&a)]);
        assert_eq!(expanded.last().copied().flatten().map(|t| t.idname), Some("a"));
    }

    #[test]
    fn registry_lookups_and_cycle() {
        let select = tool("builtin.select", "Select");
        let box_tool = tool("builtin.box_select", "Box");
        let circle = tool("builtin.circle_select", "Circle");
        let cursor = tool("builtin.cursor", "Cursor");
        let group: &[Option<&ToolDef>] = &[Some(&select), Some(&box_tool), Some(&circle)];
        let mut reg = ToolRegistry::new(
            "VIEW_3D", "3D View Tool:", "builtin.select",
            vec![ToolItem::Group(group), ToolItem::Separator, ToolItem::Tool(&cursor)],
        );
        assert_eq!(reg.tool_get_by_id("builtin.circle_select"), (Some(&circle), 2));
        assert_eq!(reg.tool_get_by_id("builtin.cursor"), (Some(&cursor), 0));
        assert_eq!(reg.tool_get_by_id("missing"), (None, -1));
        assert_eq!(reg.tool_get_by_id_active("builtin.select"), (Some(&select), 0));
        assert!(reg.tool_group_active_set_by_id("builtin.select", "builtin.box_select"));
        assert_eq!(reg.tool_get_by_id_active("builtin.select"), (Some(&box_tool), 1));
        assert_eq!(reg.tool_get_by_flat_index(3), (Some(&cursor), 0));
        assert_eq!(reg.tool_get_active_by_index(1), (Some(&cursor), -1));
        // Activating the current group member again cycles to the next.
        assert_eq!(
            reg.activate_by_id_or_cycle_plan("builtin.select", Some("builtin.box_select"), 1, 1),
            Some((&circle, 2)));
        // Activating while another tool is active selects the group member.
        assert_eq!(
            reg.activate_by_id_or_cycle_plan("builtin.select", Some("builtin.cursor"), 0, 1),
            Some((&box_tool, 1)));
        assert_eq!(reg.tool_get_group_by_id("builtin.cursor", false), None);
        assert_eq!(reg.tool_get_group_by_id("builtin.cursor", true).unwrap().len(), 1);
    }

    #[test]
    fn keymap_names_hierarchy_and_setup() {
        assert_eq!(ToolRegistry::context_descr(None), "All");
        assert_eq!(ToolRegistry::context_descr(Some("EDIT_MESH")), "Edit Mesh");
        let mut kw = ToolDict::new("builtin.select", "Select");
        kw.keymap = KeymapSpec::Name("3D View Tool: Select");
        let select = ToolDef::from_dict(kw);
        let mut kw = ToolDict::new("builtin.annotate", "Annotate");
        kw.keymap = KeymapSpec::Name("Generic Tool: Annotate");
        let annotate = ToolDef::from_dict(kw);
        let reg = ToolRegistry::new("VIEW_3D", "3D View Tool:", "builtin.select", vec![]);
        let hierarchy = reg.keymap_ui_hierarchy(
            &[ToolItem::Tool(&select), ToolItem::Tool(&annotate), ToolItem::Tool(&select)]);
        assert_eq!(hierarchy.len(), 2);
        assert_eq!(hierarchy[1].0, "3D View Tool: Select (fallback)");
        let setup = tool_setup_plan(&select, -1, Some(&select));
        assert_eq!(setup.cursor, "DEFAULT");
        assert_eq!(setup.brush_type, "ANY");
        assert_eq!(setup.keymap_fallback, "3D View Tool: Select (fallback)");
    }

    #[test]
    fn description_layout_and_icons() {
        let mut kw = ToolDict::new("builtin.x", "X");
        kw.operator = Some("mesh.primitive_cube_add");
        let x = ToolDef::from_dict(kw);
        assert_eq!(description_plan(Some(&x), true, None),
                   Description::Operator("mesh.primitive_cube_add"));
        assert_eq!(description_plan(None, true, None), Description::Empty);
        assert_eq!(layout_mode(121.0), (1, true));
        assert_eq!(layout_mode(90.0), (2, false));
        assert_eq!(layout_mode(40.0), (1, false));
        assert_eq!(tool_key_from_context(Some("NODE_EDITOR"), Some("OBJECT"), None, None),
                   (Some("NODE_EDITOR"), None));
        let mut cache = IconCache::new();
        let load = |name: &str| if name == "none" { Some(7) } else { None };
        assert_eq!(cache.icon_value(Some("missing.icon"), &load), 7);
        assert_eq!(cache.icon_value(None, &load), 0);
        assert_eq!(cache.release_handles(), vec![7]);
    }

    #[test]
    fn tables_present() {
        assert_eq!(CLASSES.len(), 3);
        assert!(class_by_name("ToolSelectPanelHelper").is_some());
        assert!(class_by_name("WM_MT_toolsystem_submenu").is_some());
        assert!(function_by_name("activate_by_id_or_cycle").is_some());
        assert!(is_registered("WM_MT_toolsystem_submenu"));
    }
}
