//! Rust equivalent of upstream `wm_menu_type.cc`: menu-type registry.
//! This registry owns its menu types; freeing runs each `rna_ext.free`.

pub const ORIGINAL_PATH: &str = "source/blender/windowmanager/intern/wm_menu_type.cc";
pub const ORIGINAL_LINES: u32 = 125;
pub const STATUS: &str = "written";

pub const MENU_TYPE_RESERVE: usize = 512;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MenuType {
    pub idname: String,
    pub label: String,
    pub description: Option<String>,
    pub translation_context: String,
    /// Non-empty tags the menu to a workspace owner id.
    pub owner_id: String,
    /// Stand-in for `rna_ext.data` presence; freed via recorded action.
    pub has_rna_ext_data: bool,
    /// Stand-in poll result; `None` means no poll callback (always passes).
    pub poll_result: Option<bool>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchVisit {
    pub text: String,
    pub info: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MenuAction {
    RnaExtFree { idname: String },
    Delete { idname: String },
}

/// Context stand-in for poll: workspace owner ids present.
#[derive(Clone, Debug, Default)]
pub struct PollContext {
    pub workspace_owner_ids: Vec<String>,
}

#[derive(Clone, Debug, Default)]
pub struct MenuTypeRegistry {
    types: Vec<MenuType>,
    pub reserved: usize,
    pub log: Vec<String>,
    pub actions: Vec<MenuAction>,
}

impl MenuTypeRegistry {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn init(&mut self) {
        self.reserved = MENU_TYPE_RESERVE;
    }
    pub fn len(&self) -> usize {
        self.types.len()
    }
    pub fn is_empty(&self) -> bool {
        self.types.is_empty()
    }
    pub fn registered(&self) -> &[MenuType] {
        &self.types
    }
    pub fn find(&mut self, idname: &str, quiet: bool) -> Option<&MenuType> {
        if !idname.is_empty() {
            if let Some(mt) = self.types.iter().find(|mt| mt.idname == idname) {
                return Some(mt);
            }
        }
        if !quiet {
            self.log.push(format!("search for unknown menutype {idname}"));
        }
        None
    }
    pub fn add(&mut self, mt: MenuType) -> bool {
        // Upstream asserts description is null or non-empty.
        debug_assert!(mt.description.as_deref().is_none_or(|d| !d.is_empty()));
        if !self.types.iter().any(|t| t.idname == mt.idname) {
            self.types.push(mt);
        }
        true
    }
    /// Remove and delete one menu (upstream asserts it was registered).
    pub fn freelink(&mut self, idname: &str) -> bool {
        match self.types.iter().position(|t| t.idname == idname) {
            Some(i) => {
                let mt = self.types.remove(i);
                self.actions.push(MenuAction::Delete { idname: mt.idname });
                true
            }
            None => false,
        }
    }
    pub fn free_all(&mut self) {
        for mt in self.types.drain(..) {
            if mt.has_rna_ext_data {
                self.actions.push(MenuAction::RnaExtFree { idname: mt.idname.clone() });
            }
            self.actions.push(MenuAction::Delete { idname: mt.idname });
        }
    }
    pub fn poll(&self, ctx: &PollContext, mt: &MenuType) -> bool {
        if !mt.owner_id.is_empty()
            && !ctx.workspace_owner_ids.iter().any(|o| o == &mt.owner_id)
        {
            return false;
        }
        mt.poll_result.unwrap_or(true)
    }
    pub fn idname_visit_for_search(&self, mut visit: impl FnMut(SearchVisit)) {
        for mt in &self.types {
            visit(SearchVisit { text: mt.idname.clone(), info: mt.label.clone() });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn mt(id: &str) -> MenuType {
        MenuType { idname: id.into(), label: id.into(), ..Default::default() }
    }
    #[test]
    fn registry_and_poll() {
        let mut r = MenuTypeRegistry::new();
        r.init();
        assert_eq!(r.reserved, 512);
        let mut tagged = mt("VIEW3D_MT_mesh_add");
        tagged.owner_id = "addon.x".into();
        tagged.has_rna_ext_data = true;
        assert!(r.add(tagged));
        assert!(r.add(mt("TOPBAR_MT_file")));
        assert_eq!(r.len(), 2);
        let ctx = PollContext::default();
        assert!(!r.poll(&ctx, &r.registered()[0].clone()));
        let ctx = PollContext { workspace_owner_ids: vec!["addon.x".into()] };
        assert!(r.poll(&ctx, &r.registered()[0].clone()));
        assert!(r.find("", false).is_none());
        assert_eq!(r.log.len(), 1);
        let mut seen = Vec::new();
        r.idname_visit_for_search(|v| seen.push((v.text, v.info)));
        assert_eq!(seen.len(), 2);
        assert!(r.freelink("TOPBAR_MT_file"));
        assert!(!r.freelink("TOPBAR_MT_file"));
        r.free_all();
        assert!(r.is_empty());
        assert!(r.actions.contains(&MenuAction::RnaExtFree {
            idname: "VIEW3D_MT_mesh_add".into()
        }));
    }
}
