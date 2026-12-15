//! Multires modifier core data handling: level bookkeeping, displacement
//! grid downsampling/deletion, bilinear sampling of legacy grids, and
//! displacement scaling. Sculpt/CCG/depsgraph interaction is represented
//! by the dirty-flag and callback surface at the bottom.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/multires.cc";
pub const ORIGINAL_LINES: usize = 805;
pub const STATUS: &str = "written-partial: depsgraph mesh creation, sculpt session/PBVH flush, CCG stitching and external CustomData IO are caller stages; level/grid/sampling/scaling kernels are implemented";

pub type Vec3 = [f32; 3];

/// Grid element counts per level (index = level, 0..=13).
pub const GRID_TOT: [i32; 14] = [
    0, 4, 9, 25, 81, 289, 1089, 4225, 16641, 66049, 263169, 1050625, 4198401, 16785409,
];
/// Grid side lengths per level.
pub const SIDE_TOT: [i32; 14] = [0, 2, 3, 5, 9, 17, 33, 65, 129, 257, 513, 1025, 2049, 4097];

pub fn grid_size(level: i32) -> i32 {
    if level <= 0 {
        0
    } else {
        (1 << (level - 1)) + 1
    }
}
/// Ratio of grid intervals between two levels (new <= old).
pub fn grid_factor(new_level: i32, old_level: i32) -> i32 {
    1 << (old_level - new_level).max(0)
}

/// `MultiresModifiedFlags` (BKE_multires.hh).
pub const COORDS_MODIFIED: i32 = 1;
pub const HIDDEN_MODIFIED: i32 = 2;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MDisps {
    pub disps: Vec<Vec3>,
    pub hidden: Vec<bool>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GridPaintMask {
    pub data: Vec<f32>,
    pub level: u32,
}
impl GridPaintMask {
    /// Sample at (x, y) of `level`'s grid, nearest element of stored data.
    pub fn sample(&self, level: i32, x: i32, y: i32) -> f32 {
        let stored = grid_size(self.level as i32);
        if stored <= 1 || self.data.is_empty() {
            return 0.0;
        }
        let want = grid_size(level).max(2);
        let sx = (x * (stored - 1) / (want - 1)).clamp(0, stored - 1);
        let sy = (y * (stored - 1) / (want - 1)).clamp(0, stored - 1);
        self.data
            .get((sy * stored + sx) as usize)
            .copied()
            .unwrap_or(0.0)
    }
}

/// Modifier level fields (DNA defaults: all zero).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MultiresModifierData {
    pub lvl: i8,
    pub sculptlvl: i8,
    pub renderlvl: i8,
    pub totlvl: i8,
    pub enabled_realtime: bool,
}

/// Scene simplification applied to a requested level: a percentage cap
/// for viewport, an absolute cap for render (mirrors the render
/// simplify settings the upstream helper consults).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Simplify {
    pub use_simplify: bool,
    pub subdiv_level: i32,
    pub render_subdiv_level: i32,
}
pub fn get_render_subsurf_level(simplify: &Simplify, level: i8, render: bool) -> i32 {
    if !simplify.use_simplify {
        return i32::from(level);
    }
    let cap = if render {
        simplify.render_subdiv_level
    } else {
        simplify.subdiv_level
    };
    i32::from(level).min(cap)
}

/// Resolve the active level: render level for render, sculpt level in
/// sculpt mode, otherwise viewport level, each through simplification
/// unless ignored.
pub fn get_level(
    mmd: &MultiresModifierData,
    simplify: Option<&Simplify>,
    in_sculpt_mode: bool,
    render: bool,
    ignore_simplify: bool,
) -> i32 {
    if render {
        return match simplify {
            Some(s) => get_render_subsurf_level(s, mmd.renderlvl, true),
            None => i32::from(mmd.renderlvl),
        };
    }
    if in_sculpt_mode {
        return i32::from(mmd.sculptlvl);
    }
    if ignore_simplify {
        return i32::from(mmd.lvl);
    }
    match simplify {
        Some(s) => get_render_subsurf_level(s, mmd.lvl, false),
        None => i32::from(mmd.lvl),
    }
}

