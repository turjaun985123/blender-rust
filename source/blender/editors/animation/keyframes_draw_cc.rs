//! Rust port of `source/blender/editors/animation/keyframes_draw.cc`.
//! Keyframe shape/colour decisions, key-column block geometry and
//! channel draw-list construction as draw commands. GPU shader
//! submission and theme lookup are recorded / caller-supplied.

pub const ORIGINAL_PATH: &str = "source/blender/editors/animation/keyframes_draw.cc";
pub const ORIGINAL_LINES: u32 = 928;
pub const STATUS: &str = "written-partial: GPU keyframe shader batches, theme colour lookup and AnimData/FCurve traversal for channel collection (draw commands and stand-in channels instead)";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyType {
    Keyframe,
    Breakdown,
    Extreme,
    Jitter,
    MovingHold,
    Generated,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HandleType {
    None,
    Auto,
    AutoClamped,
    Vector,
    Aligned,
    Free,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShapeMode {
    Inside,
    Frame,
    Both,
}
pub const SHAPE_CIRCLE: u32 = 1;
pub const SHAPE_INNER_DOT: u32 = 2;
pub const SHAPE_SQUARE: u32 = 4;
pub const SHAPE_DIAMOND: u32 = 8;
pub const SHAPE_CLIPPED_VERTICAL: u32 = 16;
pub const SHAPE_ARROW_MAX: u32 = 32;
pub const SHAPE_ARROW_MIN: u32 = 64;

/// `draw_keyframe_shape` shape flags from handle + extreme type.
pub fn keyframe_shape_flags(handle: HandleType, extreme_max: bool, extreme_min: bool) -> u32 {
    let mut flags = match handle {
        HandleType::AutoClamped => SHAPE_CIRCLE,
        HandleType::Auto => SHAPE_CIRCLE | SHAPE_INNER_DOT,
        HandleType::Vector => SHAPE_SQUARE,
        HandleType::Aligned => SHAPE_DIAMOND | SHAPE_CLIPPED_VERTICAL,
        HandleType::Free | HandleType::None => SHAPE_DIAMOND,
    };
    if extreme_max {
        flags |= SHAPE_ARROW_MAX;
    }
    if extreme_min {
        flags |= SHAPE_ARROW_MIN;
    }
    flags
}
/// Theme colour key for a key type/selection (`TH_KEYTYPE_*`).
pub fn keytype_theme_key(key_type: KeyType, selected: bool) -> &'static str {
    match (key_type, selected) {
        (KeyType::Keyframe, true) => "TH_KEYTYPE_KEYFRAME_SELECT",
        (KeyType::Keyframe, false) => "TH_KEYTYPE_KEYFRAME",
        (KeyType::Breakdown, true) => "TH_KEYTYPE_BREAKDOWN_SELECT",
        (KeyType::Breakdown, false) => "TH_KEYTYPE_BREAKDOWN",
        (KeyType::Extreme, true) => "TH_KEYTYPE_EXTREME_SELECT",
        (KeyType::Extreme, false) => "TH_KEYTYPE_EXTREME",
        (KeyType::Jitter, true) => "TH_KEYTYPE_JITTER_SELECT",
        (KeyType::Jitter, false) => "TH_KEYTYPE_JITTER",
        (KeyType::MovingHold, true) => "TH_KEYTYPE_MOVEHOLD_SELECT",
        (KeyType::MovingHold, false) => "TH_KEYTYPE_MOVEHOLD",
        (KeyType::Generated, true) => "TH_KEYTYPE_GENERATED_SELECT",
        (KeyType::Generated, false) => "TH_KEYTYPE_GENERATED",
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct KeyframeShape {
    pub center: [f32; 2],
    pub size: f32,
    pub flags: u32,
    pub fill_theme: Option<&'static str>,
    pub outline_theme: Option<&'static str>,
}
pub fn draw_keyframe_shape(
    center: [f32; 2],
    size: f32,
    key_type: KeyType,
    handle: HandleType,
    selected: bool,
    mode: ShapeMode,
    extreme: (bool, bool),
) -> KeyframeShape {
    KeyframeShape {
        center,
        size,
        flags: keyframe_shape_flags(handle, extreme.0, extreme.1),
        fill_theme: (mode != ShapeMode::Frame).then(|| keytype_theme_key(key_type, selected)),
        outline_theme: (mode != ShapeMode::Inside)
            .then(|| if selected { "TH_KEYBORDER_SELECT" } else { "TH_KEYBORDER" }),
    }
}

/// Interpolation between this column and the next.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Interpolation {
    Constant,
    Linear,
    Bezier,
    Mixed,
}
impl Interpolation {
    pub fn line_theme(&self) -> &'static str {
        match self {
            Self::Constant => "TH_IPO_CONSTANT",
            Self::Linear => "TH_IPO_LINEAR",
            Self::Bezier => "TH_IPO_BEZIER",
            Self::Mixed => "TH_IPO_MIXED",
        }
    }
}

/// ActKeyColumn stand-in: aggregated keys at one frame in a channel.
#[derive(Clone, Debug, PartialEq)]
pub struct ActKeyColumn {
    pub frame: f32,
    pub selected: bool,
    pub key_type: KeyType,
    pub handle_type: HandleType,
    pub interpolation: Interpolation,
    /// End frame of the block this column starts (hold/long key).
    pub block_end: Option<f32>,
    pub block_selected: bool,
    pub is_gpencil: bool,
    pub extreme_max: bool,
    pub extreme_min: bool,
}
impl ActKeyColumn {
    pub fn new(frame: f32) -> Self {
        Self {
            frame,
            selected: false,
            key_type: KeyType::Keyframe,
            handle_type: HandleType::AutoClamped,
            interpolation: Interpolation::Bezier,
            block_end: None,
            block_selected: false,
            is_gpencil: false,
            extreme_max: false,
            extreme_min: false,
        }
    }
}

/// UI data derived once per draw (`channel_ui_data_init`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DrawKeylistUiData {
    pub alpha: f32,
    pub show_interpolation: bool,
    pub show_handles: bool,
    pub yscale: f32,
    /// Moving-hold colours are the long-key colours at 0.8 alpha.
    pub moving_hold_alpha_factor: f32,
}
impl DrawKeylistUiData {
    pub fn init(alpha: f32, show_interpolation: bool, yscale: f32) -> Self {
        Self {
            alpha: alpha.clamp(0.0, 1.0),
            show_interpolation,
            show_handles: show_interpolation,
            yscale,
            moving_hold_alpha_factor: 0.8,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum KeyDrawCommand {
    Block { rect: [f32; 4], radius: f32, theme: &'static str, alpha: f32 },
    InterpolationLine { from_x: f32, to_x: f32, y: f32, theme: &'static str },
    Shape(KeyframeShape),
}
pub fn is_visible_key(frame: f32, view_min: f32, view_max: f32) -> bool {
    frame >= view_min && frame <= view_max
}

/// Block for one column: GPencil / moving-hold / standard variants.
pub fn draw_keylist_block(
    ctx: &DrawKeylistUiData,
    col: &ActKeyColumn,
    next_frame: Option<f32>,
    frame_to_x: impl Fn(f32) -> f32,
    ypos: f32,
    height: f32,
) -> Vec<KeyDrawCommand> {
    let mut out = Vec::new();
    let x = frame_to_x(col.frame);
    if let Some(end) = col.block_end.filter(|e| *e > col.frame) {
        let theme = if col.block_selected { "TH_LONGKEY_SELECT" } else { "TH_LONGKEY" };
        let (radius, alpha) = if col.key_type == KeyType::MovingHold {
            (3.0, ctx.alpha * ctx.moving_hold_alpha_factor)
        } else if col.is_gpencil {
            (5.0, ctx.alpha)
        } else {
            (3.0, ctx.alpha)
        };
        out.push(KeyDrawCommand::Block {
            rect: [x, ypos - height / 2.0, frame_to_x(end), ypos + height / 2.0],
            radius,
            theme,
            alpha,
        });
    }
    if ctx.show_interpolation {
        if let Some(next) = next_frame {
            out.push(KeyDrawCommand::InterpolationLine {
                from_x: x,
                to_x: frame_to_x(next),
                y: ypos,
                theme: col.interpolation.line_theme(),
            });
        }
    }
    out
}
pub fn draw_keylist_blocks(
    ctx: &DrawKeylistUiData,
    keys: &[ActKeyColumn],
    frame_to_x: impl Fn(f32) -> f32 + Copy,
    ypos: f32,
    height: f32,
) -> Vec<KeyDrawCommand> {
    let mut out = Vec::new();
    for (i, col) in keys.iter().enumerate() {
        let next = keys.get(i + 1).map(|c| c.frame);
        out.extend(draw_keylist_block(ctx, col, next, frame_to_x, ypos, height));
    }
    out
}
pub fn draw_keylist_keys(
    keys: &[ActKeyColumn],
    view: (f32, f32),
    frame_to_x: impl Fn(f32) -> f32,
    ypos: f32,
    size: f32,
) -> Vec<KeyDrawCommand> {
    keys.iter()
        .filter(|c| is_visible_key(c.frame, view.0, view.1))
        .map(|c| {
            KeyDrawCommand::Shape(draw_keyframe_shape(
                [frame_to_x(c.frame), ypos],
                size,
                c.key_type,
                c.handle_type,
                c.selected,
                ShapeMode::Both,
                (c.extreme_max, c.extreme_min),
            ))
        })
        .collect()
}
pub fn visible_key_len(keys: &[ActKeyColumn], view: (f32, f32)) -> usize {
    keys.iter().filter(|c| is_visible_key(c.frame, view.0, view.1)).count()
}

/// Aggregate raw (frame, selected, type, interp) keys into columns:
/// same-frame keys merge, selection ORs, differing interpolation
/// becomes Mixed, holds extend block_end to the next column.
pub fn build_keylist(
    raw: &[(f32, bool, KeyType, Interpolation)],
    range: (f32, f32),
) -> Vec<ActKeyColumn> {
    let mut cols: Vec<ActKeyColumn> = Vec::new();
    for (frame, sel, ktype, interp) in raw {
        if *frame < range.0 || *frame > range.1 {
            continue;
        }
        match cols.iter_mut().find(|c| c.frame == *frame) {
            Some(c) => {
                c.selected |= sel;
                c.block_selected |= sel;
                if c.interpolation != *interp {
                    c.interpolation = Interpolation::Mixed;
                }
                if *ktype == KeyType::MovingHold {
                    c.key_type = KeyType::MovingHold;
                }
            }
            None => {
                let mut c = ActKeyColumn::new(*frame);
                c.selected = *sel;
                c.block_selected = *sel;
                c.key_type = *ktype;
                c.interpolation = *interp;
                cols.push(c);
            }
        }
    }
    cols.sort_by(|a, b| a.frame.partial_cmp(&b.frame).unwrap_or(std::cmp::Ordering::Equal));
    for i in 0..cols.len().saturating_sub(1) {
        if cols[i].interpolation == Interpolation::Constant
            || cols[i].key_type == KeyType::MovingHold
        {
            cols[i].block_end = Some(cols[i + 1].frame);
        }
    }
    cols
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChannelType {
    Summary,
    Scene,
    Object,
    FCurve,
    Group,
    Mask,
    Gpencil,
}
#[derive(Clone, Debug)]
pub struct ChannelListElement {
    pub channel_type: ChannelType,
    pub name: String,
    pub ypos: f32,
    pub height: f32,
    pub raw_keys: Vec<(f32, bool, KeyType, Interpolation)>,
    pub keylist: Vec<ActKeyColumn>,
    pub prepared: bool,
}
impl ChannelListElement {
    pub fn new(channel_type: ChannelType, name: impl Into<String>, ypos: f32) -> Self {
        Self {
            channel_type,
            name: name.into(),
            ypos,
            height: 16.0,
            raw_keys: Vec::new(),
            keylist: Vec::new(),
            prepared: false,
        }
    }
    pub fn build_keylist(&mut self, range: (f32, f32)) {
        self.keylist = build_keylist(&self.raw_keys, range);
    }
    pub fn prepare_for_drawing(&mut self) {
        self.prepared = true;
    }
}

/// `ChannelDrawList` + ED_channel_* lifecycle.
#[derive(Clone, Debug, Default)]
pub struct ChannelDrawList {
    pub elements: Vec<ChannelListElement>,
    pub flushed: bool,
}
impl ChannelDrawList {
    pub fn create() -> Self {
        Self::default()
    }
    pub fn add_element(&mut self, elem: ChannelListElement) -> usize {
        self.elements.push(elem);
        self.elements.len() - 1
    }
    /// `ED_add_summary_channel`: summary aggregates all elements' keys.
    pub fn add_summary_channel(&mut self, ypos: f32) {
        let raw: Vec<_> = self.elements.iter().flat_map(|e| e.raw_keys.clone()).collect();
        let mut summary = ChannelListElement::new(ChannelType::Summary, "Summary", ypos);
        summary.raw_keys = raw;
        self.elements.insert(0, summary);
    }
    pub fn build_keylists(&mut self, range: (f32, f32)) {
        for e in &mut self.elements {
            e.build_keylist(range);
            e.prepare_for_drawing();
        }
    }
    pub fn visible_key_len(&self, view: (f32, f32)) -> usize {
        self.elements.iter().map(|e| visible_key_len(&e.keylist, view)).sum()
    }
    /// Blocks first, then keys, per channel (`channel_list_draw`).
    pub fn draw(
        &self,
        ctx: &DrawKeylistUiData,
        view: (f32, f32),
        frame_to_x: impl Fn(f32) -> f32 + Copy,
        key_size: f32,
    ) -> Vec<KeyDrawCommand> {
        let mut out = Vec::new();
        for e in &self.elements {
            out.extend(draw_keylist_blocks(ctx, &e.keylist, frame_to_x, e.ypos, e.height));
        }
        for e in &self.elements {
            out.extend(draw_keylist_keys(&e.keylist, view, frame_to_x, e.ypos, key_size));
        }
        out
    }
    pub fn flush(&mut self) {
        self.flushed = true;
    }
    pub fn free(&mut self) {
        self.elements.clear();
        self.flushed = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shapes() {
        assert_eq!(keyframe_shape_flags(HandleType::Auto, false, false), SHAPE_CIRCLE | SHAPE_INNER_DOT);
        assert_eq!(keytype_theme_key(KeyType::Extreme, true), "TH_KEYTYPE_EXTREME_SELECT");
        let s = draw_keyframe_shape([0.0, 0.0], 6.0, KeyType::Keyframe, HandleType::Vector, false, ShapeMode::Inside, (true, false));
        assert!(s.outline_theme.is_none() && s.flags & SHAPE_ARROW_MAX != 0);
    }
    #[test]
    fn keylist_aggregation() {
        let raw = vec![
            (1.0, true, KeyType::Keyframe, Interpolation::Constant),
            (1.0, false, KeyType::Keyframe, Interpolation::Linear),
            (10.0, false, KeyType::MovingHold, Interpolation::Bezier),
            (20.0, false, KeyType::Keyframe, Interpolation::Bezier),
            (99.0, false, KeyType::Keyframe, Interpolation::Bezier),
        ];
        let cols = build_keylist(&raw, (0.0, 50.0));
        assert_eq!(cols.len(), 3);
        assert_eq!(cols[0].interpolation, Interpolation::Mixed);
        assert!(cols[0].selected);
        assert_eq!(cols[1].block_end, Some(20.0));
    }
    #[test]
    fn channel_list() {
        let mut list = ChannelDrawList::create();
        let mut e = ChannelListElement::new(ChannelType::FCurve, "Location X", 100.0);
        e.raw_keys = vec![(1.0, false, KeyType::Keyframe, Interpolation::Linear), (5.0, true, KeyType::Keyframe, Interpolation::Linear)];
        list.add_element(e);
        list.add_summary_channel(120.0);
        list.build_keylists((0.0, 10.0));
        assert_eq!(list.visible_key_len((0.0, 10.0)), 4);
        let ctx = DrawKeylistUiData::init(1.0, true, 1.0);
        let cmds = list.draw(&ctx, (0.0, 10.0), |f| f * 10.0, 6.0);
        assert!(cmds.iter().any(|c| matches!(c, KeyDrawCommand::Shape(_))));
        list.flush();
        list.free();
        assert!(list.elements.is_empty());
    }
}
