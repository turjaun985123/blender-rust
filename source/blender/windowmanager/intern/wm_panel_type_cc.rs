//! Rust equivalent of upstream `wm_panel_type.cc`: panel-type registry.
//! Unlike menus, this registry does not own the panel types (popups/popovers
//! only); removal/clear drop the registration, not the record's payload.

pub const ORIGINAL_PATH: &str = "source/blender/windowmanager/intern/wm_panel_type.cc";
pub const ORIGINAL_LINES: u32 = 94;
pub const STATUS: &str = "written";

/// Reserve size set from Blender's default setup (`WM_paneltype_init`).
pub const PANEL_TYPE_RESERVE: usize = 512;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PanelType {
    pub idname: String,
    pub label: String,
    pub translation_context: String,
    pub owner_id: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchVisit {
    pub text: String,
    pub info: String,
}

/// Insertion-ordered set keyed by `idname` (CustomIDVectorSet stand-in).
#[derive(Clone, Debug, Default)]
pub struct PanelTypeRegistry {
    types: Vec<PanelType>,
    pub reserved: usize,
    pub log: Vec<String>,
}

impl PanelTypeRegistry {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn init(&mut self) {
        self.reserved = PANEL_TYPE_RESERVE;
    }
    pub fn len(&self) -> usize {
        self.types.len()
    }
    pub fn is_empty(&self) -> bool {
        self.types.is_empty()
    }
    pub fn registered(&self) -> &[PanelType] {
        &self.types
    }
    /// Empty idname never matches; unknown logs unless `quiet`.
    pub fn find(&mut self, idname: &str, quiet: bool) -> Option<&PanelType> {
        if !idname.is_empty() {
            if let Some(pt) = self.types.iter().find(|pt| pt.idname == idname) {
                return Some(pt);
            }
        }
        if !quiet {
            self.log.push(format!("search for unknown paneltype {idname}"));
        }
        None
    }
    pub fn add(&mut self, pt: PanelType) -> bool {
        if !self.types.iter().any(|t| t.idname == pt.idname) {
            self.types.push(pt);
        }
        true
    }
    /// Returns whether it was registered (upstream asserts this).
    pub fn remove(&mut self, idname: &str) -> bool {
        match self.types.iter().position(|t| t.idname == idname) {
            Some(i) => {
                self.types.remove(i);
                true
            }
            None => false,
        }
    }
    pub fn clear(&mut self) {
        self.types.clear();
    }
    pub fn idname_visit_for_search(&self, mut visit: impl FnMut(SearchVisit)) {
        for pt in &self.types {
            visit(SearchVisit { text: pt.idname.clone(), info: pt.label.clone() });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn pt(id: &str) -> PanelType {
        PanelType { idname: id.into(), label: id.into(), ..Default::default() }
    }
    #[test]
    fn registry_flow() {
        let mut r = PanelTypeRegistry::new();
        r.init();
        assert_eq!(r.reserved, 512);
        assert!(r.add(pt("VIEW3D_PT_tools")));
        assert!(r.add(pt("VIEW3D_PT_tools"))); // set semantics: no duplicate
        assert_eq!(r.len(), 1);
        assert!(r.find("VIEW3D_PT_tools", false).is_some());
        assert!(r.find("", false).is_none());
        assert!(r.find("NOPE_PT_x", true).is_none());
        assert_eq!(r.log.len(), 1); // only the empty, non-quiet lookup logged
        let mut seen = Vec::new();
        r.idname_visit_for_search(|v| seen.push(v.text));
        assert_eq!(seen, ["VIEW3D_PT_tools"]);
        assert!(r.remove("VIEW3D_PT_tools"));
        assert!(!r.remove("VIEW3D_PT_tools"));
        r.add(pt("A_PT_b"));
        r.clear();
        assert!(r.is_empty());
    }
}
