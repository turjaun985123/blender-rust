//! Tag filter matching declaration.
//!
//! Self-contained Rust model over stand-in geometry/value types: socket and
//! property tables plus execution logic not needing real BKE/DNA/depsgraph/UI.
//! No upstream code is copied.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/include/NOD_geo_tag_filter.hh";
pub const ORIGINAL_LINES: u32 = 14;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SocketType { Float, Int, Bool, Vector, Color, Geometry, String, Object,
    Collection, Material, Image, Rotation, Matrix, Bundle, Closure, List, Grid, Menu, Dynamic }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction { Input, Output }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SocketDef { pub direction: Direction, pub socket_type: SocketType, pub name: &'static str }
pub type Vec3 = [f32; 3];
pub fn v_add(a: Vec3, b: Vec3) -> Vec3 { [a[0]+b[0], a[1]+b[1], a[2]+b[2]] }
pub fn v_sub(a: Vec3, b: Vec3) -> Vec3 { [a[0]-b[0], a[1]-b[1], a[2]-b[2]] }
pub fn v_scale(a: Vec3, s: f32) -> Vec3 { [a[0]*s, a[1]*s, a[2]*s] }
pub fn v_dot(a: Vec3, b: Vec3) -> f32 { a[0]*b[0]+a[1]*b[1]+a[2]*b[2] }
pub fn v_cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]] }
pub fn v_len(a: Vec3) -> f32 { v_dot(a, a).sqrt() }
pub fn v_norm(a: Vec3) -> Vec3 { let l=v_len(a); if l>1e-8 { v_scale(a,1.0/l) } else { [0.0;3] } }
pub fn socket_named(name: &str, direction: Direction) -> Option<&'static SocketDef> {
    SOCKETS.iter().find(|s| s.name==name && s.direction==direction) }

pub const SOCKETS: &[SocketDef] = &[
];


use std::collections::HashSet;
/// A tag filter matches when it is empty (no filtering), exactly equals a
/// tag, or is a `*`-suffixed prefix pattern matching some tag. A leading
/// `!` negates the rest of the pattern.
pub fn tag_filter_matches(tag_filter: &str, tags: &HashSet<String>) -> bool {
    let filter=tag_filter.trim();
    if filter.is_empty() { return true; }
    if let Some(rest)=filter.strip_prefix('!') { return !tag_filter_matches(rest,tags); }
    if let Some(prefix)=filter.strip_suffix('*') {
        return tags.iter().any(|t| t.starts_with(prefix)); }
    tags.contains(filter)
}
/// Comma-separated filters are OR-ed; empty list matches everything.
pub fn any_tag_filter_matches(filters:&[&str], tags:&HashSet<String>)->bool{
    filters.is_empty() || filters.iter().any(|f| tag_filter_matches(f,tags)) }


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_path_is_recorded() {
        assert!(ORIGINAL_PATH.starts_with("source/blender/nodes/geometry/"));
        assert!(ORIGINAL_LINES > 0);
    }

    #[test] fn filters(){ let tags:HashSet<String>=["hero","villain"].iter().map(|s|s.to_string()).collect();
        assert!(tag_filter_matches("",&tags)); assert!(tag_filter_matches("hero",&tags));
        assert!(tag_filter_matches("vil*",&tags)); assert!(!tag_filter_matches("sidekick",&tags));
        assert!(tag_filter_matches("!sidekick",&tags)); }
}
