// UI layout engine: the `Layout` tree (rows, columns, flows, grid
// flow, boxes, splits, overlap, radial/pie, panels), item creation
// for properties/operators/menus/labels, and the estimate/resolve
// passes that assign every button its rectangle.
//
// Buttons are stand-ins recording what would be created in a block;
// RNA property access, operator lookup and menu/panel type drawing
// are recorded as actions. The sizing arithmetic — `item_fit`,
// text/icon width estimation, row/column/flow/grid/split/radial
// resolution, property-split and decorator insertion, enum
// expansion, search filtering and introspection — follows upstream.

pub const ORIGINAL_PATH: &str = "source/blender/editors/interface/interface_layout.cc";
pub const ORIGINAL_LINES: u32 = 6696;
pub const STATUS: &str =
    "written-partial: live RNA property/button creation, operator/menu/panel type lookup and draw callbacks, block management";

use std::collections::HashMap;

/// Maximum button name length (`UI_MAX_NAME_STR`).
pub const MAX_NAME_STR: usize = 128;
/// Default unit sizes at scale 1 (`UI_UNIT_X/Y` stand-ins).
pub const UNIT_X: i32 = 20;
pub const UNIT_Y: i32 = 20;

/// Layout root kinds (`LayoutType`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayoutType {
    Panel,
    Header,
    Menu,
    PieMenu,
    Popover,
}

/// Item kinds (`ItemType` upstream).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemType {
    Button,
    LayoutRow,
    LayoutPanelHeader,
    LayoutPanelBody,
    LayoutColumn,
    LayoutColumnFlow,
    LayoutRowFlow,
    LayoutGridFlow,
    LayoutBox,
    LayoutAbsolute,
    LayoutSplit,
    LayoutOverlap,
    LayoutRadial,
    LayoutRoot,
}

/// Internal item flag bits (`ItemInternalFlag`).
pub mod item_internal_flag {
    pub const AUTO_FIXED_SIZE: u8 = 1 << 0;
    pub const FIXED_SIZE: u8 = 1 << 1;
    pub const BOX_ITEM: u8 = 1 << 2;
    pub const PROP_SEP: u8 = 1 << 3;
    pub const INSIDE_PROP_SEP: u8 = 1 << 4;
    pub const PROP_DECORATE: u8 = 1 << 5;
    pub const PROP_DECORATE_NO_PAD: u8 = 1 << 6;
}

/// Layout alignment (`LayoutAlign`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayoutAlign {
    Expand,
    Left,
    Center,
    Right,
}

/// Layout direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayoutDirection {
    Horizontal,
    Vertical,
}

/// Emboss style.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EmbossType {
    Normal,
    None,
    Pulldown,
    RadialMenu,
}

/// Operator call context.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpCallContext {
    InvokeDefault,
    InvokeRegionWin,
    InvokeRegionChannels,
    InvokeRegionPreview,
    InvokeArea,
    InvokeScreen,
    ExecDefault,
    ExecRegionWin,
    ExecArea,
    ExecScreen,
}

/// Separator kinds (`LayoutSeparatorType`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeparatorType {
    Auto,
    Line,
    Space,
}

/// Button kinds created by layout items.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayoutButtonKind {
    Label,
    Operator,
    Property,
    Menu,
    Popover,
    Separator,
    SeparatorLine,
    Progress,
    Decorator,
    TextBox,
    Search,
    Image,
    Link,
    PanelHeaderArrow,
    RoundBox,
    Disabled,
}

/// Rectangle assigned by resolve.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Rect {
    pub fn xmax(&self) -> i32 {
        self.x + self.w
    }
    pub fn ymax(&self) -> i32 {
        self.y + self.h
    }
}

/// Button stand-in created by a layout item.
#[derive(Debug, Clone, PartialEq)]
pub struct LayoutButton {
    pub kind: LayoutButtonKind,
    pub label: String,
    pub icon: i32,
    pub rect: Rect,
    /// Requested size before resolve (estimate input).
    pub requested_w: i32,
    pub requested_h: i32,
    pub enabled: bool,
    pub active: bool,
    pub emboss: EmbossType,
    /// Operator idname / menu idname / property path, by kind.
    pub target: Option<String>,
    /// Enum value for expanded enum buttons.
    pub enum_value: Option<i32>,
    pub tooltip: Option<String>,
    /// Hidden by search filtering.
    pub search_hidden: bool,
    /// Pie direction index for radial layouts (0..8).
    pub pie_dir: Option<usize>,
}

impl LayoutButton {
    pub fn new(kind: LayoutButtonKind, label: &str, icon: i32) -> Self {
        Self {
            kind,
            label: label.to_string(),
            icon,
            rect: Rect::default(),
            requested_w: 0,
            requested_h: UNIT_Y,
            enabled: true,
            active: false,
            emboss: EmbossType::Normal,
            target: None,
            enum_value: None,
            tooltip: None,
            search_hidden: false,
            pie_dir: None,
        }
    }
}

/// Recorded layout side effects (RNA/operator/menu resolution).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LayoutAction {
    UnknownOperator(String),
    UnknownMenu(String),
    UnknownPanel(String),
    DrawMenuType(String),
    DrawPanelType(String),
    SetProperty { path: String, value: String },
    OpenUrl(String),
}

/// Context store values (`bContextStore` stand-in).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ContextValue {
    Pointer(String),
    Text(String),
    Int(i64),
}

/// Grid-flow parameters (`LayoutItemGridFlow` fields).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GridFlowParams {
    pub row_major: bool,
    pub even_columns: bool,
    pub even_rows: bool,
    /// Positive: fixed columns. Zero: automatic. Negative: automatic
    /// in multiples of the absolute value.
    pub columns_len: i32,
}

impl Default for GridFlowParams {
    fn default() -> Self {
        Self {
            row_major: false,
            even_columns: false,
            even_rows: false,
            columns_len: 0,
        }
    }
}

/// One item in a layout: a button or a sub-layout.
#[derive(Debug, Clone, PartialEq)]
pub enum Item {
    Button(LayoutButton),
    Layout(Box<Layout>),
}

impl Item {
    pub fn size(&self) -> (i32, i32) {
        match self {
            Item::Button(button) => (button.rect.w, button.rect.h),
            Item::Layout(layout) => (layout.w, layout.h),
        }
    }
    pub fn is_button(&self) -> bool {
        matches!(self, Item::Button(_))
    }
}

/// A layout node.
#[derive(Debug, Clone, PartialEq)]
pub struct Layout {
    pub item_type: ItemType,
    pub items: Vec<Item>,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub space: i32,
    pub align: bool,
    pub alignment: LayoutAlign,
    pub enabled: bool,
    pub active: bool,
    pub alert: bool,
    pub scale_x: f32,
    pub scale_y: f32,
    pub emboss: EmbossType,
    pub operator_context: OpCallContext,
    pub heading: String,
    pub fixed_size: bool,
    pub variable_size: bool,
    pub internal_flag: u8,
    /// Inherited property-split / decorate settings (`None` = inherit
    /// default: split off, decorate on when split).
    pub use_property_split: Option<bool>,
    pub use_property_decorate: Option<bool>,
    pub activate_init: bool,
    /// Unit sizes inherited from the root.
    pub unit_x: i32,
    pub unit_y: i32,
    pub root_type: LayoutType,
    /// Flow: items per column (column flow) / per row.
    pub flow_number: i32,
    pub grid_flow: GridFlowParams,
    /// Split percentage (0..1) for the first column.
    pub split_percentage: f32,
    /// Panel header/body open state.
    pub panel_open: bool,
    pub context: HashMap<String, ContextValue>,
    pub actions: Vec<LayoutAction>,
}

