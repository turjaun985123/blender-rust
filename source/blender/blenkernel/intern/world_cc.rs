//! World datablock lifecycle: defaults, copying, ID traversal,
//! blend-file read/write preparation, creation and evaluation.
//!
//! Node tree, preview image, GPU material and light-group membership
//! are owned local stand-ins; the flag handling and field semantics
//! (defaults verified in `DNA_world_types.h`) match upstream.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/world.cc";
pub const ORIGINAL_LINES: usize = 239;
pub const STATUS: &str = "written-partial: embedded shader node tree, preview image, GPU material cache, icon/preview registries, blend IO and depsgraph are local stand-ins; copy/localize/preview flag semantics preserved";

/// Copy flags used by this file (values follow the `LIB_ID_*` family
/// convention of distinct bits; only relative behaviour matters here).
pub const LIB_ID_CREATE_LOCAL: i32 = 1 << 0;
pub const LIB_ID_CREATE_NO_USER_REFCOUNT: i32 = 1 << 1;
pub const LIB_ID_CREATE_NO_ALLOCATE: i32 = 1 << 2;
pub const LIB_ID_COPY_NO_PREVIEW: i32 = 1 << 3;

#[derive(Debug, Clone, PartialEq)]
pub struct NodeTree {
    pub name: String,
    pub idname: String,
    /// Owner datablock name for embedded trees.
    pub owner: String,
    pub nodes: Vec<String>,
    pub localized: bool,
}

