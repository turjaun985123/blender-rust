//! Plane tracking from existing point-track motion: estimate a
//! homography between consecutive frames from the plane's point
//! tracks and warp the plane corners through it, segment by segment
//! between keyframes.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/tracking_plane_tracker.cc";
pub const ORIGINAL_LINES: u32 = 229;
pub const STATUS: &str =
    "written-partial: libmv homography estimator replaced by local normalized-DLT \
     least-squares solver (no libmv)";

pub const PLANE_MARKER_DISABLED: i32 = 1 << 0;
pub const PLANE_MARKER_TRACKED: i32 = 1 << 1;
pub const PLANE_TRACK_AUTOKEY: i32 = 1 << 3;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PointMarker {
    pub pos: [f32; 2],
    pub framenr: i32,
    pub flag: i32,
}

#[derive(Clone, Debug, Default)]
pub struct PointTrack {
    pub name: String,
    pub markers: Vec<PointMarker>,
}

impl PointTrack {
    pub fn marker_exact(&self, framenr: i32) -> Option<&PointMarker> {
        self.markers.iter().find(|m| m.framenr == framenr)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PlaneMarker {
    pub corners: [[f32; 2]; 4],
    pub framenr: i32,
    pub flag: i32,
}

#[derive(Clone, Debug, Default)]
pub struct PlaneTrack {
    pub name: String,
    pub point_track_indices: Vec<usize>,
    pub markers: Vec<PlaneMarker>,
    pub flag: i32,
}

impl PlaneTrack {
    pub fn marker_get(&self, framenr: i32) -> Option<&PlaneMarker> {
        self.markers.iter().min_by_key(|m| (m.framenr - framenr).abs())
    }
    pub fn marker_exact(&self, framenr: i32) -> Option<&PlaneMarker> {
        self.markers.iter().find(|m| m.framenr == framenr)
    }
    pub fn marker_insert(&mut self, marker: PlaneMarker) {
        match self.markers.binary_search_by_key(&marker.framenr, |m| m.framenr) {
            Ok(i) => self.markers[i] = marker,
            Err(i) => self.markers.insert(i, marker),
        }
    }
}

/// Point positions present on both frames, as correspondence pairs.
pub fn point_marker_correspondences(
    plane_track: &PlaneTrack,
    point_tracks: &[PointTrack],
    frame1: i32,
    frame2: i32,
) -> Vec<([f64; 2], [f64; 2])> {
    let mut pairs = Vec::new();
    for &index in &plane_track.point_track_indices {
        let Some(track) = point_tracks.get(index) else { continue };
        if let (Some(a), Some(b)) = (track.marker_exact(frame1), track.marker_exact(frame2)) {
            pairs.push((
                [a.pos[0] as f64, a.pos[1] as f64],
                [b.pos[0] as f64, b.pos[1] as f64],
            ));
        }
    }
    pairs
}

/// Gaussian elimination with partial pivoting; `None` if singular.
fn solve_linear(mut a: Vec<Vec<f64>>, mut b: Vec<f64>) -> Option<Vec<f64>> {
    let n = b.len();
    for col in 0..n {
        let pivot = (col..n).max_by(|&r1, &r2| {
            a[r1][col].abs().partial_cmp(&a[r2][col].abs()).unwrap_or(std::cmp::Ordering::Equal)
        })?;
        if a[pivot][col].abs() < 1e-12 {
            return None;
        }
        a.swap(col, pivot);
        b.swap(col, pivot);
        let inv = 1.0 / a[col][col];
        for row in 0..n {
            if row != col {
                let factor = a[row][col] * inv;
                if factor != 0.0 {
                    for k in col..n {
                        a[row][k] -= factor * a[col][k];
                    }
                    b[row] -= factor * b[col];
                }
            }
        }
    }
    Some((0..n).map(|i| b[i] / a[i][i]).collect())
}

/// Homography via direct linear transform with Hartley
/// normalization; over-determined systems use normal equations.
/// `h[2][2]` is fixed to 1 before denormalization.
pub fn homography_from_correspondences(pairs: &[([f64; 2], [f64; 2])]) -> Option<[[f64; 3]; 3]> {
    if pairs.len() < 4 {
        return None;
    }
    let normalize = |pts: &[[f64; 2]]| -> ([[f64; 3]; 3], Vec<[f64; 2]>) {
        let n = pts.len() as f64;
        let cx = pts.iter().map(|p| p[0]).sum::<f64>() / n;
        let cy = pts.iter().map(|p| p[1]).sum::<f64>() / n;
        let mean_dist = pts
            .iter()
            .map(|p| ((p[0] - cx).powi(2) + (p[1] - cy).powi(2)).sqrt())
            .sum::<f64>()
            / n;
        let s = if mean_dist > 1e-12 { std::f64::consts::SQRT_2 / mean_dist } else { 1.0 };
        (
            [[s, 0.0, -s * cx], [0.0, s, -s * cy], [0.0, 0.0, 1.0]],
            pts.iter().map(|p| [s * (p[0] - cx), s * (p[1] - cy)]).collect(),
        )
    };
    let src: Vec<[f64; 2]> = pairs.iter().map(|p| p.0).collect();
    let dst: Vec<[f64; 2]> = pairs.iter().map(|p| p.1).collect();
    let (t_src, src_n) = normalize(&src);
    let (t_dst, dst_n) = normalize(&dst);

    let mut ata = vec![vec![0.0f64; 8]; 8];
    let mut atb = vec![0.0f64; 8];
    for (p, q) in src_n.iter().zip(dst_n.iter()) {
        let rows = [
            ([p[0], p[1], 1.0, 0.0, 0.0, 0.0, -q[0] * p[0], -q[0] * p[1]], q[0]),
            ([0.0, 0.0, 0.0, p[0], p[1], 1.0, -q[1] * p[0], -q[1] * p[1]], q[1]),
        ];
        for (row, rhs) in rows {
            for i in 0..8 {
                atb[i] += row[i] * rhs;
                for j in 0..8 {
                    ata[i][j] += row[i] * row[j];
                }
            }
        }
    }
    let h = solve_linear(ata, atb)?;
    let hn = [[h[0], h[1], h[2]], [h[3], h[4], h[5]], [h[6], h[7], 1.0]];
    let mul = |a: &[[f64; 3]; 3], b: &[[f64; 3]; 3]| -> [[f64; 3]; 3] {
        let mut out = [[0.0; 3]; 3];
        for i in 0..3 {
            for j in 0..3 {
                out[i][j] = (0..3).map(|k| a[i][k] * b[k][j]).sum();
            }
        }
        out
    };
    let s = t_dst[0][0];
    let t_dst_inv = [
        [1.0 / s, 0.0, -t_dst[0][2] / s],
        [0.0, 1.0 / s, -t_dst[1][2] / s],
        [0.0, 0.0, 1.0],
    ];
    Some(mul(&t_dst_inv, &mul(&hn, &t_src)))
}

pub fn apply_homography(h: &[[f64; 3]; 3], p: [f64; 2]) -> [f64; 2] {
    let w = h[2][0] * p[0] + h[2][1] * p[1] + h[2][2];
    [
        (h[0][0] * p[0] + h[0][1] * p[1] + h[0][2]) / w,
        (h[1][0] * p[0] + h[1][1] * p[1] + h[1][2]) / w,
    ]
}

fn track_plane_from_existing_motion(
    plane_track: &mut PlaneTrack,
    point_tracks: &[PointTrack],
    start_frame: i32,
    direction: i32,
    retrack: bool,
) {
    let Some(start_marker) = plane_track.marker_get(start_frame).copied() else {
        return;
    };
    let frame_delta = if direction > 0 { 1 } else { -1 };
    let autokey = plane_track.flag & PLANE_TRACK_AUTOKEY != 0;

    let mut keyframe_marker: Option<PlaneMarker> = None;
    if autokey {
        let mut current = start_frame;
        loop {
            match plane_track.marker_exact(current + frame_delta) {
                None => break,
                Some(next) => {
                    if next.flag & PLANE_MARKER_TRACKED == 0 {
                        keyframe_marker = Some(*next);
                        break;
                    }
                }
            }
            current += frame_delta;
        }
    } else if let Some(m) =
        plane_track.markers.iter_mut().find(|m| m.framenr == start_marker.framenr)
    {
        m.flag |= PLANE_MARKER_TRACKED;
    }

    let mut new_marker = start_marker;
    new_marker.flag |= PLANE_MARKER_TRACKED;
    let mut current_frame = start_frame;
    loop {
        let next_marker = plane_track.marker_exact(current_frame + frame_delta).copied();
        if let Some(next) = next_marker {
            if next.flag & PLANE_MARKER_TRACKED == 0 && autokey {
                break;
            }
        }
        let pairs = point_marker_correspondences(
            plane_track,
            point_tracks,
            current_frame,
            current_frame + frame_delta,
        );
        if pairs.len() < 4 {
            break;
        }
        let Some(h) = homography_from_correspondences(&pairs) else {
            break;
        };
        for corner in new_marker.corners.iter_mut() {
            let warped = apply_homography(&h, [corner[0] as f64, corner[1] as f64]);
            *corner = [warped[0] as f32, warped[1] as f32];
        }
        new_marker.framenr = current_frame + frame_delta;

        // Smoothstep blend toward the closing keyframe.
        if !retrack && autokey {
            if let (Some(keyframe), Some(next)) = (keyframe_marker, next_marker) {
                let span = (keyframe.framenr - start_marker.framenr) as f32;
                if span != 0.0 {
                    let fac = (next.framenr - start_marker.framenr) as f32 / span;
                    let smooth = 3.0 * fac * fac - 2.0 * fac * fac * fac;
                    for i in 0..4 {
                        for axis in 0..2 {
                            new_marker.corners[i][axis] +=
                                (next.corners[i][axis] - new_marker.corners[i][axis]) * smooth;
                        }
                    }
                }
            }
        }
        plane_track.marker_insert(new_marker);
        current_frame += frame_delta;
    }
}

pub fn tracking_track_plane_from_existing_motion(
    plane_track: &mut PlaneTrack,
    point_tracks: &[PointTrack],
    start_frame: i32,
) {
    track_plane_from_existing_motion(plane_track, point_tracks, start_frame, 1, false);
    track_plane_from_existing_motion(plane_track, point_tracks, start_frame, -1, false);
}

fn find_plane_keyframe(
    plane_track: &PlaneTrack,
    start_frame: i32,
    direction: i32,
) -> Option<PlaneMarker> {
    let start = plane_track.marker_get(start_frame)?;
    let start_index = plane_track.markers.iter().position(|m| m.framenr == start.framenr)?;
    let step: isize = if direction > 0 { 1 } else { -1 };
    let mut index = start_index as isize;
    while index >= 0 && (index as usize) < plane_track.markers.len() {
        let marker = &plane_track.markers[index as usize];
        if marker.flag & PLANE_MARKER_TRACKED == 0 {
            return Some(*marker);
        }
        index += step;
    }
    None
}

pub fn tracking_retrack_plane_from_existing_motion_at_segment(
    plane_track: &mut PlaneTrack,
    point_tracks: &[PointTrack],
    start_frame: i32,
) {
    let prev = find_plane_keyframe(plane_track, start_frame, -1);
    let next = find_plane_keyframe(plane_track, start_frame, 1);
    match (prev, next) {
        (Some(p), Some(n)) => {
            track_plane_from_existing_motion(plane_track, point_tracks, p.framenr, 1, true);
            track_plane_from_existing_motion(plane_track, point_tracks, n.framenr, -1, false);
        }
        (Some(p), None) => {
            track_plane_from_existing_motion(plane_track, point_tracks, p.framenr, 1, true);
        }
        (None, Some(n)) => {
            track_plane_from_existing_motion(plane_track, point_tracks, n.framenr, -1, true);
        }
        (None, None) => {}
    }
}

pub fn tracking_homography_between_two_quads(
    reference_corners: &[[f32; 2]; 4],
    corners: &[[f32; 2]; 4],
) -> Option<[[f32; 3]; 3]> {
    let pairs: Vec<([f64; 2], [f64; 2])> = reference_corners
        .iter()
        .zip(corners.iter())
        .map(|(a, b)| ([a[0] as f64, a[1] as f64], [b[0] as f64, b[1] as f64]))
        .collect();
    let h = homography_from_correspondences(&pairs)?;
    let mut out = [[0.0f32; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            out[i][j] = h[i][j] as f32;
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn homography_recovers_translation() {
        let src = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
        let dst = src.map(|p| [p[0] + 0.25, p[1] - 0.5]);
        let pairs: Vec<_> = src.iter().zip(dst.iter()).map(|(a, b)| (*a, *b)).collect();
        let h = homography_from_correspondences(&pairs).unwrap();
        let mapped = apply_homography(&h, [0.3, 0.7]);
        assert!((mapped[0] - 0.55).abs() < 1e-9);
        assert!((mapped[1] - 0.2).abs() < 1e-9);
    }

    #[test]
    fn plane_follows_point_motion() {
        let point_tracks: Vec<PointTrack> = (0..4)
            .map(|i| {
                let base = [0.2 + 0.2 * (i % 2) as f32, 0.2 + 0.2 * (i / 2) as f32];
                PointTrack {
                    name: format!("P{i}"),
                    markers: (1..=3)
                        .map(|f| PointMarker {
                            pos: [base[0] + 0.1 * (f - 1) as f32, base[1]],
                            framenr: f,
                            flag: 0,
                        })
                        .collect(),
                }
            })
            .collect();
        let mut plane = PlaneTrack {
            name: "Plane".into(),
            point_track_indices: vec![0, 1, 2, 3],
            markers: vec![PlaneMarker {
                corners: [[0.2, 0.2], [0.4, 0.2], [0.4, 0.4], [0.2, 0.4]],
                framenr: 1,
                flag: 0,
            }],
            flag: 0,
        };
        tracking_track_plane_from_existing_motion(&mut plane, &point_tracks, 1);
        let last = plane.marker_exact(3).unwrap();
        assert!((last.corners[0][0] - 0.4).abs() < 1e-5);
        assert_eq!(last.flag & PLANE_MARKER_TRACKED, PLANE_MARKER_TRACKED);
    }
}
