//! 2D stabilization: average the motion of opted-in tracks relative
//! to an anchor frame (translation, rotation, log-scale), then
//! produce the compensating transform and optionally warp a frame.

use std::collections::HashMap;

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/tracking_stabilize.cc";
pub const ORIGINAL_LINES: u32 = 1480;
pub const STATUS: &str =
    "written-partial: FCurve animation via caller callbacks; ImBuf replaced by plain RGBA \
     buffers and single-threaded warp; baseline initialization uses frame-center rotation \
     pivot approximation";

pub const MARKER_DISABLED: i32 = 1 << 0;
pub const TRACK_USE_2D_STAB: i32 = 1 << 8;
pub const TRACK_USE_2D_STAB_ROT: i32 = 1 << 12;
pub const TRACKING_2D_STABILIZATION: i32 = 1 << 0;
pub const TRACKING_AUTOSCALE: i32 = 1 << 1;
pub const TRACKING_STABILIZE_ROTATION: i32 = 1 << 2;
pub const TRACKING_STABILIZE_SCALE: i32 = 1 << 3;
pub const TRACKING_SHOW_STAB_TRACKS: i32 = 1 << 5;
pub const TRACKING_FILTER_NEAREST: i32 = 0;
pub const TRACKING_FILTER_BILINEAR: i32 = 1;
pub const TRACKING_FILTER_BICUBIC: i32 = 2;

/// Bias damping scale measurement for points near the pivot.
pub const SCALE_ERROR_LIMIT_BIAS: f32 = 0.01;
/// Weight below which a track counts as faded out.
pub const EPSILON_WEIGHT: f32 = 0.005;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Marker {
    pub pos: [f32; 2],
    pub framenr: i32,
    pub flag: i32,
}

#[derive(Clone, Debug, Default)]
pub struct Track {
    pub name: String,
    pub markers: Vec<Marker>,
    pub flag: i32,
    pub weight_stab: f32,
}

impl Track {
    pub fn marker_exact(&self, framenr: i32) -> Option<&Marker> {
        self.markers.iter().find(|m| m.framenr == framenr)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Stabilization {
    pub flag: i32,
    pub maxscale: f32,
    pub anchor_frame: i32,
    pub target_pos: [f32; 2],
    pub target_rot: f32,
    pub scale: f32,
    pub locinf: f32,
    pub scaleinf: f32,
    pub rotinf: f32,
    pub filter: i32,
}

impl Default for Stabilization {
    fn default() -> Self {
        Self {
            flag: TRACKING_SHOW_STAB_TRACKS,
            maxscale: 2.0,
            anchor_frame: 1,
            target_pos: [0.0, 0.0],
            target_rot: 0.0,
            scale: 1.0,
            locinf: 1.0,
            scaleinf: 1.0,
            rotinf: 1.0,
            filter: TRACKING_FILTER_BILINEAR,
        }
    }
}

/// Animated-value overrides; `None` falls back to the static value.
/// Each callback receives a clip frame number.
#[derive(Default)]
pub struct StabAnimation<'a> {
    pub locinf: Option<&'a dyn Fn(i32) -> f32>,
    pub rotinf: Option<&'a dyn Fn(i32) -> f32>,
    pub scaleinf: Option<&'a dyn Fn(i32) -> f32>,
    pub target_pos: [Option<&'a dyn Fn(i32) -> f32>; 2],
    pub target_rot: Option<&'a dyn Fn(i32) -> f32>,
    pub target_scale: Option<&'a dyn Fn(i32) -> f32>,
    /// Per-track weight: (track index, frame) -> weight.
    pub track_weight: Option<&'a dyn Fn(usize, i32) -> f32>,
}

/// Per-track baseline: constant part of the track's contribution,
/// baked at its reference frame (closest usable to the anchor).
#[derive(Clone, Copy, Debug)]
pub struct TrackStabilizationBase {
    pub offset_base: [f32; 2],
    /// Rotation matrix folding reference angle and baseline angle.
    pub rotation_base: [[f32; 2]; 2],
    pub scale_base: f32,
    pub is_init: bool,
    pub reference_frame: i32,
}

pub struct StabContext<'a> {
    pub tracks: &'a [Track],
    pub stab: Stabilization,
    pub pixel_aspect: f32,
    pub animation: StabAnimation<'a>,
    pub use_animation: bool,
    pub private_track_data: HashMap<usize, TrackStabilizationBase>,
}

impl<'a> StabContext<'a> {
    pub fn new(
        tracks: &'a [Track],
        stab: Stabilization,
        pixel_aspect: f32,
        animation: StabAnimation<'a>,
    ) -> Self {
        Self {
            tracks,
            stab,
            pixel_aspect,
            animation,
            use_animation: true,
            private_track_data: HashMap::new(),
        }
    }

