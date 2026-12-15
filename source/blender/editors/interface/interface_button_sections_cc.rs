//! Button sections: bounding boxes for groups of buttons separated
//! by separator-spacer buttons (header backgrounds), merging close
//! sections, extending to region edges, padding/clamping, rounded
//! corner selection, alignment separator + inverted corners, and
//! inside-x hit testing.
//!
//! GPU roundbox drawing is recorded as actions; bounds computation
//! and corner logic are real.

pub const ORIGINAL_PATH: &str = "source/blender/editors/interface/interface_button_sections.cc";
pub const ORIGINAL_LINES: u32 = 255;
pub const STATUS: &str = "written-partial: GPU roundbox/separator drawing recorded as actions";

/// Sections closer than this merge; sections this close to a region
/// edge extend to it.
pub const UI_BUTTON_SECTION_MERGE_DISTANCE: i32 = 8;
pub const UI_BUTTON_SECTION_SEPARATOR_LINE_WIDTH: i32 = 1;
pub const HEADER_PADDING_Y: f32 = 4.0;

pub mod corner {
    pub const TOP_LEFT: i32 = 1 << 0;
    pub const TOP_RIGHT: i32 = 1 << 1;
    pub const BOTTOM_LEFT: i32 = 1 << 2;
    pub const BOTTOM_RIGHT: i32 = 1 << 3;
    pub const ALL: i32 = TOP_LEFT | TOP_RIGHT | BOTTOM_LEFT | BOTTOM_RIGHT;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonSectionsAlign { Top, Bottom, None }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonType { Normal, SeprSpacer }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RegionType { Header, AssetShelfHeader, Other }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rcti { pub xmin: i32, pub xmax: i32, pub ymin: i32, pub ymax: i32 }
impl Rcti {
    pub fn minmax() -> Self {
        Self { xmin: i32::MAX, xmax: i32::MIN, ymin: i32::MAX, ymax: i32::MIN }
    }
    pub fn do_minmax(&mut self, other: Rcti) {
        self.xmin = self.xmin.min(other.xmin);
        self.xmax = self.xmax.max(other.xmax);
        self.ymin = self.ymin.min(other.ymin);
        self.ymax = self.ymax.max(other.ymax);
    }
    pub fn pad(&mut self, pad_x: i32, pad_y: i32) {
        self.xmin -= pad_x; self.xmax += pad_x;
        self.ymin -= pad_y; self.ymax += pad_y;
    }
    pub fn isect_x(&self, x: i32) -> bool { x >= self.xmin && x <= self.xmax }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SectionButton {
    pub button_type: ButtonType,
    /// Pixel rect in region space (`button_to_pixelrect` result).
    pub pixel_rect: Rcti,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SectionBlock {
    pub active: bool,
    pub buttons: Vec<SectionButton>,
}
#[derive(Clone, Debug)]
pub struct Region {
    pub winx: i32,
    pub winy: i32,
    pub region_type: RegionType,
    pub is_drawing: bool,
    pub blocks: Vec<SectionBlock>,
    /// View2D cur width / mask width for aspect.
    pub v2d_cur_size_x: f32,
    pub v2d_mask_size_x: i32,
}

/// Bounding box per section, in region space.
pub fn button_section_bounds_calc(region: &Region, add_padding: bool,
                                 buttonspacex: i32, ui_scale: f32) -> Vec<Rcti> {
    let mut section_bounds: Vec<Rcti> = Vec::new();
    let mut finish_section = |cur: Rcti, bounds: &mut Vec<Rcti>| {
        if let Some(last) = bounds.last_mut() {
            if (last.xmax - cur.xmin).abs() < UI_BUTTON_SECTION_MERGE_DISTANCE {
                last.xmax = cur.xmax;
            } else {
                bounds.push(cur);
            }
        } else {
            bounds.push(cur);
        }
        let last = bounds.last_mut().unwrap();
        if last.xmin <= UI_BUTTON_SECTION_MERGE_DISTANCE {
            last.xmin = 0;
        }
        if last.xmax >= region.winx - UI_BUTTON_SECTION_MERGE_DISTANCE {
            last.xmax = region.winx;
        }
    };

    let mut has_content = false;
    let mut cur = Rcti::minmax();
    for block in &region.blocks {
        // Inactive blocks excluded while drawing, included for handling.
        if region.is_drawing && !block.active { continue; }
        for but in &block.buttons {
            if but.button_type == ButtonType::SeprSpacer {
                if has_content {
                    finish_section(cur, &mut section_bounds);
                    cur = Rcti::minmax();
                    has_content = false;
                }
                continue;
            }
            cur.do_minmax(but.pixel_rect);
            has_content = true;
        }
    }
    if has_content {
        finish_section(cur, &mut section_bounds);
    }

    if add_padding {
        let pad_x = buttonspacex;
        let pad_y = ((HEADER_PADDING_Y * ui_scale) / 2.0).ceil() as i32;
        for bounds in &mut section_bounds {
            bounds.pad(pad_x, pad_y);
            bounds.xmin = bounds.xmin.max(0);
            bounds.xmax = bounds.xmax.min(region.winx);
            bounds.ymin = bounds.ymin.max(0);
            bounds.ymax = bounds.ymax.min(region.winy);
        }
    }
    section_bounds
}

#[derive(Clone, Debug, PartialEq)]
pub enum SectionDrawAction {
    RoundBox { bounds: [f32; 4], corners: i32, corner_radius: f32, colorid: i32 },
    SeparatorLine { rect: [f32; 4], colorid: i32 },
    InvertedCorners { rect: Rcti, corners: i32, corner_radius: f32, colorid: i32 },
}

pub fn roundbox_corners(align: ButtonSectionsAlign, bounds: &Rcti, winx: i32) -> i32 {
    let mut corners = match align {
        ButtonSectionsAlign::Top => corner::BOTTOM_LEFT | corner::BOTTOM_RIGHT,
        ButtonSectionsAlign::Bottom => corner::TOP_LEFT | corner::TOP_RIGHT,
        ButtonSectionsAlign::None => corner::ALL,
    };
    // No rounded corners at the region edge.
    if bounds.xmin == 0 {
        corners &= !(corner::TOP_LEFT | corner::BOTTOM_LEFT);
    }
    if bounds.xmax >= winx {
        corners &= !(corner::TOP_RIGHT | corner::BOTTOM_RIGHT);
    }
    corners
}

pub fn draw_button_sections_background(region: &Region, section_bounds: &[Rcti],
                                       colorid: i32, align: ButtonSectionsAlign,
                                       corner_radius: f32) -> Vec<SectionDrawAction> {
    section_bounds.iter().map(|bounds| {
        let mut b = [bounds.xmin as f32, bounds.xmax as f32,
                     bounds.ymin as f32, bounds.ymax as f32];
        if region.region_type == RegionType::AssetShelfHeader {
            // Make space for the separator line.
            match align {
                ButtonSectionsAlign::Top => b[3] -= UI_BUTTON_SECTION_SEPARATOR_LINE_WIDTH as f32,
                ButtonSectionsAlign::Bottom => b[2] += UI_BUTTON_SECTION_SEPARATOR_LINE_WIDTH as f32,
                ButtonSectionsAlign::None => {}
            }
        }
        SectionDrawAction::RoundBox {
            bounds: b,
            corners: roundbox_corners(align, bounds, region.winx),
            corner_radius, colorid }
    }).collect()
}

pub fn draw_button_sections_alignment_separator(region: &Region, section_bounds: &[Rcti],
                                                colorid: i32, align: ButtonSectionsAlign,
                                                corner_radius: f32) -> Vec<SectionDrawAction> {
    let separator_line_width = if region.region_type == RegionType::AssetShelfHeader {
        UI_BUTTON_SECTION_SEPARATOR_LINE_WIDTH
    } else { 0 };
    let mut actions = Vec::new();
    if region.region_type == RegionType::AssetShelfHeader {
        let rect = match align {
            ButtonSectionsAlign::Top => [0.0, region.winx as f32,
                (region.winy - separator_line_width) as f32, region.winy as f32],
            ButtonSectionsAlign::Bottom => [0.0, region.winx as f32,
                0.0, separator_line_width as f32],
            ButtonSectionsAlign::None => [0.0; 4],
        };
        actions.push(SectionDrawAction::SeparatorLine { rect, colorid });
    }
    let mut prev_xmax = 0;
    for bounds in section_bounds {
        if prev_xmax != 0 {
            let rect = Rcti { xmin: prev_xmax, xmax: bounds.xmin,
                              ymin: separator_line_width,
                              ymax: region.winy - separator_line_width };
            let corners = if align == ButtonSectionsAlign::Top {
                corner::TOP_LEFT | corner::TOP_RIGHT
            } else {
                corner::BOTTOM_LEFT | corner::BOTTOM_RIGHT
            };
            actions.push(SectionDrawAction::InvertedCorners {
                rect, corners, corner_radius, colorid });
        }
        prev_xmax = bounds.xmax;
    }
    actions
}

pub fn region_button_sections_draw(region: &Region, colorid: i32,
                                   align: ButtonSectionsAlign, buttonspacex: i32,
                                   ui_scale: f32) -> Vec<SectionDrawAction> {
    let aspect = region.v2d_cur_size_x / (region.v2d_mask_size_x + 1) as f32;
    let corner_radius = 4.0 * ui_scale / aspect.max(f32::EPSILON);
    let bounds = button_section_bounds_calc(region, true, buttonspacex, ui_scale);
    let mut actions = draw_button_sections_background(
        region, &bounds, colorid, align, corner_radius);
    if align != ButtonSectionsAlign::None {
        actions.extend(draw_button_sections_alignment_separator(
            region, &bounds, colorid, align, corner_radius + 1.0));
    }
    actions
}

pub fn region_button_sections_is_inside_x(region: &Region, mval_x: i32,
                                          buttonspacex: i32, ui_scale: f32) -> bool {
    button_section_bounds_calc(region, true, buttonspacex, ui_scale)
        .iter().any(|b| b.isect_x(mval_x))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn region() -> Region {
        let but = |xmin: i32, xmax: i32| SectionButton {
            button_type: ButtonType::Normal,
            pixel_rect: Rcti { xmin, xmax, ymin: 2, ymax: 22 } };
        let spacer = SectionButton { button_type: ButtonType::SeprSpacer,
            pixel_rect: Rcti::minmax() };
        Region { winx: 400, winy: 26, region_type: RegionType::Header, is_drawing: true,
            blocks: vec![SectionBlock { active: true,
                buttons: vec![but(4, 60), but(64, 120), spacer, but(200, 260), spacer,
                              but(392, 398)] }],
            v2d_cur_size_x: 400.0, v2d_mask_size_x: 399 }
    }
    #[test]
    fn bounds_merge_extend_and_pad() {
        let bounds = button_section_bounds_calc(&region(), false, 4, 1.0);
        assert_eq!(bounds.len(), 3);
        assert_eq!(bounds[0].xmin, 0); // extended to edge
        assert_eq!(bounds[2].xmax, 400);
        let padded = button_section_bounds_calc(&region(), true, 4, 1.0);
        assert_eq!(padded[1].xmin, 196);
        assert!(region_button_sections_is_inside_x(&region(), 230, 4, 1.0));
        assert!(!region_button_sections_is_inside_x(&region(), 160, 4, 1.0));
    }
    #[test]
    fn close_sections_merge_and_corners() {
        let mut r = region();
        r.blocks[0].buttons = vec![
            SectionButton { button_type: ButtonType::Normal,
                pixel_rect: Rcti { xmin: 50, xmax: 100, ymin: 2, ymax: 22 } },
            SectionButton { button_type: ButtonType::SeprSpacer, pixel_rect: Rcti::minmax() },
            SectionButton { button_type: ButtonType::Normal,
                pixel_rect: Rcti { xmin: 104, xmax: 150, ymin: 2, ymax: 22 } },
        ];
        assert_eq!(button_section_bounds_calc(&r, false, 4, 1.0).len(), 1);
        let b = Rcti { xmin: 0, xmax: 100, ymin: 0, ymax: 26 };
        assert_eq!(roundbox_corners(ButtonSectionsAlign::Top, &b, 400), corner::BOTTOM_RIGHT);
        let actions = region_button_sections_draw(&region(), 1, ButtonSectionsAlign::Top, 4, 1.0);
        assert!(actions.iter().any(|a| matches!(a, SectionDrawAction::InvertedCorners { .. })));
    }
}
