//! Rust port of Blender's draw text-cache declarations.
//!
//! The cache itself lives in the companion translation unit; this file
//! carries the flag values and the record types crossing that boundary.

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/draw_manager_text.hh";
pub const ORIGINAL_LINES: u32 = 54;
pub const STATUS: &str = "written";

/// Coordinates are already in world space; do not apply the object matrix.
pub const DRW_TEXT_CACHE_GLOBALSPACE: i16 = 1 << 1;
/// Clip against the local clipping planes while projecting.
pub const DRW_TEXT_CACHE_LOCALCLIP: i16 = 1 << 2;
/// The caller keeps the string alive, so the cache may borrow it.
pub const DRW_TEXT_CACHE_STRING_PTR: i16 = 1 << 3;

/// Stand-in for the editor region the text is projected into.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ARegion {
    pub win_x: i32,
    pub win_y: i32,
}

/// Stand-in for the 3D view settings relevant to text drawing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct View3d {
    pub global_stats: bool,
    pub clipping_enabled: bool,
}

/// Unit settings consulted when formatting measurements.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct UnitSettings {
    /// Zero means "no unit system", i.e. plain numbers.
    pub system: i32,
    pub scale_length: f32,
    /// 2 selects radians; anything else is degrees.
    pub system_rotation: i32,
}

/// Screen x sentinel for a string that failed projection.
pub const IS_CLIPPED: i16 = 12000;

/// One queued string. Owned text is stored inline; borrowed text is
/// represented by the same owned copy in this self-contained port, with
/// `borrowed` remembering which upstream path was taken.
#[derive(Clone, Debug, PartialEq)]
pub struct ViewCachedString {
    pub vec: [f32; 3],
    pub col: [u8; 4],
    pub sco: [i16; 2],
    pub xoffs: i16,
    pub yoffs: i16,
    pub flag: i16,
    pub shadow: bool,
    pub align_center: bool,
    pub borrowed: bool,
    pub text: String,
}

impl ViewCachedString {
    pub fn color_packed(&self) -> i32 {
        i32::from_ne_bytes(self.col)
    }
    pub fn is_clipped(&self) -> bool {
        self.sco[0] == IS_CLIPPED
    }
}

/// The queue of strings waiting to be drawn.
#[derive(Clone, Debug, Default)]
pub struct DrwTextStore {
    pub cache_strings: Vec<ViewCachedString>,
}

impl DrwTextStore {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn is_empty(&self) -> bool {
        self.cache_strings.is_empty()
    }
    pub fn len(&self) -> usize {
        self.cache_strings.len()
    }
    pub fn clear(&mut self) {
        self.cache_strings.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flags_match_upstream_bits() {
        assert_eq!(DRW_TEXT_CACHE_GLOBALSPACE, 2);
        assert_eq!(DRW_TEXT_CACHE_LOCALCLIP, 4);
        assert_eq!(DRW_TEXT_CACHE_STRING_PTR, 8);
    }

    #[test]
    fn packed_color_round_trips_bytes() {
        let s = ViewCachedString {
            vec: [0.0; 3],
            col: [10, 20, 30, 255],
            sco: [IS_CLIPPED, 0],
            xoffs: 0,
            yoffs: 0,
            flag: 0,
            shadow: false,
            align_center: false,
            borrowed: false,
            text: String::new(),
        };
        assert!(s.is_clipped());
        assert_eq!(s.color_packed().to_ne_bytes(), [10, 20, 30, 255]);
    }
}
