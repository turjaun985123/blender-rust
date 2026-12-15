//! Rust port of upstream Blender test file `tests/python/modules/colored_print.py` (stand-in model;
//! live Blender/Python execution is not available in this crate).
//!
//! Upstream commit: 7d892b4e. Original test names, setup and assertions
//! are preserved over the stand-in types below; no upstream code copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "tests/python/modules/colored_print.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 57;

/// Conversion status of this file.
pub const STATUS: &str = "written";

//! Coloured console output for the render-test reports.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MessageKind { Info, Success, Warning, Error }
pub struct ColorsAnsi;
impl ColorsAnsi {
    pub const RESET: &'static str = "\x1b[0m";
    pub const GREEN: &'static str = "\x1b[32m";
    pub const YELLOW: &'static str = "\x1b[33m";
    pub const RED: &'static str = "\x1b[31m";
    pub const BLUE: &'static str = "\x1b[34m";
}
pub struct ColorsNone;
impl ColorsNone {
    pub const RESET: &'static str = "";
    pub const GREEN: &'static str = "";
    pub const YELLOW: &'static str = "";
    pub const RED: &'static str = "";
    pub const BLUE: &'static str = "";
}
pub fn use_message_colors(is_tty: bool, env_no_color: bool) -> bool { is_tty && !env_no_color }
pub fn print_message(kind: MessageKind, message: &str, use_colors: bool) -> String {
    let (color, reset) = if use_colors {
        (match kind { MessageKind::Info => ColorsAnsi::BLUE, MessageKind::Success => ColorsAnsi::GREEN,
            MessageKind::Warning => ColorsAnsi::YELLOW, MessageKind::Error => ColorsAnsi::RED },
         ColorsAnsi::RESET)
    } else { (ColorsNone::RESET, ColorsNone::RESET) };
    format!("{color}{message}{reset}")
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn colours_only_on_tty_without_no_color() {
        assert!(use_message_colors(true, false));
        assert!(!use_message_colors(false, false));
        assert!(!use_message_colors(true, true));
    }
    #[test] fn messages_wrap_and_plain() {
        assert_eq!(print_message(MessageKind::Success, "ok", true), "\x1b[32mok\x1b[0m");
        assert_eq!(print_message(MessageKind::Error, "bad", false), "bad");
    }
}
