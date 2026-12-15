//! Rust port of `source/blender/editors/screen/screen_intern.hh`.
//! Internal screen-editor declarations: directions, axes, dock targets,
//! interaction tolerances, animation timings, and the table of internal
//! entry points grouped by owning translation unit.

pub const ORIGINAL_PATH: &str = "source/blender/editors/screen/screen_intern.hh";
pub const ORIGINAL_LINES: u32 = 276;
pub const STATUS: &str = "written";

pub const AREA_MIN_X: i32 = 29; // AREAMINX
pub const HEADER_Y: i32 = 26; // HEADERY = 20 + HEADER_PADDING_Y
pub const HEADER_PADDING_Y: i32 = 6;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum ScreenDir {
    None = -1,
    West = 0,
    North = 1,
    East = 2,
    South = 3,
}

impl ScreenDir {
    pub fn from_i32(v: i32) -> Self {
        match v {
            0 => Self::West,
            1 => Self::North,
            2 => Self::East,
            3 => Self::South,
            _ => Self::None,
        }
    }
    pub fn is_vertical(self) -> bool {
        matches!(self, Self::North | Self::South)
    }
    pub fn is_horizontal(self) -> bool {
        matches!(self, Self::West | Self::East)
    }
    pub fn opposite(self) -> Self {
        match self {
            Self::West => Self::East,
            Self::East => Self::West,
            Self::North => Self::South,
            Self::South => Self::North,
            Self::None => Self::None,
        }
    }
    pub fn step(self) -> (i32, i32) {
        match self {
            Self::West => (-1, 0),
            Self::East => (1, 0),
            Self::North => (0, 1),
            Self::South => (0, -1),
            Self::None => (0, 0),
        }
    }
    pub const ALL: [Self; 4] = [Self::West, Self::North, Self::East, Self::South];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ScreenAxis {
    Horizontal, // 'h': horizontal split line, areas stack vertically
    Vertical,   // 'v': vertical split line, areas side by side
}

impl ScreenAxis {
    pub fn as_char(self) -> char {
        match self {
            Self::Horizontal => 'h',
            Self::Vertical => 'v',
        }
    }
    pub fn from_char(c: char) -> Option<Self> {
        match c {
            'h' => Some(Self::Horizontal),
            'v' => Some(Self::Vertical),
            _ => None,
        }
    }
    pub fn of_edge(x1: i32, x2: i32) -> Self {
        if x1 == x2 {
            Self::Vertical
        } else {
            Self::Horizontal
        }
    }
    pub fn is_horizontal(self) -> bool {
        self == Self::Horizontal
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AreaDockTarget {
    None,
    Right,
    Left,
    Top,
    Bottom,
    Center,
}

impl AreaDockTarget {
    /// Classify a point in an area rect by diagonal quadrant; the inner
    /// `center_frac` portion on both axes is `Center`.
    pub fn from_point(rect: [f32; 4], x: f32, y: f32, center_frac: f32) -> Self {
        let (xmin, xmax, ymin, ymax) = (rect[0], rect[1], rect[2], rect[3]);
        if x < xmin || x > xmax || y < ymin || y > ymax || xmax <= xmin || ymax <= ymin {
            return Self::None;
        }
        let fx = (x - xmin) / (xmax - xmin);
        let fy = (y - ymin) / (ymax - ymin);
        let lo = 0.5 - center_frac * 0.5;
        let hi = 0.5 + center_frac * 0.5;
        if fx >= lo && fx <= hi && fy >= lo && fy <= hi {
            return Self::Center;
        }
        let d = [(fx, Self::Left), (1.0 - fx, Self::Right), (fy, Self::Bottom), (1.0 - fy, Self::Top)];
        d.iter()
            .min_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal))
            .map(|e| e.1)
            .unwrap_or(Self::None)
    }
    pub fn is_side(self) -> bool {
        matches!(self, Self::Left | Self::Right | Self::Top | Self::Bottom)
    }
}

/// Scale-dependent interaction constants mirroring the header macros.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScreenMetrics {
    pub ui_scale: f32,    // UI_SCALE_FAC
    pub widget_unit: f32, // U.widget_unit
    pub border_width: f32,
}

impl Default for ScreenMetrics {
    fn default() -> Self {
        Self { ui_scale: 1.0, widget_unit: 20.0, border_width: 1.0 }
    }
}

