//! Rust port of `intern/cycles/bvh/embree.cpp` (own-word reimplementation over stand-ins).
pub const ORIGINAL_PATH: &str = "intern/cycles/bvh/embree.cpp";
pub const ORIGINAL_LINES: u32 = 828;
pub const STATUS: &str = "written-partial: native Embree RTC scene/geometry/buffer calls, motion-vertex packing and gsplat bounds callback omitted; memory/progress callbacks, scene flags and build-quality selection (incl. SYCL high-to-medium workaround), object dispatch, error strings, GPU offload loop and refit decisions modelled over stand-ins";

use std::sync::atomic::{AtomicUsize, Ordering};

/// Memory reported by Embree before a stats sink exists.
pub static UNACCOUNTED_MEM: AtomicUsize = AtomicUsize::new(0);

/// Memory-monitor callback: route signed byte deltas to stats when
/// present, otherwise accumulate them for later accounting.
pub fn rtc_memory_monitor(bytes: isize, stats: Option<&mut (usize, usize)>) -> bool {
    match stats {
        Some((allocated, freed)) => {
            if bytes > 0 {
                *allocated += bytes as usize;
            } else if bytes < 0 {
                *freed += (-bytes) as usize;
            }
        }
        None => {
            if bytes >= 0 {
                UNACCOUNTED_MEM.fetch_add(bytes as usize, Ordering::Relaxed);
            } else {
                UNACCOUNTED_MEM.fetch_sub((-bytes) as usize, Ordering::Relaxed);
            }
        }
    }
    true
}

