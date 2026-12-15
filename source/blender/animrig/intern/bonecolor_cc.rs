//! Rust equivalent of upstream `bonecolor.cc`.
//! Stand-in: theme palette passed in instead of the global UI theme.

pub const ORIGINAL_PATH: &str = "source/blender/animrig/intern/bonecolor.cc";
pub const ORIGINAL_LINES: u32 = 98;
pub const STATUS: &str = "written";

/// The 4th byte of each color is unused upstream (inconsistently 0/255),
/// so equality and hashing skip it.
#[derive(Clone, Copy, Debug, Default)]
pub struct ThemeWireColor {
    pub solid: [u8; 4],
    pub select: [u8; 4],
    pub active: [u8; 4],
    pub flag: u8,
}
impl PartialEq for ThemeWireColor {
    fn eq(&self, other: &Self) -> bool {
        self.solid[..3] == other.solid[..3]
            && self.select[..3] == other.select[..3]
            && self.active[..3] == other.active[..3]
            && self.flag == other.flag
    }
}
impl Eq for ThemeWireColor {}

/// 0 = default, >0 = theme palette entry (1-based), -1 = custom.
#[derive(Clone, Copy, Debug)]
pub struct BoneColor {
    pub palette_index: i8,
    pub custom: ThemeWireColor,
}
impl Default for BoneColor {
    fn default() -> Self { Self { palette_index: 0, custom: ThemeWireColor::default() } }
}
impl BoneColor {
    pub fn new() -> Self { Self::default() }
    pub fn effective_color<'a>(&'a self, theme: &'a [ThemeWireColor]) -> Option<&'a ThemeWireColor> {
        match self.palette_index {
            0 => None,
            i if i < 0 => Some(&self.custom),
            i => theme.get((i - 1) as usize),
        }
    }
    pub fn hash(&self) -> u64 {
        fn mix(mut h: u64, v: u64) -> u64 {
            for b in v.to_le_bytes() {
                h ^= b as u64;
                h = h.wrapping_mul(0x100_0000_01b3);
            }
            h
        }
        let seed = 0xcbf2_9ce4_8422_2325u64;
        if self.palette_index >= 0 {
            return mix(seed, self.palette_index as u64);
        }
        let mut h = seed;
        for color in [&self.custom.solid, &self.custom.select, &self.custom.active] {
            for &b in &color[..3] { h = mix(h, b as u64); }
        }
        mix(h, self.custom.flag as u64)
    }
}
impl PartialEq for BoneColor {
    fn eq(&self, other: &Self) -> bool {
        self.palette_index == other.palette_index
            && (self.palette_index != -1 || self.custom == other.custom)
    }
}
impl Eq for BoneColor {}

/// Pose-bone color wins unless default, then the bone's color applies.
pub fn anim_bonecolor_posebone_get<'a>(
    pose_channel_color: &'a BoneColor, bone_color: &'a BoneColor,
) -> &'a BoneColor {
    if pose_channel_color.palette_index == 0 { bone_color } else { pose_channel_color }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn effective_color_cases() {
        let theme = [ThemeWireColor { solid: [9, 9, 9, 255], ..Default::default() }];
        assert!(BoneColor::default().effective_color(&theme).is_none());
        let palette = BoneColor { palette_index: 1, ..Default::default() };
        assert_eq!(palette.effective_color(&theme).unwrap().solid[0], 9);
        let mut custom = BoneColor { palette_index: -1, ..Default::default() };
        custom.custom.solid = [1, 2, 3, 0];
        assert_eq!(custom.effective_color(&theme).unwrap().solid, [1, 2, 3, 0]);
    }
    #[test]
    fn equality_and_hash_skip_unused_byte() {
        let mut a = BoneColor { palette_index: -1, ..Default::default() };
        let mut b = a;
        a.custom.solid = [10, 20, 30, 0];
        b.custom.solid = [10, 20, 30, 255];
        assert_eq!(a, b);
        assert_eq!(a.hash(), b.hash());
        b.custom.solid[0] = 11;
        assert_ne!(a, b);
        assert_eq!(BoneColor { palette_index: 3, ..a }, BoneColor { palette_index: 3, ..b });
    }
    #[test]
    fn posebone_falls_back_to_bone() {
        let bone = BoneColor { palette_index: 2, ..Default::default() };
        assert_eq!(anim_bonecolor_posebone_get(&BoneColor::default(), &bone).palette_index, 2);
        let pose = BoneColor { palette_index: 5, ..Default::default() };
        assert_eq!(anim_bonecolor_posebone_get(&pose, &bone).palette_index, 5);
    }
}
