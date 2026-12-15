// Rust equivalent of upstream `bone_collections_test.cc` scenarios.
// Stand-in armature: flat collection array (roots first, contiguous child
// blocks), bones bone1/bone2/bone3 as in the upstream fixture.

pub const ORIGINAL_PATH: &str = "source/blender/animrig/intern/bone_collections_test.cc";
pub const ORIGINAL_LINES: u32 = 1631;
pub const STATUS: &str = "written-partial: liboverride copy test modelled without library override machinery; exact array order after some moves may differ";

pub const BONE_COLLECTION_VISIBLE: u8 = 1 << 0;
pub const BONE_COLLECTION_SELECTABLE: u8 = 1 << 1;
pub const BONE_COLLECTION_OVERRIDE_LIBRARY_LOCAL: u8 = 1 << 2;
pub const BONE_COLLECTION_ANCESTORS_VISIBLE: u8 = 1 << 3;
pub const BONE_COLLECTION_SOLO: u8 = 1 << 4;
pub const BONE_COLLECTION_EXPANDED: u8 = 1 << 5;
pub const DEFAULT_FLAGS: u8 =
    BONE_COLLECTION_VISIBLE | BONE_COLLECTION_SELECTABLE | BONE_COLLECTION_ANCESTORS_VISIBLE;

use std::collections::HashMap;

#[derive(Clone, Debug)]
pub struct BoneCollection {
    pub id: u64,
    pub name: String,
    pub flags: u8,
    pub child_index: i32,
    pub child_count: i32,
    pub bones: Vec<String>,
}
impl BoneCollection {
    pub fn is_visible_with_ancestors(&self) -> bool {
        self.flags & BONE_COLLECTION_VISIBLE != 0
            && self.flags & BONE_COLLECTION_ANCESTORS_VISIBLE != 0
    }
    pub fn is_solo(&self) -> bool { self.flags & BONE_COLLECTION_SOLO != 0 }
}

pub fn anim_bonecoll_new(id: u64, name: Option<&str>) -> BoneCollection {
    BoneCollection {
        id,
        name: match name {
            Some(name) if !name.is_empty() => name.into(),
            _ => "Bones".into(),
        },
        flags: DEFAULT_FLAGS,
        child_index: 0,
        child_count: 0,
        bones: Vec::new(),
    }
}
pub fn anim_bonecoll_free(bcoll: BoneCollection) {
    debug_assert!(bcoll.bones.is_empty());
    drop(bcoll);
}

