//! Rust equivalent of upstream `node_draw.cc`: node draw order, layout
//! geometry, flat item lists and margins, header colour selection and
//! cursor logic. Actual GPU/UI drawing is modelled as draw commands
//! over stand-in nodes.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_node/node_draw.cc";
pub const ORIGINAL_LINES: u32 = 5132;
pub const STATUS: &str =
    "written-partial: GPU/UI drawing, previews, tooltips and extra-info rendering modelled as draw-command data";

/// Node flags (DNA_node_types.h).
pub mod node_flag {
    pub const SELECT: u32 = 1 << 0;
    pub const OPTIONS: u32 = 1 << 1;
    pub const PREVIEW: u32 = 1 << 2;
    pub const COLLAPSED: u32 = 1 << 3;
    pub const ACTIVE: u32 = 1 << 4;
    pub const MUTED: u32 = 1 << 9;
}

/// Node classes (DNA_node_types.h eNodeClass values are symbolic here;
/// only the mapping to theme colour ids matters).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeClass {
    Input,
    Output,
    Converter,
    OpColor,
    OpVector,
    OpFilter,
    Group,
    Interface,
    Matte,
    Distort,
    Texture,
    Shader,
    Script,
    Geometry,
    Attribute,
    Layout,
    Other,
}

/// Stand-in node for drawing.
#[derive(Clone, Debug, PartialEq)]
pub struct DrawNode {
    pub identifier: i32,
    pub name: String,
    pub idname: String,
    pub flag: u32,
    pub parent: Option<i32>,
    pub location: [f32; 2],
    pub width: f32,
    pub height: f32,
    pub ui_order: i32,
    pub node_class: NodeClass,
    pub do_output: bool,
    pub use_custom_color: bool,
    pub color: [f32; 3],
    pub has_declaration: bool,
    pub declaration_custom_socket_order: bool,
    pub label: String,
}
impl DrawNode {
    pub fn new(identifier: i32, idname: &str) -> Self {
        Self {
            identifier,
            name: format!("Node.{identifier}"),
            idname: idname.to_string(),
            flag: 0,
            parent: None,
            location: [0.0, 0.0],
            width: 140.0,
            height: 100.0,
            ui_order: identifier,
            node_class: NodeClass::Other,
            do_output: false,
            use_custom_color: false,
            color: [0.0; 3],
            has_declaration: false,
            declaration_custom_socket_order: false,
            label: String::new(),
        }
    }
    pub fn selected(&self) -> bool {
        self.flag & node_flag::SELECT != 0
    }
    pub fn active(&self) -> bool {
        self.flag & node_flag::ACTIVE != 0
    }
    pub fn is_frame(&self) -> bool {
        self.idname == "NodeFrame"
    }
    pub fn is_reroute(&self) -> bool {
        self.idname == "NodeReroute"
    }
    pub fn display_label(&self) -> &str {
        if self.label.is_empty() {
            &self.name
        } else {
            &self.label
        }
    }
}

/// Context cached for one tree draw.
#[derive(Clone, Debug, Default)]
pub struct TreeDrawContext {
    pub active_geometry_nodes_viewer: Option<i32>,
    pub reroute_auto_labels: Vec<(i32, String)>,
    pub menu_switch_source_by_index_switch: Vec<(i32, i32)>,
    pub extra_info_rows_per_node: Vec<Vec<String>>,
    pub shader_node_errors: Vec<(i32, Vec<String>)>,
}
impl TreeDrawContext {
    pub fn reroute_label(&self, node_id: i32) -> Option<&str> {
        self.reroute_auto_labels
            .iter()
            .find(|(id, _)| *id == node_id)
            .map(|(_, label)| label.as_str())
    }
}

/// Grid step size nodes snap/draw against.
pub const NODE_GRID_STEP_SIZE: f32 = 20.0;
pub fn grid_size_get() -> f32 {
    NODE_GRID_STEP_SIZE
}