impl Layout {
    pub fn new(item_type: ItemType) -> Self {
        Self {
            item_type,
            items: Vec::new(),
            x: 0,
            y: 0,
            w: 0,
            h: 0,
            space: 0,
            align: false,
            alignment: LayoutAlign::Expand,
            enabled: true,
            active: true,
            alert: false,
            scale_x: 1.0,
            scale_y: 1.0,
            emboss: EmbossType::Normal,
            operator_context: OpCallContext::InvokeDefault,
            heading: String::new(),
            fixed_size: false,
            variable_size: false,
            internal_flag: 0,
            use_property_split: None,
            use_property_decorate: None,
            activate_init: false,
            unit_x: UNIT_X,
            unit_y: UNIT_Y,
            root_type: LayoutType::Panel,
            flow_number: 0,
            grid_flow: GridFlowParams::default(),
            split_percentage: 0.5,
            panel_open: true,
            context: HashMap::new(),
            actions: Vec::new(),
        }
    }

    fn child(&mut self, item_type: ItemType) -> &mut Layout {
        let mut layout = Layout::new(item_type);
        layout.unit_x = self.unit_x;
        layout.unit_y = self.unit_y;
        layout.root_type = self.root_type;
        layout.enabled = self.enabled;
        layout.active = self.active;
        layout.alert = self.alert;
        layout.scale_x = self.scale_x;
        layout.scale_y = self.scale_y;
        layout.emboss = self.emboss;
        layout.operator_context = self.operator_context;
        layout.use_property_split = self.use_property_split;
        layout.use_property_decorate = self.use_property_decorate;
        layout.context = self.context.clone();
        self.items.push(Item::Layout(Box::new(layout)));
        match self.items.last_mut() {
            Some(Item::Layout(layout)) => layout,
            _ => unreachable!(),
        }
    }

    /// `Layout::row`.
    pub fn row(&mut self, align: bool) -> &mut Layout {
        let layout = self.child(ItemType::LayoutRow);
        layout.align = align;
        layout.space = if align { 0 } else { 4 };
        layout
    }

    pub fn row_with_heading(&mut self, align: bool, heading: &str) -> &mut Layout {
        let layout = self.row(align);
        layout.heading = heading.to_string();
        layout
    }

    /// `Layout::column`.
    pub fn column(&mut self, align: bool) -> &mut Layout {
        let layout = self.child(ItemType::LayoutColumn);
        layout.align = align;
        layout.space = if align { 0 } else { 4 };
        layout
    }

    pub fn column_with_heading(&mut self, align: bool, heading: &str) -> &mut Layout {
        let layout = self.column(align);
        layout.heading = heading.to_string();
        layout
    }

    /// `Layout::column_flow`: `number` items per column (0 = auto).
    pub fn column_flow(&mut self, number: i32, align: bool) -> &mut Layout {
        let layout = self.child(ItemType::LayoutColumnFlow);
        layout.align = align;
        layout.flow_number = number;
        layout.space = if align { 0 } else { 4 };
        layout
    }

    /// `Layout::grid_flow`.
    pub fn grid_flow(
        &mut self,
        row_major: bool,
        even_columns: bool,
        even_rows: bool,
        columns_len: i32,
        align: bool,
    ) -> &mut Layout {
        let layout = self.child(ItemType::LayoutGridFlow);
        layout.align = align;
        layout.grid_flow = GridFlowParams {
            row_major,
            even_columns,
            even_rows,
            columns_len,
        };
        layout.space = if align { 0 } else { 4 };
        layout
    }

    /// `Layout::box`: a column inside a round box.
    pub fn box_layout(&mut self) -> &mut Layout {
        let layout = self.child(ItemType::LayoutBox);
        layout.space = 4;
        layout.internal_flag |= item_internal_flag::BOX_ITEM;
        layout
    }

    /// `Layout::list_box`: box with list padding.
    pub fn list_box(&mut self) -> &mut Layout {
        let layout = self.box_layout();
        layout.space = 2;
        layout
    }

    /// `Layout::absolute`: children keep their own positions.
    pub fn absolute(&mut self, align: bool) -> &mut Layout {
        let layout = self.child(ItemType::LayoutAbsolute);
        layout.align = align;
        layout
    }

    /// `Layout::overlap`: children share the same rectangle.
    pub fn overlap(&mut self) -> &mut Layout {
        self.child(ItemType::LayoutOverlap)
    }

    /// `Layout::split`: two columns divided by percentage.
    pub fn split(&mut self, percentage: f32, align: bool) -> &mut Layout {
        let layout = self.child(ItemType::LayoutSplit);
        layout.align = align;
        layout.split_percentage = percentage.clamp(0.0, 1.0);
        layout.space = if align { 0 } else { 8 };
        layout
    }

    /// `Layout::menu_pie`: radial layout.
    pub fn menu_pie(&mut self) -> &mut Layout {
        self.child(ItemType::LayoutRadial)
    }

    pub fn local_direction(&self) -> LayoutDirection {
        match self.item_type {
            ItemType::LayoutRoot
            | ItemType::LayoutRow
            | ItemType::LayoutOverlap
            | ItemType::LayoutPanelHeader
            | ItemType::LayoutGridFlow => LayoutDirection::Horizontal,
            _ => LayoutDirection::Vertical,
        }
    }

    pub fn use_property_split(&self) -> bool {
        self.use_property_split.unwrap_or(false)
    }

    pub fn use_property_decorate(&self) -> bool {
        self.use_property_decorate.unwrap_or(true)
    }

    pub fn set_use_property_split(&mut self, value: bool) {
        self.use_property_split = Some(value);
        if value {
            self.internal_flag |= item_internal_flag::PROP_SEP;
        } else {
            self.internal_flag &= !item_internal_flag::PROP_SEP;
        }
    }

    pub fn set_use_property_decorate(&mut self, value: bool) {
        self.use_property_decorate = Some(value);
        if value {
            self.internal_flag |= item_internal_flag::PROP_DECORATE;
        } else {
            self.internal_flag &= !item_internal_flag::PROP_DECORATE;
        }
    }

    /* ---------------- context store ---------------- */

    pub fn context_ptr_set(&mut self, name: &str, pointer: &str) {
        self.context
            .insert(name.to_string(), ContextValue::Pointer(pointer.to_string()));
    }

    pub fn context_ptr_get(&self, name: &str) -> Option<&str> {
        match self.context.get(name) {
            Some(ContextValue::Pointer(pointer)) => Some(pointer),
            _ => None,
        }
    }

    pub fn context_string_set(&mut self, name: &str, value: &str) {
        self.context
            .insert(name.to_string(), ContextValue::Text(value.to_string()));
    }

    pub fn context_string_get(&self, name: &str) -> Option<&str> {
        match self.context.get(name) {
            Some(ContextValue::Text(value)) => Some(value),
            _ => None,
        }
    }

    pub fn context_int_set(&mut self, name: &str, value: i64) {
        self.context
            .insert(name.to_string(), ContextValue::Int(value));
    }

    pub fn context_int_get(&self, name: &str) -> Option<i64> {
        match self.context.get(name) {
            Some(ContextValue::Int(value)) => Some(*value),
            _ => None,
        }
    }

    pub fn context_copy(&mut self, other: &HashMap<String, ContextValue>) {
        for (name, value) in other {
            self.context.insert(name.clone(), value.clone());
        }
    }

    /* ---------------- item creation ---------------- */

    fn add_button(&mut self, mut button: LayoutButton) -> usize {
        button.enabled = self.enabled;
        button.active = self.active;
        button.emboss = self.emboss;
        if button.requested_w == 0 {
            button.requested_w = text_icon_width(self, &button.label, button.icon, false);
        }
        if button.requested_h == 0 {
            button.requested_h = self.unit_y;
        }
        button.rect.w = button.requested_w;
        button.rect.h = button.requested_h;
        self.items.push(Item::Button(button));
        self.items.len() - 1
    }

    /// `Layout::label`.
    pub fn label(&mut self, name: &str, icon: i32) -> usize {
        self.add_button(LayoutButton::new(LayoutButtonKind::Label, name, icon))
    }

