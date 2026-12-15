//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Primitive attribute -> accessor conversion, including skinning
//! sets (JOINTS_/WEIGHTS_ truncation to the requested influence
//! count and renormalisation) and normalised colour packing.
//! Accessor/binary-data construction is represented by descriptors;
//! numpy buffers are the named omission.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str =
    "scripts/addons_core/io_scene_gltf2/blender/exp/primitive_attributes.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 255;
/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: numpy/accessor construction omitted (attribute dispatch, skin-set truncation, renormalisation and colour packing modelled over plain slices)";

pub const HOOK: &str = "gather_attribute_change";

/// Component types used here (glTF values).
pub const UNSIGNED_BYTE: u32 = 5121;
pub const UNSIGNED_SHORT: u32 = 5123;
pub const FLOAT: u32 = 5126;

/// Attribute dispatch order: MORPH_ skipped (targets handled
/// later), JOINTS_/WEIGHTS_ gathered once as a skinning block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttributeAction {
    SkipMorph,
    SkinBlock,
    SkipSkinAlreadyDone,
    Regular,
}

pub fn attribute_action(name: &str, skin_done: bool) -> AttributeAction {
    let skin = name.starts_with("JOINTS_") || name.starts_with("WEIGHTS_");
    if skin && skin_done {
        return AttributeAction::SkipSkinAlreadyDone;
    }
    if name.starts_with("MORPH_") {
        return AttributeAction::SkipMorph;
    }
    if skin {
        AttributeAction::SkinBlock
    } else {
        AttributeAction::Regular
    }
}

/// Ordered actions for `names` (skin block fires once).
pub fn attribute_actions(names: &[&str]) -> Vec<AttributeAction> {
    let mut skin_done = false;
    let mut out = Vec::new();
    for name in names {
        let action = attribute_action(name, skin_done);
        if action == AttributeAction::SkinBlock {
            skin_done = true;
        }
        out.push(action);
    }
    out
}

/// Highest complete JOINTS_/WEIGHTS_ set index, -1 when none.
/// A set is a group of 4 influences.
pub fn max_bone_set_index(attribute_names: &[&str]) -> i64 {
    let mut idx: i64 = 0;
    loop {
        let j = format!("JOINTS_{idx}");
        let w = format!("WEIGHTS_{idx}");
        if attribute_names.contains(&j.as_str()) && attribute_names.contains(&w.as_str()) {
            idx += 1;
        } else {
            return idx - 1;
        }
    }
}

/// Wanted max set from the user's influence count:
/// ceil(nb/4)-1, capped at what exists. Returns
/// (effective_max, warn_exceeded).
pub fn wanted_bone_set(
    max_set: i64,
    all_influences: bool,
    influences_nb: u32,
) -> (i64, bool) {
    if all_influences {
        return (max_set, false);
    }
    let wanted = ((influences_nb as f32 / 4.0).ceil() as i64) - 1;
    let wanted = wanted.min(max_set);
    if max_set > wanted {
        (wanted, true)
    } else {
        (max_set, false)
    }
}

/// Slots to zero in the last set when the influence count is not a
/// multiple of 4: (wanted+1)*4 - nb, taken from the tail.
pub fn tail_slots_to_remove(wanted_max_set: i64, influences_nb: u32) -> usize {
    let total = (wanted_max_set + 1) * 4;
    if total > influences_nb as i64 {
        (total - influences_nb as i64) as usize
    } else {
        0
    }
}

/// Joint component type: byte when every joint index fits.
pub fn joint_component_type(max_joint: u32) -> u32 {
    if max_joint < 256 {
        UNSIGNED_BYTE
    } else {
        UNSIGNED_SHORT
    }
}

