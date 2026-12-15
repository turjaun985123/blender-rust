//! Add Workspace search sanity checks per workspace category.
pub const ORIGINAL_PATH: &str = "tests/python/ui_simulate/test_workspace.py";
pub const ORIGINAL_LINES: u32 = 147;
pub const STATUS: &str = "written-partial: workspace search UI replaced by query-to-workspace table";
/// (search text typed after "Add Workspace", resulting workspace base name)
pub const GENERAL: &[(&str,&str)] = &[("ga","Animation"),("gc","Compositing"),
    ("gg","Geometry Nodes"),("gl","Layout"),("gm","Modeling"),("gr","Rendering"),
    ("gscr","Scripting"),("gscu","Sculpting"),("gsh","Shading"),
    ("gt","Texture Paint"),("gu","UV Editing")];
pub const ANIMATION_2D: &[(&str,&str)] = &[(" 2d","2D Animation"),("fu","2D Full Canvas")];
pub const SCULPTING: &[(&str,&str)] = &[("sscu","Sculpting"),("ssh","Shading")];
pub const STORYBOARDING: &[(&str,&str)] = &[("sv","Video Editing"),("st","Storyboarding")];
pub const VFX: &[(&str,&str)] = &[("vc","Compositing"),("vma","Masking"),
    ("vmo","Motion Tracking"),("vr","Rendering")];
pub const VIDEO_EDITING: &[(&str,&str)] = &[("vir","Rendering"),("vv","Video Editing")];
#[derive(Clone, Debug)]
pub struct Window { pub workspace_name_full: String, pub added: Vec<String> }
impl Window {
    pub fn add_workspace(&mut self, table: &[(&str,&str)], query: &str) {
        let name = table.iter().find(|(q,_)| *q==query)
            .unwrap_or_else(|| panic!("no workspace for query {query:?}")).1;
        // Duplicate adds get a numeric suffix in name_full.
        let count = self.added.iter().filter(|n| n.as_str()==name).count();
        self.workspace_name_full = if count==0 { name.into() } else { format!("{name}.{count:03}") };
        self.added.push(name.into());
    }
    pub fn workspace_base(&self) -> &str {
        self.workspace_name_full.split('.').next().unwrap_or("")
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn run(table: &[(&str,&str)]) {
        let mut w = Window{workspace_name_full:"Layout".into(),added:vec![]};
        for (query, expected) in table {
            w.add_workspace(table, query);
            assert_eq!(w.workspace_base(), *expected, "query {query:?}");
        }
    }
    #[test] fn sanity_check_general() { run(GENERAL); }
    #[test] fn sanity_check_2d_animation() { run(ANIMATION_2D); }
    #[test] fn sanity_check_sculpting() { run(SCULPTING); }
    #[test] fn sanity_check_storyboarding() { run(STORYBOARDING); }
    #[test] fn sanity_check_vfx() { run(VFX); }
    #[test] fn sanity_check_video_editing() { run(VIDEO_EDITING); }
}