/// Ancestor chain ids of a node (nearest first), cycle-safe.
fn ancestors(nodes: &[DrawNode], node: &DrawNode) -> Vec<i32> {
    let mut out = Vec::new();
    let mut current = node.parent;
    while let Some(id) = current {
        if out.contains(&id) {
            break;
        }
        out.push(id);
        current = nodes.iter().find(|n| n.identifier == id).and_then(|n| n.parent);
    }
    out
}

/// True when `a` should be drawn behind `b`: ancestors behind
/// descendants, frames behind others, then active > selected > plain,
/// with selected/active ancestors lifting a node forward.
pub fn compare_node_depth(nodes: &[DrawNode], a: &DrawNode, b: &DrawNode) -> bool {
    let mut a_select = a.selected();
    let mut b_select = b.selected();
    let mut a_active = a.active();
    let mut b_active = b.active();
    for id in ancestors(nodes, a) {
        if id == b.identifier {
            return false;
        }
        if let Some(parent) = nodes.iter().find(|n| n.identifier == id) {
            a_active |= parent.active();
            a_select |= parent.selected();
        }
    }
    for id in ancestors(nodes, b) {
        if id == a.identifier {
            return true;
        }
        if let Some(parent) = nodes.iter().find(|n| n.identifier == id) {
            b_active |= parent.active();
            b_select |= parent.selected();
        }
    }
    if a.is_frame() && !b.is_frame() {
        return true;
    }
    if b.is_frame() && !a.is_frame() {
        return false;
    }
    if a_active && !b_active {
        return false;
    }
    if b_active && !a_active {
        return true;
    }
    if !b_select && (a_active || a_select) {
        return false;
    }
    if !a_select && (b_active || b_select) {
        return true;
    }
    false
}

/// Recompute ui_order: stable by previous order, then depth order.
pub fn tree_draw_order_update(nodes: &mut [DrawNode]) {
    let snapshot: Vec<DrawNode> = nodes.to_vec();
    let mut order: Vec<usize> = (0..nodes.len()).collect();
    order.sort_by_key(|&i| snapshot[i].ui_order);
    // Stable insertion sort with the depth comparator (upstream uses
    // stable_sort; node counts make this equivalent).
    for i in 1..order.len() {
        let mut j = i;
        while j > 0
            && compare_node_depth(&snapshot, &snapshot[order[j]], &snapshot[order[j - 1]])
        {
            order.swap(j, j - 1);
            j -= 1;
        }
    }
    for (rank, idx) in order.into_iter().enumerate() {
        nodes[idx].ui_order = rank as i32;
    }
}

pub fn tree_draw_order_calc_nodes(nodes: &[DrawNode]) -> Vec<i32> {
    let mut sorted: Vec<&DrawNode> = nodes.iter().collect();
    sorted.sort_by_key(|n| n.ui_order);
    sorted.iter().map(|n| n.identifier).collect()
}

pub fn tree_draw_order_calc_nodes_reversed(nodes: &[DrawNode]) -> Vec<i32> {
    let mut sorted: Vec<&DrawNode> = nodes.iter().collect();
    sorted.sort_by_key(|n| std::cmp::Reverse(n.ui_order));
    sorted.iter().map(|n| n.identifier).collect()
}

/// UI block names in draw order (events hit top nodes first).
pub fn node_uiblocks_init(nodes: &[DrawNode]) -> Vec<(i32, String)> {
    tree_draw_order_calc_nodes(nodes)
        .into_iter()
        .filter_map(|id| nodes.iter().find(|n| n.identifier == id))
        .map(|n| (n.identifier, format!("node_{}", n.name)))
        .collect()
}

pub fn node_to_view(co: [f32; 2], ui_scale: f32) -> [f32; 2] {
    [co[0] * ui_scale, co[1] * ui_scale]
}
pub fn node_from_view(co: [f32; 2], ui_scale: f32) -> [f32; 2] {
    [co[0] / ui_scale, co[1] / ui_scale]
}

