//! BPy_ContextFunctions.cpp: module function descriptors + defaults, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/BPy_ContextFunctions.cpp";
pub const ORIGINAL_LINES: u32 = 384;
pub const STATUS: &str = "written-partial: CPython module creation/argument parsing";
pub const MODULE_NAME: &str = "Freestyle.ContextFunctions";
pub const MODULE_SIZE: i32 = -1;
/// (name, calling convention, kwlist)
pub const FUNCTIONS: &[(&str, &str, &[&str])] = &[
    ("get_time_stamp", "METH_NOARGS", &[]),
    ("get_canvas_width", "METH_NOARGS", &[]),
    ("get_canvas_height", "METH_NOARGS", &[]),
    ("get_border", "METH_NOARGS", &[]),
    ("load_map", "METH_VARARGS|METH_KEYWORDS", &["file_name","map_name","num_levels","sigma"]),
    ("read_map_pixel", "METH_VARARGS|METH_KEYWORDS", &["map_name","level","x","y"]),
    ("read_complete_view_map_pixel", "METH_VARARGS|METH_KEYWORDS", &["level","x","y"]),
    ("read_directional_view_map_pixel", "METH_VARARGS|METH_KEYWORDS",
        &["orientation","level","x","y"]),
    ("get_selected_fedge", "METH_NOARGS", &[])];
pub const LOAD_MAP_DEFAULT_NUM_LEVELS: u32 = 4;
pub const LOAD_MAP_DEFAULT_SIGMA: f32 = 1.0;
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ContextState { pub time_stamp: i64, pub canvas_width: i64,
    pub canvas_height: i64, pub border: ([i32; 2], [i32; 2]),
    pub maps: Vec<(String, String, u32, f32)>, pub selected_fedge: Option<u64> }
impl ContextState {
    pub fn get_time_stamp(&self) -> i64 { self.time_stamp }
    pub fn get_canvas_width(&self) -> i64 { self.canvas_width }
    pub fn get_canvas_height(&self) -> i64 { self.canvas_height }
    pub fn get_border(&self) -> ([i32; 2], [i32; 2]) { self.border }
    pub fn load_map(&mut self, file_name: &str, map_name: &str,
                    num_levels: Option<u32>, sigma: Option<f32>) {
        self.maps.push((file_name.into(), map_name.into(),
            num_levels.unwrap_or(LOAD_MAP_DEFAULT_NUM_LEVELS),
            sigma.unwrap_or(LOAD_MAP_DEFAULT_SIGMA))); }
    pub fn get_selected_fedge(&self) -> Option<u64> { self.selected_fedge }
}
pub fn read_pixel_args(level: i32, x: u32, y: u32) -> (i32, u32, u32) { (level, x, y) }
pub fn context_functions_init(module_present: bool, module_created: bool) -> i32 {
    if !module_present || !module_created { -1 } else { 0 } }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn logic() { assert_eq!(FUNCTIONS.len(), 9);
        assert_eq!(FUNCTIONS[4].2.len(), 4);
        let mut s = ContextState { canvas_width: 800, canvas_height: 600,
            ..Default::default() };
        assert_eq!(s.get_canvas_width(), 800);
        s.load_map("a.png", "map", None, None);
        assert_eq!(s.maps[0].2, 4); assert_eq!(s.maps[0].3, 1.0);
        s.load_map("b.png", "m2", Some(0), Some(2.0));
        assert_eq!(s.maps[1].2, 0);
        assert_eq!(context_functions_init(true, true), 0);
        assert_eq!(context_functions_init(false, true), -1); } }
