//! Transform-vertex plumbing and point normals for curves edit mode.
pub const ORIGINAL_PATH: &str = "source/blender/editors/curves/intern/curves_data.cc";
pub const ORIGINAL_LINES: u32 = 140;
pub const STATUS: &str = "written-partial: point-normal computation delegated to caller-supplied normals; attribute storage stand-ins";

pub type Vec3 = [f32; 3];
pub const SELECT: u32 = 1;

/// Stand-in for `bke::CurvesGeometry` position attributes.
#[derive(Clone, Debug, Default)]
pub struct CurvesGeometry {
    pub positions: Vec<Vec3>,
    pub handle_left: Option<Vec<Vec3>>,
    pub handle_right: Option<Vec<Vec3>>,
    pub has_bezier: bool,
    pub positions_changed: bool,
    pub auto_handles_recalculated: bool,
}
impl CurvesGeometry {
    pub fn points_num(&self) -> usize { self.positions.len() }
    /// `get_curves_positions_for_write` span count: positions, plus both
    /// handle spans when any curve is Bezier (creating them if absent).
    pub fn ensure_position_spans(&mut self) -> usize {
        if self.has_bezier {
            let n = self.positions.len();
            if self.handle_left.is_none() { self.handle_left = Some(vec![[0.0; 3]; n]); }
            if self.handle_right.is_none() { self.handle_right = Some(vec![[0.0; 3]; n]); }
            3
        } else { 1 }
    }
    pub fn position_spans_len(&self) -> usize {
        1 + usize::from(self.handle_left.is_some() && self.handle_right.is_some()) * 2
    }
    fn span_mut(&mut self, attribute_i: usize) -> Option<&mut Vec<Vec3>> {
        match attribute_i {
            0 => Some(&mut self.positions),
            1 => self.handle_left.as_mut(),
            2 => self.handle_right.as_mut(),
            _ => None,
        }
    }
}

/// Selection masks for the (up to) three position attributes:
/// [control points, left handles, right handles].
pub type SelectionMasks = [Vec<usize>; 3];

/// `transverts_curves_selection`: with a single selection attribute name
/// only control points are selected; with three (Bezier handle selection)
/// each attribute has its own mask, restricted to Bezier points upstream.
/// `skip_handles` removes handle entries whose control point is selected.
pub fn transverts_curves_selection(selection_names_len: usize,
                                   point_sel: &[bool],
                                   handle_left_sel: Option<&[bool]>,
                                   handle_right_sel: Option<&[bool]>,
                                   skip_handles: bool) -> SelectionMasks {
    let mask = |sel: Option<&[bool]>| -> Vec<usize> {
        sel.map(|s| s.iter().enumerate().filter_map(|(i, &b)| b.then_some(i)).collect())
            .unwrap_or_default()
    };
    let mut selection = [mask(Some(point_sel)), Vec::new(), Vec::new()];
    if selection_names_len != 1 {
        selection[1] = mask(handle_left_sel);
        selection[2] = mask(handle_right_sel);
    }
    if skip_handles {
        let points: std::collections::HashSet<usize> = selection[0].iter().copied().collect();
        selection[1].retain(|i| !points.contains(i));
        selection[2].retain(|i| !points.contains(i));
    }
    selection
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TransVert { pub loc: Vec3, pub oldloc: Vec3, pub flag: u32 }
#[derive(Clone, Debug, Default)]
pub struct TransVertStore { pub transverts: Vec<TransVert> }
impl TransVertStore { pub fn transverts_tot(&self) -> usize { self.transverts.len() } }

/// `transverts_from_curves_positions_create`: snapshot selected locations
/// (attribute-major order) into the store; empty selection leaves it alone.
pub fn transverts_from_curves_positions_create(curves: &mut CurvesGeometry,
                                               tvs: &mut TransVertStore,
                                               selection: &SelectionMasks) {
    let size: usize = selection.iter().map(Vec::len).sum();
    if size == 0 { return; }
    // Ensure handle spans exist before reading, as upstream does.
    if curves.has_bezier {
        let n = curves.points_num();
        if curves.handle_left.is_none() { curves.handle_left = Some(vec![[0.0; 3]; n]); }
        if curves.handle_right.is_none() { curves.handle_right = Some(vec![[0.0; 3]; n]); }
    }
    let mut out = Vec::with_capacity(size);
    for (attribute_i, mask) in selection.iter().enumerate() {
        if mask.is_empty() { continue; }
        if let Some(span) = curves.span_mut(attribute_i) {
            for &i in mask {
                if let Some(&loc) = span.get(i) {
                    out.push(TransVert { loc, oldloc: loc, flag: SELECT });
                }
            }
        }
    }
    tvs.transverts = out;
}

/// `transverts_update_curves`: apply `loc - oldloc` deltas back; a size
/// mismatch (selection changed mid-transform) is a no-op. Tags positions
/// changed and recalculates Bezier auto handles (recorded as flags).
pub fn transverts_update_curves(curves: &mut CurvesGeometry, tvs: &TransVertStore,
                                selection: &SelectionMasks) {
    let size: usize = selection.iter().map(Vec::len).sum();
    if size == 0 || size != tvs.transverts_tot() { return; }
    let mut offset = 0;
    for (attribute_i, mask) in selection.iter().enumerate() {
        if let Some(span) = curves.span_mut(attribute_i) {
            for (pos, &i) in mask.iter().enumerate() {
                let tv = tvs.transverts[offset + pos];
                if let Some(p) = span.get_mut(i) {
                    for a in 0..3 { p[a] += tv.loc[a] - tv.oldloc[a]; }
                }
            }
        }
        offset += mask.len();
    }
    curves.positions_changed = true;
    curves.auto_handles_recalculated = true;
}

/// `point_normals_array_create`: allocate and fill via the normals kernel,
/// supplied here as a callback over the geometry.
pub fn point_normals_array_create(curves: &CurvesGeometry,
                                  calc: impl Fn(&CurvesGeometry, &mut [Vec3])) -> Vec<Vec3> {
    let mut data = vec![[0.0; 3]; curves.points_num()];
    calc(curves, &mut data);
    data
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn selection_and_round_trip() {
        let sel = transverts_curves_selection(3, &[true, false, true],
            Some(&[true, true, false]), Some(&[false, true, true]), true);
        assert_eq!(sel, [vec![0, 2], vec![1], vec![1]]);
        let mut curves = CurvesGeometry { positions: vec![[0.0; 3], [1.0, 0.0, 0.0], [2.0, 0.0, 0.0]],
            handle_left: Some(vec![[0.0; 3]; 3]), handle_right: Some(vec![[0.0; 3]; 3]),
            has_bezier: true, ..Default::default() };
        let mut tvs = TransVertStore::default();
        transverts_from_curves_positions_create(&mut curves, &mut tvs, &sel);
        assert_eq!(tvs.transverts_tot(), 4);
        for tv in &mut tvs.transverts { tv.loc[1] += 0.5; }
        transverts_update_curves(&mut curves, &tvs, &sel);
        assert_eq!(curves.positions[0][1], 0.5);
        assert_eq!(curves.positions[1][1], 0.0);
        assert!(curves.positions_changed && curves.auto_handles_recalculated);
        // Mismatched store: no-op.
        let bad = TransVertStore::default();
        transverts_update_curves(&mut curves, &bad, &sel);
        assert_eq!(curves.positions[0][1], 0.5);
    }
}
