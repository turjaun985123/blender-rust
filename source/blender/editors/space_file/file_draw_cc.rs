//! Drawing the file list: path button, tooltips, tile backgrounds,
//! previews/special images/indicator icons, rename field, details
//! columns, column header, empty-list message, banner strip, and the
//! invalid-library / internet-access hint boxes. GPU/UI calls become a
//! draw plan (ordered primitives with geometry and theme roles).

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_file/file_draw.cc";
pub const ORIGINAL_LINES: u32 = 2260;
pub const STATUS: &str =
    "written-partial: GPU/theme/font rendering and thumbnail loading are draw-plan data; text measurement approximated by caller metrics";

pub const FILE_LAYOUT_HOR: i32 = 1;
pub const FILE_LAYOUT_VER: i32 = 2;
pub const FILE_VERTICALDISPLAY: i16 = 1;
pub const FILE_HORIZONTALDISPLAY: i16 = 2;
pub const FILE_IMGDISPLAY: i16 = 3;
pub const FILE_SORT_INVERT: i32 = 1 << 11;
pub const FILE_SEL_HIGHLIGHTED: i32 = 1 << 2;
pub const FILE_SEL_SELECTED: i32 = 1 << 3;
pub const FILE_SEL_EDITING: i32 = 1 << 4;
pub const FILE_TYPE_BLENDER: u32 = 1 << 2;
pub const FILE_TYPE_BLENDER_BACKUP: u32 = 1 << 3;
pub const FILE_TYPE_IMAGE: u32 = 1 << 4;
pub const FILE_TYPE_MOVIE: u32 = 1 << 5;
pub const FILE_TYPE_FTFONT: u32 = 1 << 7;
pub const FILE_TYPE_OBJECT_IO: u32 = 1 << 17;
pub const FILE_TYPE_ASSET: u32 = 1 << 28;
pub const FILE_TYPE_ASSET_ONLINE: u32 = 1 << 29;
pub const FILE_TYPE_DIR: u32 = 1 << 30;
pub const FILE_TYPE_BLENDERLIB: u32 = 1 << 31;
pub const FILE_ATTR_HIDDEN: u32 = 1 << 1;
pub const FILE_ATTR_READONLY: u32 = 1 << 0;
pub const FILE_ATTR_SYSTEM: u32 = 1 << 2;
pub const FILE_ATTR_RESTRICTED: u32 = 1 << 6;
pub const FILE_ATTR_OFFLINE: u32 = 1 << 9;
pub const FILE_ATTR_ANY_LINK: u32 =
    (1 << 10) | (1 << 11) | (1 << 12) | (1 << 13) | (1 << 14) | (1 << 15);
