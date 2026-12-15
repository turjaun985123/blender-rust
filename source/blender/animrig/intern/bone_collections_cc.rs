// Rust equivalent of upstream `bone_collections.cc`.
// Layout preserved: roots occupy `[0, root_count)`, each parent's children
// form one contiguous block (`child_index`/`child_count`, 0/0 = leaf).
// Stand-ins: collections/bones/edit-bones are owned values keyed by stable
// ids and names; ID properties are opaque strings; notifier/path-fix side
// effects are returned to the caller instead of performed.

pub const ORIGINAL_PATH: &str = "source/blender/animrig/intern/bone_collections.cc";
pub const ORIGINAL_LINES: u32 = 1635;
pub const STATUS: &str = "written-partial: ID-property copying, library-override ownership remapping, RNA path fixing and notifiers are stand-ins; exact array order after complex moves may differ from upstream rotation order";

// eBoneCollection_Flag (DNA_armature_types.h), verified against header.
pub const BONE_COLLECTION_VISIBLE: u8 = 1 << 0;
pub const BONE_COLLECTION_SELECTABLE: u8 = 1 << 1;
pub const BONE_COLLECTION_OVERRIDE_LIBRARY_LOCAL: u8 = 1 << 2;
pub const BONE_COLLECTION_ANCESTORS_VISIBLE: u8 = 1 << 3;
pub const BONE_COLLECTION_SOLO: u8 = 1 << 4;
pub const BONE_COLLECTION_EXPANDED: u8 = 1 << 5;
pub const DEFAULT_FLAGS: u8 =
    BONE_COLLECTION_VISIBLE | BONE_COLLECTION_SELECTABLE | BONE_COLLECTION_ANCESTORS_VISIBLE;
pub const BONECOLL_DEFAULT_NAME: &str = "Bones";

use std::collections::HashMap;

#[derive(Clone, Debug)]
pub struct BoneCollection {
    pub id: u64,
    pub name: String,
    pub flags: u8,
    pub child_index: i32,
    pub child_count: i32,
    /// Member bone names.
    pub bones: Vec<String>,
    pub prop: Option<String>,
    pub system_properties: Option<String>,
}
impl BoneCollection {
    pub fn is_visible(&self) -> bool { self.flags & BONE_COLLECTION_VISIBLE != 0 }
    pub fn is_solo(&self) -> bool { self.flags & BONE_COLLECTION_SOLO != 0 }
    pub fn is_expanded(&self) -> bool { self.flags & BONE_COLLECTION_EXPANDED != 0 }
    pub fn is_visible_with_ancestors(&self) -> bool {
        self.is_visible() && self.flags & BONE_COLLECTION_ANCESTORS_VISIBLE != 0
    }
    pub fn has_children(&self) -> bool { self.child_count > 0 }
}

/// Standalone new collection; empty name falls back to the default.
pub fn anim_bonecoll_new(id: u64, name: &str) -> BoneCollection {
    BoneCollection {
        id,
        name: if name.is_empty() { BONECOLL_DEFAULT_NAME.into() } else { name.into() },
        flags: DEFAULT_FLAGS,
        child_index: 0,
        child_count: 0,
        bones: Vec::new(),
        prop: None,
        system_properties: None,
    }
}

/// Freeing requires no remaining bone membership (upstream asserts this).
pub fn anim_bonecoll_free(bcoll: BoneCollection) {
    debug_assert!(bcoll.bones.is_empty(), "collection still has bones assigned");
    drop(bcoll);
}

#[derive(Clone, Debug, Default)]
pub struct Bone {
    pub name: String,
    /// Reverse references: ids of collections this bone belongs to.
    pub collections: Vec<u64>,
}
#[derive(Clone, Debug, Default)]
pub struct EditBone {
    pub name: String,
    pub collections: Vec<u64>,
}

