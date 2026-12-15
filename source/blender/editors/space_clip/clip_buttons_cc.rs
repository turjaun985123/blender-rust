//! Clip-editor UI templates: movie clip, track, marker, metadata panel.
//! Original: `source/blender/editors/space_clip/clip_buttons.cc` (832 lines).
//! STATUS: written-partial — omitted: live RNA property buttons, uiBlock
//! handling, file-selector wiring. Layout/draw plans + marker geometry
//! conversion logic over stand-ins.
#![allow(dead_code)]
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_clip/clip_buttons.cc";
pub const ORIGINAL_LINES: u32 = 832;
pub const STATUS: &str = "written-partial";
// DNA verified: DNA_tracking_types.h, DNA_movieclip_types.h.
pub const MARKER_DISABLED: i32 = 1 << 0;
pub const TRACK_LOCKED: i32 = 1 << 6;
pub const MCLIP_SRC_SEQUENCE: i32 = 1;
pub const MCLIP_SRC_MOVIE: i32 = 2;
pub const PANEL_TYPE_DEFAULT_CLOSED: i32 = 1 << 0;

#[derive(Clone, Debug, PartialEq)]
pub enum LayoutItem {
    Row(Vec<LayoutItem>), Column(Vec<LayoutItem>),
    Label { text: String, icon: &'static str },
    Prop { path: String, text: String, enabled: bool },
    Operator { idname: &'static str, text: String, icon: &'static str },
    IdTemplate { text: String },
    Separator,
}
fn prop(path: &str, text: &str) -> LayoutItem { LayoutItem::Prop { path: path.into(), text: text.into(), enabled: true } }
fn prop_en(path: &str, text: &str, en: bool) -> LayoutItem { LayoutItem::Prop { path: path.into(), text: text.into(), enabled: en } }

#[derive(Clone, Debug, Default)]
pub struct MovieClipInfo {
    pub name: String, pub filepath: String, pub source: i32,
    pub frame_duration: i32, pub frame_start: i32, pub frame_offset: i32,
    pub size: [i32; 2], pub fps: f32, pub proxy_ready: bool,
}
impl MovieClipInfo {
    pub fn is_sequence(&self) -> bool { self.source == MCLIP_SRC_SEQUENCE }
    pub fn aspect(&self) -> f32 {
        if self.size[1] == 0 { 1.0 } else { self.size[0] as f32 / self.size[1] as f32 }
    }
    pub fn last_frame(&self) -> i32 { self.frame_start + self.frame_duration - 1 }
}

/// `uiTemplateMovieClip`
pub fn ui_template_movie_clip(clip: Option<&MovieClipInfo>) -> Vec<LayoutItem> {
    let mut out = vec![LayoutItem::Row(vec![
        LayoutItem::IdTemplate { text: clip.map(|c| c.name.clone()).unwrap_or_default() },
        LayoutItem::Operator { idname: "CLIP_OT_open", text: "Open".into(), icon: "FILE_FOLDER" },
    ])];
    if let Some(c) = clip {
        out.push(prop("filepath", "File Path"));
        out.push(LayoutItem::Row(vec![prop("frame_start", "Start Frame"), prop("frame_offset", "Offset")]));
        if c.is_sequence() {
            out.push(LayoutItem::Operator { idname: "CLIP_OT_reload", text: "Reload".into(), icon: "FILE_REFRESH" });
        }
    }
    out
}

/// `uiTemplateMovieclipInformation`
pub fn ui_template_movieclip_information(clip: &MovieClipInfo) -> Vec<LayoutItem> {
    vec![
        LayoutItem::Label { text: format!("{} x {}", clip.size[0], clip.size[1]), icon: "NONE" },
        LayoutItem::Label { text: format!("{} frames", clip.frame_duration), icon: "NONE" },
        LayoutItem::Label { text: format!("{:.2} fps", clip.fps), icon: "NONE" },
        LayoutItem::Label { text: if clip.proxy_ready { "Proxy ready".into() } else { "No proxy".into() }, icon: "NONE" },
    ]
}

#[derive(Clone, Debug, Default)]
pub struct TrackInfo {
    pub name: String, pub flag: i32, pub color: [f32; 3],
    pub pattern_size: [f32; 2], pub search_size: [f32; 2],
    pub offset: [f32; 2], pub weight: f32, pub frames_tracked: i32,
}
impl TrackInfo {
    pub fn locked(&self) -> bool { self.flag & TRACK_LOCKED != 0 }
}

/// `uiTemplateTrack`
pub fn ui_template_track(track: &TrackInfo) -> Vec<LayoutItem> {
    let en = !track.locked();
    vec![
        LayoutItem::Row(vec![
            prop_en("name", "Name", en),
            LayoutItem::Label { text: String::new(), icon: if track.locked() { "LOCKED" } else { "UNLOCKED" } },
        ]),
        prop_en("pattern_size", "Pattern Size", en),
        prop_en("search_size", "Search Size", en),
        prop_en("offset", "Offset", en),
        prop_en("weight", "Weight", en),
        prop_en("color", "Color", en),
    ]
}

// --- Marker template geometry (`to_pixel_space`, marker_update_cb) ---

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MarkerGeom {
    /// Normalised clip-space position (0..1 across frame).
    pub pos: [f32; 2],
    /// Pattern/search corner offsets relative to pos, normalised.
    pub pattern_corners: [[f32; 2]; 4],
    pub search_min: [f32; 2],
    pub search_max: [f32; 2],
    pub flag: i32,
}
impl MarkerGeom {
    pub fn disabled(&self) -> bool { self.flag & MARKER_DISABLED != 0 }
    pub fn pattern_size(&self) -> [f32; 2] {
        let xs: Vec<f32> = self.pattern_corners.iter().map(|c| c[0]).collect();
        let ys: Vec<f32> = self.pattern_corners.iter().map(|c| c[1]).collect();
        let span = |v: &[f32]| v.iter().cloned().fold(f32::MIN, f32::max) - v.iter().cloned().fold(f32::MAX, f32::min);
        [span(&xs), span(&ys)]
    }
    pub fn search_size(&self) -> [f32; 2] {
        [self.search_max[0] - self.search_min[0], self.search_max[1] - self.search_min[1]]
    }
}

/// Convert normalised marker geometry to pixel space for display fields.
pub fn to_pixel_space(marker: &MarkerGeom, width: i32, height: i32) -> MarkerGeom {
    let (w, h) = (width.max(1) as f32, height.max(1) as f32);
    let mut m = *marker;
    m.pos = [marker.pos[0] * w, marker.pos[1] * h];
    for (dst, src) in m.pattern_corners.iter_mut().zip(marker.pattern_corners.iter()) {
        *dst = [src[0] * w, src[1] * h];
    }
    m.search_min = [marker.search_min[0] * w, marker.search_min[1] * h];
    m.search_max = [marker.search_max[0] * w, marker.search_max[1] * h];
    m
}
pub fn from_pixel_space(marker: &MarkerGeom, width: i32, height: i32) -> MarkerGeom {
    let (w, h) = (width.max(1) as f32, height.max(1) as f32);
    let mut m = *marker;
    m.pos = [marker.pos[0] / w, marker.pos[1] / h];
    for (dst, src) in m.pattern_corners.iter_mut().zip(marker.pattern_corners.iter()) {
        *dst = [src[0] / w, src[1] / h];
    }
    m.search_min = [marker.search_min[0] / w, marker.search_min[1] / h];
    m.search_max = [marker.search_max[0] / w, marker.search_max[1] / h];
    m
}

/// Which marker field a button edits (`B_MARKER_*` block handlers).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarkerField { Pos, PatternDim, SearchPos, SearchDim, Offset, Flag }
pub fn marker_update_cb(marker: &mut MarkerGeom, field: MarkerField, value: [f32; 2]) {
    match field {
        MarkerField::Pos => marker.pos = value,
        MarkerField::PatternDim => {
            let half = [value[0] * 0.5, value[1] * 0.5];
            marker.pattern_corners = [[-half[0], -half[1]], [half[0], -half[1]], [half[0], half[1]], [-half[0], half[1]]];
        }
        MarkerField::SearchPos => {
            let size = marker.search_size();
            marker.search_min = [value[0] - size[0] * 0.5, value[1] - size[1] * 0.5];
            marker.search_max = [value[0] + size[0] * 0.5, value[1] + size[1] * 0.5];
        }
        MarkerField::SearchDim => {
            let centre = [(marker.search_min[0] + marker.search_max[0]) * 0.5,
                          (marker.search_min[1] + marker.search_max[1]) * 0.5];
            marker.search_min = [centre[0] - value[0] * 0.5, centre[1] - value[1] * 0.5];
            marker.search_max = [centre[0] + value[0] * 0.5, centre[1] + value[1] * 0.5];
        }
        MarkerField::Offset => { /* offset lives on the track, not the marker */ }
        MarkerField::Flag => {
            if value[0] != 0.0 { marker.flag |= MARKER_DISABLED; } else { marker.flag &= !MARKER_DISABLED; }
        }
    }
}

/// `uiTemplateMarker`
pub fn ui_template_marker(marker: &MarkerGeom, track_locked: bool) -> Vec<LayoutItem> {
    let en = !track_locked;
    vec![
        prop_en("pos", "Position", en),
        prop_en("pattern_dim", "Pattern Size", en),
        prop_en("search_pos", "Search Position", en),
        prop_en("search_dim", "Search Size", en),
        prop_en("offset", "Offset", en),
        prop_en("disabled", "Disable", en),
    ]
}

// --- Metadata panel ---

#[derive(Clone, Debug, Default)]
pub struct ClipMetadata {
    pub entries: Vec<(String, String)>,
}
pub fn metadata_panel_context_poll(has_clip: bool, has_metadata: bool) -> bool { has_clip && has_metadata }
pub fn metadata_panel_context_draw(meta: &ClipMetadata) -> Vec<LayoutItem> {
    if meta.entries.is_empty() {
        return vec![LayoutItem::Label { text: "No metadata".into(), icon: "NONE" }];
    }
    meta.entries.iter().map(|(k, v)| LayoutItem::Label { text: format!("{k}: {v}"), icon: "NONE" }).collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PanelDef { pub idname: &'static str, pub label: &'static str, pub category: &'static str, pub flag: i32 }
pub const PANELS: &[PanelDef] = &[
    PanelDef { idname: "CLIP_PT_metadata", label: "Metadata", category: "Footage", flag: PANEL_TYPE_DEFAULT_CLOSED },
];
pub fn ed_clip_buttons_register() -> &'static [PanelDef] { PANELS }

#[cfg(test)]
mod tests {
    use super::*;
    fn marker() -> MarkerGeom {
        MarkerGeom { pos: [0.5, 0.25],
            pattern_corners: [[-0.01, -0.02], [0.01, -0.02], [0.01, 0.02], [-0.01, 0.02]],
            search_min: [-0.05, -0.05], search_max: [0.05, 0.05], flag: 0 }
    }
    #[test] fn pixel_roundtrip() {
        let m = marker();
        let px = to_pixel_space(&m, 1920, 1080);
        assert!((px.pos[0] - 960.0).abs() < 1e-3);
        let back = from_pixel_space(&px, 1920, 1080);
        assert!((back.pos[1] - 0.25).abs() < 1e-6);
    }
    #[test] fn marker_fields_and_templates() {
        let mut m = marker();
        marker_update_cb(&mut m, MarkerField::PatternDim, [0.1, 0.2]);
        assert!((m.pattern_size()[0] - 0.1).abs() < 1e-6);
        marker_update_cb(&mut m, MarkerField::Flag, [1.0, 0.0]);
        assert!(m.disabled());
        assert_eq!(ui_template_marker(&m, false).len(), 6);
        assert!(metadata_panel_context_poll(true, true));
        assert_eq!(ed_clip_buttons_register()[0].idname, "CLIP_PT_metadata");
    }
}
