//! 2D viewport / ortho setup plans (stand-in port).
//! GPU viewport, scissor and matrix calls are returned as a plan record.
pub const ORIGINAL_PATH: &str = "source/blender/windowmanager/intern/wm_subwindow.cc";
pub const ORIGINAL_LINES: u32 = 150;
pub const STATUS: &str = "written-partial: GPU viewport/scissor/matrix calls modelled as plan records";
pub const GLA_PIXEL_OFS: f32 = 0.375;
// Ortho clip defaults used by the GPU matrix helpers.
pub const GPU_MATRIX_ORTHO_CLIP_NEAR_DEFAULT: f32 = -1.0;
pub const GPU_MATRIX_ORTHO_CLIP_FAR_DEFAULT: f32 = 1.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rcti { pub xmin: i32, pub xmax: i32, pub ymin: i32, pub ymax: i32 }
impl Rcti {
    pub fn size_x(&self) -> i32 { self.xmax - self.xmin }
    pub fn size_y(&self) -> i32 { self.ymax - self.ymin }
    pub fn intersect(&self, o: &Rcti) -> Rcti {
        Rcti { xmin: self.xmin.max(o.xmin), xmax: self.xmax.min(o.xmax),
               ymin: self.ymin.max(o.ymin), ymax: self.ymax.min(o.ymax) }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ViewportPlan {
    pub viewport: [i32; 4], pub scissor: [i32; 4],
    pub ortho: [f32; 6], pub identity_modelview: bool,
}
fn plan(viewport: [i32; 4], scissor: [i32; 4], ortho: [f32; 6]) -> ViewportPlan {
    ViewportPlan { viewport, scissor, ortho, identity_modelview: true }
}
pub fn wm_ortho2(x1: f32, x2: f32, y1: f32, y2: f32) -> [f32; 6] {
    // Degenerate ranges are widened by one unit to avoid GL errors.
    let x2 = if x2 == x1 { x2 + 1.0 } else { x2 };
    let y2 = if y2 == y1 { y2 + 1.0 } else { y2 };
    [x1, x2, y1, y2, GPU_MATRIX_ORTHO_CLIP_NEAR_DEFAULT, GPU_MATRIX_ORTHO_CLIP_FAR_DEFAULT]
}
fn ortho_offset(x: f32, y: f32, ofs: f32) -> [f32; 6] { wm_ortho2(ofs, x + ofs, ofs, y + ofs) }
pub fn wm_ortho2_pixelspace(x: f32, y: f32) -> [f32; 6] { ortho_offset(x, y, -GLA_PIXEL_OFS) }
pub fn wm_ortho2_region_pixelspace(winx: i32, winy: i32) -> [f32; 6] {
    ortho_offset(winx as f32, winy as f32, -0.01)
}
pub fn wm_viewport(winrct: &Rcti) -> ViewportPlan {
    let (w, h) = (winrct.size_x() + 1, winrct.size_y() + 1);
    plan([winrct.xmin, winrct.ymin, w, h], [winrct.xmin, winrct.ymin, w, h],
         wm_ortho2_pixelspace(w as f32, h as f32))
}
/// Partial redraw: returns (draw rect, plan). A zero-width partial rect
/// means the full region, with the one-pixel scissor pad that convention needs.
pub fn wm_partial_viewport(winrct: &Rcti, partialrct: &Rcti) -> (Rcti, ViewportPlan) {
    let (drawrct, scissor_pad) = if partialrct.xmin == partialrct.xmax {
        (*winrct, true)
    } else { (winrct.intersect(partialrct), false) };
    let (w, h) = (winrct.size_x() + 1, winrct.size_y() + 1);
    let mut sw = drawrct.size_x(); let mut sh = drawrct.size_y();
    if scissor_pad { sw += 1; sh += 1; }
    (drawrct, plan([0, 0, w, h],
        [drawrct.xmin - winrct.xmin, drawrct.ymin - winrct.ymin, sw, sh],
        wm_ortho2_pixelspace(w as f32, h as f32)))
}
pub fn wm_window_viewport_ex(win_size: [i32; 2], offset: f32) -> ViewportPlan {
    plan([0, 0, win_size[0], win_size[1]], [0, 0, win_size[0], win_size[1]],
         ortho_offset(win_size[0] as f32, win_size[1] as f32, offset))
}
pub fn wm_window_viewport(win_size: [i32; 2]) -> ViewportPlan {
    wm_window_viewport_ex(win_size, -GLA_PIXEL_OFS)
}
pub fn wm_window_viewport_title_ex(rect: &Rcti, offset: f32) -> ViewportPlan {
    // Note: original passes xmax/ymax as width/height here.
    plan([rect.xmin, rect.ymin, rect.xmax, rect.ymax],
         [rect.xmin, rect.ymin, rect.xmax, rect.ymax],
         ortho_offset(rect.xmax as f32, rect.ymax as f32, offset))
}
pub fn wm_window_viewport_title(rect: &Rcti) -> ViewportPlan {
    wm_window_viewport_title_ex(rect, -GLA_PIXEL_OFS)
}
/// Column-major orthographic projection for the window rect.
pub fn wm_get_projection_matrix(winrct: &Rcti) -> [[f32; 4]; 4] {
    let w = (winrct.size_x() + 1) as f32; let h = (winrct.size_y() + 1) as f32;
    orthographic_m4(-GLA_PIXEL_OFS, w - GLA_PIXEL_OFS, -GLA_PIXEL_OFS, h - GLA_PIXEL_OFS,
                    GPU_MATRIX_ORTHO_CLIP_NEAR_DEFAULT, GPU_MATRIX_ORTHO_CLIP_FAR_DEFAULT)
}
pub fn orthographic_m4(l: f32, r: f32, b: f32, t: f32, n: f32, f: f32) -> [[f32; 4]; 4] {
    let mut m = [[0.0; 4]; 4];
    m[0][0] = 2.0 / (r - l); m[1][1] = 2.0 / (t - b); m[2][2] = -2.0 / (f - n); m[3][3] = 1.0;
    m[3][0] = -(r + l) / (r - l); m[3][1] = -(t + b) / (t - b); m[3][2] = -(f + n) / (f - n);
    m
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn viewport_sizes_include_far_edge() {
        let p = wm_viewport(&Rcti { xmin: 10, xmax: 109, ymin: 20, ymax: 69 });
        assert_eq!(p.viewport, [10, 20, 100, 50]);
        assert_eq!(p.ortho[1], 100.0 - GLA_PIXEL_OFS);
    }
    #[test] fn partial_and_full() {
        let win = Rcti { xmin: 0, xmax: 99, ymin: 0, ymax: 49 };
        let (d, p) = wm_partial_viewport(&win, &Rcti { xmin: 5, xmax: 5, ymin: 0, ymax: 0 });
        assert_eq!(d, win); assert_eq!(p.scissor, [0, 0, 100, 50]);
        let (d, p) = wm_partial_viewport(&win, &Rcti { xmin: 10, xmax: 30, ymin: 5, ymax: 15 });
        assert_eq!(d.size_x(), 20); assert_eq!(p.scissor, [10, 5, 20, 10]);
    }
    #[test] fn degenerate_ortho_widened() { assert_eq!(wm_ortho2(1.0, 1.0, 2.0, 2.0)[..4], [1.0, 2.0, 2.0, 3.0]); }
}
