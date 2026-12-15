//! Snap-object context: ray / view3D projection snapping against
//! scene geometry. Candidate hits are a stand-in table (the BVH /
//! depsgraph walk is recorded); hit selection, occlusion, backface
//! culling, nearest-face stepping, depth sorting, and snap-mode
//! resolution are real.

pub const ORIGINAL_PATH: &str = "source/blender/editors/include/ED_transform_snap_object_context.hh";
pub const ORIGINAL_LINES: u32 = 232;
pub const STATUS: &str = "written-partial: BVH/depsgraph geometry walk recorded via candidate-hit tables";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum SnapEditType { GeomFinal = 0, GeomCage = 1, GeomEdit = 2 }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum SnapOcclusionTest { Never = 0, AsSeen = 1, Always = 2 }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum SnapEditMeshTarget { Visible = 0, VisibleUnselected = 1 }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SnapTargetSelect { Closest, Center, Median, Active }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SnapMode {
    Increment, Grid, Vertex, Edge, Face, Volume, EdgeMidpoint,
    EdgePerpendicular, FaceProject, FaceNearest,
}
impl SnapMode {
    pub fn is_geometry(self) -> bool {
        !matches!(self, Self::Increment | Self::Grid)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct SnapObjectParams {
    pub snap_target_select: SnapTargetSelect,
    pub edit_mode_type: SnapEditType,
    pub occlusion_test: SnapOcclusionTest,
    pub grid_size: f32,
    pub face_nearest_steps: i16,
    pub use_backface_culling: bool,
    pub keep_on_same_target: bool,
    pub ignore_editmode_filtering: bool,
}
impl Default for SnapObjectParams {
    fn default() -> Self {
        Self { snap_target_select: SnapTargetSelect::Closest,
            edit_mode_type: SnapEditType::GeomFinal,
            occlusion_test: SnapOcclusionTest::AsSeen,
            grid_size: 1.0, face_nearest_steps: 1,
            use_backface_culling: false, keep_on_same_target: false,
            ignore_editmode_filtering: false }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SnapObjectHitDepth {
    pub depth: f32,
    pub co: [f32; 3],
    pub ob_uuid: u32,
}

/// One candidate intersection from the geometry walk stand-in.
#[derive(Clone, Copy, Debug)]
pub struct SnapCandidate {
    pub object: u64,
    pub ob_uuid: u32,
    pub index: i32,
    pub mode: SnapMode,
    pub co: [f32; 3],
    pub normal: [f32; 3],
    pub face_normal: [f32; 3],
    pub depth: f32,
    pub dist_px: f32,
    pub backface: bool,
    pub occluded: bool,
    pub selected: bool,
    pub edit_object: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SnapResult {
    pub mode: SnapMode,
    pub loc: [f32; 3],
    pub normal: [f32; 3],
    pub face_normal: [f32; 3],
    pub index: i32,
    pub object: Option<u64>,
    pub dist_px: f32,
    pub depth: f32,
}

#[derive(Clone, Debug, Default)]
pub struct SnapObjectContext {
    pub editmesh_target: SnapEditMeshTarget,
    pub last_object: Option<u64>,
    pub ray_count: u64,
    pub total_time_ms: f64,
}
impl Default for SnapEditMeshTarget {
    fn default() -> Self { Self::Visible }
}
impl SnapObjectContext {
    pub fn new() -> Self { Self::default() }
    pub fn set_editmesh_target(&mut self, target: SnapEditMeshTarget) {
        self.editmesh_target = target;
    }
    pub fn destroy(&mut self) { *self = Self::default(); }
    pub fn average_time_ms(&self) -> f64 {
        if self.ray_count == 0 { 0.0 } else { self.total_time_ms / self.ray_count as f64 }
    }

    fn candidate_ok(&self, c: &SnapCandidate, params: &SnapObjectParams,
                    snap_to: &[SnapMode]) -> bool {
        if !snap_to.is_empty() && !snap_to.contains(&c.mode) { return false; }
        if params.use_backface_culling && c.backface { return false; }
        match params.occlusion_test {
            SnapOcclusionTest::Always if c.occluded => return false,
            SnapOcclusionTest::AsSeen if c.occluded && c.mode == SnapMode::Face => return false,
            _ => {}
        }
        if c.edit_object && !params.ignore_editmode_filtering
            && self.editmesh_target == SnapEditMeshTarget::VisibleUnselected
            && c.selected {
            return false;
        }
        if params.keep_on_same_target {
            if let Some(last) = self.last_object {
                if c.object != last { return false; }
            }
        }
        true
    }

    /// Ray projection: nearest acceptable hit within `ray_depth`
    /// (depth is updated to the hit depth on success).
    pub fn project_ray_ex(&mut self, candidates: &[SnapCandidate],
                          params: &SnapObjectParams, ray_depth: &mut f32)
                          -> Option<SnapResult> {
        self.ray_count += 1;
        let best = candidates.iter()
            .filter(|c| c.depth >= 0.0 && c.depth <= *ray_depth)
            .filter(|c| self.candidate_ok(c, params, &[]))
            .min_by(|a, b| a.depth.partial_cmp(&b.depth).unwrap_or(std::cmp::Ordering::Equal))?;
        *ray_depth = best.depth;
        self.last_object = Some(best.object);
        Some(SnapResult { mode: best.mode, loc: best.co, normal: best.normal,
            face_normal: best.face_normal, index: best.index,
            object: Some(best.object), dist_px: best.dist_px, depth: best.depth })
    }
    pub fn project_ray(&mut self, candidates: &[SnapCandidate],
                       params: &SnapObjectParams, ray_depth: &mut f32)
                       -> Option<([f32; 3], [f32; 3])> {
        self.project_ray_ex(candidates, params, ray_depth)
            .map(|r| (r.loc, r.normal))
    }

    /// All hits along the ray, optionally depth-sorted.
    pub fn project_ray_all(&mut self, candidates: &[SnapCandidate],
                           params: &SnapObjectParams, ray_depth: f32, sort: bool)
                           -> Vec<SnapObjectHitDepth> {
        self.ray_count += 1;
        let mut hits: Vec<SnapObjectHitDepth> = candidates.iter()
            .filter(|c| c.depth >= 0.0 && c.depth <= ray_depth)
            .filter(|c| self.candidate_ok(c, params, &[]))
            .map(|c| SnapObjectHitDepth { depth: c.depth, co: c.co, ob_uuid: c.ob_uuid })
            .collect();
        if sort {
            hits.sort_by(|a, b| a.depth.partial_cmp(&b.depth)
                .unwrap_or(std::cmp::Ordering::Equal));
        }
        hits
    }

    /// View3D projection: closest candidate in screen space among the
    /// enabled snap modes; grid/increment fall back when no geometry
    /// hit is within `dist_px`.
    pub fn project_view3d_ex(&mut self, candidates: &[SnapCandidate],
                             snap_to: &[SnapMode], params: &SnapObjectParams,
                             init_co: [f32; 3], dist_px: &mut f32)
                             -> Option<SnapResult> {
        self.ray_count += 1;
        let best = candidates.iter()
            .filter(|c| c.dist_px <= *dist_px)
            .filter(|c| self.candidate_ok(c, params, snap_to))
            .min_by(|a, b| a.dist_px.partial_cmp(&b.dist_px)
                .unwrap_or(std::cmp::Ordering::Equal));
        if let Some(best) = best {
            *dist_px = best.dist_px;
            self.last_object = Some(best.object);
            return Some(SnapResult { mode: best.mode, loc: best.co,
                normal: best.normal, face_normal: best.face_normal,
                index: best.index, object: Some(best.object),
                dist_px: best.dist_px, depth: best.depth });
        }
        // Non-geometry fallbacks.
        if snap_to.contains(&SnapMode::Grid) && params.grid_size > 0.0 {
            let g = params.grid_size;
            let loc = init_co.map(|v| (v / g).round() * g);
            return Some(SnapResult { mode: SnapMode::Grid, loc,
                normal: [0.0, 0.0, 1.0], face_normal: [0.0, 0.0, 1.0],
                index: -1, object: None, dist_px: *dist_px, depth: 0.0 });
        }
        if snap_to.contains(&SnapMode::Increment) {
            let loc = init_co.map(|v| v.round());
            return Some(SnapResult { mode: SnapMode::Increment, loc,
                normal: [0.0, 0.0, 1.0], face_normal: [0.0, 0.0, 1.0],
                index: -1, object: None, dist_px: *dist_px, depth: 0.0 });
        }
        None
    }
    pub fn project_view3d(&mut self, candidates: &[SnapCandidate],
                          snap_to: &[SnapMode], params: &SnapObjectParams,
                          init_co: [f32; 3], dist_px: &mut f32)
                          -> Option<(SnapMode, [f32; 3], [f32; 3])> {
        self.project_view3d_ex(candidates, snap_to, params, init_co, dist_px)
            .map(|r| (r.mode, r.loc, r.normal))
    }

    /// Face-nearest stepping: walk from `start` toward `target` in
    /// `face_nearest_steps` increments (projected onto the face plane
    /// by the caller); returns the stepped points.
    pub fn face_nearest_steps(params: &SnapObjectParams, start: [f32; 3],
                              target: [f32; 3]) -> Vec<[f32; 3]> {
        let steps = params.face_nearest_steps.max(1) as usize;
        (1..=steps).map(|i| {
            let t = i as f32 / steps as f32;
            [start[0] + (target[0] - start[0]) * t,
             start[1] + (target[1] - start[1]) * t,
             start[2] + (target[2] - start[2]) * t]
        }).collect()
    }
}

/// Debug timing print (no-op unless the host enables it).
pub fn snap_object_time_average_print(ctx: &SnapObjectContext, enabled: bool) -> Option<String> {
    enabled.then(|| format!("snap average: {:.3} ms over {} rays",
        ctx.average_time_ms(), ctx.ray_count))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn cand(object: u64, depth: f32, dist_px: f32) -> SnapCandidate {
        SnapCandidate { object, ob_uuid: object as u32, index: 0,
            mode: SnapMode::Vertex, co: [depth, 0.0, 0.0], normal: [0.0, 0.0, 1.0],
            face_normal: [0.0, 0.0, 1.0], depth, dist_px,
            backface: false, occluded: false, selected: false, edit_object: false }
    }
    #[test]
    fn ray_nearest_and_all_sorted() {
        let mut ctx = SnapObjectContext::new();
        let params = SnapObjectParams::default();
        let cands = vec![cand(1, 5.0, 3.0), cand(2, 2.0, 9.0)];
        let mut depth = 100.0;
        let hit = ctx.project_ray_ex(&cands, &params, &mut depth).unwrap();
        assert_eq!(hit.object, Some(2));
        assert_eq!(depth, 2.0);
        let all = ctx.project_ray_all(&cands, &params, 100.0, true);
        assert_eq!(all[0].depth, 2.0);
    }
    #[test]
    fn view3d_grid_fallback_and_culling() {
        let mut ctx = SnapObjectContext::new();
        let mut params = SnapObjectParams { use_backface_culling: true, ..Default::default() };
        params.grid_size = 0.5;
        let mut back = cand(1, 1.0, 1.0);
        back.backface = true;
        let mut dist = 10.0;
        let hit = ctx.project_view3d_ex(&[back], &[SnapMode::Vertex, SnapMode::Grid],
            &params, [1.24, 2.26, 0.0], &mut dist).unwrap();
        assert_eq!(hit.mode, SnapMode::Grid);
        assert_eq!(hit.loc, [1.0, 2.5, 0.0]);
    }
}
