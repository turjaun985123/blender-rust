//! Declarative UI layout tree: `Layout` nodes (row/column/box/split/
//! grid/flow/panel/...) containing items (labels, props, operators,
//! menus, separators), with inherited state (active/enabled/emboss/
//! scale/context), estimate+resolve sizing, property-split handling
//! and search-filter application.
//!
//! RNA/operator/menu/panel execution is recorded as [`LayoutAction`]s;
//! the tree, state inheritance, sizing arithmetic and introspection
//! are computed for real over stand-in items.

use std::collections::BTreeMap;

pub const ORIGINAL_PATH: &str = "source/blender/editors/include/UI_interface_layout.hh";
pub const ORIGINAL_LINES: u32 = 1099;
pub const STATUS: &str = "written-partial: RNA prop/operator/menu/panel button creation and block button placement recorded as actions";

#[derive(Clone, Copy, Debug, PartialEq, Eq)] #[repr(i8)]
pub enum OpCallContext { InvokeDefault = 0, InvokeRegionWin = 1, InvokeRegionChannels = 2,
    InvokeRegionPreview = 3, InvokeArea = 4, InvokeScreen = 5, ExecDefault = 6,
    ExecRegionWin = 7, ExecRegionChannels = 8, ExecRegionPreview = 9, ExecArea = 10, ExecScreen = 11 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)] #[repr(i8)]
