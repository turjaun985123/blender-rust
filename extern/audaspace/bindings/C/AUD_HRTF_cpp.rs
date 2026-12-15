//! Rust counterpart of audaspace `AUD_HRTF.cpp`
//! (Apache-2.0, © Jörg Müller; convolution builds only).
//!
//! The C++ body forwards three calls to `aud::HRTF`: create an empty
//! set, delete it, and add an impulse response read from a sound at
//! an azimuth/elevation. Here the set stores responses keyed by
//! direction and answers the query the binaural renderer makes:
//! nearest measured response(s) for a source direction, with
//! inverse-distance weighting for interpolation.

pub const ORIGINAL_PATH: &str = "extern/audaspace/bindings/C/AUD_HRTF.cpp";
pub const ORIGINAL_LINES: u32 = 50;
pub const STATUS: &str =
    "written-partial: aud::HRTF storage/interpolation internals and binaural rendering not ported; direction-keyed storage with nearest/weighted lookup provided";

/// One measured response: direction plus interleaved stereo taps
/// (left ear, right ear).
#[derive(Debug, Clone, PartialEq)]
pub struct HrtfEntry {
    pub azimuth: f32,
    pub elevation: f32,
    pub taps: Vec<f32>,
}

/// Wrap azimuth to `(-180, 180]`, clamp elevation to `[-90, 90]`.
fn normalize(azimuth: f32, elevation: f32) -> (f32, f32) {
    if !azimuth.is_finite() || !elevation.is_finite() {
        return (0.0, 0.0);
    }
    let mut az = azimuth % 360.0;
    if az > 180.0 {
        az -= 360.0;
    } else if az <= -180.0 {
        az += 360.0;
    }
    (az, elevation.clamp(-90.0, 90.0))
}

/// Angular distance in degrees (azimuth scaled by cos of elevation).
fn angular_distance(a: (f32, f32), b: (f32, f32)) -> f32 {
    let mut d_az = (a.0 - b.0).abs();
    if d_az > 180.0 {
        d_az = 360.0 - d_az;
    }
    let dx = d_az * ((a.1 + b.1) * 0.5).to_radians().cos();
    let dy = a.1 - b.1;
    (dx * dx + dy * dy).sqrt()
}

/// `AUD_HRTF` object.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Hrtf {
    entries: Vec<HrtfEntry>,
    /// Tap count shared by entries (0 until the first is added).
    length: usize,
}

impl Hrtf {
    /// `AUD_HRTF_create`.
    pub fn new() -> Self {
        Self::default()
    }

    /// `AUD_HRTF_addImpulseResponseFromSound`: `taps` are the sound's
    /// interleaved stereo samples. Adding at an existing direction
    /// replaces that entry; entries whose length differs from the
    /// first entry's are truncated/zero-padded to match, since the
    /// convolver needs uniform length.
    pub fn add_impulse_response(&mut self, taps: Vec<f32>, azimuth: f32, elevation: f32) {
        if taps.is_empty() || taps.len() % 2 != 0 {
            return;
        }
        let (azimuth, elevation) = normalize(azimuth, elevation);
        let frames = taps.len() / 2;
        if self.length == 0 {
            self.length = frames;
        }
        let mut taps = taps;
        taps.resize(self.length * 2, 0.0);
        if let Some(e) = self
            .entries
            .iter_mut()
            .find(|e| e.azimuth == azimuth && e.elevation == elevation)
        {
            e.taps = taps;
        } else {
            self.entries.push(HrtfEntry { azimuth, elevation, taps });
        }
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
    pub fn response_length(&self) -> usize {
        self.length
    }
    pub fn entries(&self) -> &[HrtfEntry] {
        &self.entries
    }

    /// Nearest measured entry to a direction, with its distance.
    pub fn nearest(&self, azimuth: f32, elevation: f32) -> Option<(&HrtfEntry, f32)> {
        let dir = normalize(azimuth, elevation);
        self.entries
            .iter()
            .map(|e| (e, angular_distance(dir, (e.azimuth, e.elevation))))
            .min_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))
    }

    /// Interpolated stereo taps for a direction: inverse-distance
    /// weighted blend of the `count` nearest entries. An exact
    /// direction match returns that entry unblended.
    pub fn interpolated_taps(&self, azimuth: f32, elevation: f32, count: usize) -> Option<Vec<f32>> {
        if self.entries.is_empty() || count == 0 {
            return None;
        }
        let dir = normalize(azimuth, elevation);
        let mut scored: Vec<(&HrtfEntry, f32)> = self
            .entries
            .iter()
            .map(|e| (e, angular_distance(dir, (e.azimuth, e.elevation))))
            .collect();
        scored.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
        if scored[0].1 < 1e-4 {
            return Some(scored[0].0.taps.clone());
        }
        let mut out = vec![0.0f32; self.length * 2];
        let mut weight_sum = 0.0f32;
        for (entry, dist) in scored.iter().take(count) {
            let w = 1.0 / (dist + 1e-3);
            weight_sum += w;
            for (o, t) in out.iter_mut().zip(entry.taps.iter()) {
                *o += w * t;
            }
        }
        if weight_sum > 0.0 {
            for o in out.iter_mut() {
                *o /= weight_sum;
            }
        }
        Some(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set() -> Hrtf {
        let mut h = Hrtf::new();
        h.add_impulse_response(vec![1.0, 1.0], 0.0, 0.0); // front
        h.add_impulse_response(vec![1.0, 0.2], 90.0, 0.0); // left
        h.add_impulse_response(vec![0.2, 1.0], -90.0, 0.0); // right
        h
    }

    #[test]
    fn add_replaces_same_direction_and_pads() {
        let mut h = set();
        h.add_impulse_response(vec![0.5, 0.5, 0.1, 0.1], 0.0, 0.0);
        assert_eq!(h.len(), 3);
        assert_eq!(h.response_length(), 1);
        assert_eq!(h.nearest(0.0, 0.0).unwrap().0.taps, vec![0.5, 0.5]);
    }

    #[test]
    fn nearest_wraps_azimuth() {
        let h = set();
        // 350 degrees is 10 degrees right of front.
        let (e, d) = h.nearest(350.0, 0.0).unwrap();
        assert_eq!(e.azimuth, 0.0);
        assert!((d - 10.0).abs() < 1e-4);
        assert_eq!(h.nearest(80.0, 0.0).unwrap().0.azimuth, 90.0);
    }

    #[test]
    fn interpolation_blends_and_exact_match_wins() {
        let h = set();
        assert_eq!(h.interpolated_taps(90.0, 0.0, 2), Some(vec![1.0, 0.2]));
        let mid = h.interpolated_taps(45.0, 0.0, 2).unwrap();
        // Halfway front/left: left ear stays 1, right ear between.
        assert!((mid[0] - 1.0).abs() < 1e-4);
        assert!(mid[1] > 0.2 && mid[1] < 1.0);
        assert_eq!(Hrtf::new().interpolated_taps(0.0, 0.0, 2), None);
    }
}
