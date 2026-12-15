//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_ImeWin32.cc`.
//!
//! IMM32 IME controller: language/conversion tracking, candidate-window
//! placement, composition result/caret extraction per language
//! (Korean/Chinese/Japanese), and UTF-16 to UTF-8 event data updates.
//! IMM32 calls are recorded actions; the input context is a stand-in
//! supplying the strings/clauses/attributes the OS would return.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_ImeWin32.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 527;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: IMM32/Win32 calls (ImmGetContext, candidate window, caret, locale) are recorded stand-ins; language/caret/composition logic converted";

pub const W32_ISO639_LEN: usize = 9;
pub const IMELANG_ENGLISH: &str = "en";
pub const IMELANG_CHINESE: &str = "zh";
pub const IMELANG_JAPANESE: &str = "ja";
pub const IMELANG_KOREAN: &str = "ko";

/// `IME_CMODE_*` conversion-mode bits.
pub mod cmode {
    pub const ALPHANUMERIC: u32 = 0x0000;
    pub const NATIVE: u32 = 0x0001;
    pub const FULLSHAPE: u32 = 0x0008;
    pub const NOCONVERSION: u32 = 0x0100;
}
/// `GCS_*` composition-string selectors.
pub mod gcs {
    pub const COMPSTR: i32 = 0x0008;
    pub const COMPATTR: i32 = 0x0010;
    pub const COMPCLAUSE: i32 = 0x0020;
    pub const CURSORPOS: i32 = 0x0080;
    pub const RESULTSTR: i32 = 0x0800;
}
pub const CS_NOMOVECARET: i32 = 0x4000;
pub const ISC_SHOWUICOMPOSITIONWINDOW: i64 = 0x8000_0000;
pub const CFS_CANDIDATEPOS: u32 = 0x0040;
pub const CFS_EXCLUDE: u32 = 0x0080;
pub const NI_COMPOSITIONSTR: u32 = 0x0015;
pub const NI_CLOSECANDIDATE: u32 = 0x0011;
pub const CPS_COMPLETE: u32 = 0x0001;
pub const CPS_CANCEL: u32 = 0x0004;
pub const IACE_DEFAULT: u32 = 0x0010;
pub const ATTR_TARGET_CONVERTED: u8 = 0x01;
pub const ATTR_TARGET_NOTCONVERTED: u8 = 0x03;
/// `GHOST_kKeyNumpadPeriod` (numpad block, after Insert/Delete/Home/
/// End/PageUp/PageDown from `0x115`).
pub const KEY_NUMPAD_PERIOD: i32 = 0x125;

/// `GHOST_Rect` stand-in.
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

/// `ImeComposition`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ImeComposition {
    pub cursor_position: i32,
    pub target_start: i32,
    pub target_end: i32,
    pub string_type: i32,
    pub ime_string: Vec<u16>,
    pub utf8_buf: Vec<u8>,
    pub format: Vec<u8>,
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

/// Stand-in for an `HIMC` input context plus what IMM would return.
#[derive(Clone, Debug, Default)]
pub struct ImmContext {
    pub open_status: bool,
    pub conversion_modes: u32,
    pub sentence_mode: u32,
    pub result_string: Vec<u16>,
    pub comp_string: Vec<u16>,
    pub cursor_position: i32,
    pub clauses: Vec<u32>,
    pub attributes: Vec<u8>,
}

/// Recorded IMM32/window actions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ImeAction {
    CreateCaret { window: u64 },
    DestroyCaret,
    SetCaretPos { x: i32, y: i32 },
    DefWindowProc { window: u64, message: u32, wparam: u64, lparam: i64 },
    ImmSetCandidateWindow { style: u32, x: i32, y: i32, rect: Rect },
    ImmNotifyIme { action: u32, index: u32, value: u32 },
    ImmAssociateContextEx { window: u64, flags: u32 },
}