    fn fetch(&self, curve: &Option<&dyn Fn(i32) -> f32>, framenr: i32, default: f32) -> f32 {
        if self.use_animation {
            if let Some(f) = curve {
                return f(framenr);
            }
        }
        default
    }
    pub fn animated_locinf(&self, framenr: i32) -> f32 {
        self.fetch(&self.animation.locinf, framenr, self.stab.locinf)
    }
    pub fn animated_rotinf(&self, framenr: i32) -> f32 {
        self.fetch(&self.animation.rotinf, framenr, self.stab.rotinf)
    }
    pub fn animated_scaleinf(&self, framenr: i32) -> f32 {
        self.fetch(&self.animation.scaleinf, framenr, self.stab.scaleinf)
    }
    pub fn animated_target_pos(&self, framenr: i32) -> [f32; 2] {
        [
            self.fetch(&self.animation.target_pos[0], framenr, self.stab.target_pos[0]),
            self.fetch(&self.animation.target_pos[1], framenr, self.stab.target_pos[1]),
        ]
    }
    pub fn animated_target_rot(&self, framenr: i32) -> f32 {
        self.fetch(&self.animation.target_rot, framenr, self.stab.target_rot)
    }
    pub fn animated_target_scale(&self, framenr: i32) -> f32 {
        self.fetch(&self.animation.target_scale, framenr, self.stab.scale)
    }
    pub fn animated_weight(&self, track_index: usize, framenr: i32) -> f32 {
        if self.use_animation {
            if let Some(f) = &self.animation.track_weight {
                return f(track_index, framenr);
            }
        }
        self.tracks[track_index].weight_stab
    }

    fn is_init(&self, track_index: usize) -> bool {
        self.private_track_data.get(&track_index).map_or(false, |b| b.is_init)
    }
    fn is_usable(&self, track_index: usize) -> bool {
        self.tracks[track_index].flag & TRACK_USE_2D_STAB != 0 && self.is_init(track_index)
    }
    fn is_effectively_disabled(&self, track_index: usize, marker: &Marker) -> bool {
        marker.flag & MARKER_DISABLED != 0
            || EPSILON_WEIGHT > self.animated_weight(track_index, marker.framenr)
    }

    /// Exact-frame marker plus its weight; gaps yield `None`.
    fn tracking_data_point(&self, track_index: usize, framenr: i32) -> Option<(Marker, f32)> {
        let marker = self.tracks[track_index].marker_exact(framenr)?;
        if self.is_effectively_disabled(track_index, marker) {
            return None;
        }
        Some((*marker, self.animated_weight(track_index, framenr)))
    }

    fn closest_usable_marker(&self, track_index: usize, ref_frame: i32) -> Option<Marker> {
        self.tracks[track_index]
            .markers
            .iter()
            .filter(|m| !self.is_effectively_disabled(track_index, m))
            .min_by_key(|m| (m.framenr - ref_frame).abs())
            .copied()
    }

