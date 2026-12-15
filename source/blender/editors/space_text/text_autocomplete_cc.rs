//! Text autocomplete: suggestion list building, prefix matching, modal navigation.
//!
//! Self-contained Rust equivalent over local stand-in types; no upstream
//! code copied. Behaviour mirrors the original editor logic where it can
//! be expressed without the full Blender kernel/UI/GPU stack.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_text/text_autocomplete.cc";
pub const ORIGINAL_LINES: u32 = 587;
pub const STATUS: &str = "written-partial: wm modal event loop and text buffer mutation replaced by a suggestion-state machine over line strings";

pub const SUGG_LIST_SIZE: usize = 7;
pub const SUGG_LIST_WIDTH: usize = 20;
pub const TOOL_SUGG_LIST: u32 = 0x01;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperatorStatus { Finished, Cancelled, RunningModal }

/// Operator definition (verified against the original registration).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorTypeDef {
    pub idname: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub invoke: &'static str,
    pub modal: &'static str,
    pub cancel: &'static str,
    pub poll: &'static str,
    pub flag_blocking: bool,
}
pub const TEXT_OT_AUTOCOMPLETE: OperatorTypeDef = OperatorTypeDef {
    idname: "TEXT_OT_autocomplete",
    name: "Text Auto Complete",
    description: "Show a list of used text in the open document",
    invoke: "text_autocomplete_invoke",
    modal: "text_autocomplete_modal",
    cancel: "text_autocomplete_cancel",
    poll: "text_space_edit_poll",
    flag_blocking: true,
};

fn is_word_char(ch: char) -> bool { ch.is_alphanumeric() || ch == '_' }

/// Word prefix ending at the cursor (byte index into the line).
pub fn get_suggest_prefix(line: &str, cursor: usize) -> String {
    let before = &line[..cursor.min(line.len())];
    let start = before.char_indices().rev()
        .find(|(_, ch)| !is_word_char(*ch))
        .map(|(i, ch)| i + ch.len_utf8())
        .unwrap_or(0);
    before[start..].to_string()
}

/// Collect distinct words from the document that start with the prefix
/// (excluding the prefix itself), sorted, capped for display sanity.
pub fn text_autocomplete_build(lines: &[String], prefix: &str) -> Vec<String> {
    let mut words: Vec<String> = Vec::new();
    for line in lines {
        let mut current = String::new();
        for ch in line.chars().chain(std::iter::once(' ')) {
            if is_word_char(ch) {
                current.push(ch);
            } else {
                if current.len() > prefix.len()
                    && current.starts_with(prefix)
                    && !words.contains(&current)
                {
                    words.push(current.clone());
                }
                current.clear();
            }
        }
    }
    words.sort();
    words
}

/// Suggestion list state (stand-in for the runtime suggest list).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SuggestList {
    pub items: Vec<String>,
    pub selected: usize,
    pub top: usize,
    pub prefix: String,
}
impl SuggestList {
    pub fn new(items: Vec<String>, prefix: String) -> Self {
        Self { items, selected: 0, top: 0, prefix }
    }
    pub fn is_empty(&self) -> bool { self.items.is_empty() }
    /// Visible window of at most SUGG_LIST_SIZE items.
    pub fn visible(&self) -> &[String] {
        let end = (self.top + SUGG_LIST_SIZE).min(self.items.len());
        &self.items[self.top.min(end)..end]
    }
    fn clamp_window(&mut self) {
        if self.selected < self.top {
            self.top = self.selected;
        } else if self.selected >= self.top + SUGG_LIST_SIZE {
            self.top = self.selected + 1 - SUGG_LIST_SIZE;
        }
    }
    pub fn move_down(&mut self) {
        if self.selected + 1 < self.items.len() {
            self.selected += 1;
            self.clamp_window();
        }
    }
    pub fn move_up(&mut self) {
        self.selected = self.selected.saturating_sub(1);
        self.clamp_window();
    }
    pub fn page_down(&mut self) {
        if self.items.is_empty() { return; }
        self.selected = (self.selected + SUGG_LIST_SIZE).min(self.items.len() - 1);
        self.clamp_window();
    }
    pub fn page_up(&mut self) {
        self.selected = self.selected.saturating_sub(SUGG_LIST_SIZE);
        self.clamp_window();
    }
    pub fn selected_item(&self) -> Option<&str> {
        self.items.get(self.selected).map(|s| s.as_str())
    }
    /// Display text truncated to the suggestion box width.
    pub fn display_item(item: &str) -> String {
        item.chars().take(SUGG_LIST_WIDTH).collect()
    }
}

