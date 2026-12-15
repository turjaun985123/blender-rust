// Rust counterpart of upstream `usd_hierarchy_iterator.cc`: decides
// which writers each hierarchy node gets, point-instancer prototype
// bookkeeping, and skel export mappings.

pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_hierarchy_iterator.cc";
pub const ORIGINAL_LINES: u32 = 504;
pub const STATUS: &str = "written";

use std::collections::{BTreeMap, BTreeSet, HashMap};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum ObjectType {
    Empty = 0,
    Mesh = 1,
    CurvesLegacy = 2,
    Surf = 3,
    Font = 4,
    Mball = 5,
    Lamp = 10,
    Camera = 11,
    Speaker = 12,
    Lightprobe = 13,
    Lattice = 22,
    Armature = 25,
    Curves = 27,
    Pointcloud = 28,
    Volume = 29,
    GreasePencil = 30,
}

pub const BASE_SELECTED: u32 = 1 << 0;

#[derive(Debug, Clone, PartialEq)]
pub struct BlenderObject {
    pub name: String,
    pub object_type: ObjectType,
    pub base_flag: u32,
    pub has_shape_keys: bool,
    pub can_export_skinned_mesh: bool,
    pub writer_supported: bool,
}

impl BlenderObject {
    pub fn new(name: &str, object_type: ObjectType) -> Self {
        Self {
            name: name.into(),
            object_type,
            base_flag: BASE_SELECTED,
            has_shape_keys: false,
            can_export_skinned_mesh: false,
            writer_supported: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ExportParams {
    pub selected_objects_only: bool,
    pub export_meshes: bool,
    pub export_cameras: bool,
    pub export_lights: bool,
    pub export_curves: bool,
    pub export_volumes: bool,
    pub export_armatures: bool,
    pub export_points: bool,
    pub export_hair: bool,
    pub export_shapekeys: bool,
    pub merge_parent_xform: bool,
    pub use_instancing: bool,
    pub allow_unicode: bool,
    pub root_prim_path: String,
}

impl Default for ExportParams {
    fn default() -> Self {
        Self {
            selected_objects_only: false,
            export_meshes: true,
            export_cameras: true,
            export_lights: true,
            export_curves: true,
            export_volumes: true,
            export_armatures: true,
            export_points: true,
            export_hair: true,
            export_shapekeys: true,
            merge_parent_xform: false,
            use_instancing: false,
            allow_unicode: true,
            root_prim_path: String::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct HierarchyContext {
    pub object: Option<BlenderObject>,
    pub export_path: String,
    pub original_export_path: String,
    pub is_object_data_context: bool,
    pub is_parent: bool,
    pub is_prototype: bool,
    pub is_instance: bool,
    pub is_point_instancer: bool,
    pub has_duplicator: bool,
    pub is_point_instance: bool,
    pub is_point_proto: bool,
    pub children: Vec<HierarchyContext>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WriterKind {
    Transform,
    Mesh,
    Camera,
    Light,
    Metaball,
    Text,
    Curves,
    Volume,
    Armature,
    Points,
    PointInstancer,
    Hair,
}

#[derive(Debug, Clone, PartialEq)]
pub struct HierarchyWriter {
    pub kind: WriterKind,
    pub usd_path: String,
    pub base_path: Option<String>,
    pub base_kind: Option<WriterKind>,
}

/// Make a name a valid USD identifier: non-alphanumeric/underscore
/// characters become underscores; a leading digit gets an underscore
/// prefix. Unicode letters survive when allowed.
pub fn make_safe_name(name: &str, allow_unicode: bool) -> String {
    let mut out = String::new();
    for ch in name.chars() {
        let keep = ch == '_'
            || ch.is_ascii_alphanumeric()
            || (allow_unicode && ch.is_alphabetic());
        out.push(if keep { ch } else { '_' });
    }
    if out.chars().next().map(|c| c.is_ascii_digit()).unwrap_or(false) {
        out.insert(0, '_');
    }
    if out.is_empty() {
        out.push('_');
    }
    out
}

fn parent_path(path: &str) -> String {
    match path.rfind('/') {
        Some(0) | None => "/".into(),
        Some(i) => path[..i].into(),
    }
}

#[derive(Debug, Clone, Default)]
pub struct UsdHierarchyIterator {
    pub stage_root_layer_path: String,
    pub export_time: f64,
    pub params: ExportParams,
    pub armature_export_map: HashMap<String, String>,
    pub skinned_mesh_export_map: HashMap<String, String>,
    pub shape_key_mesh_export_map: HashMap<String, String>,
    pub exported_prim_map: BTreeMap<String, Vec<String>>,
    pub prototype_paths: BTreeMap<String, BTreeSet<(String, String)>>,
    pub known_ids: BTreeSet<String>,
    pub warnings: Vec<String>,
    /// Set when `process_usd_skel` ran (skel chaser + roots upstream).
    pub skel_processed: bool,
}

impl UsdHierarchyIterator {
    pub fn new(stage_root_layer_path: &str, params: ExportParams) -> Self {
        Self {
            stage_root_layer_path: stage_root_layer_path.into(),
            params,
            ..Default::default()
        }
    }

    /// Weak exports are only written when something strong references
    /// them (e.g. a disabled type still needed as a parent/instance).
    pub fn mark_as_weak_export(&self, object: &BlenderObject) -> bool {
        if self.params.selected_objects_only && object.base_flag & BASE_SELECTED == 0 {
            return true;
        }
        match object.object_type {
            ObjectType::Empty => false,
            ObjectType::Mesh | ObjectType::Mball | ObjectType::Font | ObjectType::Surf => {
                !self.params.export_meshes
            }
            ObjectType::Camera => !self.params.export_cameras,
            ObjectType::Lamp => !self.params.export_lights,
            ObjectType::CurvesLegacy | ObjectType::Curves => !self.params.export_curves,
            ObjectType::Volume => !self.params.export_volumes,
            ObjectType::Armature => !self.params.export_armatures,
            ObjectType::Pointcloud => !self.params.export_points,
            _ => true,
        }
    }

    pub fn make_valid_name(&self, name: &str) -> String {
        make_safe_name(name, self.params.allow_unicode)
    }

    pub fn process_usd_skel(&mut self) {
        self.skel_processed = true;
    }

    pub fn set_export_frame(&mut self, frame_nr: f32) {
        self.export_time = frame_nr as f64;
    }

    fn rooted(&self, export_path: &str) -> String {
        format!("{}{}", self.params.root_prim_path, export_path)
    }

    /// USD path a writer for this context authors at, applying the
    /// merge-parent-xform rule and its exceptions.
    pub fn create_usd_export_path(&self, context: &HierarchyContext) -> String {
        let mut path = self.rooted(&context.export_path);
        if self.params.merge_parent_xform
            && context.is_object_data_context
            && !context.is_parent
        {
            let mut can_merge = true;
            if self.params.export_shapekeys {
                if let Some(object) = &context.object {
                    if object.has_shape_keys {
                        can_merge = false;
                    }
                }
            }
            if self.params.use_instancing && (context.is_prototype || context.is_instance) {
                can_merge = false;
            }
            if can_merge {
                path = parent_path(&path);
            }
        }
        path
    }

    /// Classify point-instancer children as instances/prototypes.
    /// Returns false on self-referencing prototypes (export must stop
    /// for this subtree to avoid cyclic references).
    pub fn determine_point_instancers(&mut self, context: &mut HierarchyContext) -> bool {
        let Some(object) = &context.object else { return true };
        if object.object_type == ObjectType::Armature {
            return true;
        }
        if !context.is_point_instancer {
            return true;
        }
        let instancer_path = self.rooted(&context.export_path);
        let mut is_referencing_self = false;
        for child in context.children.iter_mut() {
            if !child.original_export_path.is_empty() {
                let parent = &context.export_path;
                if parent == &child.original_export_path
                    || parent.starts_with(&format!("{}/", child.original_export_path))
                {
                    is_referencing_self = true;
                    break;
                }
            }
            let (prototype_path, object_name) = if child.is_instance && child.has_duplicator {
                child.is_point_instance = true;
                (
                    self.rooted(&child.original_export_path),
                    child.object.as_ref().map(|o| o.name.clone()).unwrap_or_default(),
                )
            } else {
                child.is_point_proto = true;
                (
                    self.rooted(&child.export_path),
                    child.object.as_ref().map(|o| o.name.clone()).unwrap_or_default(),
                )
            };
            self.prototype_paths
                .entry(instancer_path.clone())
                .or_default()
                .insert((prototype_path, object_name));
        }
        if is_referencing_self {
            self.warnings.push(
                "One or more objects used as prototypes in 'Instance on Points' nodes either \
                 do not have 'As Instance' enabled in their 'Object Info' nodes, or the \
                 prototype is the base geometry input itself. Both cases prevent valid point \
                 instancer export."
                    .into(),
            );
            if let Some(paths) = self.prototype_paths.get_mut(&instancer_path) {
                paths.clear();
            }
            for child in context.children.iter_mut() {
                child.is_point_instance = false;
                child.is_point_proto = false;
            }
        }
        !is_referencing_self
    }

    pub fn create_transform_writer(
        &mut self,
        context: &mut HierarchyContext,
    ) -> Option<HierarchyWriter> {
        if self.params.use_instancing && !self.determine_point_instancers(context) {
            return None;
        }
        Some(HierarchyWriter {
            kind: WriterKind::Transform,
            usd_path: self.create_usd_export_path(context),
            base_path: None,
            base_kind: None,
        })
    }

    fn point_instancer_base_path(&self, context: &HierarchyContext, usd_path: &str) -> String {
        let base_name = format!(
            "{}_base",
            context.object.as_ref().map(|o| o.name.as_str()).unwrap_or("")
        );
        let safe = make_safe_name(&base_name, self.params.allow_unicode);
        format!("{}/{safe}", parent_path(usd_path))
    }

    pub fn create_data_writer(
        &mut self,
        context: &HierarchyContext,
    ) -> Option<HierarchyWriter> {
        let object = context.object.as_ref()?;
        let usd_path = self.create_usd_export_path(context);
        let proto_paths = self.prototype_paths.get(&parent_path(&usd_path));
        let use_point_instancing = context.is_point_instancer
            && proto_paths.map(|p| !p.is_empty()).unwrap_or(false)
            && self.params.use_instancing;

        let plain = |kind: WriterKind| HierarchyWriter {
            kind,
            usd_path: usd_path.clone(),
            base_path: None,
            base_kind: None,
        };
        let instanced = |base_kind: WriterKind, this: &Self| HierarchyWriter {
            kind: WriterKind::PointInstancer,
            usd_path: usd_path.clone(),
            base_path: Some(this.point_instancer_base_path(context, &usd_path)),
            base_kind: Some(base_kind),
        };

        let writer = match object.object_type {
            ObjectType::Mesh | ObjectType::Surf => {
                if !self.params.export_meshes {
                    return None;
                }
                if use_point_instancing {
                    instanced(WriterKind::Mesh, self)
                } else {
                    plain(WriterKind::Mesh)
                }
            }
            ObjectType::Camera => {
                if !self.params.export_cameras {
                    return None;
                }
                plain(WriterKind::Camera)
            }
            ObjectType::Lamp => {
                if !self.params.export_lights {
                    return None;
                }
                plain(WriterKind::Light)
            }
            ObjectType::Mball => plain(WriterKind::Metaball),
            ObjectType::Font => plain(WriterKind::Text),
            ObjectType::CurvesLegacy | ObjectType::Curves => {
                if !self.params.export_curves {
                    return None;
                }
                if use_point_instancing {
                    instanced(WriterKind::Curves, self)
                } else {
                    plain(WriterKind::Curves)
                }
            }
            ObjectType::Volume => {
                if !self.params.export_volumes {
                    return None;
                }
                plain(WriterKind::Volume)
            }
            ObjectType::Armature => {
                if !self.params.export_armatures {
                    return None;
                }
                plain(WriterKind::Armature)
            }
            ObjectType::Pointcloud => {
                if !self.params.export_points {
                    return None;
                }
                if use_point_instancing {
                    instanced(WriterKind::Points, self)
                } else {
                    plain(WriterKind::Points)
                }
            }
            ObjectType::Empty
            | ObjectType::Speaker
            | ObjectType::Lightprobe
            | ObjectType::Lattice
            | ObjectType::GreasePencil => return None,
        };

        if !object.writer_supported {
            return None;
        }
        if self.params.export_armatures || self.params.export_shapekeys {
            self.add_usd_skel_export_mapping(object, &writer.usd_path);
        }
        Some(writer)
    }

    pub fn create_hair_writer(&self, context: &HierarchyContext) -> Option<HierarchyWriter> {
        if !self.params.export_hair {
            return None;
        }
        Some(HierarchyWriter {
            kind: WriterKind::Hair,
            usd_path: self.create_usd_export_path(context),
            base_path: None,
            base_kind: None,
        })
    }

    pub fn create_particle_writer(&self, _context: &HierarchyContext) -> Option<HierarchyWriter> {
        None
    }

    pub fn include_data_writers(&self, context: &HierarchyContext) -> bool {
        !(self.params.use_instancing && context.is_instance)
    }

    pub fn include_child_writers(&self, context: &HierarchyContext) -> bool {
        !(self.params.use_instancing && context.is_instance)
    }

    pub fn add_usd_skel_export_mapping(&mut self, object: &BlenderObject, path: &str) {
        if self.params.export_shapekeys && object.has_shape_keys {
            self.shape_key_mesh_export_map.insert(object.name.clone(), path.into());
        }
        if self.params.export_armatures && object.object_type == ObjectType::Armature {
            self.armature_export_map.insert(object.name.clone(), path.into());
        }
        if self.params.export_armatures
            && object.object_type == ObjectType::Mesh
            && object.can_export_skinned_mesh
        {
            self.skinned_mesh_export_map.insert(object.name.clone(), path.into());
        }
    }

    pub fn add_to_prim_map(&mut self, usd_path: &str, id_name: Option<&str>) {
        let Some(id_name) = id_name else { return };
        // Only IDs that resolve in Main are recorded, without duplicates.
        if self.known_ids.contains(id_name) {
            let list = self.exported_prim_map.entry(usd_path.into()).or_default();
            if !list.iter().any(|n| n == id_name) {
                list.push(id_name.into());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn context(object: BlenderObject, path: &str) -> HierarchyContext {
        HierarchyContext {
            object: Some(object),
            export_path: path.into(),
            ..Default::default()
        }
    }

    #[test]
    fn weak_export_rules() {
        let mut params = ExportParams::default();
        params.export_cameras = false;
        let iter = UsdHierarchyIterator::new("/tmp/out.usdc", params);
        assert!(!iter.mark_as_weak_export(&BlenderObject::new("E", ObjectType::Empty)));
        assert!(iter.mark_as_weak_export(&BlenderObject::new("C", ObjectType::Camera)));
        assert!(!iter.mark_as_weak_export(&BlenderObject::new("M", ObjectType::Mesh)));
        assert!(iter.mark_as_weak_export(&BlenderObject::new("S", ObjectType::Speaker)));

        let mut params = ExportParams::default();
        params.selected_objects_only = true;
        let iter = UsdHierarchyIterator::new("", params);
        let mut unselected = BlenderObject::new("M", ObjectType::Mesh);
        unselected.base_flag = 0;
        assert!(iter.mark_as_weak_export(&unselected));
    }

    #[test]
    fn data_writer_dispatch_and_skel_maps() {
        let mut iter = UsdHierarchyIterator::new("", ExportParams::default());
        let mut mesh = BlenderObject::new("Cube", ObjectType::Mesh);
        mesh.has_shape_keys = true;
        mesh.can_export_skinned_mesh = true;
        let writer = iter.create_data_writer(&context(mesh, "/Cube/Cube")).unwrap();
        assert_eq!(writer.kind, WriterKind::Mesh);
        assert_eq!(iter.shape_key_mesh_export_map["Cube"], "/Cube/Cube");
        assert_eq!(iter.skinned_mesh_export_map["Cube"], "/Cube/Cube");

        let empty = context(BlenderObject::new("E", ObjectType::Empty), "/E");
        assert!(iter.create_data_writer(&empty).is_none());
        assert!(iter.create_particle_writer(&empty).is_none());
    }

    #[test]
    fn merge_parent_xform_exceptions() {
        let mut params = ExportParams::default();
        params.merge_parent_xform = true;
        params.root_prim_path = "/root".into();
        let iter = UsdHierarchyIterator::new("", params);
        let mut ctx = context(BlenderObject::new("Cube", ObjectType::Mesh), "/Cube/Cube");
        ctx.is_object_data_context = true;
        assert_eq!(iter.create_usd_export_path(&ctx), "/root/Cube");
        ctx.object.as_mut().unwrap().has_shape_keys = true;
        assert_eq!(iter.create_usd_export_path(&ctx), "/root/Cube/Cube");
    }

    #[test]
    fn point_instancer_self_reference_rejected() {
        let mut params = ExportParams::default();
        params.use_instancing = true;
        let mut iter = UsdHierarchyIterator::new("", params);
        let mut ctx = context(BlenderObject::new("Points", ObjectType::Mesh), "/Points");
        ctx.is_point_instancer = true;
        let mut child = context(BlenderObject::new("Cube", ObjectType::Mesh), "/Points/Cube");
        child.original_export_path = "/Points".into();
        ctx.children.push(child);
        assert!(iter.create_transform_writer(&mut ctx).is_none());
        assert_eq!(iter.warnings.len(), 1);
        // Upstream uses lookup_ptr: no entry is created for a rejected
        // self-reference, or an accumulated entry is cleared.
        assert!(iter.prototype_paths.get("/Points").map_or(true, |p| p.is_empty()));
    }

    #[test]
    fn safe_names_and_prim_map() {
        assert_eq!(make_safe_name("Cube.001", true), "Cube_001");
        assert_eq!(make_safe_name("9lives", true), "_9lives");
        let mut iter = UsdHierarchyIterator::new("", ExportParams::default());
        iter.known_ids.insert("Cube".into());
        iter.add_to_prim_map("/Cube", Some("Cube"));
        iter.add_to_prim_map("/Cube", Some("Cube"));
        iter.add_to_prim_map("/Cube", Some("Ghost"));
        iter.add_to_prim_map("/Cube", None);
        assert_eq!(iter.exported_prim_map["/Cube"], vec!["Cube".to_string()]);
    }
}
