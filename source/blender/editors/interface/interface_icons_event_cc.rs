//! Event/keyboard input icons: text glyphs over a key-cap background
//! icon plus a handful of dedicated key glyphs. Upstream the icon id is
//! an integer in the `ICON_EVENT_*` range and the platform is a
//! compile-time choice; here the event icon is a typed enum (ranges
//! such as A..Z and F1..F24 become payload variants) and the platform
//! is a parameter. BLF SVG/text drawing and theme colors are recorded
//! as [`DrawAction`]s; rect widening, label/key-cap choice, inverted
//! mapping and text fitting/centering are computed for real. Font
//! measurement is injected via [`TextMeasure`] (real metrics are BLF's).

pub const ORIGINAL_PATH: &str = "source/blender/editors/interface/interface_icons_event.cc";
pub const ORIGINAL_LINES: u32 = 575;
pub const STATUS: &str = "written-partial: BLF SVG/text rendering and theme lookup recorded as actions, localized labels are English defaults";

/// `ICON_DEFAULT_HEIGHT` from the icon interface header.
pub const ICON_DEFAULT_HEIGHT: f32 = 16.0;

/// Compile-time platform upstream (`__APPLE__` / `_WIN32` / other).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Platform {
    #[default]
    Unix,
    MacOs,
    MsWin,
}

impl Platform {
    pub fn current() -> Self {
        if cfg!(target_os = "macos") {
            Platform::MacOs
        } else if cfg!(windows) {
            Platform::MsWin
        } else {
            Platform::Unix
        }
    }
}

/// Dedicated key-cap / key glyph icons (`ICON_KEY_*`, plus gestures).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum KeyIcon {
    Backspace,
    BackspaceFilled,
    Command,
    CommandFilled,
    Control,
    ControlFilled,
    Empty1,
    Empty1Filled,
    Empty2,
    Empty2Filled,
    Empty3,
    Empty3Filled,
    Menu,
    MenuFilled,
    Option,
    OptionFilled,
    Return,
    ReturnFilled,
    Ring,
    RingFilled,
    Shift,
    ShiftFilled,
    Tab,
    TabFilled,
    Windows,
    WindowsFilled,
    GesturePan,
    GestureRotate,
    GestureZoom,
}

/// `inverted_icon`: filled variant of a key glyph, identity otherwise.
pub fn inverted_icon(icon: KeyIcon) -> KeyIcon {
    use KeyIcon::*;
    match icon {
        Backspace => BackspaceFilled,
        Command => CommandFilled,
        Control => ControlFilled,
        Empty1 => Empty1Filled,
        Empty2 => Empty2Filled,
        Empty3 => Empty3Filled,
        Menu => MenuFilled,
        Option => OptionFilled,
        Return => ReturnFilled,
        Ring => RingFilled,
        Shift => ShiftFilled,
        Tab => TabFilled,
        Windows => WindowsFilled,
        other => other,
    }
}

/// An `ICON_EVENT_*` icon; ranges carry their index, mirroring the
/// upstream range arithmetic.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EventIcon {
    /// A..=Z, payload 0..=25.
    Letter(u8),
    /// ZEROKEY..=NINEKEY, payload 0..=9.
    Digit(u8),
    /// F1..=F24, payload 1..=24.
    Function(u8),
    Shift,
    Ctrl,
    Alt,
    Os,
    Hyper,
    Del,
    Tab,
    Home,
    End,
    Return,
    Esc,
    PageUp,
    PageDown,
    LeftArrow,
    UpArrow,
    RightArrow,
    DownArrow,
    Space,
    /// MOUSE_4..=MOUSE_7.
    MouseButton(u8),
    TabletStylus,
    TabletEraser,
    /// PAD0..=PAD9.
    PadDigit(u8),
    PadAsterisk,
    PadSlash,
    PadMinus,
    PadEnter,
    PadPlus,
    PadPeriod,
    Pause,
    Insert,
    Unknown,
    GrLess,
    MediaPlay,
    MediaStop,
    MediaFirst,
    MediaLast,
    App,
    CapsLock,
    Backspace,
    Semicolon,
    Period,
    Comma,
    Quote,
    AccentGrave,
    Minus,
    Plus,
    Slash,
    Backslash,
    Equal,
    LeftBracket,
    RightBracket,
    PadPan,
    PadRotate,
    PadZoom,
    /// NDOF view buttons v1..v3.
    NdofView(u8),
    /// NDOF save-view buttons s1..s3.
    NdofSaveView(u8),
    /// NDOF numbered buttons 1..12.
    NdofNumber(u8),
    NdofMenu,
    NdofFit,
    NdofTop,
    NdofBottom,
    NdofLeft,
    NdofRight,
    NdofFront,
    NdofBack,
    NdofIso1,
    NdofIso2,
    NdofRollCw,
    NdofRollCcw,
    NdofSpinCw,
    NdofSpinCcw,
    NdofTiltCw,
    NdofTiltCcw,
    NdofRotate,
    NdofPanZoom,
    NdofDominant,
    NdofPlus,
    NdofMinus,
}

