//! Rust port of upstream Blender file
//! `source/blender/blenkernel/intern/anim_visualization.cc`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Animation-visualization settings defaults and the motion-path cache
//! lifecycle: ensure (with reuse when the frame range still fits), copy,
//! free-cache, and .blend write/read of the point array.
//! Omissions: GPU vertex buffers/batches (the `points_vbo`, `batch_line`,
//! `batch_points` and preview batch handles) are modelled as presence flags
//! that are discarded exactly where upstream discards them; the actual
//! `BlendWriter`/`BlendDataReader` byte format is a plain snapshot struct.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/anim_visualization.cc";
pub const ORIGINAL_LINES: u32 = 253;
pub const STATUS: &str = "written-partial";

// eMotionPaths_ViewFlag
pub const MOTIONPATH_VIEW_FNUMS: i32 = 1 << 0;
pub const MOTIONPATH_VIEW_KFRAS: i32 = 1 << 1;
pub const MOTIONPATH_VIEW_KFNOS: i32 = 1 << 2;
pub const MOTIONPATH_VIEW_KFACT: i32 = 1 << 3;

// eMotionPaths_BakeFlag
pub const MOTIONPATH_BAKE_HEADS: i32 = 1 << 1;
pub const MOTIONPATH_BAKE_HAS_PATHS: i32 = 1 << 2;
pub const MOTIONPATH_BAKE_CAMERA_SPACE: i32 = 1 << 3;

// eMotionPath_Flag
pub const MOTIONPATH_FLAG_BHEAD: i32 = 1 << 0;
pub const MOTIONPATH_FLAG_EDIT: i32 = 1 << 1;
pub const MOTIONPATH_FLAG_CUSTOM: i32 = 1 << 2;
pub const MOTIONPATH_FLAG_LINES: i32 = 1 << 3;
pub const MOTIONPATH_FLAG_BAKE_CAMERA: i32 = 1 << 4;

/// `bAnimVizSettings` (path-related fields).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AnimVizSettings {
    /// Frames before/after the current frame shown for "around" paths.
    pub path_bc: i32,
    pub path_ac: i32,
    /// Bake range start/end frame (inclusive on both ends).
    pub path_sf: i32,
    pub path_ef: i32,
    pub path_viewflag: i32,
    pub path_step: i32,
    pub path_bakeflag: i32,
    /// `eMotionPaths_Range`: 0 scene, 1 selected keys, 2 all keys, 3 manual.
    pub path_range: i32,
}

impl Default for AnimVizSettings {
    fn default() -> Self {
        Self {
            path_bc: 0,
            path_ac: 0,
            path_sf: 0,
            path_ef: 0,
            path_viewflag: 0,
            path_step: 0,
            path_bakeflag: 0,
            path_range: 0,
        }
    }
}

/// `bke::animviz::settings_init`. Note it ORs the heads bake flag in rather
/// than assigning, so pre-existing bake flags survive.
pub fn settings_init(avs: &mut AnimVizSettings) {
    avs.path_bc = 10;
    avs.path_ac = 10;
    avs.path_sf = 1;
    avs.path_ef = 250;
    avs.path_viewflag = MOTIONPATH_VIEW_KFRAS | MOTIONPATH_VIEW_KFNOS;
    avs.path_step = 1;
    avs.path_bakeflag |= MOTIONPATH_BAKE_HEADS;
}

/// `bMotionPathVert`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MotionPathVert {
    pub co: [f32; 3],
    /// eMotionPathVert_Flag bits (selected / keyframe / evaluated).
    pub flag: i32,
}

/// Runtime-only part of a motion path (never written to file).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MotionPathRuntime {
    pub show_preview: bool,
    pub preview_location: [f32; 3],
    /// Presence flags for the discarded-on-free GPU preview handles.
    pub has_vbo_preview: bool,
    pub has_batch_preview: bool,
}

/// `bMotionPath`.
#[derive(Clone, Debug, PartialEq)]
pub struct MotionPath {
    pub points: Vec<MotionPathVert>,
    /// Number of valid points; 0 after the cache is freed.
    pub length: i32,
    pub start_frame: i32,
    /// One past the last baked frame (`path_ef + 1` upstream).
    pub end_frame: i32,
    pub flag: i32,
    pub color: [f32; 3],
    pub color_post: [f32; 3],
    pub line_thickness: i32,
    pub runtime: MotionPathRuntime,
    /// Presence flags for the GPU handles upstream discards with the cache.
    pub has_points_vbo: bool,
    pub has_batch_line: bool,
    pub has_batch_points: bool,
}

