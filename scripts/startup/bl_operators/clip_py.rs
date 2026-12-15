//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_operators/clip.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order, with full call arguments), poll comparisons, call
//! sequences, assignments, returns and control flow are preserved as
//! data over local stand-in types; no Blender host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_operators/clip.py";
pub const ORIGINAL_LINES: u32 = 1034;
pub const STATUS: &str = "written-partial: bpy host objects, RNA registration and operator execution not modelled; tables extracted in full as data over stand-ins";
pub const MODULE_DOC: &str = "";
pub const IMPORTS: &[&str] = &["bpy", "bpy.types: Operator", "bpy.props: FloatProperty", "mathutils: Vector, Matrix", "bpy.app.translations: pgettext_rpt as rpt_"];

/// One node of a draw/layout tree, in source order. `args` is the full
/// argument list of the layout call, so nothing is truncated.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LayoutNode {
    pub kind: &'static str,
    pub receiver: &'static str,
    pub target: &'static str,
    pub text: &'static str,
    pub icon: &'static str,
    pub args: &'static str,
}

/// A declared RNA-style property with its literal keyword arguments.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PropertyDef {
    pub name: &'static str,
    pub kind: &'static str,
    pub args: &'static [(&'static str, &'static str)],
}

/// A method/function: full signature (defaults included), call sequence,
/// layout tree, checks, assignments, returns, raises and control flow.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MethodDef {
    pub name: &'static str,
    pub args: &'static [&'static str],
    pub decorators: &'static [&'static str],
    pub doc: &'static str,
    pub return_annotation: &'static str,
    pub calls: &'static [&'static str],
    pub layout: &'static [LayoutNode],
    pub checks: &'static [(&'static str, &'static str)],
    pub assignments: &'static [(&'static str, &'static str)],
    pub returns: &'static [&'static str],
    pub raises: &'static [&'static str],
    pub control_flow: &'static [&'static str],
    pub other_statements: &'static [&'static str],
    pub nested_functions: &'static [&'static str],
    pub nested_methods: &'static [MethodDef],
}

/// Registration record for one declared class.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClassDef {
    pub name: &'static str,
    pub bases: &'static [&'static str],
    pub decorators: &'static [&'static str],
    pub keywords: &'static [(&'static str, &'static str)],
    pub doc: &'static str,
    pub bl_idname: &'static str,
    pub bl_label: &'static str,
    pub bl_description: &'static str,
    pub bl_space_type: &'static str,
    pub bl_region_type: &'static str,
    pub bl_context: &'static str,
    pub bl_category: &'static str,
    pub bl_parent_id: &'static str,
    pub bl_options: &'static [&'static str],
    pub attrs: &'static [(&'static str, &'static str)],
    pub properties: &'static [PropertyDef],
    pub methods: &'static [MethodDef],
    pub nested_classes: &'static [ClassDef],
}

fn find_class<'a>(classes: &'a [ClassDef], name: &str) -> Option<&'a ClassDef> {
    for class in classes {
        if class.name == name {
            return Some(class);
        }
        if let Some(found) = find_class(class.nested_classes, name) {
            return Some(found);
        }
    }
    None
}

pub fn class_by_name(name: &str) -> Option<&'static ClassDef> {
    find_class(CLASSES, name)
}

fn find_class_idname<'a>(classes: &'a [ClassDef], idname: &str) -> Option<&'a ClassDef> {
    for class in classes {
        if !class.bl_idname.is_empty() && class.bl_idname == idname {
            return Some(class);
        }
        if let Some(found) = find_class_idname(class.nested_classes, idname) {
            return Some(found);
        }
    }
    None
}

pub fn class_by_idname(idname: &str) -> Option<&'static ClassDef> {
    find_class_idname(CLASSES, idname)
}

pub fn classes_in_space(space_type: &str) -> Vec<&'static ClassDef> {
    CLASSES.iter().filter(|c| c.bl_space_type == space_type).collect()
}

pub fn classes_with_option(option: &str) -> Vec<&'static ClassDef> {
    CLASSES.iter().filter(|c| c.bl_options.contains(&option)).collect()
}

fn collect_idnames(classes: &[ClassDef], out: &mut Vec<&'static str>) {
    for class in classes {
        if !class.bl_idname.is_empty() {
            out.push(class.bl_idname);
        }
        collect_idnames(class.nested_classes, out);
    }
}

/// Every non-empty operator/panel/menu idname declared by a class.
pub fn operator_idnames() -> Vec<&'static str> {
    let mut out = Vec::new();
    collect_idnames(CLASSES, &mut out);
    out
}

pub fn property_by_name<'a>(class: &'a ClassDef, name: &str) -> Option<&'a PropertyDef> {
    class.properties.iter().find(|p| p.name == name)
}

pub fn function_by_name(name: &str) -> Option<&'static MethodDef> {
    FUNCTIONS.iter().find(|f| f.name == name)
}

/// All methods (class methods and free functions, incl. nested) with `name`.
pub fn methods_named(name: &str) -> Vec<&'static MethodDef> {
    fn walk<'a>(m: &'a MethodDef, name: &str, out: &mut Vec<&'a MethodDef>) {
        if m.name == name { out.push(m); }
        for n in m.nested_methods { walk(n, name, out); }
    }
    fn walk_classes<'a>(classes: &'a [ClassDef], name: &str, out: &mut Vec<&'a MethodDef>) {
        for class in classes {
            for m in class.methods { walk(m, name, out); }
            walk_classes(class.nested_classes, name, out);
        }
    }
    let mut out = Vec::new();
    walk_classes(CLASSES, name, &mut out);
    for m in FUNCTIONS { walk(m, name, &mut out); }
    out
}

/// Full call expressions containing `needle`, across every method/function.
pub fn calls_containing(needle: &str) -> Vec<&'static str> {
    fn walk(m: &MethodDef, needle: &str, out: &mut Vec<&'static str>) {
        for c in m.calls { if c.contains(needle) { out.push(c); } }
        for n in m.nested_methods { walk(n, needle, out); }
    }
    fn walk_classes(classes: &[ClassDef], needle: &str, out: &mut Vec<&'static str>) {
        for class in classes {
            for m in class.methods { walk(m, needle, out); }
            walk_classes(class.nested_classes, needle, out);
        }
    }
    let mut out = Vec::new();
    walk_classes(CLASSES, needle, &mut out);
    for m in FUNCTIONS { walk(m, needle, &mut out); }
    out
}

fn method_layout_count(m: &MethodDef) -> usize {
    m.layout.len() + m.nested_methods.iter().map(method_layout_count).sum::<usize>()
}

fn class_layout_count(class: &ClassDef) -> usize {
    class.methods.iter().map(method_layout_count).sum::<usize>()
        + class.nested_classes.iter().map(class_layout_count).sum::<usize>()
}

fn collect_layout_operators(m: &MethodDef, out: &mut Vec<&'static str>) {
    for node in m.layout {
        if node.kind == "operator" && !node.target.is_empty() {
            out.push(node.target);
        }
    }
    for n in m.nested_methods {
        collect_layout_operators(n, out);
    }
}

fn collect_class_layout_operators(class: &ClassDef, out: &mut Vec<&'static str>) {
    for method in class.methods {
        collect_layout_operators(method, out);
    }
    for nested in class.nested_classes {
        collect_class_layout_operators(nested, out);
    }
}

/// Every operator idname referenced from any layout tree, in order.
pub fn layout_operator_targets() -> Vec<&'static str> {
    let mut out = Vec::new();
    for class in CLASSES {
        collect_class_layout_operators(class, &mut out);
    }
    for method in FUNCTIONS {
        collect_layout_operators(method, &mut out);
    }
    out
}

pub fn layout_node_count() -> usize {
    CLASSES.iter().map(class_layout_count).sum::<usize>()
        + FUNCTIONS.iter().map(method_layout_count).sum::<usize>()
}

fn class_property_count(class: &ClassDef) -> usize {
    class.properties.len()
        + class.nested_classes.iter().map(class_property_count).sum::<usize>()
}

pub fn property_count() -> usize {
    CLASSES.iter().map(class_property_count).sum()
}

fn method_tree_count(m: &MethodDef) -> usize {
    1 + m.nested_methods.iter().map(method_tree_count).sum::<usize>()
}

fn class_method_count(class: &ClassDef) -> usize {
    class.methods.iter().map(method_tree_count).sum::<usize>()
        + class.nested_classes.iter().map(class_method_count).sum::<usize>()
}

pub fn method_count() -> usize {
    CLASSES.iter().map(class_method_count).sum::<usize>()
        + FUNCTIONS.iter().map(method_tree_count).sum::<usize>()
}

/// Value of a module-level constant/assignment by name (first match).
pub fn constant(name: &str) -> Option<&'static str> {
    CONSTANTS.iter().find(|(n, _)| *n == name).map(|(_, v)| *v)
}

/// Last module-level assignment to `target`, if any (preset semantics).
pub fn module_assignment(target: &str) -> Option<&'static str> {
    MODULE_ASSIGNMENTS.iter().rev().find(|(n, _)| *n == target).map(|(_, v)| *v)
}

/// Apply the module-level assignments, in source order, to a stand-in
/// host-property map. Returns how many assignments were applied; later
/// assignments to the same target overwrite earlier ones.
pub fn apply_module_assignments(
    host: &mut std::collections::HashMap<String, String>,
) -> usize {
    for (target, value) in MODULE_ASSIGNMENTS {
        host.insert((*target).to_string(), (*value).to_string());
    }
    MODULE_ASSIGNMENTS.len()
}

/// Top-level statement kinds in source order.
pub fn top_level_kinds() -> Vec<&'static str> {
    TOP_LEVEL.iter().map(|(kind, _)| *kind).collect()
}

/// Module-level calls (outside any function/class) containing `needle`.
pub fn script_calls_containing(needle: &str) -> Vec<&'static str> {
    SCRIPT_CALLS.iter().copied().filter(|c| c.contains(needle)).collect()
}