/// `GHOST_ImeWin32`.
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
    pub fn new() -> Self {
        Self {
            is_composing: false,
            language: IMELANG_ENGLISH.to_string(),
            conversion_modes: cmode::ALPHANUMERIC,
            sentence_mode: 0,
            system_caret: false,
            caret_rect: Rect::new(-1, -1, 0, 0),
            is_first: true,
            is_enable: true,
            result_info: ImeComposition::default(),
            comp_info: ImeComposition::default(),
            event_ime_data: EventImeData::default(),
            actions: Vec::new(),
        }
    }
    pub fn is_composing(&self) -> bool {
        self.is_composing
    }

    /// `UpdateInputLanguage`: locale name -> ISO-639 abbreviation,
    /// stored truncated to the 9-byte buffer.
    pub fn update_input_language(&mut self, iso639: &str) {
        self.language = iso639.chars().take(W32_ISO639_LEN - 1).collect();
    }
    pub fn is_language(&self, name: &str) -> bool {
        self.language == name
    }

    /// `UpdateConversionStatus`: closed/absent context resets to
    /// alphanumeric/no-sentence mode.
    pub fn update_conversion_status(&mut self, context: Option<&ImmContext>) {
        match context {
            Some(ctx) if ctx.open_status => {
                self.conversion_modes = ctx.conversion_modes;
                self.sentence_mode = ctx.sentence_mode;
            }
            _ => {
                self.conversion_modes = cmode::ALPHANUMERIC;
                self.sentence_mode = 0;
            }
        }
    }

    /// `IsEnglishMode`.
    pub fn is_english_mode(&self) -> bool {
        self.conversion_modes & cmode::NOCONVERSION != 0
            || self.conversion_modes & (cmode::NATIVE | cmode::FULLSHAPE) == 0
    }

    /// `IsImeKeyEvent`: which keys the IME must process per language.
    pub fn is_ime_key_event(&self, ascii: u8, key: i32) -> bool {
        if !self.is_english_mode() {
            if ascii.is_ascii_alphabetic() {
                return true;
            }
            if self.is_language(IMELANG_JAPANESE) && (b' '..=b'~').contains(&ascii) {
                return true;
            }
            if self.is_language(IMELANG_CHINESE) {
                if ascii != 0
                    && b"!\"$'(),.:;<>?[\\]^_`/".contains(&ascii)
                    && key != KEY_NUMPAD_PERIOD
                {
                    return true;
                }
                if self.conversion_modes & cmode::FULLSHAPE != 0 && ascii.is_ascii_digit() {
                    return true;
                }
            }
        }
        false
    }

    /// `CreateImeWindow`: temporary system caret for Chinese/Japanese
    /// IMEs that position candidates from `GetCaretPos`, then restore
    /// IME window positions.
    pub fn create_ime_window(&mut self, window: u64, context: Option<&ImmContext>) {
        if !self.system_caret
            && (self.is_language(IMELANG_CHINESE) || self.is_language(IMELANG_JAPANESE))
        {
            self.actions.push(ImeAction::CreateCaret { window });
            self.system_caret = true;
        }
        self.update_ime_window(window, context);
    }

    /// `SetImeWindowStyle`: suppress the composition window and call
    /// DefWindowProc here; caller must not call it again.
    pub fn set_ime_window_style(
        &mut self,
        window: u64,
        message: u32,
        wparam: u64,
        lparam: i64,
    ) -> bool {
        let lparam = lparam & !ISC_SHOWUICOMPOSITIONWINDOW;
        self.actions.push(ImeAction::DefWindowProc { window, message, wparam, lparam });
        true
    }

    /// `DestroyImeWindow`.
    pub fn destroy_ime_window(&mut self) {
        if self.system_caret {
            self.actions.push(ImeAction::DestroyCaret);
            self.system_caret = false;
        }
    }

    /// `MoveImeWindow`: candidate position + exclude rectangle; Korean
    /// IMEs want the caret's lower-left (1px margin), others upper-left.
    pub fn move_ime_window(&mut self) {
        let x = self.caret_rect.l;
        let mut y = self.caret_rect.t;
        const CARET_MARGIN: i32 = 1;
        self.actions.push(ImeAction::ImmSetCandidateWindow {
            style: CFS_CANDIDATEPOS,
            x,
            y,
            rect: Rect::default(),
        });
        if self.system_caret {
            self.actions.push(ImeAction::SetCaretPos { x, y });
        }
        if self.is_language(IMELANG_KOREAN) {
            y += CARET_MARGIN;
        }
        self.actions.push(ImeAction::ImmSetCandidateWindow {
            style: CFS_EXCLUDE,
            x,
            y,
            rect: Rect::new(x, y, x + self.caret_rect.width(), y + self.caret_rect.height()),
        });
    }

    /// `UpdateImeWindow`: only with a known caret position.
    pub fn update_ime_window(&mut self, _window: u64, context: Option<&ImmContext>) {
        if self.caret_rect.l >= 0 && self.caret_rect.t >= 0 && context.is_some() {
            self.move_ime_window();
        }
    }

    /// `CleanupComposition`: complete any ongoing composition.
    pub fn cleanup_composition(&mut self, context: Option<&ImmContext>) {
        if self.is_composing {
            if context.is_some() {
                self.actions.push(ImeAction::ImmNotifyIme {
                    action: NI_COMPOSITIONSTR,
                    index: CPS_COMPLETE,
                    value: 0,
                });
            }
            self.reset_composition();
        }
    }

    /// `CheckFirst`: disable IME at startup, once.
    pub fn check_first(&mut self, window: u64, context: Option<&ImmContext>) {
        if self.is_first {
            self.end_ime(window, context);
            self.is_first = false;
        }
    }

    pub fn reset_composition(&mut self) {
        self.is_composing = false;
    }

    /// `CompleteComposition`: only when actually composing, to avoid
    /// confusing IMEs.
    pub fn complete_composition(&mut self) {
        if self.is_composing {
            self.actions.push(ImeAction::ImmNotifyIme {
                action: NI_COMPOSITIONSTR,
                index: CPS_COMPLETE,
                value: 0,
            });
            self.reset_composition();
        }
    }

    fn is_target_attribute(attribute: u8) -> bool {
        attribute == ATTR_TARGET_CONVERTED || attribute == ATTR_TARGET_NOTCONVERTED
    }

    /// `GetCaret`: target-clause extraction per language.
    pub fn get_caret(
        &self,
        context: &ImmContext,
        lparam: i32,
        composition: &mut ImeComposition,
    ) {
        let mut target_start = -1;
        let mut target_end = -1;
        if self.is_language(IMELANG_KOREAN) {
            if lparam & CS_NOMOVECARET != 0 {
                target_start = 0;
                target_end = 1;
            }
        } else if self.is_language(IMELANG_CHINESE) {
            let clauses = &context.clauses;
            if clauses.len() >= 2 {
                if composition.cursor_position as usize == composition.ime_string.len() {
                    target_start = clauses[clauses.len() - 2] as i32;
                    target_end = clauses[clauses.len() - 1] as i32;
                } else {
                    for i in 0..clauses.len() - 1 {
                        if clauses[i] as i32 == composition.cursor_position {
                            target_start = clauses[i] as i32;
                            target_end = clauses[i + 1] as i32;
                            break;
                        }
                    }
                }
            } else if composition.cursor_position != -1 {
                target_start = composition.cursor_position;
                target_end = composition.ime_string.len() as i32;
            }
        } else if self.is_language(IMELANG_JAPANESE) && lparam & gcs::COMPATTR != 0 {
            let attrs = &context.attributes;
            if !attrs.is_empty() {
                let mut start = 0usize;
                while start < attrs.len() && !Self::is_target_attribute(attrs[start]) {
                    start += 1;
                }
                let mut end = start;
                while end < attrs.len() && Self::is_target_attribute(attrs[end]) {
                    end += 1;
                }
                if start == attrs.len() {
                    // No target clause: whole clause is the target.
                    end = start;
                    start = 0;
                }
                target_start = start as i32;
                target_end = end as i32;
                if start < attrs.len() && attrs[start] == ATTR_TARGET_NOTCONVERTED {
                    composition.cursor_position = start as i32;
                }
            }
        }
        composition.target_start = target_start;
        composition.target_end = target_end;
    }

    /// `GetString`: fetch result/composition string when flagged.
    pub fn get_string(
        &self,
        context: &ImmContext,
        lparam: i32,
        string_type: i32,
        composition: &mut ImeComposition,
    ) -> bool {
        if lparam & string_type == 0 {
            return false;
        }
        let data = if string_type == gcs::RESULTSTR {
            &context.result_string
        } else {
            &context.comp_string
        };
        if data.is_empty() {
            return false;
        }
        composition.string_type = string_type;
        composition.ime_string = data.clone();
        true
    }

    /// `GetResult`: result string, other fields reset.
    pub fn get_result(
        &self,
        context: Option<&ImmContext>,
        lparam: i32,
        composition: &mut ImeComposition,
    ) -> bool {
        let Some(ctx) = context else { return false };
        let result = self.get_string(ctx, lparam, gcs::RESULTSTR, composition);
        composition.cursor_position = -1;
        composition.target_start = -1;
        composition.target_end = -1;
        result
    }

    /// `GetComposition`: composition string + cursor + target; marks
    /// composing even when no string was returned (upstream).
    pub fn get_composition(
        &mut self,
        context: Option<&ImmContext>,
        lparam: i32,
        composition: &mut ImeComposition,
    ) -> bool {
        let Some(ctx) = context else { return false };
        let result = self.get_string(ctx, lparam, gcs::COMPSTR, composition);
        composition.cursor_position = ctx.cursor_position;
        composition.target_start = -1;
        composition.target_end = -1;
        self.get_caret(ctx, lparam, composition);
        self.is_composing = true;
        result
    }

    /// `EndIME`: cancel composition, close candidates, disassociate
    /// the context, clear composite event data. No-op when disabled.
    pub fn end_ime(&mut self, window: u64, context: Option<&ImmContext>) {
        if !self.is_enable {
            return;
        }
        self.is_enable = false;
        if self.is_composing {
            if context.is_some() {
                self.actions.push(ImeAction::ImmNotifyIme {
                    action: NI_COMPOSITIONSTR,
                    index: CPS_CANCEL,
                    value: 0,
                });
                self.actions.push(ImeAction::ImmNotifyIme {
                    action: NI_CLOSECANDIDATE,
                    index: 0,
                    value: 0,
                });
            }
            self.reset_composition();
        }
        self.actions.push(ImeAction::ImmAssociateContextEx { window, flags: 0 });
        self.event_ime_data.composite.clear();
    }

    /// `BeginIME`: associate default context; optionally complete the
    /// ongoing composition, then move IME windows to the caret.
    /// Early-out when already enabled and completing (upstream quirk:
    /// repositioning with `complete=true` is then skipped entirely).
    pub fn begin_ime(
        &mut self,
        window: u64,
        caret_rect: Rect,
        complete: bool,
        context: Option<&ImmContext>,
    ) {
        if self.is_enable && complete {
            return;
        }
        self.is_enable = true;
        self.actions.push(ImeAction::ImmAssociateContextEx { window, flags: IACE_DEFAULT });
        if context.is_some() {
            if complete {
                self.complete_composition();
            }
            if caret_rect.l >= 0 && caret_rect.t >= 0 {
                self.caret_rect = caret_rect;
                self.move_ime_window();
            }
        }
    }

    /// `UpdateInfo`: refresh result/composition and UTF-8 event data,
    /// converting cursor/target offsets from UTF-16 to UTF-8 units.
    pub fn update_info(&mut self, context: Option<&ImmContext>) {
        let mut result_info = std::mem::take(&mut self.result_info);
        let res = self.get_result(context, gcs::RESULTSTR, &mut result_info);
        self.result_info = result_info;
        let mut comp_info = std::mem::take(&mut self.comp_info);
        let comp = self.get_composition(context, gcs::COMPSTR | gcs::COMPATTR, &mut comp_info);
        self.comp_info = comp_info;
        if res {
            update_utf8_buf(&mut self.result_info);
            self.event_ime_data.result =
                String::from_utf8_lossy(&self.result_info.utf8_buf).into_owned();
            // utf8_buf carries a trailing NUL upstream; string stops there.
            if let Some(nul) = self.event_ime_data.result.find('\0') {
                self.event_ime_data.result.truncate(nul);
            }
        } else {
            self.event_ime_data.result.clear();
        }
        if comp {
            update_utf8_buf(&mut self.comp_info);
            self.event_ime_data.composite =
                String::from_utf8_lossy(&self.comp_info.utf8_buf).into_owned();
            if let Some(nul) = self.event_ime_data.composite.find('\0') {
                self.event_ime_data.composite.truncate(nul);
            }
            self.event_ime_data.cursor_position = self.comp_info.cursor_position;
            self.event_ime_data.target_start = self.comp_info.target_start;
            self.event_ime_data.target_end = self.comp_info.target_end;
        } else {
            self.event_ime_data.composite.clear();
            self.event_ime_data.cursor_position = -1;
            self.event_ime_data.target_start = -1;
            self.event_ime_data.target_end = -1;
        }
    }
}

