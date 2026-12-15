//! High-level multires reshape operations: reshape from object / deform
//! modifier / sculpt CCG, subdivide to a new level, and apply base.
//! Each is a fixed pipeline over reshape-context stages; the stages
//! themselves (context creation, smoothing, tangent conversion) are
//! supplied by their own conversions, so this file owns the sequencing,
//! level bookkeeping and early-out rules.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/multires_reshape.cc";
pub const ORIGINAL_LINES: usize = 296;
pub const STATUS: &str = "written-partial: depsgraph evaluation, reshape-context creation, smoothing and tangent conversion are caller stages; pipeline sequencing, subdivide mode/level decisions and apply-base order are implemented";

/// `MultiresSubdivideModeType` (BKE_multires.hh).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum SubdivideMode {
    CatmullClark = 0,
    Simple = 1,
    Linear = 2,
}
impl SubdivideMode {
    pub fn is_linear_like(self) -> bool {
        matches!(self, SubdivideMode::Linear | SubdivideMode::Simple)
    }
}

/// `ApplyBaseMode` (BKE_multires.hh).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum ApplyBaseMode {
    Base = 0,
    ForSubdivision = 1,
}

/// Multires level fields touched by these operations.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MultiresLevels {
    pub lvl: i8,
    pub sculptlvl: i8,
    pub renderlvl: i8,
    pub totlvl: i8,
}
impl MultiresLevels {
    /// Copy with every display level raised to the top level (used when
    /// reshaping from a deform modifier, which acts on the full mesh).
    pub fn at_highest(&self) -> Self {
        Self {
            lvl: self.totlvl,
            sculptlvl: self.totlvl,
            renderlvl: self.totlvl,
            totlvl: self.totlvl,
        }
    }
}

/// Original grids only need storing when smoothing will propagate details
/// from the reshape level up to a higher top level.
pub fn should_store_original_grids_for_smoothing(top_level: i32, reshape_level: i32) -> bool {
    top_level != reshape_level
}

/// Stage callbacks for the reshape-from-positions pipeline.
pub struct ReshapeFromVertcosStages<'a> {
    pub create_context: &'a mut dyn FnMut() -> Option<(i32, i32)>, // (top, reshape)
    pub store_original_grids: &'a mut dyn FnMut(),
    pub ensure_grids: &'a mut dyn FnMut(i32),
    pub assign_final_coords: &'a mut dyn FnMut() -> bool,
    pub smooth_with_details: &'a mut dyn FnMut(),
    pub to_tangent_displacement: &'a mut dyn FnMut(),
    pub free_context: &'a mut dyn FnMut(),
}

pub fn reshape_from_vertcos(stages: &mut ReshapeFromVertcosStages<'_>) -> bool {
    let Some((top_level, reshape_level)) = (stages.create_context)() else {
        return false;
    };
    if should_store_original_grids_for_smoothing(top_level, reshape_level) {
        (stages.store_original_grids)();
    }
    (stages.ensure_grids)(top_level);
    if !(stages.assign_final_coords)() {
        (stages.free_context)();
        return false;
    }
    (stages.smooth_with_details)();
    (stages.to_tangent_displacement)();
    (stages.free_context)();
    true
}

/// Reshape from another object's evaluated mesh positions; missing
/// evaluated object/mesh aborts before any stage runs.
pub fn reshape_from_object(
    src_has_evaluated_mesh: bool,
    stages: &mut ReshapeFromVertcosStages<'_>,
) -> bool {
    if !src_has_evaluated_mesh {
        return false;
    }
    reshape_from_vertcos(stages)
}

/// Reshape from sculpt CCG grids: same pipeline, plus external-data
/// read before grids are ensured.
pub fn reshape_from_ccg(
    create_context: &mut dyn FnMut() -> Option<(i32, i32)>,
    ensure_external_read: &mut dyn FnMut(i32),
    stages: &mut ReshapeFromVertcosStages<'_>,
) -> bool {
    let Some((top_level, reshape_level)) = create_context() else {
        return false;
    };
    ensure_external_read(top_level);
    if should_store_original_grids_for_smoothing(top_level, reshape_level) {
        (stages.store_original_grids)();
    }
    (stages.ensure_grids)(top_level);
    if !(stages.assign_final_coords)() {
        (stages.free_context)();
        return false;
    }
    (stages.smooth_with_details)();
    (stages.to_tangent_displacement)();
    (stages.free_context)();
    true
}