impl ScreenMetrics {
    pub fn azone_fade_in(&self) -> f32 {
        5.0 * self.widget_unit
    }
    pub fn azone_fade_out(&self) -> f32 {
        6.5 * self.widget_unit
    }
    pub fn area_join_tolerance_x(&self) -> f32 {
        AREA_MIN_X as f32 * self.ui_scale
    }
    pub fn area_join_tolerance_y(&self) -> f32 {
        HEADER_Y as f32 * self.ui_scale
    }
    pub fn edge_align_tolerance(&self) -> f32 {
        7.0 * self.ui_scale
    }
    pub fn border_padding(&self) -> f32 {
        self.border_width * self.ui_scale + 3.0 * self.ui_scale
    }
    pub fn border_padding_global(&self) -> f32 {
        3.0 * self.ui_scale
    }
    pub fn editor_radius(&self) -> f32 {
        6.0 * self.ui_scale
    }
    pub fn azone_alpha(&self, dist: f32) -> f32 {
        let (inner, outer) = (self.azone_fade_in(), self.azone_fade_out());
        if dist <= inner {
            1.0
        } else if dist >= outer {
            0.0
        } else {
            1.0 - (dist - inner) / (outer - inner)
        }
    }
}

pub const AREA_CLOSE_FADEOUT: f32 = 0.15;
pub const AREA_DOCK_FADEOUT: f32 = 0.15;
pub const AREA_DOCK_FADEIN: f32 = 0.15;
pub const AREA_JOIN_FADEOUT: f32 = 0.15;
pub const AREA_SPLIT_FADEOUT: f32 = 0.15;
pub const AREA_MOVE_LINE_FADEIN: f32 = 0.1;
pub const AREA_MOVE_LINE_FADEOUT: f32 = 0.15;

