// Client-side-decoration titlebar/corner drawing plans (stand-in port).
// Geometry, colours and icon choice are real; GPU/BLF calls are plans.
pub const ORIGINAL_PATH: &str = "source/blender/windowmanager/intern/wm_window_csd_draw.cc";
pub const ORIGINAL_LINES: u32 = 377;
pub const STATUS: &str = "written-partial: GPU immediate-mode and BLF text/icon drawing modelled as plans";
pub const GHOST_CSD_DPI_FRACTIONAL_BASE: i32 = 96;
pub const WM_WINDOW_CSD_CORNER_RADIUS: i32 = 12;
pub const GLA_PIXEL_OFS: f32 = 0.375;
pub const ICON_DEFAULT_HEIGHT: i32 = 16;
pub const GHOST_K_WINDOW_STATE_NORMAL: i32 = 0;
pub const GHOST_K_WINDOW_STATE_MAXIMIZED: i32 = 1;
pub const GHOST_K_WINDOW_TILED_LEFT: u32 = 1 << 0;
pub const GHOST_K_WINDOW_TILED_RIGHT: u32 = 1 << 1;
pub const GHOST_K_WINDOW_TILED_TOP: u32 = 1 << 2;
pub const GHOST_K_WINDOW_TILED_BOTTOM: u32 = 1 << 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum GhostCsdType {
    Body = 0, BorderTopLeft = 1, BorderTopRight = 2, BorderBottomLeft = 3,
    BorderBottomRight = 4, BorderTop = 5, BorderBottom = 6, BorderLeft = 7,
    BorderRight = 8, ButtonClose = 9, ButtonMaximize = 10, ButtonMinimize = 11,
    ButtonMenu = 12, Titlebar = 13,
}
pub const GHOST_K_CSD_TYPE_NUM: usize = 14;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GhostCsdElem { pub ty: GhostCsdType, pub bounds: [[i32; 2]; 2] }
#[derive(Clone, Debug, Default)]
pub struct GhostCsdLayout { pub buttons: Vec<GhostCsdType> }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rcti { pub xmin: i32, pub xmax: i32, pub ymin: i32, pub ymax: i32 }
impl Rcti {
    pub fn size_x(&self) -> i32 { self.xmax - self.xmin }
    pub fn size_y(&self) -> i32 { self.ymax - self.ymin }
    pub fn cent_x(&self) -> i32 { (self.xmin + self.xmax) / 2 }
    pub fn cent_y(&self) -> i32 { (self.ymin + self.ymax) / 2 }
}
pub fn fractional_scale_apply(value: i32, scale: [i32; 2]) -> i32 { value * scale[1] / scale[0] }
/// Local copy of the CSD layout geometry (body, buttons, titlebar).
pub fn csd_layout_elems(win_size: [i32; 2], dpi: u16, layout: Option<&GhostCsdLayout>)
    -> Vec<GhostCsdElem>
{
    let title = fractional_scale_apply(25, [GHOST_CSD_DPI_FRACTIONAL_BASE, dpi as i32]);
    let mut elems = vec![GhostCsdElem { ty: GhostCsdType::Body,
        bounds: [[0, win_size[0]], [title, win_size[1]]] }];
    if let Some(layout) = layout {
        let mut title_index = 0usize; let mut idx = 0i32;
        for (i, &b) in layout.buttons.iter().enumerate() {
            if b == GhostCsdType::Titlebar { title_index = i; break; }
            elems.push(GhostCsdElem { ty: b, bounds: [[title * idx, title + title * idx], [0, title]] });
            idx += 1;
        }
        let mut idx = 0i32;
        for i in (title_index + 1..layout.buttons.len()).rev() {
            elems.push(GhostCsdElem { ty: layout.buttons[i], bounds: [
                [(win_size[0] - title) - title * idx, win_size[0] - title * idx], [0, title]] });
            idx += 1;
        }
    }
    elems.push(GhostCsdElem { ty: GhostCsdType::Titlebar,
        bounds: [[0, win_size[0]], [0, title]] });
    elems
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CsdButtonIcon { Close, Dock, CheckboxDehlt, Dot, Blender }
#[derive(Clone, Debug, PartialEq)]
pub struct CsdButtonDraw {
    pub ty: GhostCsdType, pub icon: CsdButtonIcon,
    pub center: [i32; 2], pub radius: i32, pub icon_xy: [i32; 2], pub icon_size: i32,
}
#[derive(Clone, Debug, PartialEq)]
pub struct CsdTitlebarPlan {
    pub clear_color: Option<[f32; 4]>,
    pub title_rect: Rcti,
    pub title_color: Option<[u8; 4]>,
    pub title_position: Option<[f32; 3]>,
    pub title_font_size: i32,
    pub title_shadow_outline: bool,
    pub button_disc_color: [f32; 4],
    pub buttons: Vec<CsdButtonDraw>,
}
pub struct TitlebarInputs<'a> {
    pub win_size: [i32; 2], pub win_state: i32, pub layout: Option<&'a GhostCsdLayout>,
    pub is_active: bool, pub dpi: u16, pub title: Option<&'a str>,
    pub font_id: i32, pub font_size: i32,
    pub border_color: Option<[u8; 3]>, pub text_color: [u8; 3], pub alpha: f32,
    /// Measured title width / descender / line height from the font system.
    pub title_width: i32, pub title_descender: i32, pub title_line_height: i32,
}
pub fn wm_window_csd_draw_titlebar_ex(inp: &TitlebarInputs) -> Option<CsdTitlebarPlan> {
    let orig = csd_layout_elems(inp.win_size, inp.dpi, inp.layout);
    if orig.is_empty() { return None; }
    let clear_color = inp.border_color.map(|c| [
        c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0, 1.0]);
    // Index by type, flipping Y into Blender coordinates.
    let mut by_type: Vec<Option<GhostCsdElem>> = vec![None; GHOST_K_CSD_TYPE_NUM];
    for mut e in orig {
        e.bounds[1] = [inp.win_size[1] - e.bounds[1][1], inp.win_size[1] - e.bounds[1][0]];
        by_type[e.ty as usize] = Some(e);
    }
    let tb = by_type[GhostCsdType::Titlebar as usize]?;
    let title_rect = Rcti { xmin: tb.bounds[0][0], xmax: tb.bounds[0][1],
        ymin: tb.bounds[1][0], ymax: tb.bounds[1][1] };
    let rect_size_y = title_rect.size_y();
    let scale = [GHOST_CSD_DPI_FRACTIONAL_BASE, inp.dpi as i32];
    let (mut title_color, mut title_position) = (None, None);
    if inp.title.is_some() {
        let a = (255.0 * inp.alpha) as u8;
        let rgb = if !inp.is_active {
            match inp.border_color {
                Some(b) => [((b[0] as i32 + inp.text_color[0] as i32) / 2) as u8,
                            ((b[1] as i32 + inp.text_color[1] as i32) / 2) as u8,
                            ((b[2] as i32 + inp.text_color[2] as i32) / 2) as u8],
                None => [inp.text_color[0] / 2, inp.text_color[1] / 2, inp.text_color[2] / 2],
            }
        } else { inp.text_color };
        title_color = Some([rgb[0], rgb[1], rgb[2], a]);
        let offset_y = if rect_size_y > inp.title_line_height {
            (rect_size_y - inp.title_line_height) / 2 } else { 0 };
        title_position = Some([
            (title_rect.xmin + (title_rect.cent_x() - inp.title_width / 2)) as f32 - GLA_PIXEL_OFS,
            (-inp.title_descender + offset_y) as f32 - GLA_PIXEL_OFS, 0.0]);
    }
    let button_disc_color = if inp.border_color.is_some() {
        [1.0, 1.0, 1.0, 0.15] } else { [0.25, 0.25, 0.25, 0.5 * inp.alpha] };
    let icon_size = fractional_scale_apply(ICON_DEFAULT_HEIGHT, scale);
    let margin = rect_size_y / 12;
    let kinds = [
        (GhostCsdType::ButtonClose, CsdButtonIcon::Close),
        (GhostCsdType::ButtonMaximize,
         if inp.win_state == GHOST_K_WINDOW_STATE_MAXIMIZED { CsdButtonIcon::Dock }
         else { CsdButtonIcon::CheckboxDehlt }),
        (GhostCsdType::ButtonMinimize, CsdButtonIcon::Dot),
        (GhostCsdType::ButtonMenu, CsdButtonIcon::Blender),
    ];
    let mut buttons = Vec::new();
    for (ty, icon) in kinds {
        let Some(e) = by_type[ty as usize] else { continue };
        let butrect = Rcti { xmin: e.bounds[0][0] - title_rect.xmin,
            xmax: e.bounds[0][1] - title_rect.xmin,
            ymin: e.bounds[1][0] - title_rect.ymin, ymax: e.bounds[1][1] - title_rect.ymin };
        let center = [butrect.cent_x(), butrect.cent_y()];
        buttons.push(CsdButtonDraw { ty, icon, center,
            radius: butrect.size_x() / 2 - margin,
            icon_xy: [center[0] - icon_size / 2, center[1] - icon_size / 2], icon_size });
    }
    Some(CsdTitlebarPlan { clear_color, title_rect, title_color, title_position,
        title_font_size: fractional_scale_apply(inp.font_size, scale),
        title_shadow_outline: inp.border_color.is_none(), button_disc_color, buttons })
}
/// Window-level wrapper inputs gathered from theme/style (modelled).
pub struct CsdWindowDrawInputs<'a> {
    pub win_size: [i32; 2], pub win_state: i32, pub layout: Option<&'a GhostCsdLayout>,
    pub dpi: u16, pub title: &'a str, pub is_active: bool,
    pub border_color: [u8; 3], pub text_color: [u8; 3],
    pub font_id: i32, pub font_size: i32,
    pub title_width: i32, pub title_descender: i32, pub title_line_height: i32,
}
pub fn wm_window_csd_draw_titlebar(inp: &CsdWindowDrawInputs) -> Option<CsdTitlebarPlan> {
    wm_window_csd_draw_titlebar_ex(&TitlebarInputs {
        win_size: inp.win_size, win_state: inp.win_state, layout: inp.layout,
        is_active: inp.is_active, dpi: inp.dpi, title: Some(inp.title),
        font_id: inp.font_id, font_size: inp.font_size,
        border_color: Some(inp.border_color), text_color: inp.text_color, alpha: 1.0,
        title_width: inp.title_width, title_descender: inp.title_descender,
        title_line_height: inp.title_line_height })
}
/// Alpha clear plan; `None` when the window has no alpha channel.
pub fn wm_window_csd_clear_alpha(has_alpha: bool, win_size: [i32; 2])
    -> Option<(Rcti, [f32; 4])>
{
    has_alpha.then_some((Rcti { xmin: 0, xmax: win_size[0], ymin: 0, ymax: win_size[1] },
        [0.0, 0.0, 0.0, 1.0]))
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CornerMaskPlan { pub rect: [f32; 4], pub color: [f32; 4], pub radii: [f32; 4] }
/// Rounded-corner mask: radius only in normal state, zero on tiled corners
/// (order: right-top, left-top, left-bottom, right-bottom as upstream).
pub fn wm_window_csd_draw_corner_mask(
    has_alpha: bool, win_state: i32, dpi_hint: i32, tiled_edges: u32, win_size: [i32; 2],
) -> Option<CornerMaskPlan> {
    if !has_alpha { return None; }
    let radius = if win_state == GHOST_K_WINDOW_STATE_NORMAL {
        fractional_scale_apply(WM_WINDOW_CSD_CORNER_RADIUS,
            [GHOST_CSD_DPI_FRACTIONAL_BASE, dpi_hint])
    } else { 0 };
    if radius <= 0 { return None; }
    let corner_edges = [
        GHOST_K_WINDOW_TILED_RIGHT | GHOST_K_WINDOW_TILED_TOP,
        GHOST_K_WINDOW_TILED_LEFT | GHOST_K_WINDOW_TILED_TOP,
        GHOST_K_WINDOW_TILED_LEFT | GHOST_K_WINDOW_TILED_BOTTOM,
        GHOST_K_WINDOW_TILED_RIGHT | GHOST_K_WINDOW_TILED_BOTTOM,
    ];
    let radii = corner_edges.map(|e| if tiled_edges & e != 0 { 0.0 } else { radius as f32 });
    if radii.iter().all(|&r| r == 0.0) { return None; }
    Some(CornerMaskPlan {
        rect: [0.0, win_size[0] as f32, 0.0, win_size[1] as f32],
        color: [0.0, 0.0, 0.0, 1.0], radii })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn titlebar_plan() {
        let layout = GhostCsdLayout { buttons: vec![GhostCsdType::Titlebar,
            GhostCsdType::ButtonMinimize, GhostCsdType::ButtonClose] };
        let plan = wm_window_csd_draw_titlebar_ex(&TitlebarInputs {
            win_size: [800, 600], win_state: 0, layout: Some(&layout), is_active: false,
            dpi: 96, title: Some("Blender"), font_id: 0, font_size: 11,
            border_color: Some([40, 40, 40]), text_color: [200, 200, 200], alpha: 1.0,
            title_width: 100, title_descender: -3, title_line_height: 14 }).unwrap();
        assert_eq!(plan.title_rect.ymin, 575);
        assert_eq!(plan.title_color, Some([120, 120, 120, 255]));
        assert_eq!(plan.buttons.len(), 2);
        assert_eq!(plan.buttons[0].icon, CsdButtonIcon::Close);
    }
    #[test] fn corner_mask_tiling() {
        let p = wm_window_csd_draw_corner_mask(true, 0, 96,
            GHOST_K_WINDOW_TILED_LEFT | GHOST_K_WINDOW_TILED_TOP, [800, 600]).unwrap();
        // Upstream: any tiled-edge overlap squares the corner; LEFT|TOP
        // overlaps RT/LT/LB, only RB stays rounded.
        assert_eq!(p.radii, [0.0, 0.0, 0.0, 12.0]);
        assert!(wm_window_csd_draw_corner_mask(true, 1, 96, 0, [800, 600]).is_none());
        assert!(wm_window_csd_clear_alpha(false, [1, 1]).is_none());
    }
}
