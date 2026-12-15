// Rust equivalent of the IME composition preview drawing.
// Geometry is computed exactly; rasterisation is recorded as a list
// of rectangles/text runs for a GPU backend to replay.

pub const ORIGINAL_PATH: &str = "source/blender/windowmanager/intern/wm_window_ime_draw.cc";
pub const ORIGINAL_LINES: u32 = 141;
pub const STATUS: &str =
    "written-partial: GPU immediate-mode rasterisation and theme colours recorded as draw commands, not executed";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RectI { pub xmin: i32, pub xmax: i32, pub ymin: i32, pub ymax: i32 }
impl RectI {
    pub fn width(&self) -> i32 { self.xmax - self.xmin }
    pub fn height(&self) -> i32 { self.ymax - self.ymin }
}

#[derive(Clone, Debug, Default)]
pub struct ARegion { pub winx: i32, pub winy: i32 }

#[derive(Clone, Debug, Default)]
pub struct WmImeData {
    pub composite: String,
    /// Byte offset of the caret inside `composite`, -1 for none.
    pub cursor_pos: i32,
    /// Selected byte range, when the IME reports one.
    pub select_range: Option<(usize, usize)>,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct ARegionImeCursor {
    pub rect: RectI,
    pub font_size: i32,
    /// Fixed advance of the mono font at `font_size`.
    pub char_width: i32,
    pub descender: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImeColorRole { Shade, Background, Text, Cursor }

#[derive(Clone, Debug, PartialEq)]
pub enum ImeDrawCommand {
    Rect { rect: RectI, color: ImeColorRole },
    Text { text: String, position: [i32; 2], char_width: i32, color: ImeColorRole },
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ImePreviewDraw {
    pub box_rect: RectI,
    pub baseline_y: i32,
    pub commands: Vec<ImeDrawCommand>,
}

/// Column (display cell) of a byte offset; wide chars count double,
/// combining marks and control chars count zero.
pub fn utf8_offset_to_column(text: &str, byte_offset: usize) -> i32 {
    let mut column = 0i32;
    for (index, ch) in text.char_indices() {
        if index >= byte_offset { break; }
        column += char_columns(ch);
    }
    column
}

fn char_columns(ch: char) -> i32 {
    let cp = ch as u32;
    if cp < 0x20 || (0x300..0x370).contains(&cp) { return 0; }
    let wide = (0x1100..0x1160).contains(&cp)
        || (0x2e80..0xa4cf).contains(&cp)
        || (0xac00..0xd7a4).contains(&cp)
        || (0xf900..0xfaff).contains(&cp)
        || (0xfe30..0xfe6f).contains(&cp)
        || (0xff00..0xff60).contains(&cp)
        || (0x20000..0x2fffd).contains(&cp);
    if wide { 2 } else { 1 }
}

pub fn wm_window_ime_composite_select_range(data: &WmImeData) -> Option<(usize, usize)> {
    data.select_range.filter(|(start, end)| start < end && *end <= data.composite.len())
}

/// Build the preview draw list for one region.
pub fn wm_window_ime_region_preview_draw(
    region: &ARegion, ime_data: &WmImeData, cursor: &ARegionImeCursor, pixelsize: i32,
) -> Option<ImePreviewDraw> {
    if ime_data.composite.is_empty() { return None; }
    let line_height = cursor.rect.height();
    let char_width = cursor.char_width.max(1);
    let columns = utf8_offset_to_column(&ime_data.composite, ime_data.composite.len());
    let border = pixelsize.max(1);

    let box_width = columns * char_width;
    let box_x = cursor.rect.xmin.clamp(0, (region.winx - box_width).max(0));
    let box_y = cursor.rect.ymin.clamp(0, (region.winy - line_height).max(0));
    let box_rect = RectI { xmin: box_x, xmax: box_x + box_width,
                           ymin: box_y, ymax: box_y + line_height };
    let baseline_y = box_rect.ymin - cursor.descender;
    let underline_y = box_rect.ymin;

    let mut commands = vec![
        // Outline, extended on every side except the left (cursor side).
        ImeDrawCommand::Rect {
            rect: RectI { xmin: box_rect.xmin, xmax: box_rect.xmax + border,
                          ymin: box_rect.ymin - border, ymax: box_rect.ymax + border },
            color: ImeColorRole::Shade,
        },
        ImeDrawCommand::Rect { rect: box_rect, color: ImeColorRole::Background },
        ImeDrawCommand::Text {
            text: ime_data.composite.clone(),
            position: [box_rect.xmin, baseline_y],
            char_width,
            color: ImeColorRole::Text,
        },
        ImeDrawCommand::Rect {
            rect: RectI { xmin: box_rect.xmin, xmax: box_rect.xmax,
                          ymin: underline_y, ymax: underline_y + border },
            color: ImeColorRole::Text,
        },
    ];

    if let Some((start, end)) = wm_window_ime_composite_select_range(ime_data) {
        let col_start = utf8_offset_to_column(&ime_data.composite, start).clamp(0, columns);
        let col_end = utf8_offset_to_column(&ime_data.composite, end).clamp(0, columns);
        if col_start < col_end {
            commands.push(ImeDrawCommand::Rect {
                rect: RectI { xmin: box_rect.xmin + col_start * char_width,
                              xmax: box_rect.xmin + col_end * char_width,
                              ymin: underline_y, ymax: underline_y + 2 * border },
                color: ImeColorRole::Text,
            });
        }
    }

    if ime_data.cursor_pos >= 0 {
        let cursor_width = 2 * border;
        let caret_col = utf8_offset_to_column(
            &ime_data.composite, ime_data.cursor_pos as usize);
        let cursor_x = box_rect.xmin
            + (caret_col * char_width).min((box_width - cursor_width).max(0));
        commands.push(ImeDrawCommand::Rect {
            rect: RectI { xmin: cursor_x, xmax: cursor_x + cursor_width,
                          ymin: box_rect.ymin, ymax: box_rect.ymax },
            color: ImeColorRole::Cursor,
        });
    }

    Some(ImePreviewDraw { box_rect, baseline_y, commands })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn setup() -> (ARegion, WmImeData, ARegionImeCursor) {
        (ARegion { winx: 200, winy: 100 },
         WmImeData { composite: "ab".into(), cursor_pos: 1,
                     select_range: Some((0, 1)) },
         ARegionImeCursor { rect: RectI { xmin: 10, xmax: 12, ymin: 20, ymax: 36 },
                            font_size: 12, char_width: 7, descender: -3 })
    }
    #[test]
    fn preview_geometry() {
        let (region, data, cursor) = setup();
        let draw = wm_window_ime_region_preview_draw(&region, &data, &cursor, 1).unwrap();
        assert_eq!(draw.box_rect, RectI { xmin: 10, xmax: 24, ymin: 20, ymax: 36 });
        assert_eq!(draw.baseline_y, 23);
        // outline, background, text, underline, selection, caret
        assert_eq!(draw.commands.len(), 6);
    }
    #[test]
    fn clamps_inside_region_and_empty() {
        let (region, mut data, mut cursor) = setup();
        cursor.rect.xmin = 500;
        cursor.rect.ymin = 500;
        cursor.rect.ymax = 516; // move the whole rect, keep height 16
        let draw = wm_window_ime_region_preview_draw(&region, &data, &cursor, 2).unwrap();
        assert_eq!(draw.box_rect.xmax, 200);
        assert_eq!(draw.box_rect.ymax, 100);
        data.composite.clear();
        assert!(wm_window_ime_region_preview_draw(&region, &data, &cursor, 1).is_none());
    }
    #[test]
    fn columns() {
        assert_eq!(utf8_offset_to_column("a\u{4e2d}b", 4), 3);
        assert_eq!(utf8_offset_to_column("e\u{301}", 3), 1);
    }
}