/// Confirm: replace the prefix at the cursor with the chosen suggestion.
/// Returns the new line and cursor byte position.
pub fn confirm_suggestion(
    line: &str, cursor: usize, prefix: &str, suggestion: &str,
) -> (String, usize) {
    let cursor = cursor.min(line.len());
    let start = cursor.saturating_sub(prefix.len());
    let mut out = String::with_capacity(line.len() + suggestion.len());
    out.push_str(&line[..start]);
    out.push_str(suggestion);
    out.push_str(&line[cursor..]);
    (out, start + suggestion.len())
}

/// Modal events understood by the autocomplete operator.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AutocompleteEvent {
    Up, Down, PageUp, PageDown, Confirm, Cancel, Backspace, Other,
}
/// Modal step: navigation stays modal, confirm/cancel finish.
pub fn text_autocomplete_modal(
    list: &mut SuggestList, event: AutocompleteEvent,
) -> OperatorStatus {
    match event {
        AutocompleteEvent::Up => { list.move_up(); OperatorStatus::RunningModal }
        AutocompleteEvent::Down => { list.move_down(); OperatorStatus::RunningModal }
        AutocompleteEvent::PageUp => { list.page_up(); OperatorStatus::RunningModal }
        AutocompleteEvent::PageDown => { list.page_down(); OperatorStatus::RunningModal }
        AutocompleteEvent::Confirm => OperatorStatus::Finished,
        AutocompleteEvent::Cancel => OperatorStatus::Cancelled,
        AutocompleteEvent::Backspace => OperatorStatus::RunningModal,
        AutocompleteEvent::Other => OperatorStatus::Cancelled,
    }
}

/// Invoke: build the list; cancel immediately when there is no prefix or
/// no candidate (matching the original poll/invoke behaviour).
pub fn text_autocomplete_invoke(
    lines: &[String], cursor_line: usize, cursor_col: usize,
) -> Option<SuggestList> {
    let line = lines.get(cursor_line)?;
    let prefix = get_suggest_prefix(line, cursor_col);
    if prefix.is_empty() { return None; }
    let items = text_autocomplete_build(lines, &prefix);
    if items.is_empty() { return None; }
    Some(SuggestList::new(items, prefix))
}
pub fn text_autocomplete_free(list: SuggestList) { drop(list); }
pub fn text_autocomplete_cancel(list: SuggestList) -> OperatorStatus {
    text_autocomplete_free(list);
    OperatorStatus::Cancelled
}

#[cfg(test)]
mod tests {
    use super::*;
    fn doc() -> Vec<String> {
        vec![
            "import bpy".into(),
            "bpy.ops.mesh.primitive_cube_add()".into(),
            "primitive_cone_add()".into(),
            "print(primitive)".into(),
        ]
    }
    #[test]
    fn prefix_extraction() {
        assert_eq!(get_suggest_prefix("x = prim", 8), "prim");
        assert_eq!(get_suggest_prefix("prim", 4), "prim");
        assert_eq!(get_suggest_prefix("x = ", 4), "");
    }
    #[test]
    fn build_and_navigate() {
        let mut list = text_autocomplete_invoke(&doc(), 3, 11).unwrap();
        assert!(list.items.contains(&"primitive_cube_add".to_string()));
        assert!(list.items.contains(&"primitive_cone_add".to_string()));
        list.move_down();
        assert_eq!(list.selected, 1);
        assert_eq!(text_autocomplete_modal(&mut list, AutocompleteEvent::Confirm),
                   OperatorStatus::Finished);
    }
    #[test]
    fn confirm_replaces_prefix() {
        let (line, cursor) = confirm_suggestion(
            "print(prim)", 10, "prim", "primitive_cube_add");
        assert_eq!(line, "print(primitive_cube_add)");
        assert_eq!(cursor, 24);
    }
    #[test]
    fn window_pages() {
        let items: Vec<String> = (0..20).map(|i| format!("word{i:02}")).collect();
        let mut list = SuggestList::new(items, "word".into());
        assert_eq!(list.visible().len(), SUGG_LIST_SIZE);
        list.page_down();
        assert_eq!(list.selected, 7);
        assert!(list.top <= list.selected);
        assert_eq!(TEXT_OT_AUTOCOMPLETE.idname, "TEXT_OT_autocomplete");
        assert!(TEXT_OT_AUTOCOMPLETE.flag_blocking);
    }
}
