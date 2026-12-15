//! Client-side-decoration layout (stand-in port, geometry is real).
pub const ORIGINAL_PATH: &str = "source/blender/windowmanager/intern/wm_window_csd_layout.cc";
pub const ORIGINAL_LINES: u32 = 148;
pub const STATUS: &str = "written-partial: GHOST layout/window handles modelled as plain records";
pub const GHOST_CSD_DPI_FRACTIONAL_BASE: i32 = 96;
pub const GHOST_K_WINDOW_STATE_NORMAL: i32 = 0;
pub const GHOST_K_WINDOW_STATE_MAXIMIZED: i32 = 1;
pub const GHOST_K_WINDOW_STATE_MINIMIZED: i32 = 2;
pub const GHOST_K_WINDOW_STATE_FULLSCREEN: i32 = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum GhostCsdType {
    Body = 0, BorderTopLeft = 1, BorderTopRight = 2, BorderBottomLeft = 3,
    BorderBottomRight = 4, BorderTop = 5, BorderBottom = 6, BorderLeft = 7,
    BorderRight = 8, ButtonClose = 9, ButtonMaximize = 10, ButtonMinimize = 11,
    ButtonMenu = 12, Titlebar = 13,
}
pub const GHOST_K_CSD_TYPE_NUM: usize = GhostCsdType::Titlebar as usize + 1;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GhostCsdElem {
    pub ty: GhostCsdType,
    /// bounds[axis][min,max], origin top-left as GHOST reports it.
    pub bounds: [[i32; 2]; 2],
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GhostCsdLayout { pub buttons: Vec<GhostCsdType> }

pub fn wm_window_csd_fractional_scale_apply(value: i32, fractional_scale: [i32; 2]) -> i32 {
    (value * fractional_scale[1]) / fractional_scale[0]
}
/// Lay out body, side buttons and titlebar. Buttons listed before the
/// titlebar entry go left in order; those after it go right, reversed.
/// A `None` layout yields just body + titlebar.
pub fn wm_window_csd_layout_callback(
    window_size: [i32; 2], fractional_scale: [i32; 2], window_state: i32,
    csd_layout: Option<&GhostCsdLayout>,
) -> Vec<GhostCsdElem> {
    debug_assert_ne!(window_state, GHOST_K_WINDOW_STATE_FULLSCREEN);
    let title = wm_window_csd_fractional_scale_apply(25, fractional_scale);
    let mut elems = Vec::new();
    elems.push(GhostCsdElem { ty: GhostCsdType::Body,
        bounds: [[0, window_size[0]], [title, window_size[1]]] });
    if let Some(layout) = csd_layout {
        let mut title_index = 0usize;
        let mut button_index = 0i32;
        for (i, &b) in layout.buttons.iter().enumerate() {
            if b == GhostCsdType::Titlebar { title_index = i; break; }
            elems.push(GhostCsdElem { ty: b, bounds: [
                [title * button_index, title + title * button_index], [0, title]] });
            button_index += 1;
        }
        let mut button_index = 0i32;
        for i in (title_index + 1..layout.buttons.len()).rev() {
            elems.push(GhostCsdElem { ty: layout.buttons[i], bounds: [
                [(window_size[0] - title) - title * button_index,
                 window_size[0] - title * button_index], [0, title]] });
            button_index += 1;
        }
    }
    elems.push(GhostCsdElem { ty: GhostCsdType::Titlebar,
        bounds: [[0, window_size[0]], [0, title]] });
    elems
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rcti { pub xmin: i32, pub xmax: i32, pub ymin: i32, pub ymax: i32 }
/// Body rect in Blender (bottom-left origin) coordinates.
pub fn wm_window_csd_rect_calc(
    win_size: [i32; 2], dpi_hint: i32, window_state: i32,
    csd_layout: Option<&GhostCsdLayout>,
) -> Rcti {
    let elems = wm_window_csd_layout_callback(
        win_size, [GHOST_CSD_DPI_FRACTIONAL_BASE, dpi_hint], window_state, csd_layout);
    match elems.iter().find(|e| e.ty == GhostCsdType::Body) {
        Some(e) => Rcti { xmin: e.bounds[0][0], xmax: e.bounds[0][1],
            ymin: win_size[1] - e.bounds[1][1], ymax: win_size[1] - e.bounds[1][0] },
        None => Rcti { xmin: 0, xmax: win_size[0], ymin: 0, ymax: win_size[1] },
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn layout_left_right_buttons() {
        let layout = GhostCsdLayout { buttons: vec![
            GhostCsdType::ButtonMenu, GhostCsdType::Titlebar,
            GhostCsdType::ButtonMinimize, GhostCsdType::ButtonClose] };
        let elems = wm_window_csd_layout_callback([800, 600], [96, 96], 0, Some(&layout));
        assert_eq!(elems.len(), 5);
        assert_eq!(elems[0].bounds, [[0, 800], [25, 600]]);
        assert_eq!(elems[1].bounds[0], [0, 25]);           // menu, left
        assert_eq!(elems[2].ty, GhostCsdType::ButtonClose);
        assert_eq!(elems[2].bounds[0], [775, 800]);        // close, far right
        assert_eq!(elems[3].bounds[0], [750, 775]);        // minimize next
        assert_eq!(elems[4].ty, GhostCsdType::Titlebar);
    }
    #[test] fn rect_flips_y_and_scales() {
        let r = wm_window_csd_rect_calc([800, 600], 192, 0, None);
        assert_eq!(r, Rcti { xmin: 0, xmax: 800, ymin: 0, ymax: 550 });
        assert_eq!(wm_window_csd_fractional_scale_apply(25, [96, 144]), 37);
    }
}