impl EventIcon {
    fn is_wide_label(self) -> bool {
        matches!(
            self,
            EventIcon::Esc
                | EventIcon::Del
                | EventIcon::Home
                | EventIcon::End
                | EventIcon::PageUp
                | EventIcon::PageDown
                | EventIcon::Backspace
                | EventIcon::Pause
                | EventIcon::Insert
                | EventIcon::Hyper
                | EventIcon::App
                | EventIcon::PadDigit(_)
                | EventIcon::PadAsterisk
                | EventIcon::PadSlash
                | EventIcon::PadMinus
                | EventIcon::PadEnter
                | EventIcon::PadPlus
                | EventIcon::PadPeriod
        ) || matches!(self, EventIcon::Function(f) if (10..=24).contains(&f))
    }
}

/// `event_icon_offset`: horizontal room the key cap needs relative to
/// a square icon. Wide labels 1.07, space 2.42, the rest -0.4.
pub fn event_icon_offset(icon: EventIcon, platform: Platform) -> f32 {
    if icon.is_wide_label() {
        return 1.07;
    }
    if platform != Platform::MacOs
        && matches!(icon, EventIcon::Ctrl | EventIcon::Alt | EventIcon::Os)
    {
        return 1.07;
    }
    if icon == EventIcon::Space {
        return 2.42;
    }
    -0.4
}

/// Float rect, same field order as upstream `rctf`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RectF {
    pub xmin: f32,
    pub xmax: f32,
    pub ymin: f32,
    pub ymax: f32,
}