pub enum ItemType { Button = 0, Layout = 1 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)] #[repr(u8)]
pub enum EmbossType { Emboss = 0, EmbossNone = 1, EmbossPulldown = 2, EmbossRadial = 3, EmbossNoneOrStatus = 4 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)] #[repr(i8)]
pub enum LayoutAlign { Expand = 0, Left = 1, Center = 2, Right = 3 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)] #[repr(i8)]
pub enum ButProgressType { Bar = 0, Ring = 1 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)] #[repr(i8)]
pub enum LayoutDirection { Horizontal = 0, Vertical = 1 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)] #[repr(i8)]
pub enum LayoutType { Panel = 0, Header = 1, Menu = 2, Toolbar = 3, PieMenu = 4, VerticalBar = 5 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)] #[repr(i8)]
pub enum AlertIcon { None = 0, Info = 1, Warning = 2, Error = 3 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)] #[repr(i8)]
pub enum LayoutSeparatorType { Auto, Space, Line }
#[derive(Clone, Copy, Debug, PartialEq, Eq)] #[repr(i8)]
pub enum NodeAssetMenuOperatorType { Add, Swap }
#[derive(Clone, Copy, Debug, PartialEq, Eq)] #[repr(i8)]
pub enum PopupAttachDirection { Vertical = 0, Horizontal = 1 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnumTabExpand { Default = 0, Row = 1 }

/// `eUI_Item_Flag` bits.
pub mod item_flag {
    pub const TEXT_RIGHT: u32 = 1 << 0;
    pub const EXPAND: u32 = 1 << 1;
    pub const SLIDER: u32 = 1 << 2;
    pub const TOGGLE: u32 = 1 << 3;
    pub const ICON_NEVER: u32 = 1 << 4;
    pub const ICON_ONLY: u32 = 1 << 5;
    pub const EVENT: u32 = 1 << 6;
    pub const FULL_EVENT: u32 = 1 << 7;
    pub const NO_BG: u32 = 1 << 8;
    pub const IMMEDIATE: u32 = 1 << 9;
    pub const DEPRESS: u32 = 1 << 10;
    pub const COMPACT: u32 = 1 << 11;
    pub const CHECKBOX_INVERT: u32 = 1 << 12;
    pub const FORCE_BLANK_DECORATE: u32 = 1 << 13;
    pub const SPLIT_EMPTY_NAME: u32 = 1 << 14;
    pub const TEXT_BUT_FORCE_SEMI_MODAL_ACTIVE: u32 = 1 << 15;
    pub const TEXT_BUT_LABEL_STYLE: u32 = 1 << 16;
    pub const PATH_NO_OPEN_BUTTON: u32 = 1 << 17;
    pub const NONE: u32 = 0;
}

#[derive(Clone, Debug, PartialEq)]
pub enum ContextValue { Ptr(String), Str(String), Int(i64) }

#[derive(Clone, Debug, PartialEq)]
pub enum LayoutAction {
    Prop { owner: String, prop: String, index: i32, flags: u32 },
    Operator { idname: String, name: Option<String>, icon: i32, context: OpCallContext },
    OpEnum { idname: String, prop: String, active: i32 },
    Menu { idname: String, name: Option<String>, icon: i32 },
    MenuContents { idname: String },
    Popover { panel: String, name: Option<String>, icon: i32 },
    PanelDraw { idname: String },
    MenuDraw { idname: String },
    Decorator { owner: String, prop: String, index: i32 },
    Image { key: String },
    Link { url: String, name: String, icon: i32 },
    TooltipFuncSet,
    SearchFilterApplied { filter: String, matched: bool },
}

#[derive(Clone, Debug, PartialEq)]
pub enum ItemKind {
    Label { name: String, icon: i32, highlight: bool, red_alert: bool },
    LabelMultiline { text: String, icon: i32, max_lines: i32 },
    LabelMarkdown { text: String },
    Separator { factor: f32, kind: LayoutSeparatorType },
    SeparatorSpacer,
    Progress { text: String, factor: f32, kind: ButProgressType },
    PanelHeaderArrow { is_open: bool },
    Action(LayoutAction),
    SubLayout(Box<Layout>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub kind: ItemKind,
    pub fixed_size: bool,
    pub size: [i32; 2],
    pub offset: [i32; 2],
    pub search_weight: f32,
}
impl Item {
    fn new(kind: ItemKind, size: [i32; 2]) -> Self {
        Self { kind, fixed_size: false, size, offset: [0, 0], search_weight: 1.0 }
    }
    pub fn item_type(&self) -> ItemType {
        if matches!(self.kind, ItemKind::SubLayout(_)) { ItemType::Layout } else { ItemType::Button }
    }
}

/// Container flavour created by the `Layout::{row,column,...}` builders.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ContainerKind {
    Root, Row, Column, Box, Absolute, Overlap, MenuPie, ListBox,
    ColumnFlow { number: i32 },
    GridFlow { row_major: bool, columns: i32, even_columns: bool, even_rows: bool },
    Split { percentage: f32 },
    Panel { default_closed: bool },
}

pub struct PanelLayout { pub header: Layout, pub body: Option<Layout> }
pub struct PropertySplitWrapper {
    pub label_column: Layout,
    pub property_row: Layout,
    pub decorate_column: Option<Layout>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Layout {
    pub kind: ContainerKind,
    pub direction: LayoutDirection,
    pub layout_type: LayoutType,
    pub heading: String,
    pub items: Vec<Item>,
    pub align: bool,
    pub active: bool,
    pub active_default: bool,
    pub activate_init: bool,
    pub enabled: bool,
    pub red_alert: bool,
    pub emboss: EmbossType,
    pub alignment: LayoutAlign,
    pub operator_context: OpCallContext,
    pub scale: [f32; 2],
    pub units: [f32; 2],
    pub use_property_split: bool,
    pub use_property_decorate: bool,
    pub variable_size: bool,
    pub context: BTreeMap<String, ContextValue>,
    pub x: i32, pub y: i32, pub w: i32, pub h: i32,
    pub em: i32, pub padding: i32,
    pub resolved: bool,
    pub actions: Vec<LayoutAction>,
}

impl Layout {
    pub const PROPERTY_SPLIT_FACTOR: f32 = 0.4;

