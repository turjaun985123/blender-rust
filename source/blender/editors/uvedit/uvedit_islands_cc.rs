//! Rust equivalent of upstream `source/blender/editors/uvedit/uvedit_islands.cc`.

pub const ORIGINAL_PATH: &str = "source/blender/editors/uvedit/uvedit_islands.cc";
pub const ORIGINAL_LINES: u32 = 168;
pub const STATUS: &str = "written-partial: BMesh face-group walk replaced by stand-in face/loop topology";

#[derive(Clone, Debug, Default)]
pub struct Image { pub tiled: bool, pub tile_numbers: Vec<i32> }
/// True when `coords` fall inside the UDIM grid or on an existing tile.
pub fn uv_coords_isect_udim(image: Option<&Image>, udim_grid: [i32; 2], coords: [f32; 2])
    -> bool {
    let floor = [coords[0].floor(), coords[1].floor()];
    if coords[0] < udim_grid[0] as f32 && coords[0] > 0.0
        && coords[1] < udim_grid[1] as f32 && coords[1] > 0.0 {
        return true;
    }
    match image {
        Some(img) if img.tiled => img.tile_numbers.iter().any(|tile| {
            let idx = tile - 1001;
            floor[0] == (idx % 10) as f32 && floor[1] == (idx / 10) as f32
        }),
        Some(_) => floor == [0.0, 0.0],
        None => false,
    }
}
#[derive(Clone, Copy, Debug)]
pub struct UvLoop {
    pub vert: usize, pub uv: [f32; 2], pub edge: usize,
    pub seam: bool, pub selected: bool,
}
#[derive(Clone, Debug)]
pub struct UvFace {
    pub loops: Vec<UvLoop>, pub hidden: bool, pub selected: bool,
}
#[derive(Clone, Debug)]
pub struct FaceIsland { pub faces: Vec<usize>, pub aspect_y: f32 }
#[derive(Clone, Copy, Debug)]
pub struct SharedUvLoopData { pub use_seams: bool }

fn face_affected(face: &UvFace, only_selected_faces: bool, only_selected_uvs: bool) -> bool {
    if face.hidden { return false; }
    if only_selected_faces {
        if only_selected_uvs {
            return face.selected && face.loops.iter().any(|l| l.selected);
        }
        return face.selected;
    }
    true
}
/// Two loops share a UV edge when they sit on the same mesh edge (opposite
/// directions), their endpoint UVs coincide, and the edge is not a seam
/// (when seams split islands).
pub fn bm_loop_uv_shared_edge_check(a: &UvLoop, b: &UvLoop, data: &SharedUvLoopData,
                                    a_next_uv: [f32; 2], b_next_uv: [f32; 2]) -> bool {
    if data.use_seams && (a.seam || b.seam) { return false; }
    if a.edge != b.edge { return false; }
    let close = |p: [f32; 2], q: [f32; 2]| (p[0] - q[0]).abs() < 1e-6 && (p[1] - q[1]).abs() < 1e-6;
    close(a.uv, b_next_uv) && close(a_next_uv, b.uv)
}
/// Group affected faces into islands connected through shared UV edges.
pub fn bm_mesh_calc_uv_islands(faces: &[UvFace], only_selected_faces: bool,
                               only_selected_uvs: bool, use_seams: bool, aspect_y: f32)
    -> Vec<FaceIsland> {
    let data = SharedUvLoopData { use_seams };
    let affected: Vec<bool> = faces.iter()
        .map(|f| face_affected(f, only_selected_faces, only_selected_uvs)).collect();
    // Union-find over faces.
    let mut parent: Vec<usize> = (0..faces.len()).collect();
    fn find(p: &mut [usize], mut i: usize) -> usize {
        while p[i] != i { let nxt = p[p[i]]; p[i] = nxt; i = p[i]; }
        i
    }
    for i in 0..faces.len() {
        if !affected[i] { continue; }
        for j in (i + 1)..faces.len() {
            if !affected[j] { continue; }
            let mut joined = false;
            for (li, la) in faces[i].loops.iter().enumerate() {
                let a_next = faces[i].loops[(li + 1) % faces[i].loops.len()].uv;
                for (lj, lb) in faces[j].loops.iter().enumerate() {
                    let b_next = faces[j].loops[(lj + 1) % faces[j].loops.len()].uv;
                    if bm_loop_uv_shared_edge_check(la, lb, &data, a_next, b_next) {
                        joined = true;
                    }
                }
            }
            if joined {
                let (ri, rj) = (find(&mut parent, i), find(&mut parent, j));
                if ri != rj { parent[ri] = rj; }
            }
        }
    }
    let mut islands: Vec<FaceIsland> = Vec::new();
    let mut roots: Vec<usize> = Vec::new();
    for i in 0..faces.len() {
        if !affected[i] { continue; }
        let r = find(&mut parent, i);
        match roots.iter().position(|x| *x == r) {
            Some(k) => islands[k].faces.push(i),
            None => { roots.push(r); islands.push(FaceIsland { faces: vec![i], aspect_y }); }
        }
    }
    islands
}
#[cfg(test)]
mod tests {
    use super::*;
    fn quad(x: f32, edge_right: usize, seam: bool) -> UvFace {
        let l = |vert, uv, edge| UvLoop { vert, uv, edge, seam: false, selected: true };
        let mut f = UvFace { hidden: false, selected: true, loops: vec![
            l(0, [x, 0.0], 10), l(1, [x + 1.0, 0.0], edge_right),
            l(2, [x + 1.0, 1.0], 12), l(3, [x, 1.0], 13)] };
        f.loops[1].seam = seam;
        f
    }
    #[test] fn udim() {
        assert!(uv_coords_isect_udim(None, [1, 1], [0.5, 0.5]));
        assert!(!uv_coords_isect_udim(None, [1, 1], [1.5, 0.5]));
        let img = Image { tiled: true, tile_numbers: vec![1001, 1012] };
        assert!(uv_coords_isect_udim(Some(&img), [1, 1], [1.5, 1.5]));
        assert!(!uv_coords_isect_udim(Some(&img), [1, 1], [2.5, 0.5]));
    }
    #[test] fn islands_join_and_seam_split() {
        // Second quad shares edge 1 with reversed UV endpoints.
        let mut b = quad(1.0, 20, false);
        b.loops[3].edge = 1; // loop from (1,1) to (1,0) via wrap? set explicit below
        b.loops = vec![
            UvLoop { vert: 1, uv: [1.0, 0.0], edge: 21, seam: false, selected: true },
            UvLoop { vert: 4, uv: [2.0, 0.0], edge: 22, seam: false, selected: true },
            UvLoop { vert: 5, uv: [2.0, 1.0], edge: 23, seam: false, selected: true },
            UvLoop { vert: 2, uv: [1.0, 1.0], edge: 1, seam: false, selected: true },
        ];
        let a = quad(0.0, 1, false);
        assert_eq!(bm_mesh_calc_uv_islands(&[a.clone(), b.clone()], false, false, true, 1.0).len(), 1);
        let a_seam = quad(0.0, 1, true);
        assert_eq!(bm_mesh_calc_uv_islands(&[a_seam, b], false, false, true, 1.0).len(), 2);
        let mut hidden = a; hidden.hidden = true;
        assert_eq!(bm_mesh_calc_uv_islands(&[hidden], false, false, true, 1.0).len(), 0);
    }
}
