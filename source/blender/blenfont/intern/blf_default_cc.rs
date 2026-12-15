//! Rust port of upstream Blender `source/blender/blenfont/intern/blf_default.cc`.
//! Upstream commit: 7d892b4e. Written, unverified; no build run.
//! Default interface text style (points, before interface scale) plus
//! its monospaced companion. Releases go through a callback standing
//! in for `BLF_unload`.

pub const ORIGINAL_PATH: &str = "source/blender/blenfont/intern/blf_default.cc";
pub const ORIGINAL_LINES: u32 = 72;
pub const STATUS: &str = "written";

/// Keep in sync with upstream `UI_DEFAULT_TEXT_POINTS`.
pub const DEFAULT_TEXT_POINTS: f32 = 11.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BlfStyle {
    pub fontid: i32,
    pub size: f32,
    pub weight: i32,
    pub flags: i32,
    pub wrap_width: i32,
    pub wrap_mode: i32,
}
impl Default for BlfStyle {
    fn default() -> Self {
        Self { fontid: -1, size: DEFAULT_TEXT_POINTS, weight: 0, flags: 0,
               wrap_width: -1, wrap_mode: 0 }
    }
}

#[derive(Clone, Debug)]
pub struct DefaultStyleState {
    style: BlfStyle,
    mono_fontid: i32,
}

impl DefaultStyleState {
    pub fn new() -> Self {
        Self { style: BlfStyle::default(), mono_fontid: -1 }
    }
    /// Install new defaults, releasing previous font references
    /// (proportional first). Takes over caller's new references.
    pub fn set(&mut self, style: BlfStyle, mono_fontid: i32, mut unload: impl FnMut(i32)) {
        for font_id in [self.style.fontid, self.mono_fontid] {
            if font_id != -1 {
                unload(font_id);
            }
        }
        self.style = style;
        self.mono_fontid = mono_fontid;
    }
    /// Fonts already freed elsewhere; forget ids without unloading.
    pub fn exit(&mut self) {
        self.style.fontid = -1;
        self.mono_fontid = -1;
    }
    /// Default style with interface scale applied; font -1 when unset.
    pub fn style(&self, ui_scale: f32) -> BlfStyle {
        let mut style = self.style;
        style.size *= ui_scale;
        style
    }
    /// Monospaced variant at the mono font's own design weight.
    pub fn mono_style(&self, ui_scale: f32) -> BlfStyle {
        let mut style = self.style(ui_scale);
        style.fontid = self.mono_fontid;
        style.weight = 0;
        style
    }
    pub fn mono_fontid(&self) -> i32 { self.mono_fontid }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn set_releases_previous_and_scales() {
        let mut state = DefaultStyleState::new();
        assert_eq!(state.style(2.0).size, 22.0);
        assert_eq!(state.style(1.0).fontid, -1);
        let mut released = Vec::new();
        state.set(BlfStyle { fontid: 3, size: 12.0, weight: 700, ..Default::default() },
                  4, |id| released.push(id));
        assert!(released.is_empty());
        state.set(BlfStyle { fontid: 5, size: 10.0, weight: 400, ..Default::default() },
                  6, |id| released.push(id));
        assert_eq!(released, vec![3, 4]);
        let mono = state.mono_style(1.5);
        assert_eq!((mono.fontid, mono.weight, mono.size), (6, 0, 15.0));
        state.exit();
        assert_eq!(state.style(1.0).fontid, -1);
        assert_eq!(state.mono_fontid(), -1);
    }
}
