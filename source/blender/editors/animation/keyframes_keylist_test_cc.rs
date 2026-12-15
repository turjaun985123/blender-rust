//! Tests for `AnimKeylist` lookup (find_next / find_prev / find_exact
//! / find_closest) and summary keylists (plain and bone-selection).
//! The keylist under test is re-implemented over stand-in columns so
//! the cases run without Scene/Action DNA.

pub const ORIGINAL_PATH: &str =
    "source/blender/editors/animation/keyframes_keylist_test.cc";
pub const ORIGINAL_LINES: u32 = 364;
pub const STATUS: &str = "written";

pub const CFRA_EPSILON: f32 = 0.01;
pub fn is_cfra_eq(a: f32, b: f32) -> bool { (a - b).abs() <= CFRA_EPSILON }
pub fn is_cfra_lt(a: f32, b: f32) -> bool { a < b - CFRA_EPSILON }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ActKeyColumn {
    pub cfra: f32,
    pub totkey: usize,
    pub selkey: usize,
}
impl ActKeyColumn {
    pub fn selected(&self) -> bool { self.selkey > 0 }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AnimKeylist {
    pub columns: Vec<ActKeyColumn>,
}
impl AnimKeylist {
    pub fn prepare(&mut self) {
        self.columns.sort_by(|a, b| {
            a.cfra.partial_cmp(&b.cfra).unwrap_or(std::cmp::Ordering::Equal)
        });
        let mut merged: Vec<ActKeyColumn> = Vec::new();
        for col in std::mem::take(&mut self.columns) {
            if let Some(last) = merged.last_mut() {
                if is_cfra_eq(last.cfra, col.cfra) {
                    last.totkey += col.totkey;
                    last.selkey += col.selkey;
                    continue;
                }
            }
            merged.push(col);
        }
        self.columns = merged;
    }
    fn lower_bound(&self, frame: f32) -> usize {
        self.columns.partition_point(|c| is_cfra_lt(c.cfra, frame))
    }
    fn upper_bound(&self, frame: f32) -> usize {
        self.columns.partition_point(|c| !is_cfra_lt(frame, c.cfra))
    }
    pub fn find_exact(&self, frame: f32) -> Option<&ActKeyColumn> {
        self.columns.get(self.lower_bound(frame)).filter(|c| is_cfra_eq(c.cfra, frame))
    }
    pub fn find_next(&self, frame: f32) -> Option<&ActKeyColumn> {
        self.columns.get(self.upper_bound(frame))
    }
    pub fn find_prev(&self, frame: f32) -> Option<&ActKeyColumn> {
        let i = self.lower_bound(frame);
        if i == 0 { None } else { self.columns.get(i - 1) }
    }
    pub fn find_closest(&self, frame: f32) -> Option<&ActKeyColumn> {
        match (self.find_prev(frame), self.find_next(frame)) {
            (Some(p), Some(n)) => {
                if (frame - p.cfra).abs() <= (n.cfra - frame).abs() { Some(p) } else { Some(n) }
            }
            (Some(p), None) => Some(p),
            (None, n) => n,
        }
    }
}

/// `build_fcurve`: keys at the given frames, optionally selected.
pub fn build_fcurve(frames: &[f32], selected: &[f32]) -> Vec<(f32, bool)> {
    frames
        .iter()
        .map(|&f| (f, selected.iter().any(|&s| is_cfra_eq(s, f))))
        .collect()
}
/// `create_test_keylist`: columns from several curves' keys.
pub fn create_test_keylist(curves: &[Vec<(f32, bool)>]) -> AnimKeylist {
    let mut list = AnimKeylist::default();
    for curve in curves {
        for &(frame, selected) in curve {
            list.columns.push(ActKeyColumn {
                cfra: frame,
                totkey: 1,
                selkey: usize::from(selected),
            });
        }
    }
    list.prepare();
    list
}
/// Summary over (bone name, bone selected, curve) entries; when
/// `bone_selection_only`, unselected bones contribute nothing.
pub fn slot_summary_keylist(
    entries: &[(Option<&str>, bool, Vec<(f32, bool)>)],
    bone_selection_only: bool,
) -> AnimKeylist {
    let curves: Vec<Vec<(f32, bool)>> = entries
        .iter()
        .filter(|(bone, bone_selected, _)| {
            !bone_selection_only || bone.is_none() || *bone_selected
        })
        .map(|(_, _, curve)| curve.clone())
        .collect();
    create_test_keylist(&curves)
}

/// `assert_act_key_column` as a boolean for table-driven cases.
pub fn column_matches(column: Option<&ActKeyColumn>, frame: f32, totkey: usize, selkey: usize) -> bool {
    match column {
        Some(c) => is_cfra_eq(c.cfra, frame) && c.totkey == totkey && c.selkey == selkey,
        None => false,
    }
}
/// Range-check helpers mirroring the original `check_keylist_find_*`.
pub fn check_find_next(list: &AnimKeylist, from: f32, expected: Option<f32>) -> bool {
    list.find_next(from).map(|c| c.cfra) == expected
}
pub fn check_find_prev(list: &AnimKeylist, from: f32, expected: Option<f32>) -> bool {
    list.find_prev(from).map(|c| c.cfra) == expected
}
pub fn check_find_exact(list: &AnimKeylist, at: f32, expected: Option<f32>) -> bool {
    list.find_exact(at).map(|c| c.cfra) == expected
}
pub fn check_find_closest(list: &AnimKeylist, at: f32, expected: Option<f32>) -> bool {
    list.find_closest(at).map(|c| c.cfra) == expected
}

#[cfg(test)]
mod tests {
    use super::*;
    fn test_keylist() -> AnimKeylist {
        // Two curves sharing frame 10; selected keys at 10 and 30.
        create_test_keylist(&[
            build_fcurve(&[1.0, 10.0, 20.0], &[10.0]),
            build_fcurve(&[10.0, 30.0], &[10.0, 30.0]),
        ])
    }
    #[test]
    fn columns_merged_with_counts() {
        let list = test_keylist();
        assert_eq!(list.columns.len(), 4);
        assert!(column_matches(list.find_exact(10.0), 10.0, 2, 2));
        assert!(column_matches(list.find_exact(1.0), 1.0, 1, 0));
        assert!(list.find_exact(30.0).unwrap().selected());
    }
    #[test]
    fn find_next_range() {
        let list = test_keylist();
        for (from, expected) in [
            (-5.0, Some(1.0)), (0.0, Some(1.0)), (1.0, Some(10.0)),
            (9.0, Some(10.0)), (10.0, Some(20.0)), (19.0, Some(20.0)),
            (20.0, Some(30.0)), (29.0, Some(30.0)), (30.0, None), (100.0, None),
        ] {
            assert!(check_find_next(&list, from, expected), "next from {from}");
        }
    }
    #[test]
    fn find_prev_range() {
        let list = test_keylist();
        for (from, expected) in [
            (-5.0, None), (1.0, None), (2.0, Some(1.0)), (10.0, Some(1.0)),
            (11.0, Some(10.0)), (20.0, Some(10.0)), (21.0, Some(20.0)),
            (30.0, Some(20.0)), (31.0, Some(30.0)), (100.0, Some(30.0)),
        ] {
            assert!(check_find_prev(&list, from, expected), "prev from {from}");
        }
    }
    #[test]
    fn find_exact_range() {
        let list = test_keylist();
        for (at, expected) in [
            (1.0, Some(1.0)), (10.0, Some(10.0)), (20.0, Some(20.0)),
            (30.0, Some(30.0)), (0.0, None), (5.0, None), (15.0, None),
            (31.0, None),
        ] {
            assert!(check_find_exact(&list, at, expected), "exact at {at}");
        }
        // Sub-frame keys within epsilon count as exact.
        assert!(check_find_exact(&list, 10.005, Some(10.0)));
    }
    #[test]
    fn find_closest_cases() {
        let list = test_keylist();
        for (at, expected) in [
            (-10.0, Some(1.0)), (1.0, Some(1.0)), (5.0, Some(1.0)),
            (6.0, Some(10.0)), (15.0, Some(10.0)), (16.0, Some(20.0)),
            (25.0, Some(20.0)), (26.0, Some(30.0)), (100.0, Some(30.0)),
        ] {
            assert!(check_find_closest(&list, at, expected), "closest to {at}");
        }
        let empty = AnimKeylist::default();
        assert!(check_find_closest(&empty, 10.0, None));
        assert!(check_find_next(&empty, 10.0, None));
        assert!(check_find_prev(&empty, 10.0, None));
        assert!(check_find_exact(&empty, 10.0, None));
    }
    #[test]
    fn slot_summary_simple() {
        let list = slot_summary_keylist(
            &[
                (None, false, build_fcurve(&[1.0, 10.0], &[10.0])),
                (None, false, build_fcurve(&[10.0, 20.0], &[])),
            ],
            false,
        );
        assert_eq!(list.columns.len(), 3);
        assert!(column_matches(list.find_exact(10.0), 10.0, 2, 1));
    }
    #[test]
    fn slot_summary_bone_selection() {
        let entries = [
            (Some("Arm.L"), true, build_fcurve(&[1.0, 10.0], &[1.0])),
            (Some("Arm.R"), false, build_fcurve(&[5.0, 10.0], &[5.0])),
            (None, false, build_fcurve(&[20.0], &[])),
        ];
        let all = slot_summary_keylist(&entries, false);
        assert_eq!(all.columns.len(), 4);
        assert!(column_matches(all.find_exact(10.0), 10.0, 2, 0));
        let filtered = slot_summary_keylist(&entries, true);
        assert_eq!(filtered.columns.len(), 3);
        assert!(filtered.find_exact(5.0).is_none());
        assert!(column_matches(filtered.find_exact(10.0), 10.0, 1, 0));
        assert!(column_matches(filtered.find_exact(20.0), 20.0, 1, 0));
    }
}