/// Node rect (xmin, ymin, xmax, ymax); location is the top-left.
pub fn node_to_rect(node: &DrawNode) -> [f32; 4] {
    [
        node.location[0],
        node.location[1] - node.height,
        node.location[0] + node.width,
        node.location[1],
    ]
}

pub fn node_to_updated_rect(node: &DrawNode, ui_scale: f32) -> [f32; 4] {
    let r = node_to_rect(node);
    [r[0] * ui_scale, r[1] * ui_scale, r[2] * ui_scale, r[3] * ui_scale]
}

pub fn is_node_panels_supported(node: &DrawNode) -> bool {
    node.has_declaration && node.declaration_custom_socket_order
}

/// Flat layout items inside a node body.
pub mod flat_item {
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Type {
        Socket,
        Separator,
        Layout,
        PanelHeader,
        PanelContentBegin,
        PanelContentEnd,
    }

    #[derive(Clone, Debug, PartialEq, Eq)]
    pub enum Item {
        Socket {
            input: Option<String>,
            output: Option<String>,
            panel: Option<String>,
        },
        Separator,
        Layout {
            decl: String,
        },
        PanelHeader {
            decl: String,
            input: Option<String>,
        },
        PanelContentBegin {
            decl: String,
        },
        PanelContentEnd {
            decl: String,
        },
    }

    impl Item {
        pub fn item_type(&self) -> Type {
            match self {
                Item::Socket { .. } => Type::Socket,
                Item::Separator => Type::Separator,
                Item::Layout { .. } => Type::Layout,
                Item::PanelHeader { .. } => Type::PanelHeader,
                Item::PanelContentBegin { .. } => Type::PanelContentBegin,
                Item::PanelContentEnd { .. } => Type::PanelContentEnd,
            }
        }
    }
}

pub type FlatNodeItem = flat_item::Item;

/// Layout metrics from the widget unit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Metrics {
    pub widget_unit: f32,
}
impl Metrics {
    pub fn node_dys(&self) -> f32 {
        self.widget_unit / 2.0
    }
    pub fn item_spacing_y(&self) -> f32 {
        0.1 * self.widget_unit
    }
}

pub fn get_margin_empty(m: Metrics) -> f32 {
    m.node_dys()
}

pub fn get_margin_from_top(items: &[FlatNodeItem], m: Metrics) -> f32 {
    let s = m.item_spacing_y();
    match items.first().map(|i| i.item_type()) {
        Some(flat_item::Type::Socket) => 2.0 * s,
        Some(flat_item::Type::Separator) => s / 2.0,
        Some(flat_item::Type::Layout) => 3.0 * s,
        Some(flat_item::Type::PanelHeader) => 4.0 * s,
        _ => 0.0,
    }
}

pub fn get_margin_to_bottom(items: &[FlatNodeItem], m: Metrics) -> f32 {
    let s = m.item_spacing_y();
    match items.last().map(|i| i.item_type()) {
        Some(flat_item::Type::Socket) => 2.0 * s,
        Some(flat_item::Type::Separator) => s,
        Some(flat_item::Type::Layout) => 5.0 * s,
        Some(flat_item::Type::PanelHeader) => 4.0 * s,
        Some(flat_item::Type::PanelContentEnd) => s,
        _ => 0.0,
    }
}

