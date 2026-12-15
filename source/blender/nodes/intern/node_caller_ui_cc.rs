//! Rust port of `source/blender/nodes/intern/node_caller_ui.cc` (upstream 7d892b4e).
//! Caller-UI layout logic: interface panel visibility/activity recursion,
//! panel draw planning (header toggle, skip-first, inactive header), and
//! built-in closure value drawing decisions, over layout stand-ins.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/intern/node_caller_ui.cc";
pub const ORIGINAL_LINES: u32 = 295;
pub const STATUS: &str =
    "written-partial: real uiLayout/RNA drawing omitted (draw-plan stand-ins)";

pub const NODE_INTERFACE_SOCKET_INPUT: u32 = 1 << 0;
pub const NODE_INTERFACE_SOCKET_HIDE_IN_MODIFIER: u32 = 1 << 1;

#[derive(Clone, Debug, PartialEq)]
pub struct InterfaceSocket {
    pub identifier: String,
    pub flag: u32,
}

impl InterfaceSocket {
    pub fn is_input(&self) -> bool {
        self.flag & NODE_INTERFACE_SOCKET_INPUT != 0
    }
    pub fn hide_in_modifier(&self) -> bool {
        self.flag & NODE_INTERFACE_SOCKET_HIDE_IN_MODIFIER != 0
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InterfaceItem {
    Socket(InterfaceSocket),
    Panel(InterfacePanel),
}

#[derive(Clone, Debug, PartialEq)]
pub struct InterfacePanel {
    pub identifier: String,
    pub name: String,
    pub description: String,
    pub items: Vec<InterfaceItem>,
    /// Index into items of the header toggle socket, if any.
    pub header_toggle_index: Option<usize>,
}

impl InterfacePanel {
    pub fn header_toggle_socket(&self) -> Option<&InterfaceSocket> {
        match self.header_toggle_index.and_then(|i| self.items.get(i)) {
            Some(InterfaceItem::Socket(s)) => Some(s),
            _ => None,
        }
    }
}

fn panel_any_socket<F: Fn(&InterfaceSocket) -> bool>(panel: &InterfacePanel, f: &F) -> bool {
    for item in &panel.items {
        match item {
            InterfaceItem::Socket(s) => {
                if s.hide_in_modifier() || !s.is_input() {
                    continue;
                }
                if f(s) {
                    return true;
                }
            }
            InterfaceItem::Panel(p) => {
                if panel_any_socket(p, f) {
                    return true;
                }
            }
        }
    }
    false
}

pub fn interface_panel_has_socket<F: Fn(&InterfaceSocket) -> bool>(
    panel: &InterfacePanel,
    input_is_visible: F,
) -> bool {
    panel_any_socket(panel, &input_is_visible)
}

pub fn interface_panel_affects_output<F: Fn(&InterfaceSocket) -> bool>(
    panel: &InterfacePanel,
    input_is_active: F,
) -> bool {
    panel_any_socket(panel, &input_is_active)
}

#[derive(Clone, Debug, PartialEq)]
pub enum DrawStep {
    PanelHeader {
        panel_open_name: String,
        label: String,
        toggle_socket: Option<String>,
        header_active: bool,
        tooltip: String,
    },
    SocketProperty {
        identifier: String,
        parent_name: Option<String>,
    },
    SubPanel(String),
}

/// Plan `draw_interface_panel_as_panel` + content: nothing if no visible
/// socket; header toggle consumes the first item (`skip_first`); header is
/// inactive when no input affects the output.
pub fn draw_interface_panel_plan<V, A>(
    panel: &InterfacePanel,
    input_is_visible: &V,
    input_is_active: &A,
) -> Vec<DrawStep>
where
    V: Fn(&InterfaceSocket) -> bool,
    A: Fn(&InterfaceSocket) -> bool,
{
    if !interface_panel_has_socket(panel, input_is_visible) {
        return Vec::new();
    }
    let toggle = panel
        .header_toggle_socket()
        .filter(|s| !s.hide_in_modifier())
        .map(|s| s.identifier.clone());
    let skip_first = toggle.is_some();
    let mut steps = vec![DrawStep::PanelHeader {
        panel_open_name: format!("open_{}", panel.identifier),
        label: panel.name.clone(),
        toggle_socket: toggle,
        header_active: interface_panel_affects_output(panel, input_is_active),
        tooltip: panel.description.clone(),
    }];
    steps.extend(draw_interface_panel_content_plan(
        panel,
        input_is_visible,
        input_is_active,
        skip_first,
        Some(&panel.name),
    ));
    steps
}

pub fn draw_interface_panel_content_plan<V, A>(
    panel: &InterfacePanel,
    input_is_visible: &V,
    input_is_active: &A,
    skip_first: bool,
    parent_name: Option<&str>,
) -> Vec<DrawStep>
where
    V: Fn(&InterfaceSocket) -> bool,
    A: Fn(&InterfaceSocket) -> bool,
{
    let mut steps = Vec::new();
    for item in panel.items.iter().skip(if skip_first { 1 } else { 0 }) {
        match item {
            InterfaceItem::Panel(p) => {
                let sub = draw_interface_panel_plan(p, input_is_visible, input_is_active);
                if !sub.is_empty() {
                    steps.push(DrawStep::SubPanel(p.identifier.clone()));
                    steps.extend(sub);
                }
            }
            InterfaceItem::Socket(s) => {
                if s.is_input() && !s.hide_in_modifier() {
                    steps.push(DrawStep::SocketProperty {
                        identifier: s.identifier.clone(),
                        parent_name: parent_name.map(|n| n.to_string()),
                    });
                }
            }
        }
    }
    steps
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClosureSocketValueType {
    None,
    FloatCurve,
    VectorCurves,
    RgbCurves,
    ColorRamp,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CurveMappingLabels {
    None,
    Xyz,
    Crgb,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ClosureDraw {
    Nothing,
    CurveMapping { prop: String, labels: CurveMappingLabels, preview: bool },
    ColorRamp { prop: String, preview: bool },
}

pub fn draw_builtin_closure_value(
    ty: ClosureSocketValueType,
    preview: bool,
    curve_mapping_name: &str,
    color_ramp_name: &str,
) -> ClosureDraw {
    match ty {
        ClosureSocketValueType::None => ClosureDraw::Nothing,
        ClosureSocketValueType::FloatCurve => ClosureDraw::CurveMapping {
            prop: curve_mapping_name.into(),
            labels: CurveMappingLabels::None,
            preview,
        },
        ClosureSocketValueType::VectorCurves => ClosureDraw::CurveMapping {
            prop: curve_mapping_name.into(),
            labels: CurveMappingLabels::Xyz,
            preview,
        },
        ClosureSocketValueType::RgbCurves => ClosureDraw::CurveMapping {
            prop: curve_mapping_name.into(),
            labels: CurveMappingLabels::Crgb,
            preview,
        },
        ClosureSocketValueType::ColorRamp => ClosureDraw::ColorRamp {
            prop: color_ramp_name.into(),
            preview,
        },
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ClosurePanelDraw {
    Nothing,
    Expanded { label: Option<String>, value: ClosureDraw },
    Collapsible { expanded_prop: String, label: String, body: Option<ClosureDraw>, header_preview: Option<ClosureDraw> },
}

/// `draw_builtin_closure_value_panel`: None type draws nothing; always-expanded
/// draws label (unless optional) + full value; otherwise a collapsible panel
/// whose body holds the full value and header row the preview.
pub fn draw_builtin_closure_value_panel(
    ty: ClosureSocketValueType,
    expanded_prop: &str,
    label: &str,
    always_expanded: bool,
    optional_label: bool,
    body_open: bool,
    curve_mapping_name: &str,
    color_ramp_name: &str,
) -> ClosurePanelDraw {
    if ty == ClosureSocketValueType::None {
        return ClosurePanelDraw::Nothing;
    }
    if always_expanded {
        return ClosurePanelDraw::Expanded {
            label: if optional_label { None } else { Some(label.into()) },
            value: draw_builtin_closure_value(ty, false, curve_mapping_name, color_ramp_name),
        };
    }
    ClosurePanelDraw::Collapsible {
        expanded_prop: expanded_prop.into(),
        label: label.into(),
        body: if body_open {
            Some(draw_builtin_closure_value(ty, false, curve_mapping_name, color_ramp_name))
        } else {
            None
        },
        header_preview: if body_open {
            None
        } else {
            Some(draw_builtin_closure_value(ty, true, curve_mapping_name, color_ramp_name))
        },
    }
}

/// Toggle-expanded callback effect: flip the boolean property if it exists.
pub fn toggle_expanded(current: Option<bool>) -> Option<bool> {
    current.map(|v| !v)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sock(id: &str, flag: u32) -> InterfaceItem {
        InterfaceItem::Socket(InterfaceSocket { identifier: id.into(), flag })
    }
    #[test]
    fn panel_visibility_recursion() {
        let panel = InterfacePanel {
            identifier: "P".into(),
            name: "Panel".into(),
            description: "d".into(),
            header_toggle_index: None,
            items: vec![
                sock("hidden", NODE_INTERFACE_SOCKET_INPUT | NODE_INTERFACE_SOCKET_HIDE_IN_MODIFIER),
                InterfaceItem::Panel(InterfacePanel {
                    identifier: "Q".into(),
                    name: "Q".into(),
                    description: String::new(),
                    header_toggle_index: None,
                    items: vec![sock("in", NODE_INTERFACE_SOCKET_INPUT)],
                }),
            ],
        };
        assert!(interface_panel_has_socket(&panel, |_| true));
        assert!(!interface_panel_affects_output(&panel, |_| false));
        let plan = draw_interface_panel_plan(&panel, &|_| true, &|_| false);
        match &plan[0] {
            DrawStep::PanelHeader { panel_open_name, header_active, .. } => {
                assert_eq!(panel_open_name, "open_P");
                assert!(!header_active);
            }
            other => panic!("{other:?}"),
        }
    }
    #[test]
    fn header_toggle_skips_first() {
        let panel = InterfacePanel {
            identifier: "P".into(),
            name: "Panel".into(),
            description: String::new(),
            header_toggle_index: Some(0),
            items: vec![
                sock("toggle", NODE_INTERFACE_SOCKET_INPUT),
                sock("value", NODE_INTERFACE_SOCKET_INPUT),
            ],
        };
        let plan = draw_interface_panel_plan(&panel, &|_| true, &|_| true);
        assert_eq!(plan.len(), 2);
        assert!(matches!(&plan[1], DrawStep::SocketProperty { identifier, .. } if identifier == "value"));
    }
    #[test]
    fn closure_draws() {
        assert_eq!(
            draw_builtin_closure_value(ClosureSocketValueType::RgbCurves, true, "cm", "cr"),
            ClosureDraw::CurveMapping { prop: "cm".into(), labels: CurveMappingLabels::Crgb, preview: true }
        );
        assert_eq!(
            draw_builtin_closure_value_panel(
                ClosureSocketValueType::None, "e", "L", false, false, false, "cm", "cr"
            ),
            ClosurePanelDraw::Nothing
        );
        assert_eq!(toggle_expanded(Some(true)), Some(false));
        assert_eq!(toggle_expanded(None), None);
    }
}
