//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_editlattice.h`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Edit-lattice: the editable copy of a lattice's control points,
/// made on entering edit mode and loaded back on exit.
/// Omission: object/mode plumbing.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_editlattice.h";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 19;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

pub type Vec3 = [f32; 3];

#[derive(Clone, Debug, PartialEq)]
pub struct Lattice {
    pub points: Vec<Vec3>,
    pub pnts_u: usize,
    pub pnts_v: usize,
    pub pnts_w: usize,
    pub type_u: i16,
    pub type_v: i16,
    pub type_w: i16,
}
impl Lattice {
    pub fn new(pnts_u: usize, pnts_v: usize, pnts_w: usize) -> Self {
        let mut points = Vec::new();
        for w in 0..pnts_w {
            for v in 0..pnts_v {
                for u in 0..pnts_u {
                    let f = |i: usize, n: usize| {
                        if n <= 1 { 0.0 } else { i as f32 / (n - 1) as f32 - 0.5 }
                    };
                    points.push([f(u, pnts_u), f(v, pnts_v), f(w, pnts_w)]);
                }
            }
        }
        Self { points, pnts_u, pnts_v, pnts_w, type_u: 0, type_v: 0, type_w: 0 }
    }
    pub fn index(&self, u: usize, v: usize, w: usize) -> usize {
        (w * self.pnts_v + v) * self.pnts_u + u
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct EditLattice {
    pub lattice: Lattice,
    pub selected: Vec<bool>,
}
/// `BKE_editlattice_make`: snapshot the lattice for editing.
pub fn editlattice_make(lattice: &Lattice) -> EditLattice {
    EditLattice { selected: vec![false; lattice.points.len()],
                  lattice: lattice.clone() }
}
/// `BKE_editlattice_load`: write edited points back.
pub fn editlattice_load(edit: &EditLattice, lattice: &mut Lattice) {
    lattice.points = edit.lattice.points.clone();
    lattice.pnts_u = edit.lattice.pnts_u;
    lattice.pnts_v = edit.lattice.pnts_v;
    lattice.pnts_w = edit.lattice.pnts_w;
}
/// `BKE_editlattice_free` is ownership drop in Rust; provided for parity.
pub fn editlattice_free(_edit: EditLattice) {}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn edit_round_trip() {
        let mut lattice = Lattice::new(2, 2, 2);
        assert_eq!(lattice.points.len(), 8);
        let mut edit = editlattice_make(&lattice);
        edit.lattice.points[0] = [9.0, 9.0, 9.0];
        editlattice_load(&edit, &mut lattice);
        assert_eq!(lattice.points[0], [9.0, 9.0, 9.0]);
        editlattice_free(edit);
    }
}