    /// `Layout::label_multiline`: wrap to `max_lines` lines; height
    /// grows per line.
    pub fn label_multiline(&mut self, text: &str, icon: i32, max_lines: usize) -> usize {
        let lines = wrap_text_lines(text, 40, max_lines.max(1));
        let mut button = LayoutButton::new(LayoutButtonKind::Label, &lines.join("\n"), icon);
        button.requested_h = self.unit_y * lines.len().max(1) as i32;
        self.add_button(button)
    }

    /// `Layout::label_markdown`: plain label after stripping the
    /// simplest markdown markers.
    pub fn label_markdown(&mut self, text: &str) -> usize {
        let stripped: String = text.chars().filter(|c| *c != '*' && *c != '`').collect();
        self.label(&stripped, 0)
    }

    /// Disabled placeholder for an unknown operator/menu
    /// (`item_disabled`).
    pub fn item_disabled(&mut self, name: &str) -> usize {
        let mut button = LayoutButton::new(LayoutButtonKind::Disabled, name, 0);
        button.enabled = false;
        self.add_button(button)
    }

    /// `Layout::op` (operator button). Unknown operators (not in
    /// `known_operators`) become disabled placeholders and record a
    /// warning action, as upstream.
    pub fn op(&mut self, opname: &str, name: Option<&str>, icon: i32, known: bool) -> usize {
        if !known {
            self.actions
                .push(LayoutAction::UnknownOperator(opname.to_string()));
            return self.item_disabled(name.unwrap_or(opname));
        }
        let mut button = LayoutButton::new(
            LayoutButtonKind::Operator,
            name.unwrap_or(opname),
            icon,
        );
        button.target = Some(opname.to_string());
        self.add_button(button)
    }

    /// `Layout::menu` by idname.
    pub fn menu(&mut self, menuname: &str, name: Option<&str>, icon: i32, known: bool) -> usize {
        if !known {
            self.actions
                .push(LayoutAction::UnknownMenu(menuname.to_string()));
            return self.item_disabled(name.unwrap_or(menuname));
        }
        let mut button = LayoutButton::new(LayoutButtonKind::Menu, name.unwrap_or(menuname), icon);
        button.target = Some(menuname.to_string());
        button.emboss = EmbossType::Pulldown;
        self.add_button(button)
    }

    /// `Layout::menu_contents`: draw the menu type's contents inline
    /// (recorded; returns a sub-layout to fill).
    pub fn menu_contents(&mut self, menuname: &str, known: bool) -> &mut Layout {
        if known {
            self.actions
                .push(LayoutAction::DrawMenuType(menuname.to_string()));
        } else {
            self.actions
                .push(LayoutAction::UnknownMenu(menuname.to_string()));
        }
        self.column(false)
    }

    /// `Layout::popover`.
    pub fn popover(&mut self, panelname: &str, name: Option<&str>, icon: i32) -> usize {
        let mut button =
            LayoutButton::new(LayoutButtonKind::Popover, name.unwrap_or(panelname), icon);
        button.target = Some(panelname.to_string());
        self.add_button(button)
    }

    /// `Layout::separator`: space scaled by `factor`; line separators
    /// draw a rule.
    pub fn separator(&mut self, factor: f32, separator_type: SeparatorType) -> usize {
        let kind = match separator_type {
            SeparatorType::Line => LayoutButtonKind::SeparatorLine,
            _ => LayoutButtonKind::Separator,
        };
        let mut button = LayoutButton::new(kind, "", 0);
        let base = match self.local_direction() {
            LayoutDirection::Horizontal => self.unit_x,
            LayoutDirection::Vertical => self.unit_y / 2,
        };
        let size = (base as f32 * factor) as i32;
        match self.local_direction() {
            LayoutDirection::Horizontal => {
                button.requested_w = size;
                button.requested_h = self.unit_y;
            }
            LayoutDirection::Vertical => {
                button.requested_w = self.unit_x;
                button.requested_h = size.max(1);
            }
        }
        self.add_button(button)
    }

    /// `Layout::separator_spacer`: flexible spacer.
    pub fn separator_spacer(&mut self) -> usize {
        let mut button = LayoutButton::new(LayoutButtonKind::Separator, "", 0);
        button.requested_w = self.unit_x;
        button.requested_h = self.unit_y;
        self.add_button(button)
    }

    /// `Layout::progress_indicator`.
    pub fn progress_indicator(&mut self, text: &str, factor: f32) -> usize {
        let mut button = LayoutButton::new(LayoutButtonKind::Progress, text, 0);
        button.tooltip = Some(format!("{:.0}%", factor.clamp(0.0, 1.0) * 100.0));
        self.add_button(button)
    }

    /// `Layout::link`.
    pub fn link(&mut self, url: &str, name: &str, icon: i32) -> usize {
        let mut button = LayoutButton::new(LayoutButtonKind::Link, name, icon);
        button.target = Some(url.to_string());
        button.tooltip = Some(url.to_string());
        self.add_button(button)
    }

    /// `Layout::image`.
    pub fn image(&mut self, key: &str, width: i32, height: i32) -> usize {
        let mut button = LayoutButton::new(LayoutButtonKind::Image, key, 0);
        button.requested_w = width;
        button.requested_h = height;
        self.add_button(button)
    }

    /// `Layout::textbox`.
    pub fn textbox(&mut self, text: &str) -> usize {
        let mut button = LayoutButton::new(LayoutButtonKind::TextBox, text, 0);
        button.requested_h = self.unit_y * 3;
        self.add_button(button)
    }

    /// `Layout::decorator`: keyframe/status decorator button.
    pub fn decorator(&mut self, property_path: &str) -> usize {
        let mut button = LayoutButton::new(LayoutButtonKind::Decorator, "", 0);
        button.target = Some(property_path.to_string());
        button.requested_w = self.unit_x;
        button.requested_h = self.unit_y;
        self.add_button(button)
    }

    /// Property item options.
    pub fn prop(&mut self, options: &PropOptions) -> usize {
        // Heading label for rows/columns with a heading.
        if !self.heading.is_empty() {
            let heading = std::mem::take(&mut self.heading);
            self.label(&item_name_add_colon(&heading), 0);
        }
        if self.use_property_split() && !options.is_boolean {
            // Split layout: label column | button column (+ decorator).
            let split = self.split(0.4, true);
            split.internal_flag |= item_internal_flag::PROP_SEP;
            let label_text = options
                .name
                .clone()
                .unwrap_or_else(|| options.property_name.clone());
            {
                let label_col = split.column(true);
                label_col.internal_flag |= item_internal_flag::INSIDE_PROP_SEP;
                label_col.alignment = LayoutAlign::Right;
                let mut label = LayoutButton::new(LayoutButtonKind::Label, &label_text, 0);
                label.requested_w = text_icon_width(label_col, &label_text, 0, true);
                label_col.add_button(label);
            }
            let decorate = split.use_property_decorate() && options.decoratable;
            {
                let button_col = split.row(true);
                button_col.internal_flag |= item_internal_flag::INSIDE_PROP_SEP;
                let mut button = LayoutButton::new(
                    LayoutButtonKind::Property,
                    options.name.as_deref().unwrap_or(""),
                    options.icon,
                );
                button.target = Some(options.path.clone());
                button_col.add_button(button);
                if decorate {
                    button_col.decorator(&options.path);
                }
            }
            return self.items.len() - 1;
        }
        let mut button = LayoutButton::new(
            LayoutButtonKind::Property,
            options
                .name
                .as_deref()
                .unwrap_or(&options.property_name),
            options.icon,
        );
        button.target = Some(options.path.clone());
        if options.expand {
            button.requested_w = self.unit_x * 10;
        }
        self.add_button(button)
    }

    /// Array property: one button per element in an aligned row
    /// (`item_array`), or a single color button for color arrays.
    pub fn prop_array(&mut self, options: &PropOptions, array_length: usize) -> usize {
        if options.is_color {
            return self.prop(options);
        }
        let row = self.row(true);
        for index in 0..array_length {
            let mut button = LayoutButton::new(LayoutButtonKind::Property, "", options.icon);
            button.target = Some(format!("{}[{}]", options.path, index));
            button.enum_value = Some(index as i32);
            row.add_button(button);
        }
        self.items.len() - 1
    }