/// Margin between items[next_index - 1] and items[next_index], in
/// spacing units, following the upstream case table.
pub fn get_margin_between_elements(
    items: &[FlatNodeItem],
    next_index: usize,
    m: Metrics,
) -> f32 {
    use flat_item::Type::*;
    if next_index == 0 || next_index >= items.len() {
        return 0.0;
    }
    let prev = items[next_index - 1].item_type();
    let next = items[next_index].item_type();
    let units = match (prev, next) {
        (Socket, Socket) => 1.0,
        (Socket, Separator) => 0.0,
        (Socket, Layout) => 2.0,
        (Socket, PanelHeader) => 3.0,
        (Socket, PanelContentEnd) => 2.0,
        (Layout, Socket) => 2.0,
        (Layout, Separator) => 0.0,
        (Layout, Layout) => 1.0,
        (Layout, PanelHeader) => 3.0,
        (Layout, PanelContentEnd) => 2.0,
        (Separator, Socket) => 2.0,
        (Separator, Separator) => 1.0,
        (Separator, Layout) => 1.0,
        (Separator, PanelHeader) => 1.0,
        (Separator, PanelContentEnd) => 1.0,
        (PanelHeader, Socket) => 4.0,
        (PanelHeader, Separator) => 3.0,
        (PanelHeader, Layout) => 3.0,
        (PanelHeader, PanelHeader) => 5.0,
        (PanelHeader, PanelContentBegin) => 3.0,
        (PanelHeader, PanelContentEnd) => 3.0,
        (PanelContentBegin, Socket) => 2.0,
        (PanelContentBegin, Separator) => 1.0,
        (PanelContentBegin, Layout) => 2.0,
        (PanelContentBegin, PanelHeader) => 3.0,
        (PanelContentBegin, PanelContentEnd) => 1.0,
        (PanelContentEnd, Socket) => 1.0,
        (PanelContentEnd, Separator) => 1.0,
        (PanelContentEnd, Layout) => 1.0,
        (PanelContentEnd, PanelHeader) => 3.0,
        (PanelContentEnd, PanelContentEnd) => 0.0,
        _ => 0.0,
    };
    units * m.item_spacing_y()
}

/// Total body height for flat items with per-item heights.
pub fn flat_items_total_height(
    items: &[FlatNodeItem],
    item_heights: &[f32],
    m: Metrics,
) -> f32 {
    if items.is_empty() {
        return get_margin_empty(m);
    }
    let mut total = get_margin_from_top(items, m) + get_margin_to_bottom(items, m);
    for (i, h) in item_heights.iter().enumerate() {
        if i > 0 {
            total += get_margin_between_elements(items, i, m);
        }
        total += h;
    }
    total
}

/// Header theme colour id for a node.
pub fn node_get_colorid(ctx: &TreeDrawContext, node: &DrawNode) -> &'static str {
    match node.node_class {
        NodeClass::Input => "TH_NODE_INPUT",
        NodeClass::Output => {
            if node.idname == "GeometryNodeViewer" {
                if ctx.active_geometry_nodes_viewer == Some(node.identifier) {
                    "TH_NODE_OUTPUT"
                } else {
                    "TH_NODE"
                }
            } else if node.do_output || node.idname == "CompositorNodeOutputFile" {
                "TH_NODE_OUTPUT"
            } else {
                "TH_NODE"
            }
        }
        NodeClass::Converter => "TH_NODE_CONVERTER",
        NodeClass::OpColor => "TH_NODE_COLOR",
        NodeClass::OpVector => "TH_NODE_VECTOR",
        NodeClass::OpFilter => "TH_NODE_FILTER",
        NodeClass::Group => "TH_NODE_GROUP",
        NodeClass::Interface => "TH_NODE_INTERFACE",
        NodeClass::Matte => "TH_NODE_MATTE",
        NodeClass::Distort => "TH_NODE_DISTORT",
        NodeClass::Texture => "TH_NODE_TEXTURE",
        NodeClass::Shader => "TH_NODE_SHADER",
        NodeClass::Script => "TH_NODE_SCRIPT",
        NodeClass::Geometry => "TH_NODE_GEOMETRY",
        NodeClass::Attribute => "TH_NODE_ATTRIBUTE",
        NodeClass::Layout => {
            if node.is_frame() {
                "TH_NODE_FRAME"
            } else {
                "TH_NODE"
            }
        }
        NodeClass::Other => "TH_NODE",
    }
}

