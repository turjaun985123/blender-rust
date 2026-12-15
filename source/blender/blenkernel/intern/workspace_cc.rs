//! WorkSpace datablock lifecycle and layout/hook bookkeeping.
//!
//! Screens, scenes, windows and workspaces live in a local `Main`
//! arena and refer to each other by index; layouts carry stable ids
//! so hook relations survive list edits the way upstream pointers do.
//! Relation lists keep the most recently used entry at the head.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/workspace.cc";
pub const ORIGINAL_LINES: usize = 732;
pub const STATUS: &str = "written-partial: Main/ID allocation, screen copying, IDProperty tool properties, asset-library reference, viewer path and blend IO are local stand-ins; layout/relation/hook/tool/owner logic implemented";

/// Workspace flags, verified in `DNA_workspace_types.h`.
pub const WORKSPACE_USE_FILTER_BY_ORIGIN: i32 = 1 << 1;
pub const WORKSPACE_USE_PIN_SCENE: i32 = 1 << 2;
pub const WORKSPACE_SYNC_SCENE_TIME: i32 = 1 << 3;
pub const WORKSPACE_USE_STRIP_SCENE_RANGE_FOR_PLAYBACK: i32 = 1 << 4;

/// Copy flag: duplicate screens instead of reusing them.
pub const LIB_ID_COPY_SCREEN: i32 = 1 << 0;
pub const LIB_ID_CREATE_NO_MAIN: i32 = 1 << 1;

pub type LayoutId = u64;
pub type HookId = usize;

#[derive(Debug, Clone, PartialEq)]
pub struct Screen {
    pub name: String,
    pub users: i32,
    pub winid: i32,
    pub temp: bool,
    pub freed: bool,
    /// For a full-screen temporary screen, the screen to restore.
    pub fullscreen_restore: Option<usize>,
}

