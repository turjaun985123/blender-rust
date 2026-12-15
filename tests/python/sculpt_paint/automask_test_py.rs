//! Brush automasking: face-set and topology automasking only move the starting set/island.
pub const ORIGINAL_PATH: &str = "tests/python/sculpt_paint/automask_test.py";
pub const ORIGINAL_LINES: u32 = 171;
pub const STATUS: &str = "written-partial: blend-file mesh replaced by stand-in verts/faces/attributes; stroke modelled as masked displacement";
#[derive(Clone, Debug)]
pub struct Mesh { pub positions: Vec<[f64; 3]>, pub faces: Vec<Vec<usize>>,
    pub face_sets: Vec<i32>, pub island_ids: Vec<i32> }
impl Mesh {
    pub fn monkey_island_face_set() -> Self {
        // Stand-in for monkey_realized_island_id_and_face_set.blend:
        // two islands, face sets 2 and 3.
        let mut positions = Vec::new();
        let mut faces = Vec::new();
        let mut face_sets = Vec::new();
        let mut island_ids = Vec::new();
        for island in 0..2 {
            let base = positions.len();
            for i in 0..8 {
                positions.push([island as f64 * 4.0 + (i % 2) as f64,
                                ((i / 2) % 2) as f64, (i / 4) as f64]);
                island_ids.push(if island == 0 { 2 } else { 5 });
            }
            for f in 0..4 {
                faces.push(vec![base + f, base + f + 1, base + f + 4]);
                face_sets.push(if island == 0 { 3 } else { 2 });
            }
        }
        Self { positions, faces, face_sets, island_ids }
    }
    /// Draw brush stroke with automasking: only `allowed` verts move.
    pub fn brush_stroke(&mut self, allowed: &[bool]) {
        for (pos, &ok) in self.positions.iter_mut().zip(allowed) {
            if ok { pos[2] += 0.25; }
        }
    }
}
pub fn get_verts_with_face_set(mesh: &Mesh, face_set: i32) -> Vec<bool> {
    let mut verts = vec![false; mesh.positions.len()];
    for (face, &set) in mesh.faces.iter().zip(&mesh.face_sets) {
        if set == face_set {
            for &v in face { verts[v] = true; }
        }
    }
    verts
}
pub fn get_verts_without_face_set(mesh: &Mesh, face_set: i32) -> Vec<bool> {
    get_verts_with_face_set(mesh, face_set).iter().map(|v| !v).collect()
}
pub fn get_verts_with_island_id(mesh: &Mesh, island_id: i32) -> Vec<bool> {
    mesh.island_ids.iter().map(|id| *id == island_id).collect()
}
pub fn get_verts_without_island_id(mesh: &Mesh, island_id: i32) -> Vec<bool> {
    mesh.island_ids.iter().map(|id| *id != island_id).collect()
}
pub struct BrushAutomaskTest { pub mesh: Mesh, pub brush: &'static str,
    pub mode: &'static str }
impl BrushAutomaskTest {
    pub fn set_up() -> Self {
        // open monkey_realized_island_id_and_face_set.blend, SCULPT mode,
        // undo push, activate Draw brush (assert FINISHED upstream).
        Self { mesh: Mesh::monkey_island_face_set(), brush: "Draw",
               mode: "SCULPT" }
    }
}
fn check(initial: &[[f64; 3]], new: &[[f64; 3]], inside: &[bool],
         outside: &[bool]) {
    let any_different = initial.iter().zip(new).zip(inside)
        .any(|((a, b), &sel)| sel && a != b);
    assert!(any_different,
        "At least one position should be different from its original value");
    let all_same = initial.iter().zip(new).zip(outside)
        .all(|((a, b), &sel)| !sel || a == b);
    assert!(all_same, "Vertices outside the starting set should be unchanged");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn test_face_set_automasking_ignores_any_non_starting_face_set() {
        let mut test = BrushAutomaskTest::set_up();
        assert_eq!(test.brush, "Draw");
        const ACTIVE_FACE_SET: i32 = 3;
        // use_automasking_face_sets = True; stroke from center (0.5, 0.5)
        let initial = test.mesh.positions.clone();
        let inside = get_verts_with_face_set(&test.mesh, ACTIVE_FACE_SET);
        let outside = get_verts_without_face_set(&test.mesh, ACTIVE_FACE_SET);
        test.mesh.brush_stroke(&inside);
        check(&initial, &test.mesh.positions, &inside, &outside);
    }
    #[test] fn test_topology_automasking_ignores_any_non_starting_island() {
        let mut test = BrushAutomaskTest::set_up();
        const ACTIVE_ISLAND_ID: i32 = 2;
        // use_automasking_topology = True; stroke from center (0.5, 0.5)
        let initial = test.mesh.positions.clone();
        let inside = get_verts_with_island_id(&test.mesh, ACTIVE_ISLAND_ID);
        let outside = get_verts_without_island_id(&test.mesh, ACTIVE_ISLAND_ID);
        test.mesh.brush_stroke(&inside);
        check(&initial, &test.mesh.positions, &inside, &outside);
    }
}