pub const ASSET_LIBRARY_LOCAL: i32 = 1;
pub const ASSET_LIBRARY_ALL: i32 = 2;
pub const ASSET_LIBRARY_CUSTOM: i32 = 100;
pub const ASSET_LIBRARY_USE_REMOTE_URL: u32 = 1 << 2;
pub const ASSET_LIBRARY_PROJECT_DEFINED: u32 = 1 << 4;
pub const G_FLAG_INTERNET_ALLOW: u32 = 1 << 10;
pub const USER_EXTENSION_FLAG_ONLINE_ACCESS_HANDLED: u32 = 1 << 0;
pub const ATTRIBUTE_COLUMN_PADDING_UNITS: f32 = 0.5;
pub const PREVIEW_DRAG_DRAW_SIZE: f32 = 96.0;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RectI { pub xmin: i32, pub xmax: i32, pub ymin: i32, pub ymax: i32 }
impl RectI {
    pub fn size_x(&self) -> i32 { self.xmax - self.xmin }
    pub fn size_y(&self) -> i32 { self.ymax - self.ymin }
    pub fn cent_x(&self) -> i32 { (self.xmin + self.xmax) / 2 }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RectF { pub xmin: f32, pub xmax: f32, pub ymin: f32, pub ymax: f32 }
impl RectF {
    pub fn size_x(&self) -> f32 { self.xmax - self.xmin }
    pub fn cent_x(&self) -> f32 { (self.xmin + self.xmax) / 2.0 }
    pub fn cent_y(&self) -> f32 { (self.ymin + self.ymax) / 2.0 }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AttributeColumn {
    pub name: &'static str,
    pub width: f32,
    pub sort_type: i16,
    pub text_align: i32,
    pub enabled: bool,
}
#[derive(Clone, Debug, PartialEq)]
pub struct FileLayout {
    pub offset_top: i32,
    pub attribute_column_header_h: i32,
    pub prv_w: i32, pub prv_h: i32,
    pub list_padding_top: i32,
    pub tile_w: i32, pub tile_h: i32,
    pub tile_border_x: i32, pub tile_border_y: i32,
    pub prv_border_x: i32, pub prv_border_y: i32,
    pub rows: i32, pub flow_columns: i32,
    pub width: i32, pub height: i32, pub flag: i32,
    pub text_line_height: i32, pub text_lines_count: i32,
    pub attribute_columns: [AttributeColumn; 3],
    pub curr_size: i32,
}
impl Default for FileLayout {
    fn default() -> Self {
        Self {
            offset_top: 0, attribute_column_header_h: 0, prv_w: 0, prv_h: 0,
            list_padding_top: 0, tile_w: 0, tile_h: 0, tile_border_x: 0,
            tile_border_y: 0, prv_border_x: 0, prv_border_y: 0, rows: 1,
            flow_columns: 1, width: 0, height: 0, flag: FILE_LAYOUT_VER,
            text_line_height: 0, text_lines_count: 1,
            attribute_columns: [AttributeColumn::default(); 3], curr_size: 0,
        }
    }
}
impl FileLayout {
    pub fn compact(&self, ui_scale: f32) -> bool {
        self.flag & FILE_LAYOUT_VER != 0
            && self.width as f32 / ui_scale < 500.0
    }
    pub fn tilepos(&self, file: i32) -> (i32, i32) {
        let step_x = self.tile_w + 2 * self.tile_border_x;
        let step_y = self.tile_h + 2 * self.tile_border_y;
        if self.flag & FILE_LAYOUT_HOR != 0 {
            let rows = self.rows.max(1);
            ((file / rows) * step_x, (file % rows) * step_y)
        } else {
            let cols = self.flow_columns.max(1);
            ((file % cols) * step_x, (file / cols) * step_y)
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AssetInfo {
    pub needs_download: bool,
    pub is_local_id: bool,
    pub remote_no_match: bool,
    pub preview_icon: &'static str,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FileDirEntry {
    pub name: String,
    pub relpath: String,
    pub redirection_path: Option<String>,
    pub typeflag: u32,
    pub attributes: u32,
    pub size: u64,
    pub time: i64,
    pub preview_icon_id: i32,
    pub preview_size: Option<(i32, i32)>,
    pub preview_pending: bool,
    pub local_id: Option<String>,
    pub asset: Option<AssetInfo>,
    pub type_icon: &'static str,
    pub size_str: String,
    pub datetime_str: String,
    pub datetime_compact_str: String,
}
impl FileDirEntry {
    pub fn is_currpar(&self) -> bool {
        self.relpath == "." || self.relpath == ".."
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Params {
    pub display: i16,
    pub sort: i16,
    pub flag: i32,
    pub highlight_file: i32,
    pub thumbnail_size: i32,
    pub filter_search: String,
    pub recursion_level: i32,
    pub renamefile: String,
    pub dir: String,
}

/// One primitive of a draw plan.
#[derive(Clone, Debug, PartialEq)]
pub enum Draw {
    RoundBox { rect: RectF, selected: bool, highlighted: bool,
               gradient: bool, roundness_units: f32 },
    Rect { rect: RectF, theme: &'static str, shade: i32 },
    Line { from: (f32, f32), to: (f32, f32), theme: &'static str, shade: i32 },
    Text { rect: RectI, text: String, align: TextAlign, role: &'static str,
           multiline_clipped: bool },
    Icon { x: f32, y: f32, icon: String, alpha: f32, scale: f32,
           border: bool },
    PreviewImage { rect: RectI, checkerboard: bool, premultiplied: bool,
                   alpha: f32, outline: bool },
    SpecialImage { center: (i32, i32), large_icon: &'static str,
                   type_icon: &'static str, alpha: f32, selected: bool },
    Button(ButtonPlan),
    Checkerboard(RectI),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextAlign { Left, Center, Right }

#[derive(Clone, Debug, PartialEq)]
pub struct ButtonPlan {
    pub kind: &'static str,
    pub label: String,
    pub icon: String,
    pub rect: RectI,
    pub operator: Option<&'static str>,
    pub tooltip: String,
    pub disabled: bool,
    pub drag: Option<DragKind>,
    pub alpha: f32,
}
impl Default for ButtonPlan {
    fn default() -> Self {
        Self { kind: "label", label: String::new(), icon: String::new(),
               rect: RectI::default(), operator: None, tooltip: String::new(),
               disabled: false, drag: None, alpha: 1.0 }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub enum DragKind {
    Id(String),
    Asset { import_method: i32, instance_collections: bool },
    Image { path: String, scale: f32 },
    Path(String),
}

/// Directory path text field (10 units wide) with autocomplete; disabled
/// while a blend library is loaded.
pub fn ed_file_path_button(
    unit_x: i32,
    unit_y: i32,
    library_loaded: bool,
) -> ButtonPlan {
    ButtonPlan {
        kind: "text", rect: RectI { xmin: 0, xmax: unit_x * 10,
                                    ymin: 0, ymax: unit_y },
        tooltip: "File path".into(), disabled: library_loaded,
        label: "directory".into(), ..Default::default()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum TooltipField {
    Header(String),
    Spacer,
    Normal(String),
    Alert(String),
    Image { width: i32, height: i32, border: bool, checkerboard: bool,
            premultiplied: bool, text_color: bool },
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TooltipInputs {
    pub full_path: String,
    pub parent_dir: String,
    pub blender_version: Option<String>,
    pub image_dimensions: Option<(String, String)>,
    pub movie_dimensions: Option<(String, String)>,
    pub movie_frames_fps_duration: Option<(String, String, String)>,
    pub modified: String,
    pub size_human: String,
    pub size_grouped: String,
    pub thumb_size: Option<(i32, i32)>,
    pub ui_scale: f32,
}

pub fn file_draw_tooltip(
    file: &FileDirEntry,
    params: &Params,
    input: &TooltipInputs,
) -> Vec<TooltipField> {
    let mut fields = vec![
        TooltipField::Header(file.name.clone()),
        TooltipField::Spacer,
    ];
    if file.typeflag & FILE_TYPE_BLENDERLIB == 0 {
        if params.recursion_level > 0 {
            fields.push(TooltipField::Normal(input.parent_dir.clone()));
        }
        if let Some(target) = &file.redirection_path {
            fields.push(TooltipField::Normal(format!("Link target: {target}")));
        }
        if file.attributes & FILE_ATTR_OFFLINE != 0 {
            fields.push(TooltipField::Alert("This file is offline".into()));
        }
        if file.attributes & FILE_ATTR_READONLY != 0 {
            fields.push(TooltipField::Alert("This file is read-only".into()));
        }
        if file.attributes & (FILE_ATTR_SYSTEM | FILE_ATTR_RESTRICTED) != 0 {
            fields.push(TooltipField::Alert(
                "This is a restricted system file".into()));
        }
        if file.typeflag & (FILE_TYPE_BLENDER | FILE_TYPE_BLENDER_BACKUP) != 0 {
            if let Some(version) = &input.blender_version {
                fields.push(TooltipField::Normal(format!("Blender {version}")));
                fields.push(TooltipField::Spacer);
            }
        } else if file.typeflag & FILE_TYPE_IMAGE != 0 {
            if let Some((w, h)) = &input.image_dimensions {
                fields.push(TooltipField::Normal(format!("{w} \u{d7} {h}")));
                fields.push(TooltipField::Spacer);
            }
        } else if file.typeflag & FILE_TYPE_MOVIE != 0 {
            if let Some((w, h)) = &input.movie_dimensions {
                fields.push(TooltipField::Normal(format!("{w} \u{d7} {h}")));
            }
            if let Some((frames, fps, duration)) =
                &input.movie_frames_fps_duration
            {
                fields.push(TooltipField::Normal(
                    format!("{frames} Frames @ {fps} FPS")));
                fields.push(TooltipField::Normal(format!("{duration} seconds")));
                fields.push(TooltipField::Spacer);
            }
        }
        fields.push(TooltipField::Normal(
            format!("Modified: {}", input.modified)));
        if file.typeflag & FILE_TYPE_DIR == 0 && file.size > 0 {
            if file.size < 10000 {
                fields.push(TooltipField::Normal(format!(
                    "Size: {} ({} bytes)", input.size_human, input.size_grouped)));
            } else {
                fields.push(TooltipField::Normal(
                    format!("Size: {}", input.size_human)));
            }
        }
    }
    if let Some((tw, th)) = input.thumb_size {
        let scale_base = if file.typeflag & FILE_TYPE_FTFONT != 0 {
            512.0
        } else if params.display != FILE_IMGDISPLAY {
            96.0
        } else {
            0.0
        };
        if scale_base > 0.0 {
            if file.typeflag & FILE_TYPE_FTFONT == 0 {
                fields.push(TooltipField::Spacer);
            }
            fields.push(TooltipField::Spacer);
            let scale = scale_base * input.ui_scale / tw.max(th) as f32;
            fields.push(TooltipField::Image {
                width: (tw as f32 * scale) as i32,
                height: (th as f32 * scale) as i32,
                border: file.typeflag & FILE_TYPE_FTFONT == 0,
                checkerboard: file.typeflag & FILE_TYPE_FTFONT == 0,
                premultiplied: file.typeflag & FILE_TYPE_FTFONT == 0,
                text_color: file.typeflag & FILE_TYPE_FTFONT != 0,
            });
        }
    }
    fields
}

pub fn draw_tile_background(
    rect: RectI,
    selected: bool,
    highlighted: bool,
    shaded: bool,
    roundness_units: f32,
) -> Draw {
    Draw::RoundBox {
        rect: RectF { xmin: rect.xmin as f32, xmax: rect.xmax as f32,
                      ymin: rect.ymin as f32, ymax: rect.ymax as f32 },
        selected, highlighted, gradient: shaded, roundness_units,
    }
}

/// Drag payload choice for a tile button.
pub fn file_but_enable_drag(
    file: &FileDirEntry,
    browse_assets: bool,
    import_method: i32,
    import_flags: i32,
    path: &str,
    has_preview_image: bool,
    scale: f32,
) -> Option<DragKind> {
    if let Some(id) = &file.local_id {
        return Some(DragKind::Id(id.clone()));
    }
    if browse_assets && file.typeflag & FILE_TYPE_ASSET != 0 {
        if import_method <= -1 {
            return None;
        }
        // Instance-collections flag depends on link/pack vs append.
        let bit = if import_method == 0 || import_method == 4 { 1 } else { 2 };
        return Some(DragKind::Asset {
            import_method,
            instance_collections: import_flags & bit != 0,
        });
    }
    if has_preview_image {
        Some(DragKind::Image { path: path.to_string(), scale })
    } else {
        Some(DragKind::Path(path.to_string()))
    }
}

pub fn file_add_icon_but(
    tile: RectI,
    icon: &str,
    is_preview_icon: bool,
    width: i32,
    height: i32,
    padx: i32,
    dimmed: bool,
) -> ButtonPlan {
    let x = tile.xmin + padx;
    let y = tile.ymin + ((tile.size_y() - height) as f32 / 2.0).round() as i32;
    ButtonPlan {
        kind: if is_preview_icon { "icon_preview" } else { "icon" },
        icon: icon.to_string(),
        rect: RectI { xmin: x, xmax: x + width, ymin: y, ymax: y + height },
        alpha: if dimmed { 0.3 } else { 1.0 },
        ..Default::default()
    }
}
pub fn file_add_overlay_icon_but(
    pos_x: i32,
    pos_y: i32,
    icon: &str,
    icon_w: i32,
    icon_h: i32,
) -> ButtonPlan {
    ButtonPlan {
        kind: "icon", icon: icon.to_string(),
        rect: RectI { xmin: pos_x, xmax: pos_x + icon_w,
                      ymin: pos_y, ymax: pos_y + icon_h },
        alpha: 0.6, ..Default::default()
    }
}

/// Clip a string in the middle to `max_chars`, keeping both ends.
pub fn clip_middle(text: &str, max_chars: usize) -> String {
    let chars: Vec<char> = text.chars().collect();
    if chars.len() <= max_chars || max_chars == 0 {
        return text.to_string();
    }
    if max_chars <= 3 {
        return chars[..max_chars].iter().collect();
    }
    let keep = max_chars - 3;
    let head = keep / 2 + keep % 2;
    let tail = keep / 2;
    let mut out: String = chars[..head].iter().collect();
    out.push_str("...");
    out.extend(&chars[chars.len() - tail..]);
    out
}

pub fn file_draw_string(
    sx: i32,
    sy: i32,
    text: &str,
    width: f32,
    height: i32,
    align: TextAlign,
    char_width: f32,
) -> Option<Draw> {
    if text.is_empty() || width < 1.0 {
        return None;
    }
    let max_chars = (width / char_width.max(1.0)) as usize;
    Some(Draw::Text {
        rect: RectI { xmin: sx, xmax: sx + width.round() as i32,
                      ymin: sy - height, ymax: sy },
        text: clip_middle(text, max_chars),
        align, role: "text", multiline_clipped: false,
    })
}

pub fn file_draw_string_multiline_clipped(
    rect: RectI,
    text: &str,
    align: TextAlign,
) -> Option<Draw> {
    if text.is_empty() || rect.size_x() < 1 {
        return None;
    }
    Some(Draw::Text { rect, text: text.to_string(), align, role: "text",
                      multiline_clipped: true })
}

/// Word-wrap measurement with caller-supplied metrics.
pub fn measure_multiline(
    text: &str,
    wrap_width: i32,
    char_width: f32,
    line_height: i32,
) -> RectI {
    if text.is_empty() || wrap_width < 1 {
        return RectI::default();
    }
    let per_line = ((wrap_width as f32 / char_width.max(1.0)) as usize).max(1);
    let mut lines = 0i32;
    for paragraph in text.split('\n') {
        let mut line_len = 0usize;
        lines += 1;
        for word in paragraph.split_whitespace() {
            let w = word.chars().count();
            if line_len > 0 && line_len + 1 + w > per_line {
                lines += 1;
                line_len = w;
            } else {
                line_len += if line_len > 0 { 1 + w } else { w };
            }
            while line_len > per_line {
                lines += 1;
                line_len -= per_line;
            }
        }
    }
    RectI { xmin: 0, xmax: wrap_width, ymin: 0, ymax: lines * line_height }
}

pub fn preview_image_scaled_dimensions(
    image_w: i32,
    image_h: i32,
    layout: &FileLayout,
    ui_scale: f32,
) -> (i32, i32, f32) {
    let ui_w = image_w as f32 * ui_scale;
    let ui_h = image_h as f32 * ui_scale;
    if ui_w != layout.prv_w as f32 || ui_h != layout.prv_h as f32 {
        if image_w > image_h {
            let scaled_y =
                image_h as f32 / image_w as f32 * layout.prv_w as f32;
            (layout.prv_w, scaled_y as i32,
             layout.prv_w as f32 / image_w as f32)
        } else {
            let scaled_x =
                image_w as f32 / image_h as f32 * layout.prv_h as f32;
            (scaled_x as i32, layout.prv_h,
             layout.prv_h as f32 / image_h as f32)
        }
    } else {
        (ui_w as i32, ui_h as i32, ui_scale)
    }
}

pub fn file_add_preview_drag_but(
    tile: RectI,
    drag: Option<DragKind>,
) -> ButtonPlan {
    ButtonPlan { kind: "label", rect: tile, drag, ..Default::default() }
}

pub fn file_add_asset_download_but(
    layout: &FileLayout,
    tile: RectI,
    icon_w: i32,
    icon_h: i32,
) -> ButtonPlan {
    let center_x = tile.cent_x();
    let center_y = tile.ymax - layout.tile_border_y - layout.prv_h / 2;
    let w = icon_w * 2;
    let h = icon_h * 2;
    ButtonPlan {
        kind: "but", icon: "ICON_DOWNLOAD".into(),
        operator: Some("ASSET_OT_asset_download"),
        rect: RectI { xmin: center_x - w / 2, xmax: center_x + w / 2,
                      ymin: center_y - h / 2, ymax: center_y + h / 2 },
        ..Default::default()
    }
}

pub fn file_draw_preview(
    file: &FileDirEntry,
    tile: RectI,
    preview_size: (i32, i32),
    layout: &FileLayout,
    dimmed: bool,
    ui_scale: f32,
) -> Draw {
    let (scaled_w, scaled_h, _scale) = preview_image_scaled_dimensions(
        preview_size.0, preview_size.1, layout, ui_scale);
    let ofs_x = (layout.prv_w - scaled_w) as f32 / 2.0;
    let ofs_y = (layout.prv_h - scaled_h) as f32 / 2.0;
    let xmin = tile.xmin + layout.prv_border_x + (ofs_x + 0.5) as i32;
    let ymin = tile.ymax - layout.prv_border_y - layout.prv_h
        + (ofs_y + 0.5) as i32;
    Draw::PreviewImage {
        rect: RectI { xmin, xmax: xmin + scaled_w,
                      ymin, ymax: ymin + scaled_h },
        checkerboard: file.typeflag == FILE_TYPE_IMAGE
            || file.typeflag == FILE_TYPE_OBJECT_IO,
        premultiplied: file.typeflag & FILE_TYPE_BLENDERLIB != 0,
        alpha: if dimmed { 0.3 } else { 1.0 },
        outline: file.typeflag
            & (FILE_TYPE_IMAGE | FILE_TYPE_OBJECT_IO | FILE_TYPE_MOVIE
               | FILE_TYPE_BLENDER)
            != 0,
    }
}

pub fn file_draw_special_image(
    file: &FileDirEntry,
    tile: RectI,
    layout: &FileLayout,
    dimmed: bool,
    selflag: i32,
) -> Draw {
    Draw::SpecialImage {
        center: (
            tile.xmin + layout.prv_border_x + layout.prv_w / 2,
            tile.ymax - layout.prv_border_y - layout.prv_h / 2,
        ),
        large_icon: if file.typeflag & FILE_TYPE_DIR != 0 {
            "ICON_FILE_FOLDER_LARGE"
        } else {
            "ICON_FILE_LARGE"
        },
        type_icon: file.type_icon,
        alpha: if dimmed { 0.3 } else { 1.0 },
        selected: selflag & FILE_SEL_SELECTED != 0,
    }
}

pub fn file_draw_loading_icon(tile: RectI, layout: &FileLayout) -> Draw {
    Draw::Icon {
        x: (tile.xmin + layout.prv_border_x + layout.prv_w / 2) as f32,
        y: (tile.ymax - layout.prv_border_y - layout.prv_h / 2) as f32,
        icon: "ICON_PREVIEW_LOADING".into(), alpha: 1.0, scale: 1.0,
        border: false,
    }
}

/// Corner indicator icons for a preview tile.
pub fn file_draw_indicator_icons(
    file: &FileDirEntry,
    layout: &FileLayout,
    tile: RectI,
    preview_icon_aspect: f32,
    has_special_image: bool,
    ui_scale: f32,
    icon_lightness: u8,
) -> Vec<Draw> {
    let mut out = Vec::new();
    let show_border = icon_lightness > 96;
    if preview_icon_aspect < 2.0 {
        let x = tile.xmin as f32 + 3.0 * ui_scale;
        let y = (tile.ymax - layout.prv_border_y - layout.prv_h) as f32;
        let is_offline = file.attributes & FILE_ATTR_OFFLINE != 0;
        let is_link = file.attributes & FILE_ATTR_ANY_LINK != 0;
        if is_offline {
            out.push(Draw::Icon { x, y, icon: "ICON_INTERNET".into(),
                alpha: 1.0, scale: 1.0 / ui_scale, border: show_border });
        } else if is_link {
            out.push(Draw::Icon { x, y, icon: "ICON_FILE_ALIAS".into(),
                alpha: 0.6, scale: 1.0 / ui_scale, border: false });
        } else if !file.type_icon.is_empty()
            && file.type_icon != "ICON_NONE"
            && (file.preview_pending
                || !(has_special_image
                     || file.typeflag & FILE_TYPE_FTFONT != 0))
        {
            out.push(Draw::Icon { x, y, icon: file.type_icon.into(),
                alpha: 1.0, scale: 1.0 / ui_scale, border: show_border });
        }
    }
    let x = tile.xmax as f32 - 16.0 * ui_scale;
    let y = tile.ymax as f32 - 20.0 * ui_scale;
    let icon = if file.local_id.is_some() {
        Some("ICON_CURRENT_FILE")
    } else if file.typeflag & FILE_TYPE_ASSET_ONLINE != 0 {
        Some("ICON_INTERNET")
    } else if file.asset.as_ref().map_or(false, |a| a.remote_no_match) {
        Some("ICON_STATUS_WARNING_FILLED")
    } else {
        None
    };
    if let Some(icon) = icon {
        out.push(Draw::Icon { x, y, icon: icon.into(), alpha: 1.0,
            scale: 1.0 / ui_scale, border: show_border });
    }
    out
}

#[derive(Clone, Debug, PartialEq)]
pub struct RenameOutcome {
    pub org_path: String,
    pub new_path: String,
    pub renamefile: String,
    pub changed: bool,
    pub error: Option<String>,
    pub postscroll: bool,
    pub clear_list: bool,
}
pub fn make_safe_filename(name: &str) -> String {
    name.chars().map(|c| {
        if matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') {
            '_'
        } else {
            c
        }
    }).collect()
}
/// Rename callback logic; `rename_ok`/`exists` stand in for the FS calls.
pub fn renamebutton_cb(
    dir: &str,
    old_name: &str,
    renamefile: &str,
    rename_ok: bool,
    new_exists: bool,
    errno_message: Option<&str>,
) -> RenameOutcome {
    let join = |n: &str| {
        if dir.ends_with('/') { format!("{dir}{n}") }
        else { format!("{dir}/{n}") }
    };
    let filename = make_safe_filename(renamefile);
    let org_path = join(old_name);
    let new_path = join(&filename);
    if org_path == new_path {
        return RenameOutcome { org_path, new_path,
            renamefile: renamefile.to_string(), changed: false,
            error: None, postscroll: false, clear_list: false };
    }
    if !rename_ok || !new_exists {
        RenameOutcome {
            org_path, new_path, renamefile: old_name.to_string(),
            changed: true,
            error: Some(format!("Could not rename: {}",
                errno_message.unwrap_or("unknown error"))),
            postscroll: true, clear_list: true,
        }
    } else {
        RenameOutcome {
            org_path, new_path, renamefile: filename, changed: true,
            error: None, postscroll: true, clear_list: true,
        }
    }
}

pub fn draw_background(
    layout: &FileLayout,
    cur: RectF,
    tot_ymax: f32,
    offset_top: i32,
) -> Vec<Draw> {
    let item_h = layout.tile_h + 2 * layout.tile_border_y;
    let mut out = Vec::new();
    let mut i = 2;
    while i <= layout.rows + 1 {
        let mut sy = cur.ymax as i32 - offset_top - i * item_h
            - layout.list_padding_top;
        sy += (item_h as f32 * (tot_ymax - cur.ymax) / item_h as f32)
            .round() as i32;
        out.push(Draw::Rect {
            rect: RectF { xmin: cur.xmin, xmax: cur.xmax,
                          ymin: sy as f32, ymax: (sy + item_h) as f32 },
            theme: "TH_ROW_ALTERNATE", shade: 0,
        });
        i += 2;
    }
    out
}

pub fn draw_dividers(
    layout: &FileLayout,
    tot_xmin: f32,
    cur: RectF,
) -> Vec<Draw> {
    let step = layout.tile_w + 2 * layout.tile_border_x;
    let mut out = Vec::new();
    if step <= 0 {
        return out;
    }
    let mut sx = tot_xmin as i32;
    while (sx as f32) < cur.xmax {
        sx += step;
        for (x, shade) in [(sx, -30), (sx + 1, 30)] {
            out.push(Draw::Line {
                from: (x as f32, cur.ymax - layout.tile_border_y as f32),
                to: (x as f32, cur.ymin),
                theme: "TH_BACK", shade,
            });
        }
    }
    out
}

pub fn draw_fixed_header_background(cur: RectF, height: f32) -> Draw {
    Draw::Rect {
        rect: RectF { xmin: cur.xmin, xmax: cur.xmax,
                      ymin: cur.ymax - height, ymax: cur.ymax },
        theme: "TH_BACK", shade: 11,
    }
}

pub fn draw_columnheader_columns(
    params: &Params,
    layout: &FileLayout,
    cur: RectF,
    unit_x: f32,
    widget_unit: f32,
) -> Vec<Draw> {
    let padding = ATTRIBUTE_COLUMN_PADDING_UNITS * unit_x;
    let divider_pad = 0.2 * layout.attribute_column_header_h as f32;
    let mut out = Vec::new();
    let mut sx = cur.xmin;
    let sy = cur.ymax;
    for (idx, column) in layout.attribute_columns.iter().enumerate() {
        if !column.enabled {
            continue;
        }
        if params.sort == column.sort_type {
            out.push(Draw::Icon {
                x: sx + column.width - 0.3 * widget_unit - padding / 2.0,
                y: sy + 0.1 * widget_unit
                    - layout.attribute_column_header_h as f32 / 2.0,
                icon: if params.flag & FILE_SORT_INVERT != 0 {
                    "tri_t".into()
                } else {
                    "tri_v".into()
                },
                alpha: 1.0, scale: 1.0, border: false,
            });
        }
        out.push(Draw::Text {
            rect: RectI {
                xmin: (sx + padding) as i32,
                xmax: (sx + column.width - padding) as i32,
                ymin: sy as i32 - layout.attribute_column_header_h,
                ymax: sy as i32 - layout.tile_border_y,
            },
            text: column.name.to_string(), align: TextAlign::Left,
            role: "text", multiline_clipped: false,
        });
        if idx != 0 {
            out.push(Draw::Line {
                from: (sx - 1.0, sy - divider_pad),
                to: (sx - 1.0,
                     sy - layout.attribute_column_header_h as f32 + divider_pad),
                theme: "TH_BACK", shade: -10,
            });
        }
        sx += column.width;
    }
    for y in [sy, sy - layout.attribute_column_header_h as f32] {
        out.push(Draw::Line { from: (cur.xmin, y), to: (cur.xmax, y),
                              theme: "TH_BACK", shade: -10 });
    }
    out
}

/// Details-column string for a file, or None when the column does not
/// apply to this entry type.
pub fn details_column_string(
    column: i32,
    file: &FileDirEntry,
    compact: bool,
) -> Option<String> {
    match column {
        1 => {
            if file.typeflag & FILE_TYPE_BLENDERLIB == 0 && !file.is_currpar() {
                Some(if compact {
                    file.datetime_compact_str.clone()
                } else {
                    file.datetime_str.clone()
                })
            } else {
                None
            }
        }
        2 => {
            if file.typeflag & (FILE_TYPE_BLENDER | FILE_TYPE_BLENDER_BACKUP)
                != 0
                || file.typeflag & (FILE_TYPE_DIR | FILE_TYPE_BLENDERLIB) == 0
            {
                Some(file.size_str.clone())
            } else {
                None
            }
        }
        _ => None,
    }
}

pub fn draw_details_columns(
    layout: &FileLayout,
    file: &FileDirEntry,
    tile: RectI,
    unit_x: f32,
    ui_scale: f32,
) -> Vec<Draw> {
    let compact = layout.compact(ui_scale);
    let padding = ATTRIBUTE_COLUMN_PADDING_UNITS * unit_x;
    let mut out = Vec::new();
    let mut sx = (tile.xmin - layout.tile_border_x) as f32;
    for (idx, column) in layout.attribute_columns.iter().enumerate() {
        if idx == 0 {
            sx += column.width;
            continue;
        }
        if !column.enabled {
            continue;
        }
        if let Some(text) = details_column_string(idx as i32, file, compact) {
            out.push(Draw::Text {
                rect: RectI {
                    xmin: (sx + padding) as i32,
                    xmax: (sx + column.width - padding) as i32,
                    ymin: tile.ymax - layout.tile_h, ymax: tile.ymax,
                },
                text, align: TextAlign::Left, role: "text",
                multiline_clipped: false,
            });
        }
        sx += column.width;
    }
    out
}

pub fn tile_draw_rect_get(
    tot: RectF,
    layout: &FileLayout,
    file_idx: i32,
) -> RectI {
    let (tx, ty) = layout.tilepos(file_idx);
    let xmin = tx + tot.xmin as i32;
    let ymax = tot.ymax as i32 - ty;
    RectI { xmin, xmax: xmin + layout.tile_w,
            ymin: ymax - layout.tile_h, ymax }
}

pub fn text_draw_rect_get(
    tot: RectF,
    display_type: i16,
    layout: &FileLayout,
    file_idx: i32,
    icon_ofs_x: i32,
) -> RectI {
    let tile = tile_draw_rect_get(tot, layout, file_idx);
    let mut rect = tile;
    if display_type == FILE_IMGDISPLAY {
        rect.ymin += (layout.prv_border_y as f32 * 0.5).round() as i32;
        rect.ymax = rect.ymin
            + layout.text_line_height * layout.text_lines_count;
    } else {
        rect.xmin += icon_ofs_x + 1;
        rect.xmax = tile.xmin
            + layout.attribute_columns[0].width.round() as i32
            - layout.tile_border_x;
    }
    rect
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ListDrawInputs {
    pub numfiles: i32,
    pub offset: i32,
    pub numfiles_layout: i32,
    pub files_ready: bool,
    pub previews_running: bool,
    pub previews_done: bool,
    pub has_previews_timer: bool,
    pub asset_access: Option<&'static str>,
    pub unit_x: i32,
    pub unit_y: i32,
    pub ui_scale: f32,
    pub icon_w: i32,
    pub icon_h: i32,
    pub char_width: f32,
    pub browse_assets: bool,
    pub import_method: i32,
    pub import_flags: i32,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ListDrawPlan {
    pub draws: Vec<Draw>,
    pub previews_timer_action: Option<&'static str>,
    pub empty_message: Option<&'static str>,
    pub empty_message_dimmed: bool,
    pub curr_size_saved: Option<i32>,
    pub cache_block_center: Option<i32>,
    pub sliding_window: i32,
}

/// The main list draw: background/dividers, visible tiles, empty
/// message, column header on top.
#[allow(clippy::too_many_arguments)]
pub fn file_draw_list(
    params: &Params,
    layout: &FileLayout,
    entries: &[FileDirEntry],
    selection: &[i32],
    cur: RectF,
    tot: RectF,
    input: &ListDrawInputs,
) -> ListDrawPlan {
    let mut plan = ListDrawPlan::default();
    let draw_columnheader = params.display == FILE_VERTICALDISPLAY;
    let thumb_aspect = (64.0 / params.thumbnail_size.max(1) as f32).min(4.0);
    if params.display != FILE_IMGDISPLAY {
        plan.draws.extend(draw_background(layout, cur, tot.ymax,
                                          layout.offset_top));
        plan.draws.extend(draw_dividers(layout, tot.xmin, cur));
    }
    let offset = input.offset.max(0);
    let mut numfiles_layout = input.numfiles_layout;
    if layout.flag & FILE_LAYOUT_HOR != 0 {
        numfiles_layout += layout.rows;
    } else {
        numfiles_layout += layout.flow_columns;
    }
    plan.sliding_window = numfiles_layout;
    let align = if params.display == FILE_IMGDISPLAY {
        TextAlign::Center
    } else {
        TextAlign::Left
    };
    if input.numfiles > 0 {
        plan.cache_block_center =
            Some((offset + numfiles_layout / 2).min(input.numfiles - 1));
        let running = input.previews_running && !input.previews_done;
        plan.previews_timer_action = if running && !input.has_previews_timer {
            Some("add_timer_0.01")
        } else if !running && input.has_previews_timer {
            Some("remove_timer")
        } else {
            None
        };
    }
    let loading = !input.files_ready;
    let end = (offset + numfiles_layout).min(input.numfiles);
    for i in offset..end {
        let Some(file) = entries.get(i as usize) else { continue };
        let padx = (0.1 * input.unit_x as f32) as i32;
        let mut icon_ofs = 0;
        let tile = tile_draw_rect_get(tot, layout, i);
        let mut selflag = selection.get(i as usize).copied().unwrap_or(0);
        if params.highlight_file == i {
            selflag |= FILE_SEL_HIGHLIGHTED;
        }
        let selected = selflag & FILE_SEL_SELECTED != 0;
        let highlighted = selflag & FILE_SEL_HIGHLIGHTED != 0;
        if selflag & FILE_SEL_EDITING == 0 {
            plan.draws.push(draw_tile_background(
                tile, selected, highlighted, true, 1.0));
        }
        let do_drag = !file.is_currpar();
        let hidden = file.attributes & FILE_ATTR_HIDDEN != 0;
        if params.display == FILE_IMGDISPLAY {
            let mut has_special = false;
            if file.preview_pending {
                plan.draws.push(file_draw_loading_icon(tile, layout));
            } else if let Some(size) = file.preview_size {
                plan.draws.push(file_draw_preview(
                    file, tile, size, layout, hidden, input.ui_scale));
            } else {
                plan.draws.push(file_draw_special_image(
                    file, tile, layout, hidden, selflag));
                has_special = true;
            }
            plan.draws.extend(file_draw_indicator_icons(
                file, layout, tile, thumb_aspect, has_special,
                input.ui_scale, 0));
            if do_drag {
                let drag = file_but_enable_drag(
                    file, input.browse_assets, input.import_method,
                    input.import_flags, &file.relpath,
                    file.preview_size.is_some(), 1.0);
                plan.draws.push(Draw::Button(
                    file_add_preview_drag_but(tile, drag)));
            }
            if highlighted
                && file.asset.as_ref().map_or(false, |a| a.needs_download)
            {
                plan.draws.push(Draw::Button(file_add_asset_download_but(
                    layout, tile, input.icon_w, input.icon_h)));
            }
        } else {
            let icon: &str = if let Some(asset) = &file.asset {
                if loading { "ICON_PREVIEW_LOADING" } else { asset.preview_icon }
            } else {
                file.type_icon
            };
            icon_ofs += layout.prv_w + 2 * padx;
            if do_drag {
                let str_width =
                    (file.name.chars().count() as f32 * input.char_width) as i32;
                let drag_width = (str_width + icon_ofs).min(
                    (layout.attribute_columns[0].width
                        - ATTRIBUTE_COLUMN_PADDING_UNITS
                            * input.unit_x as f32) as i32);
                if drag_width > 0 {
                    let mut but = ButtonPlan {
                        kind: "label",
                        rect: RectI {
                            xmin: tile.xmin, xmax: tile.xmin + drag_width,
                            ymin: tile.ymin - layout.tile_border_y,
                            ymax: tile.ymin - layout.tile_border_y
                                + layout.tile_h + 2 * layout.tile_border_y,
                        },
                        ..Default::default()
                    };
                    but.drag = file_but_enable_drag(
                        file, input.browse_assets, input.import_method,
                        input.import_flags, &file.relpath, false,
                        input.ui_scale);
                    plan.draws.push(Draw::Button(but));
                }
            }
            let mut icon_but = file_add_icon_but(
                tile, icon, file.preview_icon_id != 0, layout.prv_w,
                layout.prv_h, padx, hidden);
            if do_drag {
                icon_but.drag = file_but_enable_drag(
                    file, input.browse_assets, input.import_method,
                    input.import_flags, &file.relpath, false, input.ui_scale);
            }
            plan.draws.push(Draw::Button(icon_but));
            if layout.prv_w >= input.icon_w * 2
                && (loading || file.preview_icon_id != 0)
            {
                plan.draws.push(Draw::Button(file_add_overlay_icon_but(
                    tile.xmin + padx - 2,
                    tile.ymin - (2.0 * input.ui_scale) as i32,
                    file.type_icon, input.icon_w, input.icon_h)));
            }
        }
        let text_rect =
            text_draw_rect_get(tot, params.display, layout, i, icon_ofs);
        if selflag & FILE_SEL_EDITING != 0 {
            let but_height = if params.display == FILE_IMGDISPLAY {
                (layout.text_line_height as f32 * 1.4) as i32
            } else {
                (text_rect.size_y() - input.ui_scale as i32)
                    .min(input.unit_y)
            };
            plan.draws.push(Draw::Button(ButtonPlan {
                kind: "text", label: params.renamefile.clone(),
                rect: RectI { xmin: text_rect.xmin, xmax: text_rect.xmax,
                              ymin: text_rect.ymax - but_height,
                              ymax: text_rect.ymax },
                ..Default::default()
            }));
        } else if layout.text_lines_count == 1 {
            if let Some(d) = file_draw_string(
                text_rect.xmin, text_rect.ymax, &file.name,
                text_rect.size_x() as f32, text_rect.size_y(), align,
                input.char_width)
            {
                plan.draws.push(d);
            }
        } else if let Some(d) =
            file_draw_string_multiline_clipped(text_rect, &file.name, align)
        {
            plan.draws.push(d);
        }
        if params.display != FILE_IMGDISPLAY {
            plan.draws.extend(draw_details_columns(
                layout, file, tile, input.unit_x as f32, input.ui_scale));
        }
    }
    if input.numfiles < 1 {
        let is_filtered = !params.filter_search.is_empty();
        plan.empty_message_dimmed = !is_filtered;
        plan.empty_message = Some(if !input.files_ready {
            "Loading..."
        } else if is_filtered {
            "No results match the search filter"
        } else if input.asset_access == Some("OnlyOnline") {
            "No items. Note: The \"Only Online\" filter option is enabled."
        } else if input.asset_access == Some("OnlyOffline") {
            "No items. Note: The \"Only Offline\" filter option is enabled."
        } else {
            "No items"
        });
    }
    if draw_columnheader {
        plan.draws.push(draw_fixed_header_background(
            cur, layout.attribute_column_header_h as f32));
        plan.draws.extend(draw_columnheader_columns(
            params, layout, cur, input.unit_x as f32,
            input.unit_x as f32));
    }
    if input.numfiles != -1 {
        plan.curr_size_saved = Some(layout.width);
    }
    plan
}

/// Banner strip geometry when a banner is visible.
pub fn file_draw_banner(
    layout: &FileLayout,
    region_winx: i32,
    cur_ymax: f32,
    banner_visible: bool,
) -> Option<(Draw, RectI)> {
    if !banner_visible {
        return None;
    }
    let bg = draw_fixed_header_background(
        RectF { xmin: 0.0, xmax: region_winx as f32,
                ymin: cur_ymax - layout.offset_top as f32, ymax: cur_ymax },
        layout.offset_top as f32);
    let row = RectI {
        xmin: layout.tile_border_x,
        xmax: layout.tile_border_x
            + (region_winx - 2 * layout.tile_border_x).max(0),
        ymin: cur_ymax as i32 - layout.tile_border_y,
        ymax: cur_ymax as i32 - layout.tile_border_y,
    };
    Some((bg, row))
}

#[derive(Clone, Debug, PartialEq)]
pub enum Hint {
    InvalidAssetLibrary { ui_path: String, is_project: bool,
                          operator: &'static str, section: &'static str },
    InternetAccessRequired { box_rect: RectI },
    RemoteLoadingFailed { message: String, box_rect: RectI },
    InvalidLibrary { path: String, reports: Vec<(i16, String)> },
}

fn centered_box(tot: RectF, box_w: i32, box_h: i32) -> RectI {
    let sx = (tot.cent_x() - box_w as f32 / 2.0).round() as i32;
    let sy = (tot.cent_y() + box_h as f32 / 2.0).round() as i32;
    RectI { xmin: sx, xmax: sx + box_w, ymin: sy - box_h, ymax: sy }
}

pub fn invalid_asset_library_hint(
    dir: &str,
    is_project: bool,
) -> Hint {
    let stripped = dir.trim_end_matches('/');
    let ui_path = if stripped.to_lowercase().ends_with(".blend") {
        stripped.to_string()
    } else {
        dir.to_string()
    };
    Hint::InvalidAssetLibrary {
        ui_path,
        is_project,
        operator: if is_project {
            "SCREEN_OT_project_settings_show"
        } else {
            "SCREEN_OT_userpref_show"
        },
        section: "Asset Libraries",
    }
}

pub fn internet_access_required_hint(
    layout: &FileLayout,
    tot: RectF,
    unit_x: i32,
    unit_y: i32,
    char_width: f32,
) -> Hint {
    let pad_x = layout.tile_border_x * 2;
    let pad_y = layout.tile_border_y * 2;
    let available = tot.size_x() as i32 - 2 * pad_x;
    let message = "Allow Online Access in order to browse and download \
        online assets, or turn off the \"Remote Assets\" filter to show \
        only the downloaded assets.\n\nYou can adjust this later from \
        the \"System\" preferences.";
    let box_w = available.min(unit_x * 28);
    let wrap = box_w - 2 * pad_x;
    let textbox = measure_multiline(
        message, wrap, char_width, layout.text_line_height);
    let message_h = textbox.size_y() + layout.text_line_height / 2;
    let box_h = unit_y + message_h + 2 * pad_y + unit_y + 2 * pad_y;
    Hint::InternetAccessRequired { box_rect: centered_box(tot, box_w, box_h) }
}

pub fn remote_loading_failed_hint(
    layout: &FileLayout,
    tot: RectF,
    unit_x: i32,
    unit_y: i32,
    char_width: f32,
    failure_message: Option<String>,
) -> Hint {
    let message = failure_message.unwrap_or_else(|| "Unknown reason".into());
    let pad_x = layout.tile_border_x * 2;
    let pad_y = layout.tile_border_y * 2;
    let available = tot.size_x() as i32 - 2 * pad_x;
    let message_w = (message.chars().count() as f32 * char_width) as i32;
    let box_w = available.min(unit_x * 28).min(message_w + 2 * pad_x);
    let wrap = box_w - 2 * pad_x;
    let textbox = measure_multiline(
        &message, wrap, char_width, layout.text_line_height);
    let message_h = textbox.size_y() + layout.text_line_height / 2;
    let box_h = unit_y + message_h + pad_y + 2 * pad_y;
    Hint::RemoteLoadingFailed {
        message,
        box_rect: centered_box(tot, box_w, box_h),
    }
}

pub fn invalid_library_hint(
    path: &str,
    reports: &[(i16, String)],
) -> Hint {
    // Only reports above info level are shown; icon severity is derived
    // by the caller from the type (warning threshold upstream).
    Hint::InvalidLibrary {
        path: path.to_string(),
        reports: reports.iter()
            .filter(|(t, _)| *t > 1)
            .cloned().collect(),
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct HintInputs {
    pub is_asset_browser: bool,
    pub library_type: i32,
    pub library_flags: u32,
    pub has_user_library: bool,
    pub files_ready: bool,
    pub entries_num: i32,
    pub global_flags: u32,
    pub extension_flags: u32,
    pub remote_loading_failed: bool,
    pub failure_message: Option<String>,
    pub dir_is_valid: bool,
    pub dir: String,
    pub is_library_browser: bool,
    pub blendfile_path: String,
    pub blendfile_status_set: bool,
    pub blendfile_readable: bool,
    pub reports: Vec<(i16, String)>,
}

/// Decide which hint (if any) replaces the list. Also returns whether
/// the blendfile readability check must run (and be cached).
pub fn file_draw_hint_if_invalid(
    layout: &FileLayout,
    tot: RectF,
    unit_x: i32,
    unit_y: i32,
    char_width: f32,
    input: &HintInputs,
) -> (Option<Hint>, bool) {
    if input.is_asset_browser && input.has_user_library {
        let is_remote = input.library_flags & ASSET_LIBRARY_USE_REMOTE_URL != 0;
        let is_project =
            input.library_flags & ASSET_LIBRARY_PROJECT_DEFINED != 0;
        if is_remote {
            if input.files_ready && input.entries_num != 0 {
                let online = input.global_flags & G_FLAG_INTERNET_ALLOW != 0;
                let choice = input.extension_flags
                    & USER_EXTENSION_FLAG_ONLINE_ACCESS_HANDLED != 0;
                if !online && !choice {
                    return (Some(internet_access_required_hint(
                        layout, tot, unit_x, unit_y, char_width)), false);
                }
                if input.remote_loading_failed {
                    return (Some(remote_loading_failed_hint(
                        layout, tot, unit_x, unit_y, char_width,
                        input.failure_message.clone())), false);
                }
            }
        }
        let is_on_disk = input.library_type != ASSET_LIBRARY_LOCAL
            && input.library_type != ASSET_LIBRARY_ALL
            && !is_remote;
        if is_on_disk && !input.dir_is_valid {
            return (Some(invalid_asset_library_hint(&input.dir, is_project)),
                    false);
        }
        return (None, false);
    }
    if input.is_library_browser {
        if !input.files_ready || input.entries_num > 0 {
            return (None, false);
        }
        if !input.blendfile_status_set {
            return (None, true);
        }
        if !input.blendfile_readable {
            return (Some(invalid_library_hint(
                &input.blendfile_path, &input.reports)), false);
        }
    }
    (None, false)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn layout() -> FileLayout {
        FileLayout {
            tile_w: 100, tile_h: 80, tile_border_x: 5, tile_border_y: 4,
            prv_w: 64, prv_h: 64, prv_border_x: 18, prv_border_y: 4,
            flow_columns: 3, rows: 4, width: 400,
            text_line_height: 16, text_lines_count: 1,
            attribute_columns: [
                AttributeColumn { name: "Name", width: 200.0, sort_type: 1,
                                  text_align: 0, enabled: true },
                AttributeColumn { name: "Date", width: 120.0, sort_type: 3,
                                  text_align: 0, enabled: true },
                AttributeColumn { name: "Size", width: 80.0, sort_type: 4,
                                  text_align: 0, enabled: true },
            ],
            ..Default::default()
        }
    }
    #[test]
    fn preview_scaling() {
        let l = layout();
        assert_eq!(preview_image_scaled_dimensions(128, 64, &l, 1.0),
                   (64, 32, 0.5));
        assert_eq!(preview_image_scaled_dimensions(32, 64, &l, 1.0).0, 32);
    }
    #[test]
    fn tooltip_fields() {
        let file = FileDirEntry { name: "a.blend".into(),
            typeflag: FILE_TYPE_BLENDER, size: 500, ..Default::default() };
        let input = TooltipInputs {
            blender_version: Some("4.2".into()), modified: "Today".into(),
            size_human: "500 B".into(), size_grouped: "500".into(),
            ui_scale: 1.0, ..Default::default()
        };
        let fields = file_draw_tooltip(&file, &Params::default(), &input);
        assert!(fields.iter().any(|f| matches!(
            f, TooltipField::Normal(s) if s == "Blender 4.2")));
        assert!(fields.iter().any(|f| matches!(
            f, TooltipField::Normal(s) if s.contains("500 bytes"))));
    }
    #[test]
    fn empty_messages() {
        let l = layout();
        let params = Params { display: FILE_VERTICALDISPLAY,
                              thumbnail_size: 64, ..Default::default() };
        let input = ListDrawInputs { numfiles: 0, files_ready: true,
            unit_x: 20, unit_y: 20, ui_scale: 1.0, char_width: 7.0,
            ..Default::default() };
        let plan = file_draw_list(&params, &l, &[], &[],
            RectF { xmin: 0.0, xmax: 400.0, ymin: 0.0, ymax: 300.0 },
            RectF { xmin: 0.0, xmax: 400.0, ymin: 0.0, ymax: 300.0 },
            &input);
        assert_eq!(plan.empty_message, Some("No items"));
        assert!(plan.empty_message_dimmed);
    }
    #[test]
    fn hint_selection() {
        let l = layout();
        let tot = RectF { xmin: 0.0, xmax: 800.0, ymin: 0.0, ymax: 600.0 };
        let input = HintInputs {
            is_asset_browser: true, has_user_library: true,
            library_type: ASSET_LIBRARY_CUSTOM,
            library_flags: ASSET_LIBRARY_USE_REMOTE_URL,
            files_ready: true, entries_num: 5, ..Default::default()
        };
        let (hint, _) = file_draw_hint_if_invalid(&l, tot, 20, 20, 7.0, &input);
        assert!(matches!(hint, Some(Hint::InternetAccessRequired { .. })));
        let input = HintInputs { is_library_browser: true,
            files_ready: true, entries_num: 0, ..Default::default() };
        let (hint, check) =
            file_draw_hint_if_invalid(&l, tot, 20, 20, 7.0, &input);
        assert!(hint.is_none() && check);
    }
    #[test]
    fn rename_outcomes() {
        let ok = renamebutton_cb("/d", "old.txt", "new.txt", true, true, None);
        assert_eq!(ok.renamefile, "new.txt");
        let bad = renamebutton_cb("/d", "old.txt", "new.txt", false, false,
                                  Some("denied"));
        assert_eq!(bad.renamefile, "old.txt");
        assert!(bad.error.unwrap().contains("denied"));
        let same = renamebutton_cb("/d", "old.txt", "old.txt", true, true, None);
        assert!(!same.changed);
    }
}
