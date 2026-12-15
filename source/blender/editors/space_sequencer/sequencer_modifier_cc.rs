// Strip modifier stack operators. Modifier type/flag values verified
// against DNA_sequence_types.h (eStripModifierType / eStripModifierFlag).
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_sequencer/sequencer_modifier.cc";
pub const ORIGINAL_LINES: u32 = 683;
pub const STATUS: &str = "written-partial: RNA enum item callbacks, hover invoke and equalizer curve data omitted; stack add/remove/move/copy/duplicate/redefine logic complete";

pub const MOD_NONE: u32 = 0;
pub const MOD_COLOR_BALANCE: u32 = 1;
pub const MOD_CURVES: u32 = 2;
pub const MOD_HUE_CORRECT: u32 = 3;
pub const MOD_BRIGHT_CONTRAST: u32 = 4;
pub const MOD_MASK: u32 = 5;
pub const MOD_WHITE_BALANCE: u32 = 6;
pub const MOD_TONEMAP: u32 = 7;
pub const MOD_SOUND_EQUALIZER: u32 = 8;
pub const MOD_COMPOSITOR: u32 = 9;
pub const MOD_PITCH: u32 = 10;
pub const MOD_ECHO: u32 = 11;
pub const MOD_COMPRESSOR: u32 = 12;
pub const NUM_STRIP_MODIFIER_TYPES: u32 = 13;
pub const FLAG_MUTE: u32 = 1 << 0;
pub const FLAG_EXPANDED: u32 = 1 << 1;
pub const FLAG_ACTIVE: u32 = 1 << 2;
pub const FLAG_SHOW_PREVIEW: u32 = 1 << 3;
pub const MAX_NAME: usize = 64;
pub const STRIP_TYPE_SOUND: i32 = 4;

