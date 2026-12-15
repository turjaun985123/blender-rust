//! Text-field undo stack for UI widgets that manage their own editing
//! state (`UndoStack_Text` upstream).
//!
//! Upstream this is a doubly linked list of states, each holding a
//! cursor index and an owned copy of the text, with a `current` pointer
//! that undo/redo move along the list. Pushing first deletes every
//! state after `current` (the redo tail). This port keeps exactly those
//! semantics over a `Vec` plus a current index: states after the
//! current index are the redo tail, and a push truncates them first.

pub const ORIGINAL_PATH: &str = "source/blender/editors/interface/interface_undo.cc";
pub const ORIGINAL_LINES: u32 = 118;
pub const STATUS: &str = "written";

/// One pushed editing state: the full text plus where the cursor was.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UndoStackTextState {
    pub cursor_index: i32,
    pub text: String,
}

impl UndoStackTextState {
    pub fn new(text: &str, cursor_index: i32) -> Self {
        Self {
            cursor_index,
            text: text.to_string(),
        }
    }
}

/// Undo stack for a text field. `current` is `None` until the first
/// state is pushed, matching the upstream null `current` pointer.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UndoStackText {
    states: Vec<UndoStackTextState>,
    current: Option<usize>,
}

impl UndoStackText {
    /// `textedit_undo_stack_create`: empty, with no current state.
    pub fn new() -> Self {
        Self::default()
    }

    /// Number of retained states (undo history plus redo tail).
    pub fn len(&self) -> usize {
        self.states.len()
    }

    pub fn is_empty(&self) -> bool {
        self.states.is_empty()
    }

    pub fn current_index(&self) -> Option<usize> {
        self.current
    }

    pub fn current_state(&self) -> Option<&UndoStackTextState> {
        self.current.map(|index| &self.states[index])
    }

    /// All retained states, oldest first; those after the current one
    /// form the redo tail.
    pub fn states(&self) -> &[UndoStackTextState] {
        &self.states
    }

    pub fn can_undo(&self) -> bool {
        matches!(self.current, Some(index) if index > 0)
    }

    pub fn can_redo(&self) -> bool {
        matches!(self.current, Some(index) if index + 1 < self.states.len())
    }

    /// `textedit_undo_push`: clear the redo tail, append the new state
    /// (text copied, as upstream) and make it current.
    pub fn push(&mut self, text: &str, cursor_index: i32) {
        if let Some(index) = self.current {
            self.states.truncate(index + 1);
        }
        self.states.push(UndoStackTextState::new(text, cursor_index));
        self.current = Some(self.states.len() - 1);
    }

    /// Backward step (`textedit_undo_impl`). `None` when nothing has
    /// been pushed or the current state is already the oldest; the
    /// stack is then left untouched so the caller keeps its text.
    pub fn undo(&mut self) -> Option<(&str, i32)> {
        let index = self.current?;
        if index == 0 {
            return None;
        }
        self.current = Some(index - 1);
        let state = &self.states[index - 1];
        Some((&state.text, state.cursor_index))
    }

    /// Forward step (`textedit_redo_impl`); only possible when no new
    /// state has been pushed since the last undo.
    pub fn redo(&mut self) -> Option<(&str, i32)> {
        let index = self.current?;
        if index + 1 >= self.states.len() {
            return None;
        }
        self.current = Some(index + 1);
        let state = &self.states[index + 1];
        Some((&state.text, state.cursor_index))
    }

    /// `textedit_undo` by direction: negative undoes, positive redoes.
    /// Upstream asserts exactly -1 or 1; here 0 is a no-op.
    pub fn step(&mut self, direction: i32) -> Option<(&str, i32)> {
        if direction < 0 {
            self.undo()
        } else if direction > 0 {
            self.redo()
        } else {
            None
        }
    }

    /// Drop every state (`textedit_undo_stack_destroy` frees the list;
    /// here the stack resets to the freshly-created state).
    pub fn clear(&mut self) {
        self.states.clear();
        self.current = None;
    }
}

/// Free-function forms mirroring the upstream entry points.
pub fn textedit_undo_stack_create() -> UndoStackText {
    UndoStackText::new()
}

pub fn textedit_undo_push(stack: &mut UndoStackText, text: &str, cursor_index: i32) {
    stack.push(text, cursor_index);
}

/// `(text, cursor_index)` of the state moved to, if any.
pub fn textedit_undo(stack: &mut UndoStackText, direction: i32) -> Option<(String, i32)> {
    stack
        .step(direction)
        .map(|(text, cursor)| (text.to_string(), cursor))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_stack_cannot_undo_or_redo() {
        let mut stack = textedit_undo_stack_create();
        assert!(stack.is_empty());
        assert_eq!(stack.undo(), None);
        assert_eq!(stack.redo(), None);
        assert_eq!(textedit_undo(&mut stack, -1), None);
        assert_eq!(textedit_undo(&mut stack, 1), None);
    }

    #[test]
    fn single_state_cannot_undo_and_stays_current() {
        let mut stack = UndoStackText::new();
        stack.push("hello", 5);
        assert_eq!(stack.len(), 1);
        assert!(!stack.can_undo() && !stack.can_redo());
        assert_eq!(stack.undo(), None);
        assert_eq!(stack.current_state().unwrap().text, "hello");
    }

    #[test]
    fn undo_redo_walk_the_stack() {
        let mut stack = UndoStackText::new();
        for (text, cursor) in [("", 0), ("h", 1), ("he", 2), ("hel", 3)] {
            stack.push(text, cursor);
        }
        assert_eq!(stack.undo(), Some(("he", 2)));
        assert_eq!(stack.undo(), Some(("h", 1)));
        assert!(stack.can_redo());
        assert_eq!(stack.redo(), Some(("he", 2)));
        assert_eq!(stack.step(1), Some(("hel", 3)));
        assert_eq!(stack.redo(), None);
        assert_eq!(stack.step(-1), Some(("he", 2)));
    }

    #[test]
    fn push_after_undo_clears_redo_tail() {
        let mut stack = UndoStackText::new();
        stack.push("a", 1);
        stack.push("ab", 2);
        stack.push("abc", 3);
        assert_eq!(stack.undo(), Some(("ab", 2)));
        assert_eq!(stack.undo(), Some(("a", 1)));
        stack.push("ax", 2);
        assert_eq!(stack.len(), 2);
        assert!(!stack.can_redo());
        assert_eq!(stack.redo(), None);
        assert_eq!(stack.current_state().unwrap().text, "ax");
        assert_eq!(stack.undo(), Some(("a", 1)));
        assert_eq!(stack.redo(), Some(("ax", 2)));
    }

    #[test]
    fn cursor_index_restored_per_state() {
        let mut stack = UndoStackText::new();
        textedit_undo_push(&mut stack, "one two", 3);
        textedit_undo_push(&mut stack, "one two three", 7);
        assert_eq!(textedit_undo(&mut stack, -1), Some(("one two".into(), 3)));
        assert_eq!(
            textedit_undo(&mut stack, 1),
            Some(("one two three".into(), 7))
        );
    }

    #[test]
    fn clear_resets_and_zero_direction_is_no_op() {
        let mut stack = UndoStackText::new();
        stack.push("x", 1);
        stack.push("xy", 2);
        assert_eq!(stack.step(0), None);
        assert_eq!(stack.current_state().unwrap().text, "xy");
        stack.clear();
        assert!(stack.is_empty());
        assert_eq!(stack.current_index(), None);
        assert_eq!(stack.undo(), None);
        stack.push("z", 1);
        assert_eq!(stack.current_state().unwrap().text, "z");
    }
}