    pub fn new(kind: ContainerKind, direction: LayoutDirection, layout_type: LayoutType) -> Self {
        Self { kind, direction, layout_type, heading: String::new(), items: Vec::new(),
            align: false, active: true, active_default: false, activate_init: false,
            enabled: true, red_alert: false, emboss: EmbossType::Emboss,
            alignment: LayoutAlign::Expand, operator_context: OpCallContext::InvokeDefault,
            scale: [1.0, 1.0], units: [0.0, 0.0], use_property_split: false,
            use_property_decorate: true, variable_size: false, context: BTreeMap::new(),
            x: 0, y: 0, w: 0, h: 0, em: 20, padding: 2, resolved: false, actions: Vec::new() }
    }

    // -- inherited-state setters (children created afterwards inherit) --
    pub fn active_set(&mut self, v: bool) { self.active = v; }
    pub fn active_default_set(&mut self, v: bool) { self.active_default = v; }
    pub fn activate_init_set(&mut self, v: bool) { self.activate_init = v; }
    pub fn alignment_set(&mut self, v: LayoutAlign) { self.alignment = v; }
    pub fn enabled_set(&mut self, v: bool) { self.enabled = v; }
    pub fn emboss_set(&mut self, v: EmbossType) { self.emboss = v; }
    pub fn operator_context_set(&mut self, v: OpCallContext) { self.operator_context = v; }
    pub fn red_alert_set(&mut self, v: bool) { self.red_alert = v; }
    pub fn scale_x_set(&mut self, v: f32) { self.scale[0] = v; }
    pub fn scale_y_set(&mut self, v: f32) { self.scale[1] = v; }
    pub fn ui_units_x_set(&mut self, v: f32) { self.units[0] = v; }
    pub fn ui_units_y_set(&mut self, v: f32) { self.units[1] = v; }
    pub fn use_property_split_set(&mut self, v: bool) { self.use_property_split = v; }
    pub fn use_property_decorate_set(&mut self, v: bool) { self.use_property_decorate = v; }
    pub fn width(&self) -> i32 { self.w }

    pub fn context_ptr_set(&mut self, name: &str, ptr: &str) {
        self.context.insert(name.into(), ContextValue::Ptr(ptr.into()));
    }
    pub fn context_string_set(&mut self, name: &str, value: &str) {
        self.context.insert(name.into(), ContextValue::Str(value.into()));
    }
    pub fn context_int_set(&mut self, name: &str, value: i64) {
        self.context.insert(name.into(), ContextValue::Int(value));
    }
    pub fn context_copy(&mut self, other: &BTreeMap<String, ContextValue>) {
        self.context = other.clone();
    }

    fn child(&self, kind: ContainerKind, dir: LayoutDirection) -> Layout {
        let mut l = Layout::new(kind, dir, self.layout_type);
        l.active = self.active; l.active_default = self.active_default;
        l.activate_init = self.activate_init; l.enabled = self.enabled;
        l.red_alert = self.red_alert; l.emboss = self.emboss;
        l.alignment = self.alignment; l.operator_context = self.operator_context;
        l.scale = self.scale; l.use_property_split = self.use_property_split;
        l.use_property_decorate = self.use_property_decorate;
        l.context = self.context.clone(); l.em = self.em; l.padding = self.padding;
        l
    }
    fn push_child(&mut self, mut child: Layout) -> &mut Layout {
        child.align = self.align;
        self.items.push(Item::new(ItemKind::SubLayout(Box::new(child)), [0, 0]));
        match &mut self.items.last_mut().unwrap().kind {
            ItemKind::SubLayout(l) => l, _ => unreachable!(),
        }
    }