impl Default for MotionPath {
    fn default() -> Self {
        Self {
            points: Vec::new(),
            length: 0,
            start_frame: 0,
            end_frame: 0,
            flag: 0,
            color: [0.0; 3],
            color_post: [0.0; 3],
            line_thickness: 0,
            runtime: MotionPathRuntime::default(),
            has_points_vbo: false,
            has_batch_line: false,
            has_batch_points: false,
        }
    }
}

/// `bke::motionpath::free_cache`: drop points and GPU handles, reset length.
pub fn motionpath_free_cache(mpath: &mut MotionPath) {
    mpath.points.clear();
    mpath.points.shrink_to_fit();
    mpath.has_points_vbo = false;
    mpath.has_batch_line = false;
    mpath.has_batch_points = false;
    mpath.runtime.has_vbo_preview = false;
    mpath.runtime.has_batch_preview = false;
    mpath.length = 0;
}

/// `bke::motionpath::copy`: deep-copy points, drop GPU handles (recreated on
/// draw), keep only the preview fields of the runtime.
pub fn motionpath_copy(src: &MotionPath) -> MotionPath {
    MotionPath {
        points: src.points.clone(),
        length: src.length,
        start_frame: src.start_frame,
        end_frame: src.end_frame,
        flag: src.flag,
        color: src.color,
        color_post: src.color_post,
        line_thickness: src.line_thickness,
        runtime: MotionPathRuntime {
            show_preview: src.runtime.show_preview,
            preview_location: src.runtime.preview_location,
            has_vbo_preview: false,
            has_batch_preview: false,
        },
        has_points_vbo: false,
        has_batch_line: false,
        has_batch_points: false,
    }
}

/// Where a motion path lives: on the object, or on one of its pose channels.
/// Mirrors the `pchan ? &ob->pose->avs / &pchan->mpath : &ob->avs / &ob->mpath`
/// selection in `ensure`.
pub struct MotionPathSlot<'a> {
    pub avs: &'a mut AnimVizSettings,
    pub mpath: &'a mut Option<MotionPath>,
    /// Name used in the invalid-range error (pose channel or object name).
    pub owner_name: String,
}

/// `bke::motionpath::ensure`. Returns `Err(report)` with the upstream error
/// message when the frame range is invalid; the slot is left untouched then.
/// An existing path of the right length is reused (only its frame extents and
/// camera-space flag are refreshed); a wrong-sized one has its cache freed
/// and is re-initialized in place.
pub fn motionpath_ensure(slot: &mut MotionPathSlot<'_>) -> Result<(), String> {
    let avs = &mut *slot.avs;
    if avs.path_sf >= avs.path_ef {
        return Err(format!(
            "Motion path frame extents invalid for {} ({} to {}){}",
            slot.owner_name,
            avs.path_sf,
            avs.path_ef,
            if avs.path_sf == avs.path_ef { ", cannot have single-frame paths" } else { "" }
        ));
    }
    // Inclusive on both ends.
    let expected_length = (avs.path_ef - avs.path_sf) + 1;
    debug_assert!(expected_length > 1);

    if let Some(mpath) = slot.mpath.as_mut() {
        set_flag(&mut mpath.flag, MOTIONPATH_FLAG_BAKE_CAMERA,
                 avs.path_bakeflag & MOTIONPATH_BAKE_CAMERA_SPACE != 0);
        if mpath.start_frame != mpath.end_frame && mpath.length == expected_length {
            mpath.start_frame = avs.path_sf;
            mpath.end_frame = avs.path_ef + 1;
            return Ok(());
        }
        motionpath_free_cache(mpath);
    } else {
        *slot.mpath = Some(MotionPath::default());
    }

    let mpath = slot.mpath.as_mut().expect("just ensured");
    mpath.start_frame = avs.path_sf;
    mpath.end_frame = avs.path_ef + 1;
    mpath.length = expected_length;
    set_flag(&mut mpath.flag, MOTIONPATH_FLAG_BHEAD,
             avs.path_bakeflag & MOTIONPATH_BAKE_HEADS != 0);
    set_flag(&mut mpath.flag, MOTIONPATH_FLAG_BAKE_CAMERA,
             avs.path_bakeflag & MOTIONPATH_BAKE_CAMERA_SPACE != 0);
    mpath.color = [1.0, 0.0, 0.0];
    mpath.color_post = [0.1, 1.0, 0.1];
    mpath.line_thickness = 2;
    mpath.flag |= MOTIONPATH_FLAG_LINES;
    mpath.points = vec![MotionPathVert::default(); expected_length as usize];

    avs.path_bakeflag |= MOTIONPATH_BAKE_HAS_PATHS;
    Ok(())
}

fn set_flag(flag: &mut i32, bit: i32, on: bool) {
    if on {
        *flag |= bit;
    } else {
        *flag &= !bit;
    }
}

