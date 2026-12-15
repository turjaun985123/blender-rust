//! VR action-config versioning: `actionconfig_update` is currently a
//! pass-through — when the loaded config's version is older than the
//! running Blender, the (commented-out) template shows where per-version
//! migrations of action maps / items / bindings would be applied, but
//! no migration exists yet, so the data is returned unchanged either way.
//! Reading `bpy.app.version_file` is the named omission; the version is
//! passed in as a stand-in.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/viewport_vr_preview/versioning.py";
pub const ORIGINAL_LINES: u32 = 38;
pub const STATUS: &str = "written-partial: bpy.app.version_file lookup (version passed in)";

/// A Blender-style version triple. `(0, 0, 0)` means the loaded action
/// map carried no versioning information and is older than `(3, 0, 0)`.
pub type Version = (u32, u32, u32);

pub const UNVERSIONED: Version = (0, 0, 0);
/// First version with versioned action configs (per the source comment).
pub const FIRST_VERSIONED: Version = (3, 0, 0);

/// One action-map entry of the config data: (name, content), where the
/// content holds "items" and each item holds "bindings" — the nesting
/// the commented migration template walks. Kept generic over the payload
/// so the pass-through is exact.
#[derive(Clone, Debug, PartialEq)]
pub struct ActionMapEntry<C> {
    pub name: String,
    pub content: C,
}

/// Whether an update pass would run at all: only when the config is
/// strictly older than the running Blender version.
pub fn needs_update(actionconfig_version: Version, blender_version: Version) -> bool {
    actionconfig_version < blender_version
}

/// Port of `actionconfig_update`: returns the data unchanged. The
/// early return for up-to-date configs and the fall-through after the
/// (empty) migration section are both identity today; the structure is
/// kept so a future migration slots into `migrate` without changing
/// callers.
pub fn actionconfig_update<C>(
    actionconfig_data: Vec<ActionMapEntry<C>>,
    actionconfig_version: Version,
    blender_version: Version,
) -> Vec<ActionMapEntry<C>> {
    if actionconfig_version >= blender_version {
        return actionconfig_data;
    }
    migrate(actionconfig_data, actionconfig_version)
}

/// The migration section: no version steps are defined yet (the source
/// body is a commented template walking maps -> items -> bindings,
/// copying the data once before mutating). Identity until a step lands.
fn migrate<C>(actionconfig_data: Vec<ActionMapEntry<C>>, _from: Version) -> Vec<ActionMapEntry<C>> {
    actionconfig_data
}

/// True when a config predates versioning entirely.
pub fn is_unversioned(v: Version) -> bool {
    v == UNVERSIONED
}

#[cfg(test)]
mod tests {
    use super::*;
    fn data() -> Vec<ActionMapEntry<i32>> {
        vec![ActionMapEntry { name: "blender_default".into(), content: 7 }]
    }
    #[test]
    fn up_to_date_and_newer_pass_through() {
        assert_eq!(actionconfig_update(data(), (3, 2, 3), (3, 2, 3)), data());
        assert_eq!(actionconfig_update(data(), (4, 0, 0), (3, 2, 3)), data());
        assert!(!needs_update((3, 2, 3), (3, 2, 3)));
    }
    #[test]
    fn older_and_unversioned_still_identity_today() {
        assert!(needs_update(UNVERSIONED, FIRST_VERSIONED));
        assert!(is_unversioned(UNVERSIONED));
        assert_eq!(actionconfig_update(data(), UNVERSIONED, (4, 0, 0)), data());
        assert_eq!(actionconfig_update(data(), (3, 0, 0), (3, 2, 0)), data());
    }
}
