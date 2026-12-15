//! CURVES_OT_separate: move selected curves/points to a new object.
pub const ORIGINAL_PATH: &str = "source/blender/editors/curves/intern/separate.cc";
pub const ORIGINAL_LINES: u32 = 139;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectionDomain { Point, Curve }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CurvesGeometry {
    pub offsets: Vec<i32>, pub positions: Vec<[f32; 3]>, pub cyclic: Vec<bool>,
}
impl CurvesGeometry {
    pub fn curves_num(&self) -> usize { self.cyclic.len() }
    fn curve_range(&self, curve: usize) -> (usize, usize) {
        (self.offsets[curve] as usize, self.offsets[curve + 1] as usize)
    }
    /// Copy the curves whose mask entry is true.
    pub fn copy_curve_selection(&self, mask: &[bool]) -> CurvesGeometry {
        let mut out = CurvesGeometry { offsets: vec![0], ..Default::default() };
        for curve in 0..self.curves_num() {
            if !mask.get(curve).copied().unwrap_or(false) { continue; }
            let (s, e) = self.curve_range(curve);
            out.positions.extend_from_slice(&self.positions[s..e]);
            out.offsets.push(out.positions.len() as i32);
            out.cyclic.push(self.cyclic[curve]);
        }
        out
    }
    pub fn remove_curves(&mut self, mask: &[bool]) {
        let keep: Vec<bool> = (0..self.curves_num())
            .map(|c| !mask.get(c).copied().unwrap_or(false)).collect();
        *self = self.copy_curve_selection(&keep);
    }
}
/// separate_points: selected points form the separated geometry,
/// keeping runs of consecutive selected points as curves (cyclic
/// runs wrapping the seam stay one curve); the rest is retained.
pub fn separate_points(
    src: &CurvesGeometry, selected: &[bool],
) -> (CurvesGeometry, CurvesGeometry) {
    let mut separated = CurvesGeometry { offsets: vec![0], ..Default::default() };
    let mut retained = CurvesGeometry { offsets: vec![0], ..Default::default() };
    for curve in 0..src.curves_num() {
        let (s, e) = src.curve_range(curve);
        let n = e - s;
        let sel: Vec<bool> = (0..n).map(|i| selected.get(s + i).copied().unwrap_or(false)).collect();
        for (want, out) in [(true, &mut separated), (false, &mut retained)] {
            if sel.iter().all(|&v| v == want) && n > 0 {
                out.positions.extend_from_slice(&src.positions[s..e]);
                out.offsets.push(out.positions.len() as i32);
                out.cyclic.push(src.cyclic[curve]);
                continue;
            }
            // Emit maximal runs; a run touching both ends of a cyclic
            // curve is merged by starting the scan at an unselected gap.
            let start_at = if src.cyclic[curve] {
                (0..n).find(|&i| sel[i] != want).map(|i| i + 1).unwrap_or(0)
            } else { 0 };
            let mut run: Vec<[f32; 3]> = Vec::new();
            for k in 0..n {
                let i = (start_at + k) % n;
                if sel[i] == want {
                    run.push(src.positions[s + i]);
                } else if !run.is_empty() {
                    out.positions.extend_from_slice(&run);
                    out.offsets.push(out.positions.len() as i32);
                    out.cyclic.push(false);
                    run.clear();
                }
            }
            if !run.is_empty() {
                out.positions.extend_from_slice(&run);
                out.offsets.push(out.positions.len() as i32);
                out.cyclic.push(false);
            }
        }
    }
    (separated, retained)
}
#[derive(Clone, Debug, PartialEq)]
pub struct SeparateSource {
    pub object_id: usize, pub curves_id: usize, pub name: String,
    pub domain: SelectionDomain, pub geometry: CurvesGeometry,
    pub point_selection: Vec<bool>, pub curve_selection: Vec<bool>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct SeparateOutput {
    pub source_object: usize,
    pub new_curves_name: String,
    pub separated: CurvesGeometry,
    pub retained: CurvesGeometry,
    pub actions: Vec<&'static str>,
}
/// separate_exec over stand-ins: one output per source with a
/// non-empty selection; cancelled when nothing is selected anywhere.
pub fn separate_exec(sources: &[SeparateSource]) -> Option<Vec<SeparateOutput>> {
    let mut outputs = Vec::new();
    for src in sources {
        let (separated, retained) = match src.domain {
            SelectionDomain::Point => {
                if !src.point_selection.iter().any(|&v| v) { continue; }
                separate_points(&src.geometry, &src.point_selection)
            }
            SelectionDomain::Curve => {
                if !src.curve_selection.iter().any(|&v| v) { continue; }
                let separated = src.geometry.copy_curve_selection(&src.curve_selection);
                let mut retained = src.geometry.clone();
                retained.remove_curves(&src.curve_selection);
                (separated, retained)
            }
        };
        outputs.push(SeparateOutput {
            source_object: src.object_id,
            new_curves_name: src.name.clone(),
            separated, retained,
            actions: vec!["add_duplicate_object", "tag_src_geometry",
                          "tag_dst_geometry", "notify_object_draw",
                          "DEG_relations_tag_update"],
        });
    }
    if outputs.is_empty() { None } else { Some(outputs) }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OperatorType {
    pub name: &'static str, pub idname: &'static str,
    pub description: &'static str, pub poll: &'static str, pub flag: u32,
}
pub fn curves_ot_separate() -> OperatorType {
    OperatorType { name: "Separate", idname: "CURVES_OT_separate",
        description: "Separate selected geometry into a new object",
        poll: "editable_curves_in_edit_mode_poll", flag: 0b11 }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn geo() -> CurvesGeometry {
        CurvesGeometry { offsets: vec![0, 4, 6],
            positions: (0..6).map(|i| [i as f32, 0.0, 0.0]).collect(),
            cyclic: vec![false, false] }
    }
    #[test]
    fn curve_domain_split() {
        let src = SeparateSource { object_id: 1, curves_id: 1, name: "Hair".into(),
            domain: SelectionDomain::Curve, geometry: geo(),
            point_selection: vec![], curve_selection: vec![true, false] };
        let out = separate_exec(&[src]).unwrap();
        assert_eq!(out[0].separated.positions.len(), 4);
        assert_eq!(out[0].retained.positions.len(), 2);
    }
    #[test]
    fn point_runs_split() {
        let (sep, ret) = separate_points(&geo(), &[true, true, false, true, false, false]);
        assert_eq!(sep.curves_num(), 2);
        assert_eq!(ret.positions.len(), 3);
    }
    #[test]
    fn nothing_selected_cancels() {
        let src = SeparateSource { object_id: 1, curves_id: 1, name: "x".into(),
            domain: SelectionDomain::Curve, geometry: geo(),
            point_selection: vec![], curve_selection: vec![false, false] };
        assert!(separate_exec(&[src]).is_none());
    }
}
