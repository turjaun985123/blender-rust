//! Rust port of upstream Blender file `source/blender/blenlib/BLI_console.hh`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified; no build run).
//! Console utility constants: ANSI truecolor escape sequences.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_console.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 18;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Format string for starting truecolor output: fill in R, G, B
/// (`TRUECOLOR_ANSI_COLOR_FORMAT`, printf-style as upstream).
pub const TRUECOLOR_ANSI_COLOR_FORMAT: &str = "\x1b[38;2;%d;%d;%dm";

/// Marker indicating colored output is finished
/// (`TRUECOLOR_ANSI_COLOR_FINISH`): resets all attributes.
pub const TRUECOLOR_ANSI_COLOR_FINISH: &str = "\x1b[0m";

/// Start-truecolor escape for an RGB colour, the filled-in form of
/// [`TRUECOLOR_ANSI_COLOR_FORMAT`].
pub fn truecolor_ansi_color(r: u8, g: u8, b: u8) -> String {
    format!("\x1b[38;2;{r};{g};{b}m")
}

/// Wrap `text` in a truecolor start/finish pair.
pub fn truecolor_wrap(text: &str, r: u8, g: u8, b: u8) -> String {
    format!("{}{text}{}", truecolor_ansi_color(r, g, b), TRUECOLOR_ANSI_COLOR_FINISH)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn truecolor_sequences() {
        assert_eq!(TRUECOLOR_ANSI_COLOR_FORMAT, "\u{1b}[38;2;%d;%d;%dm");
        assert_eq!(TRUECOLOR_ANSI_COLOR_FINISH, "\u{1b}[0m");
        assert_eq!(truecolor_ansi_color(255, 128, 0), "\u{1b}[38;2;255;128;0m");
        assert_eq!(
            truecolor_wrap("hi", 1, 2, 3),
            "\u{1b}[38;2;1;2;3mhi\u{1b}[0m"
        );
    }
}