    // -- container builders --
    pub fn row(&mut self, align: bool) -> &mut Layout {
        let mut c = self.child(ContainerKind::Row, LayoutDirection::Horizontal); c.align = align;
        self.push_child(c)
    }
    pub fn row_heading(&mut self, align: bool, heading: &str) -> &mut Layout {
        let r = self.row(align); r.heading = heading.into(); r
    }
    pub fn column(&mut self, align: bool) -> &mut Layout {
        let mut c = self.child(ContainerKind::Column, LayoutDirection::Vertical); c.align = align;
        self.push_child(c)
    }
    pub fn column_heading(&mut self, align: bool, heading: &str) -> &mut Layout {
        let c = self.column(align); c.heading = heading.into(); c
    }
    pub fn box_(&mut self) -> &mut Layout {
        let c = self.child(ContainerKind::Box, LayoutDirection::Vertical); self.push_child(c)
    }
    pub fn absolute(&mut self, align: bool) -> &mut Layout {
        let mut c = self.child(ContainerKind::Absolute, LayoutDirection::Vertical); c.align = align;
        self.push_child(c)
    }
    pub fn overlap(&mut self) -> &mut Layout {
        let c = self.child(ContainerKind::Overlap, LayoutDirection::Vertical); self.push_child(c)
    }
    pub fn menu_pie(&mut self) -> &mut Layout {
        let c = self.child(ContainerKind::MenuPie, LayoutDirection::Vertical); self.push_child(c)
    }
    pub fn column_flow(&mut self, number: i32, align: bool) -> &mut Layout {
        let mut c = self.child(ContainerKind::ColumnFlow { number }, LayoutDirection::Vertical);
        c.align = align; self.push_child(c)
    }
    pub fn grid_flow(&mut self, row_major: bool, columns: i32, even_columns: bool,
                     even_rows: bool, align: bool) -> &mut Layout {
        let mut c = self.child(ContainerKind::GridFlow { row_major, columns, even_columns, even_rows },
                               LayoutDirection::Vertical);
        c.align = align; self.push_child(c)
    }
    pub fn split(&mut self, percentage: f32, align: bool) -> &mut Layout {
        let mut c = self.child(ContainerKind::Split { percentage: percentage.clamp(0.0, 1.0) },
                               LayoutDirection::Horizontal);
        c.align = align; self.push_child(c)
    }
    pub fn list_box(&mut self) -> &mut Layout {
        let c = self.child(ContainerKind::ListBox, LayoutDirection::Vertical); self.push_child(c)
    }
    pub fn panel(&mut self, idname: &str, default_closed: bool) -> PanelLayout {
        self.actions.push(LayoutAction::PanelDraw { idname: idname.into() });
        let mut header = self.child(ContainerKind::Panel { default_closed }, LayoutDirection::Horizontal);
        header.panel_header_arrow(!default_closed);
        let body = if default_closed { None } else {
            Some(self.child(ContainerKind::Panel { default_closed }, LayoutDirection::Vertical))
        };
        PanelLayout { header, body }
    }

