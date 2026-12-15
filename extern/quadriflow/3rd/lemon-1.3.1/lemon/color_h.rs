//! Rust conversion of `extern/quadriflow/3rd/lemon-1.3.1/lemon/color.h`.
//! Third-party: LEMON 1.3.1 (EGRES), permissive licence — see its LICENSE.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/color.h";
pub const ORIGINAL_LINES: u32 = 204;
pub const STATUS: &str = "written";
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Color { pub r: f64, pub g: f64, pub b: f64 }
impl Color {
    pub const fn new(r: f64, g: f64, b: f64) -> Self { Self { r, g, b } }
    pub fn red(&self) -> f64 { self.r }
    pub fn green(&self) -> f64 { self.g }
    pub fn blue(&self) -> f64 { self.b }
    pub fn red_mut(&mut self) -> &mut f64 { &mut self.r }
    pub fn green_mut(&mut self) -> &mut f64 { &mut self.g }
    pub fn blue_mut(&mut self) -> &mut f64 { &mut self.b }
    pub fn set(&mut self, r: f64, g: f64, b: f64) { *self = Self::new(r, g, b); }
    pub fn clamped(&self) -> Self { Self::new(self.r.clamp(0.0,1.0), self.g.clamp(0.0,1.0), self.b.clamp(0.0,1.0)) }
    pub fn luminance(&self) -> f64 { 0.2125 * self.r + 0.7154 * self.g + 0.0721 * self.b }
}
pub const WHITE: Color = Color::new(1.0,1.0,1.0);
pub const BLACK: Color = Color::new(0.0,0.0,0.0);
pub const RED: Color = Color::new(1.0,0.0,0.0);
pub const GREEN: Color = Color::new(0.0,1.0,0.0);
pub const BLUE: Color = Color::new(0.0,0.0,1.0);
pub const YELLOW: Color = Color::new(1.0,1.0,0.0);
pub const MAGENTA: Color = Color::new(1.0,0.0,1.0);
pub const CYAN: Color = Color::new(0.0,1.0,1.0);
pub const GREY: Color = Color::new(0.0,0.0,0.0); // upstream quirk, see color_cc
pub const DARK_RED: Color = Color::new(0.5,0.0,0.0);
pub const DARK_GREEN: Color = Color::new(0.0,0.5,0.0);
pub const DARK_BLUE: Color = Color::new(0.0,0.0,0.5);
pub const DARK_YELLOW: Color = Color::new(0.5,0.5,0.0);
pub const DARK_MAGENTA: Color = Color::new(0.5,0.0,0.5);
pub const DARK_CYAN: Color = Color::new(0.0,0.5,0.5);
const DEFAULTS: [(f64,f64,f64); 26] = [
    (0.,0.,0.),(1.,0.,0.),(0.,1.,0.),(0.,0.,1.),(1.,1.,0.),(1.,0.,1.),(0.,1.,1.),
    (.5,0.,0.),(0.,.5,0.),(0.,0.,.5),(.5,.5,0.),(.5,0.,.5),(0.,.5,.5),
    (.5,.5,.5),(1.,.5,.5),(.5,1.,.5),(.5,.5,1.),(1.,1.,.5),(1.,.5,1.),(.5,1.,1.),
    (1.,.5,0.),(.5,1.,0.),(1.,0.,.5),(0.,1.,.5),(0.,.5,1.),(.5,0.,1.),
];
/// Cyclic int->Color map (original `Palette`); num=-1 default 26/27.
#[derive(Debug, Clone, PartialEq)]
pub struct Palette { colors: Vec<Color> }
impl Palette {
    pub fn new(have_white: bool, num: i32) -> Self {
        let mut colors = Vec::new();
        if num == 0 { return Self { colors }; }
        loop {
            if have_white { colors.push(WHITE); }
            colors.extend(DEFAULTS.iter().map(|&(r,g,b)| Color::new(r,g,b)));
            if num < 0 || colors.len() as i32 >= num { break; }
        }
        if num >= 0 { colors.truncate(num as usize); }
        Self { colors }
    }
    fn idx(&self, i: i32) -> usize {
        assert!(!self.colors.is_empty(), "empty palette");
        i.rem_euclid(self.colors.len() as i32) as usize
    }
    pub fn get(&self, i: i32) -> Color { self.colors[self.idx(i)] }
    pub fn get_mut(&mut self, i: i32) -> &mut Color { let k = self.idx(i); &mut self.colors[k] }
    pub fn set(&mut self, i: i32, c: Color) { let k = self.idx(i); self.colors[k] = c; }
    pub fn add(&mut self, c: Color) { self.colors.push(c); }
    pub fn resize(&mut self, s: usize) { self.colors.resize(s, Color::default()); }
    pub fn size(&self) -> usize { self.colors.len() }
    pub fn colors(&self) -> &[Color] { &self.colors }
}
impl Default for Palette { fn default() -> Self { Self::new(false, -1) } }
pub fn distant_color(c: &Color) -> Color {
    Color::new(if c.r < 0.5 {1.0} else {0.0}, if c.g < 0.5 {1.0} else {0.0}, if c.b < 0.5 {1.0} else {0.0})
}
pub fn distant_bw(c: &Color) -> Color { if c.luminance() < 0.5 { WHITE } else { BLACK } }
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn palette_cycles() {
        let p = Palette::new(true, -1);
        assert_eq!(p.size(), 27);
        assert_eq!(p.get(0), WHITE);
        assert_eq!(p.get(27), WHITE);
        assert_eq!(p.get(-1), p.get(26));
        assert_eq!(Palette::new(false, 30).size(), 30);
        assert_eq!(distant_bw(&BLACK), WHITE);
        assert_eq!(distant_color(&RED), CYAN);
    }
}
