//! Tool-system API over stand-in records: each workspace holds one
//! active tool reference per (space type, mode) key, with runtime
//! state, per-tool properties and a last-used-brush memory. Paint,
//! brush and RNA effects are recorded actions.

use std::collections::BTreeMap;

pub const ORIGINAL_PATH: &str = "source/blender/windowmanager/WM_toolsystem.hh";
pub const ORIGINAL_LINES: u32 = 169;
pub const STATUS: &str =
    "written-partial: paint/brush activation and RNA property effects recorded, not performed";

/// Space types (`eSpace_Type` values used by the masks below).
pub mod space_type {
    pub const EMPTY: i32 = 0;
    pub const VIEW3D: i32 = 1;
    pub const IMAGE: i32 = 6;
    pub const SEQ: i32 = 8;
    pub const NODE: i32 = 16;
}

/// Spaces that participate in the tool system.
pub const WM_TOOLSYSTEM_SPACE_MASK: u32 = (1 << space_type::IMAGE)
    | (1 << space_type::NODE)
    | (1 << space_type::VIEW3D)
    | (1 << space_type::SEQ);

/// Space types that define their own mode.
pub const WM_TOOLSYSTEM_SPACE_MASK_MODE_FROM_SPACE: u32 =
    (1 << space_type::IMAGE) | (1 << space_type::SEQ);

pub fn space_has_toolsystem(space: i32) -> bool {
    space >= 0 && space < 32 && WM_TOOLSYSTEM_SPACE_MASK & (1u32 << space) != 0
}

pub fn space_defines_own_mode(space: i32) -> bool {
    space >= 0 && space < 32 && WM_TOOLSYSTEM_SPACE_MASK_MODE_FROM_SPACE & (1u32 << space) != 0
}

/// Category of an active tool: space type plus mode.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BToolKey {
    pub space_type: i32,
    pub mode: i32,
}

impl BToolKey {
    pub fn new(space_type: i32, mode: i32) -> Self {
        Self { space_type, mode }
    }
}

/// A tool reference stored in a workspace.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BToolRef {
    pub idname: String,
    /// Operator / gizmo-group idname the properties belong to.
    pub properties_owner: Option<String>,
    /// Tool properties (stand-in for the IDProperty group).
    pub properties: BTreeMap<String, String>,
    pub has_custom_cursor: bool,
    pub is_brush_tool: bool,
}

/// Runtime-only tool state (not saved).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BToolRefRuntime {
    pub idname: String,
    pub keymap_id: u64,
    pub gizmo_group_idname: Option<String>,
    pub cursor: i32,
}

/// Weak reference to a brush asset.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AssetWeakReference {
    pub library_id: u64,
    pub relative_asset_path: String,
}

/// Tool-system state for one workspace, plus recorded actions.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ToolSystem {
    pub refs: BTreeMap<BToolKey, BToolRef>,
    pub runtime: BTreeMap<BToolKey, BToolRefRuntime>,
    /// Tools available per key, in cycle order.
    pub available: BTreeMap<BToolKey, Vec<String>>,
    /// Last activated brush asset per (brush type, paint mode).
    pub last_brush_asset: BTreeMap<(i32, i32), AssetWeakReference>,
    pub actions: Vec<String>,
}

impl ToolSystem {
    pub fn register_tools(&mut self, tkey: BToolKey, idnames: &[&str]) {
        self.available
            .insert(tkey, idnames.iter().map(|s| s.to_string()).collect());
    }

    pub fn ref_find(&self, tkey: &BToolKey) -> Option<&BToolRef> {
        self.refs.get(tkey)
    }

    /// Ensure a ref exists; returns true when one was created.
    pub fn ref_ensure(&mut self, tkey: &BToolKey) -> bool {
        if self.refs.contains_key(tkey) {
            return false;
        }
        let first = self
            .available
            .get(tkey)
            .and_then(|tools| tools.first().cloned())
            .unwrap_or_default();
        self.refs.insert(*tkey, BToolRef { idname: first, ..Default::default() });
        true
    }

    /// Set the active tool by idname. With `cycle`, selecting the
    /// already-active tool advances to the next tool in its group
    /// (tools sharing the prefix before the last `.`); returns the
    /// resulting idname, or `None` for an unknown tool.
    pub fn ref_set_by_id_ex(
        &mut self,
        tkey: &BToolKey,
        name: &str,
        cycle: bool,
    ) -> Option<String> {
        let tools = self.available.get(tkey)?.clone();
        if !tools.iter().any(|t| t == name) {
            return None;
        }
        let current = self.refs.get(tkey).map(|r| r.idname.clone());
        let chosen = if cycle && current.as_deref() == Some(name) {
            let group = name.rsplit_once('.').map(|(g, _)| g).unwrap_or(name);
            let group_tools: Vec<&String> = tools
                .iter()
                .filter(|t| t.rsplit_once('.').map(|(g, _)| g).unwrap_or(t) == group)
                .collect();
            if group_tools.len() > 1 {
                let pos = group_tools.iter().position(|t| *t == name).unwrap_or(0);
                group_tools[(pos + 1) % group_tools.len()].clone()
            } else {
                name.to_string()
            }
        } else {
            name.to_string()
        };
        let entry = self.refs.entry(*tkey).or_default();
        entry.idname = chosen.clone();
        self.actions.push(format!("tool_set({},{}):{chosen}", tkey.space_type, tkey.mode));
        Some(chosen)
    }

