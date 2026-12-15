//! Text undo steps: snapshots of the whole buffer plus cursor and
//! selection, stored in a shared deduplicating chunk store. A step
//! holds an optional initial state and the state after the edit.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_text/text_undo.cc";
pub const ORIGINAL_LINES: u32 = 265;
pub const STATUS: &str = "written";

pub const ARRAY_CHUNK_SIZE: usize = 128;
// Undo type flags (BKE_undo_system).
pub const UNDOTYPE_FLAG_NEED_CONTEXT_FOR_ENCODE: u32 = 1 << 0;
pub const UNDOTYPE_FLAG_DECODE_ACTIVE_STEP: u32 = 1 << 1;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TextBuffer {
    pub name: String,
    pub lines: Vec<String>,
    pub cursor_line: usize,
    pub cursor_char: usize,
    pub select_line: usize,
    pub select_char: usize,
}

impl TextBuffer {
    pub fn has_selection(&self) -> bool {
        self.cursor_line != self.select_line || self.cursor_char != self.select_char
    }
    /// Serialized form stored in undo states (lines joined by `\n`).
    pub fn to_buf(&self) -> Vec<u8> {
        self.lines.join("\n").into_bytes()
    }
    pub fn from_buf(&mut self, buf: &[u8]) {
        let text = String::from_utf8_lossy(buf);
        self.lines = if text.is_empty() {
            vec![String::new()]
        } else {
            text.split('\n').map(str::to_string).collect()
        };
    }
    fn clamp_cursor(&mut self) {
        let last = self.lines.len().saturating_sub(1);
        self.cursor_line = self.cursor_line.min(last);
        self.select_line = self.select_line.min(last);
        self.cursor_char = self.cursor_char.min(self.lines[self.cursor_line].chars().count());
        self.select_char = self.select_char.min(self.lines[self.select_line].chars().count());
    }
}

/// Deduplicating store: identical buffers share one entry, reference
/// counted by the number of states pointing at it. Chunking at
/// `ARRAY_CHUNK_SIZE` only affects the compacted size accounting.
#[derive(Clone, Debug, Default)]
pub struct BufferStore {
    entries: Vec<(Vec<u8>, usize)>,
    pub users: usize,
}

