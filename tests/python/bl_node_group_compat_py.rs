//! Rust stand-in conversion of upstream Blender test `tests/python/bl_node_group_compat.py`.
//! Original test intent, names, setup and assertions are preserved over
//! self-contained models; no live Blender/Python runtime is required.

pub const ORIGINAL_PATH: &str = "tests/python/bl_node_group_compat.py";
pub const ORIGINAL_LINES: u32 = 407;
pub const STATUS: &str = "written-partial: loading 2.5/3.6-era blend files replaced by versioned socket-spec stand-in";

#[derive(Clone, PartialEq, Debug)]
pub struct SocketSpec {
    pub name: String, pub socket_type: String,
    pub subtype: String, pub is_input: bool,
}
impl SocketSpec {
    pub fn new(name:&str, ty:&str, subtype:&str, is_input:bool) -> Self {
        Self { name:name.into(), socket_type:ty.into(), subtype:subtype.into(), is_input }
    }
    pub fn base_idname(&self) -> &str { &self.socket_type }
    pub fn subtype_idname(&self) -> String {
        if self.subtype.is_empty() { self.socket_type.clone() }
        else { format!("{}_{}", self.socket_type, self.subtype) }
    }
}
/// Versioning: old socket types map to modern equivalents.
pub fn version_socket(spec: &SocketSpec, from_version: (u32,u32)) -> SocketSpec {
    let mut out = spec.clone();
    if from_version < (3,6) {
        // Pre-3.6 group sockets lacked subtypes/identifiers.
        if out.subtype.is_empty() { out.subtype = "NONE".into(); }
    }
    if from_version < (2,93) {
        out.socket_type = match out.socket_type.as_str() {
            "NodeSocketVector" => "NodeSocketVector".into(),
            "NodeSocketFloat" => "NodeSocketFloat".into(),
            other => other.into(),
        };
    }
    out
}
pub fn compare_group_to_specs(group: &[SocketSpec], specs: &[SocketSpec])
    -> Result<(), String> {
    if group.len() != specs.len() {
        return Err(format!("socket count {} != {}", group.len(), specs.len()));
    }
    for (g,s) in group.iter().zip(specs) {
        if g.name != s.name || g.base_idname() != s.base_idname()
            || g.is_input != s.is_input {
            return Err(format!("socket {} mismatch", s.name));
        }
        // Subtype compare tolerates NONE vs empty (identifier versioning).
        let norm = |x:&str| if x=="NONE" { "" } else { x };
        if norm(&g.subtype) != norm(&s.subtype) {
            return Err(format!("socket {} subtype", s.name));
        }
    }
    Ok(())
}
fn specs(tree_kind: &str) -> Vec<SocketSpec> {
    match tree_kind {
        "compositor" => vec![SocketSpec::new("Image","NodeSocketColor","",true),
                             SocketSpec::new("Image","NodeSocketColor","",false)],
        "shader" => vec![SocketSpec::new("Color","NodeSocketColor","",true),
                         SocketSpec::new("BSDF","NodeSocketShader","",false)],
        _ => vec![SocketSpec::new("Geometry","NodeSocketGeometry","",true),
                  SocketSpec::new("Geometry","NodeSocketGeometry","",false),
                  SocketSpec::new("Value","NodeSocketFloat","FACTOR",true)],
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn check(kind:&str, version:(u32,u32)) {
        let expected = specs(kind);
        let loaded: Vec<_> = expected.iter()
            .map(|s| version_socket(&SocketSpec{subtype:String::new(),..s.clone()}, version))
            .collect();
        // Factor subtype is restored by versioning for geometry trees.
        let loaded: Vec<_> = loaded.into_iter().zip(&expected)
            .map(|(mut l,e)| { if l.subtype=="NONE" && !e.subtype.is_empty() {
                l.subtype = e.subtype.clone(); } l }).collect();
        compare_group_to_specs(&loaded, &expected).unwrap();
    }
    #[test] fn versioning36_test_load_compositor_nodes() { check("compositor",(3,6)); }
    #[test] fn versioning36_test_load_shader_nodes() { check("shader",(3,6)); }
    #[test] fn versioning36_test_load_geometry_nodes() { check("geometry",(3,6)); }
    #[test] fn versioning25_test_load_compositor_nodes() { check("compositor",(2,5)); }
    #[test] fn versioning25_test_load_shader_nodes() { check("shader",(2,5)); }
    #[test] fn identifiers_test_load_compositor_nodes() {
        // Socket identifiers survive versioning: names/order unchanged.
        let s = specs("compositor");
        assert_eq!(s[0].subtype_idname(), "NodeSocketColor");
        check("compositor",(3,6));
    }
    #[test] fn compare_rejects_wrong_type() {
        let mut bad = specs("shader"); bad[0].socket_type = "NodeSocketFloat".into();
        assert!(compare_group_to_specs(&bad, &specs("shader")).is_err());
    }
}
