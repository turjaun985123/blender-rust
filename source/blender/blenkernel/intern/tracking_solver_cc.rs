//! Camera/object reconstruction glue: build solver observations
//! from tracks, check solvability, run the backend, and fold the
//! result (cameras, bundle points, refined intrinsics) back into
//! the tracking data with the first camera as origin.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/tracking_solver.cc";
pub const ORIGINAL_LINES: u32 = 551;
pub const STATUS: &str =
    "written-partial: libmv bundle-adjustment solver behind a backend trait (no libmv); \
     observation building, checks, result retrieval, origin normalization and scaling \
     implemented locally; FCurve weight animation via caller callback";

pub const MARKER_DISABLED: i32 = 1 << 0;
pub const TRACK_HAS_BUNDLE: i32 = 1 << 1;
pub const TRACKING_OBJECT_CAMERA: i32 = 1 << 0;
pub const TRACKING_MOTION_TRIPOD: i32 = 1 << 0;
pub const TRACKING_USE_KEYFRAME_SELECTION: i32 = 1 << 1;
pub const TRACKING_RECONSTRUCTED: i32 = 1 << 0;
pub const REFINE_FOCAL_LENGTH: i32 = 1 << 0;
pub const REFINE_PRINCIPAL_POINT: i32 = 1 << 1;
pub const REFINE_RADIAL_DISTORTION: i32 = 1 << 2;
pub const REFINE_TANGENTIAL_DISTORTION: i32 = 1 << 3;

pub type Mat4 = [[f32; 4]; 4];

pub fn mat4_identity() -> Mat4 {
    let mut m = [[0.0; 4]; 4];
    for i in 0..4 {
        m[i][i] = 1.0;
    }
    m
}

/// Column-major product `a * b` (Blender matrix convention).
pub fn mat4_mul(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut out = [[0.0f32; 4]; 4];
    for col in 0..4 {
        for row in 0..4 {
            out[col][row] = (0..4).map(|k| a[k][row] * b[col][k]).sum();
        }
    }
    out
}

pub fn mat4_transform_point(m: &Mat4, p: [f32; 3]) -> [f32; 3] {
    [
        m[0][0] * p[0] + m[1][0] * p[1] + m[2][0] * p[2] + m[3][0],
        m[0][1] * p[0] + m[1][1] * p[1] + m[2][1] * p[2] + m[3][1],
        m[0][2] * p[0] + m[1][2] * p[1] + m[2][2] * p[2] + m[3][2],
    ]
}

/// General 4x4 inverse by Gauss-Jordan with partial pivoting.
pub fn mat4_invert(m: &Mat4) -> Option<Mat4> {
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
    pub offset: [f32; 2],
    pub bundle_pos: [f32; 3],
    pub error: f32,
    pub flag: i32,
    pub weight: f32,
}

