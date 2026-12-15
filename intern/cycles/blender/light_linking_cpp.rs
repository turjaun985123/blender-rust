//! Light-linking queries over Blender objects. Membership (emitter/blocker
//! side) defaults to all sets when unlinked; the receiver/blocked set
//! prefers a non-zero parent (instancer) value, else the object's own, else 0.

pub const ORIGINAL_PATH: &str = "intern/cycles/blender/light_linking.cpp";
pub const ORIGINAL_LINES: u32 = 60;
pub const STATUS: &str = "written-partial: Blender Object/LightLinking DNA are stand-ins";

pub const LIGHT_LINK_MASK_ALL: u64 = u64::MAX;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LightLinking {
    pub light_set_membership: u64,
    pub receiver_light_set: u32,
    pub shadow_set_membership: u64,
    pub blocker_shadow_set: u32,
}

#[derive(Clone, Debug, Default)]
pub struct LinkObject {
    pub name: String,
    pub light_linking: Option<LightLinking>,
}

fn get_light_linking(object: &LinkObject) -> Option<LightLinking> {
    object.light_linking
}

pub struct BlenderLightLink;

impl BlenderLightLink {
    pub fn get_light_set_membership(_parent: Option<&LinkObject>, object: &LinkObject) -> u64 {
        get_light_linking(object)
            .map(|l| l.light_set_membership)
            .unwrap_or(LIGHT_LINK_MASK_ALL)
    }
    pub fn get_receiver_light_set(parent: Option<&LinkObject>, object: &LinkObject) -> u32 {
        if let Some(l) = parent.and_then(get_light_linking) {
            if l.receiver_light_set != 0 {
                return l.receiver_light_set;
            }
        }
        get_light_linking(object).map(|l| l.receiver_light_set).unwrap_or(0)
    }
    pub fn get_shadow_set_membership(_parent: Option<&LinkObject>, object: &LinkObject) -> u64 {
        get_light_linking(object)
            .map(|l| l.shadow_set_membership)
            .unwrap_or(LIGHT_LINK_MASK_ALL)
    }
    pub fn get_blocker_shadow_set(parent: Option<&LinkObject>, object: &LinkObject) -> u32 {
        if let Some(l) = parent.and_then(get_light_linking) {
            if l.blocker_shadow_set != 0 {
                return l.blocker_shadow_set;
            }
        }
        get_light_linking(object).map(|l| l.blocker_shadow_set).unwrap_or(0)
    }
    /// Whether a light with `membership` may affect a receiver in `set`:
    /// set 0 means unlinked receiver, affected by everything.
    pub fn light_affects_receiver(membership: u64, receiver_set: u32) -> bool {
        receiver_set == 0 || (membership >> (receiver_set - 1).min(63)) & 1 == 1
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn obj(l: Option<LightLinking>) -> LinkObject {
        LinkObject { name: "o".into(), light_linking: l }
    }
    #[test]
    fn parent_wins_when_nonzero() {
        let parent = obj(Some(LightLinking { receiver_light_set: 3, ..Default::default() }));
        let child = obj(Some(LightLinking { receiver_light_set: 5, ..Default::default() }));
        assert_eq!(BlenderLightLink::get_receiver_light_set(Some(&parent), &child), 3);
        let empty_parent = obj(Some(LightLinking::default()));
        assert_eq!(BlenderLightLink::get_receiver_light_set(Some(&empty_parent), &child), 5);
        assert_eq!(BlenderLightLink::get_light_set_membership(None, &obj(None)), LIGHT_LINK_MASK_ALL);
        assert!(BlenderLightLink::light_affects_receiver(0b100, 3));
        assert!(!BlenderLightLink::light_affects_receiver(0b100, 2));
        assert!(BlenderLightLink::light_affects_receiver(0, 0));
    }
}