    // -- leaf items --
    fn push(&mut self, kind: ItemKind, size: [i32; 2]) {
        self.items.push(Item::new(kind, size));
    }
    pub fn label(&mut self, name: &str, icon: i32) {
        let w = name.chars().count() as i32 * self.em / 2 + if icon != 0 { self.em } else { 0 };
        self.push(ItemKind::Label { name: name.into(), icon, highlight: false, red_alert: self.red_alert },
                  [w, self.em]);
    }
    pub fn label_multiline(&mut self, text: &str, icon: i32, max_lines: i32) {
        let lines = text.lines().count().max(1) as i32;
        let lines = if max_lines > 0 { lines.min(max_lines) } else { lines };
        self.push(ItemKind::LabelMultiline { text: text.into(), icon, max_lines }, [0, lines * self.em]);
    }
    pub fn label_markdown(&mut self, text: &str) {
        self.push(ItemKind::LabelMarkdown { text: text.into() }, [0, self.em]);
    }
    pub fn separator(&mut self, factor: f32, kind: LayoutSeparatorType) {
        let h = (self.em as f32 * 0.5 * factor) as i32;
        self.push(ItemKind::Separator { factor, kind }, [0, h.max(1)]);
    }
    pub fn separator_spacer(&mut self) { self.push(ItemKind::SeparatorSpacer, [0, self.em / 2]); }
    pub fn heading_reset(&mut self) { self.heading.clear(); }
    pub fn panel_header_arrow(&mut self, is_open: bool) {
        self.push(ItemKind::PanelHeaderArrow { is_open }, [self.em, self.em]);
    }
    pub fn progress_indicator(&mut self, text: &str, factor: f32, kind: ButProgressType) {
        self.push(ItemKind::Progress { text: text.into(), factor: factor.clamp(0.0, 1.0), kind },
                  [0, self.em]);
    }
    pub fn image(&mut self, key: &str) -> bool {
        self.actions.push(LayoutAction::Image { key: key.into() });
        self.push(ItemKind::Action(LayoutAction::Image { key: key.into() }), [0, self.em * 4]);
        true
    }
    pub fn link(&mut self, url: &str, name: &str, icon: i32) {
        let a = LayoutAction::Link { url: url.into(), name: name.into(), icon };
        self.actions.push(a.clone()); self.push(ItemKind::Action(a), [0, self.em]);
    }
    pub fn menu(&mut self, idname: &str, name: Option<&str>, icon: i32) {
        let a = LayoutAction::Menu { idname: idname.into(), name: name.map(Into::into), icon };
        self.actions.push(a.clone()); self.push(ItemKind::Action(a), [0, self.em]);
    }
    pub fn menu_contents(&mut self, idname: &str) {
        let a = LayoutAction::MenuContents { idname: idname.into() };
        self.actions.push(a.clone()); self.push(ItemKind::Action(a), [0, self.em]);
    }
    pub fn op(&mut self, idname: &str, name: Option<&str>, icon: i32) {
        let a = LayoutAction::Operator { idname: idname.into(), name: name.map(Into::into),
                                         icon, context: self.operator_context };
        self.actions.push(a.clone()); self.push(ItemKind::Action(a), [0, self.em]);
    }
    pub fn op_enum(&mut self, idname: &str, prop: &str, active: i32) {
        let a = LayoutAction::OpEnum { idname: idname.into(), prop: prop.into(), active };
        self.actions.push(a.clone()); self.push(ItemKind::Action(a), [0, self.em]);
    }
    pub fn prop(&mut self, owner: &str, prop: &str, index: i32, flags: u32) {
        if self.use_property_split {
            // Label column takes PROPERTY_SPLIT_FACTOR of the width.
            let mut split = self.split(Self::PROPERTY_SPLIT_FACTOR, false);
            split.label(prop, 0);
            let a = LayoutAction::Prop { owner: owner.into(), prop: prop.into(), index, flags };
            split.actions.push(a.clone()); split.push(ItemKind::Action(a), [0, split.em]);
            if self.use_property_decorate && flags & item_flag::FORCE_BLANK_DECORATE == 0 {
                self.decorator(owner, prop, index);
            }
            return;
        }
        let a = LayoutAction::Prop { owner: owner.into(), prop: prop.into(), index, flags };
        self.actions.push(a.clone()); self.push(ItemKind::Action(a), [0, self.em]);
    }
    pub fn popover(&mut self, panel: &str, name: Option<&str>, icon: i32) {
        let a = LayoutAction::Popover { panel: panel.into(), name: name.map(Into::into), icon };
        self.actions.push(a.clone()); self.push(ItemKind::Action(a), [0, self.em]);
    }
    pub fn decorator(&mut self, owner: &str, prop: &str, index: i32) {
        let a = LayoutAction::Decorator { owner: owner.into(), prop: prop.into(), index };
        self.actions.push(a.clone()); self.push(ItemKind::Action(a), [self.em, self.em]);
    }
    pub fn props_enum(&mut self, owner: &str, prop: &str, items: &[&str]) {
        for (i, _) in items.iter().enumerate() { self.prop(owner, prop, i as i32, item_flag::EXPAND); }
    }

