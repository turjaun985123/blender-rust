//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_ImeWin32.hh`.
//!
//! Windows IME (IMM32) declarations: the IME event, composition state,
//! and the controller class surface. Message-handler contract upstream:
//! `WM_IME_SETCONTEXT` -> create/cleanup/set-style (never DefWindowProc),
//! `WM_IME_STARTCOMPOSITION` -> create/reset (never DefWindowProc),
//! `WM_IME_COMPOSITION` -> update/get-result/get-composition,
//! `WM_IME_ENDCOMPOSITION` -> reset/destroy, `WM_INPUTLANGCHANGE` ->
//! update-input-language. IMM32 calls are recorded actions in the twin.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_ImeWin32.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 357;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: HWND/HIMC handles and IMM32 calls are stand-ins recorded as actions; declared state and surface converted";

/// Maximum ISO-639 language-name length including NUL.
pub const W32_ISO639_LEN: usize = 9;

/// Window-message ids the handler contract references.
pub mod message {
    pub const WM_INPUTLANGCHANGE: u32 = 0x0051;
    pub const WM_IME_STARTCOMPOSITION: u32 = 0x010D;
    pub const WM_IME_ENDCOMPOSITION: u32 = 0x010E;
    pub const WM_IME_COMPOSITION: u32 = 0x010F;
    pub const WM_IME_SETCONTEXT: u32 = 0x0281;
}

/// Composition attribute values (`ATTR_*`).
pub mod attr {
    pub const INPUT: u8 = 0x00;
    pub const TARGET_CONVERTED: u8 = 0x01;
    pub const CONVERTED: u8 = 0x02;
    pub const TARGET_NOTCONVERTED: u8 = 0x03;
    pub const INPUT_ERROR: u8 = 0x04;
    pub const FIXEDCONVERTED: u8 = 0x05;
}

/// `GHOST_Rect` stand-in (left/top/right/bottom).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rect {
    pub l: i32,
    pub t: i32,
    pub r: i32,
    pub b: i32,
}
impl Rect {
    pub fn new(l: i32, t: i32, r: i32, b: i32) -> Self {
        Self { l, t, r, b }
    }
    pub fn width(&self) -> i32 {
        self.r - self.l
    }
    pub fn height(&self) -> i32 {
        self.b - self.t
    }
}

/// `GHOST_TEventImeData` stand-in.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EventImeData {
    pub result: String,
    pub composite: String,
    pub cursor_position: i32,
    pub target_start: i32,
    pub target_end: i32,
}

/// `GHOST_EventIME`: event carrying IME data.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EventIme {
    pub msec: u64,
    pub event_type: i32,
    pub window: u64,
    pub data: EventImeData,
}

/// `ImeComposition`: status of an ongoing composition. `string_type`
/// is 0 (unused), `GCS_RESULTSTR`, or `GCS_COMPSTR`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ImeComposition {
    pub cursor_position: i32,
    pub target_start: i32,
    pub target_end: i32,
    pub string_type: i32,
    /// Wide (UTF-16) composition string.
    pub ime_string: Vec<u16>,
    pub utf8_buf: Vec<u8>,
    pub format: Vec<u8>,
}
impl ImeComposition {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn text(&self) -> String {
        String::from_utf16_lossy(&self.ime_string)
    }
}

/// Recorded IMM32/window actions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ImeAction {
    CreateCaret { window: u64 },
    DestroyCaret,
    SetCaretPos { x: i32, y: i32 },
    DefWindowProc { window: u64, message: u32, lparam: i64 },
    ImmGetContext { window: u64 },
    ImmReleaseContext { window: u64 },
    ImmSetCandidateWindow { style: u32, x: i32, y: i32, rect: Rect },
    ImmNotifyIme { action: u32, index: u32 },
    ImmAssociateContextEx { window: u64, flags: u32 },
}

/// `GHOST_ImeWin32` state. The controller encapsulates IMM32 so the
/// window class needs no language-specific IME knowledge; note TSF/CUAS
/// mean it also sees tablet/voice input on all languages.
#[derive(Clone, Debug)]
pub struct ImeWin32 {
    is_composing: bool,
    language: String,
    pub conversion_modes: u32,
    pub sentence_mode: u32,
    pub system_caret: bool,
    pub caret_rect: Rect,
    pub is_first: bool,
    pub is_enable: bool,
    pub result_info: ImeComposition,
    pub comp_info: ImeComposition,
    pub event_ime_data: EventImeData,
    pub actions: Vec<ImeAction>,
}
impl Default for ImeWin32 {
    fn default() -> Self {
        Self::new()
    }
}
impl ImeWin32 {
    /// `IME_CMODE_ALPHANUMERIC`.
    pub const CMODE_ALPHANUMERIC: u32 = 0x0000;
    pub fn new() -> Self {
        Self {
            is_composing: false,
            language: "en".to_string(),
            conversion_modes: Self::CMODE_ALPHANUMERIC,
            sentence_mode: 0,
            system_caret: false,
            caret_rect: Rect::new(-1, -1, 0, 0),
            is_first: true,
            is_enable: true,
            result_info: ImeComposition::new(),
            comp_info: ImeComposition::new(),
            event_ime_data: EventImeData::default(),
            actions: Vec::new(),
        }
    }
    pub fn is_composing(&self) -> bool {
        self.is_composing
    }
    pub fn set_composing(&mut self, composing: bool) {
        self.is_composing = composing;
    }
    pub fn language(&self) -> &str {
        &self.language
    }
    pub fn set_language(&mut self, language: &str) {
        // Fixed 9-byte buffer upstream, NUL included.
        self.language = language.chars().take(W32_ISO639_LEN - 1).collect();
    }
    /// `IsTargetAttribute`: target (selection) clause attributes.
    pub fn is_target_attribute(attribute: u8) -> bool {
        attribute == attr::TARGET_CONVERTED || attribute == attr::TARGET_NOTCONVERTED
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_and_helpers() {
        let mut ime = ImeWin32::new();
        assert!(!ime.is_composing());
        assert_eq!(ime.language(), "en");
        assert_eq!(ime.caret_rect, Rect::new(-1, -1, 0, 0));
        assert!(ime.is_first && ime.is_enable);
        ime.set_language("zh-Hans-CN-extra");
        assert_eq!(ime.language().len(), W32_ISO639_LEN - 1);
        assert!(ImeWin32::is_target_attribute(attr::TARGET_CONVERTED));
        assert!(!ImeWin32::is_target_attribute(attr::CONVERTED));
        assert_eq!(message::WM_IME_COMPOSITION, 0x010F);
    }
}
