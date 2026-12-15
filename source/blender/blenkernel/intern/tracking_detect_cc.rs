//! Feature detection glue: run a corner detector over a frame and
//! turn surviving features into new tracks, optionally filtered by
//! a grease-pencil mask layer.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/tracking_detect.cc";
pub const ORIGINAL_LINES: u32 = 178;
pub const STATUS: &str =
    "written-partial: libmv FAST/Harris detectors replaced by local Harris-response and \
     FAST-style corner kernels (no libmv); grease-pencil DNA replaced by plain stroke polylines";

pub const TRACK_SELECT: i32 = 1 << 0;

/// Detected feature in pixel coordinates (integer = pixel center).
#[derive(Clone, Copy, Debug)]
pub struct Feature {
    pub x: f64,
    pub y: f64,
    pub score: f64,
    pub size: f64,
}

#[derive(Clone, Debug, Default)]
pub struct DetectedTrack {
    pub name: String,
    pub pos: [f32; 2],
    pub framenr: i32,
    pub flag: i32,
    pub pat_flag: i32,
    pub search_flag: i32,
    pub pattern_half: [f32; 2],
    pub search_half: [f32; 2],
}

#[derive(Clone, Debug, Default)]
pub struct Stroke {
    pub points: Vec<[f32; 2]>,
}

/// Mask layer: frames of strokes; inside = inside any stroke.
#[derive(Clone, Debug, Default)]
pub struct MaskLayer {
    pub frames: Vec<Vec<Stroke>>,
}

/// Even-odd ray cast against one stroke polygon.
pub fn check_point_in_stroke(stroke: &Stroke, x: f32, y: f32) -> bool {
    let pts = &stroke.points;
    if pts.len() < 3 {
        return false;
    }
    let mut count = 0usize;
    let mut prev = pts.len() - 1;
    for i in 0..pts.len() {
        if (pts[i][1] < y && pts[prev][1] >= y) || (pts[prev][1] < y && pts[i][1] >= y) {
            let fac = (y - pts[i][1]) / (pts[prev][1] - pts[i][1]);
            if pts[i][0] + fac * (pts[prev][0] - pts[i][0]) < x {
                count += 1;
            }
        }
        prev = i;
    }
    count % 2 == 1
}

pub fn check_point_in_layer(layer: &MaskLayer, x: f32, y: f32) -> bool {
    layer.frames.iter().flatten().any(|s| check_point_in_stroke(s, x, y))
}

#[derive(Clone, Copy, Debug)]
pub enum Detector {
    Fast { min_trackness: i32 },
    Harris { threshold: f32 },
}

#[derive(Clone, Copy, Debug)]
pub struct DetectOptions {
    pub detector: Detector,
    pub margin: i32,
    pub min_distance: i32,
}

