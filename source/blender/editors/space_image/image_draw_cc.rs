//! Drawing helpers of the image/UV editor: render-info text, sample-line
//! histogram geometry, cache overlay decisions and the UV grid step /
//! snap mathematics. GPU submission is represented as draw commands.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_image/image_draw.cc";
pub const ORIGINAL_LINES: u32 = 647;
pub const STATUS: &str =
    "written-partial: GPU/immediate-mode submission, font rendering and theme lookup represented as draw-command data";

/// DNA `eSpaceImage_Mode` values.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i8)]
pub enum SpaceImageMode {
    View = 0,
    Paint = 1,
    Mask = 2,
    Uv = 3,
}

/// DNA `eSpaceImage_GridShapeSource` values.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i8)]
pub enum GridShapeSource {
    Dynamic = 0,
    Fixed = 1,
    Pixel = 2,
}

/// DNA grid step count, kept in sync with the grid fragment shader.
pub const SI_GRID_STEPS_LEN: usize = 8;

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct View2D {
    pub cur: [f32; 4],  // xmin, xmax, ymin, ymax in view space
    pub mask: [f32; 4], // region rectangle in pixels
}
impl View2D {
    pub fn view_to_region(&self, x: f32, y: f32) -> (f32, f32) {
        let fx = (x - self.cur[0]) / (self.cur[1] - self.cur[0]);
        let fy = (y - self.cur[2]) / (self.cur[3] - self.cur[2]);
        (
            self.mask[0] + fx * (self.mask[1] - self.mask[0]),
            self.mask[2] + fy * (self.mask[3] - self.mask[2]),
        )
    }
}

/// Zoom factor used to fade grid lines: mean view/region scale, scaled
/// so the default 256px grid at dimension `d` maps consistently.
pub fn zoom_level(v2d: &View2D, grid_dimension: i32) -> f32 {
    let xzoom = (v2d.cur[1] - v2d.cur[0]) / (v2d.mask[1] - v2d.mask[0]);
    let yzoom = (v2d.cur[3] - v2d.cur[2]) / (v2d.mask[3] - v2d.mask[2]);
    let mut zoom_factor = (xzoom + yzoom) / 2.0;
    zoom_factor *= 256.0 / (grid_dimension as f32).powi(2);
    zoom_factor
}

/// Grid step sizes for both axes.
pub fn grid_steps(
    source: GridShapeSource,
    custom_subdiv: [i32; 2],
    image_size: Option<(i32, i32)>,
    grid_dimension: i32,
) -> ([f32; SI_GRID_STEPS_LEN], [f32; SI_GRID_STEPS_LEN]) {
    let mut x = [0.0f32; SI_GRID_STEPS_LEN];
    let mut y = [0.0f32; SI_GRID_STEPS_LEN];
    for step in 0..SI_GRID_STEPS_LEN {
        match source {
            GridShapeSource::Dynamic => {
                let v = (grid_dimension as f32).powi(step as i32 - SI_GRID_STEPS_LEN as i32);
                x[step] = v;
                y[step] = v;
            }
            GridShapeSource::Fixed => {
                x[step] = 1.0 / custom_subdiv[0] as f32;
                y[step] = 1.0 / custom_subdiv[1] as f32;
            }
            GridShapeSource::Pixel => {
                let (w, h) = image_size.unwrap_or((1, 1));
                x[step] = 1.0 / w.max(1) as f32;
                y[step] = 1.0 / h.max(1) as f32;
            }
        }
    }
    (x, y)
}

/// Increment snap value for the current zoom: the finest grid step whose
/// lines are already visible (with a 3/4-step hysteresis offset).
pub fn increment_snap_value(
    grid_dimension: i32,
    steps: &[f32; SI_GRID_STEPS_LEN],
    zoom_factor: f32,
) -> f32 {
    for &step in steps.iter() {
        let offset = 0.75 * (step - step / grid_dimension as f32);
        if step - offset > zoom_factor {
            return step;
        }
    }
    steps[0]
}

/// A queued 2D draw primitive (stand-in for immediate-mode GPU calls).
#[derive(Debug, Clone, PartialEq)]
pub enum DrawCommand {
    RectFill { rect: [f32; 4], color: [f32; 4] },
    BorderCorners { rect: [f32; 4], zoom: (f32, f32) },
    Line { from: (f32, f32), to: (f32, f32), color: [f32; 4], width: f32 },
    DashedRect { rect: [f32; 4], color: [f32; 4], dash_factor: f32 },
    Text { pos: (f32, f32), size: f32, color: [f32; 4], text: String },
}

/// Render tile info drawn over a render result: translucent black fill
/// behind each tile plus corner marks, then the info strings.
pub fn draw_render_info(
    v2d: &View2D,
    tiles: &[[f32; 4]],
    zoom: (f32, f32),
    info_lines: &[String],
    unit_y: f32,
    ui_scale: f32,
) -> Vec<DrawCommand> {
    let mut cmds = Vec::new();
    for tile in tiles {
        let (x0, y0) = v2d.view_to_region(tile[0], tile[2]);
        let (x1, y1) = v2d.view_to_region(tile[1], tile[3]);
        cmds.push(DrawCommand::RectFill {
            rect: [x0, x1, y0, y1],
            color: [0.0, 0.0, 0.0, 0.25],
        });
        cmds.push(DrawCommand::BorderCorners { rect: *tile, zoom });
    }
    let mut dy = v2d.mask[2] + 0.3 * unit_y;
    for line in info_lines {
        cmds.push(DrawCommand::Text {
            pos: (v2d.mask[0] + 10.0, dy),
            size: 11.0 * ui_scale,
            color: [1.0, 1.0, 1.0, 1.0],
            text: line.clone(),
        });
        dy += unit_y;
    }
    cmds
}

