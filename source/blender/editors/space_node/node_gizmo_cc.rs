//! Rust equivalent of upstream `node_gizmo.cc`: gizmo group type
//! definitions for backdrop/compositor widgets in the node editor.
//! Callback slots are modelled by name over a local stand-in type.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_node/node_gizmo.cc";
pub const ORIGINAL_LINES: u32 = 241;
pub const STATUS: &str = "written";

/// Gizmo group type flag: group persists across redraws (WM_types.hh).
pub const WM_GIZMOGROUPTYPE_PERSISTENT: u32 = 1 << 4; // WM_gizmo_types.hh
/// Generic drag-aware keymap setup shared by every group here.
pub const GENERIC_MAYBE_DRAG_KEYMAP: &str = "WM_gizmogroup_setup_keymap_generic_maybe_drag";

/// Stand-in for `wmGizmoGroupType` with named callback slots.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GizmoGroupType {
    pub name: &'static str,
    pub idname: &'static str,
    pub flag: u32,
    pub poll: Option<&'static str>,
    pub setup: Option<&'static str>,
    pub setup_keymap: Option<&'static str>,
    pub draw_prepare: Option<&'static str>,
    pub refresh: Option<&'static str>,
}

impl GizmoGroupType {
    fn persistent(name: &'static str, idname: &'static str) -> Self {
        Self {
            name,
            idname,
            flag: WM_GIZMOGROUPTYPE_PERSISTENT,
            setup_keymap: Some(GENERIC_MAYBE_DRAG_KEYMAP),
            ..Default::default()
        }
    }
    pub fn is_persistent(&self) -> bool {
        self.flag & WM_GIZMOGROUPTYPE_PERSISTENT != 0
    }
}

pub fn node_ggt_backdrop_transform() -> GizmoGroupType {
    let mut g = GizmoGroupType::persistent("Backdrop Transform Widget", "NODE_GGT_backdrop_transform");
    g.poll = Some("viewer_poll");
    g.setup = Some("viewer_setup");
    g.refresh = Some("viewer_refresh");
    g
}

pub fn node_ggt_backdrop_crop() -> GizmoGroupType {
    let mut g = GizmoGroupType::persistent("Backdrop Crop Widget", "NODE_GGT_backdrop_crop");
    g.poll = Some("crop_poll_space_node");
    g.setup = Some("crop_setup");
    g.draw_prepare = Some("crop_draw_prepare_space_node");
    g.refresh = Some("crop_refresh");
    g
}

pub fn node_ggt_backdrop_box_mask() -> GizmoGroupType {
    let mut g = GizmoGroupType::persistent("Backdrop Box Mask Widget", "NODE_GGT_backdrop_box_mask");
    g.poll = Some("box_mask_poll_space_node");
    g.setup = Some("box_mask_setup");
    g.draw_prepare = Some("bbox_draw_prepare_space_node");
    g.refresh = Some("box_mask_refresh");
    g
}

pub fn node_ggt_backdrop_ellipse_mask() -> GizmoGroupType {
    let mut g =
        GizmoGroupType::persistent("Backdrop Ellipse Mask Widget", "NODE_GGT_backdrop_ellipse_mask");
    g.poll = Some("ellipse_mask_poll_space_node");
    g.setup = Some("ellipse_mask_setup");
    g.draw_prepare = Some("bbox_draw_prepare_space_node");
    // Upstream reuses the box-mask refresh for the ellipse mask.
    g.refresh = Some("box_mask_refresh");
    g
}

pub fn node_ggt_backdrop_glare() -> GizmoGroupType {
    // Note: upstream idname drops the "backdrop_" infix for glare.
    let mut g = GizmoGroupType::persistent("Glare Widget", "NODE_GGT_glare");
    g.poll = Some("glare_poll_space_node");
    g.setup = Some("glare_setup");
    g.draw_prepare = Some("glare_draw_prepare_space_node");
    g.refresh = Some("glare_refresh");
    g
}