impl Screen {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            users: 0,
            winid: 0,
            temp: false,
            freed: false,
            fullscreen_restore: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct WorkSpaceLayout {
    pub id: LayoutId,
    pub screen: Option<usize>,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct WorkSpaceDataRelation {
    /// Hook (window) this relation belongs to; restored after reading.
    pub parent: Option<HookId>,
    pub parentid: i32,
    /// Layout remembered for that hook in this workspace.
    pub value: Option<LayoutId>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ToolRef {
    pub idname: String,
    pub space_type: i32,
    pub mode: i32,
    pub properties: Option<String>,
    pub has_runtime: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct WorkSpace {
    pub name: String,
    pub users: i32,
    pub tag: i32,
    pub linked: bool,
    pub layouts: Vec<WorkSpaceLayout>,
    pub hook_layout_relations: Vec<WorkSpaceDataRelation>,
    pub owner_ids: Vec<String>,
    pub tools: Vec<ToolRef>,
    pub pin_scene: Option<usize>,
    pub sequencer_scene: Option<usize>,
    pub object_mode: i32,
    pub flags: i32,
    pub order: i32,
    pub status: Vec<String>,
    pub asset_library_ref: String,
    pub viewer_path: Vec<String>,
}

impl WorkSpace {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            users: 0,
            tag: 0,
            linked: false,
            layouts: Vec::new(),
            hook_layout_relations: Vec::new(),
            owner_ids: Vec::new(),
            tools: Vec::new(),
            pin_scene: None,
            sequencer_scene: None,
            object_mode: 0,
            flags: 0,
            order: 0,
            status: Vec::new(),
            asset_library_ref: "default".to_string(),
            viewer_path: Vec::new(),
        }
    }

    fn layout_index(&self, id: LayoutId) -> Option<usize> {
        self.layouts.iter().position(|layout| layout.id == id)
    }
    pub fn layout(&self, id: LayoutId) -> Option<&WorkSpaceLayout> {
        self.layouts.iter().find(|layout| layout.id == id)
    }

    /// Release owned lists and tools; screen user counts are handled
    /// by layout removal before this is called for a full delete.
    pub fn free_data(&mut self) {
        self.hook_layout_relations.clear();
        self.owner_ids.clear();
        self.layouts.clear();
        self.tools.clear();
        self.status.clear();
        self.viewer_path.clear();
    }

    pub fn status_clear(&mut self) {
        self.status.clear();
        self.status.shrink_to_fit();
    }

    /// Visit referenced IDs with their link kind: scenes are weak,
    /// layout screens are user-counted.
    pub fn foreach_id<F: FnMut(&'static str, usize, bool)>(&self, mut visit: F) {
        if let Some(scene) = self.pin_scene {
            visit("pin_scene", scene, false);
        }
        if let Some(scene) = self.sequencer_scene {
            visit("sequencer_scene", scene, false);
        }
        for layout in &self.layouts {
            if let Some(screen) = layout.screen {
                visit("layout_screen", screen, true);
            }
        }
    }

    /// Owner filtering only applies when enabled and an owner is given.
    pub fn owner_id_check(&self, owner_id: &str) -> bool {
        if owner_id.is_empty() || self.flags & WORKSPACE_USE_FILTER_BY_ORIGIN == 0 {
            return true;
        }
        self.owner_ids.iter().any(|name| name == owner_id)
    }

    /// Rename tool ids through an exact-match table, optionally only
    /// for tools whose idname carries a given prefix (the prefix is
    /// kept, the suffix is what gets replaced).
    pub fn tool_id_replace_table(
        &mut self,
        space_type: i32,
        mode: i32,
        idname_prefix_skip: Option<&str>,
        replace_table: &[(&str, &str)],
    ) {
        for tool in &mut self.tools {
            if tool.space_type != space_type || tool.mode != mode {
                continue;
            }
            let suffix = match idname_prefix_skip {
                Some(prefix) => match tool.idname.strip_prefix(prefix) {
                    Some(rest) => rest.to_string(),
                    None => continue,
                },
                None => tool.idname.clone(),
            };
            if let Some((_, replacement)) =
                replace_table.iter().find(|(from, _)| *from == suffix)
            {
                tool.idname = format!("{}{}", idname_prefix_skip.unwrap_or(""), replacement);
            }
        }
    }

    pub fn tool_remove(&mut self, index: usize) -> Option<ToolRef> {
        if index < self.tools.len() {
            Some(self.tools.remove(index))
        } else {
            None
        }
    }

    /// Blocks written for this workspace, in upstream order.
    pub fn blend_write_blocks(&self) -> Vec<&'static str> {
        let mut blocks = vec!["workspace", "id", "layouts", "relations", "owner_ids", "tools"];
        if self.tools.iter().any(|tool| tool.properties.is_some()) {
            blocks.push("tool_properties");
        }
        blocks.push("viewer_path");
        blocks
    }

    /// Clean up after blend reading: relations pointing at layouts
    /// this workspace does not own are dropped, tool runtime state is
    /// reset, and a linked workspace loses its pinned scene.
    pub fn blend_read_data_cleanup(&mut self) {
        let layout_ids: Vec<LayoutId> = self.layouts.iter().map(|layout| layout.id).collect();
        self.hook_layout_relations.retain(|relation| {
            relation.value.map(|id| layout_ids.contains(&id)).unwrap_or(false)
        });
        for tool in &mut self.tools {
            tool.has_runtime = false;
        }
        if self.linked {
            self.pin_scene = None;
        }
        if self.users == 0 {
            self.users = 1;
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct WorkSpaceInstanceHook {
    pub active: Option<usize>,
    pub act_layout: Option<LayoutId>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Window {
    pub winid: i32,
    pub hook: HookId,
}

#[derive(Debug, Default)]
pub struct Main {
    pub workspaces: Vec<WorkSpace>,
    pub screens: Vec<Screen>,
    pub scenes: Vec<String>,
    pub windows: Vec<Window>,
    pub hooks: Vec<WorkSpaceInstanceHook>,
    next_layout_id: LayoutId,
    pub background: bool,
}

impl Main {
    pub fn new() -> Self {
        Self::default()
    }

    fn alloc_layout_id(&mut self) -> LayoutId {
        self.next_layout_id += 1;
        self.next_layout_id
    }

    pub fn screen_add(&mut self, name: &str) -> usize {
        self.screens.push(Screen::new(name));
        self.screens.len() - 1
    }

    /// Create a workspace with a real (non-zero) user count.
    pub fn workspace_add(&mut self, name: &str) -> usize {
        let mut workspace = WorkSpace::new(name);
        if workspace.users == 0 {
            workspace.users = 1;
        }
        self.workspaces.push(workspace);
        self.workspaces.len() - 1
    }

    pub fn workspace_remove(&mut self, workspace_index: usize) {
        let layout_ids: Vec<LayoutId> =
            self.workspaces[workspace_index].layouts.iter().map(|layout| layout.id).collect();
        for id in layout_ids {
            self.workspace_layout_remove(workspace_index, id);
        }
        self.workspaces[workspace_index].free_data();
        self.workspaces[workspace_index].users = 0;
    }

    /// Copy a workspace.  With `LIB_ID_COPY_SCREEN` each layout gets a
    /// duplicated screen; otherwise layouts reuse the source screens
    /// (only valid in no-main copying).  Tools and relations are not
    /// carried over.
    pub fn workspace_copy(&mut self, src_index: usize, flag: i32) -> usize {
        let src = self.workspaces[src_index].clone();
        let dst_index = self.workspace_add(&src.name);
        {
            let dst = &mut self.workspaces[dst_index];
            dst.flags = src.flags;
            dst.pin_scene = src.pin_scene;
            dst.sequencer_scene = src.sequencer_scene;
            dst.object_mode = src.object_mode;
            dst.order = src.order;
            dst.owner_ids = src.owner_ids.clone();
            dst.tools.clear();
            dst.hook_layout_relations.clear();
            dst.layouts.clear();
        }
        for layout in &src.layouts {
            if flag & LIB_ID_COPY_SCREEN != 0 {
                self.workspace_layout_add_from_layout(dst_index, src_index, layout.id, flag);
            } else {
                debug_assert!(flag & LIB_ID_CREATE_NO_MAIN != 0);
                if let Some(screen) = layout.screen {
                    self.workspace_layout_add(dst_index, screen, &layout.name);
                }
            }
        }
        dst_index
    }

    fn layout_name_set(&mut self, workspace_index: usize, layout_id: LayoutId, new_name: &str) {
        let workspace = &mut self.workspaces[workspace_index];
        let base = if new_name.is_empty() { "Layout" } else { new_name };
        let taken = |candidate: &str, workspace: &WorkSpace| {
            workspace
                .layouts
                .iter()
                .any(|layout| layout.id != layout_id && layout.name == candidate)
        };
        let mut candidate = base.to_string();
        let mut counter = 1;
        while taken(&candidate, workspace) {
            candidate = format!("{base}.{counter:03}");
            counter += 1;
        }
        if let Some(layout) = workspace.layouts.iter_mut().find(|layout| layout.id == layout_id) {
            layout.name = candidate;
        }
    }

    pub fn workspace_layout_name_set(
        &mut self,
        workspace_index: usize,
        layout_id: LayoutId,
        new_name: &str,
    ) {
        self.layout_name_set(workspace_index, layout_id, new_name);
    }

    fn screen_is_used(&self, screen: usize) -> bool {
        self.workspaces
            .iter()
            .any(|workspace| workspace.layouts.iter().any(|layout| layout.screen == Some(screen)))
    }

    pub fn workspace_layout_add(
        &mut self,
        workspace_index: usize,
        screen: usize,
        name: &str,
    ) -> LayoutId {
        debug_assert!(!self.screen_is_used(screen));
        self.screens[screen].users += 1;
        let id = self.alloc_layout_id();
        self.workspaces[workspace_index].layouts.push(WorkSpaceLayout {
            id,
            screen: Some(screen),
            name: String::new(),
        });
        self.layout_name_set(workspace_index, id, name);
        id
    }

    /// Duplicate a layout into another workspace, copying its screen.
    /// A full-screen temporary screen resolves to its restore screen.
    pub fn workspace_layout_add_from_layout(
        &mut self,
        dst_workspace: usize,
        src_workspace: usize,
        src_layout: LayoutId,
        _id_copy_flags: i32,
    ) -> Option<LayoutId> {
        let layout = self.workspaces[src_workspace].layout(src_layout)?.clone();
        let mut screen_src = layout.screen?;
        if let Some(restore) = self.screens[screen_src].fullscreen_restore {
            if restore != screen_src {
                screen_src = restore;
            }
        }
        let screen_copy = self.screens[screen_src].clone();
        self.screens.push(Screen { users: 0, ..screen_copy });
        let screen_dst = self.screens.len() - 1;
        Some(self.workspace_layout_add(dst_workspace, screen_dst, &layout.name))
    }

    pub fn workspace_layout_remove(&mut self, workspace_index: usize, layout_id: LayoutId) {
        let workspace = &mut self.workspaces[workspace_index];
        if let Some(position) = workspace.layout_index(layout_id) {
            let layout = workspace.layouts.remove(position);
            if let Some(screen) = layout.screen {
                self.screens[screen].users -= 1;
                if self.screens[screen].users <= 0 {
                    self.screens[screen].freed = true;
                }
            }
        }
    }

    fn layout_find_exec(&self, workspace_index: usize, screen: usize) -> Option<LayoutId> {
        self.workspaces[workspace_index]
            .layouts
            .iter()
            .find(|layout| layout.screen == Some(screen))
            .map(|layout| layout.id)
    }

    pub fn workspace_layout_find(&self, workspace_index: usize, screen: usize) -> Option<LayoutId> {
        // Upstream prints a diagnostic when this unexpectedly fails.
        self.layout_find_exec(workspace_index, screen)
    }

    pub fn workspace_layout_find_global(&self, screen: usize) -> Option<(usize, LayoutId)> {
        for (index, _) in self.workspaces.iter().enumerate() {
            if let Some(layout) = self.layout_find_exec(index, screen) {
                return Some((index, layout));
            }
        }
        None
    }

    /// Walk layouts circularly from `start`; stop and return the
    /// layout for which `callback` returns false.
    pub fn workspace_layout_iter_circular<F: FnMut(&WorkSpaceLayout) -> bool>(
        &self,
        workspace_index: usize,
        start: LayoutId,
        backward: bool,
        mut callback: F,
    ) -> Option<LayoutId> {
        let layouts = &self.workspaces[workspace_index].layouts;
        if layouts.is_empty() {
            return None;
        }
        let start_index = layouts.iter().position(|layout| layout.id == start).unwrap_or(0);
        for step in 0..layouts.len() {
            let index = if backward {
                (start_index + layouts.len() - step) % layouts.len()
            } else {
                (start_index + step) % layouts.len()
            };
            if !callback(&layouts[index]) {
                return Some(layouts[index].id);
            }
        }
        None
    }

    /// Create a hook remembering each workspace's first layout.
    pub fn workspace_instance_hook_create(&mut self, winid: i32) -> HookId {
        self.hooks.push(WorkSpaceInstanceHook { active: None, act_layout: None });
        let hook = self.hooks.len() - 1;
        for workspace_index in 0..self.workspaces.len() {
            if let Some(first) = self.workspaces[workspace_index].layouts.first() {
                let layout_id = first.id;
                self.workspace_active_layout_set(hook, winid, workspace_index, Some(layout_id));
            }
        }
        hook
    }

    pub fn workspace_instance_hook_free(&mut self, hook: HookId) {
        debug_assert!(!self.workspaces.is_empty() || self.background);
        for workspace in &mut self.workspaces {
            workspace.hook_layout_relations.retain(|relation| relation.parent != Some(hook));
        }
        if hook < self.hooks.len() {
            self.hooks[hook] = WorkSpaceInstanceHook { active: None, act_layout: None };
        }
    }

    pub fn workspace_active_get(&self, hook: HookId) -> Option<usize> {
        self.hooks.get(hook).and_then(|hook| hook.active)
    }

    pub fn workspace_active_set(&mut self, hook: HookId, workspace: Option<usize>) {
        self.hooks[hook].active = workspace;
        if let Some(workspace_index) = workspace {
            if let Some(layout) =
                relation_get_data_matching_parent(&self.workspaces[workspace_index], hook)
            {
                self.hooks[hook].act_layout = Some(layout);
            }
        }
    }

    pub fn workspace_active_layout_get(&self, hook: HookId) -> Option<LayoutId> {
        self.hooks.get(hook).and_then(|hook| hook.act_layout)
    }

    pub fn workspace_active_layout_for_workspace_get(
        &self,
        hook: HookId,
        workspace_index: usize,
    ) -> Option<LayoutId> {
        if self.hooks[hook].active == Some(workspace_index) {
            return self.hooks[hook].act_layout;
        }
        relation_get_data_matching_parent(&self.workspaces[workspace_index], hook)
    }

    pub fn workspace_active_layout_set(
        &mut self,
        hook: HookId,
        winid: i32,
        workspace_index: usize,
        layout: Option<LayoutId>,
    ) {
        self.hooks[hook].act_layout = layout;
        relation_ensure_updated(
            &mut self.workspaces[workspace_index].hook_layout_relations,
            hook,
            winid,
            layout,
        );
    }

    pub fn workspace_active_screen_get(&self, hook: HookId) -> Option<usize> {
        let layout_id = self.hooks.get(hook)?.act_layout?;
        let workspace_index = self.hooks[hook].active?;
        self.workspaces[workspace_index].layout(layout_id)?.screen
    }

    pub fn workspace_active_screen_set(
        &mut self,
        hook: HookId,
        winid: i32,
        workspace_index: usize,
        screen: usize,
    ) {
        let active = self.hooks[hook].active.unwrap_or(workspace_index);
        let layout = self.workspace_layout_find(active, screen);
        self.workspace_active_layout_set(hook, winid, workspace_index, layout);
    }

    /// Tag every workspace, then make sure each window's active
    /// workspace carries the tag as well.
    pub fn workspace_id_tag_all_visible(&mut self, tag: i32) {
        for workspace in &mut self.workspaces {
            workspace.tag |= tag;
        }
        let actives: Vec<usize> = self
            .windows
            .iter()
            .filter_map(|window| self.hooks.get(window.hook).and_then(|hook| hook.active))
            .collect();
        for workspace_index in actives {
            self.workspaces[workspace_index].tag |= tag;
        }
    }

    /// After lib-linking: restore relation parents from window ids,
    /// drop unresolved relations, and remove screen-less layouts (and
    /// temporary layouts when appending a linked workspace).
    pub fn workspace_blend_read_after_liblink(&mut self, workspace_index: usize) {
        let window_hooks: Vec<(i32, HookId)> =
            self.windows.iter().map(|window| (window.winid, window.hook)).collect();
        {
            let workspace = &mut self.workspaces[workspace_index];
            for relation in &mut workspace.hook_layout_relations {
                relation.parent = window_hooks
                    .iter()
                    .find(|(winid, _)| *winid == relation.parentid)
                    .map(|(_, hook)| *hook);
            }
            workspace.hook_layout_relations.retain(|relation| relation.parent.is_some());
        }
        let linked = self.workspaces[workspace_index].linked;
        let layout_ids: Vec<LayoutId> =
            self.workspaces[workspace_index].layouts.iter().map(|layout| layout.id).collect();
        for layout_id in layout_ids {
            let screen = self.workspaces[workspace_index].layout(layout_id).and_then(|l| l.screen);
            match screen {
                None => self.workspace_layout_remove(workspace_index, layout_id),
                Some(screen_index) if linked => {
                    self.screens[screen_index].winid = 0;
                    if self.screens[screen_index].temp {
                        self.workspace_layout_remove(workspace_index, layout_id);
                    }
                }
                _ => {}
            }
        }
    }
}

fn relation_add(
    relations: &mut Vec<WorkSpaceDataRelation>,
    parent: HookId,
    parentid: i32,
    value: Option<LayoutId>,
) {
    // Head insertion: recent relations are found first.
    relations.insert(0, WorkSpaceDataRelation { parent: Some(parent), parentid, value });
}

fn relation_ensure_updated(
    relations: &mut Vec<WorkSpaceDataRelation>,
    parent: HookId,
    parentid: i32,
    value: Option<LayoutId>,
) {
    if let Some(position) = relations.iter().position(|relation| relation.parentid == parentid) {
        let mut relation = relations.remove(position);
        relation.parent = Some(parent);
        relation.value = value;
        relations.insert(0, relation);
    } else {
        relation_add(relations, parent, parentid, value);
    }
}

fn relation_get_data_matching_parent(
    workspace: &WorkSpace,
    parent: HookId,
) -> Option<LayoutId> {
    workspace
        .hook_layout_relations
        .iter()
        .find(|relation| relation.parent == Some(parent))
        .and_then(|relation| relation.value)
}

pub fn workspace_relations_free(relations: &mut Vec<WorkSpaceDataRelation>) {
    relations.clear();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn main_with_workspace() -> (Main, usize, LayoutId, LayoutId) {
        let mut main = Main::new();
        let workspace = main.workspace_add("Layout WS");
        let screen_a = main.screen_add("A");
        let screen_b = main.screen_add("B");
        let layout_a = main.workspace_layout_add(workspace, screen_a, "First");
        let layout_b = main.workspace_layout_add(workspace, screen_b, "First");
        (main, workspace, layout_a, layout_b)
    }

    #[test]
    fn layout_names_are_made_unique() {
        let (main, workspace, layout_a, layout_b) = main_with_workspace();
        assert_eq!(main.workspaces[workspace].layout(layout_a).expect("a").name, "First");
        assert_eq!(main.workspaces[workspace].layout(layout_b).expect("b").name, "First.001");
        assert_eq!(main.screens[0].users, 1);
    }

    #[test]
    fn hook_remembers_layout_per_workspace() {
        let (mut main, workspace, layout_a, layout_b) = main_with_workspace();
        let hook = main.workspace_instance_hook_create(1);
        assert_eq!(main.workspace_active_layout_get(hook), Some(layout_a));
        main.workspace_active_set(hook, Some(workspace));
        main.workspace_active_layout_set(hook, 1, workspace, Some(layout_b));
        assert_eq!(main.workspace_active_layout_for_workspace_get(hook, workspace), Some(layout_b));
        // Relation was updated in place, not duplicated.
        assert_eq!(main.workspaces[workspace].hook_layout_relations.len(), 1);
        main.workspace_instance_hook_free(hook);
        assert!(main.workspaces[workspace].hook_layout_relations.is_empty());
    }

    #[test]
    fn find_global_and_circular_iteration() {
        let (main, workspace, layout_a, layout_b) = main_with_workspace();
        assert_eq!(main.workspace_layout_find_global(1), Some((workspace, layout_b)));
        assert_eq!(main.workspace_layout_find(workspace, 99), None);
        let mut seen = Vec::new();
        let stopped = main.workspace_layout_iter_circular(workspace, layout_b, false, |layout| {
            seen.push(layout.id);
            layout.id != layout_a
        });
        assert_eq!(seen, vec![layout_b, layout_a]);
        assert_eq!(stopped, Some(layout_a));
    }

    #[test]
    fn copy_duplicates_screens_and_drops_tools() {
        let (mut main, workspace, _, _) = main_with_workspace();
        main.workspaces[workspace].tools.push(ToolRef {
            idname: "tool".to_string(),
            space_type: 0,
            mode: 0,
            properties: None,
            has_runtime: true,
        });
        let copy = main.workspace_copy(workspace, LIB_ID_COPY_SCREEN);
        assert_eq!(main.workspaces[copy].layouts.len(), 2);
        assert!(main.workspaces[copy].tools.is_empty());
        // Copied layouts own distinct screens.
        assert_ne!(
            main.workspaces[copy].layouts[0].screen,
            main.workspaces[workspace].layouts[0].screen
        );
    }

    #[test]
    fn owner_check_and_tool_replace() {
        let mut workspace = WorkSpace::new("WS");
        assert!(workspace.owner_id_check("anything"));
        workspace.flags |= WORKSPACE_USE_FILTER_BY_ORIGIN;
        workspace.owner_ids.push("addon".to_string());
        assert!(workspace.owner_id_check("addon"));
        assert!(workspace.owner_id_check(""));
        assert!(!workspace.owner_id_check("other"));
        workspace.tools.push(ToolRef {
            idname: "builtin.select".to_string(),
            space_type: 1,
            mode: 2,
            properties: None,
            has_runtime: false,
        });
        workspace.tool_id_replace_table(
            1,
            2,
            Some("builtin."),
            &[("select", "box_select")],
        );
        assert_eq!(workspace.tools[0].idname, "builtin.box_select");
    }

    #[test]
    fn blend_cleanup_and_liblink() {
        let (mut main, workspace, layout_a, _) = main_with_workspace();
        main.workspaces[workspace].linked = true;
        main.workspaces[workspace].pin_scene = Some(0);
        main.workspaces[workspace].hook_layout_relations.push(WorkSpaceDataRelation {
            parent: None,
            parentid: 7,
            value: Some(layout_a),
        });
        main.workspaces[workspace].hook_layout_relations.push(WorkSpaceDataRelation {
            parent: None,
            parentid: 8,
            value: Some(9999),
        });
        main.workspaces[workspace].blend_read_data_cleanup();
        assert_eq!(main.workspaces[workspace].hook_layout_relations.len(), 1);
        assert_eq!(main.workspaces[workspace].pin_scene, None);
        // No window with id 7: relation is dropped after lib-link.
        main.workspace_blend_read_after_liblink(workspace);
        assert!(main.workspaces[workspace].hook_layout_relations.is_empty());
        assert_eq!(main.screens[0].winid, 0);
    }

    #[test]
    fn remove_workspace_frees_screens() {
        let (mut main, workspace, _, _) = main_with_workspace();
        main.workspace_remove(workspace);
        assert!(main.workspaces[workspace].layouts.is_empty());
        assert!(main.screens.iter().all(|screen| screen.freed));
    }
}