/// `convert_utf16_to_utf8_len`: offset in UTF-16 units to UTF-8 bytes;
/// out-of-range becomes -1.
pub fn convert_utf16_to_utf8_len(s: &[u16], len: &mut i32) {
    if *len >= 0 && (*len as usize) <= s.len() {
        let prefix = String::from_utf16_lossy(&s[..*len as usize]);
        *len = prefix.len() as i32;
    } else {
        *len = -1;
    }
}

/// `updateUtf8Buf`: fill UTF-8 buffer (NUL-terminated upstream) and
/// convert the three offsets; returns byte length without the NUL.
pub fn update_utf8_buf(info: &mut ImeComposition) -> usize {
    let text = String::from_utf16_lossy(&info.ime_string);
    info.utf8_buf = text.as_bytes().to_vec();
    info.utf8_buf.push(0);
    convert_utf16_to_utf8_len(&info.ime_string.clone(), &mut info.cursor_position);
    convert_utf16_to_utf8_len(&info.ime_string.clone(), &mut info.target_start);
    convert_utf16_to_utf8_len(&info.ime_string.clone(), &mut info.target_end);
    info.utf8_buf.len() - 1
}

#[cfg(test)]
mod tests {
    use super::*;
    fn utf16(s: &str) -> Vec<u16> {
        s.encode_utf16().collect()
    }
    #[test]
    fn language_and_key_routing() {
        let mut ime = ImeWin32::new();
        assert!(ime.is_english_mode());
        assert!(!ime.is_ime_key_event(b'a', 0));
        ime.update_input_language(IMELANG_JAPANESE);
        ime.conversion_modes = cmode::NATIVE;
        assert!(ime.is_ime_key_event(b'a', 0));
        assert!(ime.is_ime_key_event(b'!', 0));
        ime.update_input_language(IMELANG_CHINESE);
        assert!(ime.is_ime_key_event(b'.', 0));
        assert!(!ime.is_ime_key_event(b'.', KEY_NUMPAD_PERIOD));
        ime.conversion_modes = cmode::NATIVE | cmode::FULLSHAPE;
        assert!(ime.is_ime_key_event(b'5', 0));
    }
    #[test]
    fn composition_flow() {
        let mut ime = ImeWin32::new();
        ime.update_input_language(IMELANG_JAPANESE);
        let ctx = ImmContext {
            open_status: true,
            comp_string: utf16("あいう"),
            cursor_position: 3,
            attributes: vec![0, ATTR_TARGET_NOTCONVERTED, ATTR_TARGET_NOTCONVERTED],
            ..Default::default()
        };
        ime.update_info(Some(&ctx));
        assert_eq!(ime.event_ime_data.composite, "あいう");
        assert_eq!(ime.event_ime_data.target_start, 3);
        assert_eq!(ime.event_ime_data.cursor_position, 3);
        assert!(ime.is_composing());
        ime.end_ime(1, Some(&ctx));
        assert!(!ime.is_enable);
        assert!(ime.event_ime_data.composite.is_empty());
    }
    #[test]
    fn begin_ime_quirk() {
        let mut ime = ImeWin32::new();
        let ctx = ImmContext::default();
        // Enabled + complete: early out, no actions.
        ime.begin_ime(1, Rect::new(10, 10, 12, 30), true, Some(&ctx));
        assert!(ime.actions.is_empty());
        ime.begin_ime(1, Rect::new(10, 10, 12, 30), false, Some(&ctx));
        assert_eq!(ime.caret_rect.l, 10);
    }
}