/// Progress callback throttle: report at most every quarter second;
/// returning false cancels the build.
pub fn rtc_progress(now: f64, last_report: &mut f64, fraction: f64, cancelled: bool) -> Option<(String, bool)> {
    if now - *last_report < 0.25 {
        return None;
    }
    *last_report = now;
    Some((format!("Building BVH {:.0}%", fraction * 100.0), !cancelled))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RtcBuildQuality {
    Low,
    Medium,
    High,
    Refit,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SceneFlags {
    pub dynamic: bool,
    pub compact: bool,
    pub robust: bool,
    pub filter_function_in_arguments: bool,
    pub prefetch_usm_shared_on_gpu: bool,
}

pub fn scene_flags(dynamic: bool, compact: bool) -> SceneFlags {
    SceneFlags {
        dynamic,
        compact,
        robust: true,
        filter_function_in_arguments: true,
        prefetch_usm_shared_on_gpu: false,
    }
}

/// Dynamic builds are low quality (refit-friendly); static builds are
/// high with spatial splits, medium without. High quality on a SYCL
/// device is downgraded to medium as a driver-crash workaround.
pub fn build_quality(dynamic: bool, use_spatial_split: bool, device_is_sycl: bool) -> RtcBuildQuality {
    let quality = if dynamic {
        RtcBuildQuality::Low
    } else if use_spatial_split {
        RtcBuildQuality::High
    } else {
        RtcBuildQuality::Medium
    };
    if quality == RtcBuildQuality::High && device_is_sycl {
        RtcBuildQuality::Medium
    } else {
        quality
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RtcError {
    None,
    Unknown,
    InvalidArgument,
    InvalidOperation,
    OutOfMemory,
    UnsupportedCpu,
    Cancelled,
}

pub fn get_error_string(error: RtcError) -> &'static str {
    match error {
        RtcError::None => "no error",
        RtcError::Unknown => "unknown error",
        RtcError::InvalidArgument => "invalid argument error",
        RtcError::InvalidOperation => "invalid operation error",
        RtcError::OutOfMemory => "out of memory error",
        RtcError::UnsupportedCpu => "unsupported cpu error",
        RtcError::Cancelled => "cancelled",
    }
}

/// Geometry flavour of an object, for build dispatch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GeometryKind {
    Mesh,
    Volume,
    Hair,
    PointCloud,
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ObjectStandIn {
    pub traceable: bool,
    pub instanced: bool,
    pub kind: GeometryKind,
    pub num_triangles: usize,
    pub num_points: usize,
    pub hair_traceable: bool,
    pub has_point_primitive: bool,
    pub has_gsplat_primitive: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AddAction {
    Skip,
    AddObject,
    AddInstance,
    AddTriangles,
    AddCurves,
    AddPoints,
    AddGsplats,
}

/// Top level: skip untraceable objects, instances go through the
/// instance path, everything else is added directly. Lower levels add
/// every object directly.
pub fn build_dispatch(top_level: bool, object: &ObjectStandIn) -> AddAction {
    if top_level {
        if !object.traceable {
            return AddAction::Skip;
        }
        if object.instanced {
            return AddAction::AddInstance;
        }
        return AddAction::AddObject;
    }
    AddAction::AddObject
}

/// Which primitive-adding routine an object needs, by geometry kind
/// and whether it has anything to add.
pub fn add_object_dispatch(object: &ObjectStandIn) -> Vec<AddAction> {
    match object.kind {
        GeometryKind::Mesh | GeometryKind::Volume => {
            if object.num_triangles > 0 {
                vec![AddAction::AddTriangles]
            } else {
                vec![]
            }
        }
        GeometryKind::Hair => {
            if object.hair_traceable {
                vec![AddAction::AddCurves]
            } else {
                vec![]
            }
        }
        GeometryKind::PointCloud => {
            let mut actions = Vec::new();
            if object.num_points > 0 && object.has_point_primitive {
                actions.push(AddAction::AddPoints);
            }
            if object.num_points > 0 && object.has_gsplat_primitive {
                actions.push(AddAction::AddGsplats);
            }
            actions
        }
        GeometryKind::Other => vec![],
    }
}

/// Recorded build sequence over stand-in objects.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EmbreeBuild {
    pub flags: SceneFlags,
    pub quality: RtcBuildQuality,
    pub added: Vec<(usize, AddAction)>,
    pub committed: bool,
    pub cancelled: bool,
}

impl Default for RtcBuildQuality {
    fn default() -> Self {
        RtcBuildQuality::Refit
    }
}

pub fn build_scene(
    top_level: bool,
    dynamic: bool,
    compact: bool,
    use_spatial_split: bool,
    device_is_sycl: bool,
    objects: &[ObjectStandIn],
    cancel_after: Option<usize>,
) -> EmbreeBuild {
    let mut build = EmbreeBuild {
        flags: scene_flags(dynamic, compact),
        quality: build_quality(dynamic, use_spatial_split, device_is_sycl),
        ..Default::default()
    };
    for (i, object) in objects.iter().enumerate() {
        let action = build_dispatch(top_level, object);
        if action != AddAction::Skip {
            build.added.push((i, action));
        }
        if cancel_after == Some(i) {
            build.cancelled = true;
            return build;
        }
    }
    build.committed = true;
    build
}

/// GPU offload: flag every scene for USM prefetch and re-commit,
/// stopping at the first device error.
pub fn offload_scenes_to_gpu(errors: &[RtcError]) -> (usize, RtcError) {
    for (i, error) in errors.iter().enumerate() {
        if *error != RtcError::None {
            return (i, *error);
        }
    }
    (errors.len(), RtcError::None)
}

/// Curve vertex packing shape: each curve contributes its keys, with
/// duplicated end keys for the round-cap segments Embree expects.
pub fn curve_vertex_count(keys_per_curve: &[usize]) -> usize {
    keys_per_curve.iter().map(|k| k + 2).sum()
}

/// Refit is only meaningful for a dynamic scene that already exists.
pub fn can_refit(scene_exists: bool, dynamic: bool) -> bool {
    scene_exists && dynamic
}

#[cfg(test)]
mod tests {
    use super::*;
    fn obj() -> ObjectStandIn {
        ObjectStandIn {
            traceable: true,
            instanced: false,
            kind: GeometryKind::Mesh,
            num_triangles: 10,
            num_points: 0,
            hair_traceable: false,
            has_point_primitive: false,
            has_gsplat_primitive: false,
        }
    }
    #[test]
    fn quality_selection_and_sycl_workaround() {
        assert_eq!(build_quality(true, true, false), RtcBuildQuality::Low);
        assert_eq!(build_quality(false, true, false), RtcBuildQuality::High);
        assert_eq!(build_quality(false, true, true), RtcBuildQuality::Medium);
        assert_eq!(build_quality(false, false, false), RtcBuildQuality::Medium);
    }
    #[test]
    fn build_dispatch_and_cancel() {
        let mut instanced = obj();
        instanced.instanced = true;
        let mut hidden = obj();
        hidden.traceable = false;
        let build = build_scene(true, false, true, true, false, &[obj(), instanced, hidden], None);
        assert_eq!(build.added, vec![(0, AddAction::AddObject), (1, AddAction::AddInstance)]);
        assert!(build.committed && build.flags.compact && build.flags.robust);
        let cancelled = build_scene(true, false, false, true, false, &[obj(), obj()], Some(0));
        assert!(cancelled.cancelled && !cancelled.committed);
    }
    #[test]
    fn callbacks_and_misc() {
        let mut stats = (0usize, 0usize);
        assert!(rtc_memory_monitor(100, Some(&mut stats)));
        assert!(rtc_memory_monitor(-40, Some(&mut stats)));
        assert_eq!(stats, (100, 40));
        let mut last = 0.0;
        assert!(rtc_progress(0.1, &mut last, 0.5, false).is_none());
        let (msg, keep) = rtc_progress(0.3, &mut last, 0.5, true).unwrap();
        assert_eq!(msg, "Building BVH 50%");
        assert!(!keep);
        assert_eq!(offload_scenes_to_gpu(&[RtcError::None, RtcError::OutOfMemory]).0, 1);
        assert_eq!(curve_vertex_count(&[4, 3]), 11);
        assert!(can_refit(true, true) && !can_refit(true, false));
        assert_eq!(get_error_string(RtcError::UnsupportedCpu), "unsupported cpu error");
    }
}