/// What subdividing to `top_level` requires, decided from current state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SubdividePlan {
    /// Already at/above the requested level, or no corners to subdivide.
    Nothing,
    /// No prior grids (or first level): just allocate grids, seeding
    /// linear tangent grids for Linear/Simple modes.
    EnsureOnly { seed_linear: bool },
    /// Full reshape: propagate existing grids up with smoothing.
    Reshape { smooth_linear: bool },
}

pub fn plan_subdivide_to_level(
    totlvl: i32,
    top_level: i32,
    corners_num: usize,
    has_mdisps: bool,
    mode: SubdivideMode,
) -> SubdividePlan {
    if top_level <= totlvl || corners_num == 0 {
        return SubdividePlan::Nothing;
    }
    if !has_mdisps || top_level == 1 || totlvl == 0 {
        return SubdividePlan::EnsureOnly {
            seed_linear: mode.is_linear_like(),
        };
    }
    SubdividePlan::Reshape {
        smooth_linear: mode.is_linear_like(),
    }
}

pub fn subdivide(
    levels: &MultiresLevels,
    corners_num: usize,
    has_mdisps: bool,
    mode: SubdivideMode,
) -> (i32, SubdividePlan) {
    let top_level = i32::from(levels.totlvl) + 1;
    (
        top_level,
        plan_subdivide_to_level(i32::from(levels.totlvl), top_level, corners_num, has_mdisps, mode),
    )
}

/// Apply-base pipeline in upstream order. `refit` runs only in
/// ForSubdivision mode.
pub struct ApplyBaseStages<'a> {
    pub force_sculpt_rebuild: &'a mut dyn FnMut(),
    pub create_context: &'a mut dyn FnMut() -> bool,
    pub store_original_grids: &'a mut dyn FnMut(),
    pub assign_final_coords_from_mdisps: &'a mut dyn FnMut(),
    pub refine_from_base: &'a mut dyn FnMut(),
    pub update_mesh_coords: &'a mut dyn FnMut(),
    pub refit_base_mesh: &'a mut dyn FnMut(),
    pub update_shape_key: &'a mut dyn FnMut(),
    pub refine_from_deform: &'a mut dyn FnMut(),
    pub to_tangent_displacement: &'a mut dyn FnMut(),
    pub free_context: &'a mut dyn FnMut(),
}

pub fn base_apply(mode: ApplyBaseMode, stages: &mut ApplyBaseStages<'_>) -> bool {
    (stages.force_sculpt_rebuild)();
    if !(stages.create_context)() {
        return false;
    }
    (stages.store_original_grids)();
    (stages.assign_final_coords_from_mdisps)();
    (stages.refine_from_base)();
    (stages.update_mesh_coords)();
    if mode == ApplyBaseMode::ForSubdivision {
        (stages.refit_base_mesh)();
    }
    (stages.update_shape_key)();
    (stages.refine_from_deform)();
    (stages.to_tangent_displacement)();
    (stages.free_context)();
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn subdivide_plans() {
        assert_eq!(
            plan_subdivide_to_level(2, 2, 24, true, SubdivideMode::CatmullClark),
            SubdividePlan::Nothing
        );
        assert_eq!(
            plan_subdivide_to_level(0, 1, 24, false, SubdivideMode::Linear),
            SubdividePlan::EnsureOnly { seed_linear: true }
        );
        assert_eq!(
            plan_subdivide_to_level(2, 4, 24, true, SubdivideMode::Simple),
            SubdividePlan::Reshape { smooth_linear: true }
        );
        assert_eq!(
            plan_subdivide_to_level(2, 4, 0, true, SubdivideMode::CatmullClark),
            SubdividePlan::Nothing
        );
    }
    #[test]
    fn levels_at_highest_and_store_rule() {
        let l = MultiresLevels {
            lvl: 1,
            sculptlvl: 2,
            renderlvl: 1,
            totlvl: 3,
        };
        assert_eq!(l.at_highest().lvl, 3);
        assert!(!should_store_original_grids_for_smoothing(3, 3));
        assert!(should_store_original_grids_for_smoothing(3, 2));
    }
}