impl NodeTree {
    pub fn new_embedded(owner: &str) -> Self {
        Self {
            name: "World Nodetree".to_string(),
            idname: "ShaderNodeTree".to_string(),
            owner: owner.to_string(),
            nodes: Vec::new(),
            localized: false,
        }
    }
    fn localize(&self, owner: &str) -> Self {
        let mut copy = self.clone();
        copy.owner = owner.to_string();
        copy.localized = true;
        copy
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct PreviewImage {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LightgroupMembership {
    pub name: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct World {
    pub name: String,
    pub users: i32,
    pub tag: i32,
    /// Horizon colour; the working-space colour callback visits this.
    pub hor: [f32; 3],
    pub exposure: f32,
    pub mistype: i16,
    pub mist_start: f32,
    pub mist_distance: f32,
    pub mist_height: f32,
    pub ao_distance: f32,
    pub ao_energy: f32,
    /// Probe resolution exponent (1024 by default).
    pub probe_resolution: i32,
    pub sun_threshold: f32,
    pub sun_angle: f32,
    pub sun_shadow_maximum_resolution: f32,
    pub sun_shadow_jitter_overblur: f32,
    pub sun_shadow_filter_radius: f32,
    /// Deprecated forward-compatibility flag, set on blend write.
    pub use_nodes: bool,
    pub nodetree: Option<Box<NodeTree>>,
    pub preview: Option<Box<PreviewImage>>,
    pub lightgroup: Option<Box<LightgroupMembership>>,
    /// Runtime GPU material cache entries; never copied or saved.
    pub gpu_material: Vec<String>,
    pub last_update: u64,
}

impl World {
    /// Defaults from the DNA struct initialisers.
    pub fn new(name: impl Into<String>) -> Self {
        let name = name.into();
        let mut world = Self {
            name: name.clone(),
            users: 0,
            tag: 0,
            hor: [0.05; 3],
            exposure: 0.0,
            mistype: 0,
            mist_start: 5.0,
            mist_distance: 25.0,
            mist_height: 0.0,
            ao_distance: 10.0,
            ao_energy: 1.0,
            probe_resolution: 10,
            sun_threshold: 10.0,
            sun_angle: 0.526f32.to_radians(),
            sun_shadow_maximum_resolution: 0.001,
            sun_shadow_jitter_overblur: 0.0,
            sun_shadow_filter_radius: 1.0,
            use_nodes: false,
            nodetree: None,
            preview: None,
            lightgroup: None,
            gpu_material: Vec::new(),
            last_update: 0,
        };
        world.init_data();
        world
    }

    /// Every world owns an embedded shader tree from creation.
    pub fn init_data(&mut self) {
        self.nodetree = Some(Box::new(NodeTree::new_embedded(&self.name)));
    }

    /// Release owned sub-data; the world shell itself remains.
    pub fn free_data(&mut self) {
        self.nodetree = None;
        self.gpu_material.clear();
        self.preview = None;
        self.lightgroup = None;
    }

    /// Copy internal data into an already-initialised destination.
    /// User counts of sub-data are never touched here.
    pub fn copy_data(&self, dst: &mut World, flag: i32) {
        let is_localized = flag & LIB_ID_CREATE_LOCAL != 0;
        // Sub-data copy flags: no user refcount, always allocate.
        let _flag_subdata = flag | LIB_ID_CREATE_NO_USER_REFCOUNT;
        let _flag_embedded = _flag_subdata & !LIB_ID_CREATE_NO_ALLOCATE;
        dst.nodetree = self.nodetree.as_ref().map(|tree| {
            if is_localized {
                Box::new(tree.localize(&dst.name))
            } else {
                let mut copy = (**tree).clone();
                copy.owner = dst.name.clone();
                Box::new(copy)
            }
        });
        // Runtime GPU cache is never carried over.
        dst.gpu_material.clear();
        if flag & LIB_ID_COPY_NO_PREVIEW == 0 {
            dst.preview = self.preview.clone();
        } else {
            dst.preview = None;
        }
        dst.lightgroup = self.lightgroup.clone();
        dst.hor = self.hor;
        dst.exposure = self.exposure;
        dst.mistype = self.mistype;
        dst.mist_start = self.mist_start;
        dst.mist_distance = self.mist_distance;
        dst.mist_height = self.mist_height;
        dst.ao_distance = self.ao_distance;
        dst.ao_energy = self.ao_energy;
        dst.probe_resolution = self.probe_resolution;
        dst.sun_threshold = self.sun_threshold;
        dst.sun_angle = self.sun_angle;
        dst.sun_shadow_maximum_resolution = self.sun_shadow_maximum_resolution;
        dst.sun_shadow_jitter_overblur = self.sun_shadow_jitter_overblur;
        dst.sun_shadow_filter_radius = self.sun_shadow_filter_radius;
    }

    /// Visit embedded IDs.  The node tree is owned sub-data, reported
    /// as embedded rather than as a real linked ID.
    pub fn foreach_id<F: FnMut(&str, bool)>(&self, mut visit: F) {
        if let Some(tree) = &self.nodetree {
            visit(&tree.name, true);
        }
    }

    /// Visit the single working-space colour (horizon colour).
    pub fn foreach_working_space_color<F: FnMut(&mut [f32; 3])>(&mut self, mut visit: F) {
        visit(&mut self.hor);
    }

    /// Prepare for blend writing: drop runtime state so undo change
    /// detection is not fooled, and set the deprecated flag.  Returns
    /// the names of the blocks that would be written, in order.
    pub fn blend_write_prepare(&mut self) -> Vec<&'static str> {
        self.gpu_material.clear();
        self.last_update = 0;
        self.use_nodes = true;
        let mut blocks = vec!["world", "id"];
        if self.nodetree.is_some() {
            blocks.push("nodetree");
        }
        blocks.push("preview");
        if self.lightgroup.is_some() {
            blocks.push("lightgroup");
        }
        blocks
    }

    /// Restore runtime-facing fields after blend reading.
    pub fn blend_read_data(&mut self, preview: Option<PreviewImage>, lightgroup: Option<LightgroupMembership>) {
        self.preview = preview.map(Box::new);
        self.gpu_material.clear();
        self.lightgroup = lightgroup.map(Box::new);
    }

    /// Evaluation invalidates the GPU material and stamps the update.
    pub fn eval(&mut self, depsgraph_update_count: u64) {
        self.gpu_material.clear();
        self.last_update = depsgraph_update_count;
    }
}

/// ID-type registration data for worlds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IdTypeInfo {
    pub name: &'static str,
    pub name_plural: &'static str,
    pub append_is_reusable: bool,
}

pub const ID_TYPE_WORLD: IdTypeInfo = IdTypeInfo {
    name: "World",
    name_plural: "worlds",
    append_is_reusable: true,
};

/// Create a world in a main-like list and return its index.
pub fn world_add(worlds: &mut Vec<World>, name: &str) -> usize {
    worlds.push(World::new(name));
    worlds.len() - 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_and_embedded_tree() {
        let world = World::new("World");
        assert_eq!(world.hor, [0.05; 3]);
        assert_eq!(world.mist_start, 5.0);
        assert_eq!(world.probe_resolution, 10);
        let tree = world.nodetree.as_ref().expect("embedded tree");
        assert_eq!(tree.name, "World Nodetree");
        assert_eq!(tree.owner, "World");
    }

    #[test]
    fn copy_respects_preview_and_localize_flags() {
        let mut src = World::new("Src");
        src.preview = Some(Box::new(PreviewImage { width: 1, height: 1, pixels: vec![0] }));
        src.lightgroup = Some(Box::new(LightgroupMembership { name: "lg".to_string() }));
        src.gpu_material.push("cached".to_string());
        let mut dst = World::new("Dst");
        src.copy_data(&mut dst, 0);
        assert!(dst.preview.is_some());
        assert!(dst.lightgroup.is_some());
        assert!(dst.gpu_material.is_empty());
        assert!(!dst.nodetree.as_ref().expect("tree").localized);
        let mut dst2 = World::new("Dst2");
        src.copy_data(&mut dst2, LIB_ID_CREATE_LOCAL | LIB_ID_COPY_NO_PREVIEW);
        assert!(dst2.preview.is_none());
        assert!(dst2.nodetree.as_ref().expect("tree").localized);
    }

    #[test]
    fn foreach_and_blend_prepare_and_eval() {
        let mut world = World::new("World");
        let mut visited = Vec::new();
        world.foreach_id(|name, embedded| visited.push((name.to_string(), embedded)));
        assert_eq!(visited, vec![("World Nodetree".to_string(), true)]);
        world.foreach_working_space_color(|hor| hor[0] = 0.5);
        assert_eq!(world.hor[0], 0.5);
        world.gpu_material.push("cached".to_string());
        world.last_update = 42;
        let blocks = world.blend_write_prepare();
        assert_eq!(blocks, vec!["world", "id", "nodetree", "preview"]);
        assert!(world.use_nodes);
        assert_eq!(world.last_update, 0);
        world.gpu_material.push("cached".to_string());
        world.eval(7);
        assert!(world.gpu_material.is_empty());
        assert_eq!(world.last_update, 7);
    }

    #[test]
    fn free_data_releases_subdata() {
        let mut world = World::new("World");
        world.lightgroup = Some(Box::new(LightgroupMembership { name: "lg".to_string() }));
        world.free_data();
        assert!(world.nodetree.is_none());
        assert!(world.lightgroup.is_none());
        let mut worlds = Vec::new();
        assert_eq!(world_add(&mut worlds, "New"), 0);
        assert_eq!(worlds[0].name, "New");
    }
}
