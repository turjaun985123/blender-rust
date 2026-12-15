//! Sync implementation: per-type object sync and pass submission planning.
//!
//! Own-word Rust mirror: shader/pass descriptors, binding and state
//! tables, and CPU-side logic over plain stand-in types. No GPU calls
//! are made here; a backend consumes these descriptions later.
//! Written, not verified (write-only program: no build was run).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/eevee_sync.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 555;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: sync routing and draw-call planning mirrored; geometry extraction and pass submission are descriptors";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ObjectKind {
    #[default] Mesh, Sculpt, Curves, PointCloud, Volume, GreasePencil, Other,
}

/// Facts about one object gathered before routing it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ObjectFacts {
    pub kind: ObjectKind,
    pub has_motion: bool,
    pub has_material: bool,
    pub material_transparent: bool,
    pub material_has_volume: bool,
    pub is_shadow_caster: bool,
    pub visible: bool,
    pub use_pbvh_draw: bool,
}

/// One planned draw submission.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DrawCall {
    pub pass: &'static str,
    pub geometry: &'static str,
    pub material_slot: i32,
    pub has_motion: bool,
}

fn call(pass: &'static str, geometry: &'static str, slot: i32, motion: bool) -> DrawCall {
    DrawCall { pass, geometry, material_slot: slot, has_motion: motion }
}

/// Geometry source name for a kind; sculpt meshes draw from the PBVH
/// when available instead of the evaluated mesh.
pub fn geometry_call_name(f: &ObjectFacts) -> &'static str {
    match f.kind {
        ObjectKind::Mesh => "mesh",
        ObjectKind::Sculpt => if f.use_pbvh_draw { "sculpt_pbvh" } else { "mesh" },
        ObjectKind::Curves => "curves",
        ObjectKind::PointCloud => "pointcloud",
        ObjectKind::Volume => "volume_grid",
        ObjectKind::GreasePencil => "grease_pencil",
        ObjectKind::Other => "none",
    }
}

/// Passes every surface material joins regardless of transparency.
pub fn sync_common_passes(f: &ObjectFacts, slots: i32) -> Vec<DrawCall> {
    let geo = geometry_call_name(f);
    let mut out = Vec::new();
    for slot in 0..slots.max(1) {
        if f.is_shadow_caster { out.push(call("shadow", geo, slot, f.has_motion)); }
        if f.visible { out.push(call("prepass", geo, slot, f.has_motion)); }
    }
    out
}

/// Volume materials additionally join the occupancy + volume passes,
/// and their surface passes are skipped.
pub fn sync_volume_passes(f: &ObjectFacts, slots: i32) -> Vec<DrawCall> {
    let geo = geometry_call_name(f);
    let mut out = Vec::new();
    for slot in 0..slots.max(1) {
        out.push(call("volume_occupancy", geo, slot, f.has_motion));
        out.push(call("volume_material", geo, slot, f.has_motion));
    }
    out
}

/// Transparent materials render in the forward/alpha-blended family
/// after opaque deferred work, sorted back-to-front by the caller.
pub fn sync_alpha_blended_passes(f: &ObjectFacts, slots: i32) -> Vec<DrawCall> {
    let geo = geometry_call_name(f);
    (0..slots.max(1)).map(|slot| call("forward_transparent", geo, slot, f.has_motion)).collect()
}

/// Full plan for one object: common passes plus the family its
/// material belongs to. This is the decision tree the per-type sync
/// functions share.
pub fn sync_common(f: &ObjectFacts, material_slots: i32) -> Vec<DrawCall> {
    if !f.visible && !f.is_shadow_caster { return Vec::new(); }
    let mut out = sync_common_passes(f, material_slots);
    if !f.visible { return out; }
    if f.material_has_volume || f.kind == ObjectKind::Volume {
        out.extend(sync_volume_passes(f, material_slots));
    } else if f.material_transparent {
        out.extend(sync_alpha_blended_passes(f, material_slots));
    } else {
        let geo = geometry_call_name(f);
        for slot in 0..material_slots.max(1) {
            out.push(call("deferred", geo, slot, f.has_motion));
        }
    }
    out
}