/// Set total level, raising display levels to at least the new total
/// (viewport level only outside sculpt mode), clamped to [0, totlvl].
pub fn set_tot_level(mmd: &mut MultiresModifierData, lvl: i32, in_sculpt_mode: bool) {
    mmd.totlvl = lvl as i8;
    let clamp = |v: i8| v.max(lvl as i8).clamp(0, mmd.totlvl);
    if !in_sculpt_mode {
        mmd.lvl = clamp(mmd.lvl);
    }
    mmd.sculptlvl = clamp(mmd.sculptlvl);
    mmd.renderlvl = clamp(mmd.renderlvl);
}

/// First enabled multires at or before `last_index` (searching backwards),
/// and first enabled overall (falling back to the first present).
pub fn find_modifier_before(mods: &[MultiresModifierData], last_index: usize) -> Option<usize> {
    (0..=last_index.min(mods.len().saturating_sub(1)))
        .rev()
        .find(|&i| mods[i].enabled_realtime)
}
pub fn get_modifier(mods: &[MultiresModifierData], use_first: bool) -> Option<usize> {
    if let Some(i) = mods.iter().position(|m| m.enabled_realtime) {
        return Some(i);
    }
    if use_first && !mods.is_empty() {
        Some(0)
    } else {
        None
    }
}

/// Downsample a hidden bitmap from `old_level` to `new_level` by picking
/// every factor-th element.
pub fn downsample_hidden(old_hidden: &[bool], old_level: i32, new_level: i32) -> Vec<bool> {
    let new_size = grid_size(new_level);
    let old_size = grid_size(old_level);
    let factor = grid_factor(new_level, old_level);
    let mut out = vec![false; (new_size * new_size).max(0) as usize];
    for y in 0..new_size {
        for x in 0..new_size {
            let old_idx = (factor * y * old_size + x * factor) as usize;
            out[(y * new_size + x) as usize] = old_hidden.get(old_idx).copied().unwrap_or(false);
        }
    }
    out
}

/// Copy between grids of different sizes by stride sampling, whichever
/// direction (the smaller grid's elements land on the larger's lattice).
pub fn copy_grid(dst: &mut [Vec3], dst_size: usize, src: &[Vec3], src_size: usize) {
    if dst_size <= 1 || src_size <= 1 {
        return;
    }
    if dst_size > src_size {
        let skip = (dst_size - 1) / (src_size - 1);
        let mut j = 0;
        for y in 0..src_size {
            for x in 0..src_size {
                if let (Some(d), Some(s)) = (dst.get_mut(y * skip * dst_size + x * skip), src.get(j))
                {
                    *d = *s;
                }
                j += 1;
            }
        }
    } else {
        let skip = (src_size - 1) / (dst_size - 1);
        let mut j = 0;
        for y in 0..dst_size {
            for x in 0..dst_size {
                if let (Some(d), Some(s)) = (dst.get_mut(j), src.get(y * skip * src_size + x * skip))
                {
                    *d = *s;
                }
                j += 1;
            }
        }
    }
}

/// Reallocate a paint mask at a lower level, sampling the old data.
pub fn grid_paint_mask_downsample(gpm: &mut GridPaintMask, level: i32) {
    if level < gpm.level as i32 {
        let size = grid_size(level);
        let mut data = vec![0.0f32; (size * size).max(0) as usize];
        for y in 0..size {
            for x in 0..size {
                data[(y * size + x) as usize] = gpm.sample(level, x, y);
            }
        }
        gpm.data = data;
        gpm.level = level.max(0) as u32;
    }
}

/// Level implied by the first non-empty displacement grid, or 0.
pub fn get_levels_from_disps(mdisps: &[MDisps]) -> i32 {
    let mut totlvl = 0i32;
    for md in mdisps {
        if md.disps.is_empty() {
            continue;
        }
        loop {
            let side = grid_size(totlvl);
            let area = (side * side) as usize;
            if md.disps.len() == area {
                break;
            } else if md.disps.len() < area {
                totlvl -= 1;
            } else {
                totlvl += 1;
            }
            if totlvl < 0 {
                return 0;
            }
        }
        break;
    }
    totlvl
}