/// Whether the render cache overlay is shown for this space.
pub fn show_cache(mode: SpaceImageMode, is_render_result: bool, overlay_enabled: bool) -> bool {
    overlay_enabled && is_render_result && mode == SpaceImageMode::View
}

/// Cache overlay plus whether the mouse is over a cached tile.
pub fn show_cache_and_mval_over(
    mode: SpaceImageMode,
    is_render_result: bool,
    overlay_enabled: bool,
    tiles: &[[f32; 4]],
    mouse_view: (f32, f32),
) -> (bool, bool) {
    let show = show_cache(mode, is_render_result, overlay_enabled);
    let over = show
        && tiles.iter().any(|t| {
            mouse_view.0 >= t[0] && mouse_view.0 <= t[1] && mouse_view.1 >= t[2]
                && mouse_view.1 <= t[3]
        });
    (show, over)
}

/// Cache tiles as dashed outlines.
pub fn draw_image_cache(tiles: &[[f32; 4]]) -> Vec<DrawCommand> {
    tiles
        .iter()
        .map(|t| DrawCommand::DashedRect {
            rect: *t,
            color: [1.0, 1.0, 1.0, 1.0],
            dash_factor: 0.5,
        })
        .collect()
}

/// Sample-line endpoints in view space, or `None` when no line is active.
pub fn draw_image_sample_line(
    active: bool,
    start: (f32, f32),
    end: (f32, f32),
) -> Option<DrawCommand> {
    active.then_some(DrawCommand::Line {
        from: start,
        to: end,
        color: [1.0, 1.0, 1.0, 1.0],
        width: 1.0,
    })
}

/// Which main-region helpers apply for a mode.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MainHelpers {
    pub render_info: bool,
    pub uv_guides: bool,
    pub mask_overlay: bool,
    pub cursor: bool,
}
pub fn main_helpers(mode: SpaceImageMode, is_render_result: bool) -> MainHelpers {
    MainHelpers {
        render_info: is_render_result,
        uv_guides: mode == SpaceImageMode::Uv,
        mask_overlay: mode == SpaceImageMode::Mask,
        cursor: matches!(mode, SpaceImageMode::Uv | SpaceImageMode::Mask),
    }
}

/// Custom UV region outline: red dashed rectangle.
pub fn draw_image_uv_custom_region(custom: [f32; 4]) -> DrawCommand {
    DrawCommand::DashedRect { rect: custom, color: [1.0, 0.25, 0.25, 1.0], dash_factor: 0.5 }
}

/// Format one render-info line from metadata key/value pairs.
pub fn image_draw_info(pairs: &[(&str, &str)]) -> Vec<String> {
    pairs.iter().map(|(k, v)| format!("{k}: {v}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zoom_and_steps() {
        let v2d = View2D { cur: [0.0, 1.0, 0.0, 1.0], mask: [0.0, 256.0, 0.0, 256.0] };
        // (1/256)*256/100 = 0.01 for dimension 10.
        assert!((zoom_level(&v2d, 10) - 0.01).abs() < 1e-6);
        let (x, _) = grid_steps(GridShapeSource::Dynamic, [1, 1], None, 10);
        assert!((x[7] - 0.1).abs() < 1e-6);
        assert!((x[0] - 1e-8).abs() < 1e-12);
        let (fx, fy) = grid_steps(GridShapeSource::Fixed, [4, 2], None, 10);
        assert_eq!((fx[0], fy[0]), (0.25, 0.5));
        let (px, _) = grid_steps(GridShapeSource::Pixel, [1, 1], Some((512, 256)), 10);
        assert!((px[0] - 1.0 / 512.0).abs() < 1e-9);
    }

    #[test]
    fn snap_picks_visible_step() {
        let (steps, _) = grid_steps(GridShapeSource::Dynamic, [1, 1], None, 10);
        assert_eq!(increment_snap_value(10, &steps, 0.001), 0.01);
        assert_eq!(increment_snap_value(10, &steps, 100.0), steps[0]);
    }

    #[test]
    fn cache_and_helpers() {
        assert!(show_cache(SpaceImageMode::View, true, true));
        assert!(!show_cache(SpaceImageMode::Uv, true, true));
        let (show, over) = show_cache_and_mval_over(
            SpaceImageMode::View,
            true,
            true,
            &[[0.0, 1.0, 0.0, 1.0]],
            (0.5, 0.5),
        );
        assert!(show && over);
        assert!(main_helpers(SpaceImageMode::Mask, false).mask_overlay);
        assert!(draw_image_sample_line(false, (0.0, 0.0), (1.0, 1.0)).is_none());
    }
}
