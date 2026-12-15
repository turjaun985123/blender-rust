// Rust port of upstream Blender file
// `source/blender/blenkernel/intern/editlattice.cc` (commit 7d892b4e):
// entering/leaving lattice edit mode — snapshot the lattice (points and
// deform weights) into an edit copy, then write it back, updating the
// active shape key when one is being edited. Self-contained: DNA
// Lattice/Object/Key are reduced to the local types below.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/editlattice.cc";
pub const ORIGINAL_LINES: u32 = 140;
pub const STATUS: &str = "written";

/// One lattice control point (DNA `BPoint`, fields edit mode touches).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BPoint {
    pub vec: [f32; 3],
    pub alfa: f32,
    pub select: bool,
    pub hide: bool,
}

/// One deform-weight entry (DNA `MDeformWeight`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DeformWeight { pub def_nr: i32, pub weight: f32 }

/// Per-vertex deform weights (DNA `MDeformVert`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DeformVert { pub dw: Vec<DeformWeight>, pub flag: i32 }

/// Shape-key block (DNA `KeyBlock`): flat xyz triples in `data`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KeyBlock {
    pub name: String,
    pub totelem: i32,
    pub data: Vec<f32>,
}

/// Shape keys attached to a lattice (DNA `Key`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Key { pub block: Vec<KeyBlock> }

/// Edit-mode snapshot holder (DNA `EditLatt`).
#[derive(Clone, Debug, PartialEq)]
pub struct EditLatt {
    pub latt: Box<Lattice>,
    /// 1-based active shape-key index, 0 = none (upstream `shapenr`).
    pub shapenr: i32,
}

/// Lattice data-block (DNA `Lattice`, reduced).
#[derive(Clone, Debug, PartialEq)]
pub struct Lattice {
    pub pntsu: i32,
    pub pntsv: i32,
    pub pntsw: i32,
    pub typeu: i16,
    pub typev: i16,
    pub typew: i16,
    pub flag: i16,
    pub actbp: i32,
    pub fu: f32,
    pub fv: f32,
    pub fw: f32,
    pub du: f32,
    pub dv: f32,
    pub dw: f32,
    /// Control points, `pntsu * pntsv * pntsw` entries (upstream `def`).
    pub def: Vec<BPoint>,
    pub dvert: Option<Vec<DeformVert>>,
    pub key: Option<Key>,
    pub editlatt: Option<Box<EditLatt>>,
}
impl Default for Lattice {
    fn default() -> Self {
        Self { pntsu: 2, pntsv: 2, pntsw: 2, typeu: 0, typev: 0, typew: 0,
               flag: 0, actbp: 0, fu: 1.0, fv: 1.0, fw: 1.0,
               du: 1.0, dv: 1.0, dw: 1.0, def: Vec::new(), dvert: None,
               key: None, editlatt: None }
    }
}
impl Lattice {
    pub fn tot_points(&self) -> usize {
        (self.pntsu.max(0) * self.pntsv.max(0) * self.pntsw.max(0)) as usize
    }
    /// Build a lattice with a regular grid of control points in [-1, 1].
    pub fn new_grid(pntsu: i32, pntsv: i32, pntsw: i32) -> Self {
        let mut lt = Self { pntsu, pntsv, pntsw, ..Default::default() };
        let axis = |i: i32, n: i32| if n > 1 { -1.0 + 2.0 * i as f32 / (n - 1) as f32 } else { 0.0 };
        for w in 0..pntsw {
            for v in 0..pntsv {
                for u in 0..pntsu {
                    lt.def.push(BPoint {
                        vec: [axis(u, pntsu), axis(v, pntsv), axis(w, pntsw)],
                        alfa: 1.0, select: false, hide: false,
                    });
                }
            }
        }
        lt
    }
}

/// Object holding a lattice (DNA `Object` reduced to the fields used).
#[derive(Clone, Debug, PartialEq)]
pub struct LatticeObject {
    pub name: String,
    pub data: Lattice,
    /// 1-based active shape-key index (upstream `Object.shapenr`).
    pub shapenr: i32,
}

/// `BKE_keyblock_from_object` reduced: the active key block, if any.
/// Upstream resolves `shapenr` against the key's block list.
pub fn keyblock_from_object(ob: &LatticeObject) -> Option<usize> {
    let key = ob.data.key.as_ref()?;
    if ob.shapenr >= 1 && (ob.shapenr as usize) <= key.block.len() {
        Some(ob.shapenr as usize - 1)
    } else {
        None
    }
}

/// `BKE_keyblock_convert_to_lattice` reduced: copy key-block positions
/// into the lattice control points before snapshotting for edit mode.
pub fn keyblock_convert_to_lattice(actkey: &KeyBlock, lt: &mut Lattice) {
    let tot = lt.tot_points().min(actkey.totelem.max(0) as usize)
        .min(actkey.data.len() / 3).min(lt.def.len());
    for i in 0..tot {
        lt.def[i].vec = [actkey.data[3 * i], actkey.data[3 * i + 1], actkey.data[3 * i + 2]];
    }
}

/// `BKE_editlattice_free`: drop the edit snapshot, if present.
pub fn bke_editlattice_free(ob: &mut LatticeObject) {
    ob.data.editlatt = None;
}