/// Socket colour by socket type (theme ids).
pub fn node_socket_color_id(socket_type: i32) -> &'static str {
    match socket_type {
        0 => "TH_NODE_SOCKET_FLOAT",
        1 => "TH_NODE_SOCKET_VECTOR",
        2 => "TH_NODE_SOCKET_RGBA",
        3 => "TH_NODE_SOCKET_SHADER",
        4 => "TH_NODE_SOCKET_BOOLEAN",
        6 => "TH_NODE_SOCKET_INT",
        7 => "TH_NODE_SOCKET_STRING",
        10 => "TH_NODE_SOCKET_GEOMETRY",
        _ => "TH_NODE_SOCKET",
    }
}

/// Resize direction bits.
pub mod resize_direction {
    pub const NONE: u32 = 0;
    pub const TOP: u32 = 1 << 0;
    pub const BOTTOM: u32 = 1 << 1;
    pub const RIGHT: u32 = 1 << 2;
    pub const LEFT: u32 = 1 << 3;
}

pub fn node_get_resize_cursor(directions: u32) -> &'static str {
    use resize_direction::*;
    if directions == NONE {
        return "WM_CURSOR_DEFAULT";
    }
    if directions & !(TOP | BOTTOM) == 0 {
        return "WM_CURSOR_Y_MOVE";
    }
    if directions & !(RIGHT | LEFT) == 0 {
        return "WM_CURSOR_X_MOVE";
    }
    "WM_CURSOR_EDIT"
}

/// Cursor choice for a hover position.
pub fn node_set_cursor(
    has_tree: bool,
    over_socket: bool,
    node_under_cursor: Option<&DrawNode>,
    resize_directions: u32,
    cursor_inside_frame: bool,
) -> &'static str {
    if !has_tree || over_socket {
        return "WM_CURSOR_DEFAULT";
    }
    let Some(node) = node_under_cursor else {
        return "WM_CURSOR_DEFAULT";
    };
    if node.is_frame() && resize_directions == resize_direction::NONE {
        if !cursor_inside_frame {
            return "WM_CURSOR_NSEW_SCROLL";
        }
        return "WM_CURSOR_DEFAULT";
    }
    node_get_resize_cursor(resize_directions)
}

/// Topmost node under a point, in reverse draw order.
pub fn find_node_under_cursor<'a>(
    nodes: &'a [DrawNode],
    cursor: [f32; 2],
    ui_scale: f32,
) -> Option<&'a DrawNode> {
    for id in tree_draw_order_calc_nodes_reversed(nodes) {
        let node = nodes.iter().find(|n| n.identifier == id)?;
        let r = node_to_updated_rect(node, ui_scale);
        if cursor[0] >= r[0] && cursor[0] <= r[2] && cursor[1] >= r[1] && cursor[1] <= r[3] {
            return Some(node);
        }
    }
    None
}

/// Frame node layout: bounds covering children plus padding.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FrameNodeLayout {
    pub bounds: [f32; 4],
    pub label_height: f32,
}

pub fn calc_node_frame_dimensions(
    children: &[DrawNode],
    padding: f32,
    label_height: f32,
) -> Option<FrameNodeLayout> {
    let first = children.first()?;
    let mut bounds = node_to_rect(first);
    for child in &children[1..] {
        let r = node_to_rect(child);
        bounds[0] = bounds[0].min(r[0]);
        bounds[1] = bounds[1].min(r[1]);
        bounds[2] = bounds[2].max(r[2]);
        bounds[3] = bounds[3].max(r[3]);
    }
    bounds[0] -= padding;
    bounds[1] -= padding;
    bounds[2] += padding;
    bounds[3] += padding + label_height;
    Some(FrameNodeLayout { bounds, label_height })
}

/// Execution-time label formatting (extra-info rows).
pub fn format_execution_time(nanos: u64) -> String {
    if nanos < 1_000 {
        format!("{nanos} ns")
    } else if nanos < 1_000_000 {
        format!("{:.1} \u{b5}s", nanos as f64 / 1_000.0)
    } else if nanos < 1_000_000_000 {
        format!("{:.1} ms", nanos as f64 / 1_000_000.0)
    } else {
        format!("{:.2} s", nanos as f64 / 1_000_000_000.0)
    }
}

