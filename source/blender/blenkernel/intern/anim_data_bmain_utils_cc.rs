//! Rust port of upstream Blender file
//! `source/blender/blenkernel/intern/anim_data_bmain_utils.cc`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified).
//! One function: walk every ID list in `Main` that can carry `AnimData`, in
//! upstream order, invoking a callback for each ID that actually has some.
//! Textures, lights, materials, worlds and scenes additionally report the
//! animation data of their embedded node tree, *before* their own. The DNA
//! `Main`/`ID`/`AnimData` types are modelled locally so the traversal order
//! and the embedded-tree rule are the real behaviour under test.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/anim_data_bmain_utils.cc";
pub const ORIGINAL_LINES: u32 = 137;
pub const STATUS: &str = "written";

/// Opaque stand-in for `AnimData`; only its presence matters here.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AnimData {
    pub action_name: Option<String>,
    pub driver_count: usize,
    pub nla_track_count: usize,
}

/// One ID datablock. `nodetree` is the embedded tree some types carry
/// (scene/material/texture/light/world); it is itself an ID with optional
/// animation data.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Id {
    pub name: String,
    pub adt: Option<AnimData>,
    pub nodetree: Option<Box<Id>>,
}

impl Id {
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into(), adt: None, nodetree: None }
    }

    pub fn with_animdata(mut self) -> Self {
        self.adt = Some(AnimData::default());
        self
    }

    pub fn with_nodetree(mut self, nodetree: Id) -> Self {
        self.nodetree = Some(Box::new(nodetree));
        self
    }
}

/// The ID lists of `Main`, in the order `BKE_animdata_main_cb` visits them.
/// Field order in this struct *is* the traversal order.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Main {
    pub nodetrees: Vec<Id>,
    pub textures: Vec<Id>,
    pub lights: Vec<Id>,
    pub materials: Vec<Id>,
    pub cameras: Vec<Id>,
    pub shapekeys: Vec<Id>,
    pub metaballs: Vec<Id>,
    pub curves: Vec<Id>,
    pub armatures: Vec<Id>,
    pub lattices: Vec<Id>,
    pub meshes: Vec<Id>,
    pub particles: Vec<Id>,
    pub speakers: Vec<Id>,
    pub movieclips: Vec<Id>,
    pub objects: Vec<Id>,
    pub masks: Vec<Id>,
    pub worlds: Vec<Id>,
    pub scenes: Vec<Id>,
    pub linestyles: Vec<Id>,
    pub gpencils: Vec<Id>,
    pub grease_pencils: Vec<Id>,
    pub palettes: Vec<Id>,
    pub cachefiles: Vec<Id>,
    pub hair_curves: Vec<Id>,
    pub pointclouds: Vec<Id>,
    pub volumes: Vec<Id>,
}

/// Whether a category reports embedded node-tree animation data first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CategoryKind {
    Plain,
    EmbeddedNodetree,
}

impl Main {
    /// `(list, kind)` pairs in upstream visitation order. The embedded-tree
    /// categories are exactly textures, lights, materials, worlds, scenes.
    fn categories(&self) -> [(&[Id], CategoryKind); 26] {
        use CategoryKind::{EmbeddedNodetree as Embedded, Plain};
        [
            (&self.nodetrees, Plain),
            (&self.textures, Embedded),
            (&self.lights, Embedded),
            (&self.materials, Embedded),
            (&self.cameras, Plain),
            (&self.shapekeys, Plain),
            (&self.metaballs, Plain),
            (&self.curves, Plain),
            (&self.armatures, Plain),
            (&self.lattices, Plain),
            (&self.meshes, Plain),
            (&self.particles, Plain),
            (&self.speakers, Plain),
            (&self.movieclips, Plain),
            (&self.objects, Plain),
            (&self.masks, Plain),
            (&self.worlds, Embedded),
            (&self.scenes, Embedded),
            (&self.linestyles, Plain),
            (&self.gpencils, Plain),
            (&self.grease_pencils, Plain),
            (&self.palettes, Plain),
            (&self.cachefiles, Plain),
            (&self.hair_curves, Plain),
            (&self.pointclouds, Plain),
            (&self.volumes, Plain),
        ]
    }

