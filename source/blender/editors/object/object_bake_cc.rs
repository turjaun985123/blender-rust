//! Multires bake operator (`OBJECT_OT_bake_image`) and its job plumbing.
//! Conversion over stand-ins: validation (`multiresbake_check`), image
//! clearing, job snapshot/start/free, modal ESC handling and dispatch are
//! reproduced; the actual `RE_multires_bake_images` rasterizer and real
//! image buffers are caller callbacks / pixel vectors.

pub const ORIGINAL_PATH: &str = "source/blender/editors/object/object_bake.cc";
pub const ORIGINAL_LINES: u32 = 569;
pub const STATUS: &str =
    "written-partial: RE_multires_bake_images rasterizer, real ImBuf/image-tile storage, sculpt flush and WM job system are stand-ins";

use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorStatus(pub u32);
impl OperatorStatus {
    pub const FINISHED: Self = Self(1);
    pub const CANCELLED: Self = Self(2);
    pub const RUNNING_MODAL: Self = Self(4);
    pub const PASS_THROUGH: Self = Self(8);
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
    pub fn error(&mut self, msg: impl Into<String>) {
        self.0.push(Report { level: ReportLevel::Error, message: msg.into() });
    }
    pub fn has_error(&self) -> bool {
        self.0.iter().any(|r| r.level == ReportLevel::Error)
    }
}

/// Bake pass kinds relevant here (`R_BAKE_*` subset).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BakeType {
    Combined, AmbientOcclusion, Normals, Displacement, VectorDisplacement,
    Diffuse, Glossy, Other(i32),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BakeMarginType { Extend, AdjacentFaces }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BakeSpace { Object, Tangent }

/// Scene bake settings snapshot (`scene->r.bake` fields read by this file).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SceneBakeSettings {
    pub bake_type: BakeType,
    pub margin: i32,
    pub margin_type: BakeMarginType,
    pub displacement_space: BakeSpace,
    pub clear: bool,
    pub low_resolution_mesh: bool,
    pub multires: bool,
}
impl Default for SceneBakeSettings {
    fn default() -> Self {
        Self { bake_type: BakeType::Combined, margin: 16,
               margin_type: BakeMarginType::AdjacentFaces,
               displacement_space: BakeSpace::Tangent,
               clear: true, low_resolution_mesh: false, multires: false }
    }
}

/// One image tile buffer stand-in.
#[derive(Clone, Debug, PartialEq)]
pub struct ImageTile {
    pub tile_number: i32,
    pub width: usize,
    pub height: usize,
    pub channels: usize,
    pub can_contain_alpha: bool,
    pub has_byte_data: bool,
    pub has_float_data: bool,
    /// RGBA float pixels, row-major; empty when unallocated.
    pub pixels: Vec<[f32; 4]>,
}
impl ImageTile {
    pub fn new(tile_number: i32, width: usize, height: usize) -> Self {
        Self { tile_number, width, height, channels: 4, can_contain_alpha: true,
               has_byte_data: false, has_float_data: true,
               pixels: vec![[0.0; 4]; width * height] }
    }
    pub fn fill(&mut self, color: [f32; 4]) {
        if self.pixels.len() != self.width * self.height {
            self.pixels.resize(self.width * self.height, color);
        }
        for p in &mut self.pixels { *p = color; }
    }
    fn supported(&self) -> bool {
        // Upstream: buffer must exist; float buffers need 0 or 4 channels.
        if !self.has_byte_data && !self.has_float_data { return false; }
        if self.has_float_data && !matches!(self.channels, 0 | 4) { return false; }
        true
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Image {
    pub id: u64,
    pub name: String,
    pub tiles: Vec<ImageTile>,
    /// `ID_TAG_DOIT` scratch tag.
    pub tag_doit: bool,
}

/// Modifier stand-in; only multires identity/level/enabled matter.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Modifier {
    pub name: String,
    pub is_multires: bool,
    pub multires_levels: i32,
    pub enabled_realtime: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MeshObject {
    pub id: u64,
    pub name: String,
    pub is_mesh: bool,
    pub modifiers: Vec<Modifier>,
    pub uv_map_names: Vec<String>,
    pub faces_num: usize,
    /// Per-face material index; empty means all slot 0.
    pub material_indices: Vec<i32>,
    /// Active image per material slot (`totcol` entries), by image id.
    pub slot_images: Vec<Option<u64>>,
}

impl MeshObject {
    pub fn multires_modifier(&self) -> Option<&Modifier> {
        self.modifiers.iter().find(|m| m.is_multires)
    }
    /// Modifiers after the multires one (must none be realtime-enabled).
    fn enabled_after_multires(&self) -> bool {
        let Some(pos) = self.modifiers.iter().position(|m| m.is_multires) else {
            return false;
        };
        self.modifiers[pos + 1..].iter().any(|m| m.enabled_realtime)
    }
}

/// `bake_object_image_get`: active image for material slot `mat_nr`.
pub fn bake_object_image_get<'a>(
    object: &MeshObject, images: &'a [Image], mat_nr: i32,
) -> Option<&'a Image> {
    let id = object.slot_images.get(mat_nr as usize).copied().flatten()?;
    images.iter().find(|i| i.id == id)
}
/// `bake_object_image_get_array`: one entry per material slot.
pub fn bake_object_image_get_array(object: &MeshObject) -> Vec<Option<u64>> {
    object.slot_images.clone()
}

