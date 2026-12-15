//! Rust port of upstream Blender file `source/blender/blenkernel/intern/nla_test.cc`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified).
//!
//! The upstream GoogleTest cases, ported one-to-one as Rust tests. The
//! functions under test live in `nla.cc`; because each ported file is
//! self-contained, the small slice they exercise (blend recalculation,
//! clip-length helpers, strip/track list insertion and removal) is
//! duplicated here in miniature with the same semantics. Strips and
//! tracks are identified by a caller-supplied id instead of a pointer,
//! which is what the upstream index lookups effectively check.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/nla_test.cc";
pub const ORIGINAL_LINES: u32 = 196;
pub const STATUS: &str = "written";

/// Minimal strip: only the fields the tests touch.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct NlaStrip {
    pub id: u32,
    pub start: f32,
    pub end: f32,
    pub actstart: f32,
    pub actend: f32,
    pub blendin: f32,
    pub blendout: f32,
}

impl NlaStrip {
    pub fn new(id: u32, start: f32, end: f32) -> Self {
        Self { id, start, end, ..Self::default() }
    }
}

/// Minimal track: an ordered strip list.
#[derive(Clone, Debug, Default)]
pub struct NlaTrack {
    pub id: u32,
    pub strips: Vec<NlaStrip>,
}

/// Animation data reduced to its track list.
#[derive(Clone, Debug, Default)]
pub struct AnimData {
    pub nla_tracks: Vec<NlaTrack>,
}

/// Clamp blend-in/out so their sum fits the strip length; blend-in
/// gives way first (upstream `BKE_nlastrip_recalculate_blend`).
pub fn nlastrip_recalculate_blend(strip: &mut NlaStrip) {
    if strip.blendin == 0.0 && strip.blendout == 0.0 {
        return;
    }
    let strip_len = f64::from(strip.end - strip.start);
    let mut blend_in = f64::from(strip.blendin);
    let mut blend_out = f64::from(strip.blendout);
    let blend_in_max = (strip_len - blend_out).max(0.0);
    blend_in = blend_in.clamp(0.0, blend_in_max);
    blend_out = blend_out.clamp(0.0, strip_len - blend_in);
    strip.blendin = blend_in as f32;
    strip.blendout = blend_out as f32;
}

/// Action-clip length, never zero (upstream
/// `BKE_nla_clip_length_get_nonzero`).
pub fn nla_clip_length_get_nonzero(strip: &NlaStrip) -> f32 {
    if strip.actend <= strip.actstart {
        1.0
    } else {
        strip.actend - strip.actstart
    }
}

/// Push `actend` out to a unit length when the clip is empty
/// (upstream `BKE_nla_clip_length_ensure_nonzero`).
pub fn nla_clip_length_ensure_nonzero(actstart: f32, actend: &mut f32) {
    if *actend <= actstart {
        *actend = actstart + 1.0;
    }
}

/// Whether `[start, end]` fits between the existing (sorted) strips
/// without overlap (upstream `BKE_nlastrips_has_space`).
pub fn nlastrips_has_space(strips: &[NlaStrip], start: f32, end: f32) -> bool {
    if start == end {
        return false;
    }
    let (start, end) = if start > end { (end, start) } else { (start, end) };
    for strip in strips {
        if strip.start >= end {
            return true;
        }
        if strip.end > start || strip.end > end {
            return false;
        }
    }
    true
}

/// Insert a strip in start order if it fits; `None` is the upstream
/// null strip (upstream `BKE_nlastrips_add_strip`).
pub fn nlastrips_add_strip(strips: &mut Vec<NlaStrip>, strip: Option<NlaStrip>) -> bool {
    let Some(strip) = strip else { return false };
    if !nlastrips_has_space(strips, strip.start, strip.end) {
        return false;
    }
    let pos = strips.iter().position(|s| s.start >= strip.start).unwrap_or(strips.len());
    strips.insert(pos, strip);
    true
}

/// Remove the strip with `strip_id` from a track
/// (upstream `BKE_nlatrack_remove_strip`).
pub fn nlatrack_remove_strip(track: &mut NlaTrack, strip_id: u32) {
    track.strips.retain(|s| s.id != strip_id);
}

/// Index of a strip id in a list, or -1 (upstream `BLI_findindex`).
pub fn find_strip_index(strips: &[NlaStrip], strip_id: u32) -> i32 {
    strips.iter().position(|s| s.id == strip_id).map_or(-1, |i| i as i32)
}

/// Index of a track id in a list, or -1.
pub fn find_track_index(tracks: &[NlaTrack], track_id: u32) -> i32 {
    tracks.iter().position(|t| t.id == track_id).map_or(-1, |i| i as i32)
}

static NEXT_TRACK_ID: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(1);

fn new_track() -> NlaTrack {
    let id = NEXT_TRACK_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    NlaTrack { id, strips: Vec::new() }
}

/// Append a fresh track, returning its id
/// (upstream `BKE_nlatrack_new_tail`).
pub fn nlatrack_new_tail(tracks: &mut Vec<NlaTrack>) -> u32 {
    let track = new_track();
    let id = track.id;
    tracks.push(track);
    id
}

/// Prepend a fresh track, returning its id
/// (upstream `BKE_nlatrack_new_head`).
pub fn nlatrack_new_head(tracks: &mut Vec<NlaTrack>) -> u32 {
    let track = new_track();
    let id = track.id;
    tracks.insert(0, track);
    id
}