    /// Expanded enum property (`item_enum_expand`): a row (or column
    /// when `vertical`) of toggle buttons, active one highlighted.
    pub fn prop_enum_expand(
        &mut self,
        options: &PropOptions,
        items: &[EnumItem],
        current_value: i32,
        vertical: bool,
    ) -> usize {
        let layout = if vertical {
            self.column(true)
        } else {
            self.row(true)
        };
        for item in items {
            if item.is_separator {
                layout.separator(0.5, SeparatorType::Space);
                continue;
            }
            let mut button =
                LayoutButton::new(LayoutButtonKind::Property, &item.name, item.icon);
            button.target = Some(options.path.clone());
            button.enum_value = Some(item.value);
            button.active = item.value == current_value;
            button.tooltip = item.description.clone();
            layout.add_button(button);
        }
        self.items.len() - 1
    }

    /// Enum as tabs (`item_enum_expand_tabs` / `prop_tabs_enum`).
    pub fn prop_tabs_enum(
        &mut self,
        options: &PropOptions,
        items: &[EnumItem],
        current_value: i32,
    ) -> usize {
        self.prop_enum_expand(options, items, current_value, false)
    }

    /// Operator with enum items expanded (`op_enum`).
    pub fn op_enum(
        &mut self,
        opname: &str,
        items: &[EnumItem],
        vertical: bool,
        known: bool,
    ) -> usize {
        if !known {
            self.actions
                .push(LayoutAction::UnknownOperator(opname.to_string()));
            return self.item_disabled(opname);
        }
        let layout = if vertical {
            self.column(true)
        } else {
            self.row(true)
        };
        for item in items {
            let mut button =
                LayoutButton::new(LayoutButtonKind::Operator, &item.name, item.icon);
            button.target = Some(opname.to_string());
            button.enum_value = Some(item.value);
            layout.add_button(button);
        }
        self.items.len() - 1
    }

    /// `Layout::prop_search`.
    pub fn prop_search(&mut self, options: &PropOptions) -> usize {
        let mut button = LayoutButton::new(
            LayoutButtonKind::Search,
            options.name.as_deref().unwrap_or(&options.property_name),
            options.icon,
        );
        button.target = Some(options.path.clone());
        self.add_button(button)
    }

    /// Panel header arrow (`panel_header_arrow`).
    pub fn panel_header_arrow(&mut self, is_open: bool) -> usize {
        let mut button = LayoutButton::new(
            LayoutButtonKind::PanelHeaderArrow,
            if is_open { "v" } else { ">" },
            0,
        );
        button.requested_w = self.unit_x;
        self.add_button(button)
    }

    /// `Layout::panel_prop` / `Layout::panel`: create a panel header
    /// and body; returns the body layout to fill. Closed panels keep
    /// the body but resolve it to zero height.
    pub fn panel(&mut self, idname: &str, label: &str, default_closed: bool) -> &mut Layout {
        {
            let header = self.child(ItemType::LayoutPanelHeader);
            header.panel_open = !default_closed;
            header.space = 2;
            header.panel_header_arrow(!default_closed);
            header.label(label, 0);
            header.actions.push(LayoutAction::DrawPanelType(idname.to_string()));
        }
        let body = self.child(ItemType::LayoutPanelBody);
        body.panel_open = !default_closed;
        body.space = 4;
        body
    }

    /// Alert box (`uiItemsAlertBox`): icon + wrapped message in a box.
    pub fn alert_box(&mut self, message: &str, icon: i32) -> &mut Layout {
        let layout = self.box_layout();
        layout.label(message, icon);
        layout
    }

    /* ---------------- estimate / resolve ---------------- */

    /// Estimate this layout's size from its items (`layout_estimate`).
    pub fn estimate(&mut self) -> (i32, i32) {
        for item in &mut self.items {
            if let Item::Layout(layout) = item {
                layout.estimate();
            }
        }
        let sizes: Vec<(i32, i32)> = self
            .items
            .iter()
            .map(|item| match item {
                Item::Button(button) => (button.requested_w, button.requested_h),
                Item::Layout(layout) => (layout.w, layout.h),
            })
            .collect();
        let (w, h) = match self.item_type {
            ItemType::LayoutRow
            | ItemType::LayoutPanelHeader
            | ItemType::LayoutRoot
            | ItemType::LayoutRadial => {
                let w: i32 = sizes.iter().map(|s| s.0).sum::<i32>()
                    + self.space * sizes.len().saturating_sub(1) as i32;
                let h = sizes.iter().map(|s| s.1).max().unwrap_or(0);
                (w, h)
            }
            ItemType::LayoutColumn | ItemType::LayoutBox => {
                let w = sizes.iter().map(|s| s.0).max().unwrap_or(0);
                let h: i32 = sizes.iter().map(|s| s.1).sum::<i32>()
                    + self.space * sizes.len().saturating_sub(1) as i32;
                let pad = if self.item_type == ItemType::LayoutBox {
                    self.space * 2
                } else {
                    0
                };
                (w + pad, h + pad)
            }
            ItemType::LayoutPanelBody => {
                if !self.panel_open {
                    (sizes.iter().map(|s| s.0).max().unwrap_or(0), 0)
                } else {
                    let w = sizes.iter().map(|s| s.0).max().unwrap_or(0);
                    let h: i32 = sizes.iter().map(|s| s.1).sum::<i32>()
                        + self.space * sizes.len().saturating_sub(1) as i32;
                    (w, h)
                }
            }
            ItemType::LayoutColumnFlow | ItemType::LayoutRowFlow => {
                let (columns, rows) = self.flow_dimensions(sizes.len());
                let col_w = sizes.iter().map(|s| s.0).max().unwrap_or(0);
                let row_h = sizes.iter().map(|s| s.1).max().unwrap_or(0);
                (
                    col_w * columns as i32 + self.space * columns.saturating_sub(1) as i32,
                    row_h * rows as i32 + self.space * rows.saturating_sub(1) as i32,
                )
            }
            ItemType::LayoutGridFlow => {
                let (columns, rows, col_widths, row_heights) = self.grid_flow_compute(&sizes);
                let _ = (columns, rows);
                (
                    col_widths.iter().sum::<i32>()
                        + self.space * col_widths.len().saturating_sub(1) as i32,
                    row_heights.iter().sum::<i32>()
                        + self.space * row_heights.len().saturating_sub(1) as i32,
                )
            }
            ItemType::LayoutSplit => {
                let w: i32 = sizes.iter().map(|s| s.0).sum::<i32>() + self.space;
                let h = sizes.iter().map(|s| s.1).max().unwrap_or(0);
                (w, h)
            }
            ItemType::LayoutOverlap | ItemType::LayoutAbsolute => {
                let w = sizes.iter().map(|s| s.0).max().unwrap_or(0);
                let h = sizes.iter().map(|s| s.1).max().unwrap_or(0);
                (w, h)
            }
            ItemType::Button => (0, 0),
        };
        // Scale applies to the whole layout.
        self.w = (w as f32 * self.scale_x) as i32;
        self.h = (h as f32 * self.scale_y) as i32;
        (self.w, self.h)
    }

    fn flow_dimensions(&self, item_count: usize) -> (usize, usize) {
        if item_count == 0 {
            return (0, 0);
        }
        let per_column = if self.flow_number > 0 {
            self.flow_number as usize
        } else {
            // Automatic: roughly square.
            (item_count as f32).sqrt().ceil() as usize
        };
        let columns = item_count.div_ceil(per_column.max(1));
        let rows = item_count.div_ceil(columns.max(1));
        (columns, rows)
    }

