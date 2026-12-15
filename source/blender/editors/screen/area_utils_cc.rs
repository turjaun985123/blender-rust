//! Rust port of `source/blender/editors/screen/area_utils.cc`.
//! Generic tool-system / panel region callbacks: message subscription
//! descriptor and snap-size logic over stand-in region geometry.

pub const ORIGINAL_PATH: &str = "source/blender/editors/screen/area_utils.cc";
pub const ORIGINAL_LINES: u32 = 90;
pub const STATUS: &str = "written";

pub const UI_TOOLBAR_COLUMN: f32 = 40.0;
pub const UI_TOOLBAR_MARGIN: f32 = 10.0; // half toolbar icon height
pub const UI_PANEL_CATEGORY_MIN_WIDTH: f32 = 26.0;
pub const UI_PANEL_CATEGORY_MIN_WIDTH_COMPACT: f32 = 32.0;

/// Stand-in for the `ARegion` fields these callbacks read.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RegionGeom {
    pub cur_height: f32,
    pub mask_height: i32,
    pub panel_category_tabs_visible: bool,
    pub panel_tabs_compact: bool,
}

impl RegionGeom {
    /// Y aspect, used to avoid a feedback loop when adjusting X.
    pub fn aspect_y(&self) -> f32 {
        self.cur_height / (self.mask_height + 1) as f32
    }
}

/// Descriptor for the anonymous RNA subscription registered upstream:
/// workspace `tools` property -> region tag-redraw notify.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MessageSubscribe {
    pub owner_region: usize,
    pub struct_name: &'static str,
    pub property: &'static str,
    pub notify: &'static str,
}

pub fn generic_tools_region_message_subscribe(region_id: usize) -> MessageSubscribe {
    MessageSubscribe {
        owner_region: region_id,
        struct_name: "WorkSpace",
        property: "tools",
        notify: "ED_region_do_msg_notify_tag_redraw",
    }
}

/// Snap a toolbar width to 1, 2 or ~2.7 tool columns plus margin.
/// Only X (axis 0) snaps, and only at/below the last snap unit.
pub fn generic_tools_region_snap_size(region: &RegionGeom, size: i32, axis: i32) -> i32 {
    if axis != 0 {
        return size;
    }
    let aspect = region.aspect_y();
    if aspect == 0.0 || !aspect.is_finite() {
        return size;
    }
    let column = UI_TOOLBAR_COLUMN / aspect;
    let margin = UI_TOOLBAR_MARGIN / aspect;
    let snap_units = [column + margin, 2.0 * column + margin, 2.7 * column + margin];
    let mut best_diff = i32::MAX;
    let mut best_size = size;
    if (size as f32) <= snap_units[snap_units.len() - 1] {
        for unit in snap_units {
            let test_size = unit as i32;
            let test_diff = (test_size - size).abs();
            if test_diff < best_diff {
                best_size = test_size;
                best_diff = test_diff;
            }
        }
    }
    best_size
}

/// Snap a panel width so the category tab strip keeps its minimum;
/// no-op when tabs are hidden or axis is Y.
pub fn generic_panel_region_snap_size(region: &RegionGeom, size: i32, axis: i32) -> i32 {
    if axis != 0 || !region.panel_category_tabs_visible {
        return size;
    }
    let aspect = region.aspect_y();
    if aspect == 0.0 || !aspect.is_finite() {
        return size;
    }
    let min_width = if region.panel_tabs_compact {
        UI_PANEL_CATEGORY_MIN_WIDTH_COMPACT
    } else {
        UI_PANEL_CATEGORY_MIN_WIDTH
    };
    (min_width / aspect) as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    fn region() -> RegionGeom {
        RegionGeom {
            cur_height: 100.0,
            mask_height: 99, // aspect 1
            panel_category_tabs_visible: true,
            panel_tabs_compact: false,
        }
    }

    #[test]
    fn toolbar_snapping() {
        let r = region();
        assert_eq!(generic_tools_region_snap_size(&r, 52, 0), 50);
        assert_eq!(generic_tools_region_snap_size(&r, 88, 0), 90);
        assert_eq!(generic_tools_region_snap_size(&r, 200, 0), 200);
        assert_eq!(generic_tools_region_snap_size(&r, 52, 1), 52);
    }

    #[test]
    fn panel_snapping_and_subscription() {
        let r = region();
        assert_eq!(generic_panel_region_snap_size(&r, 300, 0), 26);
        let hidden = RegionGeom { panel_category_tabs_visible: false, ..r };
        assert_eq!(generic_panel_region_snap_size(&hidden, 300, 0), 300);
        let s = generic_tools_region_message_subscribe(7);
        assert_eq!((s.owner_region, s.property), (7, "tools"));
    }
}