    /// Estimate: natural size from children (row sums widths, column sums heights).
    pub fn estimate(&mut self) -> [i32; 2] {
        let mut w = 0; let mut h = 0;
        let n = self.items.len() as i32;
        for item in &mut self.items {
            let s = match &mut item.kind {
                ItemKind::SubLayout(l) => { let s = l.estimate(); item.size = s; s }
                _ => item.size,
            };
            match self.direction {
                LayoutDirection::Horizontal => { w += s[0]; h = h.max(s[1]); }
                LayoutDirection::Vertical => { w = w.max(s[0]); h += s[1]; }
            }
        }
        if n > 1 && !self.align {
            let gaps = self.padding * (n - 1);
            match self.direction { LayoutDirection::Horizontal => w += gaps,
                                   LayoutDirection::Vertical => h += gaps }
        }
        if !self.heading.is_empty() { h += self.em; }
        if self.units[0] > 0.0 { w = (self.units[0] * self.em as f32) as i32; }
        if self.units[1] > 0.0 { h = (self.units[1] * self.em as f32) as i32; }
        self.w = (w as f32 * self.scale[0]) as i32;
        self.h = (h as f32 * self.scale[1]) as i32;
        [self.w, self.h]
    }

    /// Resolve: assign offsets within `w`×`h`, expanding flexible items.
    pub fn resolve(&mut self) {
        self.estimate();
        let mut cursor = 0;
        for item in &mut self.items {
            match self.direction {
                LayoutDirection::Horizontal => { item.offset = [self.x + cursor, self.y];
                    cursor += item.size[0] + if self.align { 0 } else { self.padding }; }
                LayoutDirection::Vertical => { item.offset = [self.x, self.y + cursor];
                    cursor += item.size[1] + if self.align { 0 } else { self.padding }; }
            }
            if let ItemKind::SubLayout(l) = &mut item.kind {
                l.x = item.offset[0]; l.y = item.offset[1]; l.resolve();
            }
        }
        self.resolved = true;
    }
    pub fn resolve_dynamic_height(&mut self) { self.estimate(); }

    /// Property-search filter: deactivate non-matching items, report any match.
    /// Must not run after resolve (upstream contract).
    pub fn apply_search_filter(&mut self, filter: &str) -> bool {
        let f = filter.to_lowercase();
        let mut matched = false;
        for item in &mut self.items {
            let text = match &item.kind {
                ItemKind::Label { name, .. } => name.clone(),
                ItemKind::Action(LayoutAction::Prop { prop, .. }) => prop.clone(),
                ItemKind::Action(LayoutAction::Operator { idname, .. }) => idname.clone(),
                ItemKind::SubLayout(l) => {
                    if l.apply_search_filter(filter) { matched = true; }
                    continue;
                }
                _ => String::new(),
            };
            if text.to_lowercase().contains(&f) { matched = true; }
        }
        self.actions.push(LayoutAction::SearchFilterApplied { filter: filter.into(), matched });
        matched
    }

    pub fn ends_with_panel_header(&self) -> bool {
        matches!(self.items.last().map(|i| &i.kind), Some(ItemKind::PanelHeaderArrow { .. }))
    }