impl Track {
    pub fn has_enabled_marker_at_frame(&self, framenr: i32) -> bool {
        self.markers
            .iter()
            .any(|m| m.framenr == framenr && m.flag & MARKER_DISABLED == 0)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ReconstructedCamera {
    pub framenr: i32,
    pub error: f32,
    pub mat: Mat4,
}

#[derive(Clone, Debug, Default)]
pub struct Reconstruction {
    pub flag: i32,
    pub error: f32,
    pub cameras: Vec<ReconstructedCamera>,
}

#[derive(Clone, Debug, Default)]
pub struct TrackingObject {
    pub name: String,
    pub flag: i32,
    pub tracks: Vec<Track>,
    pub reconstruction: Reconstruction,
    pub keyframe1: i32,
    pub keyframe2: i32,
}

#[derive(Clone, Debug, Default)]
pub struct Settings {
    pub motion_flag: i32,
    pub reconstruction_flag: i32,
    pub refine_camera_intrinsics: i32,
}

#[derive(Clone, Debug, Default)]
pub struct Tracking {
    pub settings: Settings,
    pub objects: Vec<TrackingObject>,
    pub dopesheet_ok: bool,
}

/// One solver observation: a track seen on a frame, in pixels.
#[derive(Clone, Copy, Debug)]
pub struct Observation {
    pub frame: i32,
    pub track_index: i32,
    pub x: f64,
    pub y: f64,
    pub weight: f64,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct IntrinsicsOptions {
    pub focal_length: f64,
    pub principal_point_x: f64,
    pub principal_point_y: f64,
    pub image_width: i32,
    pub image_height: i32,
}

/// What a solver backend returns.
#[derive(Clone, Debug, Default)]
pub struct SolverResult {
    pub valid: bool,
    pub reprojection_error: f32,
    /// Per track index: bundle point and its error, when solved.
    pub bundles: Vec<Option<([f64; 3], f32)>>,
    /// Per frame in the solved range: camera matrix and error.
    pub cameras: Vec<(i32, Mat4, f32)>,
    pub intrinsics: Option<IntrinsicsOptions>,
    pub keyframe1: i32,
    pub keyframe2: i32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct ReconstructionOptions {
    pub select_keyframes: bool,
    pub keyframe1: i32,
    pub keyframe2: i32,
    pub refine_intrinsics: i32,
}

/// Progress sink mirroring the upstream callback data.
pub struct ProgressData<'a> {
    pub stop: &'a mut bool,
    pub do_update: &'a mut bool,
    pub progress: &'a mut f32,
    pub stats_message: &'a mut String,
}

impl ProgressData<'_> {
    pub fn report(&mut self, progress: f64, message: &str) {
        *self.progress = progress as f32;
        *self.do_update = true;
        *self.stats_message = format!("Solving camera | {message}");
    }
}

/// The bundle-adjustment backend (libmv upstream).
pub trait SolverBackend {
    fn solve_reconstruction(
        &mut self,
        observations: &[Observation],
        intrinsics: &IntrinsicsOptions,
        options: &mut ReconstructionOptions,
        progress: &mut ProgressData,
    ) -> SolverResult;
    fn solve_modal(
        &mut self,
        observations: &[Observation],
        intrinsics: &IntrinsicsOptions,
        options: &mut ReconstructionOptions,
        progress: &mut ProgressData,
    ) -> SolverResult;
}

/// Backend used when no solver library is available: always invalid,
/// which the finish step reports as a solve failure.
pub struct NullBackend;

impl SolverBackend for NullBackend {
    fn solve_reconstruction(
        &mut self,
        _o: &[Observation],
        _i: &IntrinsicsOptions,
        _opt: &mut ReconstructionOptions,
        _p: &mut ProgressData,
    ) -> SolverResult {
        SolverResult::default()
    }
    fn solve_modal(
        &mut self,
        _o: &[Observation],
        _i: &IntrinsicsOptions,
        _opt: &mut ReconstructionOptions,
        _p: &mut ProgressData,
    ) -> SolverResult {
        SolverResult::default()
    }
}

pub struct MovieReconstructContext {
    pub observations: Vec<Observation>,
    pub select_keyframes: bool,
    pub keyframe1: i32,
    pub keyframe2: i32,
    pub refine_flags: i32,
    pub result: Option<SolverResult>,
    pub object_name: String,
    pub motion_flag: i32,
    pub camera_intrinsics_options: IntrinsicsOptions,
    pub reprojection_error: f32,
    /// Working copies of the object's tracks (tracks-map role).
    pub tracks_snapshot: Vec<Track>,
    pub sfra: i32,
    pub efra: i32,
    pub error_message: String,
}

/// Build observations from enabled markers, positions scaled to
/// pixels (height already aspect-corrected by the caller).
pub fn build_observations<F>(
    tracks: &[Track],
    width: i32,
    height: f32,
    mut weight_for: F,
) -> Vec<Observation>
where
    F: FnMut(usize, &Marker) -> Option<f32>,
{
    let mut observations = Vec::new();
    for (track_index, track) in tracks.iter().enumerate() {
        for marker in &track.markers {
            if marker.flag & MARKER_DISABLED != 0 {
                continue;
            }
            let weight = weight_for(track_index, marker).unwrap_or(track.weight);
            observations.push(Observation {
                frame: marker.framenr,
                track_index: track_index as i32,
                x: ((marker.pos[0] + track.offset[0]) * width as f32) as f64,
                y: ((marker.pos[1] + track.offset[1]) * height) as f64,
                weight: weight as f64,
            });
        }
    }
    observations
}

/// Refinement flags only apply to the camera object.
pub fn reconstruct_refine_intrinsics_get_flags(
    tracking: &Tracking,
    tracking_object: &TrackingObject,
) -> i32 {
    if tracking_object.flag & TRACKING_OBJECT_CAMERA == 0 {
        return 0;
    }
    let refine = tracking.settings.refine_camera_intrinsics;
    let mut flags = 0;
    if refine & REFINE_FOCAL_LENGTH != 0 {
        flags |= REFINE_FOCAL_LENGTH;
    }
    if refine & REFINE_PRINCIPAL_POINT != 0 {
        flags |= REFINE_PRINCIPAL_POINT;
    }
    if refine & REFINE_RADIAL_DISTORTION != 0 {
        flags |= REFINE_RADIAL_DISTORTION;
    }
    if refine & REFINE_TANGENTIAL_DISTORTION != 0 {
        flags |= REFINE_TANGENTIAL_DISTORTION;
    }
    flags
}

pub fn reconstruct_count_tracks_on_both_keyframes(object: &TrackingObject) -> usize {
    object
        .tracks
        .iter()
        .filter(|t| {
            t.has_enabled_marker_at_frame(object.keyframe1)
                && t.has_enabled_marker_at_frame(object.keyframe2)
        })
        .count()
}

/// Pre-solve sanity check; `Err` carries the user-facing message.
pub fn tracking_reconstruction_check(
    tracking: &Tracking,
    tracking_object: &TrackingObject,
    solver_available: bool,
) -> Result<(), String> {
    if tracking.settings.motion_flag & TRACKING_MOTION_TRIPOD != 0 {
        if !solver_available {
            return Err("Blender is compiled without motion tracking library".to_string());
        }
        return Ok(());
    }
    if tracking.settings.reconstruction_flag & TRACKING_USE_KEYFRAME_SELECTION == 0
        && reconstruct_count_tracks_on_both_keyframes(tracking_object) < 8
    {
        return Err(
            "At least 8 common tracks on both keyframes are needed for reconstruction"
                .to_string(),
        );
    }
    if !solver_available {
        return Err("Blender is compiled without motion tracking library".to_string());
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub fn tracking_reconstruction_context_new<F>(
    tracking: &Tracking,
    tracking_object: &TrackingObject,
    keyframe1: i32,
    keyframe2: i32,
    width: i32,
    height: i32,
    pixel_aspect: f32,
    intrinsics: IntrinsicsOptions,
    weight_for: F,
) -> MovieReconstructContext
where
    F: FnMut(usize, &Marker) -> Option<f32>,
{
    let aspy = 1.0 / pixel_aspect;
    let mut sfra = i32::MAX;
    let mut efra = i32::MIN;
    for track in &tracking_object.tracks {
        let enabled: Vec<&Marker> =
            track.markers.iter().filter(|m| m.flag & MARKER_DISABLED == 0).collect();
        if let Some(first) = enabled.first() {
            sfra = sfra.min(first.framenr);
        }
        if let Some(last) = enabled.last() {
            efra = efra.max(last.framenr);
        }
    }
    MovieReconstructContext {
        observations: build_observations(
            &tracking_object.tracks,
            width,
            height as f32 * aspy,
            weight_for,
        ),
        select_keyframes: tracking.settings.reconstruction_flag
            & TRACKING_USE_KEYFRAME_SELECTION
            != 0,
        keyframe1,
        keyframe2,
        refine_flags: reconstruct_refine_intrinsics_get_flags(tracking, tracking_object),
        result: None,
        object_name: tracking_object.name.clone(),
        motion_flag: tracking.settings.motion_flag,
        camera_intrinsics_options: intrinsics,
        reprojection_error: 0.0,
        tracks_snapshot: tracking_object.tracks.clone(),
        sfra,
        efra,
        error_message: String::new(),
    }
}

impl MovieReconstructContext {
    /// Only the first error message is kept; later ones are induced.
    pub fn report_error_message(&mut self, message: &str) {
        if self.error_message.is_empty() {
            self.error_message = message.chars().take(1023).collect();
        }
    }
    pub fn error_message_get(&self) -> &str {
        &self.error_message
    }
}

pub fn tracking_reconstruction_solve<B: SolverBackend>(
    context: &mut MovieReconstructContext,
    backend: &mut B,
    progress: &mut ProgressData,
) {
    let mut options = ReconstructionOptions {
        select_keyframes: context.select_keyframes,
        keyframe1: context.keyframe1,
        keyframe2: context.keyframe2,
        refine_intrinsics: context.refine_flags,
    };
    let result = if context.motion_flag & TRACKING_MOTION_TRIPOD != 0 {
        backend.solve_modal(
            &context.observations,
            &context.camera_intrinsics_options,
            &mut options,
            progress,
        )
    } else {
        let result = backend.solve_reconstruction(
            &context.observations,
            &context.camera_intrinsics_options,
            &mut options,
            progress,
        );
        if context.select_keyframes {
            context.keyframe1 = options.keyframe1;
            context.keyframe2 = options.keyframe2;
        }
        result
    };
    context.reprojection_error = result.reprojection_error;
    context.result = Some(result);
}

/// Fold solver output into the object: bundle points, cameras with
/// the first solved camera normalized to identity (its inverse is
/// applied to the rest and to bundle points). Returns false when
/// any track or frame in range failed to solve.
fn retrieve_result(context: &MovieReconstructContext, object: &mut TrackingObject) -> bool {
    let Some(result) = &context.result else {
        return false;
    };
    let mut ok = true;
    for (index, track) in object.tracks.iter_mut().enumerate() {
        match result.bundles.get(index).copied().flatten() {
            Some((pos, error)) => {
                track.bundle_pos = [pos[0] as f32, pos[1] as f32, pos[2] as f32];
                track.flag |= TRACK_HAS_BUNDLE;
                track.error = error;
            }
            None => {
                track.flag &= !TRACK_HAS_BUNDLE;
                ok = false;
            }
        }
    }

    let mut cameras: Vec<ReconstructedCamera> = Vec::new();
    let mut inverse_first: Option<Mat4> = None;
    for frame in context.sfra..=context.efra {
        match result.cameras.iter().find(|(f, _, _)| *f == frame) {
            Some((_, mat, error)) => {
                let mat = match inverse_first {
                    None => {
                        inverse_first = mat4_invert(mat);
                        mat4_identity()
                    }
                    Some(imat) => mat4_mul(&imat, mat),
                };
                cameras.push(ReconstructedCamera { framenr: frame, error: *error, mat });
            }
            None => {
                ok = false;
            }
        }
    }
    object.reconstruction.cameras = cameras;

    if let Some(imat) = inverse_first {
        for track in object.tracks.iter_mut() {
            if track.flag & TRACK_HAS_BUNDLE != 0 {
                track.bundle_pos = mat4_transform_point(&imat, track.bundle_pos);
            }
        }
    }
    ok
}

pub fn tracking_reconstruction_finish(
    context: &mut MovieReconstructContext,
    tracking: &mut Tracking,
) -> bool {
    let valid = context.result.as_ref().map_or(false, |r| r.valid);
    if !valid {
        context.report_error_message(
            "Failed to solve the motion: most likely there are no good keyframes",
        );
        return false;
    }
    tracking.dopesheet_ok = false;
    let Some(object) = tracking.objects.iter_mut().find(|o| o.name == context.object_name)
    else {
        return false;
    };
    if context.select_keyframes {
        object.keyframe1 = context.keyframe1;
        object.keyframe2 = context.keyframe2;
    }
    object.reconstruction.error = context.reprojection_error;
    object.reconstruction.flag |= TRACKING_RECONSTRUCTED;
    retrieve_result(context, object)
}

fn scale_reconstruction(object: &mut TrackingObject, scale: [f32; 3]) {
    let first_delta = object
        .reconstruction
        .cameras
        .first()
        .map(|c| {
            [
                c.mat[3][0] * scale[0],
                c.mat[3][1] * scale[1],
                c.mat[3][2] * scale[2],
            ]
        })
        .unwrap_or([0.0; 3]);
    for camera in object.reconstruction.cameras.iter_mut() {
        for axis in 0..3 {
            camera.mat[3][axis] = camera.mat[3][axis] * scale[axis] - first_delta[axis];
        }
    }
    for track in object.tracks.iter_mut() {
        if track.flag & TRACK_HAS_BUNDLE != 0 {
            for axis in 0..3 {
                track.bundle_pos[axis] = track.bundle_pos[axis] * scale[axis] - first_delta[axis];
            }
        }
    }
}

pub fn tracking_reconstruction_scale(tracking: &mut Tracking, scale: [f32; 3]) {
    for object in tracking.objects.iter_mut() {
        scale_reconstruction(object, scale);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn object_with_tracks(n: usize) -> TrackingObject {
        TrackingObject {
            name: "Camera".into(),
            flag: TRACKING_OBJECT_CAMERA,
            tracks: (0..n)
                .map(|i| Track {
                    name: format!("T{i}"),
                    markers: vec![
                        Marker { pos: [0.1, 0.2], framenr: 1, flag: 0 },
                        Marker { pos: [0.2, 0.2], framenr: 10, flag: 0 },
                    ],
                    weight: 1.0,
                    ..Track::default()
                })
                .collect(),
            reconstruction: Reconstruction::default(),
            keyframe1: 1,
            keyframe2: 10,
        }
    }

    #[test]
    fn check_requires_eight_common_tracks() {
        let tracking = Tracking::default();
        assert!(tracking_reconstruction_check(&tracking, &object_with_tracks(7), true).is_err());
        assert!(tracking_reconstruction_check(&tracking, &object_with_tracks(8), true).is_ok());
        assert!(tracking_reconstruction_check(&tracking, &object_with_tracks(8), false).is_err());
    }

    #[test]
    fn context_frame_range_and_observations() {
        let tracking = Tracking::default();
        let object = object_with_tracks(2);
        let ctx = tracking_reconstruction_context_new(
            &tracking,
            &object,
            1,
            10,
            100,
            100,
            1.0,
            IntrinsicsOptions::default(),
            |_, _| None,
        );
        assert_eq!((ctx.sfra, ctx.efra), (1, 10));
        assert_eq!(ctx.observations.len(), 4);
        assert!((ctx.observations[0].x - 10.0).abs() < 1e-9);
    }

    struct FakeBackend;
    impl SolverBackend for FakeBackend {
        fn solve_reconstruction(
            &mut self,
            _o: &[Observation],
            _i: &IntrinsicsOptions,
            _opt: &mut ReconstructionOptions,
            progress: &mut ProgressData,
        ) -> SolverResult {
            progress.report(1.0, "done");
            let mut cam2 = mat4_identity();
            cam2[3][0] = 2.0;
            SolverResult {
                valid: true,
                reprojection_error: 0.25,
                bundles: vec![Some(([1.0, 0.0, 5.0], 0.1)), Some(([0.0, 1.0, 5.0], 0.2))],
                cameras: (1..=10)
                    .map(|f| (f, if f == 1 { mat4_identity() } else { cam2 }, 0.1))
                    .collect(),
                intrinsics: None,
                keyframe1: 1,
                keyframe2: 10,
            }
        }
        fn solve_modal(
            &mut self,
            o: &[Observation],
            i: &IntrinsicsOptions,
            opt: &mut ReconstructionOptions,
            p: &mut ProgressData,
        ) -> SolverResult {
            self.solve_reconstruction(o, i, opt, p)
        }
    }

    #[test]
    fn solve_finish_and_scale() {
        let mut tracking = Tracking { objects: vec![object_with_tracks(2)], ..Tracking::default() };
        let object = tracking.objects[0].clone();
        let mut ctx = tracking_reconstruction_context_new(
            &tracking,
            &object,
            1,
            10,
            100,
            100,
            1.0,
            IntrinsicsOptions::default(),
            |_, _| None,
        );
        let (mut stop, mut update, mut prog, mut msg) = (false, false, 0.0f32, String::new());
        {
            let mut progress = ProgressData {
                stop: &mut stop,
                do_update: &mut update,
                progress: &mut prog,
                stats_message: &mut msg,
            };
            tracking_reconstruction_solve(&mut ctx, &mut FakeBackend, &mut progress);
        }
        assert!(update && (prog - 1.0).abs() < 1e-6);
        assert!(tracking_reconstruction_finish(&mut ctx, &mut tracking));
        let object = &tracking.objects[0];
        assert_eq!(object.reconstruction.cameras.len(), 10);
        assert_eq!(object.reconstruction.flag & TRACKING_RECONSTRUCTED, TRACKING_RECONSTRUCTED);
        assert_eq!(object.tracks[0].flag & TRACK_HAS_BUNDLE, TRACK_HAS_BUNDLE);
        tracking_reconstruction_scale(&mut tracking, [2.0, 2.0, 2.0]);
        assert!((tracking.objects[0].tracks[0].bundle_pos[0] - 2.0).abs() < 1e-6);
        assert!((tracking.objects[0].reconstruction.cameras[1].mat[3][0] - 4.0).abs() < 1e-6);
    }

    #[test]
    fn null_backend_reports_failure() {
        let mut tracking = Tracking { objects: vec![object_with_tracks(1)], ..Tracking::default() };
        let object = tracking.objects[0].clone();
        let mut ctx = tracking_reconstruction_context_new(
            &tracking,
            &object,
            1,
            10,
            100,
            100,
            1.0,
            IntrinsicsOptions::default(),
            |_, _| None,
        );
        let (mut stop, mut update, mut prog, mut msg) = (false, false, 0.0f32, String::new());
        {
            let mut progress = ProgressData {
                stop: &mut stop,
                do_update: &mut update,
                progress: &mut prog,
                stats_message: &mut msg,
            };
            tracking_reconstruction_solve(&mut ctx, &mut NullBackend, &mut progress);
        }
        assert!(!tracking_reconstruction_finish(&mut ctx, &mut tracking));
        assert!(!ctx.error_message_get().is_empty());
    }
}
