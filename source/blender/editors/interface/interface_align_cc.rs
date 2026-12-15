//! Button alignment stitching: buttons in the same align group that
//! are near each other share borders — proximity detection finds
//! neighbors per side, corner stitching propagates alignment along
//! rows/columns, borders are moved to meet halfway, and BUT_ALIGN_*
//! draw flags are assigned. Tabs align to the region border.
//!
//! Pure geometry over stand-in buttons; no drawing here upstream
//! either, so this is a faithful index-based port of the algorithm.

pub const ORIGINAL_PATH: &str = "source/blender/editors/interface/interface_align.cc";
pub const ORIGINAL_LINES: u32 = 511;
pub const STATUS: &str = "written";

// Sides, order is crucial (loop factorization).
pub const LEFT: usize = 0;
pub const TOP: usize = 1;
pub const RIGHT: usize = 2;
pub const DOWN: usize = 3;
pub const TOTSIDES: usize = 4;

pub fn side1(s: usize) -> usize { (s + 1) % TOTSIDES }
pub fn opposite(s: usize) -> usize { (s + 2) % TOTSIDES }
pub fn side2(s: usize) -> usize { (s + 3) % TOTSIDES }
pub fn is_column(s: usize) -> usize { s % 2 }
pub fn stitch(s: usize) -> u8 { 1 << s }

pub mod but_align {
    pub const LEFT: i32 = 1 << 0;
    pub const TOP: i32 = 1 << 1;
    pub const RIGHT: i32 = 1 << 2;
    pub const DOWN: i32 = 1 << 3;
    pub const STITCH_LEFT: i32 = 1 << 4;
    pub const STITCH_TOP: i32 = 1 << 5;
    pub const ALL: i32 = LEFT | TOP | RIGHT | DOWN | STITCH_LEFT | STITCH_TOP;
}
pub const SIDE_TO_BUT_ALIGN: [i32; 4] =
    [but_align::LEFT, but_align::TOP, but_align::RIGHT, but_align::DOWN];

