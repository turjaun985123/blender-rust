//! Interactive bisect gesture: finish, escape, reload-while-active.
pub const ORIGINAL_PATH: &str = "tests/python/ui_simulate/test_edit_mesh_bisect.py";
pub const ORIGINAL_LINES: u32 = 122;
pub const STATUS: &str = "written-partial: gesture execution replaced by vertex-count state model";
#[derive(Clone, Copy, Debug)]
pub struct Region { pub x: i32, pub y: i32, pub width: i32, pub height: i32 }
pub fn window_point(r: &Region, fx: f64, fy: f64) -> (i32,i32) {
    (r.x + (r.width as f64*fx) as i32, r.y + (r.height as f64*fy) as i32)
}
pub const SETUP_EVENTS: &[&str] = &["SHIFT+F5","CTRL+ALT+SPACE","A","DELETE","RETURN",
    "primitive_cube_add(size=2.0)","mode_set(EDIT)","select_all(SELECT)","view_axis(FRONT)","view_all"];
#[derive(Clone, Debug)]
pub struct BisectGesture { pub vert_count: usize, pub active: bool, pub cancelled: bool,
    pub drag_points: Vec<(i32,i32)> }
impl BisectGesture {
    pub fn setup_cube() -> Self { Self{vert_count:8,active:false,cancelled:false,drag_points:vec![]} }
    pub fn invoke(&mut self, region: &Region) -> (i32,i32) {
        self.active = true; window_point(region, 0.5, 0.5)
    }
    pub fn drag_horizontal(&mut self, region: &Region, release: bool) {
        self.drag_points.push(window_point(region, 0.1, 0.5));
        for step in 1..9 { self.drag_points.push(window_point(region, 0.1+0.1*step as f64, 0.5)); }
        if release && self.active { self.vert_count += 4; self.active = false; }
    }
    pub fn escape(&mut self) { self.active = false; self.cancelled = true; }
    pub fn reload_homefile(&mut self) { self.active = false; self.cancelled = true; }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn region() -> Region { Region{x:0,y:0,width:1000,height:800} }
    #[test] fn view3d_mesh_edit_bisect_finish() {
        let mut g = BisectGesture::setup_cube();
        assert_eq!(g.vert_count, 8);
        assert_eq!(g.invoke(&region()), (500,400));
        g.drag_horizontal(&region(), true);
        assert_eq!(g.drag_points.len(), 9);
        assert_eq!(g.vert_count, 12, "Bisect should cut the four vertical edges");
    }
    #[test] fn view3d_mesh_edit_bisect_escape() {
        let mut g = BisectGesture::setup_cube();
        g.invoke(&region()); g.drag_horizontal(&region(), false);
        g.escape(); // ESC, then left-mouse release
        assert!(!g.active); assert_eq!(g.vert_count, 8);
    }
    #[test] fn view3d_mesh_edit_bisect_reload_while_active() {
        let mut g = BisectGesture::setup_cube();
        g.invoke(&region()); g.drag_horizontal(&region(), false);
        g.reload_homefile(); // cancel callback discards the gesture
        assert!(!g.active); assert!(g.cancelled); assert_eq!(g.vert_count, 8);
    }
}