    pub fn runtime_find(&self, tkey: &BToolKey) -> Option<&BToolRefRuntime> {
        self.runtime.get(tkey)
    }

    /// Activate a brush and switch to its tool when needed; records
    /// the paint-brush set and remembers the brush for the tool.
    pub fn activate_brush_and_tool(
        &mut self,
        tkey: &BToolKey,
        brush_name: &str,
        brush_type: i32,
        paint_mode: i32,
        tool_for_brush: Option<&str>,
    ) -> bool {
        if brush_name.is_empty() {
            return false;
        }
        if let Some(tool) = tool_for_brush {
            if self.ref_find(tkey).map(|r| r.idname.as_str()) != Some(tool) {
                if self.ref_set_by_id_ex(tkey, tool, false).is_none() {
                    return false;
                }
            }
        }
        self.last_brush_asset.insert(
            (brush_type, paint_mode),
            AssetWeakReference {
                library_id: 0,
                relative_asset_path: brush_name.to_string(),
            },
        );
        self.actions.push(format!("paint_brush_set:{brush_name}"));
        true
    }

    pub fn last_brush_asset_from_brush_type(
        &self,
        brush_type: i32,
        paint_mode: i32,
    ) -> Option<&AssetWeakReference> {
        self.last_brush_asset.get(&(brush_type, paint_mode))
    }

    pub fn unlink(&mut self, tkey: &BToolKey) {
        self.runtime.remove(tkey);
        self.actions.push(format!("tool_unlink({}, {})", tkey.space_type, tkey.mode));
    }

    pub fn refresh(&mut self, tkey: &BToolKey) {
        self.actions.push(format!("tool_refresh({}, {})", tkey.space_type, tkey.mode));
    }

    pub fn reinit(&mut self, tkey: &BToolKey) {
        self.unlink(tkey);
        self.refresh(tkey);
    }

    pub fn unlink_all(&mut self) {
        let keys: Vec<BToolKey> = self.refs.keys().copied().collect();
        for key in keys {
            self.unlink(&key);
        }
    }

    pub fn refresh_all(&mut self) {
        let keys: Vec<BToolKey> = self.refs.keys().copied().collect();
        for key in keys {
            self.refresh(&key);
        }
    }

    pub fn reinit_all(&mut self) {
        let keys: Vec<BToolKey> = self.refs.keys().copied().collect();
        for key in keys {
            self.reinit(&key);
        }
    }

    /// Copy runtime state back into the stored ref.
    pub fn ref_set_from_runtime(&mut self, tkey: &BToolKey, idname: &str) {
        if let Some(rt) = self.runtime.get(tkey).cloned() {
            let entry = self.refs.entry(*tkey).or_default();
            entry.idname = if idname.is_empty() { rt.idname } else { idname.to_string() };
        }
    }

    /// Sync the ref with the context's active tool (brush tools keep
    /// their real state outside the tool system).
    pub fn ref_sync_from_context(&mut self, tkey: &BToolKey, active_idname: &str) {
        if !active_idname.is_empty() {
            self.refs.entry(*tkey).or_default().idname = active_idname.to_string();
        }
    }

    pub fn init(&mut self) {
        self.actions.push("toolsystem_init".to_string());
    }

    /// Message-bus notify handler: tag the tool for refresh.
    pub fn do_msg_notify_tag_refresh(&mut self, tkey: &BToolKey) {
        self.refresh(tkey);
    }

    // Tool properties (IDProperty stand-in).

    pub fn ref_properties_get(&self, tkey: &BToolKey) -> Option<&BTreeMap<String, String>> {
        let tref = self.refs.get(tkey)?;
        if tref.properties.is_empty() && tref.properties_owner.is_none() {
            None
        } else {
            Some(&tref.properties)
        }
    }

    pub fn ref_properties_ensure(&mut self, tkey: &BToolKey) -> &mut BTreeMap<String, String> {
        &mut self.refs.entry(*tkey).or_default().properties
    }

    /// Ensure properties for an operator/gizmo-group idname; switching
    /// owner resets the property set.
    pub fn ref_properties_ensure_ex(&mut self, tkey: &BToolKey, idname: &str) {
        let entry = self.refs.entry(*tkey).or_default();
        if entry.properties_owner.as_deref() != Some(idname) {
            entry.properties.clear();
            entry.properties_owner = Some(idname.to_string());
        }
    }

