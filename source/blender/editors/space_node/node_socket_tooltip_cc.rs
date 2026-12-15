//! Rust conversion of Blender `node_socket_tooltip.cc`: socket tooltip
//! construction (label, description, evaluated/default value, bundle type,
//! Python expression). Eval-log values are modelled as a value enum; the
//! geometry/field log formatting is reduced to component summaries.
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_node/node_socket_tooltip.cc";
pub const ORIGINAL_LINES: u32 = 1111;
pub const STATUS: &str = "written-partial: eval-log geometry/field/grid internals and UI tooltip rendering omitted; block order, label/description rules and value formatting modelled";
pub const SOCK_FLOAT: i32 = 0;
pub const SOCK_VECTOR: i32 = 1;
pub const SOCK_RGBA: i32 = 2;
pub const SOCK_SHADER: i32 = 3;
pub const SOCK_BOOLEAN: i32 = 4;
pub const SOCK_INT: i32 = 6;
pub const SOCK_STRING: i32 = 7;
pub const SOCK_MENU: i32 = 15;
pub const NTREE_GEOMETRY: i32 = 3;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TooltipBlockType { Label, Description, Value, BundleType, Python }
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TooltipField {
    Header(String), Text(String), Mono(String), Alert(String), Space,
    BlockStart(TooltipBlockType),
}
#[derive(Debug, Clone, PartialEq)]
pub enum SocketValue {
    Unknown, None, Bool(bool), Int(i32), Float(f32), Float2([f32; 2]),
    Float3([f32; 3]), Float4([f32; 4]), Color([f32; 4]), Quaternion([f32; 4]),
    Matrix([[f32; 4]; 4]), String(String), Menu(String, String),
    Object(String), DataBlock(String, String), Geometry(Vec<String>),
    Field(Vec<String>, String), Grid(bool), Bundle(Vec<(String, String)>),
    Closure(Vec<(String, String)>, Vec<(String, String)>),
    MultiInput(Vec<SocketValue>),
}
#[derive(Debug, Clone, PartialEq)]
pub struct SocketInfo {
    pub idname: String, pub label: String, pub description: String,
    pub declaration_description: Option<String>, pub socket_type: i32,
    pub is_output: bool, pub optional_label: bool, pub is_multi_input: bool,
    pub value: Option<SocketValue>, pub expected_bundle: Vec<(String, String)>,
    pub python_expression: Option<String>,
}
impl Default for SocketInfo {
    fn default() -> Self { Self { idname: "NodeSocketFloat".into(), label: String::new(),
        description: String::new(), declaration_description: None, socket_type: SOCK_FLOAT,
        is_output: false, optional_label: false, is_multi_input: false, value: None,
        expected_bundle: Vec::new(), python_expression: None } } }
