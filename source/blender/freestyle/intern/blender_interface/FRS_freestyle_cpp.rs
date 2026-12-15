//! FRS_freestyle.cpp: lifecycle, lineset, edge-condition logic over stand-ins.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/blender_interface/FRS_freestyle.cpp";
pub const ORIGINAL_LINES: u32 = 785;
pub const STATUS: &str = "written-partial: Blender render/depsgraph/controller and compositing integration";
pub const LOG_NAME: &str = "render.freestyle";
pub const FUNCTIONS: &[&str] = &["FRS_init","FRS_set_context","FRS_exit",
    "FRS_composite_result","FRS_is_freestyle_enabled","FRS_init_stroke_renderer",
    "FRS_begin_stroke_rendering","FRS_do_stroke_rendering","FRS_end_stroke_rendering",
    "FRS_free_view_map_cache","FRS_copy_active_lineset","FRS_paste_active_lineset",
    "FRS_delete_active_lineset","FRS_move_active_lineset","FRS_create_stroke_material"];
pub fn escape_quotes(name: &str) -> String {
    let mut out = String::with_capacity(name.len() * 2);
    for c in name.chars() { if c == '\'' || c == '\\' { out.push('\\'); } out.push(c); }
    out }
pub fn create_lineset_handler(layer: &str, lineset: &str) -> String {
    format!("__import__('parameter_editor').process('{}', '{}')\n",
            escape_quotes(layer), escape_quotes(lineset)) }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EdgeTypeCondition { pub edge_type: i32, pub value: i32 }
pub fn test_edge_type_conditions(conds: &[EdgeTypeCondition], logical_and: bool,
                                 target: i32, distinct: bool) -> bool {
    let (mut tc, mut pos, mut neg) = (0, 0, 0);
    for c in conds {
        if c.edge_type == target { tc = c.value; }
        else if c.value > 0 { pos += 1; }
        else if c.value < 0 { neg += 1; } }
    if distinct {
        if logical_and {
            if pos > 0 { return false; }
            if tc > 0 { return true; }
            if tc < 0 { return false; }
            if neg > 0 { return true; } }
        else {
            if tc > 0 { return true; }
            if neg > 0 { return true; }
            if tc < 0 { return false; }
            if pos > 0 { return false; } } }
    else {
        if tc > 0 { return true; }
        if tc < 0 { return true; }
        if logical_and {
            if pos > 0 { return false; }
            if neg > 0 { return true; } }
        else {
            if neg > 0 { return true; }
            if pos > 0 { return false; } } }
    true }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThicknessMode { Absolute, Relative }
pub fn line_thickness(mode: ThicknessMode, unit: f32, size_percent: f32, height: i32) -> f32 {
    match mode {
        ThicknessMode::Absolute => unit * (size_percent / 100.0),
        ThicknessMode::Relative => height as f32 / 480.0 } }
pub fn viewport(width: i32, height: i32) -> [i32; 4] { [0, 0, width, height] }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LineSet { pub name: String, pub linestyle: Option<u64>, pub flags: i32,
    pub selection: i32, pub qi: i32, pub qi_start: f32, pub qi_end: f32,
    pub edge_types: i32, pub exclude_edge_types: i32, pub group: Option<u64> }
pub const LINESET_CURRENT: i32 = 1 << 0;
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FreestyleState { pub initialized: bool, pub lineset_buffer: LineSet,
    pub lineset_copied: bool, pub render_count: i32 }
impl FreestyleState {
    pub fn init(&mut self) -> bool {
        if self.initialized { return false; }
        self.initialized = true; self.lineset_copied = false; true }
    pub fn load_post(&mut self) { self.lineset_copied = false; }
    pub fn exit(&mut self) { self.initialized = false; }
    pub fn init_stroke_renderer(&mut self) { self.render_count = 0; }
    pub fn copy_active_lineset(&mut self, active: Option<&LineSet>) {
        if let Some(ls) = active {
            self.lineset_buffer = ls.clone(); self.lineset_copied = true; } }
    pub fn paste_active_lineset(&self, active: Option<&mut LineSet>) -> bool {
        if !self.lineset_copied { return false; }
        match active { Some(ls) => { *ls = self.lineset_buffer.clone();
            ls.flags |= LINESET_CURRENT; true } None => false } }
}
pub fn displayed_layer_count(enabled: &[bool]) -> usize {
    enabled.iter().filter(|e| **e).count() }
pub fn is_freestyle_enabled(render_flag: bool, freestyle_flag: bool,
                            displayed: usize) -> bool {
    render_flag && freestyle_flag && displayed > 0 }
pub fn move_active_lineset(linesets: &mut Vec<LineSet>, active: usize,
                           direction: i32) -> bool {
    if active >= linesets.len() { return false; }
    let target = active as i32 + direction;
    if target < 0 || target as usize >= linesets.len() { return false; }
    linesets.swap(active, target as usize); true }
pub fn delete_active_lineset(linesets: &mut Vec<LineSet>, active: Option<usize>) -> bool {
    match active { Some(i) if i < linesets.len() => { linesets.remove(i); true }
        _ => false } }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn logic() { assert_eq!(FUNCTIONS.len(), 15);
        assert_eq!(escape_quotes("a'b\\c"), "a\\'b\\\\c");
        assert!(create_lineset_handler("L", "S").contains("parameter_editor"));
        let conds = [EdgeTypeCondition { edge_type: 1, value: 1 },
                     EdgeTypeCondition { edge_type: 2, value: -1 }];
        assert!(test_edge_type_conditions(&conds, true, 1, true));
        assert!(!test_edge_type_conditions(&conds, true, 2, true));
        assert_eq!(line_thickness(ThicknessMode::Relative, 0.0, 100.0, 960), 2.0);
        assert_eq!(line_thickness(ThicknessMode::Absolute, 2.0, 50.0, 960), 1.0);
        let mut st = FreestyleState::default();
        assert!(st.init()); assert!(!st.init());
        let ls = LineSet { name: "a".into(), ..Default::default() };
        st.copy_active_lineset(Some(&ls));
        let mut dst = LineSet::default();
        assert!(st.paste_active_lineset(Some(&mut dst)));
        assert_eq!(dst.name, "a"); assert!(dst.flags & LINESET_CURRENT != 0);
        st.load_post(); assert!(!st.paste_active_lineset(Some(&mut dst)));
        let mut sets = vec![ls.clone(), LineSet { name: "b".into(), ..Default::default() }];
        assert!(move_active_lineset(&mut sets, 0, 1));
        assert_eq!(sets[0].name, "b");
        assert!(!move_active_lineset(&mut sets, 0, -1));
        assert!(is_freestyle_enabled(true, true, 1));
        assert!(!is_freestyle_enabled(true, true, 0)); } }