/// `multiresbake_check`: every selected object must be a mesh whose last
/// enabled modifier is multires with levels, be UV-unwrapped, and have a
/// supported active image for every used material. First failure reports
/// and stops (upstream breaks out of the base loop).
pub fn multiresbake_check(
    objects: &[MeshObject], images: &[Image], reports: &mut ReportList,
) -> bool {
    for object in objects {
        if !object.is_mesh {
            reports.error("Baking of multires data only works with an active mesh object");
            return false;
        }
        let ok = match object.multires_modifier() {
            Some(mmd) => mmd.multires_levels > 0 && !object.enabled_after_multires(),
            None => false,
        };
        if !ok {
            reports.error("Multires data baking requires multi-resolution object");
            return false;
        }
        if object.uv_map_names.is_empty() {
            reports.error("Mesh should be unwrapped before multires data baking");
            return false;
        }
        // Material slots actually referenced by faces.
        let mut used: BTreeSet<i32> = BTreeSet::new();
        if object.material_indices.is_empty() {
            if object.faces_num > 0 { used.insert(0); }
        } else {
            used.extend(object.material_indices.iter().copied());
        }
        for mat_nr in used {
            let Some(image) = bake_object_image_get(object, images, mat_nr) else {
                reports.error("You should have active texture to use multires baker");
                return false;
            };
            for tile in &image.tiles {
                if tile.width == 0 || tile.height == 0 {
                    reports.error("Baking should happen to image with image buffer");
                    return false;
                }
                if !tile.supported() {
                    reports.error("Baking to unsupported image type");
                    return false;
                }
            }
        }
    }
    true
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClearFlag { None, TangentNormal, Displacement }
impl ClearFlag {
    pub fn for_bake_type(t: BakeType) -> Self {
        match t {
            BakeType::Normals => Self::TangentNormal,
            BakeType::Displacement => Self::Displacement,
            _ => Self::None,
        }
    }
    /// Clear colour, honouring alpha-capable buffers (upstream constants).
    pub fn color(self, can_contain_alpha: bool) -> [f32; 4] {
        let a = if can_contain_alpha { 0.0 } else { 1.0 };
        match self {
            Self::TangentNormal => [0.5, 0.5, 1.0, a],
            Self::Displacement => [0.5, 0.5, 0.5, a],
            Self::None => [0.0, 0.0, 0.0, a],
        }
    }
}

/// `clear_single_image`: no-op if already tagged; fills every tile, tags.
pub fn clear_single_image(image: &mut Image, flag: ClearFlag) {
    if image.tag_doit { return; }
    for tile in &mut image.tiles {
        let color = flag.color(tile.can_contain_alpha);
        tile.fill(color);
        image.tag_doit = true;
    }
}

/// `clear_images_poly`: clear tags, clear each distinct image once, clear
/// tags again — shared images are filled exactly once.
pub fn clear_images_poly(images: &mut [Image], slot_ids: &[Option<u64>], flag: ClearFlag) {
    let wanted: BTreeSet<u64> = slot_ids.iter().flatten().copied().collect();
    for image in images.iter_mut().filter(|i| wanted.contains(&i.id)) {
        image.tag_doit = false;
    }
    for image in images.iter_mut().filter(|i| wanted.contains(&i.id)) {
        clear_single_image(image, flag);
    }
    for image in images.iter_mut().filter(|i| wanted.contains(&i.id)) {
        image.tag_doit = false;
    }
}

/// Per-object job data (`MultiresBakerJobData`).
#[derive(Clone, Debug, PartialEq)]
pub struct MultiresBakerJobData {
    pub object_id: u64,
    pub ob_image: Vec<Option<u64>>,
    pub base_mesh_object_id: u64,
    pub has_multires_modifier: bool,
    /// Images written by the bake (filled by startjob).
    pub images: BTreeSet<u64>,
}

/// Job descriptor (`MultiresBakeJob`): settings snapshotted at init so UI
/// changes during the job do not affect it.
#[derive(Clone, Debug, PartialEq)]
pub struct MultiresBakeJob {
    pub data: Vec<MultiresBakerJobData>,
    pub bake_clear: bool,
    pub bake_margin: i32,
    pub bake_margin_type: BakeMarginType,
    pub bake_type: BakeType,
    pub displacement_space: BakeSpace,
    pub use_low_resolution_mesh: bool,
}

/// Margin type rule shared by locked exec and job init: normals force Extend.
pub fn effective_margin_type(settings: &SceneBakeSettings) -> BakeMarginType {
    if settings.bake_type == BakeType::Normals {
        BakeMarginType::Extend
    } else {
        settings.margin_type
    }
}

/// `init_multiresbake_job`.
pub fn init_multiresbake_job(
    settings: &SceneBakeSettings, objects: &[MeshObject],
) -> MultiresBakeJob {
    MultiresBakeJob {
        data: objects.iter().map(|object| MultiresBakerJobData {
            object_id: object.id,
            ob_image: bake_object_image_get_array(object),
            base_mesh_object_id: object.id,
            has_multires_modifier: object.multires_modifier().is_some(),
            images: BTreeSet::new(),
        }).collect(),
        bake_clear: settings.clear,
        bake_margin: settings.margin,
        bake_margin_type: effective_margin_type(settings),
        bake_type: settings.bake_type,
        displacement_space: settings.displacement_space,
        use_low_resolution_mesh: settings.low_resolution_mesh,
    }
}

/// Parameters handed to the (stand-in) multires rasterizer per object.
#[derive(Clone, Debug, PartialEq)]
pub struct MultiresBakeRender {
    pub object_id: u64,
    pub ob_image: Vec<Option<u64>>,
    pub bake_margin: i32,
    pub bake_margin_type: BakeMarginType,
    pub bake_type: BakeType,
    pub displacement_space: BakeSpace,
    pub use_low_resolution_mesh: bool,
    pub num_total_objects: usize,
    pub num_baked_objects: usize,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct WorkerStatus {
    pub stop: bool,
    pub do_update: bool,
    pub progress: f32,
}

/// `multiresbake_startjob`: optional clear pass, then bake each object,
/// recording written images and progress counts. Returns baked count.
pub fn multiresbake_startjob<F>(
    job: &mut MultiresBakeJob, images: &mut [Image],
    worker: &mut WorkerStatus, mut bake_images: F,
) -> usize where F: FnMut(&MultiresBakeRender, &mut [Image]) -> BTreeSet<u64> {
    if job.bake_clear {
        let flag = ClearFlag::for_bake_type(job.bake_type);
        // Collect slot lists first to avoid borrow overlap.
        let slots: Vec<Vec<Option<u64>>> =
            job.data.iter().map(|d| d.ob_image.clone()).collect();
        for slot_ids in &slots {
            clear_images_poly(images, slot_ids, flag);
        }
    }
    let total = job.data.len();
    let mut baked = 0usize;
    for index in 0..total {
        if worker.stop { break; }
        let render = MultiresBakeRender {
            object_id: job.data[index].object_id,
            ob_image: job.data[index].ob_image.clone(),
            bake_margin: job.bake_margin,
            bake_margin_type: job.bake_margin_type,
            bake_type: job.bake_type,
            displacement_space: job.displacement_space,
            use_low_resolution_mesh: job.use_low_resolution_mesh,
            num_total_objects: total,
            num_baked_objects: baked,
        };
        let written = bake_images(&render, images);
        job.data[index].images = written;
        baked += 1;
        worker.progress = baked as f32 / total.max(1) as f32;
        worker.do_update = true;
    }
    baked
}

/// `multiresbake_freejob` is plain drop in Rust; kept as named function.
pub fn multiresbake_freejob(job: MultiresBakeJob) { drop(job); }

/// `multiresbake_image_exec_locked`: synchronous path (no job system).
pub fn multiresbake_image_exec_locked<F>(
    settings: &SceneBakeSettings, objects: &[MeshObject], images: &mut [Image],
    reports: &mut ReportList, mut bake_images: F,
) -> OperatorStatus where F: FnMut(&MultiresBakeRender, &mut [Image]) -> BTreeSet<u64> {
    if !multiresbake_check(objects, images, reports) {
        return OperatorStatus::CANCELLED;
    }
    if settings.clear {
        let flag = ClearFlag::for_bake_type(settings.bake_type);
        for object in objects {
            clear_images_poly(images, &bake_object_image_get_array(object), flag);
        }
    }
    let mut baked = 0usize;
    for object in objects {
        let render = MultiresBakeRender {
            object_id: object.id,
            ob_image: bake_object_image_get_array(object),
            bake_margin: settings.margin,
            bake_margin_type: effective_margin_type(settings),
            bake_type: settings.bake_type,
            displacement_space: settings.displacement_space,
            use_low_resolution_mesh: settings.low_resolution_mesh,
            num_total_objects: objects.len(),
            num_baked_objects: baked,
        };
        bake_images(&render, images);
        baked += 1;
    }
    if baked == 0 {
        reports.error("No objects found to bake from");
    }
    OperatorStatus::FINISHED
}

/// Outcome of starting the async job (`multiresbake_image_exec`): upstream
/// registers a WM job + modal handler and returns RUNNING_MODAL.
#[derive(Clone, Debug, PartialEq)]
pub struct StartedJob {
    pub job: MultiresBakeJob,
    pub title: &'static str,
    pub timer_seconds: f32,
    pub status: OperatorStatus,
}

pub fn multiresbake_image_exec(
    settings: &SceneBakeSettings, objects: &[MeshObject], images: &[Image],
    reports: &mut ReportList,
) -> Result<StartedJob, OperatorStatus> {
    if !multiresbake_check(objects, images, reports) {
        return Err(OperatorStatus::CANCELLED);
    }
    let job = init_multiresbake_job(settings, objects);
    if job.data.is_empty() {
        reports.error("No objects found to bake from");
        return Err(OperatorStatus::CANCELLED);
    }
    Ok(StartedJob {
        job, title: "Baking Multires...", timer_seconds: 0.5,
        status: OperatorStatus::RUNNING_MODAL,
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EventType { Escape, Other }

/// `objects_bake_render_modal`: finished+pass-through when no job runs;
/// ESC while running stays modal (note: upstream multires modal does not
/// set the break flag, unlike the render-bake modal), else pass-through.
pub fn objects_bake_render_modal(job_running: bool, event: EventType) -> OperatorStatus {
    if !job_running {
        return OperatorStatus::FINISHED | OperatorStatus::PASS_THROUGH;
    }
    match event {
        EventType::Escape => OperatorStatus::RUNNING_MODAL,
        EventType::Other => OperatorStatus::PASS_THROUGH,
    }
}

/// `is_multires_bake`.
pub fn is_multires_bake(settings: &SceneBakeSettings) -> bool {
    matches!(settings.bake_type,
        BakeType::Normals | BakeType::Displacement
        | BakeType::VectorDisplacement | BakeType::AmbientOcclusion)
        && settings.multires
}

/// `objects_bake_render_invoke` / `bake_image_exec` dispatch. Invoke always
/// goes through the job path (upstream, despite the name); exec asserts
/// multires and uses the locked path. Both emit a render-result notifier,
/// represented by the returned flag.
pub fn objects_bake_render_invoke(
    settings: &SceneBakeSettings, objects: &[MeshObject], images: &[Image],
    reports: &mut ReportList,
) -> (Result<StartedJob, OperatorStatus>, bool) {
    (multiresbake_image_exec(settings, objects, images, reports), true)
}

pub fn bake_image_exec<F>(
    settings: &SceneBakeSettings, objects: &[MeshObject], images: &mut [Image],
    reports: &mut ReportList, bake_images: F,
) -> (OperatorStatus, bool)
where F: FnMut(&MultiresBakeRender, &mut [Image]) -> BTreeSet<u64> {
    if !is_multires_bake(settings) {
        return (OperatorStatus::CANCELLED, false);
    }
    let status = multiresbake_image_exec_locked(settings, objects, images, reports, bake_images);
    (status, true)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorDef {
    pub name: &'static str,
    pub description: &'static str,
    pub idname: &'static str,
    pub exec: &'static str,
    pub invoke: Option<&'static str>,
    pub modal: Option<&'static str>,
    pub poll: &'static str,
    pub flags: u32,
}

/// `OBJECT_OT_bake_image` (no register/undo flags upstream).
pub fn object_ot_bake_image() -> OperatorDef {
    OperatorDef {
        name: "Bake",
        description: "Bake image textures of selected objects",
        idname: "OBJECT_OT_bake_image",
        exec: "bake_image_exec",
        invoke: Some("objects_bake_render_invoke"),
        modal: Some("objects_bake_render_modal"),
        poll: "ED_operator_object_active",
        flags: 0,
    }
}
pub const OPERATORS: &[fn() -> OperatorDef] = &[object_ot_bake_image];

#[cfg(test)]
mod tests {
    use super::*;
    fn image(id: u64) -> Image {
        Image { id, name: format!("img{id}"), tiles: vec![ImageTile::new(1001, 2, 2)],
                tag_doit: false }
    }
    fn object() -> MeshObject {
        MeshObject {
            id: 1, name: "Cube".into(), is_mesh: true,
            modifiers: vec![Modifier { name: "Multires".into(), is_multires: true,
                                       multires_levels: 2, enabled_realtime: true }],
            uv_map_names: vec!["UVMap".into()], faces_num: 6,
            material_indices: vec![0; 6], slot_images: vec![Some(10)],
        }
    }
    #[test]
    fn check_accepts_valid_and_rejects_each_gate() {
        let images = vec![image(10)];
        let mut r = ReportList::default();
        assert!(multiresbake_check(&[object()], &images, &mut r));
        let mut o = object(); o.is_mesh = false;
        assert!(!multiresbake_check(&[o], &images, &mut r));
        let mut o = object(); o.modifiers.clear();
        assert!(!multiresbake_check(&[o], &images, &mut r));
        let mut o = object(); o.modifiers[0].multires_levels = 0;
        assert!(!multiresbake_check(&[o], &images, &mut r));
        let mut o = object();
        o.modifiers.push(Modifier { name: "Subdiv".into(), is_multires: false,
                                    multires_levels: 0, enabled_realtime: true });
        assert!(!multiresbake_check(&[o], &images, &mut r));
        let mut o = object(); o.uv_map_names.clear();
        assert!(!multiresbake_check(&[o], &images, &mut r));
        let mut o = object(); o.slot_images = vec![None];
        assert!(!multiresbake_check(&[o], &images, &mut r));
        assert!(r.has_error());
    }
    #[test]
    fn clear_colours_and_shared_image_once() {
        let mut images = vec![image(10)];
        clear_images_poly(&mut images, &[Some(10), Some(10)], ClearFlag::TangentNormal);
        assert_eq!(images[0].tiles[0].pixels[0], [0.5, 0.5, 1.0, 0.0]);
        assert!(!images[0].tag_doit);
        clear_images_poly(&mut images, &[Some(10)], ClearFlag::Displacement);
        assert_eq!(images[0].tiles[0].pixels[0], [0.5, 0.5, 0.5, 0.0]);
        images[0].tiles[0].can_contain_alpha = false;
        clear_images_poly(&mut images, &[Some(10)], ClearFlag::None);
        assert_eq!(images[0].tiles[0].pixels[0], [0.0, 0.0, 0.0, 1.0]);
    }
    #[test]
    fn job_snapshot_forces_extend_for_normals() {
        let mut s = SceneBakeSettings::default();
        s.bake_type = BakeType::Normals;
        let job = init_multiresbake_job(&s, &[object()]);
        assert_eq!(job.bake_margin_type, BakeMarginType::Extend);
        s.bake_type = BakeType::AmbientOcclusion;
        let job = init_multiresbake_job(&s, &[object()]);
        assert_eq!(job.bake_margin_type, BakeMarginType::AdjacentFaces);
    }
    #[test]
    fn startjob_clears_bakes_and_reports_progress() {
        let s = SceneBakeSettings::default();
        let mut job = init_multiresbake_job(&s, &[object()]);
        let mut images = vec![image(10)];
        let mut worker = WorkerStatus::default();
        let baked = multiresbake_startjob(&mut job, &mut images, &mut worker,
            |render, _| {
                assert_eq!(render.num_total_objects, 1);
                BTreeSet::from([10])
            });
        assert_eq!(baked, 1);
        assert_eq!(worker.progress, 1.0);
        assert_eq!(job.data[0].images, BTreeSet::from([10]));
    }
    #[test]
    fn modal_and_is_multires() {
        assert_eq!(objects_bake_render_modal(false, EventType::Escape),
                   OperatorStatus::FINISHED | OperatorStatus::PASS_THROUGH);
        assert_eq!(objects_bake_render_modal(true, EventType::Escape),
                   OperatorStatus::RUNNING_MODAL);
        assert_eq!(objects_bake_render_modal(true, EventType::Other),
                   OperatorStatus::PASS_THROUGH);
        let mut s = SceneBakeSettings::default();
        s.bake_type = BakeType::Normals;
        assert!(!is_multires_bake(&s));
        s.multires = true;
        assert!(is_multires_bake(&s));
        s.bake_type = BakeType::Combined;
        assert!(!is_multires_bake(&s));
    }
    #[test]
    fn exec_rejects_non_multires() {
        let s = SceneBakeSettings::default();
        let mut images = vec![image(10)];
        let mut r = ReportList::default();
        let (status, notified) = bake_image_exec(&s, &[object()], &mut images, &mut r,
            |_, _| BTreeSet::new());
        assert_eq!(status, OperatorStatus::CANCELLED);
        assert!(!notified);
    }
}
