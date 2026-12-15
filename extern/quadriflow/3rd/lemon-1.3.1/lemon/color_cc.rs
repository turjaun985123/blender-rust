//! Rust conversion of `extern/quadriflow/3rd/lemon-1.3.1/lemon/color.cc`.
//! Third-party: LEMON 1.3.1 (EGRES), permissive licence — see its LICENSE.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/color.cc";
pub const ORIGINAL_LINES: u32 = 44;
pub const STATUS: &str = "written";
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Color { pub r: f64, pub g: f64, pub b: f64 }
impl Color { pub const fn new(r: f64, g: f64, b: f64) -> Self { Self { r, g, b } } }
pub const WHITE: Color = Color::new(1.0, 1.0, 1.0);
pub const BLACK: Color = Color::new(0.0, 0.0, 0.0);
pub const RED: Color = Color::new(1.0, 0.0, 0.0);
pub const GREEN: Color = Color::new(0.0, 1.0, 0.0);
pub const BLUE: Color = Color::new(0.0, 0.0, 1.0);
pub const YELLOW: Color = Color::new(1.0, 1.0, 0.0);
pub const MAGENTA: Color = Color::new(1.0, 0.0, 1.0);
pub const CYAN: Color = Color::new(0.0, 1.0, 1.0);
/// Upstream defines GREY identical to BLACK (0,0,0); preserved faithfully.
pub const GREY: Color = Color::new(0.0, 0.0, 0.0);
pub const DARK_RED: Color = Color::new(0.5, 0.0, 0.0);
pub const DARK_GREEN: Color = Color::new(0.0, 0.5, 0.0);
pub const DARK_BLUE: Color = Color::new(0.0, 0.0, 0.5);
pub const DARK_YELLOW: Color = Color::new(0.5, 0.5, 0.0);
pub const DARK_MAGENTA: Color = Color::new(0.5, 0.0, 0.5);
pub const DARK_CYAN: Color = Color::new(0.0, 0.5, 0.5);
pub const ALL: [(&str, Color); 15] = [
    ("WHITE", WHITE), ("BLACK", BLACK), ("RED", RED), ("GREEN", GREEN),
    ("BLUE", BLUE), ("YELLOW", YELLOW), ("MAGENTA", MAGENTA), ("CYAN", CYAN),
    ("GREY", GREY), ("DARK_RED", DARK_RED), ("DARK_GREEN", DARK_GREEN),
    ("DARK_BLUE", DARK_BLUE), ("DARK_YELLOW", DARK_YELLOW),
    ("DARK_MAGENTA", DARK_MAGENTA), ("DARK_CYAN", DARK_CYAN),
];
pub fn by_name(name: &str) -> Option<Color> { ALL.iter().find(|(n, _)| *n == name).map(|(_, c)| *c) }
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn constants() {
        assert_eq!(ALL.len(), 15);
        assert_eq!(by_name("DARK_CYAN"), Some(Color::new(0.0, 0.5, 0.5)));
        assert_eq!(GREY, BLACK);
        assert_eq!(by_name("PURPLE"), None);
    }
}