    /// Nearest frame at/after (or at/before) `framenr` where some
    /// usable track has data.
    fn next_working_frame(&self, framenr: i32, direction: i32) -> Option<i32> {
        let mut best: Option<i32> = None;
        for (index, track) in self.tracks.iter().enumerate() {
            if !self.is_usable(index) {
                continue;
            }
            for marker in &track.markers {
                if self.is_effectively_disabled(index, marker) {
                    continue;
                }
                let candidate = marker.framenr;
                let in_direction = if direction > 0 {
                    candidate > framenr
                } else {
                    candidate < framenr
                };
                if in_direction {
                    best = Some(match best {
                        None => candidate,
                        Some(b) => {
                            if direction > 0 { b.min(candidate) } else { b.max(candidate) }
                        }
                    });
                }
            }
        }
        best
    }
}

fn translation_contribution(base: &TrackStabilizationBase, marker: &Marker) -> [f32; 2] {
    [
        base.offset_base[0] + marker.pos[0],
        base.offset_base[1] + marker.pos[1],
    ]
}

/// Angle/scale contribution of one track; returns a quality factor
/// that fades out points close to the pivot.
fn rotation_contribution(
    base: &TrackStabilizationBase,
    marker: &Marker,
    aspect: f32,
    pivot: [f32; 2],
) -> (f32, f32, f32) {
    let mut pos = [marker.pos[0] - pivot[0], marker.pos[1] - pivot[1]];
    pos[0] *= aspect;
    let rotated = [
        base.rotation_base[0][0] * pos[0] + base.rotation_base[1][0] * pos[1],
        base.rotation_base[0][1] * pos[0] + base.rotation_base[1][1] * pos[1],
    ];
    let angle = rotated[1].atan2(rotated[0]);
    let len = (rotated[0].powi(2) + rotated[1].powi(2)).sqrt();
    let quality =
        1.0 - (-len * len / (SCALE_ERROR_LIMIT_BIAS * SCALE_ERROR_LIMIT_BIAS)).exp();
    let scale = (len + SCALE_ERROR_LIMIT_BIAS) * base.scale_base;
    (angle, scale, quality)
}

#[derive(Clone, Copy, Debug, Default)]
pub struct StabOffset {
    pub translation: [f32; 2],
    pub pivot: [f32; 2],
    pub angle: f32,
    /// Averaged log-scale step.
    pub scale_step: f32,
}

/// Weighted average of per-track contributions at a frame.
pub fn average_track_contributions(
    ctx: &StabContext,
    framenr: i32,
    aspect: f32,
) -> Option<StabOffset> {
    let mut translation = [0.0f32; 2];
    let mut ref_pos = [0.0f32; 2];
    let mut weight_sum = 0.0f32;
    for index in 0..ctx.tracks.len() {
        if !ctx.is_init(index) || ctx.tracks[index].flag & TRACK_USE_2D_STAB == 0 {
            continue;
        }
        if let Some((marker, weight)) = ctx.tracking_data_point(index, framenr) {
            let base = &ctx.private_track_data[&index];
            let offset = translation_contribution(base, &marker);
            weight_sum += weight;
            translation[0] += weight * offset[0];
            translation[1] += weight * offset[1];
            ref_pos[0] += weight * marker.pos[0];
            ref_pos[1] += weight * marker.pos[1];
        }
    }
    if weight_sum <= EPSILON_WEIGHT {
        return None;
    }
    ref_pos[0] /= weight_sum;
    ref_pos[1] /= weight_sum;
    translation[0] /= weight_sum;
    translation[1] /= weight_sum;
    let pivot = ref_pos;

    if ctx.stab.flag & TRACKING_STABILIZE_ROTATION == 0 {
        return Some(StabOffset { translation, pivot, angle: 0.0, scale_step: 0.0 });
    }

    let mut angle = 0.0f32;
    let mut scale_step = 0.0f32;
    let mut rot_weight_sum = 0.0f32;
    let mut any = false;
    for index in 0..ctx.tracks.len() {
        if !ctx.is_init(index) || ctx.tracks[index].flag & TRACK_USE_2D_STAB_ROT == 0 {
            continue;
        }
        if let Some((marker, weight)) = ctx.tracking_data_point(index, framenr) {
            let base = &ctx.private_track_data[&index];
            let (rotation, scale, quality) = rotation_contribution(base, &marker, aspect, pivot);
            let quality_weight = weight * quality;
            rot_weight_sum += quality_weight;
            angle += rotation * quality_weight;
            if ctx.stab.flag & TRACKING_STABILIZE_SCALE != 0 && scale > 0.0 {
                scale_step += scale.ln() * quality_weight;
            }
            any |= weight > EPSILON_WEIGHT;
        }
    }
    if any && rot_weight_sum > 0.0 {
        angle /= rot_weight_sum;
        scale_step /= rot_weight_sum;
    } else {
        angle = 0.0;
        scale_step = 0.0;
    }
    Some(StabOffset { translation, pivot, angle, scale_step })
}

fn interpolate_offsets(a: &StabOffset, b: &StabOffset, fac: f32) -> StabOffset {
    let lerp = |x: f32, y: f32| x + (y - x) * fac;
    StabOffset {
        translation: [
            lerp(a.translation[0], b.translation[0]),
            lerp(a.translation[1], b.translation[1]),
        ],
        pivot: [lerp(a.pivot[0], b.pivot[0]), lerp(a.pivot[1], b.pivot[1])],
        angle: lerp(a.angle, b.angle),
        scale_step: lerp(a.scale_step, b.scale_step),
    }
}

/// Offset for a frame, interpolating/extrapolating across gaps.
pub fn stabilization_determine_offset_for_frame(
    ctx: &mut StabContext,
    framenr: i32,
    aspect: f32,
) -> Option<StabOffset> {
    if ctx.stab.flag & TRACKING_2D_STABILIZATION == 0 {
        return None;
    }
    if let Some(offset) = average_track_contributions(ctx, framenr, aspect) {
        return Some(offset);
    }
    ctx.use_animation = true;
    let lower = ctx.next_working_frame(framenr, -1);
    let higher = ctx.next_working_frame(framenr, 1);
    let result = match (lower, higher) {
        (Some(lo), Some(hi)) => {
            let a = average_track_contributions(ctx, lo, aspect);
            let b = average_track_contributions(ctx, hi, aspect);
            match (a, b) {
                (Some(a), Some(b)) => {
                    let fac = (framenr - lo) as f32 / (hi - lo) as f32;
                    Some(interpolate_offsets(&a, &b, fac))
                }
                _ => None,
            }
        }
        (None, Some(hi)) => average_track_contributions(ctx, hi, aspect),
        (Some(lo), None) => average_track_contributions(ctx, lo, aspect),
        (None, None) => None,
    };
    ctx.use_animation = false;
    result
}

/// Initialize baselines in order of reference-frame distance to the
/// anchor, so each new track inherits the average contribution of
/// the tracks already initialized at its reference frame.
pub fn init_all_tracks(ctx: &mut StabContext, aspect: f32) {
    let anchor = ctx.stab.anchor_frame;
    let mut order: Vec<(i32, i32, usize)> = Vec::new();
    for index in 0..ctx.tracks.len() {
        let track = &ctx.tracks[index];
        if track.flag & (TRACK_USE_2D_STAB | TRACK_USE_2D_STAB_ROT) == 0 {
            continue;
        }
        if let Some(marker) = ctx.closest_usable_marker(index, anchor) {
            order.push(((marker.framenr - anchor).abs(), marker.framenr, index));
        }
    }
    order.sort();

    for (_, reference_frame, index) in order {
        let Some(marker) = ctx.tracks[index].marker_exact(reference_frame).copied() else {
            continue;
        };
        // Average contribution of already-initialized tracks here.
        let existing = average_track_contributions(ctx, reference_frame, aspect);
        let (avg_translation, avg_angle, avg_scale_step) = match existing {
            Some(o) => (o.translation, o.angle, o.scale_step),
            None => ([0.0, 0.0], 0.0, 0.0),
        };
        let offset_base = [
            avg_translation[0] - marker.pos[0],
            avg_translation[1] - marker.pos[1],
        ];
        // Rotation measured around the frame center approximation.
        let pivot = [0.5, 0.5];
        let rel = [(marker.pos[0] - pivot[0]) * aspect, marker.pos[1] - pivot[1]];
        let ref_angle = rel[1].atan2(rel[0]);
        let ref_len = (rel[0].powi(2) + rel[1].powi(2)).sqrt() + SCALE_ERROR_LIMIT_BIAS;
        let bake_angle = avg_angle - ref_angle;
        let (sin, cos) = bake_angle.sin_cos();
        let rotation_base = [[cos, sin], [-sin, cos]];
        let scale_base = avg_scale_step.exp() / ref_len;
        ctx.private_track_data.insert(
            index,
            TrackStabilizationBase {
                offset_base,
                rotation_base,
                scale_base,
                is_init: true,
                reference_frame,
            },
        );
    }
}

/// Apply influences, target values, pixel conversion, and optional
/// compensation inversion to a measured offset.
pub fn stabilization_calculate_data(
    ctx: &StabContext,
    framenr: i32,
    size: i32,
    aspect: f32,
    do_compensate: bool,
    offset: &mut StabOffset,
) -> (f32, f32) {
    let mut scale = if ctx.stab.flag & TRACKING_STABILIZE_SCALE != 0 {
        (offset.scale_step * ctx.animated_scaleinf(framenr)).exp()
    } else {
        1.0
    };
    offset.translation[0] *= ctx.animated_locinf(framenr);
    offset.translation[1] *= ctx.animated_locinf(framenr);
    offset.angle *= ctx.animated_rotinf(framenr);

    let target_pos = ctx.animated_target_pos(framenr);
    offset.translation[0] -= target_pos[0];
    offset.translation[1] -= target_pos[1];
    offset.angle -= ctx.animated_target_rot(framenr);
    let target_scale = ctx.animated_target_scale(framenr);
    if target_scale != 0.0 {
        scale /= target_scale;
    }

    offset.translation[0] *= size as f32 * aspect;
    offset.translation[1] *= size as f32;
    offset.pivot[0] *= size as f32 * aspect;
    offset.pivot[1] *= size as f32;

    let mut angle = offset.angle;
    if do_compensate {
        offset.translation[0] *= -1.0;
        offset.translation[1] *= -1.0;
        angle *= -1.0;
        if scale != 0.0 {
            scale = 1.0 / scale;
        }
    }
    (scale, angle)
}

/// Shift translation so rotation effectively happens around the
/// pivot rather than the frame origin.
pub fn compensate_rotation_center(
    size: i32,
    aspect: f32,
    angle: f32,
    scale: f32,
    pivot: [f32; 2],
    translation: &mut [f32; 2],
) {
    let origin = [0.5 * aspect * size as f32, 0.5 * size as f32];
    let rel = [pivot[0] - origin[0], pivot[1] - origin[1]];
    let (sin, cos) = angle.sin_cos();
    let rotated = [
        (cos * rel[0] - sin * rel[1]) * scale + origin[0],
        (sin * rel[0] + cos * rel[1]) * scale + origin[1],
    ];
    translation[0] += pivot[0] - rotated[0];
    translation[1] += pivot[1] - rotated[1];
}

pub type Mat4 = [[f32; 4]; 4];

fn mat4_identity() -> Mat4 {
    let mut m = [[0.0; 4]; 4];
    for i in 0..4 {
        m[i][i] = 1.0;
    }
    m
}

fn mat4_mul(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut out = [[0.0f32; 4]; 4];
    for col in 0..4 {
        for row in 0..4 {
            out[col][row] = (0..4).map(|k| a[k][row] * b[col][k]).sum();
        }
    }
    out
}

fn mat4_invert(m: &Mat4) -> Option<Mat4> {
    let mut a = [[0.0f64; 8]; 4];
    for col in 0..4 {
        for row in 0..4 {
            a[row][col] = m[col][row] as f64;
        }
        a[col][4 + col] = 1.0;
    }
    for col in 0..4 {
        let pivot = (col..4).max_by(|&r1, &r2| {
            a[r1][col].abs().partial_cmp(&a[r2][col].abs()).unwrap_or(std::cmp::Ordering::Equal)
        })?;
        if a[pivot][col].abs() < 1e-12 {
            return None;
        }
        a.swap(col, pivot);
        let inv = 1.0 / a[col][col];
        for k in 0..8 {
            a[col][k] *= inv;
        }
        for row in 0..4 {
            if row != col {
                let factor = a[row][col];
                if factor != 0.0 {
                    for k in 0..8 {
                        a[row][k] -= factor * a[col][k];
                    }
                }
            }
        }
    }
    let mut out = [[0.0f32; 4]; 4];
    for col in 0..4 {
        for row in 0..4 {
            out[col][row] = a[row][4 + col] as f32;
        }
    }
    Some(out)
}

fn stabilization_data_to_mat4(
    pixel_aspect: f32,
    pivot: [f32; 2],
    translation: [f32; 2],
    scale: f32,
    angle: f32,
) -> Mat4 {
    let mut aspect_mat = mat4_identity();
    aspect_mat[0][0] /= pixel_aspect;
    let inv_aspect_mat = mat4_invert(&aspect_mat).unwrap_or_else(mat4_identity);
    let mut pivot_mat = mat4_identity();
    pivot_mat[3][0] += pivot[0];
    pivot_mat[3][1] += pivot[1];
    let mut inv_pivot_mat = mat4_identity();
    inv_pivot_mat[3][0] -= pivot[0];
    inv_pivot_mat[3][1] -= pivot[1];
    let mut scale_mat = mat4_identity();
    scale_mat[0][0] = scale;
    scale_mat[1][1] = scale;
    let mut translation_mat = mat4_identity();
    translation_mat[3][0] += translation[0];
    translation_mat[3][1] += translation[1];
    let (sin, cos) = angle.sin_cos();
    let mut rotation_mat = mat4_identity();
    rotation_mat[0][0] = cos;
    rotation_mat[0][1] = sin;
    rotation_mat[1][0] = -sin;
    rotation_mat[1][1] = cos;

    let mut result = aspect_mat;
    for m in [
        translation_mat,
        pivot_mat,
        scale_mat,
        rotation_mat,
        inv_pivot_mat,
        inv_aspect_mat,
    ] {
        result = mat4_mul(&result, &m);
    }
    result
}

/// Public matrix form: rotation/scale around the frame center, with
/// the pivot correction already folded into `translation`.
pub fn tracking_stabilization_data_to_mat4(
    buffer_width: i32,
    buffer_height: i32,
    pixel_aspect: f32,
    translation: [f32; 2],
    scale: f32,
    angle: f32,
) -> Mat4 {
    let pivot = [
        0.5 * pixel_aspect * buffer_width as f32,
        0.5 * buffer_height as f32,
    ];
    stabilization_data_to_mat4(pixel_aspect, pivot, translation, scale, angle)
}

fn dist_to_line(point: [f32; 2], a: [f32; 2], b: [f32; 2]) -> f32 {
    let ab = [b[0] - a[0], b[1] - a[1]];
    let len = (ab[0].powi(2) + ab[1].powi(2)).sqrt();
    if len < 1e-9 {
        return 0.0;
    }
    ((point[0] - a[0]) * ab[1] - (point[1] - a[1]) * ab[0]).abs() / len
}

/// Smallest uniform scale (capped by `maxscale`) that keeps every
/// frame edge covered for all frames in the tracked range.
pub fn calculate_autoscale_factor(ctx: &mut StabContext, size: i32, aspect: f32) -> f32 {
    let height = size;
    let width = (aspect * size as f32) as i32;
    let mut sfra = i32::MAX;
    let mut efra = i32::MIN;
    for track in ctx.tracks {
        let relevant = track.flag & TRACK_USE_2D_STAB != 0
            || (ctx.stab.flag & TRACKING_STABILIZE_ROTATION != 0
                && track.flag & TRACK_USE_2D_STAB_ROT != 0);
        if relevant && !track.markers.is_empty() {
            sfra = sfra.min(track.markers.first().unwrap().framenr);
            efra = efra.max(track.markers.last().unwrap().framenr);
        }
    }
    if sfra > efra {
        return 1.0;
    }
    let mut scale = 1.0f32;
    ctx.use_animation = true;
    for cfra in sfra..=efra {
        let Some(mut offset) = stabilization_determine_offset_for_frame(ctx, cfra, aspect)
        else {
            continue;
        };
        let (tmp_scale, angle) =
            stabilization_calculate_data(ctx, cfra, size, aspect, true, &mut offset);
        let mat = stabilization_data_to_mat4(
            ctx.pixel_aspect,
            offset.pivot,
            offset.translation,
            tmp_scale,
            angle,
        );
        let points = [
            [0.0, 0.0],
            [0.0, height as f32],
            [width as f32, height as f32],
            [width as f32, 0.0],
        ];
        let transform = |p: [f32; 2]| {
            [
                mat[0][0] * p[0] + mat[1][0] * p[1] + mat[3][0],
                mat[0][1] * p[0] + mat[1][1] * p[1] + mat[3][1],
            ]
        };
        for edge in 0..4 {
            let p1 = transform(points[edge]);
            let p2 = transform(points[(edge + 1) % 4]);
            for point in points {
                let edge_vec = [p2[0] - p1[0], p2[1] - p1[1]];
                let to_point = [point[0] - p1[0], point[1] - p1[1]];
                if edge_vec[0] * to_point[1] - edge_vec[1] * to_point[0] >= 0.0 {
                    let scale_pivot = [
                        offset.pivot[0] + offset.translation[0],
                        offset.pivot[1] + offset.translation[1],
                    ];
                    let point2 = [point[0] + edge_vec[0], point[1] + edge_vec[1]];
                    let real_dist = dist_to_line(scale_pivot, p1, p2);
                    let required_dist = dist_to_line(scale_pivot, point, point2);
                    if real_dist > 1e-9 {
                        scale = scale.max(required_dist / real_dist);
                    }
                }
            }
        }
    }
    if ctx.stab.maxscale > 0.0 {
        scale = scale.min(ctx.stab.maxscale);
    }
    ctx.use_animation = false;
    scale
}

fn init_stabilizer(ctx: &mut StabContext, size: i32, aspect: f32) {
    init_all_tracks(ctx, aspect);
    if ctx.stab.flag & TRACKING_AUTOSCALE != 0 {
        ctx.stab.scale = 1.0;
        ctx.stab.scale = calculate_autoscale_factor(ctx, size, aspect);
    }
    ctx.use_animation = false;
}

/// Compensating translation (pixels), scale, and angle for a frame.
pub fn tracking_stabilization_data_get(
    tracks: &[Track],
    stab: &Stabilization,
    pixel_aspect: f32,
    animation: StabAnimation,
    framenr: i32,
    width: i32,
    height: i32,
) -> ([f32; 2], f32, f32) {
    if stab.flag & TRACKING_2D_STABILIZATION == 0 {
        return ([0.0, 0.0], 1.0, 0.0);
    }
    let aspect = width as f32 * pixel_aspect / height as f32;
    let size = height;
    let mut ctx = StabContext::new(tracks, *stab, pixel_aspect, animation);
    init_stabilizer(&mut ctx, size, aspect);
    match stabilization_determine_offset_for_frame(&mut ctx, framenr, aspect) {
        Some(mut offset) => {
            let (scale, angle) =
                stabilization_calculate_data(&ctx, framenr, size, aspect, true, &mut offset);
            let mut translation = offset.translation;
            compensate_rotation_center(size, aspect, angle, scale, offset.pivot, &mut translation);
            (translation, scale, angle)
        }
        None => ([0.0, 0.0], 1.0, 0.0),
    }
}

/* ------------------------------------------------------------------ */
/* Frame warping                                                       */
/* ------------------------------------------------------------------ */

#[derive(Clone, Debug)]
pub enum RgbaFrame {
    Float { width: i32, height: i32, rgba: Vec<f32> },
    Byte { width: i32, height: i32, rgba: Vec<u8> },
}

impl RgbaFrame {
    pub fn width(&self) -> i32 {
        match self {
            RgbaFrame::Float { width, .. } | RgbaFrame::Byte { width, .. } => *width,
        }
    }
    pub fn height(&self) -> i32 {
        match self {
            RgbaFrame::Float { height, .. } | RgbaFrame::Byte { height, .. } => *height,
        }
    }
    fn sample_float(&self, x: i32, y: i32) -> [f32; 4] {
        let (w, h) = (self.width(), self.height());
        if x < 0 || y < 0 || x >= w || y >= h {
            return [0.0; 4];
        }
        match self {
            RgbaFrame::Float { rgba, .. } => {
                let i = ((y * w + x) * 4) as usize;
                [rgba[i], rgba[i + 1], rgba[i + 2], rgba[i + 3]]
            }
            RgbaFrame::Byte { rgba, .. } => {
                let i = ((y * w + x) * 4) as usize;
                [
                    rgba[i] as f32 / 255.0,
                    rgba[i + 1] as f32 / 255.0,
                    rgba[i + 2] as f32 / 255.0,
                    rgba[i + 3] as f32 / 255.0,
                ]
            }
        }
    }
}

fn catmull_rom(p: [f32; 4], t: f32) -> f32 {
    let t2 = t * t;
    let t3 = t2 * t;
    0.5 * ((2.0 * p[1])
        + (-p[0] + p[2]) * t
        + (2.0 * p[0] - 5.0 * p[1] + 4.0 * p[2] - p[3]) * t2
        + (-p[0] + 3.0 * p[1] - 3.0 * p[2] + p[3]) * t3)
}

fn sample_filtered(frame: &RgbaFrame, x: f32, y: f32, filter: i32) -> [f32; 4] {
    match filter {
        TRACKING_FILTER_BILINEAR => {
            let x0 = x.floor() as i32;
            let y0 = y.floor() as i32;
            let fx = x - x0 as f32;
            let fy = y - y0 as f32;
            let mut out = [0.0f32; 4];
            for (dx, dy, w) in [
                (0, 0, (1.0 - fx) * (1.0 - fy)),
                (1, 0, fx * (1.0 - fy)),
                (0, 1, (1.0 - fx) * fy),
                (1, 1, fx * fy),
            ] {
                let s = frame.sample_float(x0 + dx, y0 + dy);
                for c in 0..4 {
                    out[c] += s[c] * w;
                }
            }
            out
        }
        TRACKING_FILTER_BICUBIC => {
            let x0 = x.floor() as i32;
            let y0 = y.floor() as i32;
            let fx = x - x0 as f32;
            let fy = y - y0 as f32;
            let mut out = [0.0f32; 4];
            for c in 0..4 {
                let mut rows = [0.0f32; 4];
                for (j, dy) in (-1..=2).enumerate() {
                    let mut cols = [0.0f32; 4];
                    for (i, dx) in (-1..=2).enumerate() {
                        cols[i] = frame.sample_float(x0 + dx, y0 + dy)[c];
                    }
                    rows[j] = catmull_rom(cols, fx);
                }
                out[c] = catmull_rom(rows, fy);
            }
            out
        }
        _ => frame.sample_float(x.round() as i32, y.round() as i32),
    }
}

/// Warp a frame by the stabilization transform for `framenr`.
/// Returns the warped frame plus the applied translation/scale/angle;
/// when stabilization is off the input is returned unchanged.
#[allow(clippy::too_many_arguments)]
pub fn tracking_stabilize_frame(
    tracks: &[Track],
    stab: &Stabilization,
    pixel_aspect: f32,
    animation: StabAnimation,
    framenr: i32,
    frame: &RgbaFrame,
) -> (RgbaFrame, [f32; 2], f32, f32) {
    if stab.flag & TRACKING_2D_STABILIZATION == 0 {
        return (frame.clone(), [0.0, 0.0], 1.0, 0.0);
    }
    let (width, height) = (frame.width(), frame.height());
    let (translation, scale, angle) = tracking_stabilization_data_get(
        tracks,
        stab,
        pixel_aspect,
        animation,
        framenr,
        width,
        height,
    );
    let mat = tracking_stabilization_data_to_mat4(
        width,
        height,
        pixel_aspect,
        translation,
        scale,
        angle,
    );
    // Destination pixels sample backwards through the inverse.
    let inv = mat4_invert(&mat).unwrap_or_else(mat4_identity);
    let mut out_float = vec![0.0f32; (width * height * 4) as usize];
    for y in 0..height {
        for x in 0..width {
            let sx = inv[0][0] * x as f32 + inv[1][0] * y as f32 + inv[3][0];
            let sy = inv[0][1] * x as f32 + inv[1][1] * y as f32 + inv[3][1];
            let sample = sample_filtered(frame, sx, sy, stab.filter);
            let i = ((y * width + x) * 4) as usize;
            out_float[i..i + 4].copy_from_slice(&sample);
        }
    }
    let out = match frame {
        RgbaFrame::Float { .. } => RgbaFrame::Float { width, height, rgba: out_float },
        RgbaFrame::Byte { .. } => RgbaFrame::Byte {
            width,
            height,
            rgba: out_float
                .iter()
                .map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8)
                .collect(),
        },
    };
    (out, translation, scale, angle)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stab_track(positions: &[(i32, [f32; 2])]) -> Track {
        Track {
            name: "T".into(),
            markers: positions
                .iter()
                .map(|&(framenr, pos)| Marker { pos, framenr, flag: 0 })
                .collect(),
            flag: TRACK_USE_2D_STAB | TRACK_USE_2D_STAB_ROT,
            weight_stab: 1.0,
        }
    }