/// Truncate + renormalise skinning weights. `weights`/`joints` are
/// per-set rows of 4 per vertex, sets already capped to the wanted
/// count; `to_remove` tail slots of the last set are zeroed first
/// (they hold the smallest influences). Returns normalised weights
/// and whether any removed slot was non-zero (warning condition —
/// note the original warns when a removed column is NOT all
/// non-zero, i.e. `not all(...)`; preserved via `warn_original`).
pub fn normalize_skin_weights(
    weight_sets: &mut [Vec<[f32; 4]>],
    joint_sets: &mut [Vec<[u32; 4]>],
    to_remove: usize,
) -> bool {
    let mut warn_original = false;
    if to_remove > 0 {
        if let Some(last) = weight_sets.last_mut() {
            for i in 0..to_remove.min(4) {
                let idx = 3 - i;
                if !last.iter().all(|row| row[idx] != 0.0) {
                    warn_original = true;
                }
                for row in last.iter_mut() {
                    row[idx] = 0.0;
                }
            }
        }
        if let Some(last) = joint_sets.last_mut() {
            for i in 0..to_remove.min(4) {
                let idx = 3 - i;
                for row in last.iter_mut() {
                    row[idx] = 0;
                }
            }
        }
    }
    if weight_sets.is_empty() {
        return warn_original;
    }
    let vertex_count = weight_sets[0].len();
    let mut totals = vec![0.0f32; vertex_count];
    for set in weight_sets.iter() {
        for (v, row) in set.iter().enumerate() {
            totals[v] += row.iter().sum::<f32>();
        }
    }
    for set in weight_sets.iter_mut() {
        for (v, row) in set.iter_mut().enumerate() {
            if totals[v] != 0.0 {
                for w in row.iter_mut() {
                    *w /= totals[v];
                }
            }
        }
    }
    warn_original
}

/// Regular-attribute accessor descriptor decision.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AccessorPlan {
    pub normalized: bool,
    pub include_min_max: bool,
    /// True for the hand-built normalised colour accessor path.
    pub manual_color_accessor: bool,
}

pub fn accessor_plan(name: &str, component_type: u32, declared_normalized: bool) -> AccessorPlan {
    let manual = ((name.starts_with('_')
        || name.starts_with("COLOR_")
        || name.starts_with("KHR_"))
        && component_type == UNSIGNED_SHORT)
        || (name.starts_with("COLOR_") && component_type == UNSIGNED_BYTE);
    AccessorPlan {
        normalized: if manual { true } else { declared_normalized },
        include_min_max: name == "POSITION",
        manual_color_accessor: manual,
    }
}

/// Pack float colours to normalised u16: clip, scale, +0.5 bias.
pub fn pack_color_u16(values: &[f32]) -> Vec<u16> {
    values
        .iter()
        .map(|v| (v.clamp(0.0, 1.0) * 65535.0 + 0.5) as u16)
        .collect()
}

pub const JOINT_WARNING: &str = "There are more than {} joint vertex influences.The {} with highest weight will be used (and normalized).";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skin_sets_and_truncation() {
        let names = ["POSITION", "JOINTS_0", "WEIGHTS_0", "JOINTS_1", "WEIGHTS_1", "MORPH_0"];
        assert_eq!(max_bone_set_index(&names), 1);
        assert_eq!(wanted_bone_set(1, false, 4), (0, true));
        assert_eq!(tail_slots_to_remove(0, 3), 1);
        let actions = attribute_actions(&names);
        assert_eq!(actions[1], AttributeAction::SkinBlock);
        assert_eq!(actions[2], AttributeAction::SkipSkinAlreadyDone);
        assert_eq!(actions[5], AttributeAction::SkipMorph);
    }

    #[test]
    fn renormalise_after_tail_zero() {
        let mut w = vec![vec![[0.5, 0.25, 0.25, 0.5]]];
        let mut j = vec![vec![[1, 2, 3, 4]]];
        normalize_skin_weights(&mut w, &mut j, 1);
        let sum: f32 = w[0][0].iter().sum();
        assert!((sum - 1.0).abs() < 1e-6);
        assert_eq!(w[0][0][3], 0.0);
        assert_eq!(j[0][0][3], 0);
        assert_eq!(pack_color_u16(&[0.0, 1.0, 2.0]), vec![0, 65535, 65535]);
    }
}
