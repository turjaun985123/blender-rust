// Rust mirror of `source/blender/editors/object/object_vgroup.cc`:
// vertex-group operator definitions and weight logic over stand-in
// deform-vertex types.

pub const ORIGINAL_PATH: &str = "source/blender/editors/object/object_vgroup.cc";
pub const ORIGINAL_LINES: u32 = 4442;
pub const STATUS: &str =
    "written-partial: DNA Object/bDeformGroup/MDeformVert, BMesh/edit-mode and grease-pencil paths, pose-bone sync, topology mirror mapping and reports replaced by stand-ins";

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
    pub register: bool,
    pub props: &'static [PropDef],
}
const fn bp(name: &'static str, label: &'static str, default: &'static str) -> PropDef {
    PropDef { name, label, kind: "bool", default }
}
const SUBSET: PropDef = PropDef {
    name: "group_select_mode", label: "Subset",
    kind: "enum:ACTIVE,BONE_SELECT,BONE_DEFORM,ALL", default: "ALL",
};
const WEIGHT_GROUP: PropDef = PropDef {
    name: "weight_group", label: "Weight Index", kind: "int[-1,INT_MAX]", default: "-1",
};
pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef { name: "Add Vertex Group", idname: "OBJECT_OT_vertex_group_add", description: "Add a new vertex group to the active object", poll: "vertex_group_supported_poll", register: true, props: &[] },
    OperatorDef { name: "Remove Vertex Group", idname: "OBJECT_OT_vertex_group_remove", description: "Delete the active or all vertex groups from the active object", poll: "vertex_group_poll", register: false,
        props: &[bp("all", "All", "false"), bp("all_unlocked", "All Unlocked", "false")] },
    OperatorDef { name: "Assign to Vertex Group", idname: "OBJECT_OT_vertex_group_assign", description: "Assign the selected vertices to the active vertex group", poll: "vertex_group_vert_select_poll", register: false, props: &[] },
    OperatorDef { name: "Assign to New Group", idname: "OBJECT_OT_vertex_group_assign_new", description: "Assign the selected vertices to a new vertex group", poll: "vertex_group_vert_select_poll", register: false, props: &[] },
    OperatorDef { name: "Remove from Vertex Group", idname: "OBJECT_OT_vertex_group_remove_from", description: "Remove the selected vertices from active or all vertex group(s)", poll: "vertex_group_vert_select_poll", register: false,
        props: &[bp("use_all_groups", "All Groups", "false"), bp("use_all_verts", "All Vertices", "false")] },
    OperatorDef { name: "Select Vertex Group", idname: "OBJECT_OT_vertex_group_select", description: "Select all the vertices assigned to the active vertex group", poll: "vertex_group_vert_select_poll", register: true, props: &[] },
    OperatorDef { name: "Deselect Vertex Group", idname: "OBJECT_OT_vertex_group_deselect", description: "Deselect all selected vertices assigned to the active vertex group", poll: "vertex_group_vert_select_poll", register: true, props: &[] },
    OperatorDef { name: "Duplicate Vertex Group", idname: "OBJECT_OT_vertex_group_copy", description: "Make a copy of the active vertex group", poll: "vertex_group_poll", register: true, props: &[] },
    OperatorDef { name: "Vertex Group Levels", idname: "OBJECT_OT_vertex_group_levels", description: "Add some offset and multiply with some gain the weights of the active vertex group", poll: "vertex_group_poll", register: true,
        props: &[SUBSET,
            PropDef { name: "offset", label: "Offset", kind: "float[-1,1]", default: "0" },
            PropDef { name: "gain", label: "Gain", kind: "float[0,FLT_MAX]", default: "1" }] },
    OperatorDef { name: "Normalize Vertex Group", idname: "OBJECT_OT_vertex_group_normalize", description: "Normalize weights of the active vertex group, so that the highest ones are now 1.0", poll: "vertex_group_poll", register: true, props: &[] },
    OperatorDef { name: "Normalize All Vertex Groups", idname: "OBJECT_OT_vertex_group_normalize_all", description: "Normalize all weights of all vertex groups, so that for each vertex, the sum of all weights is 1.0", poll: "vertex_group_poll", register: true,
        props: &[SUBSET, bp("lock_active", "Lock Active", "true")] },
    OperatorDef { name: "Change the Lock On Vertex Groups", idname: "OBJECT_OT_vertex_group_lock", description: "Change the lock state of all or some vertex groups of active object", poll: "vertex_group_poll", register: true,
        props: &[
            PropDef { name: "action", label: "Action", kind: "enum:TOGGLE,LOCK,UNLOCK,INVERT", default: "TOGGLE" },
            PropDef { name: "mask", label: "Mask", kind: "enum:ALL,SELECTED,UNSELECTED,INVERT_UNSELECTED", default: "ALL" }] },
    OperatorDef { name: "Invert Vertex Group", idname: "OBJECT_OT_vertex_group_invert", description: "Invert active vertex group's weights", poll: "vertex_group_poll", register: true,
        props: &[SUBSET, bp("auto_assign", "Add Weights", "true"), bp("auto_remove", "Remove Weights", "true")] },
    OperatorDef { name: "Smooth Vertex Weights", idname: "OBJECT_OT_vertex_group_smooth", description: "Smooth weights for selected vertices", poll: "vertex_group_mesh_vert_select_poll", register: true,
        props: &[SUBSET,
            PropDef { name: "factor", label: "Factor", kind: "float[0,1]", default: "0.5" },
            PropDef { name: "repeat", label: "Iterations", kind: "int[1,10000]", default: "1" },
            PropDef { name: "expand", label: "Expand/Contract", kind: "float[-1,1]", default: "0" }] },
    OperatorDef { name: "Clean Vertex Group Weights", idname: "OBJECT_OT_vertex_group_clean", description: "Remove vertex group assignments which are not required", poll: "vertex_group_poll", register: true,
        props: &[SUBSET,
            PropDef { name: "limit", label: "Limit", kind: "float[0,1]", default: "0" },
            bp("keep_single", "Keep Single", "false")] },
    OperatorDef { name: "Quantize Vertex Weights", idname: "OBJECT_OT_vertex_group_quantize", description: "Set weights to a fixed number of steps", poll: "vertex_group_poll", register: true,
        props: &[SUBSET, PropDef { name: "steps", label: "Steps", kind: "int[1,1000]", default: "4" }] },
    OperatorDef { name: "Limit Number of Weights per Vertex", idname: "OBJECT_OT_vertex_group_limit_total", description: "Limit deform weights associated with a vertex to a specified number by removing lowest weights", poll: "vertex_group_poll", register: true,
        props: &[SUBSET, PropDef { name: "limit", label: "Limit", kind: "int[1,32]", default: "4" }] },
    OperatorDef { name: "Mirror Vertex Group", idname: "OBJECT_OT_vertex_group_mirror", description: "Mirror vertex group, flip weights and/or names, editing only selected vertices", poll: "vertex_group_vert_select_mesh_poll", register: true,
        props: &[bp("mirror_weights", "Mirror Weights", "true"),
            bp("flip_group_names", "Flip Group Names", "true"),
            bp("all_groups", "All Groups", "false"),
            bp("use_topology", "Topology Mirror", "false")] },
    OperatorDef { name: "Copy Vertex Group to Selected", idname: "OBJECT_OT_vertex_group_copy_to_selected", description: "Replace vertex groups of selected objects by vertex groups of active object", poll: "vertex_group_supported_poll", register: true, props: &[] },
    OperatorDef { name: "Set Active Vertex Group", idname: "OBJECT_OT_vertex_group_set_active", description: "Set the active vertex group", poll: "vertex_group_supported_poll", register: true,
        props: &[PropDef { name: "group", label: "Group", kind: "enum(dynamic)", default: "" }] },
    OperatorDef { name: "Sort Vertex Groups", idname: "OBJECT_OT_vertex_group_sort", description: "Sort vertex groups", poll: "vertex_group_poll", register: true,
        props: &[PropDef { name: "sort_type", label: "Sort Type", kind: "enum:NAME,BONE_HIERARCHY", default: "NAME" }] },
    OperatorDef { name: "Move Vertex Group", idname: "OBJECT_OT_vertex_group_move", description: "Move the active vertex group up/down in the list", poll: "vertex_group_poll", register: true,
        props: &[PropDef { name: "direction", label: "Direction", kind: "enum:UP,DOWN", default: "UP" }] },
    OperatorDef { name: "Paste Weight to Selected", idname: "OBJECT_OT_vertex_weight_paste", description: "Copy this group's weight to other selected vertices (disabled if vertex group is locked)", poll: "vertex_group_vert_select_unlocked_poll", register: true, props: &[WEIGHT_GROUP] },
    OperatorDef { name: "Delete Weight", idname: "OBJECT_OT_vertex_weight_delete", description: "Delete this weight from the vertex (disabled if vertex group is locked)", poll: "vertex_group_vert_poll", register: true, props: &[WEIGHT_GROUP] },
    OperatorDef { name: "Set Active Group", idname: "OBJECT_OT_vertex_weight_set_active", description: "Set as active vertex group", poll: "vertex_group_vert_poll", register: true, props: &[WEIGHT_GROUP] },
    OperatorDef { name: "Normalize Active", idname: "OBJECT_OT_vertex_weight_normalize_active_vertex", description: "Normalize active vertex's weights", poll: "vertex_group_vert_poll", register: true, props: &[] },
    OperatorDef { name: "Copy Active", idname: "OBJECT_OT_vertex_weight_copy", description: "Copy weights from active to selected", poll: "vertex_group_vert_select_poll", register: true, props: &[] },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GroupSubset {
    Active,
    BoneSelect,
    BoneDeform,
    All,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LockAction {
    Toggle,
    Lock,
    Unlock,
    Invert,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LockMask {
    All,
    Selected,
    Unselected,
    InvertUnselected,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SortType {
    Name,
    BoneHierarchy,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DeformGroup {
    pub name: String,
    pub locked: bool,
    pub selected: bool,
    /// Matches a deform bone of the same name.
    pub is_deform_bone: bool,
    pub bone_selected: bool,
    /// Depth in the bone hierarchy (for BONE_HIERARCHY sort).
    pub bone_depth: usize,
}
impl DeformGroup {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.into(), locked: false, selected: false,
            is_deform_bone: false, bone_selected: false, bone_depth: 0,
        }
    }
}

/// Stand-in object: groups plus per-vertex (group, weight) lists.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VGroupObject {
    pub groups: Vec<DeformGroup>,
    pub active_group: Option<usize>,
    /// `verts[v]` = weights of vertex v (`MDeformVert`).
    pub verts: Vec<Vec<(usize, f32)>>,
    pub vert_selected: Vec<bool>,
    pub active_vert: Option<usize>,
    /// Weight-paint brush weight used by assign.
    pub paint_weight: f32,
    pub use_vert_sel: bool,
}

pub fn clamp_weight(w: f32) -> f32 {
    w.clamp(0.0, 1.0)
}

impl VGroupObject {
    pub fn new(vert_count: usize) -> Self {
        Self {
            verts: vec![Vec::new(); vert_count],
            vert_selected: vec![false; vert_count],
            paint_weight: 1.0,
            ..Default::default()
        }
    }
    fn unique_name(&self, base: &str) -> String {
        if !self.groups.iter().any(|g| g.name == base) {
            return base.to_string();
        }
        for i in 1..1000 {
            let candidate = format!("{base}.{i:03}");
            if !self.groups.iter().any(|g| g.name == candidate) {
                return candidate;
            }
        }
        format!("{base}.999")
    }
    pub fn group_index(&self, name: &str) -> Option<usize> {
        self.groups.iter().position(|g| g.name == name)
    }
    pub fn weight(&self, vert: usize, group: usize) -> f32 {
        self.verts
            .get(vert)
            .and_then(|v| v.iter().find(|(g, _)| *g == group))
            .map_or(0.0, |(_, w)| *w)
    }
    /// `vgroup_vert_add`: set (clamped) weight, removing zero entries
    /// unless `keep_zero`.
    pub fn vert_add(&mut self, vert: usize, group: usize, weight: f32, keep_zero: bool) {
        let w = clamp_weight(weight);
        let Some(entries) = self.verts.get_mut(vert) else { return };
        if w == 0.0 && !keep_zero {
            entries.retain(|(g, _)| *g != group);
            return;
        }
        match entries.iter_mut().find(|(g, _)| *g == group) {
            Some(entry) => entry.1 = w,
            None => entries.push((group, w)),
        }
    }
    pub fn vert_remove(&mut self, vert: usize, group: usize) {
        if let Some(entries) = self.verts.get_mut(vert) {
            entries.retain(|(g, _)| *g != group);
        }
    }
    fn subset_groups(&self, subset: GroupSubset) -> Vec<usize> {
        match subset {
            GroupSubset::Active => self.active_group.into_iter().collect(),
            GroupSubset::All => (0..self.groups.len()).collect(),
            GroupSubset::BoneSelect => self
                .groups
                .iter()
                .enumerate()
                .filter(|(_, g)| g.bone_selected)
                .map(|(i, _)| i)
                .collect(),
            GroupSubset::BoneDeform => self
                .groups
                .iter()
                .enumerate()
                .filter(|(_, g)| g.is_deform_bone)
                .map(|(i, _)| i)
                .collect(),
        }
    }
    fn editable(&self, group: usize) -> bool {
        self.groups.get(group).is_some_and(|g| !g.locked)
    }
    fn selected_verts(&self) -> Vec<usize> {
        if !self.use_vert_sel {
            return (0..self.verts.len()).collect();
        }
        self.vert_selected
            .iter()
            .enumerate()
            .filter(|(_, s)| **s)
            .map(|(i, _)| i)
            .collect()
    }

    // --- group list ops ----------------------------------------------------
    pub fn group_add(&mut self) -> usize {
        let name = self.unique_name("Group");
        self.groups.push(DeformGroup::new(&name));
        self.active_group = Some(self.groups.len() - 1);
        self.groups.len() - 1
    }
    /// Remove active / all / all-unlocked groups, remapping weights.
    pub fn group_remove(&mut self, all: bool, all_unlocked: bool) -> usize {
        let targets: Vec<usize> = if all {
            (0..self.groups.len()).collect()
        } else if all_unlocked {
            self.groups
                .iter()
                .enumerate()
                .filter(|(_, g)| !g.locked)
                .map(|(i, _)| i)
                .collect()
        } else {
            self.active_group.into_iter().collect()
        };
        if targets.is_empty() {
            return 0;
        }
        let remap: Vec<Option<usize>> = {
            let mut next = 0;
            (0..self.groups.len())
                .map(|i| {
                    if targets.contains(&i) {
                        None
                    } else {
                        let r = Some(next);
                        next += 1;
                        r
                    }
                })
                .collect()
        };
        for entries in &mut self.verts {
            entries.retain(|(g, _)| remap[*g].is_some());
            for entry in entries.iter_mut() {
                entry.0 = remap[entry.0].unwrap();
            }
        }
        let removed = targets.len();
        let mut kept = Vec::new();
        for (i, group) in self.groups.drain(..).enumerate() {
            if !targets.contains(&i) {
                kept.push(group);
            }
        }
        self.groups = kept;
        self.active_group = if self.groups.is_empty() {
            None
        } else {
            Some(self.active_group.unwrap_or(0).min(self.groups.len() - 1))
        };
        removed
    }
    pub fn group_copy(&mut self) -> bool {
        let Some(idx) = self.active_group.filter(|&i| i < self.groups.len()) else {
            return false;
        };
        let name = self.unique_name(&self.groups[idx].name.clone());
        let mut dup = self.groups[idx].clone();
        dup.name = name;
        dup.locked = false;
        self.groups.insert(idx + 1, dup);
        for entries in &mut self.verts {
            for entry in entries.iter_mut() {
                if entry.0 > idx {
                    entry.0 += 1;
                }
            }
            if let Some(w) = entries.iter().find(|(g, _)| *g == idx).map(|(_, w)| *w) {
                entries.push((idx + 1, w));
            }
        }
        self.active_group = Some(idx + 1);
        true
    }
    pub fn group_move(&mut self, direction: i32) -> bool {
        let Some(idx) = self.active_group else { return false };
        let target = idx as i32 + direction.signum();
        if target < 0 || target as usize >= self.groups.len() {
            return false;
        }
        let target = target as usize;
        self.groups.swap(idx, target);
        for entries in &mut self.verts {
            for entry in entries.iter_mut() {
                if entry.0 == idx {
                    entry.0 = target;
                } else if entry.0 == target {
                    entry.0 = idx;
                }
            }
        }
        self.active_group = Some(target);
        true
    }
    pub fn group_sort(&mut self, sort_type: SortType) {
        let active_name = self.active_group.map(|i| self.groups[i].name.clone());
        let mut order: Vec<usize> = (0..self.groups.len()).collect();
        match sort_type {
            SortType::Name => order.sort_by(|&a, &b| self.groups[a].name.cmp(&self.groups[b].name)),
            SortType::BoneHierarchy => order.sort_by(|&a, &b| {
                (self.groups[a].bone_depth, &self.groups[a].name)
                    .cmp(&(self.groups[b].bone_depth, &self.groups[b].name))
            }),
        }
        let mut remap = vec![0usize; self.groups.len()];
        for (new, old) in order.iter().enumerate() {
            remap[*old] = new;
        }
        let old_groups = std::mem::take(&mut self.groups);
        self.groups = order.iter().map(|&i| old_groups[i].clone()).collect();
        for entries in &mut self.verts {
            for entry in entries.iter_mut() {
                entry.0 = remap[entry.0];
            }
        }
        if let Some(name) = active_name {
            self.active_group = self.group_index(&name);
        }
    }
    pub fn set_active_group(&mut self, group: usize) -> bool {
        if group < self.groups.len() {
            self.active_group = Some(group);
            true
        } else {
            false
        }
    }
    pub fn lock_groups(&mut self, action: LockAction, mask: LockMask) {
        let any_locked = self.groups.iter().any(|g| g.locked);
        for group in &mut self.groups {
            let applies = match mask {
                LockMask::All | LockMask::InvertUnselected => true,
                LockMask::Selected => group.selected,
                LockMask::Unselected => !group.selected,
            };
            if !applies {
                continue;
            }
            let invert = mask == LockMask::InvertUnselected && !group.selected;
            group.locked = match (action, invert) {
                (LockAction::Lock, false) | (LockAction::Unlock, true) => true,
                (LockAction::Unlock, false) | (LockAction::Lock, true) => false,
                (LockAction::Invert, _) => !group.locked,
                // Toggle: unlock all if any locked, else lock all.
                (LockAction::Toggle, _) => !any_locked,
            };
        }
    }

    // --- assign / select ---------------------------------------------------
    pub fn assign_selected(&mut self) -> bool {
        let Some(group) = self.active_group.filter(|&g| self.editable(g)) else {
            return false;
        };
        for vert in self.selected_verts() {
            self.vert_add(vert, group, self.paint_weight, false);
        }
        true
    }
    pub fn assign_new_group(&mut self) -> bool {
        let group = self.group_add();
        self.active_group = Some(group);
        self.assign_selected()
    }
    pub fn remove_from(&mut self, use_all_groups: bool, use_all_verts: bool) -> bool {
        let verts: Vec<usize> = if use_all_verts {
            (0..self.verts.len()).collect()
        } else {
            self.selected_verts()
        };
        let groups: Vec<usize> = if use_all_groups {
            (0..self.groups.len()).filter(|&g| self.editable(g)).collect()
        } else {
            match self.active_group.filter(|&g| self.editable(g)) {
                Some(g) => vec![g],
                None => return false,
            }
        };
        for vert in verts {
            for &group in &groups {
                self.vert_remove(vert, group);
            }
        }
        true
    }
    pub fn select_group(&mut self, deselect: bool) -> bool {
        let Some(group) = self.active_group else { return false };
        for (vert, entries) in self.verts.iter().enumerate() {
            if entries.iter().any(|(g, w)| *g == group && *w > 0.0) {
                self.vert_selected[vert] = !deselect;
            }
        }
        true
    }

    // --- weight math ops ---------------------------------------------------
    pub fn levels(&mut self, subset: GroupSubset, offset: f32, gain: f32) {
        for group in self.subset_groups(subset) {
            if !self.editable(group) {
                continue;
            }
            for vert in 0..self.verts.len() {
                let w = self.weight(vert, group);
                if w > 0.0 || offset > 0.0 {
                    self.vert_add(vert, group, (w + offset) * gain, false);
                }
            }
        }
    }
    /// Normalize active group so its maximum weight is 1.
    pub fn normalize_active(&mut self) -> bool {
        let Some(group) = self.active_group.filter(|&g| self.editable(g)) else {
            return false;
        };
        let max = (0..self.verts.len())
            .map(|v| self.weight(v, group))
            .fold(0.0f32, f32::max);
        if max <= 0.0 || (max - 1.0).abs() < f32::EPSILON {
            return false;
        }
        for vert in 0..self.verts.len() {
            let w = self.weight(vert, group);
            if w > 0.0 {
                self.vert_add(vert, group, w / max, false);
            }
        }
        true
    }
    /// Normalize all subset groups per vertex to sum 1. Locked groups and
    /// (optionally) the active group keep their weights; the rest share
    /// the remainder.
    pub fn normalize_all(&mut self, subset: GroupSubset, lock_active: bool) {
        let subset = self.subset_groups(subset);
        for vert in 0..self.verts.len() {
            let mut fixed_sum = 0.0;
            let mut free: Vec<usize> = Vec::new();
            let mut free_sum = 0.0;
            for &group in &subset {
                let w = self.weight(vert, group);
                if w <= 0.0 {
                    continue;
                }
                if !self.editable(group) || (lock_active && Some(group) == self.active_group) {
                    fixed_sum += w;
                } else {
                    free.push(group);
                    free_sum += w;
                }
            }
            if free_sum <= 0.0 {
                continue;
            }
            let target = (1.0 - fixed_sum).max(0.0);
            for group in free {
                let w = self.weight(vert, group);
                self.vert_add(vert, group, w * target / free_sum, false);
            }
        }
    }
    pub fn invert(&mut self, subset: GroupSubset, auto_assign: bool, auto_remove: bool) {
        for group in self.subset_groups(subset) {
            if !self.editable(group) {
                continue;
            }
            for vert in self.selected_verts() {
                let w = self.weight(vert, group);
                if w == 0.0 && !auto_assign {
                    continue;
                }
                let inverted = 1.0 - w;
                if inverted == 0.0 && auto_remove {
                    self.vert_remove(vert, group);
                } else {
                    self.vert_add(vert, group, inverted, !auto_remove);
                }
            }
        }
    }
    /// Smooth weights over mesh edges: each selected vertex blends toward
    /// the average of its neighbors, `repeat` times, with expand/contract.
    pub fn smooth(
        &mut self,
        subset: GroupSubset,
        edges: &[(usize, usize)],
        factor: f32,
        repeat: usize,
        expand: f32,
    ) {
        let mut neighbors: Vec<Vec<usize>> = vec![Vec::new(); self.verts.len()];
        for &(a, b) in edges {
            if a < self.verts.len() && b < self.verts.len() {
                neighbors[a].push(b);
                neighbors[b].push(a);
            }
        }
        let selected = self.selected_verts();
        for group in self.subset_groups(subset) {
            if !self.editable(group) {
                continue;
            }
            for _ in 0..repeat {
                let current: Vec<f32> =
                    (0..self.verts.len()).map(|v| self.weight(v, group)).collect();
                for &vert in &selected {
                    if neighbors[vert].is_empty() {
                        continue;
                    }
                    let avg = neighbors[vert].iter().map(|&n| current[n]).sum::<f32>()
                        / neighbors[vert].len() as f32;
                    let mut w = current[vert] + (avg - current[vert]) * factor;
                    if expand != 0.0 {
                        w += expand * factor * if expand > 0.0 { 1.0 - w } else { w };
                    }
                    self.vert_add(vert, group, w, false);
                }
            }
        }
    }
    /// Remove weights at or below `limit`; `keep_single` keeps the largest
    /// weight of a vertex that would lose all subset weights.
    pub fn clean(&mut self, subset: GroupSubset, limit: f32, keep_single: bool) {
        let subset = self.subset_groups(subset);
        for vert in 0..self.verts.len() {
            let present: Vec<usize> = subset
                .iter()
                .copied()
                .filter(|&g| self.editable(g) && self.weight(vert, g) > 0.0)
                .collect();
            let removable: Vec<usize> = present
                .iter()
                .copied()
                .filter(|&g| self.weight(vert, g) <= limit)
                .collect();
            let keep = if keep_single && removable.len() == present.len() && !present.is_empty() {
                present
                    .iter()
                    .copied()
                    .max_by(|&a, &b| self.weight(vert, a).total_cmp(&self.weight(vert, b)))
            } else {
                None
            };
            for group in removable {
                if Some(group) != keep {
                    self.vert_remove(vert, group);
                }
            }
        }
    }
    pub fn quantize(&mut self, subset: GroupSubset, steps: usize) {
        if steps == 0 {
            return;
        }
        for group in self.subset_groups(subset) {
            if !self.editable(group) {
                continue;
            }
            for vert in 0..self.verts.len() {
                let w = self.weight(vert, group);
                if w > 0.0 {
                    let q = (w * steps as f32).round() / steps as f32;
                    self.vert_add(vert, group, q, false);
                }
            }
        }
    }
    /// Keep at most `limit` subset weights per vertex (largest survive;
    /// locked groups always survive).
    pub fn limit_total(&mut self, subset: GroupSubset, limit: usize) {
        let subset = self.subset_groups(subset);
        for vert in 0..self.verts.len() {
            let mut present: Vec<usize> = subset
                .iter()
                .copied()
                .filter(|&g| self.weight(vert, g) > 0.0)
                .collect();
            if present.len() <= limit {
                continue;
            }
            present.sort_by(|&a, &b| {
                self.weight(vert, b).total_cmp(&self.weight(vert, a))
            });
            let mut kept = 0;
            for group in present {
                if !self.editable(group) {
                    kept += 1;
                    continue;
                }
                kept += 1;
                if kept > limit {
                    self.vert_remove(vert, group);
                }
            }
        }
    }

    /// Mirror weights across X using a vertex mirror map; group names flip
    /// L/R suffixes when `flip_group_names` (creating flipped groups).
    pub fn mirror(
        &mut self,
        mirror_map: &[usize],
        mirror_weights: bool,
        flip_group_names: bool,
        all_groups: bool,
    ) -> bool {
        let groups: Vec<usize> = if all_groups {
            (0..self.groups.len()).collect()
        } else {
            self.active_group.into_iter().collect()
        };
        if groups.is_empty() {
            return false;
        }
        // Resolve destination group per source group first (may append).
        let mut destinations: Vec<usize> = Vec::new();
        for &group in &groups {
            let dest = if flip_group_names {
                match flip_name(&self.groups[group].name) {
                    Some(flipped) => match self.group_index(&flipped) {
                        Some(i) => i,
                        None => {
                            self.groups.push(DeformGroup::new(&flipped));
                            self.groups.len() - 1
                        }
                    },
                    None => group,
                }
            } else {
                group
            };
            destinations.push(dest);
        }
        if !mirror_weights {
            return true;
        }
        let snapshot = self.verts.clone();
        for (vert, &mirrored) in mirror_map.iter().enumerate() {
            if vert >= self.verts.len() || mirrored >= snapshot.len() {
                continue;
            }
            if self.use_vert_sel && !self.vert_selected.get(vert).copied().unwrap_or(false) {
                continue;
            }
            for (gi, &group) in groups.iter().enumerate() {
                let dest = destinations[gi];
                if !self.editable(dest) {
                    continue;
                }
                let w = snapshot[mirrored]
                    .iter()
                    .find(|(g, _)| *g == group)
                    .map_or(0.0, |(_, w)| *w);
                self.vert_add(vert, dest, w, false);
            }
        }
        true
    }

    // --- active-vertex weight ops ------------------------------------------
    /// Normalize the active vertex's weights to sum 1 (locked excluded
    /// from scaling, as upstream).
    pub fn normalize_active_vertex(&mut self) -> bool {
        let Some(vert) = self.active_vert.filter(|&v| v < self.verts.len()) else {
            return false;
        };
        let entries = self.verts[vert].clone();
        let locked_sum: f32 = entries
            .iter()
            .filter(|(g, _)| !self.editable(*g))
            .map(|(_, w)| w)
            .sum();
        let free_sum: f32 = entries
            .iter()
            .filter(|(g, _)| self.editable(*g))
            .map(|(_, w)| w)
            .sum();
        if free_sum <= 0.0 {
            return false;
        }
        let target = (1.0 - locked_sum).max(0.0);
        for (group, w) in entries {
            if self.editable(group) {
                self.vert_add(vert, group, w * target / free_sum, false);
            }
        }
        true
    }
    /// Copy all weights from the active vertex to selected vertices.
    pub fn copy_active_to_selected(&mut self) -> bool {
        let Some(active) = self.active_vert.filter(|&v| v < self.verts.len()) else {
            return false;
        };
        let source = self.verts[active].clone();
        let locked: Vec<bool> = self.groups.iter().map(|g| g.locked).collect();
        let editable = |g: usize| locked.get(g).is_some_and(|l| !l);
        for vert in self.selected_verts() {
            if vert == active {
                continue;
            }
            self.verts[vert].retain(|(g, _)| !editable(*g));
            for (group, w) in &source {
                if editable(*group) {
                    self.vert_add(vert, *group, *w, false);
                }
            }
        }
        true
    }
    /// Paste one group's weight from the active vertex to selected ones.
    pub fn weight_paste(&mut self, weight_group: Option<usize>) -> bool {
        let Some(active) = self.active_vert else { return false };
        let group = match weight_group.or(self.active_group) {
            Some(g) if self.editable(g) => g,
            _ => return false,
        };
        let w = self.weight(active, group);
        for vert in self.selected_verts() {
            if vert != active {
                self.vert_add(vert, group, w, false);
            }
        }
        true
    }
    pub fn weight_delete(&mut self, weight_group: Option<usize>) -> bool {
        let Some(active) = self.active_vert else { return false };
        let group = match weight_group.or(self.active_group) {
            Some(g) if self.editable(g) => g,
            _ => return false,
        };
        self.vert_remove(active, group);
        true
    }
    pub fn weight_set_active(&mut self, weight_group: Option<usize>) -> bool {
        match weight_group {
            Some(g) => self.set_active_group(g),
            None => false,
        }
    }
}

/// Flip `.L`/`.R`, `_L`/`_R`, `Left`/`Right` name markers.
pub fn flip_name(name: &str) -> Option<String> {
    for (a, b) in [
        (".L", ".R"), (".R", ".L"), ("_L", "_R"), ("_R", "_L"),
        ("Left", "Right"), ("Right", "Left"), ("left", "right"), ("right", "left"),
    ] {
        if let Some(stripped) = name.strip_suffix(a) {
            return Some(format!("{stripped}{b}"));
        }
    }
    None
}

/// `vertex_group_copy_to_selected`: replace each selected object's groups
/// with the active object's, matching by vertex index.
pub fn copy_to_selected(active: &VGroupObject, selected: &mut [VGroupObject]) -> usize {
    let mut count = 0;
    for ob in selected.iter_mut() {
        ob.groups = active.groups.clone();
        ob.active_group = active.active_group;
        for (vert, entries) in ob.verts.iter_mut().enumerate() {
            *entries = active.verts.get(vert).cloned().unwrap_or_default();
        }
        count += 1;
    }
    count
}

/// Weight-paint object filter stand-in: objects with groups or a deform
/// armature modifier are paintable.
pub fn object_array_for_wpaint_filter(has_groups: bool, has_armature: bool, editable: bool) -> bool {
    editable && (has_groups || has_armature)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn object() -> VGroupObject {
        let mut ob = VGroupObject::new(3);
        ob.use_vert_sel = true;
        ob.vert_selected = vec![true, true, false];
        ob.group_add(); // Group
        ob.group_add(); // Group.001
        ob
    }
    #[test]
    fn assign_select_remove() {
        let mut ob = object();
        ob.active_group = Some(0);
        ob.paint_weight = 0.75;
        assert!(ob.assign_selected());
        assert_eq!(ob.weight(0, 0), 0.75);
        assert_eq!(ob.weight(2, 0), 0.0);
        ob.vert_selected = vec![false; 3];
        ob.select_group(false);
        assert_eq!(ob.vert_selected, vec![true, true, false]);
        assert!(ob.remove_from(false, false));
        assert_eq!(ob.weight(0, 0), 0.0);
    }
    #[test]
    fn normalize_all_with_locked_active() {
        let mut ob = object();
        ob.vert_add(0, 0, 0.6, false);
        ob.vert_add(0, 1, 0.6, false);
        ob.active_group = Some(0);
        ob.normalize_all(GroupSubset::All, true);
        assert!((ob.weight(0, 0) - 0.6).abs() < 1e-6);
        assert!((ob.weight(0, 1) - 0.4).abs() < 1e-6);
    }
    #[test]
    fn levels_invert_quantize_clean_limit() {
        let mut ob = object();
        ob.vert_add(0, 0, 0.3, false);
        ob.vert_add(0, 1, 0.9, false);
        ob.levels(GroupSubset::Active, 0.1, 1.0); // active is group 1
        assert!((ob.weight(0, 1) - 1.0).abs() < 1e-6);
        ob.active_group = Some(0);
        ob.quantize(GroupSubset::Active, 4);
        assert_eq!(ob.weight(0, 0), 0.25);
        ob.clean(GroupSubset::All, 0.3, false);
        assert_eq!(ob.weight(0, 0), 0.0);
        ob.vert_add(0, 0, 0.2, false);
        ob.limit_total(GroupSubset::All, 1);
        assert_eq!(ob.weight(0, 0), 0.0);
        assert_eq!(ob.weight(0, 1), 1.0);
    }
    #[test]
    fn smooth_blends_neighbors() {
        let mut ob = object();
        ob.active_group = Some(0);
        ob.vert_add(0, 0, 1.0, false);
        ob.smooth(GroupSubset::Active, &[(0, 1), (1, 2)], 0.5, 1, 0.0);
        assert!((ob.weight(0, 0) - 0.5).abs() < 1e-6);
        assert!((ob.weight(1, 0) - 0.25).abs() < 1e-6);
    }
    #[test]
    fn mirror_flips_group_name() {
        let mut ob = VGroupObject::new(2);
        ob.groups.push(DeformGroup::new("Arm.L"));
        ob.active_group = Some(0);
        ob.vert_add(0, 0, 0.8, false);
        assert!(ob.mirror(&[1, 0], true, true, false));
        let right = ob.group_index("Arm.R").unwrap();
        assert_eq!(ob.weight(1, right), 0.8);
        assert_eq!(flip_name("Leg_R").as_deref(), Some("Leg_L"));
    }
    #[test]
    fn sort_move_lock_and_remove_remap() {
        let mut ob = object();
        ob.groups[0].name = "B".into();
        ob.groups[1].name = "A".into();
        ob.vert_add(0, 0, 0.5, false);
        ob.group_sort(SortType::Name);
        assert_eq!(ob.groups[0].name, "A");
        assert_eq!(ob.weight(0, 1), 0.5);
        ob.active_group = Some(1);
        assert!(ob.group_move(-1));
        assert_eq!(ob.weight(0, 0), 0.5);
        ob.lock_groups(LockAction::Lock, LockMask::All);
        assert!(ob.groups.iter().all(|g| g.locked));
        assert_eq!(ob.group_remove(false, true), 0);
        ob.lock_groups(LockAction::Toggle, LockMask::All);
        assert!(ob.groups.iter().all(|g| !g.locked));
        assert_eq!(ob.group_remove(true, false), 2);
        assert!(ob.verts[0].is_empty());
    }
    #[test]
    fn active_vertex_ops() {
        let mut ob = object();
        ob.vert_add(0, 0, 0.25, false);
        ob.vert_add(0, 1, 0.25, false);
        ob.active_vert = Some(0);
        assert!(ob.normalize_active_vertex());
        assert!((ob.weight(0, 0) - 0.5).abs() < 1e-6);
        assert!(ob.copy_active_to_selected());
        assert!((ob.weight(1, 1) - 0.5).abs() < 1e-6);
        ob.active_group = Some(0);
        assert!(ob.weight_delete(None));
        assert_eq!(ob.weight(0, 0), 0.0);
    }
}