#[derive(Clone, Debug)]
pub struct Armature {
    pub name: String,
    pub collections: Vec<BoneCollection>,
    pub root_count: usize,
    pub active_name: String,
    pub active_index: i32,
    pub solo_active: bool,
    pub is_linked: bool,
    pub is_override_library: bool,
    pub is_system_override: bool,
    pub bones: Vec<Bone>,
    pub edit_bones: Vec<EditBone>,
    pub act_bone: Option<String>,
    pub act_edbone: Option<String>,
    next_id: u64,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MoveLocation { Before, After }

impl Default for Armature {
    fn default() -> Self {
        Self {
            name: String::new(), collections: Vec::new(), root_count: 0,
            active_name: String::new(), active_index: -1, solo_active: false,
            is_linked: false, is_override_library: false, is_system_override: false,
            bones: Vec::new(), edit_bones: Vec::new(), act_bone: None,
            act_edbone: None, next_id: 1,
        }
    }
}

impl Armature {
    pub fn new(name: &str) -> Self {
        Self { name: name.into(), ..Self::default() }
    }
    fn fresh_id(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }
    pub fn names(&self) -> Vec<&str> {
        self.collections.iter().map(|c| c.name.as_str()).collect()
    }
    pub fn find_index(&self, id: u64) -> i32 {
        self.collections.iter().position(|c| c.id == id).map_or(-1, |i| i as i32)
    }
    pub fn get_index_by_name(&self, name: &str) -> i32 {
        self.collections.iter().position(|c| c.name == name).map_or(-1, |i| i as i32)
    }
    pub fn get_by_name(&self, name: &str) -> Option<&BoneCollection> {
        self.collections.iter().find(|c| c.name == name)
    }
    pub fn is_root(&self, index: usize) -> bool { index < self.root_count }
    pub fn find_parent_index(&self, index: usize) -> i32 {
        if index < self.root_count { return -1; }
        for (i, parent) in self.collections.iter().enumerate() {
            let start = parent.child_index;
            if start <= index as i32 && (index as i32) < start + parent.child_count {
                return i as i32;
            }
        }
        -1
    }
    pub fn is_child_of(&self, parent_index: i32, child_index: usize) -> bool {
        if self.is_root(child_index) { return parent_index == -1; }
        if parent_index < 0 { return false; }
        let parent = &self.collections[parent_index as usize];
        parent.child_index <= child_index as i32
            && (child_index as i32) < parent.child_index + parent.child_count
    }
    pub fn is_descendant_of(&self, parent_index: usize, descendant_index: usize) -> bool {
        if self.is_child_of(parent_index as i32, descendant_index) { return true; }
        let parent = &self.collections[parent_index];
        let (start, end) = (parent.child_index, parent.child_index + parent.child_count);
        (start..end).any(|i| self.is_descendant_of(i as usize, descendant_index))
    }
    fn child_number(&self, parent_index: i32, index: usize) -> i32 {
        if parent_index < 0 { return index as i32; }
        index as i32 - self.collections[parent_index as usize].child_index
    }
    pub fn child_number_find(&self, id: u64) -> i32 {
        let index = self.find_index(id);
        if index < 0 { return -1; }
        let parent = self.find_parent_index(index as usize);
        self.child_number(parent, index as usize)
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
    /// (roots, parent-id -> child ids) view of the hierarchy.
    fn tree(&self) -> (Vec<u64>, HashMap<u64, Vec<u64>>) {
        let roots = self.children_of(-1);
        let mut children = HashMap::new();
        for (i, c) in self.collections.iter().enumerate() {
            children.insert(c.id, self.children_of(i as i32));
        }
        (roots, children)
    }
    /// Rebuild the flat layout from a tree: roots first, then each parent's
    /// child block in parent order (breadth-first), fixing child_index/count
    /// and the active index (tracked by id).
    fn rebuild(&mut self, roots: Vec<u64>, children: &HashMap<u64, Vec<u64>>) {
        let active_id = if self.active_index >= 0 {
            self.collections.get(self.active_index as usize).map(|c| c.id)
        } else { None };
        let mut by_id: HashMap<u64, BoneCollection> =
            self.collections.drain(..).map(|c| (c.id, c)).collect();
        let mut order: Vec<u64> = roots.clone();
        let mut queue: Vec<u64> = roots.clone();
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
        // Any orphan not reached (should not happen) is appended as a root.
        let mut extra_roots = Vec::new();
        for &id in by_id.keys() {
            if !order.contains(&id) { extra_roots.push(id); }
        }
        self.root_count = roots.len() + extra_roots.len();
        order.splice(self.root_count - extra_roots.len()..self.root_count - extra_roots.len(),
                     extra_roots.iter().copied());
        // Recompute positions: roots first, child blocks follow in BFS order.
        // `order` above already is roots then BFS child blocks.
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
        fn walk(arm: &mut Armature, children: &HashMap<u64, Vec<u64>>, id: u64, ancestors_ok: bool) {
            let idx = arm.find_index(id) as usize;
            if ancestors_ok {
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
            arm.collections.iter().enumerate()
                .any(|(i, c)| i != index && c.name == name)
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

    /// Create a collection as root (`parent_index < 0`) or child; returns index.
    pub fn bonecoll_new(&mut self, name: &str, parent_index: i32) -> usize {
        let id = self.fresh_id();
        let mut bcoll = anim_bonecoll_new(id, name);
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
        if self.active_index >= 0 {
            let active = self.active_index;
            self.active_index_set(active);
        }
        self.find_index(id) as usize
    }

    /// Copy a collection subtree from `src` into this armature after the
    /// collection at `after_index` (as its sibling); returns new index.
    /// Bone membership is remapped by bone name when the bone exists here.
    pub fn bonecoll_insert_copy_after(
        &mut self, src: &Armature, src_index: usize, after_index: usize,
    ) -> usize {
        fn copy_subtree(
            dst: &mut Armature, src: &Armature, src_id: u64,
            children: &mut HashMap<u64, Vec<u64>>,
        ) -> u64 {
            let src_coll = src.collections[src.find_index(src_id) as usize].clone();
            let new_id = dst.fresh_id();
            let mut copy = src_coll;
            copy.id = new_id;
            copy.child_index = 0;
            copy.child_count = 0;
            copy.bones.retain(|b| dst.bones.iter().any(|bone| &bone.name == b));
            let member_bones = copy.bones.clone();
            dst.collections.push(copy);
            for bone_name in member_bones {
                if let Some(bone) = dst.bones.iter_mut().find(|b| b.name == bone_name) {
                    if !bone.collections.contains(&new_id) { bone.collections.push(new_id); }
                }
            }
            let src_children = src.children_of(src.find_index(src_id));
            let mut new_children = Vec::new();
            for kid in src_children {
                new_children.push(copy_subtree(dst, src, kid, children));
            }
            children.insert(new_id, new_children);
            new_id
        }
        let (mut roots, mut children) = self.tree();
        let src_id = src.collections[src_index].id;
        let new_root = copy_subtree(self, src, src_id, &mut children);
        let after_id = self.collections[after_index].id;
        let parent = self.find_parent_index(after_index);
        let siblings = if parent < 0 { &mut roots } else {
            children.get_mut(&self.collections[parent as usize].id).unwrap()
        };
        let pos = siblings.iter().position(|&id| id == after_id).unwrap();
        siblings.insert(pos + 1, new_root);
        self.rebuild(roots, &children);
        let index = self.find_index(new_root) as usize;
        self.ensure_name_unique(index);
        self.active_runtime_refresh();
        self.find_index(new_root) as usize
    }

    fn active_clear(&mut self) {
        self.active_index = -1;
        self.active_name.clear();
    }
    pub fn active_set(&mut self, id: Option<u64>) {
        match id {
            None => self.active_clear(),
            Some(id) => {
                let index = self.find_index(id);
                if index < 0 { self.active_clear(); } else { self.active_index_set(index); }
            }
        }
    }
    pub fn active_index_set(&mut self, index: i32) {
        if index < 0 || index as usize >= self.collections.len() {
            self.active_clear();
            return;
        }
        self.active_index = index;
        self.active_name = self.collections[index as usize].name.clone();
    }
    pub fn active_name_set(&mut self, name: &str) {
        let index = self.get_index_by_name(name);
        self.active_index_set(index);
    }
    pub fn active_runtime_refresh(&mut self) {
        if self.active_name.is_empty() {
            self.active_clear();
            return;
        }
        let name = self.active_name.clone();
        let index = self.get_index_by_name(&name);
        if index < 0 { self.active_clear(); } else { self.active_index = index; }
    }
    pub fn is_editable(&self, index: usize) -> bool {
        if self.is_linked && !self.is_override_library { return false; }
        if self.is_override_library && self.is_system_override { return false; }
        if self.is_override_library
            && self.collections[index].flags & BONE_COLLECTION_OVERRIDE_LIBRARY_LOCAL == 0 {
            return false;
        }
        true
    }

    /// Move within the same parent only.
    pub fn move_to_index(&mut self, from_index: usize, to_index: usize) -> bool {
        if from_index >= self.collections.len() || to_index >= self.collections.len()
            || from_index == to_index {
            return false;
        }
        let parent = self.find_parent_index(from_index);
        if !self.is_child_of(parent, to_index) { return false; }
        let (mut roots, mut children) = self.tree();
        let siblings = if parent < 0 { &mut roots } else {
            children.get_mut(&self.collections[parent as usize].id).unwrap()
        };
        let from_pos = self.child_number(parent, from_index) as usize;
        let to_pos = self.child_number(parent, to_index) as usize;
        let id = siblings.remove(from_pos);
        siblings.insert(to_pos, id);
        self.rebuild(roots, &children);
        true
    }

    pub fn move_before_after_index(
        &mut self, from_index: usize, to_index: usize, before_after: MoveLocation,
    ) -> i32 {
        let from_parent = self.find_parent_index(from_index);
        let to_parent = self.find_parent_index(to_index);
        if from_parent != to_parent {
            let mut to_child_num = self.child_number(to_parent, to_index);
            if before_after == MoveLocation::After { to_child_num += 1; }
            return self.move_to_parent(from_index, to_child_num, from_parent, to_parent);
        }
        let mut target = to_index as i32;
        match before_after {
            MoveLocation::Before if to_index > from_index => target -= 1,
            MoveLocation::After if to_index < from_index => target += 1,
            _ => {}
        }
        if target < 0 || !self.move_to_index(from_index, target as usize) {
            return -1;
        }
        target
    }

    pub fn bonecoll_move(&mut self, id: u64, step: i32) -> bool {
        let index = self.find_index(id);
        let to_index = index + step;
        if index < 0 || to_index < 0 || to_index as usize >= self.collections.len() {
            return false;
        }
        self.move_to_index(index as usize, to_index as usize);
        true
    }

    pub fn move_to_parent(
        &mut self, from_index: usize, to_child_num: i32,
        from_parent: i32, to_parent: i32,
    ) -> i32 {
        if from_parent == to_parent { return from_index as i32; }
        let id = self.collections[from_index].id;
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

    pub fn child_number_set(&mut self, id: u64, new_child_number: i32) -> i32 {
        let index = self.find_index(id);
        if index < 0 { return -1; }
        let parent = self.find_parent_index(index as usize);
        let sibling_count = self.children_of(parent).len() as i32;
        if new_child_number >= sibling_count { return -1; }
        let target_number = if new_child_number < 0 {
            sibling_count - 1
        } else { new_child_number };
        let (mut roots, mut children) = self.tree();
        let siblings = if parent < 0 { &mut roots } else {
            children.get_mut(&self.collections[parent as usize].id).unwrap()
        };
        siblings.retain(|&s| s != id);
        siblings.insert(target_number as usize, id);
        self.rebuild(roots, &children);
        self.find_index(id)
    }

    /// Rename (empty becomes the default name, then uniquified).
    /// Returns (old, new) so callers can fix animation paths.
    pub fn name_set(&mut self, index: usize, name: &str) -> (String, String) {
        let old = self.collections[index].name.clone();
        self.collections[index].name =
            if name.is_empty() { BONECOLL_DEFAULT_NAME.into() } else { name.into() };
        self.ensure_name_unique(index);
        if self.active_index == index as i32 {
            self.active_name = self.collections[index].name.clone();
        }
        (old, self.collections[index].name.clone())
    }

    pub fn remove_from_index(&mut self, index: usize) {
        let removed_id = self.collections[index].id;
        let was_solo = self.collections[index].is_solo();
        let parent = self.find_parent_index(index);
        let child_num = self.child_number(parent, index) as usize;
        let active_id = if self.active_index >= 0 {
            Some(self.collections[self.active_index as usize].id)
        } else { None };
        let (mut roots, mut children) = self.tree();
        let promoted = children.remove(&removed_id).unwrap_or_default();
        let siblings = if parent < 0 { &mut roots } else {
            children.get_mut(&self.collections[parent as usize].id).unwrap()
        };
        let pos = siblings.iter().position(|&s| s == removed_id).unwrap_or(child_num);
        siblings.splice(pos..=pos, promoted.iter().copied());
        // Active fallback when the active collection itself is removed:
        // next sibling, else previous sibling, else parent.
        let fallback = if active_id == Some(removed_id) {
            siblings.get(pos).copied()
                .or_else(|| if pos > 0 { siblings.get(pos - 1).copied() } else { None })
                .or_else(|| if parent >= 0 {
                    Some(self.collections[parent as usize].id)
                } else { None })
        } else { active_id };
        self.unassign_and_free(removed_id);
        self.rebuild(roots, &children);
        match fallback {
            Some(id) => self.active_set(Some(id)),
            None => self.active_clear(),
        }
        if was_solo { self.refresh_solo_active(); }
    }
    pub fn remove(&mut self, id: u64) {
        let index = self.find_index(id);
        if index >= 0 { self.remove_from_index(index as usize); }
    }

    pub fn show(&mut self, index: usize) {
        self.collections[index].flags |= BONE_COLLECTION_VISIBLE;
        self.refresh_ancestors_visible();
    }
    pub fn hide(&mut self, index: usize) {
        self.collections[index].flags &= !BONE_COLLECTION_VISIBLE;
        self.refresh_ancestors_visible();
    }
    pub fn is_visible_set(&mut self, index: usize, visible: bool) {
        if visible { self.show(index); } else { self.hide(index); }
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
    pub fn is_expanded_set(&mut self, index: usize, expanded: bool) {
        if expanded {
            self.collections[index].flags |= BONE_COLLECTION_EXPANDED;
        } else {
            self.collections[index].flags &= !BONE_COLLECTION_EXPANDED;
        }
    }
    pub fn show_all(&mut self) {
        for i in 0..self.collections.len() { self.show(i); }
    }
    pub fn hide_all(&mut self) {
        for i in 0..self.collections.len() { self.hide(i); }
    }

    // ---- Bone membership ----
    pub fn assign(&mut self, collection_id: u64, bone_name: &str) -> bool {
        let index = self.find_index(collection_id);
        if index < 0 || !self.bones.iter().any(|b| b.name == bone_name) { return false; }
        if self.collections[index as usize].bones.iter().any(|b| b == bone_name) {
            return false;
        }
        self.collections[index as usize].bones.push(bone_name.into());
        let bone = self.bones.iter_mut().find(|b| b.name == bone_name).unwrap();
        if !bone.collections.contains(&collection_id) {
            bone.collections.push(collection_id);
        }
        true
    }
    pub fn assign_editbone(&mut self, collection_id: u64, ebone_name: &str) -> bool {
        let index = self.find_index(collection_id);
        if index < 0 || !self.edit_bones.iter().any(|b| b.name == ebone_name) {
            return false;
        }
        if self.collections[index as usize].bones.iter().any(|b| b == ebone_name) {
            return false;
        }
        self.collections[index as usize].bones.push(ebone_name.into());
        let ebone = self.edit_bones.iter_mut().find(|b| b.name == ebone_name).unwrap();
        if !ebone.collections.contains(&collection_id) {
            ebone.collections.push(collection_id);
        }
        true
    }
    pub fn assign_from_other_editbone(&mut self, dst: &str, src: &str) {
        let ids = self.edit_bones.iter().find(|b| b.name == src)
            .map(|b| b.collections.clone()).unwrap_or_default();
        for id in ids { self.assign_editbone(id, dst); }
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
    pub fn unassign_editbone(&mut self, collection_id: u64, ebone_name: &str) -> bool {
        let index = self.find_index(collection_id);
        if index < 0 { return false; }
        let before = self.collections[index as usize].bones.len();
        self.collections[index as usize].bones.retain(|b| b != ebone_name);
        if let Some(ebone) = self.edit_bones.iter_mut().find(|b| b.name == ebone_name) {
            ebone.collections.retain(|&c| c != collection_id);
        }
        self.collections[index as usize].bones.len() != before
    }
    pub fn unassign_all(&mut self, bone_name: &str) {
        let ids = self.bones.iter().find(|b| b.name == bone_name)
            .map(|b| b.collections.clone()).unwrap_or_default();
        for id in ids { self.unassign(id, bone_name); }
    }
    pub fn unassign_all_editbone(&mut self, ebone_name: &str) {
        let ids = self.edit_bones.iter().find(|b| b.name == ebone_name)
            .map(|b| b.collections.clone()).unwrap_or_default();
        for id in ids { self.unassign_editbone(id, ebone_name); }
    }
    pub fn assign_and_move(&mut self, collection_id: u64, bone_name: &str) -> bool {
        self.unassign_all(bone_name);
        self.assign(collection_id, bone_name)
    }
    pub fn assign_and_move_editbone(&mut self, collection_id: u64, ebone_name: &str) -> bool {
        self.unassign_all_editbone(ebone_name);
        self.assign_editbone(collection_id, ebone_name)
    }
    /// Rebuild collection membership lists from bone reverse references.
    pub fn reconstruct(&mut self) {
        for c in &mut self.collections { c.bones.clear(); }
        let memberships: Vec<(String, Vec<u64>)> =
            self.bones.iter().map(|b| (b.name.clone(), b.collections.clone())).collect();
        for (bone_name, ids) in memberships {
            for id in ids {
                let index = self.find_index(id);
                if index >= 0 {
                    self.collections[index as usize].bones.push(bone_name.clone());
                }
            }
        }
    }
    fn any_collection_visible(&self, ids: &[u64]) -> bool {
        if ids.is_empty() { return true; }
        ids.iter().any(|&id| {
            let index = self.find_index(id);
            index >= 0 && self.is_visible_effectively(index as usize)
        })
    }
    pub fn bone_in_visible_collection(&self, bone_name: &str) -> bool {
        match self.bones.iter().find(|b| b.name == bone_name) {
            Some(bone) => self.any_collection_visible(&bone.collections),
            None => true,
        }
    }
    pub fn is_visible_editbone(&self, ebone_name: &str) -> bool {
        match self.edit_bones.iter().find(|b| b.name == ebone_name) {
            Some(ebone) => self.any_collection_visible(&ebone.collections),
            None => true,
        }
    }
    pub fn assign_active(&mut self, ebone_name: &str) {
        if self.active_index >= 0 {
            let id = self.collections[self.active_index as usize].id;
            self.assign_editbone(id, ebone_name);
        }
    }
    pub fn contains_active_bone(&self, collection_id: u64) -> bool {
        if let Some(name) = &self.act_edbone {
            if let Some(ebone) = self.edit_bones.iter().find(|b| &b.name == name) {
                return ebone.collections.contains(&collection_id);
            }
        }
        if let Some(name) = &self.act_bone {
            if let Some(bone) = self.bones.iter().find(|b| &b.name == name) {
                return bone.collections.contains(&collection_id);
            }
        }
        false
    }
    fn show_from_ids(&mut self, ids: Vec<u64>) {
        for id in ids {
            let index = self.find_index(id);
            if index >= 0 { self.show(index as usize); }
        }
    }
    pub fn show_from_bone(&mut self, bone_name: &str) {
        let ids = self.bones.iter().find(|b| b.name == bone_name)
            .map(|b| b.collections.clone()).unwrap_or_default();
        self.show_from_ids(ids);
    }
    pub fn show_from_ebone(&mut self, ebone_name: &str) {
        let ids = self.edit_bones.iter().find(|b| b.name == ebone_name)
            .map(|b| b.collections.clone()).unwrap_or_default();
        self.show_from_ids(ids);
    }
    /// Pose channel identified by its bone name.
    pub fn show_from_pchan(&mut self, bone_name: &str) {
        self.show_from_bone(bone_name);
    }

    // ---- Runtime ----
    pub fn runtime_free(&mut self) {
        for bone in &mut self.bones { bone.collections.clear(); }
    }
    pub fn runtime_refresh(&mut self) {
        self.runtime_free();
        self.active_runtime_refresh();
        self.refresh_ancestors_visible();
        let memberships: Vec<(u64, Vec<String>)> =
            self.collections.iter().map(|c| (c.id, c.bones.clone())).collect();
        for (id, bone_names) in memberships {
            for name in bone_names {
                if let Some(bone) = self.bones.iter_mut().find(|b| b.name == name) {
                    bone.collections.push(id);
                }
            }
        }
    }

    // ---- Internal helpers (bone_collections_internal.hh) ----
    /// Rotate the block `[start, start+count)` by `direction` (+1/-1),
    /// wrapping the neighbouring element to the other side, and fix
    /// `child_index` references into the block plus the active index.
    pub fn bonecolls_rotate_block(&mut self, start_index: usize, count: usize, direction: i32) {
        debug_assert!(direction == 1 || direction == -1);
        if count == 0 { return; }
        let (move_from, move_to) = if direction > 0 {
            (start_index + count, start_index)
        } else {
            (start_index - 1, start_index + count - 1)
        };
        let element = self.collections.remove(move_from);
        self.collections.insert(move_to, element);
        for c in &mut self.collections {
            if c.child_index == 0 && c.child_count == 0 { continue; }
            if start_index as i32 <= c.child_index
                && c.child_index < (start_index + count) as i32 {
                c.child_index += direction;
            }
        }
        if self.active_index == move_from as i32 {
            self.active_index = move_to as i32;
        } else if start_index as i32 <= self.active_index
            && self.active_index < (start_index + count) as i32 {
            self.active_index += direction;
        }
    }
    pub fn bonecolls_move_to_index(&mut self, from_index: usize, to_index: usize) {
        if from_index == to_index { return; }
        if from_index < to_index {
            self.bonecolls_rotate_block(from_index + 1, to_index - from_index, -1);
        } else {
            self.bonecolls_rotate_block(to_index, from_index - to_index, 1);
        }
    }
    /// Search only at `index`, `index-1`, `index+1` (in that order upstream
    /// checks index, index-1, index+1).
    pub fn bonecolls_find_index_near(&self, id: u64, index: usize) -> i32 {
        if self.collections.get(index).map(|c| c.id) == Some(id) {
            return index as i32;
        }
        if index > 0 && self.collections[index - 1].id == id {
            return index as i32 - 1;
        }
        if index + 1 < self.collections.len() && self.collections[index + 1].id == id {
            return index as i32 + 1;
        }
        -1
    }
    pub fn bonecolls_debug_list(&self) -> String {
        let mut out = format!("Bone collections of armature \"{}\":\n", self.name);
        out += &format!("    - root count: {}\n", self.root_count);
        for (i, c) in self.collections.iter().enumerate() {
            out += &format!("    - colls[{i}] = {:>24} ", c.name);
            if c.child_index == 0 && c.child_count == 0 {
                out += "(leaf)\n";
            } else {
                out += &format!("(child index: {}, count: {})\n", c.child_index, c.child_count);
            }
        }
        out
    }
    pub fn unassign_and_free(&mut self, collection_id: u64) {
        let index = self.find_index(collection_id);
        if index < 0 { return; }
        let members = self.collections[index as usize].bones.clone();
        for name in &members {
            self.unassign(collection_id, name);
            self.unassign_editbone(collection_id, name);
        }
        let index = self.find_index(collection_id) as usize;
        let removed = self.collections.remove(index);
        anim_bonecoll_free(removed);
    }
}

/// Copy collections without bone membership; returns copies plus an
/// old-id -> new-id map (upstream pointer map).
pub fn anim_bonecoll_array_copy_no_membership(
    src: &[BoneCollection],
) -> (Vec<BoneCollection>, HashMap<u64, u64>) {
    let mut map = HashMap::new();
    let copies = src.iter().map(|c| {
        let mut copy = c.clone();
        copy.bones.clear();
        map.insert(c.id, copy.id);
        copy
    }).collect();
    (copies, map)
}

/// Free a copied array (drops it and zeroes the count).
pub fn anim_bonecoll_array_free(array: &mut Vec<BoneCollection>) {
    array.clear();
}

/// Preserve expanded flags by matching name (index first, then by name).
pub fn bonecolls_copy_expanded_flag(
    dest: &mut [BoneCollection], source: &[BoneCollection],
) {
    for (i, new) in dest.iter_mut().enumerate() {
        let old = source.get(i).filter(|c| c.name == new.name)
            .or_else(|| source.iter().find(|c| c.name == new.name));
        if let Some(old) = old {
            if old.is_expanded() {
                new.flags |= BONE_COLLECTION_EXPANDED;
            } else {
                new.flags &= !BONE_COLLECTION_EXPANDED;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hierarchy() -> Armature {
        let mut arm = Armature::new("Armature");
        arm.bonecoll_new("RootA", -1);
        arm.bonecoll_new("RootB", -1);
        let a = arm.get_index_by_name("RootA");
        arm.bonecoll_new("ChildA1", a);
        let a = arm.get_index_by_name("RootA");
        arm.bonecoll_new("ChildA2", a);
        arm
    }

    #[test]
    fn new_free_and_default_name() {
        let coll = anim_bonecoll_new(1, "");
        assert_eq!(coll.name, "Bones");
        assert_eq!(coll.flags, DEFAULT_FLAGS);
        anim_bonecoll_free(coll);
    }

    #[test]
    fn hierarchy_layout_and_parents() {
        let arm = hierarchy();
        assert_eq!(arm.root_count, 2);
        assert_eq!(&arm.names()[..2], ["RootA", "RootB"]);
        let child = arm.get_index_by_name("ChildA1") as usize;
        assert_eq!(arm.find_parent_index(child), arm.get_index_by_name("RootA"));
        assert!(arm.is_root(0));
        assert!(arm.is_descendant_of(arm.get_index_by_name("RootA") as usize, child));
    }

    #[test]
    fn unique_names_and_rename() {
        let mut arm = Armature::new("A");
        arm.bonecoll_new("Bones", -1);
        arm.bonecoll_new("Bones", -1);
        assert_eq!(arm.names(), ["Bones", "Bones.001"]);
        // Empty rename resets to the default "Bones" (upstream name_set);
        // uniquifying then finds ".001" free again, since this collection
        // just vacated it, so the name is unchanged -- not "Bones.002".
        let (old, new) = arm.name_set(1, "");
        assert_eq!(old, "Bones.001");
        assert_eq!(new, "Bones.001");
        // Renaming onto an existing suffixed name increments its suffix
        // (BLI_uniquename_cb splits ".NNN" instead of appending another).
        let (_, new) = arm.name_set(0, "Bones.001");
        assert_eq!(new, "Bones.002");
        assert_eq!(arm.names(), ["Bones.002", "Bones.001"]);
    }

    #[test]
    fn visibility_solo_and_ancestors() {
        let mut arm = hierarchy();
        let a = arm.get_index_by_name("RootA") as usize;
        let child = arm.get_index_by_name("ChildA1") as usize;
        assert!(arm.is_visible_effectively(child));
        arm.hide(a);
        assert!(!arm.is_visible_effectively(child));
        arm.show(a);
        arm.solo_set(child, true);
        assert!(arm.solo_active);
        assert!(arm.is_visible_effectively(child));
        assert!(!arm.is_visible_effectively(a));
        arm.solo_set(child, false);
        assert!(!arm.solo_active);
    }

    #[test]
    fn assign_unassign_bones() {
        let mut arm = hierarchy();
        arm.bones.push(Bone { name: "Bone".into(), collections: vec![] });
        let id = arm.get_by_name("ChildA1").unwrap().id;
        assert!(arm.assign(id, "Bone"));
        assert!(!arm.assign(id, "Bone"));
        assert!(arm.bone_in_visible_collection("Bone"));
        assert!(arm.unassign(id, "Bone"));
        assert!(arm.bones[0].collections.is_empty());
    }

    #[test]
    fn remove_promotes_children() {
        let mut arm = hierarchy();
        let a = arm.get_index_by_name("RootA") as usize;
        arm.remove_from_index(a);
        assert!(arm.get_by_name("RootA").is_none());
        assert_eq!(arm.find_parent_index(arm.get_index_by_name("ChildA1") as usize), -1);
        assert_eq!(arm.root_count, 3);
    }

    #[test]
    fn move_siblings_and_reparent() {
        let mut arm = hierarchy();
        let b = arm.get_index_by_name("RootB") as usize;
        assert!(arm.move_to_index(b, 0));
        assert_eq!(arm.names()[0], "RootB");
        // Cross-parent move_to_index is rejected.
        let child = arm.get_index_by_name("ChildA1") as usize;
        assert!(!arm.move_to_index(child, 0));
        let from_parent = arm.find_parent_index(child);
        let new_index = arm.move_to_parent(child, -1, from_parent, -1);
        assert!(new_index >= 0);
        assert!(arm.is_root(new_index as usize));
    }

    #[test]
    fn rotate_block() {
        let mut arm = Armature::new("A");
        for name in ["A", "B", "C", "D"] { arm.bonecoll_new(name, -1); }
        arm.bonecolls_rotate_block(1, 2, 1);
        assert_eq!(arm.names(), ["A", "D", "B", "C"]);
        // Upstream rotate_block moves the block [start, start+count) by one
        // and wraps the neighbouring element to its other side; it is not
        // its own inverse at the same start (that would move [D, B] left
        // and wrap A to index 2, giving ["D", "B", "A", "C"]). The block
        // now sits at [2, 4), so rotating that back by -1 inverts it.
        arm.bonecolls_rotate_block(2, 2, -1);
        assert_eq!(arm.names(), ["A", "B", "C", "D"]);
    }

    #[test]
    fn active_tracking() {
        let mut arm = hierarchy();
        arm.active_name_set("ChildA2");
        assert_eq!(arm.active_name, "ChildA2");
        arm.active_index_set(99);
        assert_eq!(arm.active_index, -1);
        arm.active_name_set("RootB");
        let b = arm.get_index_by_name("RootB") as usize;
        arm.remove_from_index(b);
        // Next/previous sibling or parent; RootA remains a root sibling.
        assert_eq!(arm.active_name, "RootA");
    }
}
