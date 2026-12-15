// Rust mirror of `source/blender/editors/object/object_shapekey.cc`:
// shape-key operator definitions and list/blend logic over stand-in
// key-block types.

pub const ORIGINAL_PATH: &str = "source/blender/editors/object/object_shapekey.cc";
pub const ORIGINAL_LINES: u32 = 1131;
pub const STATUS: &str =
    "written-partial: DNA Key/KeyBlock, mesh/curve/lattice data, topology mirror mapping, depsgraph and reports replaced by stand-ins";

#[derive(Clone, Copy, Debug)]
pub struct PropDef {
    pub name: &'static str,
    pub label: &'static str,
    pub kind: &'static str,
    pub default: &'static str,
}
#[derive(Clone, Copy, Debug)]
pub struct OperatorDef {
    pub name: &'static str,
    pub idname: &'static str,
    pub description: &'static str,
    pub poll: &'static str,
    pub flags: &'static [&'static str],
    pub props: &'static [PropDef],
}
const REG_UNDO: &[&str] = &["OPTYPE_REGISTER", "OPTYPE_UNDO"];
const fn bool_prop(name: &'static str, label: &'static str, default: &'static str) -> PropDef {
    PropDef { name, label, kind: "bool", default }
}
pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef { name: "Add Shape Key", idname: "OBJECT_OT_shape_key_add", description: "Add shape key to the object", poll: "shape_key_mode_poll", flags: REG_UNDO,
        props: &[bool_prop("from_mix", "From Mix", "true")] },
    OperatorDef { name: "Duplicate Shape Key", idname: "OBJECT_OT_shape_key_copy", description: "Duplicate the active shape key", poll: "shape_key_mode_exists_poll", flags: REG_UNDO, props: &[] },
    OperatorDef { name: "Remove Shape Key", idname: "OBJECT_OT_shape_key_remove", description: "Remove selected shape keys from the object", poll: "shape_key_exists_poll", flags: REG_UNDO,
        props: &[bool_prop("all", "All", "false"), bool_prop("apply_mix", "Apply Mix", "false")] },
    OperatorDef { name: "Clear Shape Keys", idname: "OBJECT_OT_shape_key_clear", description: "Reset the weights of all shape keys to 0 or to the closest value respecting the limits", poll: "shape_key_exists_poll", flags: REG_UNDO, props: &[] },
    OperatorDef { name: "Re-Time Shape Keys", idname: "OBJECT_OT_shape_key_retime", description: "Resets the timing for absolute shape keys", poll: "shape_key_exists_poll", flags: REG_UNDO, props: &[] },
    OperatorDef { name: "Mirror Shape Key", idname: "OBJECT_OT_shape_key_mirror", description: "Mirror the active shape key along the local X axis", poll: "shape_key_mode_exists_poll", flags: REG_UNDO,
        props: &[bool_prop("use_topology", "Topology Mirror", "false")] },
    OperatorDef { name: "Move Shape Key", idname: "OBJECT_OT_shape_key_move", description: "Move selected shape keys up/down in the list", poll: "shape_key_move_poll", flags: REG_UNDO,
        props: &[PropDef { name: "type", label: "Type", kind: "enum:TOP,UP,DOWN,BOTTOM", default: "UP" }] },
    OperatorDef { name: "Change the Lock On Shape Keys", idname: "OBJECT_OT_shape_key_lock", description: "Change the lock state of all shape keys of active object", poll: "shape_key_exists_poll", flags: REG_UNDO,
        props: &[PropDef { name: "action", label: "Action", kind: "enum:LOCK,UNLOCK", default: "LOCK" }] },
    OperatorDef { name: "Make Shape Key the Basis Key", idname: "OBJECT_OT_shape_key_make_basis", description: "Make the active shape key the new basis key, effectively applying it to the mesh", poll: "shape_key_make_basis_poll", flags: REG_UNDO, props: &[] },
    OperatorDef { name: "Apply to Basis Key", idname: "OBJECT_OT_shape_key_apply_to_basis", description: "Apply deformations of selected shape keys to the basis key, removing them", poll: "shape_key_apply_to_basis_poll", flags: REG_UNDO, props: &[] },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyBlockMove {
    Top,
    Up,
    Down,
    Bottom,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShapeKeyLockAction {
    Lock,
    Unlock,
}

#[derive(Clone, Debug, PartialEq)]
pub struct KeyBlock {
    pub name: String,
    pub value: f32,
    pub slider_min: f32,
    pub slider_max: f32,
    pub locked: bool,
    pub selected: bool,
    pub mute: bool,
    /// Index of the relative key (0 = Basis), for relative shape keys.
    pub relative_key: usize,
    /// Absolute-key timing position (`pos`).
    pub pos: f32,
    pub data: Vec<[f32; 3]>,
}
impl KeyBlock {
    pub fn new(name: &str, data: Vec<[f32; 3]>) -> Self {
        Self {
            name: name.into(), value: 0.0, slider_min: 0.0, slider_max: 1.0,
            locked: false, selected: false, mute: false, relative_key: 0,
            pos: 0.0, data,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShapeKeys {
    pub blocks: Vec<KeyBlock>,
    pub active: Option<usize>,
    /// Relative (true) vs absolute (false) key interpolation.
    pub use_relative: bool,
}

fn unique_name(base: &str, blocks: &[KeyBlock]) -> String {
    if !blocks.iter().any(|b| b.name == base) {
        return base.to_string();
    }
    for i in 1..1000 {
        let candidate = format!("{base}.{i:03}");
        if !blocks.iter().any(|b| b.name == candidate) {
            return candidate;
        }
    }
    format!("{base}.999")
}

impl ShapeKeys {
    pub fn is_any_locked(&self) -> bool {
        self.blocks.iter().any(|b| b.locked)
    }
    pub fn active_locked(&self) -> bool {
        self.active.and_then(|i| self.blocks.get(i)).is_some_and(|b| b.locked)
    }
    pub fn is_selected(&self, index: usize) -> bool {
        self.blocks.get(index).is_some_and(|b| b.selected)
    }
    /// Polls, as booleans over the stand-in state.
    pub fn poll_exists(&self) -> bool {
        !self.blocks.is_empty()
    }
    pub fn poll_move(&self) -> bool {
        self.blocks.len() > 1 && self.active.is_some()
    }

    /// Blended positions: basis + sum of (key - relative) * clamped value
    /// for unmuted relative keys.
    pub fn evaluated(&self) -> Vec<[f32; 3]> {
        let Some(basis) = self.blocks.first() else { return Vec::new() };
        let mut out = basis.data.clone();
        for block in self.blocks.iter().skip(1) {
            if block.mute {
                continue;
            }
            let rel = self.blocks.get(block.relative_key).unwrap_or(basis);
            let v = block.value.clamp(block.slider_min, block.slider_max);
            if v == 0.0 {
                continue;
            }
            for (i, p) in out.iter_mut().enumerate() {
                if let (Some(k), Some(r)) = (block.data.get(i), rel.data.get(i)) {
                    for axis in 0..3 {
                        p[axis] += (k[axis] - r[axis]) * v;
                    }
                }
            }
        }
        out
    }

    /// `object_shape_key_add`: first key becomes Basis; later keys start
    /// from the basis, or from the current mix when `from_mix`.
    pub fn add(&mut self, from_mix: bool) -> Option<usize> {
        if self.blocks.is_empty() {
            // Caller supplies geometry via `add_with_data`; bare add has
            // no vertices to snapshot.
            return None;
        }
        let data = if from_mix { self.evaluated() } else { self.blocks[0].data.clone() };
        let name = unique_name("Key", &self.blocks);
        let mut block = KeyBlock::new(&name, data);
        block.pos = self.blocks.len() as f32;
        self.blocks.push(block);
        self.active = Some(self.blocks.len() - 1);
        self.active
    }
    pub fn add_with_data(&mut self, data: Vec<[f32; 3]>) -> usize {
        let name = if self.blocks.is_empty() {
            "Basis".to_string()
        } else {
            unique_name("Key", &self.blocks)
        };
        let mut block = KeyBlock::new(&name, data);
        block.pos = self.blocks.len() as f32;
        self.blocks.push(block);
        self.active = Some(self.blocks.len() - 1);
        self.blocks.len() - 1
    }

    /// `shape_key_copy_exec`: duplicate the active block after itself.
    pub fn copy_active(&mut self) -> bool {
        let Some(idx) = self.active.filter(|&i| i < self.blocks.len()) else { return false };
        if self.blocks[idx].locked {
            return false;
        }
        let mut dup = self.blocks[idx].clone();
        dup.name = unique_name(&dup.name.clone(), &self.blocks);
        self.blocks.insert(idx + 1, dup);
        self.active = Some(idx + 1);
        true
    }

    /// `shape_key_remove_exec`: remove all, selected, or the active key.
    /// Locked keys block removal (report upstream). `apply_mix` bakes the
    /// evaluated result into the basis before removing everything.
    pub fn remove(&mut self, all: bool, apply_mix: bool) -> Result<usize, &'static str> {
        if self.blocks.is_empty() {
            return Ok(0);
        }
        if all {
            if self.is_any_locked() {
                return Err("Cannot remove shape keys, some are locked");
            }
            let count = self.blocks.len();
            if apply_mix {
                let mix = self.evaluated();
                self.blocks.truncate(1);
                self.blocks[0].data = mix;
                self.active = Some(0);
                return Ok(count - 1);
            }
            self.blocks.clear();
            self.active = None;
            return Ok(count);
        }
        let selected: Vec<usize> = self
            .blocks
            .iter()
            .enumerate()
            .filter(|(_, b)| b.selected)
            .map(|(i, _)| i)
            .collect();
        let targets = if selected.is_empty() {
            self.active.into_iter().collect::<Vec<_>>()
        } else {
            selected
        };
        if targets.iter().any(|&i| self.blocks[i].locked) {
            return Err("Cannot remove shape key, it is locked");
        }
        // Removing the basis while others remain promotes the next key:
        // its data becomes the new basis.
        let removed = targets.len();
        let mut kept: Vec<KeyBlock> = Vec::new();
        for (i, block) in self.blocks.drain(..).enumerate() {
            if !targets.contains(&i) {
                kept.push(block);
            }
        }
        self.blocks = kept;
        let blocks_len = self.blocks.len();
        for block in &mut self.blocks {
            if block.relative_key >= blocks_len {
                block.relative_key = 0;
            }
        }
        self.active = if self.blocks.is_empty() {
            None
        } else {
            Some(self.active.unwrap_or(0).min(self.blocks.len() - 1))
        };
        Ok(removed)
    }

    /// `shape_key_clear_exec`: values to 0, clamped into slider range.
    pub fn clear(&mut self) -> bool {
        if self.is_any_locked() {
            return false;
        }
        for block in &mut self.blocks {
            block.value = 0.0_f32.clamp(block.slider_min, block.slider_max);
        }
        true
    }

    /// `shape_key_retime_exec`: absolute keys get sequential positions.
    pub fn retime(&mut self) -> bool {
        if self.use_relative || self.blocks.is_empty() {
            return false;
        }
        for (i, block) in self.blocks.iter_mut().enumerate() {
            block.pos = i as f32;
        }
        true
    }

    /// `shape_key_mirror`: mirror active key data across local X. With
    /// `mirror_map` (topology mirror), vertex i takes mirrored data of
    /// `mirror_map[i]`; without it, each vertex mirrors in place.
    pub fn mirror_active(&mut self, mirror_map: Option<&[usize]>) -> bool {
        let Some(idx) = self.active.filter(|&i| i < self.blocks.len()) else { return false };
        if self.blocks[idx].locked || idx == 0 {
            return false;
        }
        let src = self.blocks[idx].data.clone();
        let basis = self.blocks[0].data.clone();
        for (i, p) in self.blocks[idx].data.iter_mut().enumerate() {
            let from = mirror_map.and_then(|m| m.get(i).copied()).unwrap_or(i);
            if let (Some(s), Some(b), Some(bf)) = (src.get(from), basis.get(i), basis.get(from)) {
                // Offset from the mirrored basis vertex, X flipped.
                p[0] = b[0] - (s[0] - bf[0]);
                p[1] = b[1] + (s[1] - bf[1]);
                p[2] = b[2] + (s[2] - bf[2]);
            }
        }
        true
    }

    /// `shape_key_move_exec`: move selected (or active) blocks, basis
    /// stays first.
    pub fn move_blocks(&mut self, direction: KeyBlockMove) -> bool {
        if self.blocks.len() < 2 {
            return false;
        }
        let mut indices: Vec<usize> = self
            .blocks
            .iter()
            .enumerate()
            .filter(|(i, b)| *i > 0 && b.selected)
            .map(|(i, _)| i)
            .collect();
        if indices.is_empty() {
            match self.active {
                Some(i) if i > 0 => indices.push(i),
                _ => return false,
            }
        }
        let active_name = self.active.and_then(|i| self.blocks.get(i)).map(|b| b.name.clone());
        match direction {
            KeyBlockMove::Up => {
                for &i in &indices {
                    if i > 1 && !indices.contains(&(i - 1)) {
                        self.blocks.swap(i, i - 1);
                    }
                }
            }
            KeyBlockMove::Down => {
                for &i in indices.iter().rev() {
                    if i + 1 < self.blocks.len() && !indices.contains(&(i + 1)) {
                        self.blocks.swap(i, i + 1);
                    }
                }
            }
            KeyBlockMove::Top | KeyBlockMove::Bottom => {
                let mut moving: Vec<KeyBlock> = Vec::new();
                let mut rest: Vec<KeyBlock> = Vec::new();
                for (i, block) in self.blocks.drain(..).enumerate() {
                    if indices.contains(&i) {
                        moving.push(block);
                    } else {
                        rest.push(block);
                    }
                }
                if direction == KeyBlockMove::Top {
                    // Basis (rest[0]) stays first.
                    let basis = rest.remove(0);
                    self.blocks = std::iter::once(basis).chain(moving).chain(rest).collect();
                } else {
                    self.blocks = rest.into_iter().chain(moving).collect();
                }
            }
        }
        if let Some(name) = active_name {
            self.active = self.blocks.iter().position(|b| b.name == name);
        }
        true
    }

    pub fn lock_action(&mut self, action: ShapeKeyLockAction) {
        for block in &mut self.blocks {
            block.locked = action == ShapeKeyLockAction::Lock;
        }
    }

    /// `shape_key_make_basis_exec`: active key data becomes the basis;
    /// every other key is offset by the same delta so the evaluated
    /// result is unchanged. The old basis becomes a regular key.
    pub fn make_basis(&mut self) -> bool {
        let Some(idx) = self.active.filter(|&i| i > 0 && i < self.blocks.len()) else {
            return false;
        };
        if self.is_any_locked() {
            return false;
        }
        let old_basis = self.blocks[0].data.clone();
        let new_basis = self.blocks[idx].data.clone();
        for (bi, block) in self.blocks.iter_mut().enumerate() {
            if bi == idx {
                continue;
            }
            for (i, p) in block.data.iter_mut().enumerate() {
                if let (Some(nb), Some(ob)) = (new_basis.get(i), old_basis.get(i)) {
                    for axis in 0..3 {
                        p[axis] += nb[axis] - ob[axis];
                    }
                }
            }
        }
        self.blocks.swap(0, idx);
        self.blocks[0].value = 0.0;
        self.active = Some(0);
        true
    }

    /// `shape_key_apply_to_basis_exec`: bake selected keys (at their
    /// values) into the basis and remove them; remaining keys keep their
    /// offsets relative to the new basis.
    pub fn apply_to_basis(&mut self) -> Result<usize, &'static str> {
        if self.blocks.len() < 2 {
            return Ok(0);
        }
        let selected: Vec<usize> = self
            .blocks
            .iter()
            .enumerate()
            .filter(|(i, b)| *i > 0 && b.selected)
            .map(|(i, _)| i)
            .collect();
        let targets = if selected.is_empty() {
            match self.active {
                Some(i) if i > 0 => vec![i],
                _ => return Ok(0),
            }
        } else {
            selected
        };
        if targets.iter().any(|&i| self.blocks[i].locked) || self.blocks[0].locked {
            return Err("Cannot apply shape key to basis, it is locked");
        }
        // Delta baked into the basis.
        let basis = self.blocks[0].data.clone();
        let mut delta = vec![[0.0f32; 3]; basis.len()];
        for &i in &targets {
            let block = &self.blocks[i];
            let rel = &self.blocks[block.relative_key.min(self.blocks.len() - 1)];
            let v = block.value.clamp(block.slider_min, block.slider_max);
            for (j, d) in delta.iter_mut().enumerate() {
                if let (Some(k), Some(r)) = (block.data.get(j), rel.data.get(j)) {
                    for axis in 0..3 {
                        d[axis] += (k[axis] - r[axis]) * v;
                    }
                }
            }
        }
        for (bi, block) in self.blocks.iter_mut().enumerate() {
            for (j, p) in block.data.iter_mut().enumerate() {
                if let Some(d) = delta.get(j) {
                    for axis in 0..3 {
                        // Basis absorbs delta; other keys shift with it so
                        // their offset from the basis is preserved.
                        p[axis] += d[axis];
                    }
                }
            }
            let _ = bi;
        }
        let removed = targets.len();
        let mut kept = Vec::new();
        for (i, block) in self.blocks.drain(..).enumerate() {
            if !targets.contains(&i) {
                kept.push(block);
            }
        }
        self.blocks = kept;
        self.active = Some(0);
        Ok(removed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn keys() -> ShapeKeys {
        let mut k = ShapeKeys { use_relative: true, ..Default::default() };
        k.add_with_data(vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]]);
        k.add_with_data(vec![[0.0, 1.0, 0.0], [1.0, 1.0, 0.0]]);
        k
    }
    #[test]
    fn add_from_mix_and_clear() {
        let mut k = keys();
        k.blocks[1].value = 0.5;
        assert_eq!(k.evaluated()[0], [0.0, 0.5, 0.0]);
        k.add(true);
        assert_eq!(k.blocks[2].data[0], [0.0, 0.5, 0.0]);
        k.blocks[1].slider_min = 0.25;
        assert!(k.clear());
        assert_eq!(k.blocks[1].value, 0.25);
    }
    #[test]
    fn move_and_lock() {
        let mut k = keys();
        k.add(false);
        k.active = Some(2);
        assert!(k.move_blocks(KeyBlockMove::Up));
        assert_eq!(k.active, Some(1));
        assert!(k.move_blocks(KeyBlockMove::Bottom));
        assert_eq!(k.active, Some(2));
        k.lock_action(ShapeKeyLockAction::Lock);
        assert!(k.is_any_locked());
        assert_eq!(k.remove(true, false), Err("Cannot remove shape keys, some are locked"));
    }
    #[test]
    fn make_basis_preserves_evaluation() {
        let mut k = keys();
        k.blocks[1].value = 1.0;
        let before = k.evaluated();
        k.active = Some(1);
        assert!(k.make_basis());
        // Old basis is now a key at value 1 relative to new basis would
        // double-apply; with values as stored the basis itself is `before`.
        assert_eq!(k.blocks[0].data, before);
    }
    #[test]
    fn apply_to_basis_bakes_and_removes() {
        let mut k = keys();
        k.blocks[1].value = 1.0;
        k.blocks[1].selected = true;
        assert_eq!(k.apply_to_basis(), Ok(1));
        assert_eq!(k.blocks.len(), 1);
        assert_eq!(k.blocks[0].data[0], [0.0, 1.0, 0.0]);
    }
    #[test]
    fn mirror_flips_x_offset() {
        let mut k = ShapeKeys { use_relative: true, ..Default::default() };
        k.add_with_data(vec![[1.0, 0.0, 0.0]]);
        k.add_with_data(vec![[1.5, 0.25, 0.0]]);
        assert!(k.mirror_active(None));
        assert_eq!(k.blocks[1].data[0], [0.5, 0.25, 0.0]);
    }
}
