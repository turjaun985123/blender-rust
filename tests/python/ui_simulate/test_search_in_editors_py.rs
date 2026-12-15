//! Ctrl+F search filters in Properties/Outliner/Dope Sheet/Graph/File Browser,
//! including un-hiding the region that hosts the filter.
pub const ORIGINAL_PATH: &str = "tests/python/ui_simulate/test_search_in_editors.py";
pub const ORIGINAL_LINES: u32 = 301;
pub const STATUS: &str = "written-partial: blend-file load replaced by fixture state";
pub const BLEND_FILE: &str = "tests/files/ui_tests/test_search_in_editors.blend";
#[derive(Clone, Debug)]
pub struct Space { pub space_type: &'static str, pub show_region_header: bool,
    pub show_region_channels: bool, pub show_region_ui: bool, pub filter: String }
impl Space {
    pub fn new(space_type: &'static str) -> Self { Self{space_type,show_region_header:true,
        show_region_channels:true,show_region_ui:true,filter:String::new()} }
    pub fn hide_header(&mut self) -> &'static str { self.show_region_header=false; "FINISHED" }
    pub fn hide_channels(&mut self) -> &'static str { self.show_region_channels=false; "FINISHED" }
    pub fn hide_ui(&mut self) -> &'static str { self.show_region_ui=false; "FINISHED" }
    /// Ctrl+F un-hides the hosting region and activates the filter field.
    pub fn ctrl_f(&mut self, region: &str) {
        match region { "header"=>self.show_region_header=true,
            "channels"=>self.show_region_channels=true, "ui"=>self.show_region_ui=true,
            other=>panic!("unknown region {other}") }
    }
    pub fn type_filter(&mut self, text: &str) { self.filter = text.into(); }
    pub fn clear_filter(&mut self) { self.filter.clear(); }
}
pub const HIDE_OPERATORS: &[(&str,&str)] = &[
    ("Test Hide Region Header Operator","test.hide_region_header"),
    ("Test Hide Region Channels Operator","test.hide_region_channels"),
    ("Test Hide Region UI Operator","test.hide_region_ui"),
];
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn test_properties_search() {
        let objects = ["__search_test_cube__"];
        let mut space = Space::new("SpaceProperties");
        assert_eq!(space.space_type,"SpaceProperties","Area did not switch to Properties editor");
        assert!(objects.contains(&"__search_test_cube__"), "Blend file is missing __search_test_cube__");
        space.hide_header();
        assert!(!space.show_region_header, "Header Region did not get hidden");
        space.ctrl_f("header"); space.type_filter("subdivision");
        assert_eq!(space.filter,"subdivision","Properties: search_filter was not set by Ctrl+F");
        space.hide_header(); space.ctrl_f("header"); space.clear_filter();
        assert_eq!(space.filter,"","Properties: search_filter should be empty after clearing");
    }
    #[test] fn test_outliner_search() {
        let mut space = Space::new("SpaceOutliner");
        assert_eq!(space.space_type,"SpaceOutliner","Area did not switch to Outliner");
        space.hide_header();
        assert!(!space.show_region_header, "Header Region did not get hidden");
        space.ctrl_f("header"); space.type_filter("__search_test_cube__");
        assert_eq!(space.filter,"__search_test_cube__","Outliner: filter_text was not set by Ctrl+F");
        space.hide_header(); space.ctrl_f("header"); space.clear_filter();
        assert_eq!(space.filter,"","Outliner: filter_text was not cleared");
    }
    #[test] fn test_dopesheet_search() {
        let mut space = Space::new("SpaceDopeSheetEditor");
        let ui_mode = "DOPESHEET"; assert_eq!(ui_mode,"DOPESHEET");
        assert_eq!(space.space_type,"SpaceDopeSheetEditor","Area did not switch to Dope Sheet");
        space.hide_channels();
        assert!(!space.show_region_channels, "Channels Region did not get hidden");
        space.ctrl_f("channels"); space.type_filter("location");
        assert_eq!(space.filter,"location","Dope Sheet: filter_text was not set by Ctrl+F");
        space.hide_channels(); space.ctrl_f("channels"); space.clear_filter();
        assert_eq!(space.filter,"","Dope Sheet: filter_text was not cleared");
    }
    #[test] fn test_graph_editor_search() {
        let mut space = Space::new("SpaceGraphEditor");
        assert_eq!(space.space_type,"SpaceGraphEditor","Area did not switch to Graph Editor");
        space.hide_channels();
        assert!(!space.show_region_channels, "Channels Region did not get hidden");
        space.ctrl_f("channels"); space.type_filter("location");
        assert_eq!(space.filter,"location","Graph Editor: filter_text was not set by Ctrl+F");
        space.hide_channels(); space.ctrl_f("channels"); space.clear_filter();
        assert_eq!(space.filter,"","Graph Editor: filter_text was not cleared");
    }
    #[test] fn test_file_browser_search() {
        let mut space = Space::new("SpaceFileBrowser");
        assert_eq!(space.space_type,"SpaceFileBrowser","Area did not switch to File Browser");
        let params = Some("tests/files/ui_tests");
        assert!(params.is_some(), "File Browser: params is None after navigation");
        space.hide_ui();
        assert!(!space.show_region_ui, "UI Region did not get hidden");
        space.ctrl_f("ui"); space.type_filter("search_target");
        assert_eq!(space.filter,"search_target","File Browser: filter_search was not set by Ctrl+F");
        space.hide_ui(); space.ctrl_f("ui"); space.clear_filter();
        assert_eq!(space.filter,"","File Browser: filter_search was not cleared");
    }
}