/// What `blend_write` persists: the struct (runtime zeroed) plus the point
/// array. Reading it back recreates a fresh runtime and no GPU handles.
#[derive(Clone, Debug, PartialEq)]
pub struct MotionPathBlendData {
    pub points: Vec<MotionPathVert>,
    pub length: i32,
    pub start_frame: i32,
    pub end_frame: i32,
    pub flag: i32,
    pub color: [f32; 3],
    pub color_post: [f32; 3],
    pub line_thickness: i32,
}

pub fn motionpath_blend_write(mpath: &MotionPath) -> MotionPathBlendData {
    MotionPathBlendData {
        points: mpath.points.clone(),
        length: mpath.length,
        start_frame: mpath.start_frame,
        end_frame: mpath.end_frame,
        flag: mpath.flag,
        color: mpath.color,
        color_post: mpath.color_post,
        line_thickness: mpath.line_thickness,
    }
}

/// `blend_read_data`: relink the points (validating the stored length
/// against the array, truncating/padding as `BLO_read_array_and_validate_size`
/// would), clear GPU handles, fresh runtime.
pub fn motionpath_blend_read_data(data: MotionPathBlendData) -> MotionPath {
    let mut points = data.points;
    let length = data.length.max(0);
    points.resize(length as usize, MotionPathVert::default());
    MotionPath {
        points,
        length,
        start_frame: data.start_frame,
        end_frame: data.end_frame,
        flag: data.flag,
        color: data.color,
        color_post: data.color_post,
        line_thickness: data.line_thickness,
        runtime: MotionPathRuntime::default(),
        has_points_vbo: false,
        has_batch_line: false,
        has_batch_points: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn slot<'a>(avs: &'a mut AnimVizSettings, mpath: &'a mut Option<MotionPath>)
        -> MotionPathSlot<'a>
    {
        MotionPathSlot { avs, mpath, owner_name: "OBCube".to_owned() }
    }

    #[test]
    fn settings_defaults() {
        let mut avs = AnimVizSettings { path_bakeflag: MOTIONPATH_BAKE_CAMERA_SPACE, ..Default::default() };
        settings_init(&mut avs);
        assert_eq!((avs.path_bc, avs.path_ac, avs.path_sf, avs.path_ef), (10, 10, 1, 250));
        assert_eq!(avs.path_viewflag, MOTIONPATH_VIEW_KFRAS | MOTIONPATH_VIEW_KFNOS);
        // Pre-existing bake flag survives the OR.
        assert_ne!(avs.path_bakeflag & MOTIONPATH_BAKE_CAMERA_SPACE, 0);
        assert_ne!(avs.path_bakeflag & MOTIONPATH_BAKE_HEADS, 0);
    }

    #[test]
    fn ensure_allocates_reuses_and_rejects() {
        let mut avs = AnimVizSettings::default();
        settings_init(&mut avs);
        avs.path_sf = 1;
        avs.path_ef = 10;
        let mut mpath = None;
        motionpath_ensure(&mut slot(&mut avs, &mut mpath)).expect("valid range");
        let path = mpath.as_ref().expect("allocated");
        assert_eq!(path.length, 10);
        assert_eq!(path.end_frame, 11);
        assert_eq!(path.points.len(), 10);
        assert_eq!(path.color, [1.0, 0.0, 0.0]);
        assert_ne!(avs.path_bakeflag & MOTIONPATH_BAKE_HAS_PATHS, 0);

        // Same length, shifted range: reused, extents refreshed.
        avs.path_sf = 5;
        avs.path_ef = 14;
        motionpath_ensure(&mut slot(&mut avs, &mut mpath)).expect("reuse");
        assert_eq!(mpath.as_ref().map(|p| p.start_frame), Some(5));

        // Single-frame range is an error and leaves the path alone.
        avs.path_sf = 7;
        avs.path_ef = 7;
        let err = motionpath_ensure(&mut slot(&mut avs, &mut mpath)).unwrap_err();
        assert!(err.contains("cannot have single-frame paths"), "{err}");
        assert_eq!(mpath.as_ref().map(|p| p.length), Some(10));
    }

    #[test]
    fn copy_and_blend_roundtrip_drop_gpu_handles() {
        let mut avs = AnimVizSettings::default();
        settings_init(&mut avs);
        avs.path_ef = 4;
        let mut mpath = None;
        motionpath_ensure(&mut slot(&mut avs, &mut mpath)).expect("valid");
        let mut path = mpath.expect("allocated");
        path.has_batch_line = true;
        path.runtime.show_preview = true;
        let copied = motionpath_copy(&path);
        assert!(!copied.has_batch_line);
        assert!(copied.runtime.show_preview);
        let read_back = motionpath_blend_read_data(motionpath_blend_write(&path));
        assert_eq!(read_back.length, path.length);
        assert_eq!(read_back.points.len(), path.points.len());
        assert!(!read_back.runtime.show_preview);
    }
}
