//! Rust port of `source/blender/editors/screen/area_query.cc`.
//! Hit-testing for overlapping regions: View2D total-rect intersection,
//! panel-category gutter, and visual region lookup (overlap first).

pub const ORIGINAL_PATH: &str = "source/blender/editors/screen/area_query.cc";
pub const ORIGINAL_LINES: u32 = 229;
pub const STATUS: &str = "written";

pub const RGN_TYPE_ANY: i32 = -1;
pub const UI_REGION_OVERLAP_MARGIN: i32 = 8;
pub const UI_PANEL_CATEGORY_MARGIN_WIDTH: f32 = 26.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Rcti {
    pub xmin: i32,
    pub xmax: i32,
    pub ymin: i32,
    pub ymax: i32,
}

impl Rcti {
    pub fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.xmin && x <= self.xmax && y >= self.ymin && y <= self.ymax
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Rctf {
    pub xmin: f32,
    pub xmax: f32,
    pub ymin: f32,
    pub ymax: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegionAlign {
    None,
    Top,
    Bottom,
    Left,
    Right,
    Float,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct View2d {
    pub mask: Rcti,
    pub tot: Rctf,
    pub cur: Rctf,
    pub keep_tot_strict: bool,
}

impl View2d {
    pub fn region_to_view_x(&self, x: i32) -> f32 {
        let w = (self.mask.xmax - self.mask.xmin).max(1) as f32;
        self.cur.xmin + (x as f32 / w) * (self.cur.xmax - self.cur.xmin)
    }
    pub fn region_to_view_y(&self, y: i32) -> f32 {
        let h = (self.mask.ymax - self.mask.ymin).max(1) as f32;
        self.cur.ymin + (y as f32 / h) * (self.cur.ymax - self.cur.ymin)
    }
    pub fn scale_x(&self) -> f32 {
        let cur_w = self.cur.xmax - self.cur.xmin;
        if cur_w == 0.0 {
            0.0
        } else {
            (self.mask.xmax - self.mask.xmin) as f32 / cur_w
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Region {
    pub region_type: i32,
    pub alignment: RegionAlign,
    pub overlap: bool,
    pub visible: bool,
    pub winrct: Rcti,
    pub v2d: View2d,
    pub panel_category_tabs_visible: bool,
    /// Header stand-in: a button exists within the overlap margin.
    pub has_button_near: bool,
}

pub fn region_overlap_isect_x(region: &Region, event_x: i32) -> bool {
    if region.v2d.mask.xmin == region.v2d.mask.xmax {
        return false;
    }
    if event_x < region.winrct.xmin || event_x > region.winrct.xmax {
        return false;
    }
    let vx = region.v2d.region_to_view_x(event_x - region.winrct.xmin);
    vx >= region.v2d.tot.xmin && vx <= region.v2d.tot.xmax
}

pub fn region_overlap_isect_y(region: &Region, event_y: i32) -> bool {
    if region.v2d.mask.ymin == region.v2d.mask.ymax {
        return false;
    }
    if event_y < region.winrct.ymin || event_y > region.winrct.ymax {
        return false;
    }
    let vy = region.v2d.region_to_view_y(event_y - region.winrct.ymin);
    vy >= region.v2d.tot.ymin && vy <= region.v2d.tot.ymax
}

pub fn region_overlap_isect_xy(region: &Region, xy: [i32; 2]) -> bool {
    region_overlap_isect_x(region, xy[0]) && region_overlap_isect_y(region, xy[1])
}

/// `is_overlap` mirrors `ED_region_is_overlap(spacetype, regiontype)`.
pub fn region_overlap_isect_any_xy(
    regions: &[Region],
    xy: [i32; 2],
    is_overlap: impl Fn(i32) -> bool,
) -> bool {
    regions
        .iter()
        .any(|r| r.visible && is_overlap(r.region_type) && region_overlap_isect_xy(r, xy))
}

pub fn region_panel_category_gutter_calc_rect(region: &Region) -> Option<Rcti> {
    if !region.panel_category_tabs_visible {
        return None;
    }
    let width = (region.v2d.scale_x() * UI_PANEL_CATEGORY_MARGIN_WIDTH).round() as i32;
    let mut gutter = region.winrct;
    match region.alignment {
        RegionAlign::Left => gutter.xmax = gutter.xmin + width,
        RegionAlign::Right => gutter.xmin = gutter.xmax - width,
        _ => return None,
    }
    Some(gutter)
}

pub fn region_panel_category_gutter_isect_xy(region: &Region, xy: [i32; 2]) -> bool {
    region_panel_category_gutter_calc_rect(region)
        .map(|g| g.contains(xy[0], xy[1]))
        .unwrap_or(false)
}

pub fn region_overlap_isect_x_with_margin(region: &Region, event_x: i32, margin: i32) -> bool {
    if region.v2d.mask.xmin == region.v2d.mask.xmax {
        return false;
    }
    if event_x < region.winrct.xmin || event_x > region.winrct.xmax {
        return false;
    }
    let rx = event_x - region.winrct.xmin;
    region.v2d.tot.xmin <= region.v2d.region_to_view_x(rx + margin)
        && region.v2d.tot.xmax >= region.v2d.region_to_view_x(rx - margin)
}

pub fn region_overlap_isect_y_with_margin(region: &Region, event_y: i32, margin: i32) -> bool {
    if region.v2d.mask.ymin == region.v2d.mask.ymax {
        return false;
    }
    if event_y < region.winrct.ymin || event_y > region.winrct.ymax {
        return false;
    }
    let ry = event_y - region.winrct.ymin;
    region.v2d.tot.ymin <= region.v2d.region_to_view_y(ry + margin)
        && region.v2d.tot.ymax >= region.v2d.region_to_view_y(ry - margin)
}

pub fn region_overlap_isect_xy_with_margin(region: &Region, xy: [i32; 2], margin: i32) -> bool {
    region_overlap_isect_x_with_margin(region, xy[0], margin)
        && region_overlap_isect_y_with_margin(region, xy[1], margin)
}

/// Containment including overlap rules: strict headers need a nearby
/// button; side bars check one axis so category tabs are not clipped.
pub fn region_contains_xy(region: &Region, xy: [i32; 2]) -> bool {
    if !region.winrct.contains(xy[0], xy[1]) {
        return false;
    }
    if region.overlap {
        let margin = UI_REGION_OVERLAP_MARGIN;
        if region.v2d.keep_tot_strict {
            if !region.has_button_near {
                return false;
            }
        } else {
            match region.alignment {
                RegionAlign::Top | RegionAlign::Bottom => {
                    if !region_overlap_isect_x_with_margin(region, xy[0], margin) {
                        return false;
                    }
                }
                RegionAlign::Left | RegionAlign::Right => {
                    if !region_panel_category_gutter_isect_xy(region, xy)
                        && !region_overlap_isect_y_with_margin(region, xy[1], margin)
                    {
                        return false;
                    }
                }
                _ => {
                    if !region_overlap_isect_xy_with_margin(region, xy, margin) {
                        return false;
                    }
                }
            }
        }
    }
    true
}

/// Visual lookup: overlapping regions win over non-overlapping ones.
pub fn area_find_region_xy_visual(regions: &[Region], region_type: i32, xy: [i32; 2]) -> Option<usize> {
    for pass_overlap in [true, false] {
        for (i, r) in regions.iter().enumerate() {
            if r.overlap != pass_overlap {
                continue;
            }
            if (region_type == RGN_TYPE_ANY || region_type == r.region_type)
                && region_contains_xy(r, xy)
            {
                return Some(i);
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sidebar() -> Region {
        Region {
            region_type: 4,
            alignment: RegionAlign::Right,
            overlap: true,
            visible: true,
            winrct: Rcti { xmin: 800, xmax: 1000, ymin: 0, ymax: 600 },
            v2d: View2d {
                mask: Rcti { xmin: 0, xmax: 200, ymin: 0, ymax: 600 },
                tot: Rctf { xmin: 0.0, xmax: 200.0, ymin: 0.0, ymax: 300.0 },
                cur: Rctf { xmin: 0.0, xmax: 200.0, ymin: 0.0, ymax: 600.0 },
                keep_tot_strict: false,
            },
            panel_category_tabs_visible: false,
            has_button_near: false,
        }
    }

    #[test]
    fn overlap_intersection() {
        let r = sidebar();
        assert!(region_overlap_isect_xy(&r, [900, 100]));
        assert!(!region_overlap_isect_xy(&r, [900, 500]));
        assert!(!region_overlap_isect_xy(&r, [100, 100]));
        assert!(region_contains_xy(&r, [900, 100]));
        assert!(!region_contains_xy(&r, [900, 500]));
    }

    #[test]
    fn gutter_and_lookup() {
        let mut r = sidebar();
        r.panel_category_tabs_visible = true;
        let g = region_panel_category_gutter_calc_rect(&r).unwrap();
        assert_eq!(g.xmax, 1000);
        assert!(g.xmin < 1000);
        let main = Region { overlap: false, alignment: RegionAlign::None, ..sidebar() };
        let regions = vec![main, r];
        assert_eq!(area_find_region_xy_visual(&regions, RGN_TYPE_ANY, [900, 100]), Some(1));
        assert_eq!(area_find_region_xy_visual(&regions, 99, [900, 100]), None);
    }

    #[test]
    fn empty_mask_never_intersects() {
        let mut r = sidebar();
        r.v2d.mask.xmax = r.v2d.mask.xmin;
        assert!(!region_overlap_isect_x(&r, 900));
    }
}
