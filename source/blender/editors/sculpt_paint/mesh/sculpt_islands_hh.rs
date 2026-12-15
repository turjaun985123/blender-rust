//! Vertex island cache declarations (header).
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/sculpt_islands.hh";
pub const ORIGINAL_LINES: u32 = 29;
pub const STATUS: &str = "written";
/// Stand-in for the sculpt session's island-key cache.
#[derive(Clone, Debug, Default)]
pub struct IslandCache {
    pub keys: Vec<i32>,
    pub valid: bool,
}
/// Ensure keys exist and are valid, recomputing connected components over
/// `neighbors` when invalidated (adding/hiding geometry invalidates).
pub fn ensure_cache(cache: &mut IslandCache, neighbors: &[Vec<usize>], hidden: &[bool]) {
    if cache.valid && cache.keys.len() == neighbors.len() { return; }
    cache.keys = vec![-1; neighbors.len()];
    let mut next = 0i32;
    for start in 0..neighbors.len() {
        if cache.keys[start] >= 0 || hidden.get(start).copied().unwrap_or(false) { continue; }
        let mut stack = vec![start];
        cache.keys[start] = next;
        while let Some(v) = stack.pop() {
            for &n in &neighbors[v] {
                if n < neighbors.len() && cache.keys[n] < 0
                    && !hidden.get(n).copied().unwrap_or(false) {
                    cache.keys[n] = next;
                    stack.push(n);
                }
            }
        }
        next += 1;
    }
    cache.valid = true;
}
pub fn invalidate(cache: &mut IslandCache) { cache.valid = false; }
pub fn vert_id_get(cache: &IslandCache, vert: usize) -> i32 {
    cache.keys.get(vert).copied().unwrap_or(-1)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn components_and_invalidate() {
        let nb = vec![vec![1], vec![0], vec![]];
        let mut c = IslandCache::default();
        ensure_cache(&mut c, &nb, &[false; 3]);
        assert_eq!(vert_id_get(&c, 0), vert_id_get(&c, 1));
        assert_ne!(vert_id_get(&c, 0), vert_id_get(&c, 2));
        invalidate(&mut c);
        assert!(!c.valid);
        assert_eq!(vert_id_get(&c, 99), -1);
    }
}