/// Four-channel frame pixels in either buffer form clips hand out.
pub enum FramePixels<'a> {
    Float(&'a [f32]),
    Byte(&'a [u8]),
}

fn to_gray(pixels: &FramePixels, width: usize, height: usize) -> Vec<f32> {
    let n = width * height;
    let mut gray = vec![0.0f32; n];
    match pixels {
        FramePixels::Float(rgba) => {
            for i in 0..n.min(rgba.len() / 4) {
                let p = &rgba[i * 4..i * 4 + 4];
                gray[i] = 0.2126 * p[0] + 0.7152 * p[1] + 0.0722 * p[2];
            }
        }
        FramePixels::Byte(rgba) => {
            for i in 0..n.min(rgba.len() / 4) {
                let p = &rgba[i * 4..i * 4 + 4];
                gray[i] =
                    (0.2126 * p[0] as f32 + 0.7152 * p[1] as f32 + 0.0722 * p[2] as f32) / 255.0;
            }
        }
    }
    gray
}

/// Harris response over a 3x3 structure tensor, k = 0.04.
fn harris_response(gray: &[f32], w: usize, h: usize, x: usize, y: usize) -> f64 {
    let at = |xx: i32, yy: i32| -> f32 {
        gray[yy.clamp(0, h as i32 - 1) as usize * w + xx.clamp(0, w as i32 - 1) as usize]
    };
    let (mut sxx, mut syy, mut sxy) = (0.0f64, 0.0f64, 0.0f64);
    for dy in -1..=1 {
        for dx in -1..=1 {
            let ix = (at(x as i32 + dx + 1, y as i32 + dy)
                - at(x as i32 + dx - 1, y as i32 + dy)) as f64;
            let iy = (at(x as i32 + dx, y as i32 + dy + 1)
                - at(x as i32 + dx, y as i32 + dy - 1)) as f64;
            sxx += ix * ix;
            syy += iy * iy;
            sxy += ix * iy;
        }
    }
    (sxx * syy - sxy * sxy) - 0.04 * (sxx + syy).powi(2)
}

/// FAST-style test: a contiguous arc of the radius-3 circle must be
/// all brighter or all darker than the center by the threshold.
fn fast_score(gray: &[f32], w: usize, x: usize, y: usize, threshold: f32) -> Option<f64> {
    const CIRCLE: [(i32, i32); 16] = [
        (0, -3), (1, -3), (2, -2), (3, -1), (3, 0), (3, 1), (2, 2), (1, 3),
        (0, 3), (-1, 3), (-2, 2), (-3, 1), (-3, 0), (-3, -1), (-2, -2), (-1, -3),
    ];
    let center = gray[y * w + x];
    let vals: Vec<f32> = CIRCLE
        .iter()
        .map(|(dx, dy)| gray[(y as i32 + dy) as usize * w + (x as i32 + dx) as usize])
        .collect();
    for sign in [1.0f32, -1.0] {
        let (mut best, mut run) = (0usize, 0usize);
        let mut weakest = f32::INFINITY;
        for i in 0..32 {
            let diff = sign * (vals[i % 16] - center);
            if diff > threshold {
                run += 1;
                weakest = weakest.min(diff);
                best = best.max(run);
            } else {
                run = 0;
            }
        }
        if best >= 9 {
            return Some(weakest as f64);
        }
    }
    None
}

/// Detect, then suppress weaker features within `min_distance` of a
/// stronger one.
pub fn detect_features(
    pixels: &FramePixels,
    width: i32,
    height: i32,
    options: &DetectOptions,
) -> Vec<Feature> {
    if width <= 0 || height <= 0 {
        return Vec::new();
    }
    let (w, h) = (width as usize, height as usize);
    let gray = to_gray(pixels, w, h);
    let margin = options.margin.max(3) as usize;
    if w <= 2 * margin || h <= 2 * margin {
        return Vec::new();
    }
    let mut features = Vec::new();
    for y in margin..h - margin {
        for x in margin..w - margin {
            let score = match options.detector {
                Detector::Harris { threshold } => {
                    let r = harris_response(&gray, w, h, x, y);
                    if r > threshold as f64 { Some(r) } else { None }
                }
                Detector::Fast { min_trackness } => {
                    fast_score(&gray, w, x, y, min_trackness as f32 / 255.0)
                }
            };
            if let Some(score) = score {
                features.push(Feature { x: x as f64, y: y as f64, score, size: 1.0 });
            }
        }
    }
    features.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap_or(std::cmp::Ordering::Equal));
    let min_d2 = (options.min_distance.max(0) as f64).powi(2);
    let mut kept: Vec<Feature> = Vec::new();
    for f in features {
        if kept.iter().all(|k| (k.x - f.x).powi(2) + (k.y - f.y).powi(2) >= min_d2) {
            kept.push(f);
        }
    }
    kept
}

/// Features to selected tracks in unified coordinates, with the
/// half-pixel center offset and optional mask filtering.
#[allow(clippy::too_many_arguments)]
pub fn retrieve_features_as_tracks(
    features: &[Feature],
    framenr: i32,
    width: i32,
    height: i32,
    layer: Option<&MaskLayer>,
    place_outside_layer: bool,
    pattern_size_px: f32,
    search_size_px: f32,
    existing_names: &[String],
) -> Vec<DetectedTrack> {
    let mut tracks: Vec<DetectedTrack> = Vec::new();
    for feature in features.iter().rev() {
        let xu = ((feature.x + 0.5) / width as f64) as f32;
        let yu = ((feature.y + 0.5) / height as f64) as f32;
        if let Some(layer) = layer {
            if check_point_in_layer(layer, xu, yu) == place_outside_layer {
                continue;
            }
        }
        let mut name = "Track".to_string();
        let mut suffix = 1;
        while existing_names
            .iter()
            .chain(tracks.iter().map(|t| &t.name))
            .any(|n| *n == name)
        {
            suffix += 1;
            name = format!("Track.{suffix:03}");
        }
        tracks.push(DetectedTrack {
            name,
            pos: [xu, yu],
            framenr,
            flag: TRACK_SELECT,
            pat_flag: TRACK_SELECT,
            search_flag: TRACK_SELECT,
            pattern_half: [
                pattern_size_px / 2.0 / width as f32,
                pattern_size_px / 2.0 / height as f32,
            ],
            search_half: [
                search_size_px / 2.0 / width as f32,
                search_size_px / 2.0 / height as f32,
            ],
        });
    }
    tracks
}