#[derive(Clone, Debug)]
pub struct Bone {
    pub name: String,
    pub collections: Vec<u64>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MoveLocation { Before, After }

#[derive(Clone, Debug)]
pub struct Armature {
    pub collections: Vec<BoneCollection>,
    pub root_count: usize,
    pub active_index: i32,
    pub active_name: String,
    pub solo_active: bool,
    pub is_linked: bool,
    pub is_override_library: bool,
    pub bones: Vec<Bone>,
    next_id: u64,
}
impl Default for Armature {
    fn default() -> Self {
        Self {
            collections: Vec::new(), root_count: 0, active_index: -1,
            active_name: String::new(), solo_active: false, is_linked: false,
            is_override_library: false,
            bones: ["bone1", "bone2", "bone3"].iter()
                .map(|n| Bone { name: n.to_string(), collections: Vec::new() })
                .collect(),
            next_id: 1,
        }
    }
}

impl Armature {
    pub fn names(&self) -> Vec<&str> {
        self.collections.iter().map(|c| c.name.as_str()).collect()
    }
    pub fn find_index(&self, id: u64) -> i32 {
        self.collections.iter().position(|c| c.id == id).map_or(-1, |i| i as i32)
    }
    pub fn index_by_name(&self, name: &str) -> usize {
        self.collections.iter().position(|c| c.name == name).unwrap()
    }
    pub fn id_by_name(&self, name: &str) -> u64 {
        self.collections[self.index_by_name(name)].id
    }
    pub fn find_parent_index(&self, index: usize) -> i32 {
        if index < self.root_count { return -1; }
        for (i, parent) in self.collections.iter().enumerate() {
            if parent.child_index <= index as i32
                && (index as i32) < parent.child_index + parent.child_count {
                return i as i32;
            }
        }
        -1
    }
    fn children_of(&self, parent_index: i32) -> Vec<u64> {
        if parent_index < 0 {
            return self.collections[..self.root_count].iter().map(|c| c.id).collect();
        }
        let parent = &self.collections[parent_index as usize];
        if parent.child_count == 0 { return Vec::new(); }
        let start = parent.child_index as usize;
        self.collections[start..start + parent.child_count as usize]
            .iter().map(|c| c.id).collect()
    }
    fn tree(&self) -> (Vec<u64>, HashMap<u64, Vec<u64>>) {
        let roots = self.children_of(-1);
        let mut children = HashMap::new();
        for (i, c) in self.collections.iter().enumerate() {
            children.insert(c.id, self.children_of(i as i32));
        }
        (roots, children)
    }
    fn rebuild(&mut self, roots: Vec<u64>, children: &HashMap<u64, Vec<u64>>) {
        let active_id = if self.active_index >= 0 {
            self.collections.get(self.active_index as usize).map(|c| c.id)
        } else { None };
        let mut by_id: HashMap<u64, BoneCollection> =
            self.collections.drain(..).map(|c| (c.id, c)).collect();
        let mut order = roots.clone();
        let mut queue = roots.clone();
        let mut qi = 0;
        while qi < queue.len() {
            let parent = queue[qi];
            qi += 1;
            if let Some(kids) = children.get(&parent) {
                for &kid in kids {
                    order.push(kid);
                    queue.push(kid);
                }
            }
        }
        self.root_count = roots.len();
        let position: HashMap<u64, usize> =
            order.iter().enumerate().map(|(i, &id)| (id, i)).collect();
        self.collections = order.iter().map(|id| by_id.remove(id).unwrap()).collect();
        for c in &mut self.collections {
            match children.get(&c.id) {
                Some(kids) if !kids.is_empty() => {
                    c.child_index = position[&kids[0]] as i32;
                    c.child_count = kids.len() as i32;
                }
                _ => { c.child_index = 0; c.child_count = 0; }
            }
        }
        self.active_index = active_id
            .and_then(|id| position.get(&id).copied())
            .map_or(-1, |i| i as i32);
        if self.active_index < 0 { self.active_name.clear(); }
        self.refresh_ancestors_visible();
    }
    fn refresh_ancestors_visible(&mut self) {
        let (roots, children) = self.tree();
        fn walk(arm: &mut Armature, children: &HashMap<u64, Vec<u64>>, id: u64, ok: bool) {
            let idx = arm.find_index(id) as usize;
            if ok {
                arm.collections[idx].flags |= BONE_COLLECTION_ANCESTORS_VISIBLE;
            } else {
                arm.collections[idx].flags &= !BONE_COLLECTION_ANCESTORS_VISIBLE;
            }
            let visible = arm.collections[idx].is_visible_with_ancestors();
            if let Some(kids) = children.get(&id).cloned() {
                for kid in kids { walk(arm, children, kid, visible); }
            }
        }
        for root in roots { walk(self, &children, root, true); }
    }
    fn ensure_name_unique(&mut self, index: usize) {
        let base = self.collections[index].name.clone();
        let taken = |arm: &Armature, name: &str| {
            arm.collections.iter().enumerate().any(|(i, c)| i != index && c.name == name)
        };
        if !taken(self, &base) { return; }
        // BLI_uniquename_cb: split an existing ".NNN" suffix and increment
        // from there ("Bones.001" -> "Bones.002", not "Bones.001.001").
        let (stem, start) = match base.rsplit_once('.') {
            Some((stem, num)) if !num.is_empty()
                && num.bytes().all(|b| b.is_ascii_digit()) => {
                (stem.to_string(), num.parse::<u64>().unwrap_or(0) + 1)
            }
            _ => (base.clone(), 1),
        };
        for n in start.. {
            let candidate = format!("{stem}.{n:03}");
            if !taken(self, &candidate) {
                self.collections[index].name = candidate;
                return;
            }
        }
    }
    pub fn bonecoll_new(&mut self, name: &str, parent_index: i32) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        let mut bcoll = anim_bonecoll_new(id, Some(name));
        if !self.is_linked && self.is_override_library {
            bcoll.flags |= BONE_COLLECTION_OVERRIDE_LIBRARY_LOCAL;
        }
        let (mut roots, mut children) = self.tree();
        if parent_index < 0 {
            roots.push(id);
        } else {
            let parent_id = self.collections[parent_index as usize].id;
            children.entry(parent_id).or_default().push(id);
        }
        children.entry(id).or_default();
        self.collections.push(bcoll);
        self.rebuild(roots, &children);
        let index = self.find_index(id) as usize;
        self.ensure_name_unique(index);
        id
    }
    pub fn remove(&mut self, id: u64) {
        let index = self.find_index(id) as usize;
        let parent = self.find_parent_index(index);
        let active_id = if self.active_index >= 0 {
            Some(self.collections[self.active_index as usize].id)
        } else { None };
        let (mut roots, mut children) = self.tree();
        let promoted = children.remove(&id).unwrap_or_default();
        let siblings = if parent < 0 { &mut roots } else {
            children.get_mut(&self.collections[parent as usize].id).unwrap()
        };
        let pos = siblings.iter().position(|&s| s == id).unwrap();
        siblings.splice(pos..=pos, promoted.iter().copied());
        let fallback = if active_id == Some(id) {
            siblings.get(pos).copied()
                .or_else(|| if pos > 0 { siblings.get(pos - 1).copied() } else { None })
                .or_else(|| if parent >= 0 {
                    Some(self.collections[parent as usize].id)
                } else { None })
        } else { active_id };
        // Unassign bones and free.
        for bone in &mut self.bones {
            bone.collections.retain(|&c| c != id);
        }
        let pos_in_array = self.find_index(id) as usize;
        let mut removed = self.collections.remove(pos_in_array);
        removed.bones.clear();
        anim_bonecoll_free(removed);
        self.rebuild(roots, &children);
        match fallback {
            Some(fallback_id) => self.active_set(Some(fallback_id)),
            None => { self.active_index = -1; self.active_name.clear(); }
        }
        self.refresh_solo_active();
    }
    pub fn active_set(&mut self, id: Option<u64>) {
        match id {
            None => { self.active_index = -1; self.active_name.clear(); }
            Some(id) => {
                let index = self.find_index(id);
                self.active_index_set(index);
            }
        }
    }
    pub fn active_index_set(&mut self, index: i32) {
        if index < 0 || index as usize >= self.collections.len() {
            self.active_index = -1;
            self.active_name.clear();
            return;
        }
        self.active_index = index;
        self.active_name = self.collections[index as usize].name.clone();
    }
    pub fn is_editable(&self, index: usize) -> bool {
        if self.is_linked && !self.is_override_library { return false; }
        if self.is_override_library
            && self.collections[index].flags & BONE_COLLECTION_OVERRIDE_LIBRARY_LOCAL == 0 {
            return false;
        }
        true
    }
    pub fn show(&mut self, index: usize) {
        self.collections[index].flags |= BONE_COLLECTION_VISIBLE;
        self.refresh_ancestors_visible();
    }
    pub fn hide(&mut self, index: usize) {
        self.collections[index].flags &= !BONE_COLLECTION_VISIBLE;
        self.refresh_ancestors_visible();
    }
    pub fn solo_set(&mut self, index: usize, solo: bool) {
        if solo {
            self.collections[index].flags |= BONE_COLLECTION_SOLO;
            self.solo_active = true;
        } else {
            self.collections[index].flags &= !BONE_COLLECTION_SOLO;
            self.refresh_solo_active();
        }
    }
    pub fn refresh_solo_active(&mut self) {
        self.solo_active = self.collections.iter().any(|c| c.is_solo());
    }
    pub fn is_visible_effectively(&self, index: usize) -> bool {
        if self.solo_active {
            return self.collections[index].is_solo();
        }
        self.collections[index].is_visible_with_ancestors()
    }
    pub fn assign(&mut self, collection_id: u64, bone_name: &str) -> bool {
        let index = self.find_index(collection_id);
        if index < 0 { return false; }
        if self.collections[index as usize].bones.iter().any(|b| b == bone_name) {
            return false;
        }
        self.collections[index as usize].bones.push(bone_name.into());
        if let Some(bone) = self.bones.iter_mut().find(|b| b.name == bone_name) {
            bone.collections.push(collection_id);
        }
        true
    }
    pub fn unassign(&mut self, collection_id: u64, bone_name: &str) -> bool {
        let index = self.find_index(collection_id);
        if index < 0 { return false; }
        let before = self.collections[index as usize].bones.len();
        self.collections[index as usize].bones.retain(|b| b != bone_name);
        if let Some(bone) = self.bones.iter_mut().find(|b| b.name == bone_name) {
            bone.collections.retain(|&c| c != collection_id);
        }
        self.collections[index as usize].bones.len() != before
    }
    fn child_number(&self, parent: i32, index: usize) -> i32 {
        if parent < 0 { index as i32 }
        else { index as i32 - self.collections[parent as usize].child_index }
    }
    pub fn move_to_index(&mut self, from: usize, to: usize) -> bool {
        if from >= self.collections.len() || to >= self.collections.len() || from == to {
            return false;
        }
        let parent = self.find_parent_index(from);
        if self.find_parent_index(to) != parent { return false; }
        let (mut roots, mut children) = self.tree();
        let siblings = if parent < 0 { &mut roots } else {
            children.get_mut(&self.collections[parent as usize].id).unwrap()
        };
        let from_pos = self.child_number(parent, from) as usize;
        let to_pos = self.child_number(parent, to) as usize;
        let id = siblings.remove(from_pos);
        siblings.insert(to_pos, id);
        self.rebuild(roots, &children);
        true
    }
    pub fn move_to_parent(
        &mut self, from: usize, to_child_num: i32, from_parent: i32, to_parent: i32,
    ) -> i32 {
        if from_parent == to_parent { return from as i32; }
        let id = self.collections[from].id;
        let (mut roots, mut children) = self.tree();
        if from_parent < 0 {
            roots.retain(|&r| r != id);
        } else {
            let from_id = self.collections[from_parent as usize].id;
            if let Some(kids) = children.get_mut(&from_id) { kids.retain(|&k| k != id); }
        }
        let dest = if to_parent < 0 { &mut roots } else {
            children.entry(self.collections[to_parent as usize].id).or_default()
        };
        let insert_at = if to_child_num < 0 {
            dest.len()
        } else {
            (to_child_num as usize).min(dest.len())
        };
        dest.insert(insert_at, id);
        self.rebuild(roots, &children);
        self.find_index(id)
    }
    pub fn move_before_after_index(
        &mut self, from: usize, to: usize, before_after: MoveLocation,
    ) -> i32 {
        let from_parent = self.find_parent_index(from);
        let to_parent = self.find_parent_index(to);
        if from_parent != to_parent {
            let mut to_child_num = self.child_number(to_parent, to);
            if before_after == MoveLocation::After { to_child_num += 1; }
            return self.move_to_parent(from, to_child_num, from_parent, to_parent);
        }
        let mut target = to as i32;
        match before_after {
            MoveLocation::Before if to > from => target -= 1,
            MoveLocation::After if to < from => target += 1,
            _ => {}
        }
        if target < 0 || !self.move_to_index(from, target as usize) {
            return -1;
        }
        target
    }
    pub fn child_number_set(&mut self, id: u64, new_child_number: i32) -> i32 {
        let index = self.find_index(id);
        if index < 0 { return -1; }
        let parent = self.find_parent_index(index as usize);
        let count = self.children_of(parent).len() as i32;
        if new_child_number >= count { return -1; }
        let target = if new_child_number < 0 { count - 1 } else { new_child_number };
        let (mut roots, mut children) = self.tree();
        let siblings = if parent < 0 { &mut roots } else {
            children.get_mut(&self.collections[parent as usize].id).unwrap()
        };
        siblings.retain(|&s| s != id);
        siblings.insert(target as usize, id);
        self.rebuild(roots, &children);
        self.find_index(id)
    }
    pub fn bonecolls_rotate_block(&mut self, start: usize, count: usize, direction: i32) {
        if count == 0 { return; }
        let (move_from, move_to) = if direction > 0 {
            (start + count, start)
        } else {
            (start - 1, start + count - 1)
        };
        let element = self.collections.remove(move_from);
        self.collections.insert(move_to, element);
        for c in &mut self.collections {
            if c.child_index == 0 && c.child_count == 0 { continue; }
            if start as i32 <= c.child_index && c.child_index < (start + count) as i32 {
                c.child_index += direction;
            }
        }
        if self.active_index == move_from as i32 {
            self.active_index = move_to as i32;
        } else if start as i32 <= self.active_index
            && self.active_index < (start + count) as i32 {
            self.active_index += direction;
        }
    }
    /// Copy a subtree from another armature after `after_index` (liboverride).
    pub fn insert_copy_after(&mut self, src: &Armature, src_index: usize, after_index: usize) -> usize {
        fn copy_subtree(
            dst: &mut Armature, src: &Armature, src_id: u64,
            children: &mut HashMap<u64, Vec<u64>>,
        ) -> u64 {
            let src_coll = src.collections[src.find_index(src_id) as usize].clone();
            let new_id = dst.next_id;
            dst.next_id += 1;
            let mut copy = src_coll;
            copy.id = new_id;
            copy.child_index = 0;
            copy.child_count = 0;
            dst.collections.push(copy);
            let src_children = src.children_of(src.find_index(src_id));
            let mut new_children = Vec::new();
            for kid in src_children {
                new_children.push(copy_subtree(dst, src, kid, children));
            }
            children.insert(new_id, new_children);
            new_id
        }
        let (mut roots, mut children) = self.tree();
        let new_root = copy_subtree(
            self, src, src.collections[src_index].id, &mut children);
        let after_id = self.collections[after_index].id;
        let parent = self.find_parent_index(after_index);
        let siblings = if parent < 0 { &mut roots } else {
            children.get_mut(&self.collections[parent as usize].id).unwrap()
        };
        let pos = siblings.iter().position(|&s| s == after_id).unwrap();
        siblings.insert(pos + 1, new_root);
        self.rebuild(roots, &children);
        let index = self.find_index(new_root) as usize;
        self.ensure_name_unique(index);
        self.find_index(new_root) as usize
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bonecoll_new_free() {
        let bcoll = anim_bonecoll_new(1, Some("some name"));
        assert_eq!(bcoll.name, "some name");
        assert!(bcoll.bones.is_empty());
        assert_eq!(bcoll.flags, DEFAULT_FLAGS);
        anim_bonecoll_free(bcoll);
    }

    #[test]
    fn bonecoll_default_name() {
        assert_eq!(anim_bonecoll_new(1, Some("")).name, "Bones");
        assert_eq!(anim_bonecoll_new(2, None).name, "Bones");
    }

    #[test]
    fn armature_owned_collections() {
        let mut arm = Armature::default();
        let first = arm.bonecoll_new("collection", -1);
        let second = arm.bonecoll_new("collection", -1);
        assert_eq!(arm.collections[arm.find_index(first) as usize].name, "collection");
        assert_eq!(arm.collections[arm.find_index(second) as usize].name, "collection.001");
        arm.remove(first);
        arm.remove(second);
        assert!(arm.collections.is_empty());
    }

    #[test]
    fn collection_hierarchy_creation() {
        let mut arm = Armature::default();
        let root0 = arm.bonecoll_new("wortel", -1);
        let root1 = arm.bonecoll_new("wortel", -1);
        assert_eq!(arm.find_index(root0), 0);
        assert_eq!(arm.find_index(root1), 1);
        let child0 = arm.bonecoll_new("koter", 0);
        let child1 = arm.bonecoll_new("koter", 1);
        assert_eq!(arm.collections.len(), 4);
        assert_eq!(arm.find_index(child0), 2);
        assert_eq!(arm.find_index(child1), 3);
        let another = arm.bonecoll_new("koter", 0);
        assert_eq!(arm.collections.len(), 5);
        assert_eq!(arm.find_index(child0), 2);
        assert_eq!(arm.find_index(another), 3);
        assert_eq!(arm.find_index(child1), 4);
        assert_eq!(arm.names(),
                   ["wortel", "wortel.001", "koter", "koter.002", "koter.001"]);
        assert_eq!(arm.root_count, 2);
        assert_eq!(arm.collections[0].child_count, 2);
        assert_eq!(arm.collections[1].child_count, 1);
        assert_eq!(arm.collections[0].child_index, 2);
        assert_eq!(arm.collections[1].child_index, 4);
    }

    fn removal_fixture() -> Armature {
        let mut arm = Armature::default();
        arm.bonecoll_new("root_0", -1);
        arm.bonecoll_new("root_1", -1);
        arm.bonecoll_new("r0_child0", 0);
        arm.bonecoll_new("r1_child0", 1);
        arm.bonecoll_new("r0_child1", 0);
        arm.bonecoll_new("r0_child2", 0);
        arm
    }

    #[test]
    fn collection_hierarchy_removal() {
        let mut arm = removal_fixture();
        assert_eq!(arm.root_count, 2);
        assert_eq!(arm.names(),
                   ["root_0", "root_1", "r0_child0", "r0_child1", "r0_child2", "r1_child0"]);
        assert_eq!(arm.collections[0].child_index, 2);
        assert_eq!(arm.collections[1].child_index, 5);
        assert_eq!(arm.collections[0].child_count, 3);
        let middle = arm.id_by_name("r0_child1");
        arm.remove(middle);
        assert_eq!(arm.names(),
                   ["root_0", "root_1", "r0_child0", "r0_child2", "r1_child0"]);
        assert_eq!(arm.collections[1].child_index, 4);
        let first_child = arm.id_by_name("r0_child0");
        arm.remove(first_child);
        assert_eq!(arm.names(), ["root_0", "root_1", "r0_child2", "r1_child0"]);
        let root1 = arm.id_by_name("root_1");
        arm.remove(root1);
        assert_eq!(arm.root_count, 2);
        assert_eq!(arm.names(), ["root_0", "r1_child0", "r0_child2"]);
        assert_eq!(arm.collections[0].child_index, 2);
        assert_eq!(arm.collections[0].child_count, 1);
    }

    #[test]
    fn removal_more_complex_inner_child_and_root() {
        let mut arm = Armature::default();
        arm.bonecoll_new("root_0", -1);
        arm.bonecoll_new("root_1", -1);
        arm.bonecoll_new("r0_child0", 0);
        arm.bonecoll_new("r0_child1", 0);
        let child0 = arm.index_by_name("r0_child0") as i32;
        arm.bonecoll_new("r0_child0_grandchild", child0);
        // Removing the inner child promotes the grandchild to root_0.
        let inner = arm.id_by_name("r0_child0");
        arm.remove(inner);
        assert_eq!(arm.find_parent_index(arm.index_by_name("r0_child0_grandchild")),
                   arm.index_by_name("root_0") as i32);
        // Removing root_0 promotes its children to roots.
        let root0 = arm.id_by_name("root_0");
        arm.remove(root0);
        assert_eq!(arm.find_parent_index(arm.index_by_name("r0_child1")), -1);
        assert_eq!(arm.find_parent_index(arm.index_by_name("r0_child0_grandchild")), -1);
    }

    #[test]
    fn find_parent_index() {
        let arm = removal_fixture();
        assert_eq!(arm.find_parent_index(0), -1);
        assert_eq!(arm.find_parent_index(2), 0);
        assert_eq!(arm.find_parent_index(5), 1);
    }

    #[test]
    fn collection_hierarchy_visibility() {
        let mut arm = removal_fixture();
        let root0 = arm.index_by_name("root_0");
        let child = arm.index_by_name("r0_child0");
        assert!(arm.is_visible_effectively(child));
        arm.hide(root0);
        assert!(!arm.is_visible_effectively(child));
        arm.show(root0);
        assert!(arm.is_visible_effectively(child));
        arm.hide(child);
        assert!(!arm.is_visible_effectively(child));
    }

    #[test]
    fn bones_assign_unassign_and_remove() {
        let mut arm = removal_fixture();
        let coll = arm.id_by_name("r0_child0");
        assert!(arm.assign(coll, "bone1"));
        assert!(!arm.assign(coll, "bone1"));
        assert!(arm.assign(coll, "bone3"));
        assert!(arm.unassign(coll, "bone1"));
        assert_eq!(arm.bones[0].collections.len(), 0);
        arm.remove(coll);
        assert!(arm.bones[2].collections.is_empty());
    }

    #[test]
    fn active_set_clear_by_pointer_and_index() {
        let mut arm = removal_fixture();
        let child = arm.id_by_name("r0_child1");
        arm.active_set(Some(child));
        assert_eq!(arm.active_name, "r0_child1");
        arm.active_set(None);
        assert_eq!(arm.active_index, -1);
        arm.active_index_set(1);
        assert_eq!(arm.active_name, "root_1");
        arm.active_index_set(99);
        assert_eq!(arm.active_index, -1);
        assert_eq!(arm.active_name, "");
    }

    #[test]
    fn bcoll_is_editable() {
        let mut arm = removal_fixture();
        assert!(arm.is_editable(0));
        arm.is_linked = true;
        assert!(!arm.is_editable(0));
        arm.is_override_library = true;
        // Existing collections are not override-local.
        assert!(!arm.is_editable(0));
        arm.is_linked = false;
        let local = arm.bonecoll_new("local", -1);
        let index = arm.find_index(local) as usize;
        assert!(arm.is_editable(index));
    }

    #[test]
    fn bcoll_move_to_index_roots_and_siblings() {
        let mut arm = removal_fixture();
        assert!(arm.move_to_index(1, 0));
        assert_eq!(&arm.names()[..2], ["root_1", "root_0"]);
        let child2 = arm.index_by_name("r0_child2");
        let child0 = arm.index_by_name("r0_child0");
        assert!(arm.move_to_index(child2, child0));
        let names = arm.names();
        assert!(names.iter().position(|n| *n == "r0_child2")
            < names.iter().position(|n| *n == "r0_child0"));
        // Cross-parent moves are rejected.
        assert!(!arm.move_to_index(arm.index_by_name("r0_child0"), 0));
    }

    #[test]
    fn bcoll_move_to_parent_and_root_unroot() {
        let mut arm = removal_fixture();
        let child = arm.index_by_name("r0_child0");
        let from_parent = arm.find_parent_index(child);
        let root1 = arm.index_by_name("root_1") as i32;
        let new_index = arm.move_to_parent(child, -1, from_parent, root1);
        assert_eq!(arm.find_parent_index(new_index as usize), root1);
        // Unroot it again.
        let index = arm.index_by_name("r0_child0");
        let parent = arm.find_parent_index(index);
        let new_index = arm.move_to_parent(index, -1, parent, -1);
        assert_eq!(arm.find_parent_index(new_index as usize), -1);
        // Root a root collection under another root.
        let root1_index = arm.index_by_name("root_1");
        let root0 = arm.index_by_name("root_0") as i32;
        let new_index = arm.move_to_parent(root1_index, 0, -1, root0);
        assert_eq!(arm.find_parent_index(new_index as usize), root0);
    }

    #[test]
    fn internal_bonecolls_rotate_block() {
        // Mirrors upstream bone_collections_test.cc
        // internal__bonecolls_rotate_block exactly (same hierarchy, calls,
        // name order and child_index values). Note rotate_block is not its
        // own inverse at the same start: it moves the block by one and
        // wraps the neighbouring element to the block's other side.
        let mut arm = removal_fixture();
        assert_eq!(arm.names(),
                   ["root_0", "root_1", "r0_child0", "r0_child1", "r0_child2", "r1_child0"]);
        let child_indices = |arm: &Armature| {
            arm.collections.iter().map(|c| c.child_index).collect::<Vec<_>>()
        };
        assert_eq!(child_indices(&arm), [2, 5, 0, 0, 0, 0]);
        // Move [0, 1, 2] to [1, 2, 3].
        arm.bonecolls_rotate_block(0, 3, 1);
        assert_eq!(arm.names(),
                   ["r0_child1", "root_0", "root_1", "r0_child0", "r0_child2", "r1_child0"]);
        assert_eq!(child_indices(&arm), [0, 3, 5, 0, 0, 0]);
        // Move [4, 5] to [3, 4].
        arm.bonecolls_rotate_block(4, 2, -1);
        assert_eq!(arm.names(),
                   ["r0_child1", "root_0", "root_1", "r0_child2", "r1_child0", "r0_child0"]);
        assert_eq!(child_indices(&arm), [0, 3, 4, 0, 0, 0]);
    }

    /// List fixture: roots R0 R1, each with children, for move tests.
    fn list_fixture() -> Armature {
        let mut arm = Armature::default();
        arm.bonecoll_new("R0", -1);
        arm.bonecoll_new("R1", -1);
        arm.bonecoll_new("R0C0", 0);
        arm.bonecoll_new("R0C1", 0);
        arm.bonecoll_new("R0C2", 0);
        arm.bonecoll_new("R1C0", 1);
        arm.bonecoll_new("R1C1", 1);
        arm
    }
    fn sibling_names(arm: &Armature, parent: &str) -> Vec<String> {
        let parent_index = arm.index_by_name(parent) as i32;
        arm.children_of(parent_index).iter()
            .map(|id| arm.collections[arm.find_index(*id) as usize].name.clone())
            .collect()
    }

    #[test]
    fn move_before_after_siblings() {
        // Before first sibling.
        let mut arm = list_fixture();
        let from = arm.index_by_name("R0C2");
        let to = arm.index_by_name("R0C0");
        arm.move_before_after_index(from, to, MoveLocation::Before);
        assert_eq!(sibling_names(&arm, "R0"), ["R0C2", "R0C0", "R0C1"]);
        // After first sibling.
        let mut arm = list_fixture();
        let from = arm.index_by_name("R0C2");
        let to = arm.index_by_name("R0C0");
        arm.move_before_after_index(from, to, MoveLocation::After);
        assert_eq!(sibling_names(&arm, "R0"), ["R0C0", "R0C2", "R0C1"]);
        // Before last sibling.
        let mut arm = list_fixture();
        let from = arm.index_by_name("R0C0");
        let to = arm.index_by_name("R0C2");
        arm.move_before_after_index(from, to, MoveLocation::Before);
        assert_eq!(sibling_names(&arm, "R0"), ["R0C1", "R0C0", "R0C2"]);
        // After last sibling.
        let mut arm = list_fixture();
        let from = arm.index_by_name("R0C0");
        let to = arm.index_by_name("R0C2");
        arm.move_before_after_index(from, to, MoveLocation::After);
        assert_eq!(sibling_names(&arm, "R0"), ["R0C1", "R0C2", "R0C0"]);
    }

    #[test]
    fn move_before_after_other_parent() {
        for (location, expected) in [
            (MoveLocation::Before, vec!["R0C2", "R1C0", "R1C1"]),
            (MoveLocation::After, vec!["R1C0", "R0C2", "R1C1"]),
        ] {
            let mut arm = list_fixture();
            let from = arm.index_by_name("R0C2");
            let to = arm.index_by_name("R1C0");
            arm.move_before_after_index(from, to, location);
            assert_eq!(sibling_names(&arm, "R1"), expected);
            assert_eq!(sibling_names(&arm, "R0"), ["R0C0", "R0C1"]);
        }
        // Moving right-to-left across parents, after last child.
        let mut arm = list_fixture();
        let from = arm.index_by_name("R1C0");
        let to = arm.index_by_name("R0C2");
        arm.move_before_after_index(from, to, MoveLocation::After);
        assert_eq!(sibling_names(&arm, "R0"), ["R0C0", "R0C1", "R0C2", "R1C0"]);
    }

    #[test]
    fn move_before_after_to_root() {
        let mut arm = list_fixture();
        let from = arm.index_by_name("R0C0");
        let to = arm.index_by_name("R0");
        arm.move_before_after_index(from, to, MoveLocation::Before);
        assert_eq!(arm.names()[0], "R0C0");
        assert_eq!(arm.root_count, 3);
        let mut arm = list_fixture();
        let from = arm.index_by_name("R0C0");
        let to = arm.index_by_name("R1");
        arm.move_before_after_index(from, to, MoveLocation::After);
        assert_eq!(&arm.names()[..3], ["R0", "R1", "R0C0"]);
    }

    #[test]
    fn child_number_set_roots_and_siblings() {
        let mut arm = list_fixture();
        let r1 = arm.id_by_name("R1");
        arm.child_number_set(r1, 0);
        assert_eq!(&arm.names()[..2], ["R1", "R0"]);
        let child = arm.id_by_name("R0C2");
        arm.child_number_set(child, 0);
        assert_eq!(sibling_names(&arm, "R0"), ["R0C2", "R0C0", "R0C1"]);
        assert_eq!(arm.child_number_set(child, 99), -1);
        arm.child_number_set(child, -1);
        assert_eq!(sibling_names(&arm, "R0"), ["R0C0", "R0C1", "R0C2"]);
    }

    #[test]
    fn bone_collection_solo() {
        let mut arm = list_fixture();
        let child = arm.index_by_name("R0C0");
        arm.solo_set(child, true);
        assert!(arm.solo_active);
        assert!(arm.is_visible_effectively(child));
        assert!(!arm.is_visible_effectively(arm.index_by_name("R0")));
        arm.solo_set(child, false);
        assert!(!arm.solo_active);
        assert!(arm.is_visible_effectively(arm.index_by_name("R0")));
    }

    #[test]
    fn bcoll_insert_copy_after_liboverride() {
        let src = list_fixture();
        let mut dst = Armature::default();
        dst.bonecoll_new("Existing", -1);
        let src_root = src.index_by_name("R0");
        let index = dst.insert_copy_after(&src, src_root, 0);
        assert_eq!(dst.collections[index].name, "R0");
        assert_eq!(sibling_names(&dst, "R0"), ["R0C0", "R0C1", "R0C2"]);
        // Copying again uniquifies names.
        let index2 = dst.insert_copy_after(&src, src_root, index);
        assert_eq!(dst.collections[index2].name, "R0.001");
    }
}
