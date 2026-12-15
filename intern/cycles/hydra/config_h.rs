//! Rust port of `intern/cycles/hydra/config.h`: namespace names and the
//! forward-declared Hydra/Cycles types every other hydra file refers to.
//! Self-contained: the declared classes are represented by name descriptors.
pub const ORIGINAL_PATH: &str = "intern/cycles/hydra/config.h";
pub const ORIGINAL_LINES: u32 = 46;
pub const STATUS: &str = "written";

/// C++ namespace holding the Cycles core (`CCL_NS` in the original).
pub const CCL_NS: &str = "ccl";
/// C++ namespace holding the Hydra delegate types (`HD_CYCLES_NS`).
pub const HD_CYCLES_NS: &str = "HdCycles";

/// Which side of the bridge a forward-declared type lives on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Namespace { HdCycles, Ccl }

/// One forward declaration from the header.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ForwardDecl { pub namespace: Namespace, pub name: &'static str }
impl ForwardDecl {
    pub const fn qualified(&self) -> &'static str {
        // Const match keeps the qualified spelling available at compile time.
        match (self.namespace, self.name) {
            (Namespace::HdCycles, "HdCyclesCamera") => "HdCycles::HdCyclesCamera",
            (Namespace::HdCycles, "HdCyclesDelegate") => "HdCycles::HdCyclesDelegate",
            (Namespace::HdCycles, "HdCyclesSession") => "HdCycles::HdCyclesSession",
            (Namespace::HdCycles, "HdCyclesRenderBuffer") => "HdCycles::HdCyclesRenderBuffer",
            (Namespace::Ccl, "AttributeSet") => "ccl::AttributeSet",
            (Namespace::Ccl, "BufferParams") => "ccl::BufferParams",
            (Namespace::Ccl, "Camera") => "ccl::Camera",
            (Namespace::Ccl, "Geometry") => "ccl::Geometry",
            (Namespace::Ccl, "Hair") => "ccl::Hair",
            (Namespace::Ccl, "Light") => "ccl::Light",
            (Namespace::Ccl, "Mesh") => "ccl::Mesh",
            (Namespace::Ccl, "Object") => "ccl::Object",
            (Namespace::Ccl, "ParticleSystem") => "ccl::ParticleSystem",
            (Namespace::Ccl, "Pass") => "ccl::Pass",
            (Namespace::Ccl, "PointCloud") => "ccl::PointCloud",
            (Namespace::Ccl, "Scene") => "ccl::Scene",
            (Namespace::Ccl, "Session") => "ccl::Session",
            (Namespace::Ccl, "SessionParams") => "ccl::SessionParams",
            (Namespace::Ccl, "Shader") => "ccl::Shader",
            (Namespace::Ccl, "ShaderGraph") => "ccl::ShaderGraph",
            (Namespace::Ccl, "ShaderNode") => "ccl::ShaderNode",
            (Namespace::Ccl, "Volume") => "ccl::Volume",
            _ => "",
        }
    }
}

const fn hd(name: &'static str) -> ForwardDecl { ForwardDecl { namespace: Namespace::HdCycles, name } }
const fn ccl(name: &'static str) -> ForwardDecl { ForwardDecl { namespace: Namespace::Ccl, name } }

/// Hydra-side classes declared in the header, in declaration order.
pub const HD_DECLS: &[ForwardDecl] = &[
    hd("HdCyclesCamera"), hd("HdCyclesDelegate"), hd("HdCyclesSession"), hd("HdCyclesRenderBuffer"),
];
/// Cycles-core classes declared in the header, in declaration order.
pub const CCL_DECLS: &[ForwardDecl] = &[
    ccl("AttributeSet"), ccl("BufferParams"), ccl("Camera"), ccl("Geometry"), ccl("Hair"),
    ccl("Light"), ccl("Mesh"), ccl("Object"), ccl("ParticleSystem"), ccl("Pass"),
    ccl("PointCloud"), ccl("Scene"), ccl("Session"), ccl("SessionParams"), ccl("Shader"),
    ccl("ShaderGraph"), ccl("ShaderNode"), ccl("Volume"),
];

/// Look a declaration up by bare or qualified name.
pub fn find_decl(name: &str) -> Option<ForwardDecl> {
    HD_DECLS.iter().chain(CCL_DECLS.iter()).copied()
        .find(|d| d.name == name || d.qualified() == name)
}
/// Namespace prefix for a side of the bridge.
pub fn namespace_name(ns: Namespace) -> &'static str {
    match ns { Namespace::HdCycles => HD_CYCLES_NS, Namespace::Ccl => CCL_NS }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn decls_cover_both_namespaces() {
        assert_eq!(HD_DECLS.len(), 4);
        assert_eq!(CCL_DECLS.len(), 18);
        assert_eq!(find_decl("ccl::Mesh").unwrap().namespace, Namespace::Ccl);
        assert_eq!(find_decl("HdCyclesSession").unwrap().qualified(), "HdCycles::HdCyclesSession");
        assert!(find_decl("Nope").is_none());
        assert!(HD_DECLS.iter().chain(CCL_DECLS.iter()).all(|d| !d.qualified().is_empty()));
    }
}