pub fn set_levels_from_disps(mmd: &mut MultiresModifierData, mdisps: Option<&[MDisps]>) {
    if let Some(mdisps) = mdisps {
        mmd.totlvl = get_levels_from_disps(mdisps) as i8;
        mmd.lvl = mmd.lvl.min(mmd.totlvl);
        mmd.sculptlvl = mmd.sculptlvl.min(mmd.totlvl);
        mmd.renderlvl = mmd.renderlvl.min(mmd.totlvl);
    }
}

/// Delete levels above `lvl`: downsample every grid (and hidden/mask),
/// or clear all custom data at level 0. Returns false when there is
/// nothing above `lvl`.
pub fn del_higher(
    mmd: &mut MultiresModifierData,
    mdisps: &mut Vec<MDisps>,
    masks: &mut [GridPaintMask],
    lvl: i32,
    in_sculpt_mode: bool,
) -> bool {
    let levels = i32::from(mmd.totlvl) - lvl;
    if levels <= 0 {
        return false;
    }
    if lvl > 0 {
        let nsize = SIDE_TOT[lvl as usize] as usize;
        let hsize = SIDE_TOT[mmd.totlvl as usize] as usize;
        for (i, md) in mdisps.iter_mut().enumerate() {
            let mut disps = vec![[0.0; 3]; GRID_TOT[lvl as usize] as usize];
            if !md.disps.is_empty() {
                copy_grid(&mut disps, nsize, &md.disps, hsize);
                if !md.hidden.is_empty() {
                    md.hidden = downsample_hidden(&md.hidden, i32::from(mmd.totlvl), lvl);
                }
            }
            md.disps = disps;
            if let Some(mask) = masks.get_mut(i) {
                grid_paint_mask_downsample(mask, lvl);
            }
        }
    } else {
        mdisps.clear();
        for mask in masks.iter_mut() {
            *mask = GridPaintMask::default();
        }
    }
    set_tot_level(mmd, lvl, in_sculpt_mode);
    true
}

/// Bilinear sample of a legacy displacement grid at fractional (u, v) in
/// element coordinates, clamped to the grid; NaN input yields `None`.
pub fn old_mdisps_bilinear(disps: &[Vec3], side: usize, u: f32, v: f32) -> Option<Vec3> {
    if disps.is_empty() || side == 0 || u.is_nan() || v.is_nan() {
        return None;
    }
    let max = (side - 1) as f32;
    let u = u.clamp(0.0, max);
    let v = v.clamp(0.0, max);
    let x = u.floor() as usize;
    let y = v.floor() as usize;
    let x2 = (x + 1).min(side - 1);
    let y2 = (y + 1).min(side - 1);
    let urat = u - x as f32;
    let vrat = v - y as f32;
    let at = |xx: usize, yy: usize| disps.get(yy * side + xx).copied().unwrap_or([0.0; 3]);
    let mut out = [0.0f32; 3];
    for c in 0..3 {
        let top = at(x, y)[c] * (1.0 - urat) + at(x2, y)[c] * urat;
        let bottom = at(x, y2)[c] * (1.0 - urat) + at(x2, y2)[c] * urat;
        out[c] = top * (1.0 - vrat) + bottom * vrat;
    }
    Some(out)
}

/// How many corner grids a stored element count represents (largest
/// level whose grid area divides it).
pub fn mdisp_corners(totdisp: usize) -> usize {
    let mut lvl = 13;
    while lvl > 0 {
        let side = grid_size(lvl) as usize;
        if totdisp % (side * side) == 0 {
            return totdisp / (side * side);
        }
        lvl -= 1;
    }
    0
}

pub fn apply_uniform_scale(mdisps: &mut [MDisps], scale: f32) {
    for grid in mdisps {
        for d in &mut grid.disps {
            *d = [d[0] * scale, d[1] * scale, d[2] * scale];
        }
    }
}