/// `BKE_editlattice_make`: free any old snapshot, pull the active shape
/// key into the lattice, then deep-copy points and deform weights into
/// a fresh edit lattice, remembering the edited shape number.
pub fn bke_editlattice_make(obedit: &mut LatticeObject) {
    bke_editlattice_free(obedit);
    if let Some(idx) = keyblock_from_object(obedit) {
        let actkey = obedit.data.key.as_ref().unwrap().block[idx].clone();
        keyblock_convert_to_lattice(&actkey, &mut obedit.data);
    }
    let lt = &obedit.data;
    let mut editlt = Lattice {
        pntsu: lt.pntsu, pntsv: lt.pntsv, pntsw: lt.pntsw,
        typeu: lt.typeu, typev: lt.typev, typew: lt.typew,
        flag: lt.flag, actbp: lt.actbp,
        fu: lt.fu, fv: lt.fv, fw: lt.fw, du: lt.du, dv: lt.dv, dw: lt.dw,
        def: lt.def.clone(),
        dvert: lt.dvert.clone(),
        key: None,
        editlatt: None,
    };
    // Upstream copies exactly pntsu*pntsv*pntsw deform verts.
    let tot_points = editlt.tot_points();
    if let Some(dvert) = &mut editlt.dvert {
        dvert.truncate(tot_points);
    }
    let shapenr = if obedit.data.key.is_some() { obedit.shapenr } else { 0 };
    obedit.data.editlatt = Some(Box::new(EditLatt { latt: Box::new(editlt), shapenr }));
}

/// `BKE_editlattice_load`: write the edit snapshot back into the lattice
/// (points, dimensions, interpolation types, deform weights) and, when a
/// shape key was being edited, into that key block. No-op without an
/// edit snapshot (upstream assumes one exists).
pub fn bke_editlattice_load(obedit: &mut LatticeObject) {
    let Some(editlatt) = obedit.data.editlatt.take() else { return };
    let editlt = *editlatt.latt;
    let shapenr = editlatt.shapenr;
    let lt = &mut obedit.data;

    lt.def = editlt.def.clone();
    lt.flag = editlt.flag;
    lt.pntsu = editlt.pntsu;
    lt.pntsv = editlt.pntsv;
    lt.pntsw = editlt.pntsw;
    lt.typeu = editlt.typeu;
    lt.typev = editlt.typev;
    lt.typew = editlt.typew;
    lt.actbp = editlt.actbp;
    lt.fu = editlt.fu;
    lt.fv = editlt.fv;
    lt.fw = editlt.fw;
    lt.du = editlt.du;
    lt.dv = editlt.dv;
    lt.dw = editlt.dw;

    if shapenr != 0 {
        if let Some(key) = &mut lt.key {
            if let Some(actkey) = key.block.get_mut(shapenr as usize - 1) {
                let tot = editlt.tot_points().min(editlt.def.len());
                actkey.data = Vec::with_capacity(tot * 3);
                for bp in &editlt.def[..tot] {
                    actkey.data.extend_from_slice(&bp.vec);
                }
                actkey.totelem = tot as i32;
            }
        }
    }

    lt.dvert = editlt.dvert.clone().map(|mut dvert| {
        dvert.truncate(lt.tot_points());
        dvert
    });

    // Upstream keeps the edit lattice alive after load (freed on exit);
    // restore it so repeated loads/edits see the same snapshot.
    obedit.data.editlatt = Some(Box::new(EditLatt { latt: Box::new(editlt), shapenr }));
}

#[cfg(test)]
mod tests {
    use super::*;
    fn object_with_key() -> LatticeObject {
        let mut lt = Lattice::new_grid(2, 2, 2);
        lt.dvert = Some(vec![DeformVert {
            dw: vec![DeformWeight { def_nr: 0, weight: 0.5 }], flag: 0,
        }; 8]);
        let mut data = Vec::new();
        for i in 0..8 { data.extend_from_slice(&[i as f32, 0.0, 0.0]); }
        lt.key = Some(Key { block: vec![
            KeyBlock { name: "Basis".into(), totelem: 8, data: vec![0.0; 24] },
            KeyBlock { name: "Key 1".into(), totelem: 8, data },
        ]});
        LatticeObject { name: "Lattice".into(), data: lt, shapenr: 2 }
    }
    #[test]
    fn make_edit_load_round_trip() {
        let mut ob = object_with_key();
        bke_editlattice_make(&mut ob);
        // Active key positions were pulled in before the snapshot.
        assert_eq!(ob.data.def[3].vec, [3.0, 0.0, 0.0]);
        let edit = ob.data.editlatt.as_mut().unwrap();
        assert_eq!(edit.shapenr, 2);
        assert_eq!(edit.latt.dvert.as_ref().unwrap().len(), 8);
        // Edit a point and the deform weights, then load back.
        edit.latt.def[0].vec = [9.0, 9.0, 9.0];
        edit.latt.dvert.as_mut().unwrap()[0].dw[0].weight = 1.0;
        bke_editlattice_load(&mut ob);
        assert_eq!(ob.data.def[0].vec, [9.0, 9.0, 9.0]);
        assert_eq!(ob.data.dvert.as_ref().unwrap()[0].dw[0].weight, 1.0);
        let key = &ob.data.key.as_ref().unwrap().block[1];
        assert_eq!(key.totelem, 8);
        assert_eq!(&key.data[0..3], &[9.0, 9.0, 9.0]);
        bke_editlattice_free(&mut ob);
        assert!(ob.data.editlatt.is_none());
        // Load without a snapshot is a no-op.
        bke_editlattice_load(&mut ob);
    }
    #[test]
    fn make_without_key() {
        let mut ob = LatticeObject { name: "L".into(),
            data: Lattice::new_grid(3, 2, 2), shapenr: 0 };
        bke_editlattice_make(&mut ob);
        assert_eq!(ob.data.editlatt.as_ref().unwrap().shapenr, 0);
        assert_eq!(ob.data.editlatt.as_ref().unwrap().latt.def.len(), 12);
    }
}
