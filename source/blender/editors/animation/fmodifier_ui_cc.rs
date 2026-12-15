//! Rust port of `source/blender/editors/animation/fmodifier_ui.cc`.
//! F-Curve modifier panel registration and layout definitions as
//! data, plus list reorder/expand/envelope-point logic over
//! stand-ins. uiLayout/RNA execution is recorded as layout items.

pub const ORIGINAL_PATH: &str = "source/blender/editors/animation/fmodifier_ui.cc";
pub const ORIGINAL_LINES: u32 = 1056;
pub const STATUS: &str = "written-partial: uiLayout/PanelType registration in window manager, RNA property binding and space-specific context lookup (layouts recorded as data)";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FModifierType {
    Generator,
    FnGenerator,
    Cycles,
    Noise,
    Envelope,
    Limits,
    Stepped,
    Smooth,
}
impl FModifierType {
    pub fn name(&self) -> &'static str {
        match self {
            Self::Generator => "Generator",
            Self::FnGenerator => "Built-in Function",
            Self::Cycles => "Cycles",
            Self::Noise => "Noise",
            Self::Envelope => "Envelope",
            Self::Limits => "Limits",
            Self::Stepped => "Stepped Interpolation",
            Self::Smooth => "Smooth",
        }
    }
    /// Panel id suffix: `{prefix}_PT_{name}` in the original.
    pub fn panel_suffix(&self) -> &'static str {
        match self {
            Self::Generator => "generator",
            Self::FnGenerator => "fn_generator",
            Self::Cycles => "cycles",
            Self::Noise => "noise",
            Self::Envelope => "envelope",
            Self::Limits => "limits",
            Self::Stepped => "stepped",
            Self::Smooth => "smooth",
        }
    }
    pub const ALL: [Self; 8] = [
        Self::Generator,
        Self::FnGenerator,
        Self::Cycles,
        Self::Noise,
        Self::Envelope,
        Self::Limits,
        Self::Stepped,
        Self::Smooth,
    ];
}

