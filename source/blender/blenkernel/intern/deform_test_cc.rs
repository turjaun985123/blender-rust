//! Tests for deform-weight normalisation (`BKE_defvert_normalize_ex`
//! semantics): empty, single, two and four weights across subset /
//! locked / soft-locked flag combinations.
//!
//! Self-contained: a local copy of the normalisation routine (same
//! semantics as `deform_cc.rs`) so the tests stand alone.
//! Omissions: none; every upstream case is reproduced.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/deform_test.cc";
pub const ORIGINAL_LINES: u32 = 230;
pub const STATUS: &str = "written";

#[derive(Clone, Debug, PartialEq)]
pub struct MDeformWeight {
    pub def_nr: i32,
    pub weight: f32,
}

#[derive(Clone, Debug, Default)]
pub struct MDeformVert {
    pub dw: Vec<MDeformWeight>,
}

fn flag(flags: &[bool], def_nr: i32, default: bool) -> bool {
    if flags.is_empty() {
        default
    } else {
        flags.get(def_nr as usize).copied().unwrap_or(default)
    }
}

/// Normalise included weights to sum to 1; hard-locked weights are
/// untouched, soft-locked weights move only when regular weights
/// cannot absorb the slack, and a lone included unlocked group is
/// forced to 1 (even from zero).
pub fn defvert_normalize_ex(
    dvert: &mut MDeformVert,
    subset_flags: &[bool],
    lock_flags: &[bool],
    soft_lock_flags: &[bool],
) {
    if dvert.dw.is_empty() {
        return;
    }
    if dvert.dw.len() == 1 {
        let w = &mut dvert.dw[0];
        if flag(subset_flags, w.def_nr, true) && !flag(lock_flags, w.def_nr, false) {
            w.weight = 1.0;
        }
        return;
    }
    let (mut locked, mut soft, mut regular) = (0.0f32, 0.0f32, 0.0f32);
    let mut soft_count = 0usize;
    for w in &dvert.dw {
        if !flag(subset_flags, w.def_nr, true) {
            continue;
        }
        if flag(lock_flags, w.def_nr, false) {
            locked += w.weight;
        } else if flag(soft_lock_flags, w.def_nr, false) {
            soft += w.weight;
            soft_count += 1;
        } else {
            regular += w.weight;
        }
    }
    let available = (1.0 - locked).max(0.0);
    if regular <= 0.0 && soft <= 0.0 {
        if soft_count == 0 {
            return;
        }
        let each = available / soft_count as f32;
        for w in &mut dvert.dw {
            if flag(subset_flags, w.def_nr, true)
                && !flag(lock_flags, w.def_nr, false)
                && flag(soft_lock_flags, w.def_nr, false)
            {
                w.weight = each;
            }
        }
        return;
    }
    let (soft_scale, regular_scale) = if soft >= available || regular <= 0.0 {
        (available / soft, 0.0)
    } else {
        (1.0, (available - soft) / regular)
    };
    for w in &mut dvert.dw {
        if !flag(subset_flags, w.def_nr, true) || flag(lock_flags, w.def_nr, false) {
            continue;
        }
        w.weight *= if flag(soft_lock_flags, w.def_nr, false) {
            soft_scale
        } else {
            regular_scale
        };
        w.weight = w.weight.clamp(0.0, 1.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vert(def_nrs: &[i32], weights: &[f32]) -> MDeformVert {
        MDeformVert {
            dw: def_nrs
                .iter()
                .zip(weights)
                .map(|(&def_nr, &weight)| MDeformWeight { def_nr, weight })
                .collect(),
        }
    }
    fn check(v: &MDeformVert, expected: &[f32]) {
        assert_eq!(v.dw.len(), expected.len());
        for (w, &e) in v.dw.iter().zip(expected) {
            assert_eq!(w.weight, e, "group {}", w.def_nr);
        }
    }

    #[test]
    fn empty_weights() {
        let mut v = MDeformVert::default();
        defvert_normalize_ex(&mut v, &[], &[], &[]);
        assert!(v.dw.is_empty());
    }

    #[test]
    fn single_weight() {
        // Excluded from the subset: untouched.
        let mut v = vert(&[0], &[0.5]);
        defvert_normalize_ex(&mut v, &[false], &[false], &[false]);
        check(&v, &[0.5]);
        // Locked: untouched.
        let mut v = vert(&[0], &[0.5]);
        defvert_normalize_ex(&mut v, &[true], &[true], &[false]);
        check(&v, &[0.5]);
        // Unlocked: normalised to 1.
        let mut v = vert(&[0], &[0.5]);
        defvert_normalize_ex(&mut v, &[true], &[false], &[false]);
        check(&v, &[1.0]);
        // Unlocked and soft-locked: normalised to 1.
        let mut v = vert(&[0], &[0.5]);
        defvert_normalize_ex(&mut v, &[true], &[false], &[true]);
        check(&v, &[1.0]);
        // Locked wins over soft-locked.
        let mut v = vert(&[0], &[0.5]);
        defvert_normalize_ex(&mut v, &[true], &[true], &[true]);
        check(&v, &[0.5]);
        // Empty subset flags = everything included.
        let mut v = vert(&[0], &[0.5]);
        defvert_normalize_ex(&mut v, &[], &[false], &[false]);
        check(&v, &[1.0]);
        // Empty lock flags = everything unlocked.
        let mut v = vert(&[0], &[0.5]);
        defvert_normalize_ex(&mut v, &[true], &[], &[false]);
        check(&v, &[1.0]);
        // Zero weight single group is forced to 1.
        let mut v = vert(&[0], &[0.0]);
        defvert_normalize_ex(&mut v, &[], &[], &[]);
        check(&v, &[1.0]);
        // ...unless locked.
        let mut v = vert(&[0], &[0.0]);
        defvert_normalize_ex(&mut v, &[], &[true], &[]);
        check(&v, &[0.0]);
    }

    #[test]
    fn two_weights() {
        let cases: &[(&[bool], &[bool], &[bool], [f32; 2], [f32; 2])] = &[
            // Both excluded.
            (&[false, false], &[false, false], &[false, false], [0.25, 0.25], [0.25, 0.25]),
            // One included: it takes the full weight.
            (&[false, true], &[false, false], &[false, false], [0.25, 0.25], [0.25, 1.0]),
            // Both included.
            (&[true, true], &[false, false], &[false, false], [0.25, 0.25], [0.5, 0.5]),
            // All flags empty: plain normalisation.
            (&[], &[], &[], [0.25, 0.25], [0.5, 0.5]),
            // Both locked.
            (&[], &[true, true], &[false, false], [0.25, 0.25], [0.25, 0.25]),
            // One locked: the other picks up the slack.
            (&[], &[true, false], &[false, false], [0.25, 0.25], [0.25, 0.75]),
            // One soft-locked: the other picks up the slack.
            (&[], &[false, false], &[true, false], [0.25, 0.25], [0.25, 0.75]),
            // Locked + soft-locked: soft-locked picks up the slack.
            (&[], &[true, false], &[false, true], [0.25, 0.25], [0.25, 0.75]),
            // All zero: untouched.
            (&[], &[false, false], &[false, false], [0.0, 0.0], [0.0, 0.0]),
            // All zero, one soft-locked: it takes everything.
            (&[], &[false, false], &[false, true], [0.0, 0.0], [0.0, 1.0]),
            // All zero, both soft-locked: split equally.
            (&[], &[false, false], &[true, true], [0.0, 0.0], [0.5, 0.5]),
        ];
        for (subset, locks, soft, input, expected) in cases {
            let mut v = vert(&[0, 1], input);
            defvert_normalize_ex(&mut v, subset, locks, soft);
            check(&v, expected);
        }
    }

    #[test]
    fn four_weights() {
        // Out-of-order group indices are part of the test: weights
        // are stored for groups [3, 0, 1, 2].
        // One locked, one soft-locked: remaining two absorb slack.
        let mut v = vert(&[3, 0, 1, 2], &[0.0625, 0.125, 0.125, 0.125]);
        defvert_normalize_ex(
            &mut v,
            &[],
            &[true, false, false, false],
            &[false, false, true, false],
        );
        check(&v, &[0.75 / 3.0, 0.125, 0.75 * 2.0 / 3.0, 0.125]);

        // One locked, two soft-locked: the last absorbs slack.
        let mut v = vert(&[3, 0, 1, 2], &[0.125, 0.125, 0.125, 0.125]);
        defvert_normalize_ex(
            &mut v,
            &[],
            &[true, false, false, false],
            &[false, true, true, false],
        );
        check(&v, &[0.625, 0.125, 0.125, 0.125]);

        // Locked + soft-locked + zero regulars: soft-locked absorbs.
        let mut v = vert(&[3, 0, 1, 2], &[0.0, 0.125, 0.0, 0.125]);
        defvert_normalize_ex(
            &mut v,
            &[],
            &[true, false, false, false],
            &[false, false, true, false],
        );
        check(&v, &[0.0, 0.125, 0.0, 0.875]);

        // Locked + two soft-locked + zero: soft-locked split slack.
        let mut v = vert(&[3, 0, 1, 2], &[0.0, 0.125, 0.125, 0.25]);
        defvert_normalize_ex(
            &mut v,
            &[],
            &[true, false, false, false],
            &[false, true, true, false],
        );
        check(&v, &[0.0, 0.125, 0.875 / 3.0, 0.875 * 2.0 / 3.0]);
    }
}