pub fn modifier_is_sound(mod_type: u32) -> bool {
    matches!(mod_type, MOD_SOUND_EQUALIZER | MOD_PITCH | MOD_ECHO | MOD_COMPRESSOR)
}
/// Modifier types offered for a strip: sound strips get audio modifiers,
/// everything else gets image modifiers (mask/compositor included).
pub fn filter_modifiers_by_sequence_type(strip_type: i32) -> Vec<u32> {
    (1..NUM_STRIP_MODIFIER_TYPES)
        .filter(|&t| modifier_is_sound(t) == (strip_type == STRIP_TYPE_SOUND))
        .collect()
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StripModifier {
    pub mod_type: u32, pub flag: u32, pub name: String,
    pub equalizer_graphs: u32,
}
impl StripModifier {
    pub fn new(mod_type: u32, name: impl Into<String>) -> Self {
        Self { mod_type, flag: FLAG_EXPANDED, name: name.into(), equalizer_graphs: 1 }
    }
    pub fn is_active(&self) -> bool { self.flag & FLAG_ACTIVE != 0 }
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Strip {
    pub name: String, pub strip_type: i32, pub selected: bool,
    pub modifiers: Vec<StripModifier>,
}
impl Strip {
    pub fn active_modifier_index(&self) -> Option<usize> {
        self.modifiers.iter().position(|m| m.is_active())
    }
    fn set_active_index(&mut self, index: usize) {
        for (i, m) in self.modifiers.iter_mut().enumerate() {
            if i == index { m.flag |= FLAG_ACTIVE; } else { m.flag &= !FLAG_ACTIVE; }
        }
    }
    fn unique_name(&self, base: &str) -> String {
        if !self.modifiers.iter().any(|m| m.name == base) { return base.to_string(); }
        for n in 1.. {
            let candidate = format!("{base}.{n:03}");
            if !self.modifiers.iter().any(|m| m.name == candidate) { return candidate; }
        }
        unreachable!()
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpStatus { Finished, Cancelled }

pub fn strip_modifier_add_exec(strip: &mut Strip, mod_type: u32, base_name: &str) -> OpStatus {
    if mod_type == MOD_NONE || mod_type >= NUM_STRIP_MODIFIER_TYPES { return OpStatus::Cancelled; }
    let name = strip.unique_name(base_name);
    strip.modifiers.push(StripModifier::new(mod_type, name));
    let last = strip.modifiers.len() - 1;
    strip.set_active_index(last);
    OpStatus::Finished
}
pub fn strip_modifier_remove_exec(strip: &mut Strip, name: &str) -> OpStatus {
    let Some(pos) = strip.modifiers.iter().position(|m| m.name == name)
        .or_else(|| strip.active_modifier_index()) else { return OpStatus::Cancelled };
    strip.modifiers.remove(pos);
    if !strip.modifiers.is_empty() {
        let next = pos.min(strip.modifiers.len() - 1);
        strip.set_active_index(next);
    }
    OpStatus::Finished
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoveDirection { Up, Down }
pub const SEQ_MODIFIER_MOVE_UP: i32 = 0;
pub const SEQ_MODIFIER_MOVE_DOWN: i32 = 1;
pub fn strip_modifier_move_exec(strip: &mut Strip, name: &str, dir: MoveDirection) -> OpStatus {
    let Some(pos) = strip.modifiers.iter().position(|m| m.name == name)
        .or_else(|| strip.active_modifier_index()) else { return OpStatus::Cancelled };
    let target = match dir {
        MoveDirection::Up => pos.checked_sub(1),
        MoveDirection::Down => if pos + 1 < strip.modifiers.len() { Some(pos + 1) } else { None },
    };
    let Some(target) = target else { return OpStatus::Cancelled };
    strip.modifiers.swap(pos, target);
    strip.set_active_index(target);
    OpStatus::Finished
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CopyMode { Replace, Append }
pub const SEQ_MODIFIER_COPY_REPLACE: i32 = 0;
pub const SEQ_MODIFIER_COPY_APPEND: i32 = 1;
pub fn strip_modifier_copy_exec(source: &Strip, targets: &mut [Strip], mode: CopyMode) -> OpStatus {
    let mut changed = false;
    for t in targets.iter_mut().filter(|t| t.selected) {
        match mode {
            CopyMode::Replace => t.modifiers = source.modifiers.clone(),
            CopyMode::Append => {
                for m in &source.modifiers {
                    let mut copy = m.clone();
                    copy.name = t.unique_name(&m.name);
                    t.modifiers.push(copy);
                }
            }
        }
        changed = true;
    }
    if changed { OpStatus::Finished } else { OpStatus::Cancelled }
}
pub fn strip_modifier_duplicate_exec(strip: &mut Strip, name: &str) -> OpStatus {
    let Some(pos) = strip.modifiers.iter().position(|m| m.name == name)
        .or_else(|| strip.active_modifier_index()) else { return OpStatus::Cancelled };
    let mut copy = strip.modifiers[pos].clone();
    copy.name = strip.unique_name(&copy.name.clone());
    strip.modifiers.insert(pos + 1, copy);
    strip.set_active_index(pos + 1);
    OpStatus::Finished
}
/// Equalizer presets: 1 = Unique, 2 = Double, 3 = Triplet.
pub fn strip_modifier_equalizer_redefine_exec(strip: &mut Strip, name: &str, graphs: u32) -> OpStatus {
    if !(1..=3).contains(&graphs) { return OpStatus::Cancelled; }
    let index = strip.modifiers.iter()
        .position(|m| m.name == name && m.mod_type == MOD_SOUND_EQUALIZER)
        .or_else(|| strip.modifiers.iter().position(|m| m.is_active()));
    let Some(index) = index else {
        return OpStatus::Cancelled;
    };
    strip.modifiers[index].equalizer_graphs = graphs;
    OpStatus::Finished
}
pub fn modifier_move_to_index_exec(strip: &mut Strip, name: &str, index: i32) -> OpStatus {
    let Some(pos) = strip.modifiers.iter().position(|m| m.name == name) else {
        return OpStatus::Cancelled;
    };
    let target = index.clamp(0, strip.modifiers.len() as i32 - 1) as usize;
    let m = strip.modifiers.remove(pos);
    strip.modifiers.insert(target, m);
    strip.set_active_index(target);
    OpStatus::Finished
}
pub fn modifier_set_active_exec(strip: &mut Strip, name: &str) -> OpStatus {
    let Some(pos) = strip.modifiers.iter().position(|m| m.name == name) else {
        return OpStatus::Cancelled;
    };
    strip.set_active_index(pos);
    OpStatus::Finished
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorDef {
    pub idname: &'static str, pub name: &'static str, pub description: &'static str,
    pub poll: &'static str, pub flag: &'static str, pub properties: &'static [&'static str],
}
const POLL: &str = "sequencer_strip_editable_poll";
pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef { idname: "SEQUENCER_OT_strip_modifier_add", name: "Add Strip Modifier",
        description: "Add a modifier to the strip", poll: POLL, flag: "OPTYPE_REGISTER | OPTYPE_UNDO",
        properties: &["type:enum(dynamic, filter_modifiers_by_sequence_type_itemf)"] },
    OperatorDef { idname: "SEQUENCER_OT_strip_modifier_remove", name: "Remove Strip Modifier",
        description: "Remove a modifier from the strip", poll: POLL, flag: "OPTYPE_REGISTER | OPTYPE_UNDO",
        properties: &["name:string(maxlength=64, default=\"Name\", hidden)"] },
    OperatorDef { idname: "SEQUENCER_OT_strip_modifier_move", name: "Move Strip Modifier",
        description: "Move modifier up and down in the stack", poll: POLL, flag: "OPTYPE_REGISTER | OPTYPE_UNDO",
        properties: &["name:string(maxlength=64, hidden)", "direction:enum(UP, DOWN)"] },
    OperatorDef { idname: "SEQUENCER_OT_strip_modifier_copy", name: "Copy to Selected Strips",
        description: "Copy modifiers of the active strip to all selected strips", poll: POLL,
        flag: "OPTYPE_REGISTER | OPTYPE_UNDO",
        properties: &["type:enum(REPLACE, APPEND) default=REPLACE", "modifier:string(maxlength=64, hidden)"] },
    OperatorDef { idname: "SEQUENCER_OT_strip_modifier_duplicate", name: "Duplicate Modifier",
        description: "Duplicate (active) modifier of the active strip", poll: POLL,
        flag: "OPTYPE_REGISTER | OPTYPE_UNDO", properties: &["modifier:string(maxlength=64, hidden)"] },
    OperatorDef { idname: "SEQUENCER_OT_strip_modifier_equalizer_redefine", name: "Redefine Equalizer Graphs",
        description: "Redefine equalizer graphs", poll: POLL, flag: "OPTYPE_REGISTER | OPTYPE_UNDO",
        properties: &["graphs:enum(SIMPLE=1, DOUBLE=2, TRIPLE=3) default=1", "name:string(maxlength=64, hidden)"] },
    OperatorDef { idname: "SEQUENCER_OT_strip_modifier_move_to_index", name: "Move Active Strip Modifier to Index",
        description: "Move active strip modifier to index", poll: POLL,
        flag: "OPTYPE_REGISTER | OPTYPE_UNDO | OPTYPE_INTERNAL",
        properties: &["modifier:string(maxlength=64, hidden)", "index:int"] },
    OperatorDef { idname: "SEQUENCER_OT_strip_modifier_set_active", name: "Set Active Strip Modifier",
        description: "Activate the strip modifier to use as the context", poll: POLL,
        flag: "OPTYPE_REGISTER | OPTYPE_UNDO | OPTYPE_INTERNAL",
        properties: &["modifier:string(maxlength=64, hidden)"] },
];
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn stack_ops() {
        let mut s = Strip::default();
        assert_eq!(strip_modifier_add_exec(&mut s, MOD_CURVES, "Curves"), OpStatus::Finished);
        strip_modifier_add_exec(&mut s, MOD_CURVES, "Curves");
        assert_eq!(s.modifiers[1].name, "Curves.001");
        assert_eq!(strip_modifier_move_exec(&mut s, "Curves.001", MoveDirection::Up), OpStatus::Finished);
        assert_eq!(s.active_modifier_index(), Some(0));
        assert_eq!(strip_modifier_duplicate_exec(&mut s, "Curves"), OpStatus::Finished);
        assert_eq!(s.modifiers.len(), 3);
        assert_eq!(modifier_move_to_index_exec(&mut s, "Curves", 99), OpStatus::Finished);
        assert_eq!(strip_modifier_remove_exec(&mut s, "Curves"), OpStatus::Finished);
    }
    #[test] fn filtering() {
        assert!(filter_modifiers_by_sequence_type(STRIP_TYPE_SOUND).contains(&MOD_PITCH));
        assert!(!filter_modifiers_by_sequence_type(0).contains(&MOD_PITCH));
        assert_eq!(OPERATORS.len(), 8);
    }
}
