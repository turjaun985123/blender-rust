//! Header-region support for the text editor: ensuring the
//! properties (UI) region exists, and the find operator that opens
//! it with the current selection as the search query.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_text/text_header.cc";
pub const ORIGINAL_LINES: u32 = 111;
pub const STATUS: &str = "written";

// DNA region types / alignment / flags.
pub const RGN_TYPE_WINDOW: i32 = 0;
pub const RGN_TYPE_HEADER: i32 = 1;
pub const RGN_TYPE_UI: i32 = 4;
pub const RGN_ALIGN_LEFT: i32 = 3;
pub const RGN_FLAG_HIDDEN: i32 = 1 << 0;
/// DNA ST_MAX_FIND_STR: capacity of the find/replace strings.
pub const ST_MAX_FIND_STR: usize = 256;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Region {
    pub region_type: i32,
    pub alignment: i32,
    pub flag: i32,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Area {
    pub regions: Vec<Region>,
}

/// Find the properties region, creating it (hidden, left-aligned,
/// directly after the header) when missing. Returns its index, or
/// `None` when there is no header to attach it after.
pub fn text_has_properties_region(area: &mut Area) -> Option<usize> {
    if let Some(i) = area.regions.iter().position(|r| r.region_type == RGN_TYPE_UI) {
        return Some(i);
    }
    let header = area.regions.iter().position(|r| r.region_type == RGN_TYPE_HEADER)?;
    area.regions.insert(header + 1, Region {
        region_type: RGN_TYPE_UI,
        alignment: RGN_ALIGN_LEFT,
        flag: RGN_FLAG_HIDDEN,
    });
    Some(header + 1)
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TextState {
    /// Lines of the active text, if any.
    pub lines: Option<Vec<String>>,
    pub cursor_line: usize,
    pub cursor_char: usize,
    pub select_line: usize,
    pub select_char: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SpaceText {
    pub text: Option<TextState>,
    pub findstr: String,
}

/// Poll: a text space must be present in context.
pub fn text_properties_poll(space: Option<&SpaceText>) -> bool {
    space.is_some()
}

/// Side effects the exec requests from the window manager / UI.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FindEffects {
    /// Panel category to activate, when it was not already "Text".
    pub set_panel_category: Option<&'static str>,
    /// Whether the region became visible (screen-edited notifier).
    pub region_became_visible: bool,
    /// RNA property to focus.
    pub activate_property: Option<&'static str>,
}

/// Copy a single-line selection into the find string (truncated to
/// fit, UTF-8 boundary safe), then report the UI effects of opening
/// the properties region on the "Text" category.
pub fn text_text_search_exec(
    area: &mut Area,
    space: &mut SpaceText,
    active_region_type: Option<i32>,
    active_panel_category: Option<&str>,
    region_visible_width_ensured: bool,
) -> FindEffects {
    let mut effects = FindEffects::default();
    if text_has_properties_region(area).is_none() {
        return effects;
    }
    if let Some(text) = &space.text {
        if let Some(lines) = &text.lines {
            if text.cursor_line == text.select_line && text.cursor_char != text.select_char {
                if active_region_type == Some(RGN_TYPE_WINDOW) {
                    if let Some(line) = lines.get(text.cursor_line) {
                        let (lo, hi) = if text.cursor_char < text.select_char {
                            (text.cursor_char, text.select_char)
                        } else {
                            (text.select_char, text.cursor_char)
                        };
                        let sel: String = line.chars().skip(lo).take(hi - lo).collect();
                        space.findstr = truncate_utf8(&sel, ST_MAX_FIND_STR - 1);
                    }
                }
            }
        }
    }
    if let Some(category) = active_panel_category {
        if category != "Text" {
            effects.set_panel_category = Some("Text");
        }
    }
    effects.region_became_visible = region_visible_width_ensured;
    effects.activate_property = Some("find_text");
    effects
}

fn truncate_utf8(s: &str, max_bytes: usize) -> String {
    if s.len() <= max_bytes {
        return s.to_string();
    }
    let mut end = max_bytes;
    while !s.is_char_boundary(end) {
        end -= 1;
    }
    s[..end].to_string()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorType {
    pub name: &'static str,
    pub description: &'static str,
    pub idname: &'static str,
    pub exec: &'static str,
    pub poll: &'static str,
}

pub const TEXT_OT_START_FIND: OperatorType = OperatorType {
    name: "Find",
    description: "Start searching text",
    idname: "TEXT_OT_start_find",
    exec: "text_text_search_exec",
    poll: "text_properties_poll",
};

#[cfg(test)]
mod tests {
    use super::*;
    fn area_with_header() -> Area {
        Area { regions: vec![
            Region { region_type: RGN_TYPE_HEADER, alignment: 0, flag: 0 },
            Region { region_type: RGN_TYPE_WINDOW, alignment: 0, flag: 0 },
        ] }
    }
    #[test]
    fn creates_hidden_ui_region_after_header() {
        let mut area = area_with_header();
        assert_eq!(text_has_properties_region(&mut area), Some(1));
        assert_eq!(area.regions[1].flag, RGN_FLAG_HIDDEN);
        assert_eq!(text_has_properties_region(&mut area), Some(1));
        assert_eq!(area.regions.len(), 3);
        let mut bare = Area::default();
        assert_eq!(text_has_properties_region(&mut bare), None);
    }
    #[test]
    fn selection_becomes_find_string() {
        let mut area = area_with_header();
        let mut space = SpaceText {
            text: Some(TextState {
                lines: Some(vec!["hello world".to_string()]),
                cursor_line: 0, cursor_char: 11, select_line: 0, select_char: 6,
            }),
            findstr: String::new(),
        };
        let fx = text_text_search_exec(&mut area, &mut space,
            Some(RGN_TYPE_WINDOW), Some("Other"), true);
        assert_eq!(space.findstr, "world");
        assert_eq!(fx.set_panel_category, Some("Text"));
        assert_eq!(fx.activate_property, Some("find_text"));
        assert!(fx.region_became_visible);
        assert!(text_properties_poll(Some(&space)));
        assert!(!text_properties_poll(None));
    }
}
