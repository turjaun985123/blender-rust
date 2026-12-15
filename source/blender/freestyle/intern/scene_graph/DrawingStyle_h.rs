//! Freestyle scene graph: DrawingStyle header.
//! Self-contained Rust port (stand-ins for cross-file types).

pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/scene_graph/DrawingStyle.h";
pub const ORIGINAL_LINES: u32 = 107;
pub const STATUS: &str = "written";


#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Style { #[default] Filled, Lines, Points, Invisible }
pub type STYLE = Style;
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DrawingStyle { style: Style, line_width: f32, point_size: f32, lighting_enabled: bool }
impl Default for DrawingStyle { fn default()->Self{ Self{style:Style::Filled,line_width:2.0,point_size:2.0,lighting_enabled:true} } }
impl DrawingStyle {
    pub fn new() -> Self { Self::default() }
    pub fn set_style(&mut self, s: Style) { self.style=s; }
    pub fn set_line_width(&mut self, w: f32) { self.line_width=w; }
    pub fn set_point_size(&mut self, s: f32) { self.point_size=s; }
    pub fn set_lighting_enabled(&mut self, on: bool) { self.lighting_enabled=on; }
    pub fn style(&self)->Style{self.style} pub fn line_width(&self)->f32{self.line_width}
    pub fn point_size(&self)->f32{self.point_size} pub fn lighting_enabled(&self)->bool{self.lighting_enabled}
}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn behaviour() { let mut d=DrawingStyle::new(); assert_eq!(d.style(),Style::Filled); assert_eq!(d.line_width(),2.0); d.set_style(Style::Lines); assert_eq!(d.style(),Style::Lines); }
}
