//! Rust port of `exp/animation/drivers.py`: discovering shape-key
//! drivers on meshes parented to / skinned by an armature, so their
//! animation can be exported with the armature's action.

pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/blender/exp/animation/drivers.py";
pub const ORIGINAL_LINES: u32 = 83;
pub const STATUS: &str = "written-partial: bpy vtree/shape-key driver objects (modelled as data)";

#[derive(Clone, Debug, PartialEq)]
pub struct KeyBlock {
    pub name: String,
    pub mute: bool,
    pub relative_key_name: String,
}

fn skip_sk(key_blocks: &[KeyBlock], k: &KeyBlock) -> bool {
    k.name == k.relative_key_name
        || k.mute
        || key_blocks.first().map(|f| f.name == k.name).unwrap_or(false)
}

fn exported_sk_names(key_blocks: &[KeyBlock]) -> Vec<&str> {
    key_blocks
        .iter()
        .filter(|k| !skip_sk(key_blocks, k))
        .map(|k| k.name.as_str())
        .collect()
}

#[derive(Clone, Debug, PartialEq)]
pub struct ShapeKeyDriver {
    /// e.g. `key_blocks["Smile"].value`
    pub data_path: String,
    pub is_valid: bool,
}

#[derive(Clone, Debug, Default)]
pub struct DriverCandidate {
    pub uuid: String,
    pub is_bone: bool,
    pub has_data: bool,
    pub has_shape_keys: bool,
    pub key_blocks: Vec<KeyBlock>,
    /// `None` = no animation data / no drivers.
    pub drivers: Option<Vec<ShapeKeyDriver>>,
}

/// Extract the key-block name a driver data path targets, mirroring
/// `path_resolve(get_target_object_path(path)).name`.
fn driver_sk_name(data_path: &str) -> Option<&str> {
    let start = data_path.find("[\"")? + 2;
    let end = data_path[start..].find("\"]")? + start;
    Some(&data_path[start..end])
}

/// `get_driver_on_shapekey`: on success returns the object uuid and the
/// driver channels sorted by exported shape-key index (`None` for
/// exported keys without a driver). Any invalid/skipped driver rejects
/// the whole object, as in the original.
pub fn get_driver_on_shapekey(
    candidate: &DriverCandidate,
) -> Option<(String, Vec<Option<ShapeKeyDriver>>)> {
    if candidate.is_bone || !candidate.has_data || !candidate.has_shape_keys {
        return None;
    }
    let drivers = candidate.drivers.as_ref()?;
    if drivers.is_empty() {
        return None;
    }
    let exported = exported_sk_names(&candidate.key_blocks);
    let mut by_index: Vec<Option<ShapeKeyDriver>> = vec![None; exported.len()];
    for driver in drivers {
        if !driver.is_valid {
            return None;
        }
        let sk_name = driver_sk_name(&driver.data_path)?;
        let block = candidate.key_blocks.iter().find(|k| k.name == sk_name)?;
        if skip_sk(&candidate.key_blocks, block) {
            return None;
        }
        let index = exported.iter().position(|n| *n == sk_name)?;
        by_index[index] = Some(driver.clone());
    }
    if by_index.is_empty() || by_index.iter().all(|d| d.is_none()) {
        return None;
    }
    Some((candidate.uuid.clone(), by_index))
}

/// `get_sk_drivers`: uuids of armature children (direct and bone-parented)
/// that carry exportable shape-key drivers. Empty when morph animation
/// export is off.
pub fn get_sk_drivers(
    morph_anim: bool,
    armature_children: &[DriverCandidate],
    bone_children: &[DriverCandidate],
) -> Vec<String> {
    if !morph_anim {
        return Vec::new();
    }
    armature_children
        .iter()
        .chain(bone_children.iter())
        .filter(|c| get_driver_on_shapekey(c).is_some())
        .map(|c| c.uuid.clone())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn candidate() -> DriverCandidate {
        DriverCandidate {
            uuid: "mesh1".into(),
            is_bone: false,
            has_data: true,
            has_shape_keys: true,
            key_blocks: vec![
                KeyBlock { name: "Basis".into(), mute: false, relative_key_name: "Basis".into() },
                KeyBlock { name: "Smile".into(), mute: false, relative_key_name: "Basis".into() },
                KeyBlock { name: "Frown".into(), mute: false, relative_key_name: "Basis".into() },
            ],
            drivers: Some(vec![ShapeKeyDriver {
                data_path: "key_blocks[\"Frown\"].value".into(),
                is_valid: true,
            }]),
        }
    }
    #[test]
    fn sorted_channels_with_holes() {
        let (uuid, channels) = get_driver_on_shapekey(&candidate()).unwrap();
        assert_eq!(uuid, "mesh1");
        assert_eq!(channels.len(), 2);
        assert!(channels[0].is_none());
        assert!(channels[1].is_some());
        assert_eq!(get_sk_drivers(false, &[candidate()], &[]), Vec::<String>::new());
        assert_eq!(get_sk_drivers(true, &[candidate()], &[]), vec!["mesh1".to_string()]);
    }
    #[test]
    fn invalid_driver_rejects() {
        let mut c = candidate();
        c.drivers.as_mut().unwrap()[0].is_valid = false;
        assert!(get_driver_on_shapekey(&c).is_none());
    }
}
