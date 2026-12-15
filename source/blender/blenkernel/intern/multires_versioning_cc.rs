// Versioning: convert old "simple" subdivision multires data to
// Catmull-Clark tangent displacement when loading old files.
//
// The trick upstream: build a subdiv surface whose every edge/vertex is
// infinitely sharp, which makes Catmull-Clark evaluation reproduce the
// old simple-subdivision limit surface. Object-space grid positions are
// read against that surface, then re-expressed as tangent displacement
// against the real (smooth) Catmull-Clark surface.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/multires_versioning.cc";
pub const ORIGINAL_LINES: usize = 97;
pub const STATUS: &str = "written-partial: OpenSubdiv converter/evaluator creation is caller-supplied; sharpness emulation setup, empty-mesh guard and the two-pass store/re-express sequence are implemented";

/// Sharpness value that makes an edge/vertex infinitely sharp in
/// OpenSubdiv terms.
pub const SHARPNESS_INFINITE: f32 = 10.0;

/// Edge/vertex sharpness arrays that emulate simple subdivision.
#[derive(Clone, Debug, PartialEq)]
pub struct SimpleEmulationSharpness {
    pub edge_sharpness: Vec<f32>,
    pub vert_sharpness: Vec<f32>,
}
pub fn sharpness_for_simple_emulation(edges_num: usize, verts_num: usize) -> SimpleEmulationSharpness {
    SimpleEmulationSharpness {
        edge_sharpness: vec![SHARPNESS_INFINITE; edges_num],
        vert_sharpness: vec![SHARPNESS_INFINITE; verts_num],
    }
}

/// Stages of the conversion, supplied by the caller (subdiv creation and
/// reshape-context work live in their own conversions). Each returns
/// false to abort, mirroring upstream early-outs.
pub struct VersioningStages<'a> {
    /// Build the infinitely-sharp subdiv; false = creation/eval failed.
    pub create_simple_subdiv: &'a mut dyn FnMut(&SimpleEmulationSharpness) -> bool,
    /// Store original grids + assign final coords from mdisps against the
    /// simple surface; false = reshape context creation failed.
    pub store_object_space_grids: &'a mut dyn FnMut() -> bool,
    pub free_simple_subdiv: &'a mut dyn FnMut(),
    /// Re-express stored grids as tangent displacement against the
    /// Catmull-Clark surface; false = context creation failed.
    pub convert_to_tangent_displacement: &'a mut dyn FnMut() -> bool,
}

/// Run the simple -> Catmull-Clark conversion. No-op (returns false)
/// for a mesh with no corners, or when built without OpenSubdiv
/// (`with_opensubdiv == false`).
pub fn do_versions_simple_to_catmull_clark(
    corners_num: usize,
    edges_num: usize,
    verts_num: usize,
    with_opensubdiv: bool,
    stages: &mut VersioningStages<'_>,
) -> bool {
    if !with_opensubdiv || corners_num == 0 {
        return false;
    }
    let sharpness = sharpness_for_simple_emulation(edges_num, verts_num);
    if !(stages.create_simple_subdiv)(&sharpness) {
        return false;
    }
    let stored = (stages.store_object_space_grids)();
    (stages.free_simple_subdiv)();
    if !stored {
        return false;
    }
    (stages.convert_to_tangent_displacement)()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sequence_and_guards() {
        // RefCell: all four stage closures are alive at once in `stages`,
        // so they cannot each hold a `&mut` capture of the log.
        let log: std::cell::RefCell<Vec<&str>> = std::cell::RefCell::new(Vec::new());
        let mut stages = VersioningStages {
            create_simple_subdiv: &mut |s: &SimpleEmulationSharpness| {
                assert!(s.edge_sharpness.iter().all(|&v| v == SHARPNESS_INFINITE));
                log.borrow_mut().push("create");
                true
            },
            store_object_space_grids: &mut || {
                log.borrow_mut().push("store");
                true
            },
            free_simple_subdiv: &mut || log.borrow_mut().push("free"),
            convert_to_tangent_displacement: &mut || {
                log.borrow_mut().push("convert");
                true
            },
        };
        assert!(do_versions_simple_to_catmull_clark(4, 4, 4, true, &mut stages));
        assert_eq!(*log.borrow(), ["create", "store", "free", "convert"]);
        assert!(!do_versions_simple_to_catmull_clark(0, 0, 0, true, &mut stages));
        assert!(!do_versions_simple_to_catmull_clark(4, 4, 4, false, &mut stages));
    }
}