    /// Grid-flow column/row computation (`litem_grid_flow_compute`).
    fn grid_flow_compute(
        &self,
        sizes: &[(i32, i32)],
    ) -> (usize, usize, Vec<i32>, Vec<i32>) {
        let count = sizes.len();
        if count == 0 {
            return (0, 0, Vec::new(), Vec::new());
        }
        let columns = if self.grid_flow.columns_len > 0 {
            (self.grid_flow.columns_len as usize).min(count)
        } else if self.grid_flow.columns_len < 0 {
            let multiple = (-self.grid_flow.columns_len) as usize;
            let auto = (count as f32).sqrt().ceil() as usize;
            auto.div_ceil(multiple) * multiple
        } else {
            (count as f32).sqrt().ceil() as usize
        }
        .max(1);
        let rows = count.div_ceil(columns);
        let mut col_widths = vec![0; columns];
        let mut row_heights = vec![0; rows];
        for (index, (w, h)) in sizes.iter().enumerate() {
            let (col, row) = if self.grid_flow.row_major {
                (index % columns, index / columns)
            } else {
                (index / rows, index % rows)
            };
            if col < columns {
                col_widths[col] = col_widths[col].max(*w);
            }
            if row < rows {
                row_heights[row] = row_heights[row].max(*h);
            }
        }
        if self.grid_flow.even_columns {
            let max = col_widths.iter().copied().max().unwrap_or(0);
            col_widths.iter_mut().for_each(|w| *w = max);
        }
        if self.grid_flow.even_rows {
            let max = row_heights.iter().copied().max().unwrap_or(0);
            row_heights.iter_mut().for_each(|h| *h = max);
        }
        (columns, rows, col_widths, row_heights)
    }

    /// Resolve: assign rectangles to this layout and all items
    /// (`layout_resolve`). `w`/`h` are the available size; alignment
    /// decides how extra space is distributed in rows.
    pub fn resolve(&mut self, x: i32, y: i32, w: i32, h: i32) {
        self.x = x;
        self.y = y;
        self.w = w;
        self.h = h;
        match self.item_type {
            ItemType::LayoutRow | ItemType::LayoutPanelHeader | ItemType::LayoutRoot => {
                self.resolve_row(x, y, w, h)
            }
            ItemType::LayoutColumn | ItemType::LayoutPanelBody => {
                self.resolve_column(x, y, w, h)
            }
            ItemType::LayoutBox => {
                let pad = self.space;
                self.resolve_column(x + pad, y + pad, (w - pad * 2).max(0), (h - pad * 2).max(0))
            }
            ItemType::LayoutColumnFlow | ItemType::LayoutRowFlow => {
                self.resolve_flow(x, y, w, h)
            }
            ItemType::LayoutGridFlow => self.resolve_grid_flow(x, y, w, h),
            ItemType::LayoutSplit => self.resolve_split(x, y, w, h),
            ItemType::LayoutOverlap => {
                for item in &mut self.items {
                    place_item(item, x, y, w, h);
                }
            }
            ItemType::LayoutAbsolute => {
                for item in &mut self.items {
                    let (iw, ih) = item_estimated_size(item);
                    let (ix, iy) = match item {
                        Item::Button(button) => (button.rect.x, button.rect.y),
                        Item::Layout(layout) => (layout.x, layout.y),
                    };
                    place_item(item, x + ix, y + iy, iw, ih);
                }
            }
            ItemType::LayoutRadial => self.resolve_radial(x, y, w, h),
            ItemType::Button => {}
        }
    }

    fn resolve_row(&mut self, x: i32, y: i32, w: i32, h: i32) {
        let count = self.items.len();
        if count == 0 {
            return;
        }
        let total_space = self.space * count.saturating_sub(1) as i32;
        let sizes: Vec<(i32, i32)> = self.items.iter().map(item_estimated_size).collect();
        let total_w: i32 = sizes.iter().map(|s| s.0).sum();
        let available = (w - total_space).max(0);
        // Alignment offset for non-expand layouts.
        let mut cursor = x
            + match self.alignment {
                LayoutAlign::Center if total_w < available => (available - total_w) / 2,
                LayoutAlign::Right if total_w < available => available - total_w,
                _ => 0,
            };
        let mut extra_pixel = 0.0f32;
        for (index, item) in self.items.iter_mut().enumerate() {
            let is_last = index + 1 == count;
            let item_w = item_fit(
                sizes[index].0,
                cursor - x,
                total_w,
                available,
                is_last,
                self.alignment,
                &mut extra_pixel,
            );
            let item_h = if self.alignment == LayoutAlign::Expand {
                h
            } else {
                sizes[index].1.min(h)
            };
            place_item(item, cursor, y, item_w.max(0), item_h);
            cursor += item_w.max(0) + self.space;
        }
    }

    fn resolve_column(&mut self, x: i32, y: i32, w: i32, h: i32) {
        if self.item_type == ItemType::LayoutPanelBody && !self.panel_open {
            for item in &mut self.items {
                place_item(item, x, y, w, 0);
            }
            return;
        }
        let count = self.items.len();
        let sizes: Vec<(i32, i32)> = self.items.iter().map(item_estimated_size).collect();
        let total_h: i32 = sizes.iter().map(|s| s.1).sum::<i32>()
            + self.space * count.saturating_sub(1) as i32;
        let mut cursor = y;
        for (index, item) in self.items.iter_mut().enumerate() {
            let mut item_h = sizes[index].1;
            // Last item absorbs leftover height when expanding.
            if index + 1 == count && self.alignment == LayoutAlign::Expand && total_h < h {
                item_h += h - total_h;
            }
            place_item(item, x, cursor, w, item_h);
            cursor += item_h + self.space;
        }
    }

    fn resolve_flow(&mut self, x: i32, y: i32, w: i32, h: i32) {
        let count = self.items.len();
        if count == 0 {
            return;
        }
        let (columns, rows) = self.flow_dimensions(count);
        let sizes: Vec<(i32, i32)> = self.items.iter().map(item_estimated_size).collect();
        let col_w = if columns > 0 {
            (w - self.space * columns.saturating_sub(1) as i32) / columns as i32
        } else {
            w
        };
        let row_h = sizes.iter().map(|s| s.1).max().unwrap_or(self.unit_y);
        let _ = h;
        for (index, item) in self.items.iter_mut().enumerate() {
            let (col, row) = if self.item_type == ItemType::LayoutRowFlow {
                (index % columns.max(1), index / columns.max(1))
            } else {
                (index / rows.max(1), index % rows.max(1))
            };
            place_item(
                item,
                x + col as i32 * (col_w + self.space),
                y + row as i32 * (row_h + self.space),
                col_w,
                row_h,
            );
        }
    }

    fn resolve_grid_flow(&mut self, x: i32, y: i32, w: i32, _h: i32) {
        let sizes: Vec<(i32, i32)> = self.items.iter().map(item_estimated_size).collect();
        let (columns, rows, mut col_widths, row_heights) = self.grid_flow_compute(&sizes);
        if columns == 0 {
            return;
        }
        // Stretch columns to fill the available width when expanding.
        let total_w: i32 = col_widths.iter().sum::<i32>()
            + self.space * columns.saturating_sub(1) as i32;
        if self.alignment == LayoutAlign::Expand && total_w < w {
            let extra = (w - total_w) / columns as i32;
            col_widths.iter_mut().for_each(|width| *width += extra);
        }
        let col_offsets: Vec<i32> = {
            let mut offsets = Vec::new();
            let mut cursor = x;
            for width in &col_widths {
                offsets.push(cursor);
                cursor += width + self.space;
            }
            offsets
        };
        let row_offsets: Vec<i32> = {
            let mut offsets = Vec::new();
            let mut cursor = y;
            for height in &row_heights {
                offsets.push(cursor);
                cursor += height + self.space;
            }
            offsets
        };
        for (index, item) in self.items.iter_mut().enumerate() {
            let (col, row) = if self.grid_flow.row_major {
                (index % columns, index / columns)
            } else {
                (index / rows.max(1), index % rows.max(1))
            };
            if col < columns && row < rows {
                place_item(
                    item,
                    col_offsets[col],
                    row_offsets[row],
                    col_widths[col],
                    row_heights[row],
                );
            }
        }
    }