/// Named-attribute tooltip argument: attribute names with usage counts.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NameWithUsage {
    pub name: String,
    pub usages: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NamedAttributeTooltipArg {
    pub names: Vec<NameWithUsage>,
}

pub fn named_attribute_tooltip(arg: &NamedAttributeTooltipArg) -> String {
    arg.names
        .iter()
        .map(|n| {
            if n.usages.is_empty() {
                n.name.clone()
            } else {
                format!("{} ({})", n.name, n.usages.join(", "))
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Socket tooltip data assembled for display.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SocketTooltipData {
    pub label: String,
    pub description: String,
    pub type_name: String,
}

pub fn node_socket_get_label(name: &str, label: &str) -> String {
    if label.is_empty() {
        name.to_string()
    } else {
        label.to_string()
    }
}

/// One planned draw command for a node (stand-in for GPU/UI calls).
#[derive(Clone, Debug, PartialEq)]
pub enum DrawCommand {
    Shadow { node: i32 },
    Body { node: i32, rect: [f32; 4], header_color: &'static str },
    MuteLine { node: i32 },
    Preview { node: i32 },
    Sockets { node: i32 },
    Panels { node: i32 },
    ExtraInfo { node: i32, rows: usize },
    FrameBackground { node: i32 },
    Reroute { node: i32, label: Option<String> },
    Comment { node: i32 },
}

/// Plan the draw commands for a whole tree in draw order.
pub fn node_draw_nodetree_plan(
    ctx: &TreeDrawContext,
    nodes: &[DrawNode],
    ui_scale: f32,
) -> Vec<DrawCommand> {
    let mut commands = Vec::new();
    for id in tree_draw_order_calc_nodes(nodes) {
        let Some(node) = nodes.iter().find(|n| n.identifier == id) else {
            continue;
        };
        if node.is_frame() {
            commands.push(DrawCommand::FrameBackground { node: id });
            continue;
        }
        if node.is_reroute() {
            commands.push(DrawCommand::Reroute {
                node: id,
                label: ctx.reroute_label(id).map(|s| s.to_string()),
            });
            continue;
        }
        commands.push(DrawCommand::Shadow { node: id });
        commands.push(DrawCommand::Body {
            node: id,
            rect: node_to_updated_rect(node, ui_scale),
            header_color: node_get_colorid(ctx, node),
        });
        if node.flag & node_flag::MUTED != 0 {
            commands.push(DrawCommand::MuteLine { node: id });
        }
        if node.flag & node_flag::PREVIEW != 0
            && node.flag & node_flag::COLLAPSED == 0
        {
            commands.push(DrawCommand::Preview { node: id });
        }
        if node.flag & node_flag::COLLAPSED == 0 {
            commands.push(DrawCommand::Sockets { node: id });
            if is_node_panels_supported(node) {
                commands.push(DrawCommand::Panels { node: id });
            }
        }
        if let Some(rows) = ctx.extra_info_rows_per_node.get(id as usize) {
            if !rows.is_empty() {
                commands.push(DrawCommand::ExtraInfo { node: id, rows: rows.len() });
            }
        }
    }
    commands
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn draw_order_frames_selected_active() {
        let mut frame = DrawNode::new(1, "NodeFrame");
        frame.ui_order = 3;
        let mut plain = DrawNode::new(2, "X");
        plain.ui_order = 2;
        let mut selected = DrawNode::new(3, "X");
        selected.ui_order = 1;
        selected.flag |= node_flag::SELECT;
        let mut active = DrawNode::new(4, "X");
        active.ui_order = 0;
        active.flag |= node_flag::ACTIVE | node_flag::SELECT;
        let mut nodes = vec![frame, plain, selected, active];
        tree_draw_order_update(&mut nodes);
        assert_eq!(tree_draw_order_calc_nodes(&nodes), vec![1, 2, 3, 4]);
        assert_eq!(tree_draw_order_calc_nodes_reversed(&nodes), vec![4, 3, 2, 1]);
    }

    #[test]
    fn ancestor_behind_descendant() {
        let mut parent = DrawNode::new(1, "NodeFrame");
        parent.flag |= node_flag::SELECT;
        let mut child = DrawNode::new(2, "X");
        child.parent = Some(1);
        let nodes = vec![parent.clone(), child.clone()];
        assert!(compare_node_depth(&nodes, &parent, &child));
        assert!(!compare_node_depth(&nodes, &child, &parent));
    }

    #[test]
    fn geometry_round_trip() {
        let mut node = DrawNode::new(1, "X");
        node.location = [100.0, 200.0];
        node.width = 140.0;
        node.height = 80.0;
        assert_eq!(node_to_rect(&node), [100.0, 120.0, 240.0, 200.0]);
        let view = node_to_view([10.0, 20.0], 2.0);
        assert_eq!(node_from_view(view, 2.0), [10.0, 20.0]);
        assert_eq!(grid_size_get(), NODE_GRID_STEP_SIZE);
    }

    #[test]
    fn margins_table() {
        let m = Metrics { widget_unit: 20.0 }; // spacing = 2
        let items = vec![
            flat_item::Item::Socket { input: None, output: None, panel: None },
            flat_item::Item::Separator,
            flat_item::Item::Socket { input: None, output: None, panel: None },
        ];
        assert_eq!(get_margin_from_top(&items, m), 4.0);
        assert_eq!(get_margin_to_bottom(&items, m), 4.0);
        assert_eq!(get_margin_between_elements(&items, 1, m), 0.0);
        assert_eq!(get_margin_between_elements(&items, 2, m), 4.0);
        let total = flat_items_total_height(&items, &[10.0, 1.0, 10.0], m);
        assert_eq!(total, 4.0 + 4.0 + 10.0 + 0.0 + 1.0 + 4.0 + 10.0);
        assert_eq!(get_margin_empty(m), 10.0);
    }

    #[test]
    fn colorid_and_cursor() {
        let ctx = TreeDrawContext { active_geometry_nodes_viewer: Some(5), ..Default::default() };
        let mut viewer = DrawNode::new(5, "GeometryNodeViewer");
        viewer.node_class = NodeClass::Output;
        assert_eq!(node_get_colorid(&ctx, &viewer), "TH_NODE_OUTPUT");
        viewer.identifier = 6;
        assert_eq!(node_get_colorid(&ctx, &viewer), "TH_NODE");
        assert_eq!(node_get_resize_cursor(0), "WM_CURSOR_DEFAULT");
        assert_eq!(node_get_resize_cursor(resize_direction::TOP), "WM_CURSOR_Y_MOVE");
        assert_eq!(
            node_get_resize_cursor(resize_direction::TOP | resize_direction::RIGHT),
            "WM_CURSOR_EDIT"
        );
        let frame = DrawNode::new(1, "NodeFrame");
        assert_eq!(node_set_cursor(true, false, Some(&frame), 0, false), "WM_CURSOR_NSEW_SCROLL");
    }

    #[test]
    fn draw_plan_and_labels() {
        let ctx = TreeDrawContext::default();
        let mut node = DrawNode::new(1, "X");
        node.flag |= node_flag::MUTED;
        let reroute = DrawNode::new(2, "NodeReroute");
        let plan = node_draw_nodetree_plan(&ctx, &[node, reroute], 1.0);
        assert!(plan.iter().any(|c| matches!(c, DrawCommand::MuteLine { .. })));
        assert!(plan.iter().any(|c| matches!(c, DrawCommand::Reroute { .. })));
        assert_eq!(format_execution_time(1_500_000), "1.5 ms");
        assert_eq!(node_socket_get_label("Value", ""), "Value");
    }
}