pub const CLASSES: &[ClassDef] = &[
    ClassDef {
        name: "CLIP_OT_filter_tracks", bases: &["Operator"], decorators: &[],
        keywords: &[],
        doc: "Filter tracks which has weirdly looking spikes in motion curves",
        bl_idname: "clip.filter_tracks", bl_label: "Filter Tracks", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["UNDO", "REGISTER"],
        attrs: &[
            ("__doc__", "Filter tracks which has weirdly looking spikes in motion curves"),
            ("bl_label", "'Filter Tracks'"),
            ("bl_idname", "'clip.filter_tracks'"),
            ("bl_options", "{'UNDO', 'REGISTER'}"),
            ("track_threshold: FloatProperty(name='Track Threshold', description='Filter Threshold to select problematic tracks', default=5.0)", ""),
        ],
        properties: &[
            PropertyDef { name: "track_threshold", kind: "FloatProperty", args: &[("name", "'Track Threshold'"), ("description", "'Filter Threshold to select problematic tracks'"), ("default", "5.0")] },
        ],
        methods: &[
            MethodDef { name: "_filter_values", args: &["context", "threshold"], decorators: &["staticmethod"],
                doc: "", return_annotation: "",
                calls: &[
                    "track.markers.find_frame(frame_number)",
                    "Vector((marker.co[0] * clip_size[0], marker.co[1] * clip_size[1]))",
                    "get_marker_coordinates_in_pixels(clip_size, track, frame)",
                    "get_marker_coordinates_in_pixels(clip_size, track, frame - 1)",
                    "bpy.ops.clip.clean_tracks(frames=10, action='DELETE_TRACK')",
                    "set()",
                    "range(frame_start, frame_end + 1)",
                    "track.markers.find_frame(frame)",
                    "track.markers.find_frame(frame - 1)",
                    "Vector((0.0, 0.0))",
                    "marker_velocity(clip_size, track, frame)",
                    "len(relevant_tracks)",
                    "len(relevant_tracks)",
                    "marker_velocity(clip_size, track, frame)",
                    "tracks_to_clean.add(track)",
                    "len(tracks_to_clean)",
                ],
                layout: &[],
                checks: &[
                    ("if", "not relevant_tracks"),
                    ("if", "len(relevant_tracks) >= 1"),
                    ("len(relevant_tracks)", "GtE 1"),
                    ("if", "distance > threshold"),
                    ("distance", "Gt threshold"),
                ], assignments: &[
                    ("marker", "track.markers.find_frame(frame_number)"),
                    ("marker_a", "get_marker_coordinates_in_pixels(clip_size, track, frame)"),
                    ("marker_b", "get_marker_coordinates_in_pixels(clip_size, track, frame - 1)"),
                    ("scene", "context.scene"),
                    ("frame_start", "scene.frame_start"),
                    ("frame_end", "scene.frame_end"),
                    ("clip", "context.space_data.clip"),
                    ("clip_size", "clip.size[:]"),
                    ("tracks_to_clean", "set()"),
                    ("for frame", "range(frame_start, frame_end + 1)"),
                    ("relevant_tracks", "[track for track in clip.tracking.tracks if track.markers.find_frame(frame) and track.markers.find_frame(frame - 1)]"),
                    ("average_velocity", "Vector((0.0, 0.0))"),
                    ("for track", "relevant_tracks"),
                    ("track.select", "False"),
                    ("average_velocity Add", "marker_velocity(clip_size, track, frame)"),
                    ("average_velocity", "average_velocity / len(relevant_tracks)"),
                    ("for track", "relevant_tracks"),
                    ("track_velocity", "marker_velocity(clip_size, track, frame)"),
                    ("distance", "(average_velocity - track_velocity).length"),
                    ("for track", "tracks_to_clean"),
                    ("track.select", "True"),
                ],
                returns: &["Vector((marker.co[0] * clip_size[0], marker.co[1] * clip_size[1]))", "marker_a - marker_b", "len(tracks_to_clean)"], raises: &[], control_flow: &[
                    "for frame in range(frame_start, frame_end + 1)",
                    "if not relevant_tracks",
                    "continue",
                    "for track in relevant_tracks",
                    "if len(relevant_tracks) >= 1",
                    "for track in relevant_tracks",
                    "if distance > threshold",
                    "for track in tracks_to_clean",
                ],
                other_statements: &[],
                nested_functions: &["get_marker_coordinates_in_pixels", "marker_velocity"],
                nested_methods: &[
                    MethodDef { name: "get_marker_coordinates_in_pixels", args: &["clip_size", "track", "frame_number"], decorators: &[],
                        doc: "", return_annotation: "",
                        calls: &["track.markers.find_frame(frame_number)", "Vector((marker.co[0] * clip_size[0], marker.co[1] * clip_size[1]))"],
                        layout: &[],
                        checks: &[], assignments: &[("marker", "track.markers.find_frame(frame_number)")],
                        returns: &["Vector((marker.co[0] * clip_size[0], marker.co[1] * clip_size[1]))"], raises: &[], control_flow: &[],
                        other_statements: &[],
                        nested_functions: &[],
                        nested_methods: &[] },
                    MethodDef { name: "marker_velocity", args: &["clip_size", "track", "frame"], decorators: &[],
                        doc: "", return_annotation: "",
                        calls: &["get_marker_coordinates_in_pixels(clip_size, track, frame)", "get_marker_coordinates_in_pixels(clip_size, track, frame - 1)"],
                        layout: &[],
                        checks: &[], assignments: &[("marker_a", "get_marker_coordinates_in_pixels(clip_size, track, frame)"), ("marker_b", "get_marker_coordinates_in_pixels(clip_size, track, frame - 1)")],
                        returns: &["marker_a - marker_b"], raises: &[], control_flow: &[],
                        other_statements: &[],
                        nested_functions: &[],
                        nested_methods: &[] },
                ] },
            MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
                doc: "", return_annotation: "",
                calls: &[],
                layout: &[],
                checks: &[("sc.type", "Eq 'CLIP_EDITOR'")], assignments: &[("sc", "context.space_data")],
                returns: &["sc and sc.type == 'CLIP_EDITOR' and sc.clip"], raises: &[], control_flow: &[],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
            MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
                doc: "", return_annotation: "",
                calls: &[
                    "self._filter_values(context, self.track_threshold)",
                    "self.report({'INFO'}, rpt_('Identified {:d} problematic tracks').format(num_tracks))",
                    "rpt_('Identified {:d} problematic tracks').format(num_tracks)",
                    "rpt_('Identified {:d} problematic tracks')",
                ],
                layout: &[],
                checks: &[], assignments: &[("num_tracks", "self._filter_values(context, self.track_threshold)")],
                returns: &["{'FINISHED'}"], raises: &[], control_flow: &[],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
        ],
        nested_classes: &[],
    },
    ClassDef {
        name: "CLIP_OT_set_active_clip", bases: &["Operator"], decorators: &[],
        keywords: &[],
        doc: "",
        bl_idname: "clip.set_active_clip", bl_label: "Set Active Clip", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Set Active Clip'"), ("bl_idname", "'clip.set_active_clip'")],
        properties: &[],
        methods: &[
            MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
                doc: "", return_annotation: "",
                calls: &[],
                layout: &[],
                checks: &[("sc.type", "Eq 'CLIP_EDITOR'")], assignments: &[("sc", "context.space_data")],
                returns: &["sc and sc.type == 'CLIP_EDITOR' and sc.clip"], raises: &[], control_flow: &[],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
            MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
                doc: "", return_annotation: "",
                calls: &[],
                layout: &[],
                checks: &[], assignments: &[
                    ("clip", "context.space_data.clip"),
                    ("scene", "context.scene"),
                    ("scene.active_clip", "clip"),
                    ("scene.render.resolution_x", "clip.size[0]"),
                    ("scene.render.resolution_y", "clip.size[1]"),
                ],
                returns: &["{'FINISHED'}"], raises: &[], control_flow: &[],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
        ],
        nested_classes: &[],
    },
    ClassDef {
        name: "CLIP_OT_track_to_empty", bases: &["Operator"], decorators: &[],
        keywords: &[],
        doc: "Create an Empty object which will be copying movement of active track",
        bl_idname: "clip.track_to_empty", bl_label: "Link Empty to Track", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["UNDO", "REGISTER"],
        attrs: &[
            ("__doc__", "Create an Empty object which will be copying movement of active track"),
            ("bl_idname", "'clip.track_to_empty'"),
            ("bl_label", "'Link Empty to Track'"),
            ("bl_options", "{'UNDO', 'REGISTER'}"),
        ],
        properties: &[],
        methods: &[
            MethodDef { name: "_link_track", args: &["context", "clip", "tracking_object", "track"], decorators: &["staticmethod"],
                doc: "", return_annotation: "",
                calls: &[
                    "bpy.data.objects.new(name=track.name, object_data=None)",
                    "context.collection.objects.link(ob)",
                    "ob.select_set(True)",
                    "ob.constraints.new(type='FOLLOW_TRACK')",
                    "CLIP_camera_for_clip(context, clip)",
                ],
                layout: &[],
                checks: &[("if", "con.type == 'FOLLOW_TRACK'"), ("con.type", "Eq 'FOLLOW_TRACK'"), ("if", "constraint is None"), ("constraint", "Is None")], assignments: &[
                    ("sc", "context.space_data"),
                    ("constraint", "None"),
                    ("ob", "None"),
                    ("ob", "bpy.data.objects.new(name=track.name, object_data=None)"),
                    ("context.view_layer.objects.active", "ob"),
                    ("for con", "ob.constraints"),
                    ("constraint", "con"),
                    ("constraint", "ob.constraints.new(type='FOLLOW_TRACK')"),
                    ("constraint.use_active_clip", "False"),
                    ("constraint.clip", "sc.clip"),
                    ("constraint.track", "track.name"),
                    ("constraint.use_3d_position", "False"),
                    ("constraint.object", "tracking_object.name"),
                    ("constraint.camera", "CLIP_camera_for_clip(context, clip)"),
                ],
                returns: &[], raises: &[], control_flow: &["for con in ob.constraints", "if con.type == 'FOLLOW_TRACK'", "break", "if constraint is None"],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
            MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
                doc: "", return_annotation: "",
                calls: &[],
                layout: &[],
                checks: &[("sc.type", "Eq 'CLIP_EDITOR'")], assignments: &[("sc", "context.space_data")],
                returns: &["sc and sc.type == 'CLIP_EDITOR' and sc.clip"], raises: &[], control_flow: &[],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
            MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
                doc: "", return_annotation: "",
                calls: &["CLIP_track_view_selected(sc, track)", "self._link_track(context, clip, tracking_object, track)"],
                layout: &[],
                checks: &[("if", "CLIP_track_view_selected(sc, track)")], assignments: &[("sc", "context.space_data"), ("clip", "sc.clip"), ("tracking_object", "clip.tracking.objects.active"), ("for track", "tracking_object.tracks")],
                returns: &["{'FINISHED'}"], raises: &[], control_flow: &["for track in tracking_object.tracks", "if CLIP_track_view_selected(sc, track)"],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
        ],
        nested_classes: &[],
    },
    ClassDef {
        name: "CLIP_OT_bundles_to_mesh", bases: &["Operator"], decorators: &[],
        keywords: &[],
        doc: "Create vertex cloud using coordinates of reconstructed tracks",
        bl_idname: "clip.bundles_to_mesh", bl_label: "3D Markers to Mesh", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["UNDO", "REGISTER"],
        attrs: &[
            ("__doc__", "Create vertex cloud using coordinates of reconstructed tracks"),
            ("bl_idname", "'clip.bundles_to_mesh'"),
            ("bl_label", "'3D Markers to Mesh'"),
            ("bl_options", "{'UNDO', 'REGISTER'}"),
        ],
        properties: &[],
        methods: &[
            MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
                doc: "", return_annotation: "",
                calls: &[],
                layout: &[],
                checks: &[("sc.type", "Eq 'CLIP_EDITOR'")], assignments: &[("sc", "context.space_data")],
                returns: &["sc and sc.type == 'CLIP_EDITOR' and sc.clip"], raises: &[], control_flow: &[],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
            MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
                doc: "", return_annotation: "",
                calls: &[
                    "Matrix.Identity(4)",
                    "reconstruction.cameras.matrix_from_frame(frame=framenr)",
                    "reconstructed_matrix.inverted()",
                    "new_verts.append(track.bundle)",
                    "bpy.data.meshes.new(name='Tracks')",
                    "mesh.vertices.add(len(new_verts))",
                    "len(new_verts)",
                    "mesh.vertices.foreach_set('co', unpack_list(new_verts))",
                    "unpack_list(new_verts)",
                    "bpy.data.objects.new(name='Tracks', object_data=mesh)",
                    "context.collection.objects.link(ob)",
                    "ob.select_set(True)",
                    "self.report({'WARNING'}, 'No usable tracks selected')",
                ],
                layout: &[],
                checks: &[("if", "camera"), ("if", "track.has_bundle and track.select"), ("if", "new_verts")], assignments: &[
                    ("sc", "context.space_data"),
                    ("clip", "sc.clip"),
                    ("tracking_object", "clip.tracking.objects.active"),
                    ("new_verts", "[]"),
                    ("scene", "context.scene"),
                    ("camera", "scene.camera"),
                    ("matrix", "Matrix.Identity(4)"),
                    ("reconstruction", "tracking_object.reconstruction"),
                    ("framenr", "scene.frame_current - clip.frame_start + 1"),
                    ("reconstructed_matrix", "reconstruction.cameras.matrix_from_frame(frame=framenr)"),
                    ("matrix", "camera.matrix_world @ reconstructed_matrix.inverted()"),
                    ("for track", "tracking_object.tracks"),
                    ("mesh", "bpy.data.meshes.new(name='Tracks')"),
                    ("ob", "bpy.data.objects.new(name='Tracks', object_data=mesh)"),
                    ("ob.matrix_world", "matrix"),
                    ("context.view_layer.objects.active", "ob"),
                ],
                returns: &["{'FINISHED'}"], raises: &[], control_flow: &["if camera", "for track in tracking_object.tracks", "if track.has_bundle and track.select", "if new_verts"],
                other_statements: &["from bpy_extras.io_utils import unpack_list"],
                nested_functions: &[],
                nested_methods: &[] },
        ],
        nested_classes: &[],
    },
    ClassDef {
        name: "CLIP_OT_delete_proxy", bases: &["Operator"], decorators: &[],
        keywords: &[],
        doc: "Delete movie clip proxy files from the hard drive",
        bl_idname: "clip.delete_proxy", bl_label: "Delete Proxy", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["REGISTER"],
        attrs: &[("__doc__", "Delete movie clip proxy files from the hard drive"), ("bl_idname", "'clip.delete_proxy'"), ("bl_label", "'Delete Proxy'"), ("bl_options", "{'REGISTER'}")],
        properties: &[],
        methods: &[
            MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
                doc: "", return_annotation: "",
                calls: &[],
                layout: &[],
                checks: &[("sc.type", "Eq 'CLIP_EDITOR'")], assignments: &[("sc", "context.space_data")],
                returns: &["sc and sc.type == 'CLIP_EDITOR' and sc.clip"], raises: &[], control_flow: &[],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
            MethodDef { name: "invoke", args: &["self", "context", "event"], decorators: &[],
                doc: "", return_annotation: "",
                calls: &["wm.invoke_confirm(self, event)"],
                layout: &[],
                checks: &[], assignments: &[("wm", "context.window_manager")],
                returns: &["wm.invoke_confirm(self, event)"], raises: &[], control_flow: &[],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
            MethodDef { name: "_rmproxy", args: &["abspath"], decorators: &["staticmethod"],
                doc: "", return_annotation: "",
                calls: &["os.path.exists(abspath)", "os.path.isdir(abspath)", "shutil.rmtree(abspath)", "os.remove(abspath)"],
                layout: &[],
                checks: &[("if", "not os.path.exists(abspath)"), ("if", "os.path.isdir(abspath)")], assignments: &[],
                returns: &[""], raises: &[], control_flow: &["if not os.path.exists(abspath)", "if os.path.isdir(abspath)"],
                other_statements: &["import os", "import shutil"],
                nested_functions: &[],
                nested_methods: &[] },
            MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
                doc: "", return_annotation: "",
                calls: &[
                    "os.path.dirname(clip.filepath)",
                    "os.path.join(clipdir, 'BL_proxy')",
                    "os.path.basename(clip.filepath)",
                    "os.path.join(proxydir, clipfile)",
                    "bpy.path.abspath(proxy)",
                    "os.path.join(absproxy, 'proxy_{:d}'.format(x))",
                    "'proxy_{:d}'.format(x)",
                    "self._rmproxy(d)",
                    "self._rmproxy(d + '_undistorted')",
                    "self._rmproxy(os.path.join(absproxy, 'proxy_{:d}.avi'.format(x)))",
                    "os.path.join(absproxy, 'proxy_{:d}.avi'.format(x))",
                    "'proxy_{:d}.avi'.format(x)",
                    "os.rmdir(absproxy)",
                    "bpy.path.abspath(proxydir)",
                    "os.rmdir(absdir)",
                ],
                layout: &[],
                checks: &[("if", "clip.use_proxy_custom_directory")], assignments: &[
                    ("sc", "context.space_data"),
                    ("clip", "sc.clip"),
                    ("proxydir", "clip.proxy.directory"),
                    ("clipdir", "os.path.dirname(clip.filepath)"),
                    ("proxydir", "os.path.join(clipdir, 'BL_proxy')"),
                    ("clipfile", "os.path.basename(clip.filepath)"),
                    ("proxy", "os.path.join(proxydir, clipfile)"),
                    ("absproxy", "bpy.path.abspath(proxy)"),
                    ("for x", "(25, 50, 75, 100)"),
                    ("d", "os.path.join(absproxy, 'proxy_{:d}'.format(x))"),
                    ("absdir", "bpy.path.abspath(proxydir)"),
                ],
                returns: &["{'FINISHED'}"], raises: &[], control_flow: &["if clip.use_proxy_custom_directory", "for x in (25, 50, 75, 100)", "try handlers: OSError", "pass", "try handlers: OSError", "pass"],
                other_statements: &["import os"],
                nested_functions: &[],
                nested_methods: &[] },
        ],
        nested_classes: &[],
    },
    ClassDef {
        name: "CLIP_OT_set_viewport_background", bases: &["Operator"], decorators: &[],
        keywords: &[],
        doc: "Set current movie clip as a camera background in 3D Viewport (works only when a 3D Viewport is visible)",
        bl_idname: "clip.set_viewport_background", bl_label: "Set as Background", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["UNDO", "REGISTER"],
        attrs: &[
            ("__doc__", "Set current movie clip as a camera background in 3D Viewport (works only when a 3D Viewport is visible)"),
            ("bl_idname", "'clip.set_viewport_background'"),
            ("bl_label", "'Set as Background'"),
            ("bl_options", "{'UNDO', 'REGISTER'}"),
        ],
        properties: &[],
        methods: &[
            MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
                doc: "", return_annotation: "",
                calls: &[],
                layout: &[],
                checks: &[("sc.type", "Eq 'CLIP_EDITOR'")], assignments: &[("sc", "context.space_data")],
                returns: &["sc and sc.type == 'CLIP_EDITOR' and sc.clip"], raises: &[], control_flow: &[],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
            MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
                doc: "", return_annotation: "",
                calls: &["CLIP_set_viewport_background(context, sc.clip, sc.clip_user)"],
                layout: &[],
                checks: &[], assignments: &[("sc", "context.space_data")],
                returns: &["{'FINISHED'}"], raises: &[], control_flow: &[],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
        ],
        nested_classes: &[],
    },
    ClassDef {
        name: "CLIP_OT_constraint_to_fcurve", bases: &["Operator"], decorators: &[],
        keywords: &[],
        doc: "Create F-Curves for object which will copy object's movement caused by this constraint",
        bl_idname: "clip.constraint_to_fcurve", bl_label: "Constraint to F-Curve", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["UNDO", "REGISTER"],
        attrs: &[
            ("__doc__", "Create F-Curves for object which will copy object's movement caused by this constraint"),
            ("bl_idname", "'clip.constraint_to_fcurve'"),
            ("bl_label", "'Constraint to F-Curve'"),
            ("bl_options", "{'UNDO', 'REGISTER'}"),
        ],
        properties: &[],
        methods: &[
            MethodDef { name: "_bake_object", args: &["self", "scene", "ob"], decorators: &[],
                doc: "", return_annotation: "",
                calls: &[
                    "self.report({'ERROR'}, 'Motion Tracking constraint to be converted not found')",
                    "self.report({'ERROR'}, \"Movie clip to use tracking data from isn't set\")",
                    "ob.matrix_world.copy()",
                    "ob.constraints.remove(con)",
                    "clip.tracking.objects.get(con.object, None)",
                    "self.report({'ERROR'}, 'Motion Tracking object not found')",
                    "min(sfra, track.markers[0].frame)",
                    "max(efra, track.markers[-1].frame)",
                    "range(sfra, efra + 1)",
                    "scene.frame_set(x)",
                    "matrices.append(ob.matrix_world.copy())",
                    "ob.matrix_world.copy()",
                    "ob.animation_data_create()",
                    "range(sfra, efra + 1)",
                    "scene.frame_set(x)",
                    "ob.keyframe_insert('location')",
                    "ob.keyframe_insert('rotation_quaternion')",
                    "ob.keyframe_insert('rotation_euler')",
                    "ob.constraints.remove(con)",
                    "scene.frame_set(frame_current)",
                ],
                layout: &[],
                checks: &[
                    ("if", "x.type in {'CAMERA_SOLVER', 'FOLLOW_TRACK', 'OBJECT_SOLVER'}"),
                    ("x.type", "In {'CAMERA_SOLVER', 'FOLLOW_TRACK', 'OBJECT_SOLVER'}"),
                    ("if", "not con"),
                    ("if", "con.use_active_clip"),
                    ("if", "not clip"),
                    ("if", "con.type == 'FOLLOW_TRACK' and con.use_3d_position"),
                    ("con.type", "Eq 'FOLLOW_TRACK'"),
                    ("if", "con.type == 'CAMERA_SOLVER'"),
                    ("con.type", "Eq 'CAMERA_SOLVER'"),
                    ("if", "con.object"),
                    ("if", "not tracking_object"),
                    ("if", "sfra is None"),
                    ("sfra", "Is None"),
                    ("if", "efra is None"),
                    ("efra", "Is None"),
                    ("if", "sfra is None or efra is None"),
                    ("sfra", "Is None"),
                    ("efra", "Is None"),
                    ("if", "ob.rotation_mode == 'QUATERNION'"),
                    ("ob.rotation_mode", "Eq 'QUATERNION'"),
                ], assignments: &[
                    ("con", "None"),
                    ("clip", "None"),
                    ("sfra", "None"),
                    ("efra", "None"),
                    ("frame_current", "scene.frame_current"),
                    ("matrices", "[]"),
                    ("for x", "ob.constraints"),
                    ("con", "x"),
                    ("clip", "scene.active_clip"),
                    ("clip", "con.clip"),
                    ("mat", "ob.matrix_world.copy()"),
                    ("ob.matrix_world", "mat"),
                    ("tracks", "clip.tracking.tracks"),
                    ("tracking_object", "clip.tracking.objects.get(con.object, None)"),
                    ("tracks", "tracking_object.tracks"),
                    ("tracks", "clip.tracking.tracks"),
                    ("for track", "tracks"),
                    ("sfra", "track.markers[0].frame"),
                    ("sfra", "min(sfra, track.markers[0].frame)"),
                    ("efra", "track.markers[-1].frame"),
                    ("efra", "max(efra, track.markers[-1].frame)"),
                    ("for x", "range(sfra, efra + 1)"),
                    ("i", "0"),
                    ("for x", "range(sfra, efra + 1)"),
                    ("ob.matrix_world", "matrices[i]"),
                    ("i Add", "1"),
                ],
                returns: &["{'CANCELLED'}", "{'CANCELLED'}", "{'FINISHED'}", "{'CANCELLED'}", "{'CANCELLED'}", "{'FINISHED'}"], raises: &[], control_flow: &[
                    "for x in ob.constraints",
                    "if x.type in {'CAMERA_SOLVER', 'FOLLOW_TRACK', 'OBJECT_SOLVER'}",
                    "if not con",
                    "if con.use_active_clip",
                    "if not clip",
                    "if con.type == 'FOLLOW_TRACK' and con.use_3d_position",
                    "if con.type == 'CAMERA_SOLVER'",
                    "if con.object",
                    "if not tracking_object",
                    "for track in tracks",
                    "if sfra is None",
                    "if efra is None",
                    "if sfra is None or efra is None",
                    "for x in range(sfra, efra + 1)",
                    "for x in range(sfra, efra + 1)",
                    "if ob.rotation_mode == 'QUATERNION'",
                ],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
            MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
                doc: "", return_annotation: "",
                calls: &["ob.select_get()", "self._bake_object(scene, ob)"],
                layout: &[],
                checks: &[("if", "ob.select_get()")], assignments: &[("scene", "context.scene"), ("for ob", "scene.objects")],
                returns: &["{'FINISHED'}"], raises: &[], control_flow: &["for ob in scene.objects", "if ob.select_get()"],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
        ],
        nested_classes: &[],
    },
    ClassDef {
        name: "CLIP_OT_setup_tracking_scene", bases: &["Operator"], decorators: &[],
        keywords: &[],
        doc: "Prepare scene for compositing 3D objects into this footage",
        bl_idname: "clip.setup_tracking_scene", bl_label: "Setup Tracking Scene", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["UNDO", "REGISTER"],
        attrs: &[
            ("__doc__", "Prepare scene for compositing 3D objects into this footage"),
            ("bl_idname", "'clip.setup_tracking_scene'"),
            ("bl_label", "'Setup Tracking Scene'"),
            ("bl_options", "{'UNDO', 'REGISTER'}"),
        ],
        properties: &[],
        methods: &[
            MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
                doc: "", return_annotation: "",
                calls: &[],
                layout: &[],
                checks: &[("if", "sc and sc.type == 'CLIP_EDITOR'"), ("sc.type", "Eq 'CLIP_EDITOR'"), ("if", "clip and clip.tracking.objects.active.reconstruction.is_valid")], assignments: &[("sc", "context.space_data"), ("clip", "sc.clip")],
                returns: &["True", "False"], raises: &[], control_flow: &["if sc and sc.type == 'CLIP_EDITOR'", "if clip and clip.tracking.objects.active.reconstruction.is_valid"],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
            MethodDef { name: "_setupScene", args: &["context"], decorators: &["staticmethod"],
                doc: "", return_annotation: "",
                calls: &[],
                layout: &[],
                checks: &[], assignments: &[("scene", "context.scene"), ("scene.active_clip", "context.space_data.clip"), ("scene.render.use_motion_blur", "True")],
                returns: &[], raises: &[], control_flow: &[],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
            MethodDef { name: "_setupWorld", args: &["context"], decorators: &["staticmethod"],
                doc: "", return_annotation: "",
                calls: &["bpy.data.worlds.new(name='World')", "hasattr(scene, 'cycles')"],
                layout: &[],
                checks: &[("if", "not world"), ("if", "hasattr(scene, 'cycles')")], assignments: &[
                    ("scene", "context.scene"),
                    ("world", "scene.world"),
                    ("world", "bpy.data.worlds.new(name='World')"),
                    ("scene.world", "world"),
                    ("world.light_settings.distance", "1.0"),
                    ("world.light_settings.ao_factor", "0.05"),
                ],
                returns: &[], raises: &[], control_flow: &["if not world", "if hasattr(scene, 'cycles')"],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
            MethodDef { name: "_findOrCreateCamera", args: &["context"], decorators: &["staticmethod"],
                doc: "", return_annotation: "",
                calls: &[
                    "bpy.data.cameras.new(name='Camera')",
                    "bpy.data.objects.new(name='Camera', object_data=cam)",
                    "scene.collection.objects.link(camob)",
                    "Matrix.Translation((7.481, -6.508, 5.344))",
                    "Matrix.Rotation(0.815, 4, 'Z')",
                    "Matrix.Rotation(0.011, 4, 'Y')",
                    "Matrix.Rotation(1.109, 4, 'X')",
                ],
                layout: &[],
                checks: &[("if", "scene.camera")], assignments: &[
                    ("scene", "context.scene"),
                    ("cam", "bpy.data.cameras.new(name='Camera')"),
                    ("camob", "bpy.data.objects.new(name='Camera', object_data=cam)"),
                    ("scene.camera", "camob"),
                    ("camob.matrix_local", "Matrix.Translation((7.481, -6.508, 5.344)) @ Matrix.Rotation(0.815, 4, 'Z') @ Matrix.Rotation(0.011, 4, 'Y') @ Matrix.Rotation(1.109, 4, 'X')"),
                ],
                returns: &["scene.camera", "camob"], raises: &[], control_flow: &["if scene.camera"],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
            MethodDef { name: "_setupCamera", args: &["context"], decorators: &["staticmethod"],
                doc: "", return_annotation: "",
                calls: &["CLIP_OT_setup_tracking_scene._findOrCreateCamera(context)", "camob.constraints.clear()", "camob.constraints.new(type='CAMERA_SOLVER')"],
                layout: &[],
                checks: &[], assignments: &[
                    ("sc", "context.space_data"),
                    ("clip", "sc.clip"),
                    ("tracking", "clip.tracking"),
                    ("camob", "CLIP_OT_setup_tracking_scene._findOrCreateCamera(context)"),
                    ("cam", "camob.data"),
                    ("con", "camob.constraints.new(type='CAMERA_SOLVER')"),
                    ("con.use_active_clip", "True"),
                    ("con.influence", "1.0"),
                    ("cam.sensor_width", "tracking.camera.sensor_width"),
                    ("cam.sensor_fit", "'HORIZONTAL'"),
                    ("cam.lens", "tracking.camera.focal_length"),
                    ("width", "clip.size[0]"),
                    ("height", "clip.size[1]"),
                    ("principal_point_px", "tracking.camera.principal_point_pixels"),
                    ("cam.shift_x", "(0.5 * width - principal_point_px[0]) / width"),
                    ("cam.shift_y", "(0.5 * height - principal_point_px[1]) / width"),
                ],
                returns: &[], raises: &[], control_flow: &[],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
            MethodDef { name: "_setupViewport", args: &["context"], decorators: &["staticmethod"],
                doc: "", return_annotation: "",
                calls: &["CLIP_set_viewport_background(context, sc.clip, sc.clip_user)"],
                layout: &[],
                checks: &[], assignments: &[("sc", "context.space_data")],
                returns: &[], raises: &[], control_flow: &[],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
            MethodDef { name: "_setupViewLayers", args: &["context"], decorators: &["staticmethod"],
                doc: "", return_annotation: "",
                calls: &["view_layers.get('Foreground')", "len(view_layers)", "view_layers.new('Foreground')", "view_layers.get('Background')", "view_layers.new('Background')"],
                layout: &[],
                checks: &[("if", "not view_layers.get('Foreground')"), ("if", "len(view_layers) == 1"), ("len(view_layers)", "Eq 1"), ("if", "not view_layers.get('Background')")], assignments: &[
                    ("scene", "context.scene"),
                    ("view_layers", "scene.view_layers"),
                    ("fg", "view_layers[0]"),
                    ("fg.name", "'Foreground'"),
                    ("fg", "view_layers.new('Foreground')"),
                    ("fg.use_sky", "True"),
                    ("_bg", "view_layers.new('Background')"),
                ],
                returns: &[], raises: &[], control_flow: &["if not view_layers.get('Foreground')", "if len(view_layers) == 1", "if not view_layers.get('Background')"],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
            MethodDef { name: "createCollection", args: &["context", "collection_name"], decorators: &["staticmethod"],
                doc: "", return_annotation: "",
                calls: &[
                    "collection_in_collection(collection, child)",
                    "bpy.data.collections.get(collection_name)",
                    "bpy.data.collections.new(name=collection_name)",
                    "master_collection.children.link(collection)",
                    "collection_in_collection(collection, master_collection)",
                    "master_collection.children.link(collection)",
                ],
                layout: &[],
                checks: &[
                    ("if", "collection == child"),
                    ("collection", "Eq child"),
                    ("if", "collection_in_collection(collection, child)"),
                    ("if", "collection and (not collection.is_editable)"),
                    ("if", "not collection"),
                    ("if", "not collection_in_collection(collection, master_collection)"),
                ], assignments: &[
                    ("for child", "collection_to_query.children"),
                    ("master_collection", "context.scene.collection"),
                    ("collection", "bpy.data.collections.get(collection_name)"),
                    ("collection", "None"),
                    ("collection", "bpy.data.collections.new(name=collection_name)"),
                ],
                returns: &["True", "True"], raises: &[], control_flow: &[
                    "for child in collection_to_query.children",
                    "if collection == child",
                    "if collection_in_collection(collection, child)",
                    "if collection and (not collection.is_editable)",
                    "if not collection",
                    "if not collection_in_collection(collection, master_collection)",
                ],
                other_statements: &["'Return true if collection is in any of the children or '", "'grandchildren of collection_to_query'"],
                nested_functions: &["collection_in_collection"],
                nested_methods: &[
                    MethodDef { name: "collection_in_collection", args: &["collection", "collection_to_query"], decorators: &[],
                        doc: "Return true if collection is in any of the children or ", return_annotation: "",
                        calls: &["collection_in_collection(collection, child)"],
                        layout: &[],
                        checks: &[("if", "collection == child"), ("collection", "Eq child"), ("if", "collection_in_collection(collection, child)")], assignments: &[("for child", "collection_to_query.children")],
                        returns: &["True", "True"], raises: &[], control_flow: &["for child in collection_to_query.children", "if collection == child", "if collection_in_collection(collection, child)"],
                        other_statements: &["'Return true if collection is in any of the children or '", "'grandchildren of collection_to_query'"],
                        nested_functions: &[],
                        nested_methods: &[] },
                ] },
            MethodDef { name: "_setupCollections", args: &["self", "context"], decorators: &[],
                doc: "", return_annotation: "",
                calls: &[
                    "setattr(collection, attr_name, True)",
                    "setup_collection_recursively(collection.children, collection_name, attr_name)",
                    "len(collections)",
                    "self.createCollection(context, 'foreground')",
                    "self.createCollection(context, 'background')",
                    "setup_collection_recursively(vlayers['Foreground'].layer_collection.children, 'background', 'holdout')",
                    "setup_collection_recursively(vlayers['Background'].layer_collection.children, 'foreground', 'indirect_only')",
                ],
                layout: &[],
                checks: &[("if", "collection.collection.name == collection_name"), ("collection.collection.name", "Eq collection_name"), ("if", "len(collections) == 1"), ("len(collections)", "Eq 1")], assignments: &[("for collection", "collections"), ("collections", "context.scene.collection.children"), ("vlayers", "context.scene.view_layers"), ("collections[0].name", "'foreground'")],
                returns: &[], raises: &[], control_flow: &["for collection in collections", "if collection.collection.name == collection_name", "break", "if len(collections) == 1"],
                other_statements: &[],
                nested_functions: &["setup_collection_recursively"],
                nested_methods: &[
                    MethodDef { name: "setup_collection_recursively", args: &["collections", "collection_name", "attr_name"], decorators: &[],
                        doc: "", return_annotation: "",
                        calls: &["setattr(collection, attr_name, True)", "setup_collection_recursively(collection.children, collection_name, attr_name)"],
                        layout: &[],
                        checks: &[("if", "collection.collection.name == collection_name"), ("collection.collection.name", "Eq collection_name")], assignments: &[("for collection", "collections")],
                        returns: &[], raises: &[], control_flow: &["for collection in collections", "if collection.collection.name == collection_name", "break"],
                        other_statements: &[],
                        nested_functions: &[],
                        nested_methods: &[] },
                ] },
            MethodDef { name: "_setupNodes", args: &["self", "context"], decorators: &[],
                doc: "", return_annotation: "",
                calls: &[
                    "CLIP_spaces_walk(context, True, 'NODE_EDITOR', 'NODE_EDITOR', setup_space)",
                    "bpy.data.node_groups.new('Tracking Setup', 'CompositorNodeTree')",
                    "tree.nodes.new(type='CompositorNodeRLayers')",
                    "tree.nodes.new(type='CompositorNodeRLayers')",
                    "tree.nodes.new(type='NodeGroupOutput')",
                    "tree.interface.new_socket(name='Image', in_out='OUTPUT', socket_type='NodeSocketColor')",
                    "tree.nodes.new(type='CompositorNodeMovieClip')",
                    "tree.nodes.new(type='CompositorNodeMovieDistortion')",
                    "tree.nodes.new(type='CompositorNodeStabilize2D')",
                    "tree.nodes.new(type='CompositorNodeScale')",
                    "tree.nodes.new(type='CompositorNodeAlphaOver')",
                    "tree.nodes.new(type='CompositorNodeAlphaOver')",
                    "tree.nodes.new(type='CompositorNodeViewer')",
                    "tree.links.new(movieclip.outputs['Image'], distortion.inputs['Image'])",
                    "tree.links.new(distortion.outputs['Image'], stabilize.inputs['Image'])",
                    "tree.links.new(stabilize.outputs['Image'], scale.inputs['Image'])",
                    "tree.links.new(distortion.outputs['Image'], scale.inputs['Image'])",
                    "tree.links.new(scale.outputs['Image'], shadowcatcher.inputs['Background'])",
                    "tree.links.new(rlayer_bg.outputs['Image'], shadowcatcher.inputs['Foreground'])",
                    "tree.links.new(rlayer_fg.outputs['Image'], alphaover.inputs['Foreground'])",
                    "tree.links.new(shadowcatcher.outputs['Image'], alphaover.inputs['Background'])",
                    "tree.links.new(alphaover.outputs['Image'], output.inputs['Image'])",
                    "tree.links.new(alphaover.outputs['Image'], viewer.inputs['Image'])",
                    "Vector((-300.0, 350.0))",
                    "Vector((200.0, 0.0))",
                    "Vector((200.0, 0.0))",
                    "Vector((200.0, 0.0))",
                    "Vector((200.0, 0.0))",
                    "Vector((0.0, 350.0))",
                    "Vector((0.0, 500.0))",
                    "Vector((250.0, 0.0))",
                    "Vector((250.0, -250.0))",
                    "Vector((300.0, -100.0))",
                    "Vector((0.0, 200.0))",
                ],
                layout: &[],
                checks: &[
                    ("if", "tree"),
                    ("if", "need_stabilization"),
                    ("if", "need_stabilization"),
                    ("if", "need_stabilization"),
                    ("if", "need_stabilization"),
                ], assignments: &[
                    ("space.show_backdrop", "True"),
                    ("sc", "context.space_data"),
                    ("scene", "context.scene"),
                    ("tree", "scene.compositing_node_group"),
                    ("clip", "sc.clip"),
                    ("need_stabilization", "False"),
                    ("tree.use_fake_user", "True"),
                    ("tree", "bpy.data.node_groups.new('Tracking Setup', 'CompositorNodeTree')"),
                    ("scene.compositing_node_group", "tree"),
                    ("rlayer_fg", "tree.nodes.new(type='CompositorNodeRLayers')"),
                    ("rlayer_bg", "tree.nodes.new(type='CompositorNodeRLayers')"),
                    ("output", "tree.nodes.new(type='NodeGroupOutput')"),
                    ("movieclip", "tree.nodes.new(type='CompositorNodeMovieClip')"),
                    ("distortion", "tree.nodes.new(type='CompositorNodeMovieDistortion')"),
                    ("stabilize", "tree.nodes.new(type='CompositorNodeStabilize2D')"),
                    ("scale", "tree.nodes.new(type='CompositorNodeScale')"),
                    ("shadowcatcher", "tree.nodes.new(type='CompositorNodeAlphaOver')"),
                    ("alphaover", "tree.nodes.new(type='CompositorNodeAlphaOver')"),
                    ("viewer", "tree.nodes.new(type='CompositorNodeViewer')"),
                    ("movieclip.clip", "clip"),
                    ("distortion.clip", "clip"),
                    ("distortion.inputs['Type'].default_value", "'Undistort'"),
                    ("stabilize.clip", "clip"),
                    ("scale.inputs['Type'].default_value", "'Render Size'"),
                    ("rlayer_bg.scene", "scene"),
                    ("rlayer_bg.layer", "'Background'"),
                    ("rlayer_fg.scene", "scene"),
                    ("rlayer_fg.layer", "'Foreground'"),
                    ("movieclip.location", "Vector((-300.0, 350.0))"),
                    ("distortion.location", "movieclip.location"),
                    ("distortion.location Add", "Vector((200.0, 0.0))"),
                    ("stabilize.location", "distortion.location"),
                    ("stabilize.location Add", "Vector((200.0, 0.0))"),
                    ("scale.location", "stabilize.location"),
                    ("scale.location Add", "Vector((200.0, 0.0))"),
                    ("scale.location", "distortion.location"),
                    ("scale.location Add", "Vector((200.0, 0.0))"),
                    ("rlayer_bg.location", "movieclip.location"),
                    ("rlayer_bg.location Sub", "Vector((0.0, 350.0))"),
                    ("rlayer_fg.location", "rlayer_bg.location"),
                    ("rlayer_fg.location Sub", "Vector((0.0, 500.0))"),
                    ("shadowcatcher.location", "scale.location"),
                    ("shadowcatcher.location Add", "Vector((250.0, 0.0))"),
                    ("alphaover.location", "shadowcatcher.location"),
                    ("alphaover.location Add", "Vector((250.0, -250.0))"),
                    ("output.location", "alphaover.location"),
                    ("output.location Add", "Vector((300.0, -100.0))"),
                    ("viewer.location", "output.location"),
                    ("output.location Add", "Vector((0.0, 200.0))"),
                ],
                returns: &[], raises: &[], control_flow: &["if tree", "if need_stabilization", "if need_stabilization", "if need_stabilization", "if need_stabilization"],
                other_statements: &[],
                nested_functions: &["setup_space"],
                nested_methods: &[
                    MethodDef { name: "setup_space", args: &["space"], decorators: &[],
                        doc: "", return_annotation: "",
                        calls: &[],
                        layout: &[],
                        checks: &[], assignments: &[("space.show_backdrop", "True")],
                        returns: &[], raises: &[], control_flow: &[],
                        other_statements: &[],
                        nested_functions: &[],
                        nested_methods: &[] },
                ] },
            MethodDef { name: "_createMesh", args: &["collection", "name", "vertices", "faces"], decorators: &["staticmethod"],
                doc: "", return_annotation: "",
                calls: &[
                    "bpy.data.meshes.new(name=name)",
                    "mesh.vertices.add(len(vertices))",
                    "len(vertices)",
                    "mesh.vertices.foreach_set('co', unpack_list(vertices))",
                    "unpack_list(vertices)",
                    "len(faces)",
                    "mesh.loops.add(nbr_loops)",
                    "mesh.polygons.add(nbr_polys)",
                    "mesh.polygons.foreach_set('loop_start', range(0, nbr_loops, 4))",
                    "range(0, nbr_loops, 4)",
                    "mesh.loops.foreach_set('vertex_index', faces)",
                    "mesh.update()",
                    "bpy.data.objects.new(name=name, object_data=mesh)",
                    "collection.objects.link(ob)",
                ],
                layout: &[],
                checks: &[], assignments: &[("mesh", "bpy.data.meshes.new(name=name)"), ("nbr_loops", "len(faces)"), ("nbr_polys", "nbr_loops // 4"), ("ob", "bpy.data.objects.new(name=name, object_data=mesh)")],
                returns: &["ob"], raises: &[], control_flow: &[],
                other_statements: &["from bpy_extras.io_utils import unpack_list"],
                nested_functions: &[],
                nested_methods: &[] },
            MethodDef { name: "_getPlaneVertices", args: &["half_size", "z"], decorators: &["staticmethod"],
                doc: "", return_annotation: "",
                calls: &[],
                layout: &[],
                checks: &[], assignments: &[],
                returns: &["[(-half_size, -half_size, z), (half_size, -half_size, z), (half_size, half_size, z), (-half_size, half_size, z)]"], raises: &[], control_flow: &[],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
            MethodDef { name: "_createGround", args: &["self", "collection"], decorators: &[],
                doc: "", return_annotation: "",
                calls: &["self._getPlaneVertices(4.0, 0.0)", "self._createMesh(collection, 'Ground', vertices, faces)"],
                layout: &[],
                checks: &[], assignments: &[("vertices", "self._getPlaneVertices(4.0, 0.0)"), ("faces", "[0, 1, 2, 3]"), ("ob", "self._createMesh(collection, 'Ground', vertices, faces)"), ("ob['is_ground']", "True")],
                returns: &["ob"], raises: &[], control_flow: &[],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
            MethodDef { name: "_findGround", args: &["context"], decorators: &["staticmethod"],
                doc: "", return_annotation: "",
                calls: &[],
                layout: &[],
                checks: &[("if", "ob.type == 'MESH' and 'is_ground' in ob"), ("ob.type", "Eq 'MESH'"), ("'is_ground'", "In ob")], assignments: &[("scene", "context.scene"), ("for ob", "scene.objects")],
                returns: &["ob", "None"], raises: &[], control_flow: &["for ob in scene.objects", "if ob.type == 'MESH' and 'is_ground' in ob"],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
            MethodDef { name: "_createLight", args: &[], decorators: &["staticmethod"],
                doc: "", return_annotation: "",
                calls: &[
                    "bpy.data.lights.new(name='Light', type='POINT')",
                    "bpy.data.objects.new(name='Light', object_data=light)",
                    "Matrix.Translation((4.076, 1.005, 5.904))",
                ],
                layout: &[],
                checks: &[], assignments: &[
                    ("light", "bpy.data.lights.new(name='Light', type='POINT')"),
                    ("lightob", "bpy.data.objects.new(name='Light', object_data=light)"),
                    ("lightob.matrix_local", "Matrix.Translation((4.076, 1.005, 5.904))"),
                ],
                returns: &["lightob"], raises: &[], control_flow: &[],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
            MethodDef { name: "_createSampleObject", args: &["self", "collection"], decorators: &[],
                doc: "", return_annotation: "",
                calls: &["self._getPlaneVertices(1.0, -1.0)", "self._getPlaneVertices(1.0, 1.0)", "self._createMesh(collection, 'Cube', vertices, faces)"],
                layout: &[],
                checks: &[], assignments: &[
                    ("vertices", "self._getPlaneVertices(1.0, -1.0) + self._getPlaneVertices(1.0, 1.0)"),
                    ("faces", "(0, 1, 2, 3, 4, 7, 6, 5, 0, 4, 5, 1, 1, 5, 6, 2, 2, 6, 7, 3, 3, 7, 4, 0)"),
                ],
                returns: &["self._createMesh(collection, 'Cube', vertices, faces)"], raises: &[], control_flow: &[],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
            MethodDef { name: "_setupObjects", args: &["self", "context"], decorators: &[],
                doc: "", return_annotation: "",
                calls: &[
                    "setup_shadow_catcher_objects(child)",
                    "self._createLight()",
                    "fg_coll.objects.link(light)",
                    "bg_coll.objects.link(light)",
                    "self._createSampleObject(fg_coll)",
                    "self._findGround(context)",
                    "self._createGround(bg_coll)",
                    "hasattr(scene, 'cycles')",
                    "setup_shadow_catcher_objects(bg_coll)",
                ],
                layout: &[],
                checks: &[
                    ("if", "ob.type == 'LIGHT'"),
                    ("ob.type", "Eq 'LIGHT'"),
                    ("if", "ob.type == 'MESH' and 'is_ground' not in ob"),
                    ("ob.type", "Eq 'MESH'"),
                    ("'is_ground'", "NotIn ob"),
                    ("if", "not has_light"),
                    ("if", "not has_mesh"),
                    ("if", "not ground"),
                    ("if", "hasattr(scene, 'cycles')"),
                ], assignments: &[
                    ("for ob", "collection.objects"),
                    ("ob.is_shadow_catcher", "True"),
                    ("for child", "collection.children"),
                    ("scene", "context.scene"),
                    ("fg_coll", "bpy.data.collections['foreground', None]"),
                    ("bg_coll", "bpy.data.collections['background', None]"),
                    ("has_light", "False"),
                    ("has_mesh", "False"),
                    ("for ob", "scene.objects"),
                    ("has_light", "True"),
                    ("has_mesh", "True"),
                    ("light", "self._createLight()"),
                    ("ob", "self._createSampleObject(fg_coll)"),
                    ("ground", "self._findGround(context)"),
                    ("ground", "self._createGround(bg_coll)"),
                ],
                returns: &[], raises: &[], control_flow: &[
                    "for ob in collection.objects",
                    "for child in collection.children",
                    "for ob in scene.objects",
                    "if ob.type == 'LIGHT'",
                    "if ob.type == 'MESH' and 'is_ground' not in ob",
                    "if not has_light",
                    "if not has_mesh",
                    "if not ground",
                    "if hasattr(scene, 'cycles')",
                ],
                other_statements: &["'Make all the newly created and the old objects of a collection to be properly setup for shadow catch'"],
                nested_functions: &["setup_shadow_catcher_objects"],
                nested_methods: &[
                    MethodDef { name: "setup_shadow_catcher_objects", args: &["collection"], decorators: &[],
                        doc: "Make all the newly created and the old objects of a collection to be properly setup for shadow catch", return_annotation: "",
                        calls: &["setup_shadow_catcher_objects(child)"],
                        layout: &[],
                        checks: &[], assignments: &[("for ob", "collection.objects"), ("ob.is_shadow_catcher", "True"), ("for child", "collection.children")],
                        returns: &[], raises: &[], control_flow: &["for ob in collection.objects", "for child in collection.children"],
                        other_statements: &["'Make all the newly created and the old objects of a collection to be properly setup for shadow catch'"],
                        nested_functions: &[],
                        nested_methods: &[] },
                ] },
            MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
                doc: "", return_annotation: "",
                calls: &[
                    "self._setupScene(context)",
                    "self._setupWorld(context)",
                    "self._setupCamera(context)",
                    "self._setupViewport(context)",
                    "self._setupViewLayers(context)",
                    "self._setupCollections(context)",
                    "self._setupNodes(context)",
                    "self._setupObjects(context)",
                ],
                layout: &[],
                checks: &[], assignments: &[],
                returns: &["{'FINISHED'}"], raises: &[], control_flow: &[],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
        ],
        nested_classes: &[],
    },
    ClassDef {
        name: "CLIP_OT_track_settings_as_default", bases: &["Operator"], decorators: &[],
        keywords: &[],
        doc: "Copy tracking settings from active track to default settings",
        bl_idname: "clip.track_settings_as_default", bl_label: "Track Settings as Default", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["UNDO", "REGISTER"],
        attrs: &[
            ("__doc__", "Copy tracking settings from active track to default settings"),
            ("bl_idname", "'clip.track_settings_as_default'"),
            ("bl_label", "'Track Settings as Default'"),
            ("bl_options", "{'UNDO', 'REGISTER'}"),
        ],
        properties: &[],
        methods: &[
            MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
                doc: "", return_annotation: "",
                calls: &[],
                layout: &[],
                checks: &[("if", "sc and sc.type == 'CLIP_EDITOR'"), ("sc.type", "Eq 'CLIP_EDITOR'"), ("if", "clip and clip.tracking.tracks.active")], assignments: &[("sc", "context.space_data"), ("clip", "sc.clip")],
                returns: &["True", "False"], raises: &[], control_flow: &["if sc and sc.type == 'CLIP_EDITOR'", "if clip and clip.tracking.tracks.active"],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
            MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
                doc: "", return_annotation: "",
                calls: &["CLIP_default_settings_from_track(clip, track, framenr)"],
                layout: &[],
                checks: &[], assignments: &[("sc", "context.space_data"), ("clip", "sc.clip"), ("track", "clip.tracking.tracks.active"), ("framenr", "context.scene.frame_current - clip.frame_start + 1")],
                returns: &["{'FINISHED'}"], raises: &[], control_flow: &[],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
        ],
        nested_classes: &[],
    },
    ClassDef {
        name: "CLIP_OT_track_settings_to_track", bases: &["Operator"], decorators: &[],
        keywords: &[],
        doc: "Copy tracking settings from active track to selected tracks",
        bl_idname: "clip.track_settings_to_track", bl_label: "Copy Track Settings", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["UNDO", "REGISTER"],
        attrs: &[
            ("__doc__", "Copy tracking settings from active track to selected tracks"),
            ("bl_label", "'Copy Track Settings'"),
            ("bl_idname", "'clip.track_settings_to_track'"),
            ("bl_options", "{'UNDO', 'REGISTER'}"),
            ("_attrs_track", concat!("('correlation_min', 'frames_limit', 'pattern_match', 'margin', 'motion_model', 'use_brute', 'use_normalization', ", "'use_mask', 'use_red_channel', 'use_green_channel', 'use_blue_channel', 'weight')")),
            ("_attrs_marker", "('pattern_corners', 'search_min', 'search_max')"),
        ],
        properties: &[],
        methods: &[
            MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
                doc: "", return_annotation: "",
                calls: &[],
                layout: &[],
                checks: &[("if", "sc and sc.type == 'CLIP_EDITOR'"), ("sc.type", "Eq 'CLIP_EDITOR'"), ("if", "clip and clip.tracking.tracks.active")], assignments: &[("sc", "context.space_data"), ("clip", "sc.clip")],
                returns: &["True", "False"], raises: &[], control_flow: &["if sc and sc.type == 'CLIP_EDITOR'", "if clip and clip.tracking.tracks.active"],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
            MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
                doc: "", return_annotation: "",
                calls: &[
                    "track.markers.find_frame(framenr, exact=False)",
                    "t.markers.find_frame(framenr, exact=False)",
                    "setattr(t, attr, getattr(track, attr))",
                    "getattr(track, attr)",
                    "setattr(marker_selected, attr, getattr(marker, attr))",
                    "getattr(marker, attr)",
                ],
                layout: &[],
                checks: &[("if", "t.select and t != track"), ("t", "NotEq track")], assignments: &[
                    ("space", "context.space_data"),
                    ("clip", "space.clip"),
                    ("track", "clip.tracking.tracks.active"),
                    ("framenr", "context.scene.frame_current - clip.frame_start + 1"),
                    ("marker", "track.markers.find_frame(framenr, exact=False)"),
                    ("for t", "clip.tracking.tracks"),
                    ("marker_selected", "t.markers.find_frame(framenr, exact=False)"),
                    ("for attr", "self._attrs_track"),
                    ("for attr", "self._attrs_marker"),
                ],
                returns: &["{'FINISHED'}"], raises: &[], control_flow: &["for t in clip.tracking.tracks", "if t.select and t != track", "for attr in self._attrs_track", "for attr in self._attrs_marker"],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
        ],
        nested_classes: &[],
    },
];
pub const FUNCTIONS: &[MethodDef] = &[
    MethodDef { name: "CLIP_spaces_walk", args: &["context", "all_screens", "tarea", "tspace", "callback", "*args"], decorators: &[],
        doc: "", return_annotation: "",
        calls: &["callback(space, *args)"],
        layout: &[],
        checks: &[("if", "area.type == tarea"), ("area.type", "Eq tarea"), ("if", "space.type == tspace"), ("space.type", "Eq tspace")], assignments: &[("screens", "bpy.data.screens if all_screens else [context.screen]"), ("for screen", "screens"), ("for area", "screen.areas"), ("for space", "area.spaces")],
        returns: &[], raises: &[], control_flow: &["for screen in screens", "for area in screen.areas", "if area.type == tarea", "for space in area.spaces", "if space.type == tspace"],
        other_statements: &[],
        nested_functions: &[],
        nested_methods: &[] },
    MethodDef { name: "CLIP_set_viewport_background", args: &["context", "clip", "clip_user"], decorators: &[],
        doc: "", return_annotation: "",
        calls: &[
            "all((k == 0 for k in (tracking_camera.k1, tracking_camera.k2, tracking_camera.k3)))",
            "all((k == 0 for k in (tracking_camera.division_k1, tracking_camera.division_k2)))",
            "cam.background_images.new()",
            "check_camera_has_distortion(clip.tracking.camera)",
            "set_background(scene_camera.data, clip, clip_user)",
        ],
        layout: &[],
        checks: &[
            ("if", "tracking_camera.distortion_model == 'POLYNOMIAL'"),
            ("tracking_camera.distortion_model", "Eq 'POLYNOMIAL'"),
            ("k", "Eq 0"),
            ("if", "tracking_camera.distortion_model == 'DIVISION'"),
            ("tracking_camera.distortion_model", "Eq 'DIVISION'"),
            ("k", "Eq 0"),
            ("if", "x.source == 'MOVIE_CLIP'"),
            ("x.source", "Eq 'MOVIE_CLIP'"),
            ("if", "not bgpic"),
            ("if", "check_camera_has_distortion(clip.tracking.camera)"),
            ("if", "not scene_camera or scene_camera.type != 'CAMERA'"),
            ("scene_camera.type", "NotEq 'CAMERA'"),
        ], assignments: &[
            ("bgpic", "None"),
            ("for x", "cam.background_images"),
            ("bgpic", "x"),
            ("bgpic", "cam.background_images.new()"),
            ("bgpic.source", "'MOVIE_CLIP'"),
            ("bgpic.clip", "clip"),
            ("bgpic.clip_user.proxy_render_size", "user.proxy_render_size"),
            ("bgpic.clip_user.use_render_undistorted", "True"),
            ("bgpic.use_camera_clip", "False"),
            ("cam.show_background_images", "True"),
            ("scene_camera", "context.scene.camera"),
        ],
        returns: &[
            "not all((k == 0 for k in (tracking_camera.k1, tracking_camera.k2, tracking_camera.k3)))",
            "not all((k == 0 for k in (tracking_camera.division_k1, tracking_camera.division_k2)))",
            "False",
            "",
        ], raises: &[], control_flow: &[
            "if tracking_camera.distortion_model == 'POLYNOMIAL'",
            "if tracking_camera.distortion_model == 'DIVISION'",
            "for x in cam.background_images",
            "if x.source == 'MOVIE_CLIP'",
            "break",
            "if not bgpic",
            "if check_camera_has_distortion(clip.tracking.camera)",
            "if not scene_camera or scene_camera.type != 'CAMERA'",
        ],
        other_statements: &[],
        nested_functions: &["check_camera_has_distortion", "set_background"],
        nested_methods: &[
            MethodDef { name: "check_camera_has_distortion", args: &["tracking_camera"], decorators: &[],
                doc: "", return_annotation: "",
                calls: &[
                    "all((k == 0 for k in (tracking_camera.k1, tracking_camera.k2, tracking_camera.k3)))",
                    "all((k == 0 for k in (tracking_camera.division_k1, tracking_camera.division_k2)))",
                ],
                layout: &[],
                checks: &[
                    ("if", "tracking_camera.distortion_model == 'POLYNOMIAL'"),
                    ("tracking_camera.distortion_model", "Eq 'POLYNOMIAL'"),
                    ("k", "Eq 0"),
                    ("if", "tracking_camera.distortion_model == 'DIVISION'"),
                    ("tracking_camera.distortion_model", "Eq 'DIVISION'"),
                    ("k", "Eq 0"),
                ], assignments: &[],
                returns: &[
                    "not all((k == 0 for k in (tracking_camera.k1, tracking_camera.k2, tracking_camera.k3)))",
                    "not all((k == 0 for k in (tracking_camera.division_k1, tracking_camera.division_k2)))",
                    "False",
                ], raises: &[], control_flow: &["if tracking_camera.distortion_model == 'POLYNOMIAL'", "if tracking_camera.distortion_model == 'DIVISION'"],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
            MethodDef { name: "set_background", args: &["cam", "clip", "user"], decorators: &[],
                doc: "", return_annotation: "",
                calls: &["cam.background_images.new()", "check_camera_has_distortion(clip.tracking.camera)"],
                layout: &[],
                checks: &[("if", "x.source == 'MOVIE_CLIP'"), ("x.source", "Eq 'MOVIE_CLIP'"), ("if", "not bgpic"), ("if", "check_camera_has_distortion(clip.tracking.camera)")], assignments: &[
                    ("bgpic", "None"),
                    ("for x", "cam.background_images"),
                    ("bgpic", "x"),
                    ("bgpic", "cam.background_images.new()"),
                    ("bgpic.source", "'MOVIE_CLIP'"),
                    ("bgpic.clip", "clip"),
                    ("bgpic.clip_user.proxy_render_size", "user.proxy_render_size"),
                    ("bgpic.clip_user.use_render_undistorted", "True"),
                    ("bgpic.use_camera_clip", "False"),
                    ("cam.show_background_images", "True"),
                ],
                returns: &[], raises: &[], control_flow: &["for x in cam.background_images", "if x.source == 'MOVIE_CLIP'", "break", "if not bgpic", "if check_camera_has_distortion(clip.tracking.camera)"],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
        ] },
    MethodDef { name: "CLIP_camera_for_clip", args: &["context", "clip"], decorators: &[],
        doc: "", return_annotation: "",
        calls: &[],
        layout: &[],
        checks: &[
            ("if", "ob.type == 'CAMERA'"),
            ("ob.type", "Eq 'CAMERA'"),
            ("if", "con.type == 'CAMERA_SOLVER'"),
            ("con.type", "Eq 'CAMERA_SOLVER'"),
            ("if", "cur_clip == clip"),
            ("cur_clip", "Eq clip"),
        ], assignments: &[
            ("scene", "context.scene"),
            ("camera", "scene.camera"),
            ("for ob", "scene.objects"),
            ("for con", "ob.constraints"),
            ("cur_clip", "scene.active_clip if con.use_active_clip else con.clip"),
        ],
        returns: &["ob", "camera"], raises: &[], control_flow: &["for ob in scene.objects", "if ob.type == 'CAMERA'", "for con in ob.constraints", "if con.type == 'CAMERA_SOLVER'", "if cur_clip == clip"],
        other_statements: &[],
        nested_functions: &[],
        nested_methods: &[] },
    MethodDef { name: "CLIP_track_view_selected", args: &["sc", "track"], decorators: &[],
        doc: "", return_annotation: "",
        calls: &[],
        layout: &[],
        checks: &[("if", "track.select_anchor"), ("if", "sc.show_marker_pattern and track.select_pattern"), ("if", "sc.show_marker_search and track.select_search")], assignments: &[],
        returns: &["True", "True", "True", "False"], raises: &[], control_flow: &["if track.select_anchor", "if sc.show_marker_pattern and track.select_pattern", "if sc.show_marker_search and track.select_search"],
        other_statements: &[],
        nested_functions: &[],
        nested_methods: &[] },
    MethodDef { name: "CLIP_default_settings_from_track", args: &["clip", "track", "framenr"], decorators: &[],
        doc: "", return_annotation: "",
        calls: &[
            "track.markers.find_frame(framenr, exact=False)",
            "Vector(pattern_bb[1])",
            "Vector(pattern_bb[0])",
            "int(max(pattern[0], pattern[1]))",
            "max(pattern[0], pattern[1])",
            "int(max(search[0], search[1]))",
            "max(search[0], search[1])",
        ],
        layout: &[],
        checks: &[], assignments: &[
            ("settings", "clip.tracking.settings"),
            ("width", "clip.size[0]"),
            ("height", "clip.size[1]"),
            ("marker", "track.markers.find_frame(framenr, exact=False)"),
            ("pattern_bb", "marker.pattern_bound_box"),
            ("pattern", "Vector(pattern_bb[1]) - Vector(pattern_bb[0])"),
            ("search", "marker.search_max - marker.search_min"),
            ("pattern[0]", "pattern[0] * width"),
            ("pattern[1]", "pattern[1] * height"),
            ("search[0]", "search[0] * width"),
            ("search[1]", "search[1] * height"),
            ("settings.default_correlation_min", "track.correlation_min"),
            ("settings.default_pattern_size", "int(max(pattern[0], pattern[1]))"),
            ("settings.default_search_size", "int(max(search[0], search[1]))"),
            ("settings.default_frames_limit", "track.frames_limit"),
            ("settings.default_pattern_match", "track.pattern_match"),
            ("settings.default_margin", "track.margin"),
            ("settings.default_motion_model", "track.motion_model"),
            ("settings.use_default_brute", "track.use_brute"),
            ("settings.use_default_normalization", "track.use_normalization"),
            ("settings.use_default_mask", "track.use_mask"),
            ("settings.use_default_red_channel", "track.use_red_channel"),
            ("settings.use_default_green_channel", "track.use_green_channel"),
            ("settings.use_default_blue_channel", "track.use_blue_channel"),
            ("settings.default_weight", "track.weight"),
        ],
        returns: &[], raises: &[], control_flow: &[],
        other_statements: &[],
        nested_functions: &[],
        nested_methods: &[] },
];
pub const REGISTERED_CLASSES: &[&str] = &[
    "CLIP_OT_bundles_to_mesh",
    "CLIP_OT_constraint_to_fcurve",
    "CLIP_OT_delete_proxy",
    "CLIP_OT_filter_tracks",
    "CLIP_OT_set_active_clip",
    "CLIP_OT_set_viewport_background",
    "CLIP_OT_setup_tracking_scene",
    "CLIP_OT_track_settings_as_default",
    "CLIP_OT_track_settings_to_track",
    "CLIP_OT_track_to_empty",
];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[
    ("classes", concat!("(CLIP_OT_bundles_to_mesh, CLIP_OT_constraint_to_fcurve, CLIP_OT_delete_proxy, CLIP_OT_filter_tracks, ", "CLIP_OT_set_active_clip, CLIP_OT_set_viewport_background, CLIP_OT_setup_tracking_scene, ", "CLIP_OT_track_settings_as_default, CLIP_OT_track_settings_to_track, CLIP_OT_track_to_empty)")),
];
pub const MODULE_ASSIGNMENTS: &[(&str, &str)] = &[
    ("classes", concat!("(CLIP_OT_bundles_to_mesh, CLIP_OT_constraint_to_fcurve, CLIP_OT_delete_proxy, CLIP_OT_filter_tracks, ", "CLIP_OT_set_active_clip, CLIP_OT_set_viewport_background, CLIP_OT_setup_tracking_scene, ", "CLIP_OT_track_settings_as_default, CLIP_OT_track_settings_to_track, CLIP_OT_track_to_empty)")),
];
pub const SCRIPT_CALLS: &[&str] = &[];
pub const TOP_LEVEL: &[(&str, &str)] = &[
    ("import", "import bpy"),
    ("import", "from bpy.types import Operator"),
    ("import", "from bpy.props import FloatProperty"),
    ("import", "from mathutils import Vector, Matrix"),
    ("import", "from bpy.app.translations import pgettext_rpt as rpt_"),
    ("function", "CLIP_spaces_walk"),
    ("function", "CLIP_set_viewport_background"),
    ("function", "CLIP_camera_for_clip"),
    ("function", "CLIP_track_view_selected"),
    ("function", "CLIP_default_settings_from_track"),
    ("class", "CLIP_OT_filter_tracks"),
    ("class", "CLIP_OT_set_active_clip"),
    ("class", "CLIP_OT_track_to_empty"),
    ("class", "CLIP_OT_bundles_to_mesh"),
    ("class", "CLIP_OT_delete_proxy"),
    ("class", "CLIP_OT_set_viewport_background"),
    ("class", "CLIP_OT_constraint_to_fcurve"),
    ("class", "CLIP_OT_setup_tracking_scene"),
    ("class", "CLIP_OT_track_settings_as_default"),
    ("class", "CLIP_OT_track_settings_to_track"),
    ("assign", "classes"),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 10); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 5); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "CLIP_OT_filter_tracks"); assert!(class_by_name("CLIP_OT_filter_tracks").is_some()); }
    #[test] fn last_class() { assert_eq!(CLASSES[CLASSES.len() - 1].name, "CLIP_OT_track_settings_to_track"); }
    #[test] fn first_function() { assert_eq!(FUNCTIONS[0].name, "CLIP_spaces_walk"); assert!(function_by_name("CLIP_spaces_walk").is_some()); }
    #[test] fn last_function() { assert_eq!(FUNCTIONS[FUNCTIONS.len() - 1].name, "CLIP_default_settings_from_track"); }
    #[test] fn idname_lookup() { assert_eq!(class_by_idname("clip.filter_tracks").map(|c| c.name), Some("CLIP_OT_filter_tracks")); assert_eq!(operator_idnames().len(), 10); }
    #[test] fn layout_count() { assert_eq!(layout_node_count(), 0); }
    #[test] fn property_count_matches() { assert_eq!(property_count(), 1); }
    #[test] fn method_count_matches() { assert_eq!(method_count(), 53); }
    #[test] fn registered_count() { assert_eq!(REGISTERED_CLASSES.len(), 10); }
    #[test] fn constants_count() { assert_eq!(CONSTANTS.len(), 1); }
    #[test] fn module_assignments_count() { assert_eq!(MODULE_ASSIGNMENTS.len(), 1); }
    #[test] fn script_calls_count() { assert_eq!(SCRIPT_CALLS.len(), 0); }
    #[test] fn top_level_count() { assert_eq!(TOP_LEVEL.len(), 21); assert_eq!(top_level_kinds().len(), 21); }
    #[test] fn apply_assignments() { let mut host = std::collections::HashMap::new(); assert_eq!(apply_module_assignments(&mut host), 1); assert!(host.len() <= 1); }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
    #[test] fn original_identity() { assert_eq!(ORIGINAL_PATH, "scripts/startup/bl_operators/clip.py"); assert_eq!(ORIGINAL_LINES, 1034); }
    #[test] fn status_written() { assert!(STATUS.starts_with("written")); }
}