    fn resolve_split(&mut self, x: i32, y: i32, w: i32, h: i32) {
        let count = self.items.len();
        if count == 0 {
            return;
        }
        let available = (w - self.space * count.saturating_sub(1) as i32).max(0);
        let first_w = (available as f32 * self.split_percentage) as i32;
        let mut cursor = x;
        for (index, item) in self.items.iter_mut().enumerate() {
            let item_w = if count == 1 {
                available
            } else if index == 0 {
                first_w
            } else if index + 1 == count {
                x + w - cursor
            } else {
                (available - first_w) / (count - 1) as i32
            };
            place_item(item, cursor, y, item_w.max(0), h);
            cursor += item_w.max(0) + self.space;
        }
    }

    fn resolve_radial(&mut self, x: i32, y: i32, w: i32, h: i32) {
        // Pie menu: items placed in 8 directions around the center,
        // starting north and going clockwise (upstream radial order:
        // N, NE, E, SE, S, SW, W, NW for the first eight items).
        const DIRECTIONS: [(i32, i32); 8] = [
            (0, 1),
            (1, 1),
            (1, 0),
            (1, -1),
            (0, -1),
            (-1, -1),
            (-1, 0),
            (-1, 1),
        ];
        let center_x = x + w / 2;
        let center_y = y + h / 2;
        let radius_x = (w / 2 - self.unit_x * 2).max(self.unit_x);
        let radius_y = (h / 2 - self.unit_y).max(self.unit_y);
        for (index, item) in self.items.iter_mut().enumerate() {
            let dir = index % 8;
            let (dx, dy) = DIRECTIONS[dir];
            let (iw, ih) = item_estimated_size(item);
            let item_x = center_x + dx * radius_x - iw / 2;
            let item_y = center_y + dy * radius_y - ih / 2;
            if let Item::Button(button) = item {
                button.pie_dir = Some(dir);
            }
            place_item(item, item_x, item_y, iw, ih);
        }
    }

    /* ---------------- tree utilities ---------------- */

    /// All buttons in the tree, depth-first.
    pub fn buttons_recursive(&self) -> Vec<&LayoutButton> {
        let mut result = Vec::new();
        for item in &self.items {
            match item {
                Item::Button(button) => result.push(button),
                Item::Layout(layout) => result.extend(layout.buttons_recursive()),
            }
        }
        result
    }

    /// `item_scale`: multiply scale factors recursively.
    pub fn apply_scale(&mut self, scale: (f32, f32)) {
        self.scale_x *= scale.0;
        self.scale_y *= scale.1;
        for item in &mut self.items {
            if let Item::Layout(layout) = item {
                layout.apply_scale(scale);
            }
        }
    }

    /// `item_align`: set alignment recursively.
    pub fn apply_alignment(&mut self, alignment: LayoutAlign) {
        self.alignment = alignment;
        for item in &mut self.items {
            if let Item::Layout(layout) = item {
                layout.apply_alignment(alignment);
            }
        }
    }

    /// `item_flag`: set/clear an internal flag recursively.
    pub fn apply_internal_flag(&mut self, flag: u8, value: bool) {
        if value {
            self.internal_flag |= flag;
        } else {
            self.internal_flag &= !flag;
        }
        for item in &mut self.items {
            if let Item::Layout(layout) = item {
                layout.apply_internal_flag(flag, value);
            }
        }
    }

    /// Enable/disable recursively (disabled layouts disable items).
    pub fn set_enabled_recursive(&mut self, enabled: bool) {
        self.enabled = enabled;
        for item in &mut self.items {
            match item {
                Item::Button(button) => button.enabled = enabled,
                Item::Layout(layout) => layout.set_enabled_recursive(enabled),
            }
        }
    }

    /// Whether this layout ends with a panel header
    /// (`uiLayoutEndsWithPanelHeader`).
    pub fn ends_with_panel_header(&self) -> bool {
        matches!(
            self.items.last(),
            Some(Item::Layout(layout)) if layout.item_type == ItemType::LayoutPanelHeader
        )
    }

    /// Search filtering (`block_apply_search_filter` over a layout):
    /// buttons not matching the filter (and layouts containing no
    /// match) are tagged hidden. Returns whether anything matched.
    pub fn apply_search_filter(&mut self, search: &str) -> bool {
        if search.is_empty() {
            self.clear_search_filter();
            return true;
        }
        let needle = search.to_lowercase();
        let mut any_match = false;
        for item in &mut self.items {
            match item {
                Item::Button(button) => {
                    let matches = button_matches_search_filter(button, &needle);
                    button.search_hidden = !matches;
                    any_match |= matches;
                }
                Item::Layout(layout) => {
                    any_match |= layout.apply_search_filter(search);
                }
            }
        }
        any_match
    }

    pub fn clear_search_filter(&mut self) {
        for item in &mut self.items {
            match item {
                Item::Button(button) => button.search_hidden = false,
                Item::Layout(layout) => layout.clear_search_filter(),
            }
        }
    }

    /// Introspection dump (`layout_introspect`): indented tree with
    /// item kinds, labels and rectangles.
    pub fn introspect(&self) -> String {
        let mut out = String::new();
        self.introspect_into(&mut out, 0);
        out
    }

    fn introspect_into(&self, out: &mut String, depth: usize) {
        let indent = "  ".repeat(depth);
        out.push_str(&format!(
            "{}{:?} x={} y={} w={} h={}\n",
            indent, self.item_type, self.x, self.y, self.w, self.h
        ));
        for item in &self.items {
            match item {
                Item::Button(button) => {
                    out.push_str(&format!(
                        "{}  {:?} {:?} x={} y={} w={} h={}\n",
                        indent,
                        button.kind,
                        button.label,
                        button.rect.x,
                        button.rect.y,
                        button.rect.w,
                        button.rect.h
                    ));
                }
                Item::Layout(layout) => layout.introspect_into(out, depth + 1),
            }
        }
    }
}

/// Property item creation options.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PropOptions {
    /// Full RNA path, e.g. "location" or "modifiers[\"Bevel\"].width".
    pub path: String,
    pub property_name: String,
    pub name: Option<String>,
    pub icon: i32,
    pub is_boolean: bool,
    pub is_color: bool,
    pub expand: bool,
    pub decoratable: bool,
}

impl PropOptions {
    pub fn new(path: &str, property_name: &str) -> Self {
        Self {
            path: path.to_string(),
            property_name: property_name.to_string(),
            name: None,
            icon: 0,
            is_boolean: false,
            is_color: false,
            expand: false,
            decoratable: true,
        }
    }
}

/// One enum item for expanded enum layouts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnumItem {
    pub value: i32,
    pub name: String,
    pub icon: i32,
    pub description: Option<String>,
    pub is_separator: bool,
}

impl EnumItem {
    pub fn new(value: i32, name: &str) -> Self {
        Self {
            value,
            name: name.to_string(),
            icon: 0,
            description: None,
            is_separator: false,
        }
    }
    pub fn separator() -> Self {
        Self {
            value: 0,
            name: String::new(),
            icon: 0,
            description: None,
            is_separator: true,
        }
    }
}

fn item_estimated_size(item: &Item) -> (i32, i32) {
    match item {
        Item::Button(button) => (button.requested_w, button.requested_h),
        Item::Layout(layout) => (layout.w, layout.h),
    }
}

fn place_item(item: &mut Item, x: i32, y: i32, w: i32, h: i32) {
    match item {
        Item::Button(button) => {
            button.rect = Rect { x, y, w, h };
        }
        Item::Layout(layout) => layout.resolve(x, y, w, h),
    }
}

/// `item_name_add_colon`: append ':' when it fits the name buffer.
pub fn item_name_add_colon(name: &str) -> String {
    if !name.is_empty() && name.len() + 1 < MAX_NAME_STR {
        format!("{name}:")
    } else {
        name.to_string()
    }
}

