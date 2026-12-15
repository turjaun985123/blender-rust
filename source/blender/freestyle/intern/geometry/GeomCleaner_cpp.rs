//! GeomCleaner.cpp: sort/compress/clean indexed vertex arrays (indices x3).
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/geometry/GeomCleaner.cpp";
pub const ORIGINAL_LINES: u32 = 243;
pub const STATUS: &str = "written";
pub const HASH_MUL: u64 = 950706376;
pub const HASH_MOD: u64 = 2147483647;
/// GeomCleanerHasher over Vec3r (defined but unused upstream; map is used).
pub fn geom_cleaner_hash(p: [f64; 3]) -> u64 {
    let mut res = ((p[0] * HASH_MUL as f64) as u64) % HASH_MOD;
    res = (res + (p[1] * HASH_MUL as f64) as u64) % HASH_MOD;
    (res + (p[2] * HASH_MUL as f64) as u64) % HASH_MOD }
fn verts(flat: &[f32]) -> Vec<[f32; 3]> {
    flat.chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect() }
fn flatten(v: &[[f32; 3]]) -> Vec<f32> { v.iter().flat_map(|p| p.iter().copied()).collect() }
fn remap(indices: &[u32], map: &[u32]) -> Vec<u32> {
    indices.iter().map(|i| 3 * map[(i / 3) as usize]).collect() }
fn cmp3(a: &[f32; 3], b: &[f32; 3]) -> std::cmp::Ordering {
    for i in 0..3 { match a[i].partial_cmp(&b[i]) {
        Some(std::cmp::Ordering::Equal) | None => continue, Some(o) => return o } }
    std::cmp::Ordering::Equal }
pub fn sort_indexed_vertex_array(v: &[f32], idx: &[u32]) -> (Vec<f32>, Vec<u32>) {
    let mut iv: Vec<([f32; 3], u32)> = verts(v).into_iter().enumerate()
        .map(|(i, p)| (p, i as u32)).collect();
    iv.sort_by(|a, b| cmp3(&a.0, &b.0));
    let mut map = vec![0u32; iv.len()];
    let sorted: Vec<[f32; 3]> = iv.iter().enumerate().map(|(new, (p, old))| {
        map[*old as usize] = new as u32; *p }).collect();
    (flatten(&sorted), remap(idx, &map)) }
pub fn compress_indexed_vertex_array(v: &[f32], idx: &[u32]) -> (Vec<f32>, Vec<u32>) {
    let vs = verts(v); if vs.is_empty() { return (Vec::new(), remap(idx, &[])); }
    let mut compressed = vec![vs[0]]; let mut map = vec![0u32; vs.len()];
    for i in 1..vs.len() {
        if vs[i] != vs[i - 1] { compressed.push(vs[i]); }
        map[i] = (compressed.len() - 1) as u32; }
    (flatten(&compressed), remap(idx, &map)) }
pub fn sort_and_compress_indexed_vertex_array(v: &[f32], idx: &[u32]) -> (Vec<f32>, Vec<u32>) {
    let (sv, si) = sort_indexed_vertex_array(v, idx);
    compress_indexed_vertex_array(&sv, &si) }
pub fn clean_indexed_vertex_array(v: &[f32], idx: &[u32]) -> (Vec<f32>, Vec<u32>) {
    let mut new_verts: Vec<[f32; 3]> = Vec::new();
    let mut map: Vec<u32> = Vec::new();
    for p in verts(v) {
        match new_verts.iter().position(|q| *q == p) {
            Some(pos) => map.push(pos as u32),
            None => { map.push(new_verts.len() as u32); new_verts.push(p); } } }
    (flatten(&new_verts), remap(idx, &map)) }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn logic() {
        let v = [1.0,0.0,0.0, 0.0,0.0,0.0, 1.0,0.0,0.0];
        let idx = [0, 3, 6];
        let (sv, si) = sort_indexed_vertex_array(&v, &idx);
        assert_eq!(sv, vec![0.0,0.0,0.0, 1.0,0.0,0.0, 1.0,0.0,0.0]);
        assert_eq!(si, vec![3, 0, 6]);
        let (cv, ci) = sort_and_compress_indexed_vertex_array(&v, &idx);
        assert_eq!(cv.len(), 6); assert_eq!(ci, vec![3, 0, 3]);
        let (kv, ki) = clean_indexed_vertex_array(&v, &idx);
        assert_eq!(kv, vec![1.0,0.0,0.0, 0.0,0.0,0.0]); assert_eq!(ki, vec![0, 3, 0]);
        assert_eq!(geom_cleaner_hash([0.0; 3]), 0); } }