    fn enabled_stab() -> Stabilization {
        Stabilization {
            flag: TRACKING_2D_STABILIZATION,
            anchor_frame: 1,
            ..Stabilization::default()
        }
    }

    #[test]
    fn anchor_frame_has_zero_compensation() {
        let tracks = vec![stab_track(&[(1, [0.5, 0.5]), (2, [0.6, 0.5])])];
        let (translation, scale, angle) = tracking_stabilization_data_get(
            &tracks,
            &enabled_stab(),
            1.0,
            StabAnimation::default(),
            1,
            100,
            100,
        );
        assert!(translation[0].abs() < 1e-4 && translation[1].abs() < 1e-4);
        assert!((scale - 1.0).abs() < 1e-6);
        assert!(angle.abs() < 1e-6);
    }

    #[test]
    fn translation_compensates_track_motion() {
        // Track moves +0.1 in x; compensation shifts image -10px.
        let tracks = vec![stab_track(&[(1, [0.5, 0.5]), (2, [0.6, 0.5])])];
        let (translation, _, _) = tracking_stabilization_data_get(
            &tracks,
            &enabled_stab(),
            1.0,
            StabAnimation::default(),
            2,
            100,
            100,
        );
        assert!((translation[0] + 10.0).abs() < 0.01, "{translation:?}");
        assert!(translation[1].abs() < 0.01);
    }

