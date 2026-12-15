//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_grease_pencil_modifiers.h`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Grease-pencil modifier list lifetime and ID-link walking.
//! Omissions: DNA modifier structs and blend reading are local records; walk flags mirror BKE_lib_query values used here.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_grease_pencil_modifiers.h";
pub const ORIGINAL_LINES: u32 = 55;
pub const STATUS: &str = "written-partial";

pub const IDWALK_CB_NEVER_NULL: i32 = 1 << 0;
pub const IDWALK_CB_DIRECT_WEAK_LINK: i32 = 1 << 3;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GpencilModifierData {
    pub name: String,
    pub modifier_type: i32,
    pub linked_id_names: Vec<String>,
    pub freed: bool,
}
#[derive(Clone, Debug, Default)]
pub struct Object {
    pub name: String,
    pub modifiers: Vec<GpencilModifierData>,
}

pub fn bke_grease_pencil_modifier_free_ex(md: &mut GpencilModifierData, _flag: i32) {
    md.linked_id_names.clear();
    md.freed = true;
}
pub fn bke_grease_pencil_modifier_free(md: &mut GpencilModifierData) {
    bke_grease_pencil_modifier_free_ex(md, 0);
}
/// Visit every ID linked from the object's grease-pencil modifiers.
pub fn bke_grease_pencil_modifiers_foreach_id_link(
    object: &Object,
    mut walk: impl FnMut(&Object, &str, i32),
) {
    for modifier in &object.modifiers {
        for id_name in &modifier.linked_id_names {
            walk(object, id_name, IDWALK_CB_NEVER_NULL);
        }
    }
}
/// Blend-read: relink modifier ID names through a name mapping.
pub fn bke_grease_pencil_modifier_blend_read_data(
    modifiers: &mut [GpencilModifierData],
    relink: impl Fn(&str) -> Option<String>,
) {
    for modifier in modifiers.iter_mut() {
        modifier.linked_id_names = modifier.linked_id_names.iter()
            .filter_map(|name| relink(name)).collect();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn walk_and_free() {
        let mut object = Object { name: "GP".into(), modifiers: vec![GpencilModifierData {
            name: "Noise".into(), modifier_type: 1,
            linked_id_names: vec!["Tex".into()], freed: false }] };
        let mut seen = Vec::new();
        bke_grease_pencil_modifiers_foreach_id_link(&object, |_, id, _| seen.push(id.to_string()));
        assert_eq!(seen, vec!["Tex".to_string()]);
        bke_grease_pencil_modifier_free(&mut object.modifiers[0]);
        assert!(object.modifiers[0].freed);
    }
}
