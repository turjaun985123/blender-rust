//! Edit-mode undo for text (font) objects, with array-store style
//! de-duplication of the text and per-character info buffers.
pub const ORIGINAL_PATH: &str = "source/blender/editors/curve/editfont_undo.cc";
pub const ORIGINAL_LINES: u32 = 425;
pub const STATUS: &str = "written-partial: array-store chunk sharing modeled as whole-buffer dedup; memfile/ID plumbing recorded as actions";
pub const LOG_CHANNEL: &str = "undo.font";
pub const UNDO_IDENTIFIER: &str = "EDIT_FONT";
pub const USE_ARRAY_STORE: bool = true;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CharInfo { pub flag: u16, pub mat_nr: i16, pub size: f32,
                      pub kern: f32, pub color: [f32; 4] }

#[derive(Clone, Debug, Default, PartialEq)]
pub struct EditFont {
    /// Text including the trailing NUL slot upstream (`len + 1` entries).
    pub textbuf: Vec<char>,
    pub textbufinfo: Vec<CharInfo>,
    pub len: usize, pub pos: usize, pub selstart: usize, pub selend: usize,
}
impl EditFont {
    pub fn from_text(text: &str) -> Self {
        let mut textbuf: Vec<char> = text.chars().collect();
        let len = textbuf.len();
        textbuf.push('\0');
        Self { textbuf, textbufinfo: vec![CharInfo::default(); len + 1],
               len, pos: len, selstart: 0, selend: 0 }
    }
    pub fn text(&self) -> String { self.textbuf.iter().take(self.len).collect() }
}

/// De-duplicated buffer store (stand-in for `BArrayStore`): identical
/// buffers share one state; states are reference counted and dropped
/// when the last user frees, clearing the store at zero users.
#[derive(Clone, Debug, Default)]
pub struct ArrayStore<T: Clone + PartialEq> {
    states: Vec<(Vec<T>, usize)>,
    pub users: usize,
}
impl<T: Clone + PartialEq> ArrayStore<T> {
    pub fn add(&mut self, data: &[T]) -> usize {
        if let Some((i, _)) = self.states.iter().enumerate()
            .find(|(_, (d, _))| d.as_slice() == data) {
            self.states[i].1 += 1;
            return i;
        }
        self.states.push((data.to_vec(), 1));
        self.states.len() - 1
    }
    pub fn get(&self, state: usize) -> Option<Vec<T>> {
        self.states.get(state).map(|(d, _)| d.clone())
    }
    pub fn remove(&mut self, state: usize) {
        if let Some(entry) = self.states.get_mut(state) {
            entry.1 = entry.1.saturating_sub(1);
        }
    }
    pub fn live_states(&self) -> usize { self.states.iter().filter(|(_, n)| *n > 0).count() }
    pub fn clear(&mut self) { self.states.clear(); }
}

