//! Light-linking declarations: set membership as emitter/blocker and the
//! set received from as receiver/blocked.

pub const ORIGINAL_PATH: &str = "intern/cycles/blender/light_linking.h";
pub const ORIGINAL_LINES: u32 = 28;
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

impl LinkObject {
    pub fn new(name: impl Into<String>, light_linking: Option<LightLinking>) -> Self {
        Self { name: name.into(), light_linking }
    }
}

pub struct BlenderLightLink;

impl BlenderLightLink {
    pub fn get_light_set_membership(_parent: Option<&LinkObject>, object: &LinkObject) -> u64 {
        object.light_linking.map(|l| l.light_set_membership).unwrap_or(LIGHT_LINK_MASK_ALL)
    }
    pub fn get_receiver_light_set(parent: Option<&LinkObject>, object: &LinkObject) -> u32 {
        if let Some(l) = parent.and_then(|p| p.light_linking) {
            if l.receiver_light_set != 0 { return l.receiver_light_set; }
        }
        object.light_linking.map(|l| l.receiver_light_set).unwrap_or(0)
    }
    pub fn get_shadow_set_membership(_parent: Option<&LinkObject>, object: &LinkObject) -> u64 {
        object.light_linking.map(|l| l.shadow_set_membership).unwrap_or(LIGHT_LINK_MASK_ALL)
    }
    pub fn get_blocker_shadow_set(parent: Option<&LinkObject>, object: &LinkObject) -> u32 {
        if let Some(l) = parent.and_then(|p| p.light_linking) {
            if l.blocker_shadow_set != 0 { return l.blocker_shadow_set; }
        }
        object.light_linking.map(|l| l.blocker_shadow_set).unwrap_or(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unlinked_defaults() {
        let o = LinkObject::default();
        assert_eq!(BlenderLightLink::get_light_set_membership(None, &o), LIGHT_LINK_MASK_ALL);
        assert_eq!(BlenderLightLink::get_receiver_light_set(None, &o), 0);
    }
}