impl RectF {
    pub fn size_x(&self) -> f32 {
        self.xmax - self.xmin
    }
    pub fn size_y(&self) -> f32 {
        self.ymax - self.ymin
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeColor {
    Text,
    Back,
}

/// One recorded BLF/theme draw call.
#[derive(Clone, Debug, PartialEq)]
pub enum DrawAction {
    SvgIcon {
        icon: KeyIcon,
        x: f32,
        y: f32,
        size: f32,
        color: ThemeColor,
        alpha: f32,
    },
    Text {
        text: String,
        x: f32,
        y: f32,
        font_size: f32,
        color: ThemeColor,
        alpha: f32,
    },
}

/// Font measurement stand-in for `BLF_boundbox`:
/// (width, height, ymin) for text at a font size.
pub trait TextMeasure {
    fn boundbox(&self, text: &str, font_size: f32) -> (f32, f32, f32);
}

/// Crude measure for callers without a font backend.
#[derive(Clone, Copy, Debug, Default)]
pub struct ApproxTextMeasure;

impl TextMeasure for ApproxTextMeasure {
    fn boundbox(&self, text: &str, font_size: f32) -> (f32, f32, f32) {
        (
            text.chars().count() as f32 * font_size * 0.6,
            font_size * 0.8,
            -font_size * 0.2,
        )
    }
}

fn alpha_scaled(alpha: f32) -> f32 {
    // Upstream multiplies theme alpha only when alpha < 1.
    if alpha < 1.0 { alpha } else { 1.0 }
}

/// `icon_draw_icon`.
fn icon_draw_icon(
    actions: &mut Vec<DrawAction>,
    rect: &RectF,
    icon: KeyIcon,
    aspect: f32,
    alpha: f32,
    inverted: bool,
) {
    actions.push(DrawAction::SvgIcon {
        icon: if inverted { inverted_icon(icon) } else { icon },
        x: rect.xmin,
        y: rect.ymin,
        size: ICON_DEFAULT_HEIGHT / aspect,
        color: ThemeColor::Text,
        alpha: alpha_scaled(alpha),
    });
}

/// `icon_draw_rect_input_text`: key cap, then label shrunk to fit the
/// padded rect and centered in it.
fn icon_draw_rect_input_text(
    actions: &mut Vec<DrawAction>,
    measure: &dyn TextMeasure,
    rect: &RectF,
    text: &str,
    aspect: f32,
    alpha: f32,
    inverted: bool,
    icon_bg: KeyIcon,
) {
    icon_draw_icon(actions, rect, icon_bg, aspect, alpha, inverted);
    let margin = rect.size_y() * 0.12;
    let available_height = rect.size_y() - 2.0 * margin;
    let available_width = rect.size_x() - 2.0 * margin;
    let mut font_size = available_height;
    let (mut width, mut height, mut ymin) = measure.boundbox(text, font_size);
    if width > available_width && width > 0.0 {
        font_size *= available_width / width;
        let bounds = measure.boundbox(text, font_size);
        width = bounds.0;
        height = bounds.1;
        ymin = bounds.2;
    }
    let x = rect.xmin + margin + (available_width - width) / 2.0;
    let v_offset = (available_height - height) / 2.0 - ymin + margin;
    actions.push(DrawAction::Text {
        text: text.to_string(),
        x,
        y: rect.ymin + v_offset,
        font_size,
        color: if inverted { ThemeColor::Back } else { ThemeColor::Text },
        alpha: alpha_scaled(alpha),
    });
}

/// `icon_draw_rect_input_icon`: key cap plus glyph (never inverted).
fn icon_draw_rect_input_icon(
    actions: &mut Vec<DrawAction>,
    rect: &RectF,
    icon: KeyIcon,
    aspect: f32,
    alpha: f32,
    inverted: bool,
    icon_bg: KeyIcon,
) {
    icon_draw_icon(actions, rect, icon_bg, aspect, alpha, inverted);
    icon_draw_icon(actions, rect, icon, aspect, alpha, false);
}

/// What an event icon draws, resolved by [`event_icon_content`].
#[derive(Clone, Debug, PartialEq)]
pub enum EventIconContent {
    Glyph(KeyIcon),
    Text { text: String, bg: KeyIcon },
    GlyphOnCap { icon: KeyIcon, bg: KeyIcon },
}

const CROSSHATCH: &str = "\u{25a6}";
const ELLIPSE: &str = "\u{2b2e}";

/// Label/glyph resolution of `icon_draw_rect_input`, without geometry.
pub fn event_icon_content(icon: EventIcon, platform: Platform) -> EventIconContent {
    use EventIcon as E;
    use KeyIcon as K;
    let text = |s: &str, bg: K| EventIconContent::Text { text: s.to_string(), bg };
    match icon {
        E::Letter(i) => text(&((b'A' + i.min(25)) as char).to_string(), K::Empty1),
        E::Digit(i) => text(&((b'0' + i.min(9)) as char).to_string(), K::Empty1),
        E::Function(f) => text(
            &format!("F{}", f.clamp(1, 24)),
            if f >= 10 { K::Empty2 } else { K::Empty1 },
        ),
        E::Shift => EventIconContent::Glyph(K::Shift),
        E::Ctrl => {
            if platform == Platform::MacOs {
                EventIconContent::Glyph(K::Control)
            } else {
                text("Ctrl", K::Empty2)
            }
        }
        E::Alt => {
            if platform == Platform::MacOs {
                EventIconContent::Glyph(K::Option)
            } else {
                text("Alt", K::Empty2)
            }
        }
        E::Os => match platform {
            Platform::MacOs => EventIconContent::Glyph(K::Command),
            Platform::MsWin => EventIconContent::Glyph(K::Windows),
            Platform::Unix => text("OS", K::Empty2),
        },
        E::Hyper => text("Hyp", K::Empty2),
        E::Del => text("Del", K::Empty2),
        E::Tab => EventIconContent::Glyph(K::Tab),
        E::Home => text("Home", K::Empty2),
        E::End => text("End", K::Empty2),
        E::Return => EventIconContent::Glyph(K::Return),
        E::Esc => text("Esc", K::Empty2),
        E::PageUp => text("Pg\u{2191}", K::Empty2),
        E::PageDown => text("Pg\u{2193}", K::Empty2),
        E::LeftArrow => text("\u{2190}", K::Empty1),
        E::UpArrow => text("\u{2191}", K::Empty1),
        E::RightArrow => text("\u{2192}", K::Empty1),
        E::DownArrow => text("\u{2193}", K::Empty1),
        E::Space => text("Space", K::Empty3),
        E::MouseButton(n) => text(&format!("{ELLIPSE}{}", n.clamp(4, 7)), K::Empty1),
        E::TabletStylus => text("\u{270e}", K::Empty1),
        E::TabletEraser => text("\u{2710}", K::Empty1),
        E::PadDigit(i) => text(&format!("{CROSSHATCH}{}", i.min(9)), K::Empty2),
        // Upstream literally labels pad-asterisk with a "6"; preserved.
        E::PadAsterisk => text(&format!("{CROSSHATCH}6"), K::Empty2),
        E::PadSlash => text(&format!("{CROSSHATCH}/"), K::Empty2),
        E::PadMinus => text(&format!("{CROSSHATCH}-"), K::Empty2),
        E::PadEnter => text(&format!("{CROSSHATCH}\u{23ce}"), K::Empty2),
        E::PadPlus => text(&format!("{CROSSHATCH}+"), K::Empty2),
        E::PadPeriod => text(&format!("{CROSSHATCH}."), K::Empty2),
        E::Pause => text("Pause", K::Empty2),
        E::Insert => text("Insert", K::Empty2),
        E::Unknown => text(" ", K::Empty1),
        E::GrLess => text("\u{2277}", K::Empty1),
        E::MediaPlay => text("\u{23ef}", K::Empty1),
        E::MediaStop => text("\u{23f9}", K::Empty1),
        E::MediaFirst => text("\u{23ee}", K::Empty1),
        E::MediaLast => text("\u{23ed}", K::Empty1),
        E::App => text("App", K::Empty2),
        E::CapsLock => text("\u{21ea}", K::Empty1),
        E::Backspace => EventIconContent::Glyph(K::Backspace),
        E::Semicolon => text(";", K::Empty1),
        E::Period => text(".", K::Empty1),
        E::Comma => text(",", K::Empty1),
        E::Quote => text("'", K::Empty1),
        E::AccentGrave => text("`", K::Empty1),
        E::Minus => text("-", K::Empty1),
        E::Plus => text("+", K::Empty1),
        E::Slash => text("/", K::Empty1),
        E::Backslash => text("\\", K::Empty1),
        E::Equal => text("=", K::Empty1),
        E::LeftBracket => text("[", K::Empty1),
        E::RightBracket => text("]", K::Empty1),
        E::PadPan => EventIconContent::GlyphOnCap { icon: K::GesturePan, bg: K::Empty1 },
        E::PadRotate => {
            EventIconContent::GlyphOnCap { icon: K::GestureRotate, bg: K::Empty1 }
        }
        E::PadZoom => EventIconContent::GlyphOnCap { icon: K::GestureZoom, bg: K::Empty1 },
        E::NdofView(n) => text(&format!("v{}", n.clamp(1, 3)), K::Ring),
        E::NdofSaveView(n) => text(&format!("s{}", n.clamp(1, 3)), K::Ring),
        E::NdofNumber(n) => text(&format!("{}", n.clamp(1, 12)), K::Ring),
        E::NdofMenu => text("Me", K::Ring),
        E::NdofFit => text("Ft", K::Ring),
        E::NdofTop => text("Tp", K::Ring),
        E::NdofBottom => text("Bt", K::Ring),
        E::NdofLeft => text("Le", K::Ring),
        E::NdofRight => text("Ri", K::Ring),
        E::NdofFront => text("Fr", K::Ring),
        E::NdofBack => text("Bk", K::Ring),
        E::NdofIso1 => text("I1", K::Ring),
        E::NdofIso2 => text("I2", K::Ring),
        E::NdofRollCw => text("Rl", K::Ring),
        E::NdofRollCcw => text("Rc", K::Ring),
        E::NdofSpinCw => text("Sp", K::Ring),
        E::NdofSpinCcw => text("Sc", K::Ring),
        E::NdofTiltCw => text("Ti", K::Ring),
        E::NdofTiltCcw => text("Tc", K::Ring),
        E::NdofRotate => text("Ro", K::Ring),
        E::NdofPanZoom => text("PZ", K::Ring),
        E::NdofDominant => text("Dm", K::Ring),
        E::NdofPlus => text("+", K::Ring),
        E::NdofMinus => text("-", K::Ring),
    }
}

/// Rect widening: integer-truncated rect, widened 2x for space,
/// 1.5x for wide labels.
pub fn event_icon_rect(
    x: f32,
    y: f32,
    w: i32,
    h: i32,
    icon: EventIcon,
    platform: Platform,
) -> RectF {
    let mut rect = RectF {
        xmin: x as i32 as f32,
        xmax: (x + w as f32) as i32 as f32,
        ymin: y as i32 as f32,
        ymax: (y + h as f32) as i32 as f32,
    };
    let offset = event_icon_offset(icon, platform);
    if offset >= 2.0 {
        rect.xmax = rect.xmin + rect.size_x() * 2.0;
    } else if offset >= 1.0 {
        rect.xmax = rect.xmin + rect.size_x() * 1.5;
    }
    rect
}

/// `icon_draw_rect_input`: resolve content, widen rect, record draws.
pub fn icon_draw_rect_input(
    measure: &dyn TextMeasure,
    x: f32,
    y: f32,
    w: i32,
    h: i32,
    icon: EventIcon,
    aspect: f32,
    alpha: f32,
    inverted: bool,
    platform: Platform,
) -> Vec<DrawAction> {
    let rect = event_icon_rect(x, y, w, h, icon, platform);
    let mut actions = Vec::new();
    match event_icon_content(icon, platform) {
        EventIconContent::Glyph(glyph) => {
            icon_draw_icon(&mut actions, &rect, glyph, aspect, alpha, inverted)
        }
        EventIconContent::Text { text, bg } => icon_draw_rect_input_text(
            &mut actions, measure, &rect, &text, aspect, alpha, inverted, bg,
        ),
        EventIconContent::GlyphOnCap { icon: glyph, bg } => {
            icon_draw_rect_input_icon(&mut actions, &rect, glyph, aspect, alpha, inverted, bg)
        }
    }
    actions
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inverted_mapping() {
        assert_eq!(inverted_icon(KeyIcon::Shift), KeyIcon::ShiftFilled);
        assert_eq!(inverted_icon(KeyIcon::GesturePan), KeyIcon::GesturePan);
    }

    #[test]
    fn offsets_by_platform() {
        assert_eq!(event_icon_offset(EventIcon::Space, Platform::Unix), 2.42);
        assert_eq!(event_icon_offset(EventIcon::Esc, Platform::Unix), 1.07);
        assert_eq!(event_icon_offset(EventIcon::Function(9), Platform::Unix), -0.4);
        assert_eq!(event_icon_offset(EventIcon::Function(10), Platform::Unix), 1.07);
        assert_eq!(event_icon_offset(EventIcon::Ctrl, Platform::MacOs), -0.4);
        assert_eq!(event_icon_offset(EventIcon::Ctrl, Platform::MsWin), 1.07);
    }

    #[test]
    fn rect_widening() {
        let r = event_icon_rect(10.9, 5.2, 16, 16, EventIcon::Space, Platform::Unix);
        assert_eq!((r.xmin, r.xmax, r.ymin, r.ymax), (10.0, 42.0, 5.0, 21.0));
        assert_eq!(event_icon_rect(0.0, 0.0, 16, 16, EventIcon::Home, Platform::Unix).xmax, 24.0);
    }

    #[test]
    fn content_resolution() {
        assert_eq!(
            event_icon_content(EventIcon::Letter(25), Platform::Unix),
            EventIconContent::Text { text: "Z".into(), bg: KeyIcon::Empty1 }
        );
        assert_eq!(
            event_icon_content(EventIcon::Os, Platform::MacOs),
            EventIconContent::Glyph(KeyIcon::Command)
        );
    }

    #[test]
    fn draw_actions_fit_text() {
        let actions = icon_draw_rect_input(
            &ApproxTextMeasure, 0.0, 0.0, 16, 16, EventIcon::Insert, 1.0, 0.5, true,
            Platform::Unix,
        );
        assert_eq!(actions.len(), 2);
        match &actions[0] {
            DrawAction::SvgIcon { icon, alpha, .. } => {
                assert_eq!(*icon, KeyIcon::Empty2Filled);
                assert_eq!(*alpha, 0.5);
            }
            other => panic!("expected svg icon, got {other:?}"),
        }
        match &actions[1] {
            DrawAction::Text { text, font_size, color, .. } => {
                assert_eq!(text, "Insert");
                assert!(*font_size < 16.0);
                assert_eq!(*color, ThemeColor::Back);
            }
            other => panic!("expected text, got {other:?}"),
        }
    }
}