    pub fn ref_properties_get_ex(
        &self,
        tkey: &BToolKey,
        idname: &str,
    ) -> Option<&BTreeMap<String, String>> {
        let tref = self.refs.get(tkey)?;
        if tref.properties_owner.as_deref() == Some(idname) {
            Some(&tref.properties)
        } else {
            None
        }
    }

    /// Initialize keymap-facing properties from a source set.
    pub fn ref_properties_init_for_keymap(
        &mut self,
        tkey: &BToolKey,
        src: &BTreeMap<String, String>,
    ) {
        let dst = self.ref_properties_ensure(tkey);
        for (k, v) in src {
            dst.entry(k.clone()).or_insert_with(|| v.clone());
        }
    }

    pub fn active_tool_is_brush(&self, tkey: &BToolKey) -> bool {
        self.refs.get(tkey).map(|r| r.is_brush_tool).unwrap_or(false)
    }

    pub fn active_tool_has_custom_cursor(&self, tkey: &BToolKey) -> bool {
        self.refs.get(tkey).map(|r| r.has_custom_cursor).unwrap_or(false)
    }

    /// Refresh the active tool for one area; true when it changed.
    pub fn refresh_screen_area(&mut self, tkey: &BToolKey, mode: i32) -> bool {
        if tkey.mode == mode {
            return false;
        }
        let new_key = BToolKey::new(tkey.space_type, mode);
        self.ref_ensure(&new_key);
        self.refresh(&new_key);
        true
    }

    pub fn refresh_active(&mut self) {
        self.actions.push("toolsystem_refresh_active".to_string());
    }
    pub fn refresh_screen_window(&mut self) {
        self.refresh_all();
    }
    pub fn refresh_screen_all(&mut self) {
        self.refresh_all();
    }
}

/// Mode for a space type: spaces defining their own mode return the
/// supplied space mode, others the object/edit mode of the context.
pub fn mode_from_spacetype(space: i32, space_mode: i32, context_mode: i32) -> Option<i32> {
    if !space_has_toolsystem(space) {
        return None;
    }
    Some(if space_defines_own_mode(space) { space_mode } else { context_mode })
}

/// Tool key from context values; false when the space has no tools.
pub fn key_from_context(space: i32, space_mode: i32, context_mode: i32) -> Option<BToolKey> {
    mode_from_spacetype(space, space_mode, context_mode).map(|mode| BToolKey::new(space, mode))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn masks_and_keys() {
        assert!(space_has_toolsystem(space_type::VIEW3D));
        assert!(space_has_toolsystem(space_type::NODE));
        assert!(!space_has_toolsystem(space_type::EMPTY));
        assert!(space_defines_own_mode(space_type::IMAGE));
        assert!(!space_defines_own_mode(space_type::VIEW3D));
        assert_eq!(key_from_context(space_type::VIEW3D, 9, 3), Some(BToolKey::new(1, 3)));
        assert_eq!(key_from_context(space_type::IMAGE, 9, 3), Some(BToolKey::new(6, 9)));
        assert_eq!(key_from_context(space_type::EMPTY, 9, 3), None);
    }

    #[test]
    fn set_cycle_and_brush() {
        let key = BToolKey::new(space_type::VIEW3D, 0);
        let mut ts = ToolSystem::default();
        ts.register_tools(key, &["builtin.select_box", "builtin.select_circle", "builtin.move"]);
        assert!(ts.ref_ensure(&key));
        assert!(!ts.ref_ensure(&key));
        assert_eq!(ts.ref_find(&key).unwrap().idname, "builtin.select_box");
        // Cycling the active select tool advances within its group.
        assert_eq!(
            ts.ref_set_by_id_ex(&key, "builtin.select_box", true).as_deref(),
            Some("builtin.select_circle")
        );
        assert_eq!(ts.ref_set_by_id_ex(&key, "builtin.nope", false), None);
        assert!(ts.activate_brush_and_tool(&key, "Draw", 1, 0, Some("builtin.move")));
        assert_eq!(ts.ref_find(&key).unwrap().idname, "builtin.move");
        assert_eq!(
            ts.last_brush_asset_from_brush_type(1, 0).unwrap().relative_asset_path,
            "Draw"
        );
    }

    #[test]
    fn properties_owner_reset() {
        let key = BToolKey::new(space_type::VIEW3D, 0);
        let mut ts = ToolSystem::default();
        ts.ref_properties_ensure_ex(&key, "transform.translate");
        ts.ref_properties_ensure(&key).insert("value".into(), "1".into());
        assert!(ts.ref_properties_get_ex(&key, "transform.translate").is_some());
        ts.ref_properties_ensure_ex(&key, "transform.rotate");
        assert!(ts.ref_properties_get_ex(&key, "transform.translate").is_none());
        assert!(ts.ref_properties_get_ex(&key, "transform.rotate").unwrap().is_empty());
    }
}