pub fn sync_mesh(f: &ObjectFacts, slots: i32) -> Vec<DrawCall> { sync_common(f, slots) }
pub fn sync_pointcloud(f: &ObjectFacts, slots: i32) -> Vec<DrawCall> { sync_common(f, slots) }
pub fn sync_curves(f: &ObjectFacts, slots: i32) -> Vec<DrawCall> { sync_common(f, slots) }
pub fn sync_volume(f: &ObjectFacts, slots: i32) -> Vec<DrawCall> {
    let mut f = *f;
    f.material_has_volume = true;
    sync_common(&f, slots)
}
/// Sculpt sync falls back to plain mesh sync when PBVH drawing is off.
pub fn sync_sculpt(f: &ObjectFacts, slots: i32) -> bool {
    let _ = sync_common(f, slots);
    f.use_pbvh_draw
}

/// Hair particle systems attached to an object, expanded into curve
/// sync jobs. Systems with no particles or hidden in render are
/// skipped.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HairSystem {
    pub particle_count: u32,
    pub steps: u32,
    pub show_render: bool,
    pub has_material: bool,
}
pub fn foreach_hair_particle(systems: &[HairSystem]) -> Vec<HairSystem> {
    systems.iter().copied()
        .filter(|s| s.show_render && s.particle_count > 0)
        .collect()
}
pub fn hair_draw_calls(systems: &[HairSystem], has_motion: bool) -> Vec<DrawCall> {
    foreach_hair_particle(systems).iter()
        .map(|_| call("deferred", "curves", 0, has_motion))
        .collect()
}

/// Whole-scene sync summary.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SyncSummary {
    pub objects: usize,
    pub draws: usize,
    pub shadow_draws: usize,
    pub transparent_draws: usize,
}
pub fn summarize(plans: &[Vec<DrawCall>]) -> SyncSummary {
    let mut s = SyncSummary { objects: plans.len(), ..SyncSummary::default() };
    for plan in plans {
        s.draws += plan.len();
        s.shadow_draws += plan.iter().filter(|d| d.pass == "shadow").count();
        s.transparent_draws += plan.iter().filter(|d| d.pass == "forward_transparent").count();
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    fn facts() -> ObjectFacts {
        ObjectFacts { kind: ObjectKind::Mesh, has_motion: false, has_material: true,
                      material_transparent: false, material_has_volume: false,
                      is_shadow_caster: true, visible: true, use_pbvh_draw: false }
    }
    #[test]
    fn opaque_mesh_plan() {
        let plan = sync_mesh(&facts(), 2);
        assert_eq!(plan.iter().filter(|d| d.pass == "deferred").count(), 2);
        assert_eq!(plan.iter().filter(|d| d.pass == "shadow").count(), 2);
    }
    #[test]
    fn transparent_and_volume_routing() {
        let mut f = facts();
        f.material_transparent = true;
        assert!(sync_common(&f, 1).iter().any(|d| d.pass == "forward_transparent"));
        f.material_transparent = false;
        f.material_has_volume = true;
        let plan = sync_common(&f, 1);
        assert!(plan.iter().any(|d| d.pass == "volume_occupancy"));
        assert!(!plan.iter().any(|d| d.pass == "deferred"));
    }
    #[test]
    fn hidden_object_only_casts_shadow() {
        let mut f = facts();
        f.visible = false;
        let plan = sync_common(&f, 1);
        assert_eq!(plan.len(), 1);
        assert_eq!(plan[0].pass, "shadow");
        f.is_shadow_caster = false;
        assert!(sync_common(&f, 1).is_empty());
    }
    #[test]
    fn hair_filtering() {
        let systems = [
            HairSystem { particle_count: 10, steps: 4, show_render: true, has_material: true },
            HairSystem { particle_count: 0, steps: 4, show_render: true, has_material: true },
            HairSystem { particle_count: 5, steps: 4, show_render: false, has_material: true },
        ];
        assert_eq!(foreach_hair_particle(&systems).len(), 1);
    }
}