/// `item_fit`: width of one item in a row. Unlimited space
/// (`available == 0`) or empty content keeps the item size; overflow
/// shrinks proportionally (last item takes the remainder); underflow
/// stretches only when expanding. `extra_pixel` carries fractional
/// remainders between items.
pub fn item_fit(
    item: i32,
    pos: i32,
    all: i32,
    available: i32,
    is_last: bool,
    alignment: LayoutAlign,
    extra_pixel: &mut f32,
) -> i32 {
    if available == 0 || all == 0 {
        return item;
    }
    if all > available {
        if is_last {
            return available - pos;
        }
        let width = *extra_pixel + (item * available) as f32 / all as f32;
        *extra_pixel = width - width as i32 as f32;
        return width as i32;
    }
    if alignment == LayoutAlign::Expand {
        if is_last {
            return available - pos;
        }
        let width = *extra_pixel + (item * available) as f32 / all as f32;
        *extra_pixel = width - width as i32 as f32;
        return width as i32;
    }
    item
}

/// Text/icon padding factors (`TextIconPadFactor`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TextIconPadFactor {
    pub text: f32,
    pub icon: f32,
    pub icon_only: f32,
}

pub const TEXT_PAD_DEFAULT: TextIconPadFactor = TextIconPadFactor {
    text: 1.50,
    icon: 0.25,
    icon_only: 0.0,
};
pub const TEXT_PAD_COMPACT: TextIconPadFactor = TextIconPadFactor {
    text: 1.25,
    icon: 0.35,
    icon_only: 0.0,
};
pub const TEXT_PAD_NONE: TextIconPadFactor = TextIconPadFactor {
    text: 0.25,
    icon: 1.50,
    icon_only: 0.0,
};

/// Variable-size direction (`layout_vary_direction`): headers, pie
/// menus and non-expanding layouts vary in X, others in Y.
pub fn layout_vary_direction(layout: &Layout) -> LayoutDirection {
    if matches!(layout.root_type, LayoutType::Header | LayoutType::PieMenu)
        || layout.alignment != LayoutAlign::Expand
    {
        LayoutDirection::Horizontal
    } else {
        LayoutDirection::Vertical
    }
}

/// Approximate text width: half a unit per character at scale 1.
pub fn approx_text_width(text: &str, unit_x: i32) -> i32 {
    (text.chars().count() as i32 * unit_x) / 2
}

/// `text_icon_width_ex` / `text_icon_width`: estimated button width
/// for a label+icon. Icon-only (or empty) buttons are one unit;
/// variable-size layouts measure the text plus padding; fixed
/// layouts use ten units.
pub fn text_icon_width(layout: &Layout, name: &str, icon: i32, compact: bool) -> i32 {
    text_icon_width_ex(
        layout,
        name,
        icon,
        if compact {
            TEXT_PAD_COMPACT
        } else {
            TEXT_PAD_DEFAULT
        },
    )
}

pub fn text_icon_width_ex(
    layout: &Layout,
    name: &str,
    icon: i32,
    pad_factor: TextIconPadFactor,
) -> i32 {
    let scale = if layout.scale_x != 0.0 {
        layout.scale_x
    } else {
        1.0
    };
    let unit_x = (layout.unit_x as f32 * scale) as i32;
    if icon != 0 && name.is_empty() {
        return (unit_x as f32 * (1.0 + pad_factor.icon_only)) as i32;
    }
    let variable = layout_vary_direction(layout) == LayoutDirection::Horizontal
        || layout.variable_size;
    if variable {
        if icon == 0 && name.is_empty() {
            return (unit_x as f32 * (1.0 + pad_factor.icon_only)) as i32;
        }
        let mut margin = pad_factor.text;
        if icon != 0 {
            margin += pad_factor.icon;
        }
        return approx_text_width(name, unit_x) + (unit_x as f32 * margin).ceil() as i32;
    }
    unit_x * 10
}

/// Wrap text to lines of at most `max_chars`, at most `max_lines`.
pub fn wrap_text_lines(text: &str, max_chars: usize, max_lines: usize) -> Vec<String> {
    let mut lines = Vec::new();
    for paragraph in text.split('\n') {
        let mut current = String::new();
        for word in paragraph.split(' ') {
            let candidate = if current.is_empty() {
                word.to_string()
            } else {
                format!("{current} {word}")
            };
            if candidate.chars().count() <= max_chars || current.is_empty() {
                current = candidate;
            } else {
                lines.push(std::mem::take(&mut current));
                current = word.to_string();
            }
        }
        lines.push(current);
    }
    lines.truncate(max_lines.max(1));
    if lines.is_empty() {
        lines.push(String::new());
    }
    lines
}

/// `button_matches_search_filter`: label or target contains the
/// (lowercased) needle.
pub fn button_matches_search_filter(button: &LayoutButton, needle_lowercase: &str) -> bool {
    button.label.to_lowercase().contains(needle_lowercase)
        || button
            .target
            .as_deref()
            .is_some_and(|target| target.to_lowercase().contains(needle_lowercase))
}

/// Layout root (`LayoutRoot`): owns the root layout and its metrics.
#[derive(Debug, Clone, PartialEq)]
pub struct LayoutRoot {
    pub layout_type: LayoutType,
    pub operator_context: OpCallContext,
    pub emw: i32,
    pub emh: i32,
    pub padding: i32,
    pub direction: LayoutDirection,
    pub use_dynamic_height: bool,
    pub layout: Layout,
}

impl LayoutRoot {
    pub fn new(layout_type: LayoutType, emw: i32, emh: i32) -> Self {
        let mut layout = Layout::new(ItemType::LayoutRoot);
        layout.root_type = layout_type;
        layout.unit_x = emw.max(1);
        layout.unit_y = emh.max(1);
        Self {
            layout_type,
            operator_context: OpCallContext::InvokeDefault,
            emw,
            emh,
            padding: 0,
            direction: LayoutDirection::Vertical,
            use_dynamic_height: false,
            layout,
        }
    }

    /// `block_layout_resolve`: estimate, then resolve into the given
    /// width (height from estimate for panels/menus). Returns the
    /// final size (`layout_end`).
    pub fn resolve(&mut self, width: i32) -> (i32, i32) {
        let (estimated_w, estimated_h) = self.layout.estimate();
        let w = if width > 0 { width } else { estimated_w };
        let h = estimated_h + self.padding * 2;
        self.layout.resolve(self.padding, self.padding, w - self.padding * 2, estimated_h);
        (w, h)
    }

    /// Whether resolving is needed again (`block_layout_needs_resolving`
    /// stand-in: dynamic height or zero size).
    pub fn needs_resolving(&self) -> bool {
        self.use_dynamic_height || self.layout.w == 0 || self.layout.h == 0
    }
}

