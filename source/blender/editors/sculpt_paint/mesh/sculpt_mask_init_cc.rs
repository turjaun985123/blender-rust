//! Mask initialization operator (random per vert / face set / loose part).
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/sculpt_mask_init.cc";
pub const ORIGINAL_LINES: u32 = 305;
pub const STATUS: &str = "written-partial: PBVH node iteration, SubdivCCG/BMesh mask storage and undo push replaced by stand-in mask arrays";
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum InitMode { #[default] Random = 0, FaceSet = 1, Island = 2 }
impl InitMode {
    pub fn identifier(self) -> &'static str {
        match self {
            InitMode::Random => "RANDOM_PER_VERTEX",
            InitMode::FaceSet => "RANDOM_PER_FACE_SET",
            InitMode::Island => "RANDOM_PER_LOOSE_PART",
        }
    }
}
/// Deterministic stand-in for the upstream RNG stream.
pub struct Rng(u64);
impl Rng {
    pub fn new(seed: u64) -> Self { Self(seed.max(1)) }
    pub fn next_f32(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 40) as f32 / (1u64 << 24) as f32
    }
}
/// Write mask values for the given verts (mesh variant).
pub fn write_mask_mesh(mask: &mut [f32], verts: &[i32],
    write_fn: &mut dyn FnMut(&mut [f32], &[i32])) {
    let mut values = vec![0.0f32; verts.len()];
    write_fn(&mut values, verts);
    for (i, &v) in verts.iter().enumerate() {
        if v >= 0 && (v as usize) < mask.len() { mask[v as usize] = values[i]; }
    }
}
/// Grids variant shares the write shape over grid element indices.
pub fn init_mask_grids(mask: &mut [f32], elements: &[i32], values: &[f32]) {
    for (i, &e) in elements.iter().enumerate() {
        if e >= 0 && (e as usize) < mask.len() {
            mask[e as usize] = values.get(i).copied().unwrap_or(0.0);
        }
    }
}
#[derive(Clone, Copy, Debug, Default)]
pub struct PollContext { pub sculpt_mode: bool, pub has_object: bool }
pub fn poll(ctx: &PollContext) -> bool { ctx.sculpt_mode && ctx.has_object }
/// Exec: fill `mask` according to mode. `vert_face_set`/`vert_island` give
/// the grouping key per vert for the grouped modes; one random value is
/// shared per group.
pub fn sculpt_mask_init_exec(mode: InitMode, mask: &mut [f32],
    vert_face_set: &[i32], vert_island: &[i32], seed: u64) -> bool {
    let mut rng = Rng::new(seed);
    match mode {
        InitMode::Random => {
            for m in mask.iter_mut() { *m = rng.next_f32(); }
        }
        InitMode::FaceSet | InitMode::Island => {
            let keys = if mode == InitMode::FaceSet { vert_face_set } else { vert_island };
            let mut group_values: Vec<(i32, f32)> = Vec::new();
            for (i, m) in mask.iter_mut().enumerate() {
                let key = keys.get(i).copied().unwrap_or(0);
                let value = match group_values.iter().find(|(k, _)| *k == key) {
                    Some(&(_, v)) => v,
                    None => {
                        let v = rng.next_f32();
                        group_values.push((key, v));
                        v
                    }
                };
                *m = value;
            }
        }
    }
    true
}
#[derive(Clone, Copy, Debug)]
pub struct OperatorType {
    pub name: &'static str,
    pub idname: &'static str,
    pub description: &'static str,
    pub flags: &'static [&'static str],
    pub mode_items: &'static [(i32, &'static str)],
    pub mode_default: InitMode,
}
pub fn sculpt_ot_mask_init() -> OperatorType {
    OperatorType {
        name: "Init Mask",
        idname: "SCULPT_OT_mask_init",
        description: "Creates a new mask for the entire mesh",
        flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO"],
        mode_items: &[(0, "RANDOM_PER_VERTEX"), (1, "RANDOM_PER_FACE_SET"),
            (2, "RANDOM_PER_LOOSE_PART")],
        mode_default: InitMode::Random,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn grouped_modes_share_values() {
        let mut mask = vec![0.0; 4];
        sculpt_mask_init_exec(InitMode::FaceSet, &mut mask, &[1, 1, 2, 2], &[], 42);
        assert_eq!(mask[0], mask[1]);
        assert_eq!(mask[2], mask[3]);
        assert!(mask.iter().all(|m| (0.0..1.0).contains(m)));
        assert_eq!(sculpt_ot_mask_init().idname, "SCULPT_OT_mask_init");
    }
}