pub fn anim_factor(elapsed: f32, duration: f32) -> f32 {
    if duration <= 0.0 {
        1.0
    } else {
        (elapsed / duration).clamp(0.0, 1.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InternDecl {
    pub name: &'static str,
    pub owner: &'static str,
    pub role: &'static str,
}

pub const INTERN_DECLS: &[InternDecl] = &[
    InternDecl { name: "ED_area_data_copy", owner: "area.cc", role: "copy space data between areas" },
    InternDecl { name: "ED_area_data_swap", owner: "area.cc", role: "swap space data (full-screen)" },
    InternDecl { name: "region_toggle_hidden", owner: "area.cc", role: "toggle region, optional fade" },
    InternDecl { name: "screen_draw_join_highlight", owner: "screen_draw.cc", role: "join preview" },
    InternDecl { name: "screen_draw_dock_preview", owner: "screen_draw.cc", role: "dock preview" },
    InternDecl { name: "screen_draw_split_preview", owner: "screen_draw.cc", role: "split preview" },
    InternDecl { name: "screen_draw_move_highlight", owner: "screen_draw.cc", role: "edge-move highlight" },
    InternDecl { name: "screen_draw_region_scale_highlight", owner: "screen_draw.cc", role: "region scale highlight" },
    InternDecl { name: "screen_animate_area_highlight", owner: "screen_draw.cc", role: "timed area highlight" },
    InternDecl { name: "screen_add", owner: "screen_edit.cc", role: "empty screen, one dummy area" },
    InternDecl { name: "screen_new_activate_prepare", owner: "screen_edit.cc", role: "prepare new active screen" },
    InternDecl { name: "screen_change_update", owner: "screen_edit.cc", role: "post-change refresh" },
    InternDecl { name: "screen_change_prepare", owner: "screen_edit.cc", role: "pre-change preparation" },
    InternDecl { name: "area_split", owner: "screen_edit.cc", role: "split area at factor" },
    InternDecl { name: "screen_area_join", owner: "screen_edit.cc", role: "join neighbouring areas" },
    InternDecl { name: "area_getorientation", owner: "screen_edit.cc", role: "relative direction of areas" },
    InternDecl { name: "area_getoffsets", owner: "screen_edit.cc", role: "alignment offsets of areas" },
    InternDecl { name: "screen_area_close", owner: "screen_edit.cc", role: "close area into neighbour" },
    InternDecl { name: "screen_area_spacelink_add", owner: "screen_edit.cc", role: "add space link to area" },
    InternDecl { name: "ED_area_actionzone_find_xy", owner: "screen_edit.cc", role: "action zone under cursor" },
    InternDecl { name: "area_regions_poll", owner: "screen_edit.cc", role: "region visibility polling" },
    InternDecl { name: "screen_geom_area_height", owner: "screen_geometry.cc", role: "area height" },
    InternDecl { name: "screen_geom_area_width", owner: "screen_geometry.cc", role: "area width" },
    InternDecl { name: "screen_geom_vertex_add_ex", owner: "screen_geometry.cc", role: "add vertex to map" },
    InternDecl { name: "screen_geom_vertex_add", owner: "screen_geometry.cc", role: "add vertex to screen" },
    InternDecl { name: "screen_geom_edge_add_ex", owner: "screen_geometry.cc", role: "add edge to map" },
    InternDecl { name: "screen_geom_edge_add", owner: "screen_geometry.cc", role: "add edge to screen" },
    InternDecl { name: "screen_geom_edge_is_horizontal", owner: "screen_geometry.cc", role: "edge orientation test" },
    InternDecl { name: "screen_geom_area_map_find_active_scredge", owner: "screen_geometry.cc", role: "edge under cursor in map" },
    InternDecl { name: "screen_geom_find_active_scredge", owner: "screen_geometry.cc", role: "edge under cursor" },
    InternDecl { name: "screen_geom_vertices_scale", owner: "screen_geometry.cc", role: "layout scaling pass" },
    InternDecl { name: "screen_geom_find_area_split_point", owner: "screen_geometry.cc", role: "split coordinate or 0" },
    InternDecl { name: "screen_geom_select_connected_edge", owner: "screen_geometry.cc", role: "select connected edges" },
    InternDecl { name: "screen_geom_select_extended_edge", owner: "screen_geometry.cc", role: "select aligned edges" },
    InternDecl { name: "screen_geom_edge_can_extend", owner: "screen_geometry.cc", role: "extension test" },
    InternDecl { name: "screen_geom_edge_aligned_merge", owner: "screen_geometry.cc", role: "merge aligned edges" },
    InternDecl { name: "ed_screen_context", owner: "screen_context.cc", role: "screen context entry point" },
    InternDecl { name: "screen_stop_playback", owner: "screen_ops.cc", role: "stop animation playback" },
    InternDecl { name: "SCREEN_OT_screenshot", owner: "screendump.cc", role: "screenshot operator" },
    InternDecl { name: "SCREEN_OT_screenshot_area", owner: "screendump.cc", role: "area screenshot operator" },
    InternDecl { name: "workspace_layout_set_poll", owner: "workspace_layout_edit.cc", role: "layout-set poll" },
];

pub fn decls_for_owner(owner: &str) -> Vec<&'static InternDecl> {
    INTERN_DECLS.iter().filter(|d| d.owner == owner).collect()
}

pub fn find_decl(name: &str) -> Option<&'static InternDecl> {
    INTERN_DECLS.iter().find(|d| d.name == name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn directions() {
        assert!(ScreenDir::North.is_vertical());
        assert!(ScreenDir::West.is_horizontal());
        assert_eq!(ScreenDir::East.opposite(), ScreenDir::West);
        assert_eq!(ScreenDir::from_i32(9), ScreenDir::None);
        assert_eq!(ScreenAxis::from_char('v'), Some(ScreenAxis::Vertical));
    }

    #[test]
    fn dock_classification() {
        let r = [0.0, 100.0, 0.0, 100.0];
        assert_eq!(AreaDockTarget::from_point(r, 50.0, 50.0, 0.4), AreaDockTarget::Center);
        assert_eq!(AreaDockTarget::from_point(r, 2.0, 50.0, 0.4), AreaDockTarget::Left);
        assert_eq!(AreaDockTarget::from_point(r, 50.0, 98.0, 0.4), AreaDockTarget::Top);
        assert_eq!(AreaDockTarget::from_point(r, -1.0, 50.0, 0.4), AreaDockTarget::None);
    }

    #[test]
    fn metrics_and_decls() {
        let m = ScreenMetrics::default();
        assert_eq!(m.azone_alpha(0.0), 1.0);
        assert_eq!(m.azone_alpha(1000.0), 0.0);
        assert!(m.border_padding() > m.border_padding_global());
        assert_eq!(find_decl("area_split").map(|d| d.owner), Some("screen_edit.cc"));
        assert!(!decls_for_owner("area.cc").is_empty());
        assert_eq!(anim_factor(0.3, 0.15), 1.0);
    }
}
