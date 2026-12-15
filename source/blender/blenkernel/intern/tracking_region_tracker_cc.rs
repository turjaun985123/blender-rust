//! Region tracking glue: extract grayscale search patches, configure
//! tracker options from track settings, and refine a marker against
//! its reference frame.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/tracking_region_tracker.cc";
pub const ORIGINAL_LINES: u32 = 381;
pub const STATUS: &str =
    "written-partial: libmv ESM/affine/homography region tracker replaced by local \
     brute-force normalized-cross-correlation translation kernel (motion models beyond \
     translation not warped); ImBuf/MovieClip frame fetching replaced by caller-supplied frames";

pub const MARKER_DISABLED: i32 = 1 << 0;
pub const MARKER_TRACKED: i32 = 1 << 1;
pub const TRACK_ALGORITHM_FLAG_USE_BRUTE: i32 = 1 << 0;
pub const TRACK_ALGORITHM_FLAG_USE_NORMALIZATION: i32 = 1 << 2;
pub const TRACK_ALGORITHM_FLAG_USE_MASK: i32 = 1 << 3;
pub const TRACK_MATCH_KEYFRAME: i16 = 0;
pub const TRACK_MATCH_PREVIOUS_FRAME: i16 = 1;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Marker {
    pub pos: [f32; 2],
    pub pattern_corners: [[f32; 2]; 4],
    pub search_min: [f32; 2],
    pub search_max: [f32; 2],
    pub framenr: i32,
    pub flag: i32,
}

#[derive(Clone, Debug)]
pub struct Track {
    pub name: String,
    pub markers: Vec<Marker>,
    pub motion_model: i16,
    pub algorithm_flag: i32,
    pub minimum_correlation: f32,
    pub pattern_match: i16,
}

impl Track {
    pub fn marker_get(&self, framenr: i32) -> Option<&Marker> {
        self.markers.iter().min_by_key(|m| (m.framenr - framenr).abs())
    }
    pub fn marker_exact_mut(&mut self, framenr: i32) -> Option<&mut Marker> {
        self.markers.iter_mut().find(|m| m.framenr == framenr)
    }
}

/// Four-channel frame, float or byte storage.
#[derive(Clone, Debug)]
pub enum Frame {
    Float { width: i32, height: i32, rgba: Vec<f32> },
    Byte { width: i32, height: i32, rgba: Vec<u8> },
}

impl Frame {
    pub fn width(&self) -> i32 {
        match self {
            Frame::Float { width, .. } | Frame::Byte { width, .. } => *width,
        }
    }
    pub fn height(&self) -> i32 {
        match self {
            Frame::Float { height, .. } | Frame::Byte { height, .. } => *height,
        }
    }
}

pub fn float_rgba_to_gray(
    rgba: &[f32],
    weight_red: f32,
    weight_green: f32,
    weight_blue: f32,
) -> Vec<f32> {
    rgba.chunks_exact(4)
        .map(|p| weight_red * p[0] + weight_green * p[1] + weight_blue * p[2])
        .collect()
}

pub fn uint8_rgba_to_float_gray(
    rgba: &[u8],
    weight_red: f32,
    weight_green: f32,
    weight_blue: f32,
) -> Vec<f32> {
    rgba.chunks_exact(4)
        .map(|p| {
            (weight_red * p[0] as f32 + weight_green * p[1] as f32 + weight_blue * p[2] as f32)
                / 255.0
        })
        .collect()
}

pub fn frame_to_gray(frame: &Frame) -> Vec<f32> {
    match frame {
        Frame::Float { rgba, .. } => float_rgba_to_gray(rgba, 0.2126, 0.7152, 0.0722),
        Frame::Byte { rgba, .. } => uint8_rgba_to_float_gray(rgba, 0.2126, 0.7152, 0.0722),
    }
}