/// Max distance between two buttons for them to be mergeable.
pub fn max_delta(ui_unit_x: i32, ui_unit_y: i32) -> f32 {
    0.45 * ui_unit_x.max(ui_unit_y) as f32
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonType {
    Label, Checkbox, CheckboxN, Tab, Sepr, SeprLine, SeprSpacer, Other,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Button {
    pub button_type: ButtonType,
    /// xmin, xmax, ymin, ymax.
    pub rect: [f32; 4],
    pub alignnr: i16,
    pub drawflag: i32,
}
impl Button {
    pub fn new(button_type: ButtonType, rect: [f32; 4], alignnr: i16) -> Self {
        Self { button_type, rect, alignnr, drawflag: 0 }
    }
    pub fn border(&self, side: usize) -> f32 {
        match side { LEFT => self.rect[0], RIGHT => self.rect[1],
                     DOWN => self.rect[2], _ => self.rect[3] }
    }
    pub fn set_border(&mut self, side: usize, v: f32) {
        match side { LEFT => self.rect[0] = v, RIGHT => self.rect[1] = v,
                     DOWN => self.rect[2] = v, _ => self.rect[3] = v }
    }
    pub fn is_empty(&self) -> bool {
        self.rect[1] <= self.rect[0] || self.rect[3] <= self.rect[2]
    }
}

pub fn button_can_align(but: &Button) -> bool {
    let btype_can_align = !matches!(but.button_type,
        ButtonType::Label | ButtonType::Checkbox | ButtonType::CheckboxN
        | ButtonType::Tab | ButtonType::Sepr | ButtonType::SeprLine
        | ButtonType::SeprSpacer);
    btype_can_align && !but.is_empty()
}

/// Simplified 2D representation of one align-group button with its
/// immediate neighbors (indices into the butal array / button list).
#[derive(Clone, Debug)]
struct ButAlign {
    but: usize,
    neighbors: [Option<usize>; 4],
    dists: [f32; 4],
    flags: [u8; 4],
}

fn proximity_compute(buttons: &[Button], butals: &mut [ButAlign], a: usize, b: usize,
                     max_delta: f32) {
    let (ba, bb) = (butals[a].but, butals[b].but);
    let can_a = button_can_align(&buttons[ba]);
    let can_b = button_can_align(&buttons[bb]);
    let share = [
        // Sharing same line?
        !(buttons[ba].border(DOWN) >= buttons[bb].border(TOP)
            || buttons[ba].border(TOP) <= buttons[bb].border(DOWN)),
        // Sharing same column?
        !(buttons[ba].border(LEFT) >= buttons[bb].border(RIGHT)
            || buttons[ba].border(RIGHT) <= buttons[bb].border(LEFT)),
    ];
    if !(share[0] || share[1]) || !(can_a || can_b) {
        return;
    }
    for side in 0..RIGHT {
        if !share[is_column(side)] { continue; }
        let mut side = side;
        let mut side_opp = opposite(side);
        let mut delta = (buttons[ba].border(side) - buttons[bb].border(side_opp))
            .abs().max(f32::MIN_POSITIVE);
        let delta_side_opp = (buttons[ba].border(side_opp) - buttons[bb].border(side))
            .abs().max(f32::MIN_POSITIVE);
        if delta_side_opp < delta {
            std::mem::swap(&mut side, &mut side_opp);
            delta = delta_side_opp;
        }
        if delta < max_delta {
            if delta <= butals[a].dists[side] {
                if can_a && can_b {
                    butals[a].neighbors[side] = Some(b);
                    butals[b].neighbors[side_opp] = Some(a);
                } else if can_a && delta < butals[a].dists[side] {
                    butals[a].neighbors[side] = None;
                } else if can_b && delta < butals[b].dists[side_opp] {
                    butals[b].neighbors[side_opp] = None;
                }
                butals[a].dists[side] = delta;
                butals[b].dists[side_opp] = delta;
                if can_a && can_b {
                    let s1 = side1(side);
                    let s2 = side2(side);
                    if butals[a].neighbors[side].is_none() {
                        butals[a].neighbors[side] = Some(b);
                    }
                    if butals[b].neighbors[side_opp].is_none() {
                        butals[b].neighbors[side_opp] = Some(a);
                    }
                    if (buttons[ba].border(s1) - buttons[bb].border(s1)).abs() < max_delta {
                        butals[a].flags[s1] |= stitch(side);
                        butals[b].flags[s1] |= stitch(side_opp);
                    }
                    if (buttons[ba].border(s2) - buttons[bb].border(s2)).abs() < max_delta {
                        butals[a].flags[s2] |= stitch(side);
                        butals[b].flags[s2] |= stitch(side_opp);
                    }
                }
            }
            // Two buttons share at most one side.
            return;
        }
    }
}

fn stitch_neighbors(buttons: &mut [Button], butals: &mut [ButAlign], start: usize,
                    side: usize, side_opp: usize, side_s1: usize, side_s2: usize,
                    align: i32, align_opp: i32, co: f32) {
    let stitch_s1 = stitch(side_s1);
    let stitch_s2 = stitch(side_s2);
    let mut cur = start;
    loop {
        if butals[cur].flags[side] & stitch_s1 == 0 { break; }
        let Some(next) = butals[cur].neighbors[side_s1] else { break };
        cur = next;
        if butals[cur].flags[side] & stitch_s2 == 0 { break; }
        if let Some(neighbor) = butals[cur].neighbors[side] {
            let but_idx = butals[cur].but;
            buttons[but_idx].drawflag |= align;
            let nbut_idx = butals[neighbor].but;
            buttons[nbut_idx].drawflag |= align_opp;
            buttons[nbut_idx].set_border(side_opp, co);
            butals[neighbor].dists[side_opp] = 0.0;
        } else if side == LEFT {
            let but_idx = butals[cur].but;
            buttons[but_idx].drawflag |= but_align::STITCH_LEFT;
        } else if side == TOP {
            let but_idx = butals[cur].but;
            buttons[but_idx].drawflag |= but_align::STITCH_TOP;
        }
        let but_idx = butals[cur].but;
        buttons[but_idx].set_border(side, co);
        butals[cur].dists[side] = 0.0;
        butals[cur].flags[side] &= !stitch_s2;
    }
}

fn butal_cmp(buttons: &[Button], a: &ButAlign, b: &ButAlign) -> std::cmp::Ordering {
    use std::cmp::Ordering;
    let (ba, bb) = (&buttons[a.but], &buttons[b.but]);
    if ba.alignnr != bb.alignnr { return ba.alignnr.cmp(&bb.alignnr); }
    if ba.border(TOP) != bb.border(TOP) {
        return bb.border(TOP).partial_cmp(&ba.border(TOP)).unwrap_or(Ordering::Equal);
    }
    ba.border(LEFT).partial_cmp(&bb.border(LEFT)).unwrap_or(Ordering::Equal)
}

/// Tabs align to the region border per their drawflag.
pub fn block_align_but_to_region(but: &mut Button, winx: i32, winy: i32,
                                 pixelsize: f32, ui_scale: f32) {
    let width = but.rect[1] - but.rect[0];
    let height = but.rect[3] - but.rect[2];
    let outline_px = pixelsize;
    match but.drawflag & but_align::ALL {
        x if x == but_align::TOP => {
            but.rect[3] = winy as f32 + outline_px;
            but.rect[2] = but.rect[3] - height;
        }
        x if x == but_align::DOWN => {
            but.rect[2] = -outline_px;
            but.rect[3] = but.rect[2] + height;
        }
        x if x == but_align::LEFT => {
            but.rect[0] = -outline_px;
            but.rect[1] = but.rect[0] + width;
        }
        x if x == but_align::RIGHT => {
            but.rect[1] = winx as f32 + outline_px;
            but.rect[0] = but.rect[1] - width;
        }
        _ => {
            but.rect[2] += ui_scale;
            but.rect[3] += ui_scale;
        }
    }
}

/// `block_align_calc`.
pub fn block_align_calc(buttons: &mut [Button], winx: i32, winy: i32,
                        ui_unit_x: i32, ui_unit_y: i32, pixelsize: f32, ui_scale: f32) {
    let max_delta = max_delta(ui_unit_x, ui_unit_y);
    let mut butals: Vec<ButAlign> = Vec::new();
    for (i, but) in buttons.iter_mut().enumerate() {
        if but.button_type == ButtonType::Tab {
            block_align_but_to_region(but, winx, winy, pixelsize, ui_scale);
        } else {
            but.drawflag &= !but_align::ALL;
        }
        if but.alignnr == 0 { continue; }
        butals.push(ButAlign { but: i, neighbors: [None; 4],
                               dists: [f32::MAX; 4], flags: [0; 4] });
    }
    if butals.len() < 2 { return; }

    // Sort by group, vertical descending, horizontal.
    let mut order: Vec<usize> = (0..butals.len()).collect();
    order.sort_by(|&a, &b| butal_cmp(buttons, &butals[a], &butals[b]));
    let sorted: Vec<ButAlign> = order.iter().map(|&i| butals[i].clone()).collect();
    butals = sorted;

    // Pairwise proximity within each align group.
    for i in 0..butals.len() {
        let alignnr = buttons[butals[i].but].alignnr;
        for j in (i + 1)..butals.len() {
            if buttons[butals[j].but].alignnr != alignnr { break; }
            if buttons[butals[i].but].border(DOWN) - buttons[butals[j].but].border(TOP)
                > max_delta
            {
                break;
            }
            proximity_compute(buttons, &mut butals, i, j, max_delta);
        }
    }

    // Stitch borders and assign flags.
    for i in 0..butals.len() {
        for side in 0..TOTSIDES {
            let Some(other) = butals[i].neighbors[side] else { continue };
            let side_opp = opposite(side);
            let align = SIDE_TO_BUT_ALIGN[side];
            let align_opp = SIDE_TO_BUT_ALIGN[side_opp];
            let but_idx = butals[i].but;
            let other_idx = butals[other].but;
            buttons[but_idx].drawflag |= align;
            buttons[other_idx].drawflag |= align_opp;
            let co = if butals[i].dists[side] != 0.0 {
                let mut delta = butals[i].dists[side];
                if buttons[but_idx].border(side) < buttons[other_idx].border(side_opp) {
                    delta *= 0.5;
                } else {
                    delta *= -0.5;
                }
                let co = buttons[but_idx].border(side) + delta;
                buttons[but_idx].set_border(side, co);
                if butals[other].dists[side_opp] != 0.0 {
                    buttons[other_idx].set_border(side_opp, co);
                    butals[other].dists[side_opp] = 0.0;
                }
                butals[i].dists[side] = 0.0;
                co
            } else {
                buttons[but_idx].border(side)
            };
            stitch_neighbors(buttons, &mut butals, i, side, side_opp,
                             side1(side), side2(side), align, align_opp, co);
            stitch_neighbors(buttons, &mut butals, i, side, side_opp,
                             side2(side), side1(side), align, align_opp, co);
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RegionAlign { Top, Bottom, Left, Right, None }
/// Opposite button-align flag for a region's alignment (split-prev aware).
pub fn button_align_opposite_to_area_align_get(region_align: RegionAlign,
                                              split_prev_align: Option<RegionAlign>) -> i32 {
    let align = split_prev_align.unwrap_or(region_align);
    match align {
        RegionAlign::Top => but_align::DOWN,
        RegionAlign::Bottom => but_align::TOP,
        RegionAlign::Left => but_align::RIGHT,
        RegionAlign::Right => but_align::LEFT,
        RegionAlign::None => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn adjacent_buttons_stitch() {
        // Two buttons side by side with a 2px gap in one align group.
        let mut buttons = vec![
            Button::new(ButtonType::Other, [0.0, 50.0, 0.0, 20.0], 1),
            Button::new(ButtonType::Other, [52.0, 102.0, 0.0, 20.0], 1),
        ];
        block_align_calc(&mut buttons, 400, 100, 20, 20, 1.0, 1.0);
        // Shared border meets halfway at 51.
        assert_eq!(buttons[0].rect[1], 51.0);
        assert_eq!(buttons[1].rect[0], 51.0);
        assert!(buttons[0].drawflag & but_align::RIGHT != 0);
        assert!(buttons[1].drawflag & but_align::LEFT != 0);
    }
    #[test]
    fn far_or_unalignable_buttons_untouched() {
        let mut buttons = vec![
            Button::new(ButtonType::Other, [0.0, 50.0, 0.0, 20.0], 1),
            Button::new(ButtonType::Other, [200.0, 250.0, 0.0, 20.0], 1),
            Button::new(ButtonType::Label, [52.0, 102.0, 0.0, 20.0], 1),
        ];
        block_align_calc(&mut buttons, 400, 100, 20, 20, 1.0, 1.0);
        assert_eq!(buttons[0].rect[1], 50.0);
        assert!(!button_can_align(&buttons[2]));
    }
    #[test]
    fn stacked_buttons_and_tab_region_align() {
        let mut buttons = vec![
            Button::new(ButtonType::Other, [0.0, 50.0, 22.0, 42.0], 1),
            Button::new(ButtonType::Other, [0.0, 50.0, 0.0, 20.0], 1),
        ];
        block_align_calc(&mut buttons, 400, 100, 20, 20, 1.0, 1.0);
        assert_eq!(buttons[0].rect[2], 21.0);
        assert_eq!(buttons[1].rect[3], 21.0);
        let mut tab = Button::new(ButtonType::Tab, [10.0, 60.0, 70.0, 90.0], 0);
        tab.drawflag = but_align::TOP;
        block_align_but_to_region(&mut tab, 400, 100, 1.0, 1.0);
        assert_eq!(tab.rect[3], 101.0);
        assert_eq!(button_align_opposite_to_area_align_get(
            RegionAlign::Top, None), but_align::DOWN);
    }
}
