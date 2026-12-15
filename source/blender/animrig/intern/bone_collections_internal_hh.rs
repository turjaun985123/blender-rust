//! Rust equivalent of upstream `bone_collections_internal.hh`: internal
//! bone-collection array operations, exposed for unit tests.
//! Stand-in armature: flat collection array with child_index/child_count.

pub const ORIGINAL_PATH: &str = "source/blender/animrig/intern/bone_collections_internal.hh";
pub const ORIGINAL_LINES: u32 = 74;
pub const STATUS: &str = "written";

#[derive(Clone, Debug, Default)]
pub struct BoneCollection {
    pub id: u64,
    pub name: String,
    pub child_index: i32,
    pub child_count: i32,
    pub bones: Vec<String>,
}

#[derive(Clone, Debug, Default)]
pub struct Armature {
    pub name: String,
    pub collections: Vec<BoneCollection>,
    pub root_count: usize,
    pub active_index: i32,
    /// Bone name -> collection ids it belongs to (reverse references).
    pub bone_collections: Vec<(String, Vec<u64>)>,
    pub edit_bone_collections: Vec<(String, Vec<u64>)>,
}

impl Armature {
    pub fn new(name: &str, names: &[&str], root_count: usize) -> Self {
        Self {
            name: name.into(),
            collections: names.iter().enumerate().map(|(i, n)| BoneCollection {
                id: i as u64 + 1, name: n.to_string(), ..Default::default()
            }).collect(),
            root_count,
            active_index: -1,
            ..Default::default()
        }
    }
}

/// Move the block `[start, start+count)` by `direction` (+1 or -1) as a
/// rotation: the neighbouring element wraps to the other side, so nothing
/// is lost. Length is unchanged; `child_index` references into the block
/// and the active index follow the move. `child_count` is untouched.
pub fn bonecolls_rotate_block(
    armature: &mut Armature, start_index: usize, count: usize, direction: i32,
) {
    debug_assert!(direction == 1 || direction == -1, "direction must be -1 or +1");
    if count == 0 { return; }
    let (move_from, move_to) = if direction > 0 {
        (start_index + count, start_index)
    } else {
        (start_index - 1, start_index + count - 1)
    };
    let element = armature.collections.remove(move_from);
    armature.collections.insert(move_to, element);
    for c in &mut armature.collections {
        if c.child_index == 0 && c.child_count == 0 { continue; }
        if start_index as i32 <= c.child_index
            && c.child_index < (start_index + count) as i32 {
            c.child_index += direction;
        }
    }
    if armature.active_index == move_from as i32 {
        armature.active_index = move_to as i32;
    } else if start_index as i32 <= armature.active_index
        && armature.active_index < (start_index + count) as i32 {
        armature.active_index += direction;
    }
}

/// Move one collection to another index, via `bonecolls_rotate_block`.
pub fn bonecolls_move_to_index(armature: &mut Armature, from_index: usize, to_index: usize) {
    if from_index == to_index { return; }
    debug_assert!(from_index < armature.collections.len());
    debug_assert!(to_index < armature.collections.len());
    if from_index < to_index {
        bonecolls_rotate_block(armature, from_index + 1, to_index - from_index, -1);
    } else {
        bonecolls_rotate_block(armature, to_index, from_index - to_index, 1);
    }
}

/// Find `id` searching only at `index`, `index-1`, `index+1`; -1 if absent.
pub fn bonecolls_find_index_near(armature: &Armature, id: u64, index: usize) -> i32 {
    if armature.collections.get(index).map(|c| c.id) == Some(id) {
        return index as i32;
    }
    if index > 0 && armature.collections[index - 1].id == id {
        return index as i32 - 1;
    }
    if index + 1 < armature.collections.len() && armature.collections[index + 1].id == id {
        return index as i32 + 1;
    }
    -1
}

/// Human-readable listing (upstream prints with ANSI colours; returned as
/// a string here so callers decide where it goes).
pub fn bonecolls_debug_list(armature: &Armature) -> String {
    let mut out = format!("Bone collections of armature \"{}\":\n", armature.name);
    out += &format!("    - root count: {}\n", armature.root_count);
    for (i, c) in armature.collections.iter().enumerate() {
        out += &format!("    - colls[{i}] = {:>24} ", c.name);
        if c.child_index == 0 && c.child_count == 0 {
            out += "(leaf)\n";
        } else {
            out += &format!("(child index: {}, count: {})\n", c.child_index, c.child_count);
        }
    }
    out
}

/// Unassign all (edit)bones from the collection and free it. Does not
/// update hierarchy information; callers handle that.
pub fn bonecoll_unassign_and_free(armature: &mut Armature, id: u64) {
    for (_, ids) in armature.bone_collections.iter_mut()
        .chain(armature.edit_bone_collections.iter_mut()) {
        ids.retain(|&c| c != id);
    }
    if let Some(pos) = armature.collections.iter().position(|c| c.id == id) {
        let mut removed = armature.collections.remove(pos);
        removed.bones.clear();
        drop(removed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn names(arm: &Armature) -> Vec<&str> {
        arm.collections.iter().map(|c| c.name.as_str()).collect()
    }
    #[test]
    fn rotate_block_both_directions() {
        // [. X B B B .] -> [. B B B X .] and back.
        let mut arm = Armature::new("A", &[".", "X", "B1", "B2", "B3", "."], 6);
        bonecolls_rotate_block(&mut arm, 2, 3, -1);
        assert_eq!(names(&arm), [".", "B1", "B2", "B3", "X", "."]);
        bonecolls_rotate_block(&mut arm, 1, 3, 1);
        assert_eq!(names(&arm), [".", "X", "B1", "B2", "B3", "."]);
    }
    #[test]
    fn rotate_updates_child_index_and_active() {
        let mut arm = Armature::new("A", &["P", "A", "B", "C"], 1);
        arm.collections[0].child_index = 1;
        arm.collections[0].child_count = 2;
        arm.active_index = 3;
        bonecolls_rotate_block(&mut arm, 1, 2, 1);
        assert_eq!(names(&arm), ["P", "C", "A", "B"]);
        assert_eq!(arm.collections[0].child_index, 2);
        assert_eq!(arm.active_index, 1);
    }
    #[test]
    fn move_to_index_and_find_near() {
        let mut arm = Armature::new("A", &["A", "B", "C", "D"], 4);
        bonecolls_move_to_index(&mut arm, 0, 2);
        assert_eq!(names(&arm), ["B", "C", "A", "D"]);
        let id_a = arm.collections[2].id;
        assert_eq!(bonecolls_find_index_near(&arm, id_a, 1), 2);
        assert_eq!(bonecolls_find_index_near(&arm, id_a, 0), -1);
    }
    #[test]
    fn unassign_and_free() {
        let mut arm = Armature::new("A", &["A", "B"], 2);
        arm.bone_collections.push(("Bone".into(), vec![1, 2]));
        bonecoll_unassign_and_free(&mut arm, 1);
        assert_eq!(names(&arm), ["B"]);
        assert_eq!(arm.bone_collections[0].1, vec![2]);
        assert!(bonecolls_debug_list(&arm).contains("root count: 2"));
    }
}