/// List item padding width (`uiLayoutListItemPaddingWidth`).
pub fn list_item_padding_width(unit_x: i32) -> i32 {
    unit_x / 2
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_root() -> LayoutRoot {
        LayoutRoot::new(LayoutType::Panel, UNIT_X, UNIT_Y)
    }

    #[test]
    fn item_fit_cases() {
        let mut extra = 0.0;
        // Unlimited space keeps size.
        assert_eq!(item_fit(50, 0, 100, 0, false, LayoutAlign::Expand, &mut extra), 50);
        // Overflow shrinks proportionally; last takes remainder.
        assert_eq!(item_fit(50, 0, 100, 80, false, LayoutAlign::Expand, &mut extra), 40);
        assert_eq!(item_fit(50, 40, 100, 80, true, LayoutAlign::Expand, &mut extra), 40);
        // Underflow stretches only when expanding.
        extra = 0.0;
        assert_eq!(item_fit(50, 0, 100, 200, false, LayoutAlign::Expand, &mut extra), 100);
        assert_eq!(item_fit(50, 0, 100, 200, false, LayoutAlign::Left, &mut extra), 50);
        assert_eq!(item_name_add_colon("Location"), "Location:");
        assert_eq!(item_name_add_colon(""), "");
    }

    #[test]
    fn row_estimate_and_resolve() {
        let mut root = make_root();
        {
            let row = root.layout.row(true);
            row.label("A", 0);
            row.label("Longer label", 0);
            row.op("object.add", Some("Add"), 0, true);
        }
        let (w, h) = root.resolve(300);
        assert_eq!(w, 300);
        assert_eq!(h, UNIT_Y);
        let buttons = root.layout.buttons_recursive();
        assert_eq!(buttons.len(), 3);
        // Expanding row fills the width exactly.
        assert_eq!(buttons[2].rect.xmax(), 300);
        assert!(buttons[0].rect.w < buttons[1].rect.w);
        // Unknown operator becomes a disabled placeholder.
        let mut root = make_root();
        root.layout.op("nope.nope", Some("Nope"), 0, false);
        assert_eq!(
            root.layout.buttons_recursive()[0].kind,
            LayoutButtonKind::Disabled
        );
        assert_eq!(root.layout.actions.len(), 1);
    }

    #[test]
    fn column_stacking_and_separator() {
        let mut root = make_root();
        {
            let col = root.layout.column(false);
            col.label("One", 0);
            col.separator(1.0, SeparatorType::Line);
            col.label("Two", 0);
        }
        let (_, h) = root.resolve(200);
        let buttons = root.layout.buttons_recursive();
        assert_eq!(buttons.len(), 3);
        assert!(buttons[1].rect.y > buttons[0].rect.y);
        assert!(buttons[2].rect.y > buttons[1].rect.y);
        assert_eq!(buttons[2].rect.ymax(), h);
    }

    #[test]
    fn split_percentage_and_property_split() {
        let mut root = make_root();
        root.layout.set_use_property_split(true);
        let options = PropOptions::new("location", "Location");
        root.layout.prop(&options);
        root.resolve(400);
        let buttons = root.layout.buttons_recursive();
        // Label + property button + decorator.
        assert_eq!(buttons.len(), 3);
        assert_eq!(buttons[0].kind, LayoutButtonKind::Label);
        assert_eq!(buttons[1].kind, LayoutButtonKind::Property);
        assert_eq!(buttons[2].kind, LayoutButtonKind::Decorator);
        // Label column is the 40% split side.
        assert!(buttons[1].rect.x >= 150 && buttons[1].rect.x <= 170);

        // Boolean properties skip the split.
        let mut root = make_root();
        root.layout.set_use_property_split(true);
        let mut boolean = PropOptions::new("hide", "Hide");
        boolean.is_boolean = true;
        root.layout.prop(&boolean);
        assert_eq!(root.layout.buttons_recursive().len(), 1);
    }

    #[test]
    fn grid_flow_and_column_flow() {
        let mut root = make_root();
        {
            let grid = root.layout.grid_flow(true, true, false, 3, true);
            for i in 0..7 {
                grid.label(&format!("Item {i}"), 0);
            }
        }
        root.resolve(300);
        let buttons = root.layout.buttons_recursive();
        assert_eq!(buttons.len(), 7);
        // Row-major: first row shares y, second row below.
        assert_eq!(buttons[0].rect.y, buttons[2].rect.y);
        assert!(buttons[3].rect.y > buttons[0].rect.y);
        // Even columns: equal widths.
        assert_eq!(buttons[0].rect.w, buttons[1].rect.w);

        let mut root = make_root();
        {
            let flow = root.layout.column_flow(2, true);
            for i in 0..5 {
                flow.label(&format!("F{i}"), 0);
            }
        }
        root.resolve(200);
        let buttons = root.layout.buttons_recursive();
        // Column flow fills columns first: item 2 starts column 2.
        assert!(buttons[2].rect.x > buttons[0].rect.x);
        assert_eq!(buttons[2].rect.y, buttons[0].rect.y);
    }

    #[test]
    fn overlap_radial_and_absolute() {
        let mut root = make_root();
        {
            let overlap = root.layout.overlap();
            overlap.label("under", 0);
            overlap.label("over", 0);
        }
        root.resolve(200);
        let buttons = root.layout.buttons_recursive();
        assert_eq!(buttons[0].rect, buttons[1].rect);

        let mut root = LayoutRoot::new(LayoutType::PieMenu, UNIT_X, UNIT_Y);
        {
            let pie = root.layout.menu_pie();
            for name in ["North", "East", "South", "West"] {
                pie.label(name, 0);
            }
        }
        root.layout.estimate();
        root.layout.resolve(0, 0, 400, 400);
        let buttons = root.layout.buttons_recursive();
        assert_eq!(buttons[0].pie_dir, Some(0));
        assert!(buttons[0].rect.y > 200); // north is up
        assert!(buttons[2].rect.y < 200); // south (index 2 -> SE) below center
    }

    #[test]
    fn enum_expand_and_array() {
        let mut root = make_root();
        let options = PropOptions::new("mode", "Mode");
        let items = vec![
            EnumItem::new(0, "Object"),
            EnumItem::new(1, "Edit"),
            EnumItem::separator(),
            EnumItem::new(2, "Pose"),
        ];
        root.layout.prop_enum_expand(&options, &items, 1, false);
        root.resolve(300);
        let buttons = root.layout.buttons_recursive();
        assert_eq!(buttons.len(), 4);
        assert!(buttons[1].active);
        assert!(!buttons[0].active);
        assert_eq!(buttons[3].enum_value, Some(2));

        let mut root = make_root();
        root.layout.prop_array(&options, 3);
        root.resolve(300);
        let buttons = root.layout.buttons_recursive();
        assert_eq!(buttons.len(), 3);
        assert_eq!(buttons[2].target.as_deref(), Some("mode[2]"));
    }

    #[test]
    fn panel_open_closed_and_search_filter() {
        let mut root = make_root();
        {
            let body = root.layout.panel("PT_test", "Test Panel", true);
            body.label("Hidden content", 0);
        }
        assert!(!root.layout.ends_with_panel_header());
        let (_, h_closed) = root.resolve(200);
        // Closed: header only.
        assert_eq!(h_closed, UNIT_Y);

        let mut root = make_root();
        {
            let body = root.layout.panel("PT_test", "Test Panel", false);
            body.label("Location X", 0);
            body.label("Rotation", 0);
        }
        root.resolve(200);
        assert!(root.layout.apply_search_filter("location"));
        let buttons = root.layout.buttons_recursive();
        let location = buttons.iter().find(|b| b.label == "Location X").unwrap();
        let rotation = buttons.iter().find(|b| b.label == "Rotation").unwrap();
        assert!(!location.search_hidden);
        assert!(rotation.search_hidden);
        assert!(!root.layout.apply_search_filter("zzz-no-match"));
        root.layout.clear_search_filter();
        assert!(root
            .layout
            .buttons_recursive()
            .iter()
            .all(|b| !b.search_hidden));
    }

    #[test]
    fn context_store_and_introspection() {
        let mut layout = Layout::new(ItemType::LayoutColumn);
        layout.context_string_set("colorspace_parent_path", "ACES");
        layout.context_int_set("index", 3);
        layout.context_ptr_set("ptr", "Image");
        assert_eq!(layout.context_string_get("colorspace_parent_path"), Some("ACES"));
        assert_eq!(layout.context_int_get("index"), Some(3));
        assert_eq!(layout.context_ptr_get("ptr"), Some("Image"));
        assert_eq!(layout.context_string_get("missing"), None);

        let mut root = make_root();
        root.layout.label("Hello", 0);
        root.resolve(200);
        let dump = root.layout.introspect();
        assert!(dump.contains("LayoutRoot"));
        assert!(dump.contains("Hello"));
    }

    #[test]
    fn scale_and_alignment_propagation() {
        let mut root = make_root();
        {
            let row = root.layout.row(true);
            row.label("A", 0);
        }
        root.layout.apply_scale((2.0, 1.0));
        root.layout.apply_alignment(LayoutAlign::Left);
        match &root.layout.items[0] {
            Item::Layout(row) => {
                assert_eq!(row.scale_x, 2.0);
                assert_eq!(row.alignment, LayoutAlign::Left);
            }
            _ => panic!("expected row layout"),
        }
        root.layout.set_enabled_recursive(false);
        assert!(root
            .layout
            .buttons_recursive()
            .iter()
            .all(|b| !b.enabled));
    }
}