#[derive(Clone, Debug, PartialEq)]
pub struct EnvelopePoint {
    pub frame: f32,
    pub min: f32,
    pub max: f32,
}
#[derive(Clone, Debug, PartialEq)]
pub struct FModifier {
    pub name: String,
    pub mod_type: FModifierType,
    pub active: bool,
    pub expanded: bool,
    pub influence: f32,
    pub use_influence: bool,
    pub use_frame_range: bool,
    pub frame_start: f32,
    pub frame_end: f32,
    pub blend_in: f32,
    pub blend_out: f32,
    /// Type-specific numeric properties by RNA identifier.
    pub props: Vec<(String, f32)>,
    pub envelope_points: Vec<EnvelopePoint>,
}
impl FModifier {
    pub fn new(mod_type: FModifierType) -> Self {
        Self {
            name: mod_type.name().to_string(),
            mod_type,
            active: true,
            expanded: true,
            influence: 1.0,
            use_influence: false,
            use_frame_range: false,
            frame_start: 0.0,
            frame_end: 0.0,
            blend_in: 0.0,
            blend_out: 0.0,
            props: default_props(mod_type),
            envelope_points: Vec::new(),
        }
    }
    pub fn prop(&self, id: &str) -> Option<f32> {
        self.props.iter().find(|(k, _)| k == id).map(|(_, v)| *v)
    }
    pub fn set_prop(&mut self, id: &str, value: f32) -> bool {
        match self.props.iter_mut().find(|(k, _)| k == id) {
            Some(slot) => {
                slot.1 = value;
                true
            }
            None => false,
        }
    }
    /// Influence at a frame including frame-range blending; inactive
    /// modifiers contribute nothing.
    pub fn influence_at(&self, frame: f32) -> f32 {
        if !self.active {
            return 0.0;
        }
        let base = if self.use_influence { self.influence.clamp(0.0, 1.0) } else { 1.0 };
        if !self.use_frame_range {
            return base;
        }
        if frame < self.frame_start || frame > self.frame_end {
            return 0.0;
        }
        let mut f = base;
        if self.blend_in > 0.0 && frame < self.frame_start + self.blend_in {
            f *= (frame - self.frame_start) / self.blend_in;
        }
        if self.blend_out > 0.0 && frame > self.frame_end - self.blend_out {
            f *= (self.frame_end - frame) / self.blend_out;
        }
        f.clamp(0.0, 1.0)
    }
}
pub fn default_props(t: FModifierType) -> Vec<(String, f32)> {
    let pairs: &[(&str, f32)] = match t {
        FModifierType::Generator => &[("poly_order", 1.0), ("coefficients_0", 0.0), ("coefficients_1", 1.0)],
        FModifierType::FnGenerator => &[("function_type", 0.0), ("amplitude", 1.0), ("phase_multiplier", 1.0), ("phase_offset", 0.0), ("value_offset", 0.0)],
        FModifierType::Cycles => &[("mode_before", 0.0), ("cycles_before", 0.0), ("mode_after", 0.0), ("cycles_after", 0.0)],
        FModifierType::Noise => &[("blend_type", 0.0), ("scale", 1.0), ("strength", 1.0), ("offset", 0.0), ("phase", 0.0), ("depth", 0.0), ("lacunarity", 2.0), ("roughness", 0.5)],
        FModifierType::Envelope => &[("default_min", -1.0), ("default_max", 1.0)],
        FModifierType::Limits => &[("use_min_x", 0.0), ("use_max_x", 0.0), ("use_min_y", 0.0), ("use_max_y", 0.0), ("min_x", 0.0), ("max_x", 0.0), ("min_y", 0.0), ("max_y", 0.0)],
        FModifierType::Stepped => &[("frame_step", 2.0), ("frame_offset", 0.0), ("use_frame_start", 0.0), ("use_frame_end", 0.0)],
        FModifierType::Smooth => &[("sigma", 1.0), ("filter_width", 10.0)],
    };
    pairs.iter().map(|(k, v)| (k.to_string(), *v)).collect()
}

/// Panel registration record (`fmodifier_panel_register`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PanelDef {
    pub idname: String,
    pub label: String,
    pub category: &'static str,
    pub parent_id: Option<String>,
    pub default_closed: bool,
    pub header_expand: bool,
    pub instanced: bool,
}
pub fn panel_idname(prefix: &str, t: FModifierType) -> String {
    format!("{prefix}_PT_{}", t.panel_suffix())
}
/// Main panel + "influence"/frame-range subpanels per modifier type,
/// for a space prefix such as GRAPH or DOPESHEET.
pub fn register_panels(prefix: &str) -> Vec<PanelDef> {
    let mut out = Vec::new();
    for t in FModifierType::ALL {
        let id = panel_idname(prefix, t);
        out.push(PanelDef {
            idname: id.clone(),
            label: t.name().to_string(),
            category: "Modifiers",
            parent_id: None,
            default_closed: false,
            header_expand: true,
            instanced: true,
        });
        for (suffix, label) in [("influence", "Influence"), ("frame_range", "Frame Range")] {
            out.push(PanelDef {
                idname: format!("{id}_{suffix}"),
                label: label.to_string(),
                category: "Modifiers",
                parent_id: Some(id.clone()),
                default_closed: true,
                header_expand: false,
                instanced: false,
            });
        }
    }
    out
}

