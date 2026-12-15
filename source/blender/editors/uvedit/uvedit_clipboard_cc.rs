//! Rust equivalent of upstream `source/blender/editors/uvedit/uvedit_clipboard.cc`.
//! Islands modeled by their unique-UV graph; isomorphism search local.

pub const ORIGINAL_PATH: &str = "source/blender/editors/uvedit/uvedit_clipboard.cc";
pub const ORIGINAL_LINES: u32 = 404;
pub const STATUS: &str = "written-partial: UvElementMap/BMesh extraction replaced by stand-in island graphs; system clipboard serialization absent upstream too";

pub const OPTYPE_REGISTER: u32 = 1 << 0;
pub const OPTYPE_UNDO: u32 = 1 << 1;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorDef { pub idname: &'static str, pub name: &'static str,
                         pub description: &'static str, pub flag: u32 }
pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef { idname: "UV_OT_copy", name: "Copy UVs",
                  description: "Copy selected UV vertices",
                  flag: OPTYPE_REGISTER | OPTYPE_UNDO },
    OperatorDef { idname: "UV_OT_paste", name: "Paste UVs",
                  description: "Paste selected UV vertices",
                  flag: OPTYPE_REGISTER | OPTYPE_UNDO },
];
/// One UV island: unique UVs plus faces as cycles of unique indices.
#[derive(Clone, Debug)]
pub struct UvIsland {
    pub uvs: Vec<[f32; 2]>,
    pub faces: Vec<Vec<usize>>,
}
impl UvIsland {
    pub fn adjacency(&self) -> Vec<Vec<bool>> {
        let n = self.uvs.len();
        let mut adj = vec![vec![false; n]; n];
        for face in &self.faces {
            for i in 0..face.len() {
                let (a, b) = (face[i], face[(i + 1) % face.len()]);
                if a < n && b < n && a != b { adj[a][b] = true; adj[b][a] = true; }
            }
        }
        adj
    }
}
#[derive(Clone, Debug, Default)]
pub struct UvClipboardBuffer {
    pub graphs: Vec<Vec<Vec<bool>>>,
    pub offsets: Vec<usize>,
    pub uvs: Vec<[f32; 2]>,
}
impl UvClipboardBuffer {
    pub fn append(&mut self, islands: &[UvIsland]) {
        for island in islands {
            self.offsets.push(self.uvs.len());
            self.graphs.push(island.adjacency());
            self.uvs.extend(island.uvs.iter().copied());
        }
    }
    pub fn free(&mut self) { *self = Self::default(); }
    /// Find a source island isomorphic to `dest`; returns labels mapping
    /// dest unique index -> index into the clipboard uv list.
    pub fn find_isomorphism(&self, dest: &UvIsland) -> Option<Vec<usize>> {
        let dest_adj = dest.adjacency();
        for (src_idx, src_adj) in self.graphs.iter().enumerate() {
            if src_adj.len() != dest_adj.len() { continue; }
            if let Some(mapping) = isomorphism(src_adj, &dest_adj) {
                // mapping: source -> dest; invert to dest -> clipboard uv.
                let mut label = vec![0usize; dest_adj.len()];
                for (s, d) in mapping.iter().enumerate() {
                    label[*d] = self.offsets[src_idx] + s;
                }
                return Some(label);
            }
        }
        None
    }
    pub fn write_uvs(&self, dest: &mut UvIsland, label: &[usize]) {
        for (i, uv) in dest.uvs.iter_mut().enumerate() {
            if let Some(src) = label.get(i).and_then(|k| self.uvs.get(*k)) {
                *uv = *src;
            }
        }
    }
}
fn isomorphism(src: &[Vec<bool>], dest: &[Vec<bool>]) -> Option<Vec<usize>> {
    let n = src.len();
    let degree = |adj: &[Vec<bool>], i: usize| adj[i].iter().filter(|x| **x).count();
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by_key(|i| std::cmp::Reverse(degree(src, *i)));
    let mut mapping = vec![usize::MAX; n];
    let mut used = vec![false; n];
    fn go(pos: usize, order: &[usize], src: &[Vec<bool>], dest: &[Vec<bool>],
          mapping: &mut [usize], used: &mut [bool],
          degree: &dyn Fn(&[Vec<bool>], usize) -> usize) -> bool {
        if pos == order.len() { return true; }
        let s = order[pos];
        for d in 0..dest.len() {
            if used[d] || degree(src, s) != degree(dest, d) { continue; }
            let ok = (0..src.len()).all(|other| {
                mapping[other] == usize::MAX
                    || src[s][other] == dest[d][mapping[other]]
            });
            if !ok { continue; }
            mapping[s] = d; used[d] = true;
            if go(pos + 1, order, src, dest, mapping, used, degree) { return true; }
            mapping[s] = usize::MAX; used[d] = false;
        }
        false
    }
    if go(0, &order, src, dest, &mut mapping, &mut used, &degree) {
        Some(mapping)
    } else { None }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperatorStatus { Finished, Cancelled }
pub fn uv_copy_exec(clipboard: &mut Option<UvClipboardBuffer>,
                    objects: &[Vec<UvIsland>]) -> OperatorStatus {
    let mut buffer = UvClipboardBuffer::default();
    for islands in objects { buffer.append(islands); }
    *clipboard = Some(buffer);
    OperatorStatus::Finished
}
pub struct PasteReport { pub status: OperatorStatus, pub changed_islands: usize,
                         pub total_islands: usize }
pub fn uv_paste_exec(clipboard: &Option<UvClipboardBuffer>,
                     objects: &mut [Vec<UvIsland>]) -> PasteReport {
    let buffer = match clipboard {
        Some(b) => b,
        None => return PasteReport { status: OperatorStatus::Finished,
                                     changed_islands: 0, total_islands: 0 },
    };
    let mut changed = 0; let mut total = 0;
    for islands in objects.iter_mut() {
        for island in islands.iter_mut() {
            total += 1;
            if let Some(label) = buffer.find_isomorphism(island) {
                buffer.write_uvs(island, &label);
                changed += 1;
            }
        }
    }
    PasteReport {
        status: if changed > 0 { OperatorStatus::Finished } else { OperatorStatus::Cancelled },
        changed_islands: changed, total_islands: total,
    }
}
pub fn uv_clipboard_free(clipboard: &mut Option<UvClipboardBuffer>) {
    if let Some(mut b) = clipboard.take() { b.free(); }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn quad(uvs: Vec<[f32; 2]>) -> UvIsland {
        UvIsland { uvs, faces: vec![vec![0, 1, 2, 3]] }
    }
    #[test] fn copy_paste_roundtrip() {
        let src = quad(vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]);
        let mut clip = None;
        assert_eq!(uv_copy_exec(&mut clip, &[vec![src]]), OperatorStatus::Finished);
        // Same topology, scrambled starting corner, junk UVs.
        let mut dest = vec![vec![UvIsland {
            uvs: vec![[9.0, 9.0]; 4], faces: vec![vec![1, 2, 3, 0]] }]];
        let report = uv_paste_exec(&clip, &mut dest);
        assert_eq!(report.status, OperatorStatus::Finished);
        assert_eq!(report.changed_islands, 1);
        let mut got: Vec<[f32; 2]> = dest[0][0].uvs.clone();
        got.sort_by(|a, b| a.partial_cmp(b).unwrap());
        assert_eq!(got, vec![[0.0, 0.0], [0.0, 1.0], [1.0, 0.0], [1.0, 1.0]]);
        uv_clipboard_free(&mut clip);
        assert!(clip.is_none());
    }
    #[test] fn no_match_cancels() {
        let mut clip = None;
        uv_copy_exec(&mut clip, &[vec![quad(vec![[0.0; 2]; 4])]]);
        let mut dest = vec![vec![UvIsland {
            uvs: vec![[0.0; 2]; 3], faces: vec![vec![0, 1, 2]] }]];
        assert_eq!(uv_paste_exec(&clip, &mut dest).status, OperatorStatus::Cancelled);
        assert_eq!(OPERATORS[0].idname, "UV_OT_copy");
    }
}
