//! Vertex-group editor API: creation, assignment, mirroring and weight utilities.
//!
//! Declaration surface is modelled as definition tables plus
//! substantive logic over stand-in types; host UI/RNA/depsgraph
//! execution is recorded as `HostAction`s for the caller.

pub const ORIGINAL_PATH: &str = "source/blender/editors/include/ED_object_vgroup.hh";
pub const ORIGINAL_LINES: u32 = 111;
pub const STATUS: &str = "written-partial: vertex-group weight logic over stand-ins; mesh storage mutation recorded as actions";

/// Preprocessor constants declared by the header (name, value text).
pub const DEFINES: &[(&str, &str)] = &[
    ("WEIGHT_REPLACE", "1"),
    ("WEIGHT_ADD", "2"),
    ("WEIGHT_SUBTRACT", "3"),
];
pub fn define_value(name: &str) -> Option<&'static str> {
    DEFINES.iter().find(|(n, _)| *n == name).map(|(_, v)| *v)
}
pub const WEIGHT_REPLACE: i64 = 1;
pub const WEIGHT_ADD: i64 = 2;
pub const WEIGHT_SUBTRACT: i64 = 3;

/// Types declared or forward-declared by the header.
pub const DECLARED_TYPES: &[(&str, &str)] = &[
    ("struct", "ID"),
    ("struct", "MDeformVert"),
    ("struct", "Object"),
    ("struct", "PointerRNA"),
    ("struct", "PropertyRNA"),
    ("struct", "SpaceNode"),
    ("struct", "bContext"),
    ("struct", "bDeformGroup"),
];

/// One declared function/method: name, original signature text, role.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FunctionSpec {
    pub name: &'static str,
    pub signature: &'static str,
    pub category: &'static str,
}
pub const FUNCTIONS: &[FunctionSpec] = &[
    FunctionSpec { name: "vgroup_sync_from_pose", signature: "bool vgroup_sync_from_pose(Object *ob)", category: "editor" },
    FunctionSpec { name: "vgroup_select_by_name", signature: "void vgroup_select_by_name(Object *ob, const char *name)", category: "selection" },
    FunctionSpec { name: "vgroup_data_clamp_range", signature: "void vgroup_data_clamp_range(ID *id, int total)", category: "editor" },
    FunctionSpec { name: "vgroup_array_copy", signature: "bool vgroup_array_copy(Object *ob, Object *ob_from)", category: "editor" },
    FunctionSpec { name: "vgroup_parray_alloc", signature: "bool vgroup_parray_alloc(ID *id, MDeformVert ***dvert_arr, int *dvert_tot, bool use_vert_sel, std::optional<int> current_frame = {})", category: "editor" },
    FunctionSpec { name: "vgroup_parray_mirror_sync", signature: "void vgroup_parray_mirror_sync(Object *ob, MDeformVert **dvert_array, int dvert_tot, const bool *vgroup_validmap, int vgroup_tot)", category: "editor" },
    FunctionSpec { name: "vgroup_parray_mirror_assign", signature: "void vgroup_parray_mirror_assign(Object *ob, MDeformVert **dvert_array, int dvert_tot)", category: "editor" },
    FunctionSpec { name: "vgroup_parray_remove_zero", signature: "void vgroup_parray_remove_zero(MDeformVert **dvert_array, int dvert_tot, const bool *vgroup_validmap, int vgroup_tot, float epsilon, bool keep_single)", category: "editor" },
    FunctionSpec { name: "vgroup_parray_to_weight_array", signature: "void vgroup_parray_to_weight_array(const MDeformVert **dvert_array, int dvert_tot, float *dvert_weights, int def_nr)", category: "editor" },
    FunctionSpec { name: "vgroup_parray_from_weight_array", signature: "void vgroup_parray_from_weight_array(MDeformVert **dvert_array, int dvert_tot, const float *dvert_weights, int def_nr, bool remove_zero)", category: "editor" },
    FunctionSpec { name: "vgroup_mirror", signature: "void vgroup_mirror(Object *ob, bool mirror_weights, bool flip_vgroups, bool all_vgroups, bool use_topology, int *r_totmirr, int *r_totfail)", category: "editor" },
    FunctionSpec { name: "vgroup_vert_add", signature: "void vgroup_vert_add(Object *ob, bDeformGroup *dg, int vertnum, float weight, int assignmode)", category: "editor" },
    FunctionSpec { name: "vgroup_vert_remove", signature: "void vgroup_vert_remove(Object *ob, bDeformGroup *dg, int vertnum)", category: "editor" },
    FunctionSpec { name: "vgroup_vert_weight", signature: "float vgroup_vert_weight(Object *ob, bDeformGroup *dg, int vertnum)", category: "editor" },
    FunctionSpec { name: "vgroup_vert_active_mirror", signature: "void vgroup_vert_active_mirror(Object *ob, int def_nr)", category: "editor" },
    FunctionSpec { name: "vgroup_selection_itemf_helper", signature: "Span<EnumPropertyItem> vgroup_selection_itemf_helper(const bContext *C, PointerRNA *ptr, PropertyRNA *prop, Vector<EnumPropertyItem> &r_items, unsigned int selection_mask)", category: "selection" },
];