/// Layout items a panel draw emits.
#[derive(Clone, Debug, PartialEq)]
pub enum LayoutItem {
    Prop { id: &'static str, label: Option<&'static str> },
    Label(&'static str),
    ErrorLabel(&'static str),
    Operator(&'static str),
    EnvelopePointRow { index: usize, frame: f32, min: f32, max: f32 },
}
fn prop(id: &'static str) -> LayoutItem {
    LayoutItem::Prop { id, label: None }
}

/// Header: name, active toggle, delete button.
pub fn panel_header_layout(m: &FModifier) -> Vec<LayoutItem> {
    let _ = m;
    vec![
        LayoutItem::Prop { id: "name", label: Some("") },
        prop("active"),
        LayoutItem::Operator("GRAPH_OT_fmodifier_delete"),
    ]
}
pub fn influence_layout(m: &FModifier) -> Vec<LayoutItem> {
    let mut out = vec![prop("use_influence")];
    if m.use_influence {
        out.push(prop("influence"));
    }
    out
}
pub fn frame_range_layout(m: &FModifier) -> Vec<LayoutItem> {
    let mut out = vec![prop("use_frame_range")];
    if m.use_frame_range {
        out.extend([prop("frame_start"), prop("frame_end"), prop("blend_in"), prop("blend_out")]);
    }
    out
}

/// Per-type panel body (`*_panel_draw`). `index_in_stack` matters:
/// cycles/smooth warn when not first.
pub fn panel_layout(m: &FModifier, index_in_stack: usize) -> Vec<LayoutItem> {
    match m.mod_type {
        FModifierType::Generator => {
            let order = m.prop("poly_order").unwrap_or(1.0) as usize;
            let mut out = vec![prop("poly_order"), LayoutItem::Label("A"), LayoutItem::Label("B")];
            // Coefficient pairs, first row labelled y = (Ax + B).
            for i in 0..=order {
                out.push(LayoutItem::Prop {
                    id: "coefficients",
                    label: Some(if i == 0 { "y = (Ax + B)" } else { "x (Ax + B)" }),
                });
                let _ = i;
            }
            out
        }
        FModifierType::FnGenerator => vec![
            prop("function_type"),
            prop("amplitude"),
            prop("phase_multiplier"),
            prop("phase_offset"),
            prop("value_offset"),
        ],
        FModifierType::Cycles => {
            let mut out = Vec::new();
            if index_in_stack != 0 {
                out.push(LayoutItem::ErrorLabel("Modifier must be first in the stack."));
            }
            out.extend([prop("mode_before"), prop("cycles_before"), prop("mode_after"), prop("cycles_after")]);
            out
        }
        FModifierType::Noise => {
            let mut out = vec![
                prop("blend_type"),
                prop("scale"),
                prop("strength"),
                prop("offset"),
                prop("phase"),
                prop("depth"),
                prop("use_legacy_noise"),
            ];
            if m.prop("depth").unwrap_or(0.0) > 0.0 {
                out.extend([prop("lacunarity"), prop("roughness")]);
            }
            out
        }
        FModifierType::Envelope => {
            let mut out = vec![prop("default_min"), prop("default_max")];
            for (i, p) in m.envelope_points.iter().enumerate() {
                out.push(LayoutItem::EnvelopePointRow { index: i, frame: p.frame, min: p.min, max: p.max });
            }
            out.push(LayoutItem::Operator("GRAPH_OT_fmodifier_envelope_add_point"));
            out
        }
        FModifierType::Limits => vec![
            prop("use_min_x"),
            prop("min_x"),
            prop("use_max_x"),
            prop("max_x"),
            prop("use_min_y"),
            prop("min_y"),
            prop("use_max_y"),
            prop("max_y"),
        ],
        FModifierType::Stepped => vec![
            prop("frame_step"),
            prop("frame_offset"),
            prop("use_frame_start"),
            prop("frame_start"),
            prop("use_frame_end"),
            prop("frame_end"),
        ],
        FModifierType::Smooth => {
            let mut out = Vec::new();
            if index_in_stack != 0 {
                out.push(LayoutItem::ErrorLabel("Modifier must be first in the stack."));
            }
            out.extend([prop("sigma"), prop("filter_width")]);
            out
        }
    }
}

/// `fmodifier_reorder`: move panel's modifier to new index.
pub fn reorder(list: &mut Vec<FModifier>, from: usize, to: usize) -> bool {
    if from >= list.len() || to >= list.len() || from == to {
        return false;
    }
    let item = list.remove(from);
    list.insert(to, item);
    true
}
pub fn get_expand_flag(m: &FModifier) -> bool {
    m.expanded
}
pub fn set_expand_flag(m: &mut FModifier, expanded: bool) {
    m.expanded = expanded;
}
/// `delete_fmodifier_cb`.
pub fn delete_modifier(list: &mut Vec<FModifier>, index: usize) -> Option<FModifier> {
    (index < list.len()).then(|| list.remove(index))
}
/// Envelope add/delete point callbacks; points kept frame-sorted,
/// duplicate frames replace.
pub fn envelope_add_point(m: &mut FModifier, frame: f32) {
    let (min, max) = (
        m.prop("default_min").unwrap_or(-1.0),
        m.prop("default_max").unwrap_or(1.0),
    );
    match m.envelope_points.iter_mut().find(|p| p.frame == frame) {
        Some(p) => {
            p.min = min;
            p.max = max;
        }
        None => {
            m.envelope_points.push(EnvelopePoint { frame, min, max });
            m.envelope_points
                .sort_by(|a, b| a.frame.partial_cmp(&b.frame).unwrap_or(std::cmp::Ordering::Equal));
        }
    }
}
pub fn envelope_delete_point(m: &mut FModifier, index: usize) -> bool {
    if index < m.envelope_points.len() {
        m.envelope_points.remove(index);
        true
    } else {
        false
    }
}
/// Envelope min/max at frame by linear interpolation between points.
pub fn envelope_range_at(m: &FModifier, frame: f32) -> (f32, f32) {
    let default = (m.prop("default_min").unwrap_or(-1.0), m.prop("default_max").unwrap_or(1.0));
    let pts = &m.envelope_points;
    if pts.is_empty() {
        return default;
    }
    if frame <= pts[0].frame {
        return (pts[0].min, pts[0].max);
    }
    if frame >= pts[pts.len() - 1].frame {
        let p = &pts[pts.len() - 1];
        return (p.min, p.max);
    }
    for w in pts.windows(2) {
        if frame >= w[0].frame && frame <= w[1].frame {
            let t = (frame - w[0].frame) / (w[1].frame - w[0].frame).max(f32::EPSILON);
            return (
                w[0].min + (w[1].min - w[0].min) * t,
                w[0].max + (w[1].max - w[0].max) * t,
            );
        }
    }
    default
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn panels_and_layouts() {
        let panels = register_panels("GRAPH");
        assert_eq!(panels.len(), 24);
        assert_eq!(panels[0].idname, "GRAPH_PT_generator");
        let noise = FModifier::new(FModifierType::Noise);
        assert!(panel_layout(&noise, 0).contains(&prop("scale")));
        let cycles = FModifier::new(FModifierType::Cycles);
        assert!(matches!(panel_layout(&cycles, 1)[0], LayoutItem::ErrorLabel(_)));
        assert!(!matches!(panel_layout(&cycles, 0)[0], LayoutItem::ErrorLabel(_)));
    }
    #[test]
    fn influence_and_envelope() {
        let mut m = FModifier::new(FModifierType::Envelope);
        m.use_frame_range = true;
        m.frame_start = 10.0;
        m.frame_end = 20.0;
        m.blend_in = 10.0;
        assert_eq!(m.influence_at(5.0), 0.0);
        assert!((m.influence_at(15.0) - 0.5).abs() < 1e-6);
        envelope_add_point(&mut m, 0.0);
        m.set_prop("default_max", 3.0);
        envelope_add_point(&mut m, 10.0);
        assert_eq!(envelope_range_at(&m, 5.0).1, 2.0);
        assert!(envelope_delete_point(&mut m, 0));
    }
    #[test]
    fn reorder_delete() {
        let mut list: Vec<_> = FModifierType::ALL.iter().map(|t| FModifier::new(*t)).collect();
        assert!(reorder(&mut list, 0, 2));
        assert_eq!(list[2].mod_type, FModifierType::Generator);
        assert!(delete_modifier(&mut list, 0).is_some());
        assert_eq!(list.len(), 7);
    }
}