    fn categories_mut(&mut self) -> [(&mut [Id], CategoryKind); 26] {
        use CategoryKind::{EmbeddedNodetree as Embedded, Plain};
        [
            (&mut self.nodetrees, Plain),
            (&mut self.textures, Embedded),
            (&mut self.lights, Embedded),
            (&mut self.materials, Embedded),
            (&mut self.cameras, Plain),
            (&mut self.shapekeys, Plain),
            (&mut self.metaballs, Plain),
            (&mut self.curves, Plain),
            (&mut self.armatures, Plain),
            (&mut self.lattices, Plain),
            (&mut self.meshes, Plain),
            (&mut self.particles, Plain),
            (&mut self.speakers, Plain),
            (&mut self.movieclips, Plain),
            (&mut self.objects, Plain),
            (&mut self.masks, Plain),
            (&mut self.worlds, Embedded),
            (&mut self.scenes, Embedded),
            (&mut self.linestyles, Plain),
            (&mut self.gpencils, Plain),
            (&mut self.grease_pencils, Plain),
            (&mut self.palettes, Plain),
            (&mut self.cachefiles, Plain),
            (&mut self.hair_curves, Plain),
            (&mut self.pointclouds, Plain),
            (&mut self.volumes, Plain),
        ]
    }
}

/// `BKE_animdata_main_cb`: call `func` for every `(ID, AnimData)` pair in the
/// database. IDs without animation data are skipped; for the embedded-tree
/// categories the tree's pair is reported before the owner's.
pub fn animdata_main_cb<F: FnMut(&Id, &AnimData)>(bmain: &Main, mut func: F) {
    for (list, kind) in bmain.categories() {
        for id in list {
            if kind == CategoryKind::EmbeddedNodetree {
                if let Some(tree) = &id.nodetree {
                    if let Some(adt) = &tree.adt {
                        func(tree, adt);
                    }
                }
            }
            if let Some(adt) = &id.adt {
                func(id, adt);
            }
        }
    }
}

/// Mutable variant, for callbacks that edit the animation data in place
/// (upstream passes raw pointers, so this is the same capability).
pub fn animdata_main_cb_mut<F: FnMut(&str, &mut AnimData)>(bmain: &mut Main, mut func: F) {
    for (list, kind) in bmain.categories_mut() {
        for id in list.iter_mut() {
            if kind == CategoryKind::EmbeddedNodetree {
                if let Some(tree) = &mut id.nodetree {
                    if let Some(adt) = &mut tree.adt {
                        func(&tree.name.clone(), adt);
                    }
                }
            }
            if let Some(adt) = &mut id.adt {
                let name = id.name.clone();
                func(&name, adt);
            }
        }
    }
}

/// Names of every ID with animation data, in callback order. Convenience
/// wrapper used by the tests and handy for diagnostics.
pub fn animated_id_names(bmain: &Main) -> Vec<String> {
    let mut names = Vec::new();
    animdata_main_cb(bmain, |id, _adt| names.push(id.name.clone()));
    names
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn order_and_embedded_tree_first() {
        let mut bmain = Main::default();
        bmain.objects.push(Id::new("OBCube").with_animdata());
        bmain.objects.push(Id::new("OBPlain")); // No AnimData: skipped.
        bmain.materials.push(
            Id::new("MAMat")
                .with_animdata()
                .with_nodetree(Id::new("NTMatTree").with_animdata()),
        );
        bmain.nodetrees.push(Id::new("NTFree").with_animdata());
        bmain.scenes.push(Id::new("SCScene").with_nodetree(Id::new("NTSceneTree")));
        // Materials come before objects; the embedded tree before its owner;
        // a scene whose tree has no AnimData and which has none itself is
        // not reported at all.
        assert_eq!(animated_id_names(&bmain), ["NTFree", "NTMatTree", "MAMat", "OBCube"]);
    }

    #[test]
    fn mutable_callback_edits_in_place() {
        let mut bmain = Main::default();
        bmain.meshes.push(Id::new("MECube").with_animdata());
        animdata_main_cb_mut(&mut bmain, |_name, adt| adt.driver_count += 1);
        assert_eq!(bmain.meshes[0].adt.as_ref().map(|a| a.driver_count), Some(1));
    }
}