/// Remove (and drop) a track (upstream `BKE_nlatrack_remove_and_free`).
pub fn nlatrack_remove_and_free(tracks: &mut Vec<NlaTrack>, track_id: u32) {
    tracks.retain(|t| t.id != track_id);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recalculate_blend() {
        let mut strip = NlaStrip { blendin: 4.0, blendout: 5.0, start: 1.0, end: 10.0, ..Default::default() };
        // Growing the strip leaves both blends alone.
        strip.end = 20.0;
        nlastrip_recalculate_blend(&mut strip);
        assert_eq!(strip.blendin, 4.0);
        assert_eq!(strip.blendout, 5.0);
        // Shrinking eats into blend-in before blend-out.
        strip.end = 7.0;
        nlastrip_recalculate_blend(&mut strip);
        assert_eq!(strip.blendin, 1.0);
        assert_eq!(strip.blendout, 5.0);
        // Shrinking to almost nothing squeezes both.
        strip.end = 1.1;
        nlastrip_recalculate_blend(&mut strip);
        assert_eq!(strip.blendin, 0.0);
        assert!((strip.blendout - 0.1).abs() < 1e-6);
    }

    #[test]
    fn add_strip() {
        let mut strips = vec![NlaStrip::new(1, 0.0, 10.0)];
        // No null strips.
        assert!(!nlastrips_add_strip(&mut strips, None));
        // No overlapping strips.
        assert!(!nlastrips_add_strip(&mut strips, Some(NlaStrip::new(2, 5.0, 10.0))));
        // A strip in free space is accepted.
        assert!(nlastrips_add_strip(&mut strips, Some(NlaStrip::new(2, 15.0, 20.0))));
        assert_eq!(strips.len(), 2);
    }

    #[test]
    fn clip_length_get_nonzero() {
        let mut strip = NlaStrip::default();
        strip.actstart = 2.0;
        strip.actend = 4.0;
        assert_eq!(nla_clip_length_get_nonzero(&strip), 2.0);
        strip.actend = 3.0;
        assert_eq!(nla_clip_length_get_nonzero(&strip), 1.0);
        strip.actend = 2.0625;
        assert_eq!(nla_clip_length_get_nonzero(&strip), 0.0625);
        strip.actend = 2.0;
        assert_eq!(nla_clip_length_get_nonzero(&strip), 1.0);
    }

    #[test]
    fn clip_length_ensure_nonzero() {
        let check = |start: f32, end: f32| {
            let mut end = end;
            nla_clip_length_ensure_nonzero(start, &mut end);
            end
        };
        assert_eq!(check(2.0, 4.0), 4.0);
        assert_eq!(check(2.0, 3.0), 3.0);
        assert_eq!(check(2.0, 2.0625), 2.0625);
        assert_eq!(check(2.0, 2.0), 3.0);
    }

    #[test]
    fn track_remove_strip() {
        let mut strips = Vec::new();
        assert!(nlastrips_add_strip(&mut strips, Some(NlaStrip::new(1, 0.0, 10.0))));
        assert!(nlastrips_add_strip(&mut strips, Some(NlaStrip::new(2, 11.0, 20.0))));
        let mut track = NlaTrack { id: 1, strips };
        assert_eq!(track.strips.len(), 2);
        nlatrack_remove_strip(&mut track, 2);
        assert_eq!(track.strips.len(), 1);
        assert_eq!(find_strip_index(&track.strips, 2), -1);
    }

    #[test]
    fn track_remove_and_free() {
        let mut adt = AnimData::default();
        let track1 = nlatrack_new_tail(&mut adt.nla_tracks);
        let track2 = nlatrack_new_tail(&mut adt.nla_tracks);
        assert_eq!(adt.nla_tracks.len(), 2);
        nlatrack_remove_and_free(&mut adt.nla_tracks, track2);
        assert_eq!(adt.nla_tracks.len(), 1);
        assert_eq!(find_track_index(&adt.nla_tracks, track2), -1);
        nlatrack_remove_and_free(&mut adt.nla_tracks, track1);
        assert_eq!(adt.nla_tracks.len(), 0);
        assert_eq!(find_track_index(&adt.nla_tracks, track1), -1);
    }

    #[test]
    fn track_new_tail() {
        let mut adt = AnimData::default();
        let track_b = nlatrack_new_tail(&mut adt.nla_tracks);
        let track_a = nlatrack_new_tail(&mut adt.nla_tracks);
        assert_eq!(find_track_index(&adt.nla_tracks, track_a), 1);
        assert_eq!(find_track_index(&adt.nla_tracks, track_b), 0);
        nlatrack_remove_and_free(&mut adt.nla_tracks, track_a);
        nlatrack_remove_and_free(&mut adt.nla_tracks, track_b);
    }

    #[test]
    fn track_new_head() {
        let mut adt = AnimData::default();
        let track_b = nlatrack_new_head(&mut adt.nla_tracks);
        let track_a = nlatrack_new_head(&mut adt.nla_tracks);
        assert_eq!(find_track_index(&adt.nla_tracks, track_a), 0);
        assert_eq!(find_track_index(&adt.nla_tracks, track_b), 1);
        nlatrack_remove_and_free(&mut adt.nla_tracks, track_a);
        nlatrack_remove_and_free(&mut adt.nla_tracks, track_b);
    }
}
