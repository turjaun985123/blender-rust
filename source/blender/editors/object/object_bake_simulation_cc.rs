//! Geometry-nodes simulation/bake cache operators.
//! Conversion over stand-ins: simulate-to-frame job, bake request
//! gathering (all simulations, single node), path validation/conflict
//! and overwrite confirmation decisions, delete/pack/unpack dispatch and
//! the seven operator definitions are reproduced. Depsgraph evaluation,
//! bake blob IO and packed-file storage are caller callbacks/data.

pub const ORIGINAL_PATH: &str =
    "source/blender/editors/object/object_bake_simulation.cc";
pub const ORIGINAL_LINES: u32 = 1404;
pub const STATUS: &str =
    "written-partial: depsgraph frame evaluation, bake blob disk IO, packed-file storage and confirm-popup UI are stand-ins/callbacks";

use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorStatus(pub u32);
impl OperatorStatus {
    pub const FINISHED: Self = Self(1);
    pub const CANCELLED: Self = Self(2);
    pub const RUNNING_MODAL: Self = Self(4);
    pub const PASS_THROUGH: Self = Self(8);
    pub const INTERFACE: Self = Self(16);
}
impl std::ops::BitOr for OperatorStatus {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReportLevel { Info, Error }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Report { pub level: ReportLevel, pub message: String }
#[derive(Clone, Debug, Default)]
pub struct ReportList(pub Vec<Report>);
impl ReportList {
    pub fn error(&mut self, m: impl Into<String>) {
        self.0.push(Report { level: ReportLevel::Error, message: m.into() });
    }
    pub fn info(&mut self, m: impl Into<String>) {
        self.0.push(Report { level: ReportLevel::Info, message: m.into() });
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BakeTarget { Packed, Disk }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BakeMode { Animation, Still }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeKind { SimulationOutput, Bake, Other }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CacheStatus { Empty, Baked, Cached }

/// One `NodesModifierBake` entry.
#[derive(Clone, Debug, PartialEq)]
pub struct ModifierBake {
    pub id: i32,
    pub node_kind: NodeKind,
    pub bake_target: BakeTarget,
    pub bake_mode: BakeMode,
    /// Custom bake directory; empty = modifier/default directory.
    pub custom_directory: String,
    pub frame_range: Option<(i32, i32)>,
    pub cache_status: CacheStatus,
    pub has_packed_data: bool,
    pub has_disk_data: bool,
}

/// Nodes modifier stand-in.
#[derive(Clone, Debug, PartialEq)]
pub struct NodesModifier {
    pub name: String,
    pub enabled_realtime: bool,
    pub has_node_group: bool,
    pub node_group_missing: bool,
    pub bake_target: BakeTarget,
    pub bake_directory: String,
    pub bakes: Vec<ModifierBake>,
    /// Bake ids currently requested in the runtime cache.
    pub requested_bakes: BTreeSet<i32>,
}
impl NodesModifier {
    pub fn find_bake(&self, bake_id: i32) -> Option<&ModifierBake> {
        self.bakes.iter().find(|b| b.id == bake_id)
    }
    pub fn find_bake_mut(&mut self, bake_id: i32) -> Option<&mut ModifierBake> {
        self.bakes.iter_mut().find(|b| b.id == bake_id)
    }
    /// `may_have_disk_bake`.
    pub fn may_have_disk_bake(&self) -> bool {
        self.bake_target == BakeTarget::Disk
            || self.bakes.iter().any(|b| b.bake_target == BakeTarget::Disk)
    }
    /// Effective target for one bake (per-bake overrides modifier default
    /// in upstream via `get_node_bake_target`).
    pub fn bake_target_for(&self, bake_id: i32) -> BakeTarget {
        self.find_bake(bake_id).map(|b| b.bake_target)
            .unwrap_or(self.bake_target)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SimObject {
    pub id: u64,
    pub name: String,
    pub editable: bool,
    pub use_simulation_cache: bool,
    pub modifiers: Vec<NodesModifier>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SceneFrames { pub start: i32, pub current: i32, pub end: i32 }

/// Poll context facts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PollContext {
    pub has_active_editable_object: bool,
    pub active_use_simulation_cache: bool,
}

/// `simulate_to_frame_poll`.
pub fn simulate_to_frame_poll(ctx: &PollContext) -> bool {
    ctx.has_active_editable_object
}

/// `bake_simulation_poll` with poll message.
pub fn bake_simulation_poll(ctx: &PollContext) -> (bool, Option<&'static str>) {
    if !ctx.has_active_editable_object {
        return (false, None);
    }
    if !ctx.active_use_simulation_cache {
        return (false, Some("Cache has to be enabled"));
    }
    (true, None)
}

/// Objects an operator acts on: selected set or just the active object.
pub fn operator_objects<'a>(
    selected_flag: bool, active: Option<&'a SimObject>, selected: &'a [SimObject],
) -> Vec<&'a SimObject> {
    if selected_flag {
        selected.iter().collect()
    } else {
        active.into_iter().collect()
    }
}

/* ---------------- simulate to frame ---------------- */

#[derive(Clone, Debug, PartialEq)]
pub struct SimulateToFrameJob {
    pub object_ids: Vec<u64>,
    pub start_frame: i32,
    pub end_frame: i32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct WorkerStatus {
    pub stop: bool,
    pub do_update: bool,
    pub progress: f32,
}

/// `simulate_to_frame_invoke`: job from scene start to current frame.
pub fn simulate_to_frame_invoke(
    selected_flag: bool, active: Option<&SimObject>, selected: &[SimObject],
    scene: SceneFrames,
) -> (SimulateToFrameJob, OperatorStatus) {
    let job = SimulateToFrameJob {
        object_ids: operator_objects(selected_flag, active, selected)
            .iter().map(|o| o.id).collect(),
        start_frame: scene.start,
        end_frame: scene.current,
    };
    (job, OperatorStatus::RUNNING_MODAL)
}

/// `simulate_to_frame_startjob`: reset non-baked simulation caches of
/// editable objects, then step frame by frame (callback = depsgraph
/// update), honouring stop, restoring the original frame afterwards.
/// Returns frames evaluated.
pub fn simulate_to_frame_startjob<F>(
    job: &SimulateToFrameJob, objects: &mut [SimObject],
    scene: &mut SceneFrames, worker: &mut WorkerStatus,
    global_break: bool, mut evaluate_frame: F,
) -> usize where F: FnMut(i32) {
    for object in objects.iter_mut() {
        if !job.object_ids.contains(&object.id) || !object.editable {
            continue;
        }
        for modifier in &mut object.modifiers {
            for bake in &mut modifier.bakes {
                if bake.node_kind == NodeKind::SimulationOutput
                    && bake.cache_status != CacheStatus::Baked {
                    bake.cache_status = CacheStatus::Empty;
                }
            }
        }
    }
    worker.progress = 0.0;
    worker.do_update = true;
    let frame_count = (job.end_frame - job.start_frame + 1).max(1) as f32;
    let progress_per_frame = 1.0 / frame_count;
    let old_frame = scene.current;
    let mut evaluated = 0usize;
    let mut frame = job.start_frame;
    while frame <= job.end_frame {
        if global_break || worker.stop { break; }
        scene.current = frame;
        evaluate_frame(frame);
        evaluated += 1;
        worker.progress += progress_per_frame;
        worker.do_update = true;
        frame += 1;
    }
    scene.current = old_frame;
    worker.progress = 1.0;
    worker.do_update = true;
    evaluated
}

/// Modal shared by simulate/bake jobs.
pub fn job_modal(job_running: bool) -> OperatorStatus {
    if job_running {
        OperatorStatus::PASS_THROUGH
    } else {
        OperatorStatus::FINISHED | OperatorStatus::PASS_THROUGH
    }
}

/* ---------------- bake requests ---------------- */

#[derive(Clone, Debug, PartialEq)]
pub struct NodeBakeRequest {
    pub object_id: u64,
    pub modifier_name: String,
    pub bake_id: i32,
    pub node_kind: NodeKind,
    /// Disk location; `None` = pack into .blend.
    pub path: Option<String>,
    pub frame_start: i32,
    pub frame_end: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BakeRequestsMode { Sync, Async }

#[derive(Clone, Debug, Default, PartialEq)]
pub struct BakeGeometryNodesJob {
    pub bake_requests: Vec<NodeBakeRequest>,
    pub error_message: String,
    pub write_error_message: String,
}

/// Resolve a bake's disk directory: custom per-bake dir wins, else the
/// modifier directory; empty result means undeterminable.
pub fn node_bake_directory(modifier: &NodesModifier, bake: &ModifierBake) -> Option<String> {
    if !bake.custom_directory.is_empty() {
        Some(bake.custom_directory.clone())
    } else if !modifier.bake_directory.is_empty() {
        Some(modifier.bake_directory.clone())
    } else {
        None
    }
}

/// `collect_simulations_to_bake` / `bake_simulation_gather_requests`:
/// every simulation/bake node in enabled modifiers of the chosen objects.
/// Still bakes use the current frame; animation bakes use their range
/// (empty/missing ranges are skipped, as in single-node gathering).
pub fn collect_simulations_to_bake(
    objects: &[&SimObject], scene: SceneFrames, reports: &mut ReportList,
) -> Vec<NodeBakeRequest> {
    let mut requests = Vec::new();
    for object in objects {
        if !object.editable { continue; }
        for modifier in &object.modifiers {
            if !modifier.enabled_realtime || !modifier.has_node_group
                || modifier.node_group_missing {
                continue;
            }
            for bake in &modifier.bakes {
                if !matches!(bake.node_kind,
                             NodeKind::SimulationOutput | NodeKind::Bake) {
                    continue;
                }
                let (frame_start, frame_end) =
                    if bake.node_kind == NodeKind::Bake
                        && bake.bake_mode == BakeMode::Still {
                        (scene.current, scene.current)
                    } else {
                        match bake.frame_range {
                            Some((s, e)) if e >= s => (s, e),
                            _ => continue,
                        }
                    };
                let path = if modifier.bake_target_for(bake.id) == BakeTarget::Disk {
                    match node_bake_directory(modifier, bake) {
                        Some(dir) => Some(dir),
                        None => {
                            reports.info(
                                "Cannot determine bake location on disk. \
                                 Falling back to packed bake.");
                            None
                        }
                    }
                } else {
                    None
                };
                requests.push(NodeBakeRequest {
                    object_id: object.id,
                    modifier_name: modifier.name.clone(),
                    bake_id: bake.id,
                    node_kind: bake.node_kind,
                    path, frame_start, frame_end,
                });
            }
        }
    }
    requests
}

/// `request_bakes_in_modifier_cache` / clear counterpart.
pub fn request_bakes_in_modifier_cache(
    job: &BakeGeometryNodesJob, objects: &mut [SimObject],
) {
    for request in &job.bake_requests {
        if let Some(object) = objects.iter_mut().find(|o| o.id == request.object_id) {
            if let Some(modifier) = object.modifiers.iter_mut()
                .find(|m| m.name == request.modifier_name) {
                modifier.requested_bakes.insert(request.bake_id);
            }
        }
    }
}
pub fn clear_requested_bakes_in_modifier_cache(
    job: &BakeGeometryNodesJob, objects: &mut [SimObject],
) {
    for request in &job.bake_requests {
        if let Some(object) = objects.iter_mut().find(|o| o.id == request.object_id) {
            if let Some(modifier) = object.modifiers.iter_mut()
                .find(|m| m.name == request.modifier_name) {
                modifier.requested_bakes.remove(&request.bake_id);
            }
        }
    }
}

/// `reset_old_bake_cache` + `clear_data_block_references`: a rebake drops
/// the old cache state for that bake.
pub fn reset_old_bake_cache(objects: &mut [SimObject], request: &NodeBakeRequest) {
    if let Some(object) = objects.iter_mut().find(|o| o.id == request.object_id) {
        if let Some(modifier) = object.modifiers.iter_mut()
            .find(|m| m.name == request.modifier_name) {
            if let Some(bake) = modifier.find_bake_mut(request.bake_id) {
                bake.cache_status = CacheStatus::Empty;
            }
        }
    }
}

/// `bake_geometry_nodes_startjob` core: request bakes, evaluate each
/// request frame-by-frame via callback (which writes blobs / packs),
/// stop on cancel, always clear requested flags. A write error keeps
/// already-written frames (recorded separately from fatal errors).
pub fn bake_geometry_nodes_startjob<F>(
    job: &mut BakeGeometryNodesJob, objects: &mut [SimObject],
    worker: &mut WorkerStatus, global_break: bool, mut bake_frame: F,
) -> usize where F: FnMut(&NodeBakeRequest, i32) -> Result<(), String> {
    request_bakes_in_modifier_cache(job, objects);
    let total_frames: i64 = job.bake_requests.iter()
        .map(|r| (r.frame_end - r.frame_start + 1).max(0) as i64).sum();
    let mut done = 0usize;
    'outer: for request in job.bake_requests.clone() {
        reset_old_bake_cache(objects, &request);
        let mut frame = request.frame_start;
        while frame <= request.frame_end {
            if global_break || worker.stop { break 'outer; }
            match bake_frame(&request, frame) {
                Ok(()) => {
                    done += 1;
                    if total_frames > 0 {
                        worker.progress = done as f32 / total_frames as f32;
                        worker.do_update = true;
                    }
                }
                Err(message) => {
                    job.write_error_message = message;
                    break 'outer;
                }
            }
            frame += 1;
        }
        // Mark baked on success of the whole range.
        if let Some(object) = objects.iter_mut().find(|o| o.id == request.object_id) {
            if let Some(modifier) = object.modifiers.iter_mut()
                .find(|m| m.name == request.modifier_name) {
                if let Some(bake) = modifier.find_bake_mut(request.bake_id) {
                    bake.cache_status = CacheStatus::Baked;
                    if request.path.is_some() {
                        bake.has_disk_data = true;
                    } else {
                        bake.has_packed_data = true;
                    }
                }
            }
        }
    }
    clear_requested_bakes_in_modifier_cache(job, objects);
    worker.progress = 1.0;
    worker.do_update = true;
    done
}

/// `start_bake_job`: no requests cancels; sync runs inline (finished),
/// async registers modal job.
pub fn start_bake_job(
    requests: Vec<NodeBakeRequest>, mode: BakeRequestsMode,
) -> Result<(BakeGeometryNodesJob, OperatorStatus), OperatorStatus> {
    if requests.is_empty() {
        return Err(OperatorStatus::CANCELLED);
    }
    let status = match mode {
        BakeRequestsMode::Sync => OperatorStatus::FINISHED,
        BakeRequestsMode::Async => OperatorStatus::RUNNING_MODAL,
    };
    Ok((BakeGeometryNodesJob { bake_requests: requests, ..Default::default() },
        status))
}

/* ---------------- path validation ---------------- */

/// Normalized path key (`PathStringHash`/`PathStringEquality`): upstream
/// compares normalized paths; here: trim trailing separators, collapse
/// duplicate separators and `.` components.
pub fn normalize_bake_path(path: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => { parts.pop(); }
            other => parts.push(other),
        }
    }
    let prefix = if path.starts_with('/') { "/" } else { "" };
    format!("{prefix}{}", parts.join("/"))
}

/// `bake_directory_has_data`: both `meta/` and `blobs/` must exist.
pub fn bake_directory_has_data(has_meta_dir: bool, has_blobs_dir: bool) -> bool {
    has_meta_dir && has_blobs_dir
}

/// `initialize_modifier_bake_directory_if_necessary`: assign the default
/// directory (escaped template form supplied by caller) when a disk bake
/// has none; reports the assignment.
pub fn initialize_modifier_bake_directory_if_necessary(
    object_name: &str, modifier: &mut NodesModifier,
    default_directory: &str, reports: &mut ReportList,
) -> bool {
    if !modifier.bake_directory.is_empty() || !modifier.may_have_disk_bake() {
        return false;
    }
    modifier.bake_directory = default_directory.to_string();
    reports.info(format!(
        "Bake directory for modifier \"{}\" on object \"{}\" set to \"{}\"",
        modifier.name, object_name, default_directory));
    true
}

/// `bake_simulation_get_path_users`: count modifiers writing to each
/// normalized directory. Modifiers whose bakes all have custom dirs
/// contribute those dirs instead of the modifier dir.
pub fn bake_simulation_get_path_users(objects: &[&SimObject])
    -> BTreeMap<String, usize> {
    let mut users: BTreeMap<String, usize> = BTreeMap::new();
    for object in objects {
        for modifier in &object.modifiers {
            if !modifier.may_have_disk_bake() { continue; }
            let custom_dirs: Vec<&str> = modifier.bakes.iter()
                .filter(|b| b.bake_target == BakeTarget::Disk)
                .map(|b| b.custom_directory.as_str()).collect();
            let all_custom = !custom_dirs.is_empty()
                && custom_dirs.iter().all(|d| !d.is_empty());
            if all_custom {
                for dir in custom_dirs {
                    *users.entry(normalize_bake_path(dir)).or_insert(0) += 1;
                }
            } else if !modifier.bake_directory.is_empty() {
                *users.entry(normalize_bake_path(&modifier.bake_directory))
                    .or_insert(0) += 1;
            }
        }
    }
    users
}

/// Invoke decision (`bake_simulation_invoke`): path conflicts cancel;
/// existing bake data needs overwrite confirmation; else start async job.
#[derive(Clone, Debug, PartialEq)]
pub enum BakeInvokeDecision {
    Cancelled,
    ConfirmOverwrite { message: &'static str },
    StartJob,
}
pub fn bake_simulation_invoke_decision(
    path_users: &BTreeMap<String, usize>,
    directories_with_data: &BTreeSet<String>,
    reports: &mut ReportList,
) -> BakeInvokeDecision {
    let mut has_conflict = false;
    let mut has_existing = false;
    for (path, count) in path_users {
        if *count > 1 {
            reports.error(format!(
                "Multiple caches are writing to the same bake directory: {path}"));
            has_conflict = true;
        }
        if directories_with_data.contains(path) {
            has_existing = true;
        }
    }
    if has_conflict {
        BakeInvokeDecision::Cancelled
    } else if has_existing {
        BakeInvokeDecision::ConfirmOverwrite {
            message: "Overwrite existing bake data?",
        }
    } else {
        BakeInvokeDecision::StartJob
    }
}

/* ---------------- delete / single-node ops ---------------- */

/// `try_delete_bake`: clears packed + disk state and cache status.
/// Returns whether anything was deleted.
pub fn try_delete_bake(
    objects: &mut [SimObject], object_id: u64, modifier_name: &str,
    bake_id: i32, reports: &mut ReportList,
) -> bool {
    let Some(object) = objects.iter_mut().find(|o| o.id == object_id) else {
        return false;
    };
    let Some(modifier) = object.modifiers.iter_mut()
        .find(|m| m.name == modifier_name) else { return false };
    let Some(bake) = modifier.find_bake_mut(bake_id) else { return false };
    let had = bake.has_packed_data || bake.has_disk_data
        || bake.cache_status == CacheStatus::Baked;
    bake.has_packed_data = false;
    bake.has_disk_data = false;
    bake.cache_status = CacheStatus::Empty;
    if had {
        reports.info(format!("Deleted bake {bake_id} of modifier \"{modifier_name}\""));
    }
    had
}

/// `delete_baked_simulation_exec`.
pub fn delete_baked_simulation_exec(
    objects: &mut [SimObject], selected_flag: bool,
    active_id: Option<u64>, selected_ids: &[u64], reports: &mut ReportList,
) -> OperatorStatus {
    let ids: Vec<u64> = if selected_flag {
        selected_ids.to_vec()
    } else {
        active_id.into_iter().collect()
    };
    if ids.is_empty() {
        return OperatorStatus::CANCELLED;
    }
    // Collect targets first (mutable borrow during deletion).
    let mut targets: Vec<(u64, String, i32)> = Vec::new();
    for object in objects.iter().filter(|o| ids.contains(&o.id)) {
        for modifier in &object.modifiers {
            for bake in &modifier.bakes {
                targets.push((object.id, modifier.name.clone(), bake.id));
            }
        }
    }
    for (object_id, modifier_name, bake_id) in targets {
        try_delete_bake(objects, object_id, &modifier_name, bake_id, reports);
    }
    OperatorStatus::FINISHED
}

/// Lookup result for single-bake operators (`modifier_name` + `bake_id`
/// plus ID-lookup object).
#[derive(Clone, Debug, PartialEq)]
pub struct SingleBakeLookup {
    pub object_id: u64,
    pub modifier_name: String,
    pub bake_id: i32,
}
pub fn lookup_single_bake(
    objects: &[SimObject], object_id: Option<u64>,
    modifier_name: &str, bake_id: i32,
) -> Option<SingleBakeLookup> {
    let object = objects.iter().find(|o| Some(o.id) == object_id)?;
    let modifier = object.modifiers.iter().find(|m| m.name == modifier_name)?;
    modifier.find_bake(bake_id)?;
    Some(SingleBakeLookup {
        object_id: object.id, modifier_name: modifier_name.to_string(), bake_id,
    })
}

/// `bake_single_node_gather_bake_request`: validates modifier/node, still
/// bakes delete the old bake first and use the current frame.
pub fn bake_single_node_gather_bake_request(
    objects: &mut [SimObject], object_id: Option<u64>, modifier_name: &str,
    bake_id: i32, scene: SceneFrames, reports: &mut ReportList,
) -> Vec<NodeBakeRequest> {
    let Some(lookup) = lookup_single_bake(objects, object_id, modifier_name, bake_id)
    else { return Vec::new() };
    let object = objects.iter().find(|o| o.id == lookup.object_id).unwrap();
    let modifier = object.modifiers.iter()
        .find(|m| m.name == modifier_name).unwrap();
    if !modifier.has_node_group || modifier.node_group_missing {
        return Vec::new();
    }
    if !modifier.enabled_realtime {
        reports.error("Modifier containing the node is disabled");
        return Vec::new();
    }
    let bake = modifier.find_bake(bake_id).unwrap().clone();
    if !matches!(bake.node_kind, NodeKind::SimulationOutput | NodeKind::Bake) {
        return Vec::new();
    }
    let path = if modifier.bake_target_for(bake_id) == BakeTarget::Disk {
        match node_bake_directory(modifier, &bake) {
            Some(dir) => Some(dir),
            None => {
                reports.info("Cannot determine bake location on disk. \
                              Falling back to packed bake.");
                None
            }
        }
    } else {
        None
    };
    let (frame_start, frame_end) =
        if bake.node_kind == NodeKind::Bake && bake.bake_mode == BakeMode::Still {
            try_delete_bake(objects, lookup.object_id, modifier_name, bake_id, reports);
            (scene.current, scene.current)
        } else {
            match bake.frame_range {
                Some((s, e)) if e >= s => (s, e),
                _ => return Vec::new(),
            }
        };
    vec![NodeBakeRequest {
        object_id: lookup.object_id, modifier_name: modifier_name.to_string(),
        bake_id, node_kind: bake.node_kind, path, frame_start, frame_end,
    }]
}

/// `delete_single_bake_exec`.
pub fn delete_single_bake_exec(
    objects: &mut [SimObject], object_id: Option<u64>, modifier_name: &str,
    bake_id: i32, reports: &mut ReportList,
) -> OperatorStatus {
    if lookup_single_bake(objects, object_id, modifier_name, bake_id).is_none() {
        return OperatorStatus::CANCELLED;
    }
    try_delete_bake(objects, object_id.unwrap(), modifier_name, bake_id, reports);
    OperatorStatus::FINISHED
}

/// `pack_single_bake_exec`: disk bake → packed; needs a determinable path.
pub fn pack_single_bake_exec(
    objects: &mut [SimObject], object_id: Option<u64>, modifier_name: &str,
    bake_id: i32, reports: &mut ReportList,
) -> OperatorStatus {
    let Some(lookup) = lookup_single_bake(objects, object_id, modifier_name, bake_id)
    else { return OperatorStatus::CANCELLED };
    let object = objects.iter_mut().find(|o| o.id == lookup.object_id).unwrap();
    let modifier = object.modifiers.iter_mut()
        .find(|m| m.name == modifier_name).unwrap();
    let bake = modifier.find_bake(bake_id).unwrap().clone();
    if node_bake_directory(modifier, &bake).is_none() {
        return OperatorStatus::CANCELLED;
    }
    let bake = modifier.find_bake_mut(bake_id).unwrap();
    if bake.has_disk_data {
        bake.has_packed_data = true;
        bake.has_disk_data = false;
        reports.info(format!("Packed bake {bake_id}"));
    }
    OperatorStatus::FINISHED
}

/// Unpack methods (`PF_*`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnpackMethod { UseLocal, WriteLocal, UseOriginal, WriteOriginal }
impl UnpackMethod {
    pub fn identifier(self) -> &'static str {
        match self {
            Self::UseLocal => "USE_LOCAL",
            Self::WriteLocal => "WRITE_LOCAL",
            Self::UseOriginal => "USE_ORIGINAL",
            Self::WriteOriginal => "WRITE_ORIGINAL",
        }
    }
    pub fn description(self) -> &'static str {
        match self {
            Self::UseLocal =>
                "Use bake from current directory (create when necessary)",
            Self::WriteLocal =>
                "Write bake to current directory (overwrite existing bake)",
            Self::UseOriginal =>
                "Use bake in original location (create when necessary)",
            Self::WriteOriginal =>
                "Write bake to original location (overwrite existing file)",
        }
    }
}

/// `unpack_single_bake_invoke` shows the method popup (INTERFACE);
/// exec moves packed data to disk.
pub fn unpack_single_bake_invoke() -> OperatorStatus {
    OperatorStatus::INTERFACE
}
pub fn unpack_single_bake_exec(
    objects: &mut [SimObject], object_id: Option<u64>, modifier_name: &str,
    bake_id: i32, method: UnpackMethod, reports: &mut ReportList,
) -> OperatorStatus {
    let Some(lookup) = lookup_single_bake(objects, object_id, modifier_name, bake_id)
    else { return OperatorStatus::CANCELLED };
    let object = objects.iter_mut().find(|o| o.id == lookup.object_id).unwrap();
    let modifier = object.modifiers.iter_mut()
        .find(|m| m.name == modifier_name).unwrap();
    let bake = modifier.find_bake_mut(bake_id).unwrap();
    if bake.has_packed_data {
        bake.has_disk_data = true;
        bake.has_packed_data = false;
        reports.info(format!("Unpacked bake {bake_id} ({})", method.identifier()));
    }
    OperatorStatus::FINISHED
}

/* ---------------- operator definitions ---------------- */

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PropDef {
    pub name: &'static str,
    pub kind: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub default: &'static str,
    pub range: Option<(i64, i64)>,
}
const SELECTED_BAKE: PropDef = PropDef {
    name: "selected", kind: "bool", label: "Selected",
    description: "Bake cache on all selected objects",
    default: "false", range: None,
};
const SELECTED_CALC: PropDef = PropDef {
    name: "selected", kind: "bool", label: "Selected",
    description: "Calculate all selected objects instead of just the active object",
    default: "false", range: None,
};
const SELECTED_DELETE: PropDef = PropDef {
    name: "selected", kind: "bool", label: "Selected",
    description: "Delete cache on all selected objects",
    default: "false", range: None,
};
/// `single_bake_operator_props` (+ ID lookup properties).
pub const SINGLE_BAKE_PROPS: &[PropDef] = &[
    PropDef { name: "modifier_name", kind: "string", label: "Modifier Name",
              description: "Name of the modifier that contains the node",
              default: "", range: None },
    PropDef { name: "bake_id", kind: "int", label: "Bake ID",
              description: "Nested node id of the node",
              default: "0", range: Some((0, i32::MAX as i64)) },
];
pub const UNPACK_PROPS: &[PropDef] = &[
    PropDef { name: "modifier_name", kind: "string", label: "Modifier Name",
              description: "Name of the modifier that contains the node",
              default: "", range: None },
    PropDef { name: "bake_id", kind: "int", label: "Bake ID",
              description: "Nested node id of the node",
              default: "0", range: Some((0, i32::MAX as i64)) },
    PropDef { name: "method", kind: "enum", label: "Method",
              description: "How to unpack", default: "USE_LOCAL", range: None },
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OperatorDef {
    pub name: &'static str,
    pub description: &'static str,
    pub idname: &'static str,
    pub exec: Option<&'static str>,
    pub invoke: Option<&'static str>,
    pub modal: Option<&'static str>,
    pub poll: &'static str,
    pub props: &'static [PropDef],
}
const fn op(name: &'static str, description: &'static str, idname: &'static str,
            exec: Option<&'static str>, invoke: Option<&'static str>,
            modal: Option<&'static str>, poll: &'static str,
            props: &'static [PropDef]) -> OperatorDef {
    OperatorDef { name, description, idname, exec, invoke, modal, poll, props }
}

pub const OPERATOR_DEFS: &[OperatorDef] = &[
    op("Calculate Simulation to Frame",
       "Calculate simulations in geometry nodes modifiers from the start to current frame",
       "OBJECT_OT_simulation_nodes_cache_calculate_to_frame",
       None, Some("simulate_to_frame_invoke"), Some("simulate_to_frame_modal"),
       "simulate_to_frame_poll", &[SELECTED_CALC]),
    op("Bake Simulation", "Bake simulations in geometry nodes modifiers",
       "OBJECT_OT_simulation_nodes_cache_bake",
       Some("bake_simulation_exec"), Some("bake_simulation_invoke"),
       Some("bake_simulation_modal"), "bake_simulation_poll", &[SELECTED_BAKE]),
    op("Delete Cached Simulation",
       "Delete cached/baked simulations in geometry nodes modifiers",
       "OBJECT_OT_simulation_nodes_cache_delete",
       Some("delete_baked_simulation_exec"), None, None,
       "ED_operator_object_active_editable", &[SELECTED_DELETE]),
    op("Bake Geometry Node", "Bake a single bake node or simulation",
       "OBJECT_OT_geometry_node_bake_single",
       Some("bake_single_node_exec"), Some("bake_single_node_invoke"),
       Some("bake_single_node_modal"), "ED_operator_object_active_editable",
       SINGLE_BAKE_PROPS),
    op("Delete Geometry Node Bake",
       "Delete baked data of a single bake node or simulation",
       "OBJECT_OT_geometry_node_bake_delete_single",
       Some("delete_single_bake_exec"), None, None,
       "ED_operator_object_active_editable", SINGLE_BAKE_PROPS),
    op("Pack Geometry Node Bake",
       "Pack baked data from disk into the .blend file",
       "OBJECT_OT_geometry_node_bake_pack_single",
       Some("pack_single_bake_exec"), None, None,
       "ED_operator_object_active_editable", SINGLE_BAKE_PROPS),
    op("Unpack Geometry Node Bake",
       "Unpack baked data from the .blend file to disk",
       "OBJECT_OT_geometry_node_bake_unpack_single",
       Some("unpack_single_bake_exec"), Some("unpack_single_bake_invoke"),
       None, "ED_operator_object_active_editable", UNPACK_PROPS),
];

#[cfg(test)]
mod tests {
    use super::*;
    fn bake(id: i32, kind: NodeKind) -> ModifierBake {
        ModifierBake {
            id, node_kind: kind, bake_target: BakeTarget::Disk,
            bake_mode: BakeMode::Animation, custom_directory: String::new(),
            frame_range: Some((1, 10)), cache_status: CacheStatus::Cached,
            has_packed_data: false, has_disk_data: false,
        }
    }
    fn object() -> SimObject {
        SimObject {
            id: 1, name: "Cube".into(), editable: true,
            use_simulation_cache: true,
            modifiers: vec![NodesModifier {
                name: "GeometryNodes".into(), enabled_realtime: true,
                has_node_group: true, node_group_missing: false,
                bake_target: BakeTarget::Disk,
                bake_directory: "/tmp/bake/".into(),
                bakes: vec![bake(3, NodeKind::SimulationOutput)],
                requested_bakes: BTreeSet::new(),
            }],
        }
    }
    #[test]
    fn polls() {
        let ctx = PollContext { has_active_editable_object: true,
                                active_use_simulation_cache: false };
        assert!(simulate_to_frame_poll(&ctx));
        assert_eq!(bake_simulation_poll(&ctx),
                   (false, Some("Cache has to be enabled")));
    }
    #[test]
    fn simulate_steps_and_restores_frame() {
        let mut objects = vec![object()];
        let mut scene = SceneFrames { start: 1, current: 5, end: 10 };
        let (job, status) = simulate_to_frame_invoke(
            false, Some(&objects[0].clone()), &[], scene);
        assert_eq!(status, OperatorStatus::RUNNING_MODAL);
        let mut worker = WorkerStatus::default();
        let mut frames = Vec::new();
        let n = simulate_to_frame_startjob(
            &job, &mut objects, &mut scene, &mut worker, false,
            |f| frames.push(f));
        assert_eq!(n, 5);
        assert_eq!(frames, vec![1, 2, 3, 4, 5]);
        assert_eq!(scene.current, 5);
        // Non-baked cache was reset.
        assert_eq!(objects[0].modifiers[0].bakes[0].cache_status,
                   CacheStatus::Empty);
    }
    #[test]
    fn collect_and_run_bake_job() {
        let mut objects = vec![object()];
        let scene = SceneFrames { start: 1, current: 5, end: 10 };
        let mut reports = ReportList::default();
        let requests = collect_simulations_to_bake(
            &[&objects[0].clone()], scene, &mut reports);
        assert_eq!(requests.len(), 1);
        assert_eq!(requests[0].path.as_deref(), Some("/tmp/bake/"));
        let (mut job, _) = start_bake_job(requests, BakeRequestsMode::Sync).unwrap();
        let mut worker = WorkerStatus::default();
        let done = bake_geometry_nodes_startjob(
            &mut job, &mut objects, &mut worker, false, |_, _| Ok(()));
        assert_eq!(done, 10);
        assert_eq!(objects[0].modifiers[0].bakes[0].cache_status,
                   CacheStatus::Baked);
        assert!(objects[0].modifiers[0].requested_bakes.is_empty());
    }
    #[test]
    fn path_conflict_and_overwrite_decisions() {
        let a = object();
        let mut b = object();
        b.id = 2;
        b.modifiers[0].bake_directory = "/tmp//bake".into();
        let users = bake_simulation_get_path_users(&[&a, &b]);
        assert_eq!(users["/tmp/bake"], 2);
        let mut reports = ReportList::default();
        assert_eq!(bake_simulation_invoke_decision(
                       &users, &BTreeSet::new(), &mut reports),
                   BakeInvokeDecision::Cancelled);
        let users = bake_simulation_get_path_users(&[&a]);
        let existing = BTreeSet::from(["/tmp/bake".to_string()]);
        assert!(matches!(bake_simulation_invoke_decision(
                             &users, &existing, &mut reports),
                         BakeInvokeDecision::ConfirmOverwrite { .. }));
        assert_eq!(bake_simulation_invoke_decision(
                       &users, &BTreeSet::new(), &mut reports),
                   BakeInvokeDecision::StartJob);
    }
    #[test]
    fn single_still_bake_deletes_old_and_uses_current() {
        let mut objects = vec![object()];
        objects[0].modifiers[0].bakes[0].node_kind = NodeKind::Bake;
        objects[0].modifiers[0].bakes[0].bake_mode = BakeMode::Still;
        objects[0].modifiers[0].bakes[0].has_disk_data = true;
        let scene = SceneFrames { start: 1, current: 7, end: 10 };
        let mut reports = ReportList::default();
        let requests = bake_single_node_gather_bake_request(
            &mut objects, Some(1), "GeometryNodes", 3, scene, &mut reports);
        assert_eq!(requests.len(), 1);
        assert_eq!((requests[0].frame_start, requests[0].frame_end), (7, 7));
        assert!(!objects[0].modifiers[0].bakes[0].has_disk_data);
    }
    #[test]
    fn pack_unpack_delete_round_trip() {
        let mut objects = vec![object()];
        objects[0].modifiers[0].bakes[0].has_disk_data = true;
        let mut reports = ReportList::default();
        assert_eq!(pack_single_bake_exec(
                       &mut objects, Some(1), "GeometryNodes", 3, &mut reports),
                   OperatorStatus::FINISHED);
        assert!(objects[0].modifiers[0].bakes[0].has_packed_data);
        assert_eq!(unpack_single_bake_exec(
                       &mut objects, Some(1), "GeometryNodes", 3,
                       UnpackMethod::UseLocal, &mut reports),
                   OperatorStatus::FINISHED);
        assert!(objects[0].modifiers[0].bakes[0].has_disk_data);
        assert_eq!(delete_single_bake_exec(
                       &mut objects, Some(1), "GeometryNodes", 3, &mut reports),
                   OperatorStatus::FINISHED);
        assert!(!objects[0].modifiers[0].bakes[0].has_disk_data);
        assert_eq!(delete_single_bake_exec(
                       &mut objects, Some(99), "GeometryNodes", 3, &mut reports),
                   OperatorStatus::CANCELLED);
    }
    #[test]
    fn operator_table() {
        assert_eq!(OPERATOR_DEFS.len(), 7);
        assert_eq!(OPERATOR_DEFS[1].idname,
                   "OBJECT_OT_simulation_nodes_cache_bake");
        assert_eq!(normalize_bake_path("/a//b/./c/../d/"), "/a/b/d");
        assert!(bake_directory_has_data(true, true));
        assert!(!bake_directory_has_data(true, false));
    }
}
