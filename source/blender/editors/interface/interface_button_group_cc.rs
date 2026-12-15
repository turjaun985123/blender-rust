//! Button groups: a block's ordered list of button groups, with a
//! lock flag preventing new groups, lazy first-group creation on
//! add, and pointer replacement across all groups.

pub const ORIGINAL_PATH: &str = "source/blender/editors/interface/interface_button_group.cc";
pub const ORIGINAL_LINES: u32 = 54;
pub const STATUS: &str = "written";

pub const UI_BUTTON_GROUP_LOCK: u32 = 1 << 0;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ButtonGroup {
    pub flag: u32,
    /// Button ids (pointer stand-ins).
    pub buttons: Vec<u64>,
}
impl ButtonGroup {
    pub fn is_locked(&self) -> bool { self.flag & UI_BUTTON_GROUP_LOCK != 0 }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Block {
    pub button_groups: Vec<ButtonGroup>,
}

/// Start a new group unless the last group is locked.
pub fn block_new_button_group(block: &mut Block, flag: u32) {
    if let Some(last) = block.button_groups.last() {
        if last.is_locked() {
            return;
        }
    }
    block.button_groups.push(ButtonGroup { flag, buttons: Vec::new() });
}

/// Add a button to the current (last) group, creating one if needed.
pub fn button_group_add_but(block: &mut Block, but: u64) {
    if block.button_groups.is_empty() {
        block_new_button_group(block, 0);
    }
    block.button_groups.last_mut().unwrap().buttons.push(but);
}

/// Replace every occurrence of `old_but` with `new_but` in all groups.
pub fn button_group_replace_but_ptr(block: &mut Block, old_but: u64, new_but: u64) {
    for group in &mut block.button_groups {
        for but in &mut group.buttons {
            if *but == old_but {
                *but = new_but;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn groups_lock_and_add() {
        let mut block = Block::default();
        button_group_add_but(&mut block, 1);
        assert_eq!(block.button_groups.len(), 1);
        block_new_button_group(&mut block, UI_BUTTON_GROUP_LOCK);
        button_group_add_but(&mut block, 2);
        // Locked: no new group is created.
        block_new_button_group(&mut block, 0);
        assert_eq!(block.button_groups.len(), 2);
        button_group_add_but(&mut block, 3);
        assert_eq!(block.button_groups[1].buttons, [2, 3]);
    }
    #[test]
    fn replace_across_groups() {
        let mut block = Block::default();
        button_group_add_but(&mut block, 7);
        block_new_button_group(&mut block, 0);
        button_group_add_but(&mut block, 7);
        button_group_add_but(&mut block, 8);
        button_group_replace_but_ptr(&mut block, 7, 9);
        assert_eq!(block.button_groups[0].buttons, [9]);
        assert_eq!(block.button_groups[1].buttons, [9, 8]);
    }
}