    #[test]
    fn gap_frame_interpolates() {
        let tracks = vec![stab_track(&[(1, [0.5, 0.5]), (3, [0.7, 0.5])])];
        let (translation, _, _) = tracking_stabilization_data_get(
            &tracks,
            &enabled_stab(),
            1.0,
            StabAnimation::default(),
            2,
            100,
            100,
        );
        assert!((translation[0] + 10.0).abs() < 0.01, "{translation:?}");
    }

    #[test]
    fn disabled_stabilization_is_identity() {
        let tracks = vec![stab_track(&[(1, [0.5, 0.5])])];
        let frame = RgbaFrame::Byte { width: 2, height: 2, rgba: vec![255; 16] };
        let (out, translation, scale, angle) = tracking_stabilize_frame(
            &tracks,
            &Stabilization::default(),
            1.0,
            StabAnimation::default(),
            1,
            &frame,
        );
        assert_eq!(translation, [0.0, 0.0]);
        assert_eq!((scale, angle), (1.0, 0.0));
        match out {
            RgbaFrame::Byte { rgba, .. } => assert!(rgba.iter().all(|v| *v == 255)),
            _ => panic!("byte frame expected"),
        }
    }

    #[test]
    fn warp_shifts_bright_pixel_back() {
        // Bright pixel at x=60 on frame 2 where track sits at 0.6;
        // after compensation it should land near x=50.
        let tracks = vec![stab_track(&[(1, [0.5, 0.5]), (2, [0.6, 0.5])])];
        let (w, h) = (100i32, 100i32);
        let mut rgba = vec![0.0f32; (w * h * 4) as usize];
        let i = ((50 * w + 60) * 4) as usize;
        rgba[i] = 1.0;
        rgba[i + 3] = 1.0;
        let frame = RgbaFrame::Float { width: w, height: h, rgba };
        let mut stab = enabled_stab();
        stab.filter = TRACKING_FILTER_NEAREST;
        let (out, _, _, _) =
            tracking_stabilize_frame(&tracks, &stab, 1.0, StabAnimation::default(), 2, &frame);
        if let RgbaFrame::Float { rgba, .. } = out {
            let at = |x: i32, y: i32| rgba[((y * w + x) * 4) as usize];
            assert!(at(50, 50) > 0.9, "center {}", at(50, 50));
        } else {
            panic!("float frame expected");
        }
    }
}