pub fn node_ggt_backdrop_corner_pin() -> GizmoGroupType {
    let mut g = GizmoGroupType::persistent("Corner Pin Widget", "NODE_GGT_backdrop_corner_pin");
    g.poll = Some("corner_pin_poll_space_node");
    g.setup = Some("corner_pin_setup");
    g.draw_prepare = Some("corner_pin_draw_prepare_space_node");
    g.refresh = Some("corner_pin_refresh");
    g
}

pub fn node_ggt_backdrop_split() -> GizmoGroupType {
    let mut g = GizmoGroupType::persistent("Split Widget", "NODE_GGT_backdrop_split");
    g.poll = Some("split_poll_space_node");
    g.setup = Some("split_setup");
    g.draw_prepare = Some("bbox_draw_prepare_space_node");
    g.refresh = Some("split_refresh");
    g
}

pub fn node_ggt_compositor_translate() -> GizmoGroupType {
    let mut g = GizmoGroupType::persistent("Translate Widget", "NODE_GGT_compositor_translate");
    g.poll = Some("translate_poll_space_node");
    g.setup = Some("translate_setup");
    g.draw_prepare = Some("bbox_draw_prepare_space_node");
    g.refresh = Some("translate_refresh");
    g
}

pub fn node_ggt_compositor_transform() -> GizmoGroupType {
    let mut g = GizmoGroupType::persistent("Transform Widget", "NODE_GGT_compositor_transform");
    g.poll = Some("transform_poll_space_node");
    g.setup = Some("transform_setup");
    g.draw_prepare = Some("bbox_draw_prepare_space_node");
    g.refresh = Some("transform_refresh");
    g
}

pub fn node_ggt_compositor_scale() -> GizmoGroupType {
    let mut g = GizmoGroupType::persistent("Scale Widget", "NODE_GGT_compositor_scale");
    g.poll = Some("scale_poll_space_node");
    g.setup = Some("scale_setup");
    g.draw_prepare = Some("bbox_draw_prepare_space_node");
    g.refresh = Some("scale_refresh");
    g
}

/// All gizmo group types defined by this file, in upstream order.
pub fn all_gizmo_group_types() -> Vec<GizmoGroupType> {
    vec![
        node_ggt_backdrop_transform(),
        node_ggt_backdrop_crop(),
        node_ggt_backdrop_box_mask(),
        node_ggt_backdrop_ellipse_mask(),
        node_ggt_backdrop_glare(),
        node_ggt_backdrop_corner_pin(),
        node_ggt_backdrop_split(),
        node_ggt_compositor_translate(),
        node_ggt_compositor_transform(),
        node_ggt_compositor_scale(),
    ]
}

pub fn find_gizmo_group_type(idname: &str) -> Option<GizmoGroupType> {
    all_gizmo_group_types().into_iter().find(|g| g.idname == idname)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ten_groups_all_persistent_with_keymap() {
        let groups = all_gizmo_group_types();
        assert_eq!(groups.len(), 10);
        for g in &groups {
            assert!(g.is_persistent(), "{}", g.idname);
            assert_eq!(g.setup_keymap, Some(GENERIC_MAYBE_DRAG_KEYMAP));
            assert!(g.poll.is_some() && g.setup.is_some() && g.refresh.is_some());
        }
    }

    #[test]
    fn idnames_unique_and_glare_quirk() {
        let groups = all_gizmo_group_types();
        let mut ids: Vec<_> = groups.iter().map(|g| g.idname).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), 10);
        assert!(find_gizmo_group_type("NODE_GGT_glare").is_some());
        assert!(find_gizmo_group_type("NODE_GGT_backdrop_glare").is_none());
    }

    #[test]
    fn backdrop_transform_has_no_draw_prepare() {
        assert_eq!(node_ggt_backdrop_transform().draw_prepare, None);
        assert_eq!(
            node_ggt_backdrop_ellipse_mask().refresh,
            Some("box_mask_refresh")
        );
    }
}