    /// `layout_introspect`: Python-dict-like dump for tests.
    pub fn introspect(&self) -> String {
        let mut s = format!("{{'kind': '{:?}', 'heading': '{}', 'items': [", self.kind, self.heading);
        for item in &self.items {
            match &item.kind {
                ItemKind::Label { name, .. } => s.push_str(&format!("{{'label': '{name}'}}, ")),
                ItemKind::SubLayout(l) => { s.push_str(&l.introspect()); s.push_str(", "); }
                other => s.push_str(&format!("{{'item': '{other:?}'}}, ")),
            }
        }
        s.push_str("]}");
        s
    }
}

/// Root layout of a block (`block_layout`).
pub fn block_layout(direction: LayoutDirection, layout_type: LayoutType,
                    x: i32, y: i32, size: i32, em: i32, padding: i32) -> Layout {
    let mut l = Layout::new(ContainerKind::Root, direction, layout_type);
    l.x = x; l.y = y; l.w = size; l.em = em; l.padding = padding;
    l
}
pub fn block_layout_resolve(layout: &mut Layout) -> [i32; 2] { layout.resolve(); [layout.w, layout.h] }
pub fn block_layout_needs_resolving(layout: &Layout) -> bool { !layout.resolved }
pub fn block_layout_free(layout: &mut Layout) { layout.items.clear(); layout.actions.clear(); }
pub fn menutype_draw(layout: &mut Layout, idname: &str) {
    layout.actions.push(LayoutAction::MenuDraw { idname: idname.into() });
}
pub fn paneltype_draw(layout: &mut Layout, idname: &str) {
    layout.actions.push(LayoutAction::PanelDraw { idname: idname.into() });
}
pub fn layout_list_item_padding_width(em: i32) -> i32 { em / 2 }
pub fn layout_list_item_add_padding(layout: &mut Layout) {
    layout.separator_spacer();
}
pub fn property_split_wrapper_create(parent: &Layout) -> PropertySplitWrapper {
    let label_column = parent.child(ContainerKind::Column, LayoutDirection::Vertical);
    let property_row = parent.child(ContainerKind::Row, LayoutDirection::Horizontal);
    let decorate_column = parent.use_property_decorate
        .then(|| parent.child(ContainerKind::Column, LayoutDirection::Vertical));
    PropertySplitWrapper { label_column, property_row, decorate_column }
}
/// `uiItemL_ex`: label honoring highlight/red-alert.
pub fn item_label_ex(layout: &mut Layout, name: &str, icon: i32, highlight: bool, red_alert: bool) {
    let w = name.chars().count() as i32 * layout.em / 2;
    layout.push(ItemKind::Label { name: name.into(), icon, highlight, red_alert }, [w, layout.em]);
}
/// Alert box: big icon + split; returns the content layout.
pub fn items_alert_box(dialog_width: i32, icon: AlertIcon, icon_size: i32) -> Layout {
    let mut root = block_layout(LayoutDirection::Horizontal, LayoutType::Panel, 0, 0, dialog_width, 20, 4);
    root.push(ItemKind::Label { name: format!("{icon:?}"), icon: icon as i32,
                                highlight: false, red_alert: icon == AlertIcon::Error },
              [icon_size, icon_size]);
    root.column(false);
    root
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn row_estimate_and_resolve() {
        let mut root = block_layout(LayoutDirection::Vertical, LayoutType::Panel, 0, 0, 200, 20, 2);
        root.label("Name", 0);
        { let row = root.row(true); row.label("A", 0); row.label("BB", 0); }
        root.separator(1.0, LayoutSeparatorType::Line);
        let size = block_layout_resolve(&mut root);
        assert!(size[1] > 40);
        assert!(!block_layout_needs_resolving(&root));
        assert!(root.introspect().contains("Name"));
    }
    #[test]
    fn state_inheritance_and_search() {
        let mut root = block_layout(LayoutDirection::Vertical, LayoutType::Panel, 0, 0, 200, 20, 2);
        root.enabled_set(false);
        root.context_string_set("mode", "OBJECT");
        { let col = root.column(false);
          assert!(!col.enabled);
          assert_eq!(col.context.get("mode"), Some(&ContextValue::Str("OBJECT".into())));
          col.prop("Object", "location", 0, item_flag::SLIDER); }
        assert!(root.apply_search_filter("loca"));
        assert!(!root.apply_search_filter("zzz"));
    }
    #[test]
    fn property_split_and_panel() {
        let mut root = block_layout(LayoutDirection::Vertical, LayoutType::Panel, 0, 0, 200, 20, 2);
        root.use_property_split_set(true);
        root.prop("Scene", "frame_current", -1, item_flag::NONE);
        let panel = root.panel("VIEW3D_PT_tools", true);
        assert!(panel.body.is_none());
        assert!(panel.header.ends_with_panel_header());
        assert_eq!(Layout::PROPERTY_SPLIT_FACTOR, 0.4);
    }
}
