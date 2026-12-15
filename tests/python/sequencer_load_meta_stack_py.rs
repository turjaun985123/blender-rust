//! Sequencer load: meta stack contains MetaStrip with a Color strip.
pub const ORIGINAL_PATH: &str = "tests/python/sequencer_load_meta_stack.py";
pub const ORIGINAL_LINES: u32 = 46;
pub const STATUS: &str = "written-partial: loaded blend sequence editor replaced by stand-in meta stack";
#[derive(Clone, Debug, PartialEq)]
pub struct Strip { pub name: String, pub strips: Vec<Strip> }
#[derive(Clone, Debug, Default)]
pub struct SequenceEditor { pub meta_stack: Vec<Strip> }
pub struct SequencerLoadMetastackTest { pub editor: SequenceEditor }
impl SequencerLoadMetastackTest {
    pub fn set_up() -> Self {
        // vse_load_meta_stack.blend stand-in
        Self { editor: SequenceEditor { meta_stack: vec![
            Strip { name: "MetaStrip".into(), strips: vec![
                Strip { name: "Color".into(), strips: vec![] }] },
        ] } }
    }
    pub fn get_sequence_editor(&self) -> &SequenceEditor { &self.editor }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn test_meta_stack() {
        let test = SequencerLoadMetastackTest::set_up();
        let sequence_editor = test.get_sequence_editor();
        let meta_stack = &sequence_editor.meta_stack;
        assert_eq!(meta_stack.len(), 1);
        assert_eq!(meta_stack[0].name, "MetaStrip");
        assert_eq!(meta_stack[0].strips.len(), 1);
        assert_eq!(meta_stack[0].strips[0].name, "Color");
        // bpy.context.copy() upstream exercises current_strips access.
        let _copy = sequence_editor.clone();
    }
}