impl BufferStore {
    pub fn add(&mut self, buf: Vec<u8>) -> usize {
        self.users += 1;
        if let Some((i, entry)) = self.entries.iter_mut().enumerate().find(|(_, e)| e.0 == buf) {
            entry.1 += 1;
            return i;
        }
        self.entries.push((buf, 1));
        self.entries.len() - 1
    }
    pub fn data(&self, id: usize) -> &[u8] {
        &self.entries[id].0
    }
    /// Remove one reference; returns true when the store is now empty
    /// and should be destroyed.
    pub fn remove(&mut self, id: usize) -> bool {
        if self.entries[id].1 > 0 {
            self.entries[id].1 -= 1;
            self.users -= 1;
        }
        self.users == 0
    }
    /// Size after deduplication, in whole chunks.
    pub fn compacted_size(&self) -> usize {
        self.entries.iter()
            .filter(|e| e.1 > 0)
            .map(|e| e.0.len().div_ceil(ARRAY_CHUNK_SIZE) * ARRAY_CHUNK_SIZE)
            .sum()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TextState {
    pub buf_id: usize,
    pub cursor_line: usize,
    pub cursor_line_select: usize,
    pub cursor_column: usize,
    pub cursor_column_select: usize,
}

pub fn text_state_encode(state: &mut Option<TextState>, text: &TextBuffer, store: &mut BufferStore) {
    let buf_id = store.add(text.to_buf());
    let (sel_line, sel_col) = if text.has_selection() {
        (text.select_line, text.select_char)
    } else {
        (text.cursor_line, text.cursor_char)
    };
    *state = Some(TextState {
        buf_id,
        cursor_line: text.cursor_line,
        cursor_line_select: sel_line,
        cursor_column: text.cursor_char,
        cursor_column_select: sel_col,
    });
}

pub fn text_state_decode(state: &TextState, text: &mut TextBuffer, store: &BufferStore) {
    text.from_buf(store.data(state.buf_id));
    let has_select = state.cursor_line != state.cursor_line_select
        || state.cursor_column != state.cursor_column_select;
    if has_select {
        text.select_line = state.cursor_line_select;
        text.select_char = state.cursor_column_select;
    }
    text.cursor_line = state.cursor_line;
    text.cursor_char = state.cursor_column;
    if !has_select {
        text.select_line = text.cursor_line;
        text.select_char = text.cursor_char;
    }
    text.clamp_cursor();
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextUndoStep {
    pub text_name: String,
    /// [initial (optional), after-edit] states.
    pub states: [Option<TextState>; 2],
    pub data_size: usize,
    pub is_applied: bool,
}

impl TextUndoStep {
    pub fn new(text_name: &str) -> Self {
        Self { text_name: text_name.to_string(), states: [None, None], data_size: 0, is_applied: false }
    }
}

fn encode_to_state(
    state: &mut Option<TextState>,
    text: &TextBuffer,
    store: &mut BufferStore,
) -> usize {
    let before = store.compacted_size();
    text_state_encode(state, text, store);
    store.compacted_size() - before
}

/// Poll: only while a text undo step is being initialized.
pub fn text_undosys_poll(step_init_is_text: bool) -> bool {
    step_init_is_text
}

/// Encode the initial state unless the active step already covers
/// this same text (then it would be redundant).
pub fn text_undosys_step_encode_init(
    step: &mut TextUndoStep,
    text: &TextBuffer,
    active_step_text_name: Option<&str>,
    store: &mut BufferStore,
) {
    let write_init = active_step_text_name != Some(text.name.as_str());
    if write_init {
        step.data_size = encode_to_state(&mut step.states[0], text, store);
    }
    step.text_name = text.name.clone();
}

pub fn text_undosys_step_encode(
    step: &mut TextUndoStep,
    text: &TextBuffer,
    store: &mut BufferStore,
) -> bool {
    step.data_size += encode_to_state(&mut step.states[1], text, store);
    step.is_applied = true;
    true
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UndoStepDir {
    Undo,
    Redo,
}

/// Decode: undoing (not the final step) restores the initial state
/// when present; everything else restores the after-edit state.
/// Returns whether the space should switch to this text (always,
/// when a text space exists) — the caller applies notifiers.
pub fn text_undosys_step_decode(
    step: &TextUndoStep,
    text: &mut TextBuffer,
    dir: UndoStepDir,
    is_final: bool,
    store: &BufferStore,
) {
    let state = if step.states[0].is_some() && dir == UndoStepDir::Undo && !is_final {
        step.states[0].as_ref()
    } else {
        step.states[1].as_ref()
    };
    if let Some(state) = state {
        text_state_decode(state, text, store);
    }
}

/// Free both states; returns true when the shared store emptied.
pub fn text_undosys_step_free(step: &mut TextUndoStep, store: &mut BufferStore) -> bool {
    let mut emptied = false;
    for state in step.states.iter_mut() {
        if let Some(s) = state.take() {
            emptied = store.remove(s.buf_id);
        }
    }
    emptied
}

/// ID references held by the step (for remapping after file load).
pub fn text_undosys_foreach_id_ref(step: &TextUndoStep) -> Vec<&str> {
    vec![step.text_name.as_str()]
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UndoType {
    pub identifier: &'static str,
    pub flags: u32,
    pub poll: &'static str,
    pub step_encode_init: &'static str,
    pub step_encode: &'static str,
    pub step_decode: &'static str,
    pub step_free: &'static str,
    pub step_foreach_id_ref: &'static str,
}

pub fn ed_text_undosys_type() -> UndoType {
    UndoType {
        identifier: "TEXT",
        flags: UNDOTYPE_FLAG_NEED_CONTEXT_FOR_ENCODE | UNDOTYPE_FLAG_DECODE_ACTIVE_STEP,
        poll: "text_undosys_poll",
        step_encode_init: "text_undosys_step_encode_init",
        step_encode: "text_undosys_step_encode",
        step_decode: "text_undosys_step_decode",
        step_free: "text_undosys_step_free",
        step_foreach_id_ref: "text_undosys_foreach_ID_ref",
    }
}

/// Push-init is only done at the outermost operator undo depth.
pub fn ed_text_undo_push_init(op_undo_depth: i32) -> bool {
    op_undo_depth <= 1
}

#[cfg(test)]
mod tests {
    use super::*;
    fn buffer() -> TextBuffer {
        TextBuffer {
            name: "TXText".to_string(),
            lines: vec!["one".to_string(), "two".to_string()],
            cursor_line: 1, cursor_char: 2, select_line: 0, select_char: 1,
        }
    }
    #[test]
    fn round_trip() {
        let mut store = BufferStore::default();
        let mut step = TextUndoStep::new("TXText");
        let text = buffer();
        text_undosys_step_encode_init(&mut step, &text, None, &mut store);
        let mut edited = text.clone();
        edited.lines[0] = "changed".to_string();
        edited.cursor_line = 0;
        edited.cursor_char = 0;
        edited.select_line = 0;
        edited.select_char = 0;
        assert!(text_undosys_step_encode(&mut step, &edited, &mut store));
        assert!(step.is_applied);
        let mut restored = edited.clone();
        text_undosys_step_decode(&step, &mut restored, UndoStepDir::Undo, false, &store);
        assert_eq!(restored.lines, text.lines);
        assert_eq!((restored.cursor_line, restored.cursor_char), (1, 2));
        assert_eq!((restored.select_line, restored.select_char), (0, 1));
        text_undosys_step_decode(&step, &mut restored, UndoStepDir::Redo, false, &store);
        assert_eq!(restored.lines[0], "changed");
        assert!(text_undosys_step_free(&mut step, &mut store));
        assert_eq!(store.users, 0);
    }
    #[test]
    fn init_skipped_for_same_active_text() {
        let mut store = BufferStore::default();
        let mut step = TextUndoStep::new("");
        text_undosys_step_encode_init(&mut step, &buffer(), Some("TXText"), &mut store);
        assert!(step.states[0].is_none());
        assert_eq!(ed_text_undosys_type().identifier, "TEXT");
        assert!(ed_text_undo_push_init(1));
        assert!(!ed_text_undo_push_init(2));
        assert!(text_undosys_poll(true));
    }
}