/// Scale extracted from a 3x3 matrix (average axis length); displacement
/// scaling uses this even for non-uniform matrices upstream.
pub fn mat3_to_scale(m: &[[f32; 3]; 3]) -> f32 {
    let len = |c: [f32; 3]| (c[0] * c[0] + c[1] * c[1] + c[2] * c[2]).sqrt();
    (len(m[0]) + len(m[1]) + len(m[2])) / 3.0
}
pub fn is_uniform_scaled_m3(m: &[[f32; 3]; 3]) -> bool {
    let len = |c: [f32; 3]| (c[0] * c[0] + c[1] * c[1] + c[2] * c[2]).sqrt();
    let (a, b, c) = (len(m[0]), len(m[1]), len(m[2]));
    (a - b).abs() < 1e-6 && (b - c).abs() < 1e-6
}
pub fn apply_smat(mdisps: &mut [MDisps], totlvl: i8, smat: &[[f32; 3]; 3]) {
    if totlvl == 0 || mdisps.is_empty() {
        return;
    }
    apply_uniform_scale(mdisps, mat3_to_scale(smat));
}

/// After topology change, give empty grids the element count of the
/// first populated grid (zero-filled), so the layer is not erased.
pub fn topology_changed(mdisps: &mut [MDisps]) {
    let grid = mdisps
        .iter()
        .find(|m| !m.disps.is_empty())
        .map(|m| m.disps.len())
        .unwrap_or(0);
    if grid == 0 {
        return;
    }
    for md in mdisps.iter_mut() {
        if md.disps.is_empty() {
            md.disps = vec![[0.0; 3]; grid];
        }
    }
}

/// Sync decision between two modifiers' total levels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SyncAction {
    None,
    SubdivideTo(i32),
    DeleteHigherTo(i32),
}
pub fn sync_levels_action(src_totlvl: i8, dst_totlvl: i8) -> SyncAction {
    if src_totlvl == dst_totlvl {
        SyncAction::None
    } else if src_totlvl > dst_totlvl {
        SyncAction::SubdivideTo(i32::from(src_totlvl))
    } else {
        SyncAction::DeleteHigherTo(i32::from(src_totlvl))
    }
}

/// CCG dirty flags set from modification flags.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CcgDirty {
    pub coords: bool,
    pub hidden: bool,
}
pub fn ccg_mark_as_modified(dirty: &mut CcgDirty, flags: i32) {
    if flags & COORDS_MODIFIED != 0 {
        dirty.coords = true;
    }
    if flags & HIDDEN_MODIFIED != 0 {
        dirty.hidden = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn levels_and_tables() {
        assert_eq!(SIDE_TOT[4], grid_size(4));
        assert_eq!(GRID_TOT[4], 81);
        let mut mmd = MultiresModifierData {
            lvl: 1,
            sculptlvl: 1,
            renderlvl: 1,
            totlvl: 1,
            enabled_realtime: true,
        };
        set_tot_level(&mut mmd, 3, false);
        assert_eq!((mmd.lvl, mmd.totlvl), (3, 3));
        assert_eq!(get_level(&mmd, None, true, false, false), 3);
    }
    #[test]
    fn downsample_and_bilinear() {
        let hidden: Vec<bool> = (0..25).map(|i| i % 2 == 0).collect();
        assert_eq!(downsample_hidden(&hidden, 3, 2).len(), 9);
        let disps: Vec<Vec3> = (0..4).map(|i| [i as f32, 0.0, 0.0]).collect();
        assert_eq!(old_mdisps_bilinear(&disps, 2, 0.5, 0.5), Some([1.5, 0.0, 0.0]));
        assert_eq!(old_mdisps_bilinear(&disps, 2, f32::NAN, 0.0), None);
        assert_eq!(mdisp_corners(81 * 4), 4);
    }
    #[test]
    fn del_higher_downsamples() {
        let mut mmd = MultiresModifierData {
            totlvl: 2,
            lvl: 2,
            sculptlvl: 2,
            renderlvl: 2,
            enabled_realtime: true,
        };
        let mut mdisps = vec![MDisps {
            disps: (0..9).map(|i| [i as f32, 0.0, 0.0]).collect(),
            hidden: vec![true; 9],
        }];
        let mut masks = vec![GridPaintMask {
            data: vec![1.0; 9],
            level: 2,
        }];
        assert!(del_higher(&mut mmd, &mut mdisps, &mut masks, 1, false));
        assert_eq!(mdisps[0].disps.len(), 4);
        assert_eq!(mdisps[0].disps[3], [8.0, 0.0, 0.0]);
        assert_eq!(mmd.totlvl, 1);
    }
}