/// Grayscale crop of the marker's search window. Returns the buffer
/// plus its dimensions and the window origin in frame pixels.
pub fn track_get_search_floatbuf(
    frame: &Frame,
    marker: &Marker,
) -> Option<(Vec<f32>, i32, i32, [i32; 2])> {
    let (fw, fh) = (frame.width(), frame.height());
    if fw <= 0 || fh <= 0 {
        return None;
    }
    let gray = frame_to_gray(frame);
    let min_x = ((marker.pos[0] + marker.search_min[0]) * fw as f32).floor() as i32;
    let min_y = ((marker.pos[1] + marker.search_min[1]) * fh as f32).floor() as i32;
    let max_x = ((marker.pos[0] + marker.search_max[0]) * fw as f32).ceil() as i32;
    let max_y = ((marker.pos[1] + marker.search_max[1]) * fh as f32).ceil() as i32;
    let width = (max_x - min_x).max(0);
    let height = (max_y - min_y).max(0);
    if width == 0 || height == 0 {
        return None;
    }
    let mut out = vec![0.0f32; (width * height) as usize];
    for y in 0..height {
        for x in 0..width {
            let sx = min_x + x;
            let sy = min_y + y;
            if sx >= 0 && sx < fw && sy >= 0 && sy < fh {
                out[(y * width + x) as usize] = gray[(sy * fw + sx) as usize];
            }
        }
    }
    Some((out, width, height, [min_x, min_y]))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrackDirection {
    Forward,
    Backward,
}

#[derive(Clone, Debug)]
pub struct TrackRegionOptions {
    pub direction: TrackDirection,
    pub motion_model: i16,
    pub use_brute: bool,
    pub use_normalization: bool,
    pub num_iterations: i32,
    pub minimum_correlation: f32,
    pub sigma: f64,
    pub image1_mask: Option<Vec<f32>>,
}

pub fn tracking_configure_tracker(
    track: &Track,
    mask: Option<Vec<f32>>,
    is_backwards: bool,
) -> TrackRegionOptions {
    TrackRegionOptions {
        direction: if is_backwards {
            TrackDirection::Backward
        } else {
            TrackDirection::Forward
        },
        motion_model: track.motion_model,
        use_brute: track.algorithm_flag & TRACK_ALGORITHM_FLAG_USE_BRUTE != 0,
        use_normalization: track.algorithm_flag & TRACK_ALGORITHM_FLAG_USE_NORMALIZATION != 0,
        num_iterations: 50,
        minimum_correlation: track.minimum_correlation,
        sigma: 0.9,
        image1_mask: if track.algorithm_flag & TRACK_ALGORITHM_FLAG_USE_MASK != 0 {
            mask
        } else {
            None
        },
    }
}

/// Marker coordinates in search-window pixels: four pattern corners
/// then the center, with the half-pixel center convention.
pub fn marker_coords_for_tracking(
    frame_width: i32,
    frame_height: i32,
    marker: &Marker,
) -> ([f64; 5], [f64; 5]) {
    let origin = [
        ((marker.pos[0] + marker.search_min[0]) * frame_width as f32) as i32 as f32,
        ((marker.pos[1] + marker.search_min[1]) * frame_height as f32) as i32 as f32,
    ];
    let mut xs = [0.0f64; 5];
    let mut ys = [0.0f64; 5];
    for i in 0..4 {
        xs[i] = ((marker.pos[0] + marker.pattern_corners[i][0]) * frame_width as f32
            - origin[0]
            - 0.5) as f64;
        ys[i] = ((marker.pos[1] + marker.pattern_corners[i][1]) * frame_height as f32
            - origin[1]
            - 0.5) as f64;
    }
    xs[4] = (marker.pos[0] * frame_width as f32 - origin[0] - 0.5) as f64;
    ys[4] = (marker.pos[1] * frame_height as f32 - origin[1] - 0.5) as f64;
    (xs, ys)
}

/// Inverse of [`marker_coords_for_tracking`]: shift corners and
/// center by the tracked delta.
pub fn set_marker_coords_from_tracking(
    frame_width: i32,
    frame_height: i32,
    marker: &mut Marker,
    search_pixel_x: &[f64; 5],
    search_pixel_y: &[f64; 5],
) {
    let origin = [
        ((marker.pos[0] + marker.search_min[0]) * frame_width as f32) as i32 as f32,
        ((marker.pos[1] + marker.search_min[1]) * frame_height as f32) as i32 as f32,
    ];
    let to_unified = |sx: f64, sy: f64| -> [f32; 2] {
        [
            (sx as f32 + 0.5 + origin[0]) / frame_width as f32 - marker.pos[0],
            (sy as f32 + 0.5 + origin[1]) / frame_height as f32 - marker.pos[1],
        ]
    };
    for i in 0..4 {
        marker.pattern_corners[i] = to_unified(search_pixel_x[i], search_pixel_y[i]);
    }
    let delta = to_unified(search_pixel_x[4], search_pixel_y[4]);
    for corner in marker.pattern_corners.iter_mut() {
        corner[0] -= delta[0];
        corner[1] -= delta[1];
    }
    marker.pos[0] += delta[0];
    marker.pos[1] += delta[1];
}

/// Normalized cross-correlation of the reference pattern placed at
/// integer offset `(ox, oy)` inside the destination patch. Pattern
/// bounds are given in reference-patch pixels.
#[allow(clippy::too_many_arguments)]
fn ncc_at(
    reference: &[f32],
    ref_w: i32,
    destination: &[f32],
    dst_w: i32,
    dst_h: i32,
    pat_min: [i32; 2],
    pat_max: [i32; 2],
    offset: [i32; 2],
    mask: Option<&[f32]>,
    normalize: bool,
) -> Option<f32> {
    let (mut sr, mut sd, mut srr, mut sdd, mut srd, mut n) =
        (0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64);
    for y in pat_min[1]..pat_max[1] {
        for x in pat_min[0]..pat_max[0] {
            let dx = x + offset[0];
            let dy = y + offset[1];
            if dx < 0 || dy < 0 || dx >= dst_w || dy >= dst_h {
                return None;
            }
            let w = mask
                .and_then(|m| m.get((y * ref_w + x) as usize).copied())
                .unwrap_or(1.0) as f64;
            if w <= 0.0 {
                continue;
            }
            let r = reference[(y * ref_w + x) as usize] as f64;
            let d = destination[(dy * dst_w + dx) as usize] as f64;
            sr += w * r;
            sd += w * d;
            srr += w * r * r;
            sdd += w * d * d;
            srd += w * r * d;
            n += w;
        }
    }
    if n < 4.0 {
        return None;
    }
    if normalize {
        let cov = srd - sr * sd / n;
        let var_r = srr - sr * sr / n;
        let var_d = sdd - sd * sd / n;
        if var_r <= 1e-12 || var_d <= 1e-12 {
            return Some(0.0);
        }
        Some((cov / (var_r.sqrt() * var_d.sqrt())) as f32)
    } else {
        // Unnormalized: negative mean squared difference mapped to a
        // correlation-like score in (-inf, 1].
        let mse = (srr - 2.0 * srd + sdd) / n;
        Some((1.0 - mse) as f32)
    }
}

/// Track the reference pattern into the destination frame by brute
/// force over integer offsets, then refine the peak to sub-pixel
/// with a parabola fit on each axis. On success the destination
/// marker coordinates are updated in place.
#[allow(clippy::too_many_arguments)]
pub fn configure_and_run_tracker(
    destination: &Frame,
    track: &Track,
    reference_marker: &Marker,
    marker: &Marker,
    reference_search: &[f32],
    reference_search_width: i32,
    reference_search_height: i32,
    mask: Option<Vec<f32>>,
    is_backward: bool,
) -> Option<([f64; 5], [f64; 5], f32)> {
    let options = tracking_configure_tracker(track, mask, is_backward);
    let (fw, fh) = (destination.width(), destination.height());
    let (dst_patch, dst_w, dst_h, _) = track_get_search_floatbuf(destination, marker)?;
    if reference_search.is_empty() || reference_search_width <= 0 {
        return None;
    }
    let (src_x, src_y) = marker_coords_for_tracking(fw, fh, reference_marker);
    let (mut dst_x, mut dst_y) = marker_coords_for_tracking(fw, fh, marker);

    // Pattern bounds inside the reference patch.
    let pat_min = [
        src_x[..4].iter().fold(f64::INFINITY, |a, &b| a.min(b)).floor() as i32,
        src_y[..4].iter().fold(f64::INFINITY, |a, &b| a.min(b)).floor() as i32,
    ];
    let pat_max = [
        src_x[..4].iter().fold(f64::NEG_INFINITY, |a, &b| a.max(b)).ceil() as i32 + 1,
        src_y[..4].iter().fold(f64::NEG_INFINITY, |a, &b| a.max(b)).ceil() as i32 + 1,
    ];
    let pat_min = [pat_min[0].max(0), pat_min[1].max(0)];
    let pat_max = [
        pat_max[0].min(reference_search_width),
        pat_max[1].min(reference_search_height),
    ];
    if pat_max[0] - pat_min[0] < 2 || pat_max[1] - pat_min[1] < 2 {
        return None;
    }

    // Search offsets that keep the pattern inside the destination.
    let mut best: Option<(f32, [i32; 2])> = None;
    for oy in (-pat_min[1])..=(dst_h - pat_max[1]) {
        for ox in (-pat_min[0])..=(dst_w - pat_max[0]) {
            if let Some(score) = ncc_at(
                reference_search,
                reference_search_width,
                &dst_patch,
                dst_w,
                dst_h,
                pat_min,
                pat_max,
                [ox, oy],
                options.image1_mask.as_deref(),
                true,
            ) {
                if best.map_or(true, |(b, _)| score > b) {
                    best = Some((score, [ox, oy]));
                }
            }
        }
    }
    let (correlation, offset) = best?;
    if correlation < options.minimum_correlation {
        return None;
    }

    // Sub-pixel parabola refinement around the integer peak.
    let score_at = |ox: i32, oy: i32| {
        ncc_at(
            reference_search,
            reference_search_width,
            &dst_patch,
            dst_w,
            dst_h,
            pat_min,
            pat_max,
            [ox, oy],
            options.image1_mask.as_deref(),
            true,
        )
        .unwrap_or(correlation)
    };
    let parabola = |minus: f32, center: f32, plus: f32| -> f64 {
        let denom = minus - 2.0 * center + plus;
        if denom.abs() < 1e-9 {
            0.0
        } else {
            (0.5 * (minus - plus) / denom).clamp(-1.0, 1.0) as f64
        }
    };
    let sub_x = parabola(
        score_at(offset[0] - 1, offset[1]),
        correlation,
        score_at(offset[0] + 1, offset[1]),
    );
    let sub_y = parabola(
        score_at(offset[0], offset[1] - 1),
        correlation,
        score_at(offset[0], offset[1] + 1),
    );

    // The destination patch origin differs from the reference patch
    // origin by the markers' search-window placement; the tracked
    // shift relative to the initial guess is what we report.
    // Tracked center sits at the reference center plus the winning
    // offset inside the destination patch; report the delta from
    // the initial guess.
    let shift_x = src_x[4] + offset[0] as f64 + sub_x - dst_x[4];
    let shift_y = src_y[4] + offset[1] as f64 + sub_y - dst_y[4];
    for i in 0..5 {
        dst_x[i] += shift_x;
        dst_y[i] += shift_y;
    }
    Some((dst_x, dst_y, correlation))
}

/// Frame of the nearest enabled neighbour marker in the tracking
/// direction, used as the refine reference.
pub fn refine_marker_reference_frame_get(
    track: &Track,
    marker_framenr: i32,
    backwards: bool,
) -> Option<i32> {
    let index = track.markers.iter().position(|m| m.framenr == marker_framenr)?;
    let step: isize = if backwards { 1 } else { -1 };
    let mut i = index as isize + step;
    while i >= 0 && (i as usize) < track.markers.len() {
        let m = &track.markers[i as usize];
        if m.flag & MARKER_DISABLED == 0 {
            return Some(m.framenr);
        }
        i += step;
    }
    None
}

/// Keyframed marker search: walk away from the current frame until
/// a non-tracked (keyframed) enabled marker, falling back to the
/// segment edge.
pub fn get_keyframed_marker(track: &Track, current_frame: i32, backwards: bool) -> Option<Marker> {
    let start = track
        .markers
        .iter()
        .enumerate()
        .min_by_key(|(_, m)| (m.framenr - current_frame).abs())
        .map(|(i, _)| i)?;
    let step: isize = if backwards { 1 } else { -1 };
    let mut fallback: Option<Marker> = None;
    let mut i = start as isize;
    while i >= 0 && (i as usize) < track.markers.len() {
        let cur = &track.markers[i as usize];
        let next_i = i + step;
        let next = if next_i >= 0 && (next_i as usize) < track.markers.len() {
            Some(&track.markers[next_i as usize])
        } else {
            None
        };
        if cur.flag & MARKER_DISABLED == 0 {
            if fallback.is_none()
                && (next.is_none() || next.unwrap().flag & MARKER_DISABLED != 0)
            {
                fallback = Some(*cur);
            }
            if cur.flag & MARKER_TRACKED == 0 {
                return Some(*cur);
            }
        }
        i = next_i;
    }
    fallback
}

/// Refine one marker in place. `frame_for` supplies frames by clip
/// frame number; `mask_for` supplies an optional pattern mask.
pub fn tracking_refine_marker<F, M>(
    track: &mut Track,
    marker_framenr: i32,
    backwards: bool,
    mut frame_for: F,
    mask_for: M,
) -> bool
where
    F: FnMut(i32) -> Option<Frame>,
    M: Fn(&Track, &Marker) -> Option<Vec<f32>>,
{
    let Some(marker) = track.markers.iter().find(|m| m.framenr == marker_framenr).copied()
    else {
        return false;
    };
    let Some(reference_framenr) =
        refine_marker_reference_frame_get(track, marker_framenr, backwards)
    else {
        return false;
    };
    let reference_marker = if track.pattern_match == TRACK_MATCH_KEYFRAME {
        match get_keyframed_marker(track, reference_framenr, backwards) {
            Some(m) => m,
            None => return false,
        }
    } else {
        match track.marker_get(reference_framenr) {
            Some(m) => *m,
            None => return false,
        }
    };
    if reference_marker.framenr == marker.framenr {
        return false;
    }
    let Some(reference_frame) = frame_for(reference_marker.framenr) else {
        return false;
    };
    let Some(destination_frame) = frame_for(marker.framenr) else {
        return false;
    };
    let Some((search_area, search_w, search_h, _)) =
        track_get_search_floatbuf(&reference_frame, &reference_marker)
    else {
        return false;
    };
    let mask = if track.algorithm_flag & TRACK_ALGORITHM_FLAG_USE_MASK != 0 {
        mask_for(track, &marker)
    } else {
        None
    };
    let track_snapshot = track.clone();
    let Some((dst_x, dst_y, _correlation)) = configure_and_run_tracker(
        &destination_frame,
        &track_snapshot,
        &reference_marker,
        &marker,
        &search_area,
        search_w,
        search_h,
        mask,
        backwards,
    ) else {
        return false;
    };
    let (fw, fh) = (destination_frame.width(), destination_frame.height());
    if let Some(m) = track.marker_exact_mut(marker_framenr) {
        set_marker_coords_from_tracking(fw, fh, m, &dst_x, &dst_y);
        m.flag |= MARKER_TRACKED;
        true
    } else {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn marker_at(pos: [f32; 2], framenr: i32) -> Marker {
        Marker {
            pos,
            pattern_corners: [[-0.05, -0.05], [0.05, -0.05], [0.05, 0.05], [-0.05, 0.05]],
            search_min: [-0.15, -0.15],
            search_max: [0.15, 0.15],
            framenr,
            flag: 0,
        }
    }

    fn frame_with_square(cx: i32, cy: i32) -> Frame {
        let (w, h) = (100i32, 100i32);
        let mut rgba = vec![0.0f32; (w * h * 4) as usize];
        for y in cy - 4..cy + 4 {
            for x in cx - 4..cx + 4 {
                let i = ((y * w + x) * 4) as usize;
                rgba[i] = 1.0;
                rgba[i + 1] = 1.0;
                rgba[i + 2] = 1.0;
                rgba[i + 3] = 1.0;
            }
        }
        Frame::Float { width: w, height: h, rgba }
    }

    #[test]
    fn gray_conversion_weights() {
        let gray = float_rgba_to_gray(&[1.0, 0.0, 0.0, 1.0], 0.2126, 0.7152, 0.0722);
        assert!((gray[0] - 0.2126).abs() < 1e-6);
        let gray = uint8_rgba_to_float_gray(&[255, 255, 255, 255], 0.2126, 0.7152, 0.0722);
        assert!((gray[0] - 1.0).abs() < 1e-6);
    }

    #[test]
    fn configure_options_from_track() {
        let track = Track {
            name: "T".into(),
            markers: vec![],
            motion_model: 3,
            algorithm_flag: TRACK_ALGORITHM_FLAG_USE_BRUTE,
            minimum_correlation: 0.8,
            pattern_match: TRACK_MATCH_KEYFRAME,
        };
        let opts = tracking_configure_tracker(&track, Some(vec![1.0]), true);
        assert_eq!(opts.direction, TrackDirection::Backward);
        assert!(opts.use_brute);
        assert_eq!(opts.num_iterations, 50);
        assert!(opts.image1_mask.is_none());
    }

    #[test]
    fn refine_follows_moved_square() {
        let mut track = Track {
            name: "T".into(),
            markers: vec![marker_at([0.5, 0.5], 1), marker_at([0.5, 0.5], 2)],
            motion_model: 0,
            algorithm_flag: TRACK_ALGORITHM_FLAG_USE_BRUTE
                | TRACK_ALGORITHM_FLAG_USE_NORMALIZATION,
            minimum_correlation: 0.5,
            pattern_match: TRACK_MATCH_PREVIOUS_FRAME,
        };
        let ok = tracking_refine_marker(
            &mut track,
            2,
            false,
            |frame| match frame {
                1 => Some(frame_with_square(50, 50)),
                2 => Some(frame_with_square(55, 48)),
                _ => None,
            },
            |_, _| None,
        );
        assert!(ok);
        let m = &track.markers[1];
        assert!((m.pos[0] - 0.55).abs() < 0.02, "pos {:?}", m.pos);
        assert!((m.pos[1] - 0.48).abs() < 0.02, "pos {:?}", m.pos);
        assert_eq!(m.flag & MARKER_TRACKED, MARKER_TRACKED);
    }
}