fn run_configured_detector(
    pixels: &FramePixels,
    width: i32,
    height: i32,
    framenr: i32,
    layer: Option<&MaskLayer>,
    place_outside_layer: bool,
    options: &DetectOptions,
) -> Vec<DetectedTrack> {
    let features = detect_features(pixels, width, height, options);
    retrieve_features_as_tracks(
        &features, framenr, width, height, layer, place_outside_layer, 21.0, 71.0, &[],
    )
}

#[allow(clippy::too_many_arguments)]
pub fn tracking_detect_fast(
    pixels: &FramePixels,
    width: i32,
    height: i32,
    framenr: i32,
    margin: i32,
    min_trackness: i32,
    min_distance: i32,
    layer: Option<&MaskLayer>,
    place_outside_layer: bool,
) -> Vec<DetectedTrack> {
    let options = DetectOptions { detector: Detector::Fast { min_trackness }, margin, min_distance };
    run_configured_detector(pixels, width, height, framenr, layer, place_outside_layer, &options)
}

#[allow(clippy::too_many_arguments)]
pub fn tracking_detect_harris(
    pixels: &FramePixels,
    width: i32,
    height: i32,
    framenr: i32,
    margin: i32,
    threshold: f32,
    min_distance: i32,
    layer: Option<&MaskLayer>,
    place_outside_layer: bool,
) -> Vec<DetectedTrack> {
    let options = DetectOptions { detector: Detector::Harris { threshold }, margin, min_distance };
    run_configured_detector(pixels, width, height, framenr, layer, place_outside_layer, &options)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn square_layer() -> MaskLayer {
        MaskLayer {
            frames: vec![vec![Stroke {
                points: vec![[0.25, 0.25], [0.75, 0.25], [0.75, 0.75], [0.25, 0.75]],
            }]],
        }
    }

    #[test]
    fn point_in_layer_even_odd() {
        let layer = square_layer();
        assert!(check_point_in_layer(&layer, 0.5, 0.5));
        assert!(!check_point_in_layer(&layer, 0.1, 0.5));
    }

    #[test]
    fn retrieve_applies_half_pixel_and_mask() {
        let features = [Feature { x: 49.5, y: 49.5, score: 1.0, size: 1.0 }];
        let layer = square_layer();
        let inside =
            retrieve_features_as_tracks(&features, 7, 100, 100, Some(&layer), false, 21.0, 71.0, &[]);
        assert_eq!(inside.len(), 1);
        assert!((inside[0].pos[0] - 0.5).abs() < 1e-6);
        assert_eq!(inside[0].flag & TRACK_SELECT, TRACK_SELECT);
        let outside =
            retrieve_features_as_tracks(&features, 7, 100, 100, Some(&layer), true, 21.0, 71.0, &[]);
        assert!(outside.is_empty());
    }

    #[test]
    fn harris_finds_bright_square_corner() {
        let (w, h) = (32usize, 32usize);
        let mut rgba = vec![0.0f32; w * h * 4];
        for y in 10..22 {
            for x in 10..22 {
                let i = (y * w + x) * 4;
                rgba[i] = 1.0;
                rgba[i + 1] = 1.0;
                rgba[i + 2] = 1.0;
                rgba[i + 3] = 1.0;
            }
        }
        let tracks = tracking_detect_harris(
            &FramePixels::Float(&rgba), w as i32, h as i32, 1, 4, 0.001, 5, None, false,
        );
        assert!(!tracks.is_empty());
    }
}
