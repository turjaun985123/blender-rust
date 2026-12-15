//! Interface template: `interface_template_node_inputs.cc` (upstream Blender, commit 7d892b4e).
//! Rust conversion over self-contained stand-ins; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/editors/interface/templates/interface_template_node_inputs.cc";
pub const ORIGINAL_LINES: u32 = 248;
pub const STATUS: &str = "written-partial: socket button drawing and RNA node pointers omitted; input/panel traversal, used-input detection and closure handling implemented over stand-ins";

//! Node-inputs template: draws a node's input sockets grouped by panels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SocketKind { Float, Int, Bool, Vector, Color, String, Shader, Geometry, Closure, Menu }
impl SocketKind { pub fn is_value(self) -> bool { matches!(self,
    Self::Float|Self::Int|Self::Bool|Self::Vector|Self::Color|Self::String|Self::Menu) } }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NodeSocket { pub name: String, pub kind: SocketKind, pub linked: bool,
    pub hide_value: bool, pub enabled: bool, pub panel: Option<String> }
impl NodeSocket {
    pub fn new(name: &str, kind: SocketKind) -> Self { Self { name: name.into(), kind,
        linked: false, hide_value: false, enabled: true, panel: None } }
    /// A socket shows an editable value only when unlinked and not hidden.
    pub fn shows_value(&self) -> bool { self.kind.is_value() && !self.linked && !self.hide_value }
    pub fn is_used(&self) -> bool { self.enabled && (self.linked || self.shows_value()) }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PanelDecl { pub name: String, pub default_closed: bool, pub children: Vec<PanelDecl> }
impl PanelDecl { pub fn new(name: &str) -> Self { Self { name: name.into(),
    default_closed: false, children: Vec::new() } } }
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InputRow { Socket { name: String, kind: SocketKind, shows_value: bool },
    PanelHeader { name: String, default_closed: bool }, ClosureSocket { name: String } }
/// panel_has_used_inputs: any socket assigned to this panel (or nested
/// panels) that is used keeps the panel visible.
pub fn panel_has_used_inputs(panel: &PanelDecl, sockets: &[NodeSocket]) -> bool {
    sockets.iter().any(|s| s.panel.as_deref() == Some(panel.name.as_str()) && s.is_used())
        || panel.children.iter().any(|c| panel_has_used_inputs(c, sockets))
}
/// Recursive draw plan: top-level sockets first in declaration order
/// interleaved with panels that have used inputs.
pub fn draw_node_inputs(sockets: &[NodeSocket], panels: &[PanelDecl]) -> Vec<InputRow> {
    let mut rows = Vec::new();
    for s in sockets.iter().filter(|s| s.panel.is_none()) { rows.push(socket_row(s)); }
    for panel in panels { draw_panel(panel, sockets, &mut rows); }
    rows
}
fn socket_row(s: &NodeSocket) -> InputRow {
    if s.kind == SocketKind::Closure { InputRow::ClosureSocket { name: s.name.clone() } }
    else { InputRow::Socket { name: s.name.clone(), kind: s.kind, shows_value: s.shows_value() } }
}
fn draw_panel(panel: &PanelDecl, sockets: &[NodeSocket], rows: &mut Vec<InputRow>) {
    if !panel_has_used_inputs(panel, sockets) { return; }
    rows.push(InputRow::PanelHeader { name: panel.name.clone(), default_closed: panel.default_closed });
    for s in sockets.iter().filter(|s| s.panel.as_deref() == Some(panel.name.as_str())) {
        rows.push(socket_row(s)); }
    for child in &panel.children { draw_panel(child, sockets, rows); }
}
/// Compositor strip inputs reuse the same traversal.
pub fn template_compositor_strip_inputs(sockets: &[NodeSocket], panels: &[PanelDecl]) -> Vec<InputRow> {
    draw_node_inputs(sockets, panels) }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn linked_socket_hides_value_and_empty_panel_skipped() {
        let mut a = NodeSocket::new("Factor", SocketKind::Float); a.linked = true;
        let mut b = NodeSocket::new("Color", SocketKind::Color); b.panel = Some("P".into());
        let rows = draw_node_inputs(&[a, b], &[PanelDecl::new("P"), PanelDecl::new("Empty")]);
        assert_eq!(rows.len(), 3);
        assert!(matches!(rows[0], InputRow::Socket { shows_value: false, .. }));
    }
    #[test] fn closure_row() {
        let rows = draw_node_inputs(&[NodeSocket::new("Closure", SocketKind::Closure)], &[]);
        assert!(matches!(rows[0], InputRow::ClosureSocket { .. }));
    }
}