#[derive(Debug, Clone, PartialEq)]
pub struct NodeInfo { pub is_reroute: bool, pub is_dangling_reroute: bool }
pub struct SocketTooltipBuilder {
    pub fields: Vec<TooltipField>,
    last_block_type: Option<TooltipBlockType>,
    tree_type: i32, node: NodeInfo, socket: SocketInfo,
}
impl SocketTooltipBuilder {
    pub fn new(tree_type: i32, node: NodeInfo, socket: SocketInfo) -> Self {
        Self { fields: Vec::new(), last_block_type: None, tree_type, node, socket } }
    fn start_block(&mut self, block: TooltipBlockType) {
        if self.last_block_type.is_some() && self.last_block_type != Some(block) {
            self.fields.push(TooltipField::Space);
        }
        self.fields.push(TooltipField::BlockStart(block));
        self.last_block_type = Some(block);
    }
    fn text(&mut self, s: impl Into<String>) { self.fields.push(TooltipField::Text(s.into())); }
    fn mono(&mut self, s: impl Into<String>) { self.fields.push(TooltipField::Mono(s.into())); }
    fn space(&mut self) { self.fields.push(TooltipField::Space); }
    pub fn build(mut self) -> Vec<TooltipField> {
        if self.socket.idname == "NodeSocketVirtual" {
            self.text("Connect a link to create a new socket.");
            return self.fields;
        }
        if self.node.is_dangling_reroute {
            self.fields.push(TooltipField::Alert("Dangling reroute nodes are ignored.".into()));
            return self.fields;
        }
        if self.should_show_label() { self.build_tooltip_label(); }
        self.build_tooltip_description();
        self.build_tooltip_value();
        self.build_tooltip_expected_bundle_type();
        self.build_python();
        self.space(); // bottom padding
        self.fields
    }
    fn socket_description(&self) -> Option<String> {
        if let Some(desc) = &self.socket.declaration_description {
            if !desc.is_empty() { return Some(desc.clone()); }
        }
        if self.socket.description.is_empty() { None }
        else { Some(self.socket.description.clone()) }
    }
    fn should_show_label(&self) -> bool {
        if self.socket_description().unwrap_or_default().is_empty() { return true; }
        if self.socket.is_output { return false; }
        if self.socket.socket_type == SOCK_MENU { return true; }
        self.socket.optional_label
    }
    fn build_tooltip_label(&mut self) {
        self.start_block(TooltipBlockType::Label);
        let label = if self.node.is_reroute { "Reroute".to_string() }
            else { self.socket.label.clone() };
        self.fields.push(TooltipField::Header(label));
    }
    fn build_tooltip_description(&mut self) {
        let Some(mut desc) = self.socket_description() else { return };
        if desc.is_empty() { return; }
        if !desc.ends_with('.') { desc.push('.'); }
        self.start_block(TooltipBlockType::Description);
        self.text(desc);
    }
    fn build_tooltip_value(&mut self) {
        // Geometry trees always show the value block; others only with a value.
        if self.socket.value.is_none() && self.tree_type != NTREE_GEOMETRY { return; }
        self.start_block(TooltipBlockType::Value);
        match self.socket.value.clone() {
            None => self.mono("Value: Unknown (not evaluated)"),
            Some(value) => self.format_value(&value),
        }
    }
    fn value_and_type(&mut self, value: &str, type_name: &str) {
        self.mono(format!("Value: {value}"));
        self.space();
        self.mono(format!("Type: {type_name}"));
    }
    fn format_value(&mut self, value: &SocketValue) {
        match value {
            SocketValue::Unknown => self.mono("Value: Unknown (not evaluated)"),
            SocketValue::None => self.mono("Values: None"),
            SocketValue::Bool(v) => self.value_and_type(if *v { "True" } else { "False" }, "Boolean"),
            SocketValue::Int(v) => self.value_and_type(&v.to_string(), "Integer"),
            SocketValue::Float(v) => self.value_and_type(&format_float(*v), "Float"),
            SocketValue::Float2(v) => self.value_and_type(&format_vec(v), "2D Vector"),
            SocketValue::Float3(v) => self.value_and_type(&format_vec(v), "Vector"),
            SocketValue::Float4(v) => self.value_and_type(&format_vec(v), "4D Vector"),
            SocketValue::Color(v) => self.value_and_type(&format_vec(v), "Color"),
            SocketValue::Quaternion(v) => self.value_and_type(&format_vec(v), "Quaternion"),
            SocketValue::Matrix(rows) => {
                self.mono("Value:");
                for row in rows { self.mono(format_vec(row)); }
                self.space();
                self.mono("Type: 4x4 Float Matrix");
            }
            SocketValue::String(v) => self.value_and_type(&format!("\"{v}\""), "String"),
            SocketValue::Menu(name, desc) => {
                self.value_and_type(name, "Menu");
                if !desc.is_empty() { self.space(); self.text(desc.clone()); }
            }
            SocketValue::Object(name) => self.value_and_type(name, "Object"),
            SocketValue::DataBlock(name, kind) => self.value_and_type(name, kind),
            SocketValue::Geometry(components) => {
                self.mono("Geometry components:");
                for component in components { self.mono(format!("\u{2022} {component}")); }
                self.space();
                self.mono("Type: Geometry Set");
            }
            SocketValue::Field(inputs, type_name) => {
                self.mono("Field depending on:");
                for input in inputs { self.mono(format!("\u{2022} {input}")); }
                self.space();
                self.mono(format!("Type: {type_name}"));
            }
            SocketValue::Grid(empty) => self.value_and_type(
                if *empty { "None" } else { "Volume Grid" }, "Volume Grid"),
            SocketValue::Bundle(items) => {
                if items.is_empty() { self.mono("Values: None"); }
                else {
                    self.mono("Values:");
                    let mut sorted = items.clone();
                    sorted.sort_by(|a, b| natural_cmp(&a.0, &b.0));
                    for (key, type_name) in sorted {
                        self.space();
                        self.mono(format!("\u{2022} \"{key}\" ({type_name})"));
                    }
                }
                self.space();
                self.mono("Type: Bundle");
            }
            SocketValue::Closure(inputs, outputs) => {
                if inputs.is_empty() && outputs.is_empty() { self.mono("Value: None"); }
                for (title, items) in [("Inputs:", inputs), ("Outputs:", outputs)] {
                    if !items.is_empty() {
                        self.mono(title);
                        for (key, type_name) in items {
                            self.space();
                            self.mono(format!("\u{2022} \"{key}\" ({type_name})"));
                        }
                    }
                }
                self.space();
                self.mono("Type: Closure");
            }
            SocketValue::MultiInput(values) => {
                if values.is_empty() { self.mono("Values: None"); }
                for (i, value) in values.iter().enumerate() {
                    if i > 0 { self.space(); }
                    self.mono(format!("{}:", i + 1));
                    self.space();
                    self.format_value(value);
                }
            }
        }
    }
    fn build_tooltip_expected_bundle_type(&mut self) {
        if self.socket.expected_bundle.is_empty() { return; }
        self.start_block(TooltipBlockType::BundleType);
        self.mono("Expected Bundle:");
        let mut items = self.socket.expected_bundle.clone();
        items.sort_by(|a, b| natural_cmp(&a.0, &b.0));
        for (key, type_name) in items {
            self.space();
            self.mono(format!("\u{2022} \"{key}\" ({type_name})"));
        }
    }
    fn build_python(&mut self) {
        if let Some(expr) = self.socket.python_expression.clone() {
            self.start_block(TooltipBlockType::Python);
            self.mono(expr);
        }
    }
}
pub fn build_socket_tooltip(tree_type: i32, node: NodeInfo, socket: SocketInfo) -> Vec<TooltipField> {
    SocketTooltipBuilder::new(tree_type, node, socket).build()
}
fn format_float(v: f32) -> String {
    if v == v.trunc() && v.abs() < 1e7 { format!("{v:.1}") } else { format!("{v}") } }
