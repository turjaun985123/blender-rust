//! Small helpers: tile bounds in view space and the path shown in the
//! UI for a (possibly library) directory.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_file/file_utils.cc";
pub const ORIGINAL_LINES: u32 = 44;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RectI { pub xmin: i32, pub xmax: i32, pub ymin: i32, pub ymax: i32 }

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FileLayout {
    pub tile_w: i32, pub tile_h: i32,
    pub tile_border_x: i32, pub tile_border_y: i32,
    pub flow_columns: i32, pub rows: i32, pub flag: i32,
}
pub const FILE_LAYOUT_HOR: i32 = 1;
pub const FILE_LAYOUT_VER: i32 = 2;

/// Tile position in layout space. Horizontal layouts flow down columns
/// of `rows` entries; vertical layouts flow across `flow_columns`.
/// (Stand-in for the layout helper the original calls.)
pub fn layout_tilepos(layout: &FileLayout, file: i32) -> (i32, i32) {
    let step_x = layout.tile_w + 2 * layout.tile_border_x;
    let step_y = layout.tile_h + 2 * layout.tile_border_y;
    if layout.flag & FILE_LAYOUT_HOR != 0 {
        let rows = layout.rows.max(1);
        ((file / rows) * step_x, (file % rows) * step_y)
    } else {
        let cols = layout.flow_columns.max(1);
        ((file % cols) * step_x, (file / cols) * step_y)
    }
}

/// Bounds of tile `file`, converting the layout-space top edge into
/// view space using the region's total height.
pub fn file_tile_boundbox(
    region_tot_ymax: i32,
    layout: &FileLayout,
    file: i32,
) -> RectI {
    let (xmin, tile_ymax) = layout_tilepos(layout, file);
    let ymax = region_tot_ymax - tile_ymax;
    RectI {
        xmin,
        xmax: xmin + layout.tile_w + layout.tile_border_x,
        ymin: ymax - layout.tile_h - layout.tile_border_y,
        ymax,
    }
}

fn has_blend_extension(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    lower.ends_with(".blend")
}

/// If the path leads to a `.blend` file, strip a trailing slash for
/// display; otherwise return the path unchanged.
pub fn file_path_to_ui_path(path: &str) -> String {
    let stripped = path.trim_end_matches(['/', '\\']);
    // A lone root slash must survive stripping.
    let stripped = if stripped.is_empty() && !path.is_empty() { path } else { stripped };
    if has_blend_extension(stripped) {
        stripped.to_string()
    } else {
        path.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tile_bounds_vertical() {
        let layout = FileLayout { tile_w: 100, tile_h: 80, tile_border_x: 5,
            tile_border_y: 4, flow_columns: 3, rows: 0, flag: FILE_LAYOUT_VER };
        assert_eq!(file_tile_boundbox(1000, &layout, 0),
                   RectI { xmin: 0, xmax: 105, ymin: 916, ymax: 1000 });
        let r = file_tile_boundbox(1000, &layout, 4);
        assert_eq!((r.xmin, r.ymax), (110, 912));
    }
    #[test]
    fn ui_path_strips_only_for_blend() {
        assert_eq!(file_path_to_ui_path("/a/b.blend/"), "/a/b.blend");
        assert_eq!(file_path_to_ui_path("/a/b.blend"), "/a/b.blend");
        assert_eq!(file_path_to_ui_path("/a/dir/"), "/a/dir/");
        assert_eq!(file_path_to_ui_path("/a/B.BLEND//"), "/a/B.BLEND");
    }
}
