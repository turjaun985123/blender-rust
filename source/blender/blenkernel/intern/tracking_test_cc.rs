//! Unit tests for marker lookup and interpolation: a self-contained
//! fixture plus the scenarios the upstream gtest suite exercises.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/tracking_test.cc";
pub const ORIGINAL_LINES: u32 = 213;
pub const STATUS: &str = "written";

pub const MARKER_DISABLED: i32 = 1 << 0;
pub const MARKER_TRACKED: i32 = 1 << 1;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Marker {
    pub pos: [f32; 2],
    pub pattern_corners: [[f32; 2]; 4],
    pub search_min: [f32; 2],
    pub search_max: [f32; 2],
    pub framenr: i32,
    pub flag: i32,
}

#[derive(Clone, Debug, Default)]
pub struct Track {
    pub markers: Vec<Marker>,
}

impl Track {
    pub fn add_marker(&mut self, framenr: i32, pos: [f32; 2], flag: i32) {
        let marker = Marker { pos, framenr, flag, ..Marker::default() };
        match self.markers.binary_search_by_key(&framenr, |m| m.framenr) {
            Ok(i) => self.markers[i] = marker,
            Err(i) => self.markers.insert(i, marker),
        }
    }

    /// Closest marker; between frames this lands on the marker at or
    /// before the requested frame, matching the upstream search.
    pub fn marker_get(&self, framenr: i32) -> Option<&Marker> {
        if self.markers.is_empty() {
            return None;
        }
        let idx = match self.markers.binary_search_by_key(&framenr, |m| m.framenr) {
            Ok(i) => i,
            Err(0) => 0,
            Err(i) if i >= self.markers.len() => self.markers.len() - 1,
            Err(i) => i - 1,
        };
        Some(&self.markers[idx])
    }

    pub fn marker_get_exact(&self, framenr: i32) -> Option<&Marker> {
        self.marker_get(framenr).filter(|m| m.framenr == framenr)
    }

    fn usable_from(&self, start: usize, step: isize) -> Option<&Marker> {
        let mut i = start as isize;
        while i >= 0 && (i as usize) < self.markers.len() {
            let m = &self.markers[i as usize];
            if m.flag & MARKER_DISABLED == 0 {
                return Some(m);
            }
            i += step;
        }
        None
    }

    pub fn marker_get_interpolated(&self, framenr: i32) -> Option<Marker> {
        let closest = self.marker_get(framenr)?;
        if closest.framenr == framenr && closest.flag & MARKER_DISABLED == 0 {
            return Some(*closest);
        }
        let closest_index = self.markers.iter().position(|m| m.framenr == closest.framenr)?;
        let left = self.usable_from(closest_index, -1)?;
        let right = self.usable_from(closest_index + 1, 1)?;
        if left.framenr == right.framenr {
            return Some(*left);
        }
        let factor = (framenr - left.framenr) as f32 / (right.framenr - left.framenr) as f32;
        let lerp2 = |a: [f32; 2], b: [f32; 2]| {
            [a[0] + (b[0] - a[0]) * factor, a[1] + (b[1] - a[1]) * factor]
        };
        let mut out = Marker {
            pos: lerp2(left.pos, right.pos),
            search_min: lerp2(left.search_min, right.search_min),
            search_max: lerp2(left.search_max, right.search_max),
            framenr,
            flag: 0,
            ..Marker::default()
        };
        for i in 0..4 {
            out.pattern_corners[i] = lerp2(left.pattern_corners[i], right.pattern_corners[i]);
        }
        if framenr == left.framenr {
            out.flag = left.flag;
        } else if framenr == right.framenr {
            out.flag = right.flag;
        }
        Some(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn track_with(markers: &[(i32, [f32; 2], i32)]) -> Track {
        let mut track = Track::default();
        for &(frame, pos, flag) in markers {
            track.add_marker(frame, pos, flag);
        }
        track
    }

    fn assert_pos(marker: &Marker, expected: [f32; 2]) {
        assert!((marker.pos[0] - expected[0]).abs() < 1e-6, "{:?}", marker.pos);
        assert!((marker.pos[1] - expected[1]).abs() < 1e-6, "{:?}", marker.pos);
    }

    #[test]
    fn marker_get_exact_and_closest() {
        let track = track_with(&[(1, [1.0, 5.0], 0), (10, [2.0, 1.0], 0)]);
        assert_pos(track.marker_get_exact(1).unwrap(), [1.0, 5.0]);
        assert_pos(track.marker_get_exact(10).unwrap(), [2.0, 1.0]);
        assert!(track.marker_get_exact(4).is_none());
        assert_eq!(track.marker_get(4).unwrap().framenr, 1);
        assert_eq!(track.marker_get(-5).unwrap().framenr, 1);
        assert_eq!(track.marker_get(99).unwrap().framenr, 10);
    }

    #[test]
    fn marker_get_interpolated_positions() {
        let track = track_with(&[(1, [1.0, 5.0], 0), (10, [2.0, 1.0], 0)]);
        let m = track.marker_get_interpolated(1).unwrap();
        assert_eq!(m.framenr, 1);
        assert_pos(&m, [1.0, 5.0]);
        let m = track.marker_get_interpolated(10).unwrap();
        assert_eq!(m.framenr, 10);
        assert_pos(&m, [2.0, 1.0]);
        let m = track.marker_get_interpolated(4).unwrap();
        assert_eq!(m.framenr, 4);
        assert_pos(&m, [1.3333333, 3.6666666]);
        let m = track.marker_get_interpolated(9).unwrap();
        assert_eq!(m.framenr, 9);
        assert_pos(&m, [1.888888, 1.4444444]);
    }

    #[test]
    fn interpolated_flag_only_at_keyframes() {
        let track = track_with(&[
            (1, [1.0, 5.0], MARKER_TRACKED),
            (10, [2.0, 1.0], MARKER_TRACKED),
        ]);
        assert_eq!(track.marker_get_interpolated(1).unwrap().flag, MARKER_TRACKED);
        assert_eq!(track.marker_get_interpolated(10).unwrap().flag, MARKER_TRACKED);
        assert_eq!(track.marker_get_interpolated(4).unwrap().flag, 0);
    }

    #[test]
    fn interpolation_skips_disabled_markers() {
        let track = track_with(&[
            (1, [0.0, 0.0], 0),
            (5, [9.0, 9.0], MARKER_DISABLED),
            (9, [8.0, 4.0], 0),
        ]);
        assert_pos(&track.marker_get_interpolated(5).unwrap(), [4.0, 2.0]);
    }

    #[test]
    fn empty_track_has_no_marker() {
        let track = Track::default();
        assert!(track.marker_get(1).is_none());
        assert!(track.marker_get_interpolated(1).is_none());
    }
}