#[derive(Clone, Debug, Default)]
pub struct UndoFont {
    pub textbuf: Option<Vec<char>>,
    pub textbufinfo: Option<Vec<CharInfo>>,
    pub len: usize, pub pos: usize, pub selstart: usize, pub selend: usize,
    pub store_textbuf: Option<usize>,
    pub store_textbufinfo: Option<usize>,
    pub undo_size: usize,
}
impl UndoFont {
    /// `undofont_from_editfont` + compact into the stores.
    pub fn from_editfont(ef: &EditFont, text_store: &mut ArrayStore<char>,
                         info_store: &mut ArrayStore<CharInfo>) -> Self {
        let mut uf = Self {
            textbuf: Some(ef.textbuf.clone()), textbufinfo: Some(ef.textbufinfo.clone()),
            len: ef.len, pos: ef.pos, selstart: ef.selstart, selend: ef.selend,
            ..Default::default()
        };
        uf.undo_size = (ef.len + 1) * (std::mem::size_of::<char>()
                                        + std::mem::size_of::<CharInfo>());
        uf.compact(text_store, info_store);
        uf
    }
    /// `uf_arraystore_compact`: move buffers into de-duplicated states.
    pub fn compact(&mut self, text_store: &mut ArrayStore<char>,
                   info_store: &mut ArrayStore<CharInfo>) {
        if let Some(buf) = self.textbuf.take() {
            self.store_textbuf = Some(text_store.add(&buf));
        }
        if let Some(buf) = self.textbufinfo.take() {
            self.store_textbufinfo = Some(info_store.add(&buf));
        }
        text_store.users += 1;
    }
    /// `uf_arraystore_expand`: materialize buffers from states.
    pub fn expand(&mut self, text_store: &ArrayStore<char>,
                  info_store: &ArrayStore<CharInfo>) {
        if let Some(s) = self.store_textbuf { self.textbuf = text_store.get(s); }
        if let Some(s) = self.store_textbufinfo { self.textbufinfo = info_store.get(s); }
        debug_assert_eq!(self.textbuf.as_ref().map(Vec::len), Some(self.len + 1));
    }
    /// `uf_arraystore_expand_clear`: drop expanded copies, keep states.
    pub fn expand_clear(&mut self) { self.textbuf = None; self.textbufinfo = None; }
    /// `undofont_to_editfont`.
    pub fn to_editfont(&mut self, ef: &mut EditFont, text_store: &ArrayStore<char>,
                       info_store: &ArrayStore<CharInfo>) {
        self.expand(text_store, info_store);
        if let Some(buf) = &self.textbuf { ef.textbuf.clone_from(buf); }
        if let Some(buf) = &self.textbufinfo { ef.textbufinfo.clone_from(buf); }
        ef.pos = self.pos; ef.selstart = self.selstart;
        ef.selend = self.selend; ef.len = self.len;
        self.expand_clear();
    }
    /// `undofont_free_data` + `uf_arraystore_free`.
    pub fn free_data(&mut self, text_store: &mut ArrayStore<char>,
                     info_store: &mut ArrayStore<CharInfo>) {
        if let Some(s) = self.store_textbuf.take() { text_store.remove(s); }
        if let Some(s) = self.store_textbufinfo.take() { info_store.remove(s); }
        self.textbuf = None; self.textbufinfo = None;
        text_store.users = text_store.users.saturating_sub(1);
        if text_store.users == 0 { text_store.clear(); info_store.clear(); }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObjectKind { Font, CurvesLegacy, Other }
#[derive(Clone, Debug)]
pub struct EditObject { pub name: String, pub kind: ObjectKind,
                        pub editfont: Option<EditFont> }
pub fn editfont_object_from_context(obedit: Option<&EditObject>) -> bool {
    matches!(obedit, Some(ob) if ob.kind == ObjectKind::Font && ob.editfont.is_some())
}

#[derive(Clone, Debug, Default)]
pub struct FontUndoStep {
    pub name: String, pub scene_name: String,
    pub elems: Vec<(String, UndoFont)>, pub data_size: usize,
}
#[derive(Clone, Debug, PartialEq)]
pub enum UndoAction { FlushMemfileUndo, TagGeometryRecalc { object: String },
                      SetActiveObject { object: String }, NotifyGeometryData,
                      LogInvalidUndoState { step: String, object: String } }
pub const UNDO_TYPE_FLAGS: &[&str] = &[
    "UNDOTYPE_FLAG_NEED_CONTEXT_FOR_ENCODE",
    "UNDOTYPE_FLAG_ENCODE_PRE_MEMFILE_SUPPORTED",
];
pub fn font_undosys_poll(obedit: Option<&EditObject>) -> bool {
    editfont_object_from_context(obedit)
}
pub fn font_undosys_step_encode(name: &str, scene_name: &str, objects: &[EditObject],
                                text_store: &mut ArrayStore<char>,
                                info_store: &mut ArrayStore<CharInfo>)
    -> (FontUndoStep, Vec<UndoAction>) {
    let mut step = FontUndoStep { name: name.into(), scene_name: scene_name.into(),
                                  ..Default::default() };
    for ob in objects {
        if let Some(ef) = &ob.editfont {
            let uf = UndoFont::from_editfont(ef, text_store, info_store);
            step.data_size += uf.undo_size;
            step.elems.push((ob.name.clone(), uf));
        }
    }
    (step, vec![UndoAction::FlushMemfileUndo])
}
pub fn font_undosys_step_decode(step: &mut FontUndoStep, objects: &mut [EditObject],
                                text_store: &ArrayStore<char>,
                                info_store: &ArrayStore<CharInfo>) -> Vec<UndoAction> {
    let mut actions = Vec::new();
    for (name, uf) in &mut step.elems {
        match objects.iter_mut().find(|o| &o.name == name)
            .and_then(|o| o.editfont.as_mut()) {
            Some(ef) => {
                uf.to_editfont(ef, text_store, info_store);
                actions.push(UndoAction::TagGeometryRecalc { object: name.clone() });
            }
            None => actions.push(UndoAction::LogInvalidUndoState {
                step: step.name.clone(), object: name.clone() }),
        }
    }
    if let Some((first, _)) = step.elems.first() {
        actions.push(UndoAction::SetActiveObject { object: first.clone() });
    }
    actions.push(UndoAction::FlushMemfileUndo);
    actions.push(UndoAction::NotifyGeometryData);
    actions
}
pub fn font_undosys_step_free(step: &mut FontUndoStep,
                              text_store: &mut ArrayStore<char>,
                              info_store: &mut ArrayStore<CharInfo>) {
    for (_, uf) in &mut step.elems { uf.free_data(text_store, info_store); }
    step.elems.clear(); step.data_size = 0;
}
pub fn font_undosys_foreach_id_ref(step: &FontUndoStep) -> Vec<String> {
    let mut refs = vec![step.scene_name.clone()];
    refs.extend(step.elems.iter().map(|(n, _)| n.clone()));
    refs
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dedup_and_restore() {
        let (mut ts, mut is) = (ArrayStore::default(), ArrayStore::default());
        let mut objects = vec![
            EditObject { name: "Text".into(), kind: ObjectKind::Font,
                         editfont: Some(EditFont::from_text("hello")) },
            EditObject { name: "Text2".into(), kind: ObjectKind::Font,
                         editfont: Some(EditFont::from_text("hello")) },
        ];
        assert!(font_undosys_poll(Some(&objects[0])));
        let (mut step, _) = font_undosys_step_encode("op", "Scene", &objects, &mut ts, &mut is);
        assert_eq!(ts.live_states(), 1); // identical text de-duplicated
        objects[0].editfont = Some(EditFont::from_text("changed!"));
        font_undosys_step_decode(&mut step, &mut objects, &ts, &is);
        assert_eq!(objects[0].editfont.as_ref().unwrap().text(), "hello");
        font_undosys_step_free(&mut step, &mut ts, &mut is);
        assert_eq!(ts.users, 0);
        assert_eq!(ts.live_states(), 0);
    }
}