pub fn find_function(name: &str) -> Option<&'static FunctionSpec> {
    FUNCTIONS.iter().find(|f| f.name == name)
}
pub fn functions_in_category(category: &str) -> Vec<&'static FunctionSpec> {
    FUNCTIONS.iter().filter(|f| f.category == category).collect()
}

/// Host-side effect recorded instead of performed (UI/RNA/depsgraph).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HostAction {
    Register(&'static str),
    Notify(&'static str),
    TagUpdate(&'static str),
}
/// Registration entry points declared by this header, as actions.
pub fn registration_actions() -> Vec<HostAction> {
    FUNCTIONS.iter()
        .filter(|f| f.category.ends_with("registration") || f.category == "menu")
        .map(|f| HostAction::Register(f.name))
        .collect()
}

#[derive(Clone, Debug, Default)]
pub struct VertexGroup { pub name: String, pub weights: Vec<(usize, f32)> }
impl VertexGroup {
    pub fn weight(&self, vert: usize) -> f32 {
        self.weights.iter().find(|(v, _)| *v == vert).map(|(_, w)| *w).unwrap_or(0.0)
    }
    /// Add/remove a vertex weight; `mode` is WEIGHT_REPLACE/ADD/SUBTRACT.
    pub fn vert_add(&mut self, vert: usize, weight: f32, mode: i64) {
        let current = self.weight(vert);
        let new = match mode {
            x if x == WEIGHT_ADD => current + weight,
            x if x == WEIGHT_SUBTRACT => current - weight,
            _ => weight,
        }.clamp(0.0, 1.0);
        if let Some(slot) = self.weights.iter_mut().find(|(v, _)| *v == vert) {
            slot.1 = new;
        } else { self.weights.push((vert, new)); }
        self.weights.retain(|(_, w)| *w > 0.0);
        self.weights.sort_by_key(|(v, _)| *v);
    }
    pub fn vert_remove(&mut self, vert: usize) {
        self.weights.retain(|(v, _)| *v != vert);
    }
    pub fn clamp_range(&mut self, min: f32, max: f32) {
        for (_, w) in &mut self.weights { *w = w.clamp(min, max); }
        self.weights.retain(|(_, w)| *w > 0.0);
    }
    pub fn remove_zero(&mut self) -> usize {
        let before = self.weights.len();
        self.weights.retain(|(_, w)| *w > 0.0);
        before - self.weights.len()
    }
    pub fn to_weight_array(&self, vert_count: usize) -> Vec<f32> {
        (0..vert_count).map(|v| self.weight(v)).collect()
    }
    pub fn from_weight_array(&mut self, weights: &[f32]) {
        self.weights = weights.iter().enumerate()
            .filter(|(_, w)| **w > 0.0).map(|(v, w)| (v, w.clamp(0.0, 1.0))).collect();
    }
    /// Mirror weights through a vertex-index mirror map.
    pub fn mirror(&self, mirror_map: &[Option<usize>], flip_name: bool) -> VertexGroup {
        VertexGroup {
            name: if flip_name { flip_group_name(&self.name) } else { self.name.clone() },
            weights: self.weights.iter()
                .filter_map(|(v, w)| mirror_map.get(*v).copied().flatten().map(|m| (m, *w)))
                .collect(),
        }
    }
}
pub fn flip_group_name(name: &str) -> String {
    for (a, b) in [(".L", ".R"), (".R", ".L"), ("_L", "_R"), ("_R", "_L")] {
        if let Some(stem) = name.strip_suffix(a) { return format!("{stem}{b}"); }
    }
    name.to_string()
}
pub fn select_by_name<'a>(groups: &'a [VertexGroup], name: &str) -> Option<&'a VertexGroup> {
    groups.iter().find(|g| g.name == name)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn declaration_tables_are_consistent() {
        assert!(!FUNCTIONS.is_empty());
        assert!(find_function("vgroup_sync_from_pose").is_some());
        assert!(find_function("__missing__").is_none());
        let _ = registration_actions();
    }
}