fn format_vec<const N: usize>(v: &[f32; N]) -> String {
    let parts: Vec<String> = v.iter().map(|x| format_float(*x)).collect();
    format!("({})", parts.join(", "))
}
/// Natural (number-aware) case-insensitive comparison for bundle keys.
pub fn natural_cmp(a: &str, b: &str) -> std::cmp::Ordering {
    let (a, b) = (a.to_lowercase(), b.to_lowercase());
    let (mut ai, mut bi) = (a.chars().peekable(), b.chars().peekable());
    loop {
        match (ai.peek(), bi.peek()) {
            (None, None) => return std::cmp::Ordering::Equal,
            (None, Some(_)) => return std::cmp::Ordering::Less,
            (Some(_), None) => return std::cmp::Ordering::Greater,
            (Some(x), Some(y)) if x.is_ascii_digit() && y.is_ascii_digit() => {
                let na: String = std::iter::from_fn(|| ai.next_if(|c| c.is_ascii_digit())).collect();
                let nb: String = std::iter::from_fn(|| bi.next_if(|c| c.is_ascii_digit())).collect();
                let ord = na.trim_start_matches('0').len().cmp(&nb.trim_start_matches('0').len())
                    .then_with(|| na.cmp(&nb));
                if ord != std::cmp::Ordering::Equal { return ord; }
            }
            (Some(x), Some(y)) => {
                if x != y { return x.cmp(y); }
                ai.next(); bi.next();
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn node() -> NodeInfo { NodeInfo { is_reroute: false, is_dangling_reroute: false } }
    #[test] fn extend_and_dangling() {
        let mut s = SocketInfo::default(); s.idname = "NodeSocketVirtual".into();
        assert_eq!(build_socket_tooltip(0, node(), s),
                   vec![TooltipField::Text("Connect a link to create a new socket.".into())]);
        let dangling = NodeInfo { is_reroute: true, is_dangling_reroute: true };
        assert!(matches!(build_socket_tooltip(0, dangling, SocketInfo::default())[0],
                         TooltipField::Alert(_)));
    }
    #[test] fn label_description_value_order() {
        let mut s = SocketInfo::default();
        s.label = "Fac".into(); s.description = "Blend factor".into();
        s.value = Some(SocketValue::Float(0.5));
        let fields = build_socket_tooltip(NTREE_GEOMETRY, node(), s);
        assert!(fields.contains(&TooltipField::Text("Blend factor.".into())));
        assert!(fields.contains(&TooltipField::Mono("Value: 0.5".into())));
        assert_eq!(fields.last(), Some(&TooltipField::Space));
    }
    #[test] fn output_label_hidden_with_description() {
        let mut s = SocketInfo::default();
        s.label = "Color".into(); s.description = "Result".into(); s.is_output = true;
        let fields = build_socket_tooltip(0, node(), s);
        assert!(!fields.iter().any(|f| matches!(f, TooltipField::Header(_))));
    }
    #[test] fn bundle_sorted_naturally() {
        let mut s = SocketInfo::default();
        s.value = Some(SocketValue::Bundle(vec![
            ("item10".into(), "Float".into()), ("item2".into(), "Float".into())]));
        let fields = build_socket_tooltip(NTREE_GEOMETRY, node(), s);
        let pos2 = fields.iter().position(|f| matches!(f, TooltipField::Mono(m) if m.contains("item2")));
        let pos10 = fields.iter().position(|f| matches!(f, TooltipField::Mono(m) if m.contains("item10")));
        assert!(pos2 < pos10);
    }
    #[test] fn unknown_value_in_geometry_tree() {
        let fields = build_socket_tooltip(NTREE_GEOMETRY, node(), SocketInfo::default());
        assert!(fields.contains(&TooltipField::Mono("Value: Unknown (not evaluated)".into())));
        let fields = build_socket_tooltip(0, node(), SocketInfo::default());
        assert!(!fields.iter().any(|f| matches!(f, TooltipField::Mono(_))));
    }
}
