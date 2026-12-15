//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_operators/image_as_planes.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order, with full call arguments), poll comparisons and call
//! sequences are preserved as data over local stand-in types; no Blender
//! host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_operators/image_as_planes.py";
pub const ORIGINAL_LINES: u32 = 1218;
pub const STATUS: &str = "written-partial: bpy runtime/host objects, RNA registration and operator execution not modelled; registration/property/layout/call/check/assignment tables extracted in full as data over stand-ins";
pub const MODULE_DOC: &str = "";
pub const IMPORTS: &[&str] = &["collections: namedtuple", "bpy", "bpy.types: Operator", "bpy.props: StringProperty, BoolProperty, EnumProperty, FloatProperty, CollectionProperty", "bpy.app.translations: pgettext_rpt as rpt_, contexts as i18n_contexts", "mathutils: Vector", "bpy_extras.object_utils: AddObjectHelper, world_to_camera_view", "bpy_extras.io_utils: ImportHelper", "find_image_sequences: itertools: count", "find_image_sequences: re", "load_images: os", "load_images: itertools: repeat", "load_images: bpy_extras.image_utils: load_image", "IMAGE_OT_import_as_mesh_planes.align_plane: math: pi"];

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

/// A method/function: signature, call sequence, layout tree, poll-style
/// comparisons, assignments and the control-flow constructs it uses.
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
}

pub fn class_by_name(name: &str) -> Option<&'static ClassDef> {
    CLASSES.iter().find(|c| c.name == name)
}

pub fn class_by_idname(idname: &str) -> Option<&'static ClassDef> {
    CLASSES.iter().find(|c| !c.bl_idname.is_empty() && c.bl_idname == idname)
}

pub fn classes_in_space(space_type: &str) -> Vec<&'static ClassDef> {
    CLASSES.iter().filter(|c| c.bl_space_type == space_type).collect()
}

pub fn classes_with_option(option: &str) -> Vec<&'static ClassDef> {
    CLASSES.iter().filter(|c| c.bl_options.contains(&option)).collect()
}

/// Every non-empty operator/panel/menu idname declared by a class.
pub fn operator_idnames() -> Vec<&'static str> {
    CLASSES.iter().map(|c| c.bl_idname).filter(|s| !s.is_empty()).collect()
}

pub fn property_by_name<'a>(class: &'a ClassDef, name: &str) -> Option<&'a PropertyDef> {
    class.properties.iter().find(|p| p.name == name)
}

/// All methods (class methods and free functions, incl. nested) with `name`.
pub fn methods_named(name: &str) -> Vec<&'static MethodDef> {
    fn walk<'a>(m: &'a MethodDef, name: &str, out: &mut Vec<&'a MethodDef>) {
        if m.name == name { out.push(m); }
        for n in m.nested_methods { walk(n, name, out); }
    }
    let mut out = Vec::new();
    for class in CLASSES { for m in class.methods { walk(m, name, &mut out); } }
    for m in FUNCTIONS { walk(m, name, &mut out); }
    out
}

/// Full call expressions containing `needle`, across every method/function.
pub fn calls_containing(needle: &str) -> Vec<&'static str> {
    fn walk(m: &MethodDef, needle: &str, out: &mut Vec<&'static str>) {
        for c in m.calls { if c.contains(needle) { out.push(c); } }
        for n in m.nested_methods { walk(n, needle, out); }
    }
    let mut out = Vec::new();
    for class in CLASSES { for m in class.methods { walk(m, needle, &mut out); } }
    for m in FUNCTIONS { walk(m, needle, &mut out); }
    out
}

fn method_layout_count(m: &MethodDef) -> usize {
    m.layout.len() + m.nested_methods.iter().map(method_layout_count).sum::<usize>()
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

/// Every operator idname referenced from any layout tree, in order.
pub fn layout_operator_targets() -> Vec<&'static str> {
    let mut out = Vec::new();
    for class in CLASSES {
        for method in class.methods {
            collect_layout_operators(method, &mut out);
        }
    }
    for method in FUNCTIONS {
        collect_layout_operators(method, &mut out);
    }
    out
}

pub fn layout_node_count() -> usize {
    CLASSES.iter().flat_map(|c| c.methods.iter()).map(method_layout_count).sum::<usize>()
        + FUNCTIONS.iter().map(method_layout_count).sum::<usize>()
}

pub fn property_count() -> usize {
    CLASSES.iter().map(|c| c.properties.len()).sum()
}

pub fn method_count() -> usize {
    CLASSES.iter().map(|c| c.methods.len()).sum::<usize>() + FUNCTIONS.len()
}


pub const CLASSES: &[ClassDef] = &[
    ClassDef {
        name: "MaterialProperties_MixIn", bases: &[], decorators: &[],
        keywords: &[],
        doc: "",
        bl_idname: "", bl_label: "", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("shader: EnumProperty(name='Shader', items=(('PRINCIPLED', 'Principled', 'Principled shader'), ('SHADELESS', 'Shadeless', 'Only visible to camera and reflections'), ('EMISSION', 'Emission', 'Emission shader')), default='PRINCIPLED', description='Node shader to use')", ""), ("emit_strength: FloatProperty(name='Emission Strength', min=0.0, default=1.0, soft_max=10.0, step=100, description='Strength of emission')", ""), ("use_transparency: BoolProperty(name='Use Alpha', default=True, description='Use alpha channel for transparency')", ""), ("render_method: EnumProperty(name='Render Method', items=(('DITHERED', 'Dithered', 'Allows for grayscale hashed transparency, and compatible with render passes and ray-tracing. Also known as deferred rendering.'), ('BLENDED', 'Blended', 'Allows for colored transparency, but incompatible with render passes and ray-tracing. Also known as forward rendering.')))", ""), ("use_backface_culling: BoolProperty(name='Backface Culling', default=False, description='Use backface culling to hide the back side of faces')", ""), ("show_transparent_back: BoolProperty(name='Show Backface', default=True, description='Render multiple transparent layers (may introduce transparency sorting problems)')", ""), ("overwrite_material: BoolProperty(name='Overwrite Material', default=True, description='Overwrite existing material with the same name')", "")],
        properties: &[
            PropertyDef { name: "shader", kind: "EnumProperty", args: &[("name", "'Shader'"), ("items", "(('PRINCIPLED', 'Principled', 'Principled shader'), ('SHADELESS', 'Shadeless', 'Only visible to camera and reflections'), ('EMISSION', 'Emission', 'Emission shader'))"), ("default", "'PRINCIPLED'"), ("description", "'Node shader to use'")] },
            PropertyDef { name: "emit_strength", kind: "FloatProperty", args: &[("name", "'Emission Strength'"), ("min", "0.0"), ("default", "1.0"), ("soft_max", "10.0"), ("step", "100"), ("description", "'Strength of emission'")] },
            PropertyDef { name: "use_transparency", kind: "BoolProperty", args: &[("name", "'Use Alpha'"), ("default", "True"), ("description", "'Use alpha channel for transparency'")] },
            PropertyDef { name: "render_method", kind: "EnumProperty", args: &[("name", "'Render Method'"), ("items", "(('DITHERED', 'Dithered', 'Allows for grayscale hashed transparency, and compatible with render passes and ray-tracing. Also known as deferred rendering.'), ('BLENDED', 'Blended', 'Allows for colored transparency, but incompatible with render passes and ray-tracing. Also known as forward rendering.'))")] },
            PropertyDef { name: "use_backface_culling", kind: "BoolProperty", args: &[("name", "'Backface Culling'"), ("default", "False"), ("description", "'Use backface culling to hide the back side of faces'")] },
            PropertyDef { name: "show_transparent_back", kind: "BoolProperty", args: &[("name", "'Show Backface'"), ("default", "True"), ("description", "'Render multiple transparent layers (may introduce transparency sorting problems)'")] },
            PropertyDef { name: "overwrite_material", kind: "BoolProperty", args: &[("name", "'Overwrite Material'"), ("default", "True"), ("description", "'Overwrite existing material with the same name'")] },
        ],
        methods: &[
        MethodDef { name: "draw_material_config", args: &["self", "context"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["layout.panel('import_image_plane_material', default_closed=False)", "header.label(text='Material')", "body.prop(self, 'shader')", "body.prop(self, 'emit_strength')", "body.prop(self, 'render_method')", "body.prop(self, 'show_transparent_back')", "body.prop(self, 'use_backface_culling')", "body.label(text=rpt_('{:s} is not supported').format(engine), icon='STATUS_ERROR')", "rpt_('{:s} is not supported').format(engine)", "rpt_('{:s} is not supported')", "body.prop(self, 'overwrite_material')"],
            layout: &[
                LayoutNode { kind: "panel", receiver: "layout", target: "import_image_plane_material", text: "", icon: "", args: "'import_image_plane_material', default_closed=False" },
                LayoutNode { kind: "label", receiver: "header", target: "", text: "Material", icon: "", args: "text='Material'" },
                LayoutNode { kind: "prop", receiver: "body", target: "shader", text: "", icon: "", args: "self, 'shader'" },
                LayoutNode { kind: "prop", receiver: "body", target: "emit_strength", text: "", icon: "", args: "self, 'emit_strength'" },
                LayoutNode { kind: "prop", receiver: "body", target: "render_method", text: "", icon: "", args: "self, 'render_method'" },
                LayoutNode { kind: "prop", receiver: "body", target: "show_transparent_back", text: "", icon: "", args: "self, 'show_transparent_back'" },
                LayoutNode { kind: "prop", receiver: "body", target: "use_backface_culling", text: "", icon: "", args: "self, 'use_backface_culling'" },
                LayoutNode { kind: "label", receiver: "body", target: "", text: "rpt_('{:s} is not supported').format(engine)", icon: "STATUS_ERROR", args: "text=rpt_('{:s} is not supported').format(engine), icon='STATUS_ERROR'" },
                LayoutNode { kind: "prop", receiver: "body", target: "overwrite_material", text: "", icon: "", args: "self, 'overwrite_material'" },
            ],
            checks: &[("if", "body"), ("if", "self.shader == 'EMISSION'"), ("if", "self.render_method == 'BLENDED'"), ("if", "engine not in COMPATIBLE_ENGINES")], assignments: &[("layout", "self.layout"), ("(header, body)", "layout.panel('import_image_plane_material', default_closed=False)"), ("engine", "context.scene.render.engine")],
            returns: &[], raises: &[], control_flow: &["if body", "if self.shader == 'EMISSION'", "if self.render_method == 'BLENDED'", "if engine not in COMPATIBLE_ENGINES"],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "TextureProperties_MixIn", bases: &[], decorators: &[],
        keywords: &[],
        doc: "",
        bl_idname: "", bl_label: "", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("interpolation: EnumProperty(name='Interpolation', items=(('Linear', 'Linear', 'Linear interpolation'), ('Closest', 'Closest', 'No interpolation (sample closest texel)'), ('Cubic', 'Cubic', 'Cubic interpolation'), ('Smart', 'Smart', 'Bicubic when magnifying, else bilinear (OSL only)')), default='Linear', description='Texture interpolation')", ""), ("extension: EnumProperty(name='Extension', translation_context=i18n_contexts.id_image, items=(('CLIP', 'Clip', 'Clip to image size and set exterior pixels as transparent'), ('EXTEND', 'Extend', 'Extend by repeating edge pixels of the image'), ('REPEAT', 'Repeat', 'Cause the image to repeat horizontally and vertically')), default='CLIP', description='How the image is extrapolated past its original bounds')", ""), ("_ImageUser_use_auto_refresh", "bpy.types.ImageUser.bl_rna.properties['use_auto_refresh']"), ("use_auto_refresh: BoolProperty(name=_ImageUser_use_auto_refresh.name, default=True, description=_ImageUser_use_auto_refresh.description)", ""), ("relative: BoolProperty(name='Relative Paths', default=True, description='Use relative file paths')", "")],
        properties: &[
            PropertyDef { name: "interpolation", kind: "EnumProperty", args: &[("name", "'Interpolation'"), ("items", "(('Linear', 'Linear', 'Linear interpolation'), ('Closest', 'Closest', 'No interpolation (sample closest texel)'), ('Cubic', 'Cubic', 'Cubic interpolation'), ('Smart', 'Smart', 'Bicubic when magnifying, else bilinear (OSL only)'))"), ("default", "'Linear'"), ("description", "'Texture interpolation'")] },
            PropertyDef { name: "extension", kind: "EnumProperty", args: &[("name", "'Extension'"), ("translation_context", "i18n_contexts.id_image"), ("items", "(('CLIP', 'Clip', 'Clip to image size and set exterior pixels as transparent'), ('EXTEND', 'Extend', 'Extend by repeating edge pixels of the image'), ('REPEAT', 'Repeat', 'Cause the image to repeat horizontally and vertically'))"), ("default", "'CLIP'"), ("description", "'How the image is extrapolated past its original bounds'")] },
            PropertyDef { name: "use_auto_refresh", kind: "BoolProperty", args: &[("name", "_ImageUser_use_auto_refresh.name"), ("default", "True"), ("description", "_ImageUser_use_auto_refresh.description")] },
            PropertyDef { name: "relative", kind: "BoolProperty", args: &[("name", "'Relative Paths'"), ("default", "True"), ("description", "'Use relative file paths'")] },
        ],
        methods: &[
        MethodDef { name: "draw_texture_config", args: &["self", "context"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["layout.panel('import_image_plane_texture', default_closed=False)", "header.label(text='Texture')", "body.prop(self, 'interpolation')", "body.prop(self, 'extension')", "body.row(align=False, heading='Alpha')", "row.prop(self, 'use_transparency', text='')", "body.prop(self, 'use_auto_refresh')"],
            layout: &[
                LayoutNode { kind: "panel", receiver: "layout", target: "import_image_plane_texture", text: "", icon: "", args: "'import_image_plane_texture', default_closed=False" },
                LayoutNode { kind: "label", receiver: "header", target: "", text: "Texture", icon: "", args: "text='Texture'" },
                LayoutNode { kind: "prop", receiver: "body", target: "interpolation", text: "", icon: "", args: "self, 'interpolation'" },
                LayoutNode { kind: "prop", receiver: "body", target: "extension", text: "", icon: "", args: "self, 'extension'" },
                LayoutNode { kind: "row", receiver: "body", target: "", text: "", icon: "", args: "align=False, heading='Alpha'" },
                LayoutNode { kind: "prop", receiver: "row", target: "use_transparency", text: "''", icon: "", args: "self, 'use_transparency', text=''" },
                LayoutNode { kind: "prop", receiver: "body", target: "use_auto_refresh", text: "", icon: "", args: "self, 'use_auto_refresh'" },
            ],
            checks: &[("if", "body")], assignments: &[("layout", "self.layout"), ("(header, body)", "layout.panel('import_image_plane_texture', default_closed=False)"), ("row", "body.row(align=False, heading='Alpha')")],
            returns: &[], raises: &[], control_flow: &["if body"],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "IMAGE_OT_import_as_mesh_planes", bases: &["AddObjectHelper", "ImportHelper", "MaterialProperties_MixIn", "TextureProperties_MixIn", "Operator"], decorators: &[],
        keywords: &[],
        doc: "Create mesh plane(s) from image files with the appropriate aspect ratio",
        bl_idname: "image.import_as_mesh_planes", bl_label: "Import Images as Planes", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["PRESET", "REGISTER", "UNDO"],
        attrs: &[("__doc__", "Create mesh plane(s) from image files with the appropriate aspect ratio"), ("bl_idname", "'image.import_as_mesh_planes'"), ("bl_label", "'Import Images as Planes'"), ("bl_options", "{'REGISTER', 'PRESET', 'UNDO'}"), ("files: CollectionProperty(type=bpy.types.OperatorFileListElement, options={'HIDDEN', 'SKIP_SAVE'})", ""), ("directory: StringProperty(maxlen=1024, subtype='FILE_PATH', options={'HIDDEN', 'SKIP_SAVE'})", ""), ("filter_image: BoolProperty(default=True, options={'HIDDEN', 'SKIP_SAVE'})", ""), ("filter_movie: BoolProperty(default=True, options={'HIDDEN', 'SKIP_SAVE'})", ""), ("filter_folder: BoolProperty(default=True, options={'HIDDEN', 'SKIP_SAVE'})", ""), ("force_reload: BoolProperty(name='Force Reload', default=False, description='Force reload the image if it is already opened elsewhere in Blender')", ""), ("image_sequence: BoolProperty(name='Detect Image Sequences', default=False, description='Import sequentially numbered images as an animated image sequence instead of separate planes')", ""), ("axis_id_to_vector", "{'+X': Vector((1.0, 0.0, 0.0)), '+Y': Vector((0.0, 1.0, 0.0)), '+Z': Vector((0.0, 0.0, 1.0)), '-X': Vector((-1.0, 0.0, 0.0)), '-Y': Vector((0.0, -1.0, 0.0)), '-Z': Vector((0.0, 0.0, -1.0))}"), ("offset: BoolProperty(name='Offset Planes', default=True, description='Offset planes from each other. If disabled, multiple planes will be created at the same location')", ""), ("offset_axis: EnumProperty(name='Offset Direction', default='+X', items=(('+X', '+X', 'Side by Side to the Left'), ('+Y', '+Y', 'Side by Side, Downward'), ('+Z', '+Z', 'Stacked Above'), ('-X', '-X', 'Side by Side to the Right'), ('-Y', '-Y', 'Side by Side, Upward'), ('-Z', '-Z', 'Stacked Below')), description=\"How planes are oriented relative to each others' local axis\")", ""), ("offset_amount: FloatProperty(name='Offset Distance', soft_min=0, default=0.1, description='Set distance between each plane', subtype='DISTANCE', unit='LENGTH')", ""), ("AXIS_MODES", "(('+X', '+X', 'Facing positive X'), ('+Y', '+Y', 'Facing positive Y'), ('+Z', '+Z', 'Facing positive Z'), ('-X', '-X', 'Facing negative X'), ('-Y', '-Y', 'Facing negative Y'), ('-Z', '-Z', 'Facing negative Z'), ('CAM', 'Face Camera', 'Facing camera'), ('CAM_AX', \"Camera's Main Axis\", \"Facing the camera's dominant axis\"))"), ("align_axis: EnumProperty(name='Align', default='CAM_AX', items=AXIS_MODES, description='How to align the planes')", ""), ("prev_align_axis: EnumProperty(items=AXIS_MODES + (('NONE', '', ''),), default='NONE', options={'HIDDEN', 'SKIP_SAVE'})", ""), ("align_track: BoolProperty(name='Track Camera', default=False, description='Add a constraint to make the planes track the camera')", ""), ("size_mode: EnumProperty(name='Size Mode', default='ABSOLUTE', items=(('ABSOLUTE', 'Absolute', 'Use absolute size'), ('CAMERA', 'Scale to Camera Frame', 'Scale to fit or fill the camera frame'), ('DPI', 'Pixels per Inch', 'Scale based on pixels per inch'), ('DPBU', 'Pixels per Blender Unit', 'Scale based on pixels per Blender Unit')), update=update_size_mode, description='Method for computing the plane size')", ""), ("fill_mode: EnumProperty(name='Scale', default='FILL', items=(('FILL', 'Fill', 'Fill camera frame, spilling outside the frame'), ('FIT', 'Fit', 'Fit entire image within the camera frame')), description='Method to scale the plane with the camera frame')", ""), ("height: FloatProperty(name='Height', description='Height of the created plane', default=1.0, min=0.001, soft_min=0.001, subtype='DISTANCE', unit='LENGTH')", ""), ("factor: FloatProperty(name='Definition', min=1.0, default=600.0, description='Number of pixels per inch or Blender Unit')", "")],
        properties: &[
            PropertyDef { name: "files", kind: "CollectionProperty", args: &[("type", "bpy.types.OperatorFileListElement"), ("options", "{'HIDDEN', 'SKIP_SAVE'}")] },
            PropertyDef { name: "directory", kind: "StringProperty", args: &[("maxlen", "1024"), ("subtype", "'FILE_PATH'"), ("options", "{'HIDDEN', 'SKIP_SAVE'}")] },
            PropertyDef { name: "filter_image", kind: "BoolProperty", args: &[("default", "True"), ("options", "{'HIDDEN', 'SKIP_SAVE'}")] },
            PropertyDef { name: "filter_movie", kind: "BoolProperty", args: &[("default", "True"), ("options", "{'HIDDEN', 'SKIP_SAVE'}")] },
            PropertyDef { name: "filter_folder", kind: "BoolProperty", args: &[("default", "True"), ("options", "{'HIDDEN', 'SKIP_SAVE'}")] },
            PropertyDef { name: "force_reload", kind: "BoolProperty", args: &[("name", "'Force Reload'"), ("default", "False"), ("description", "'Force reload the image if it is already opened elsewhere in Blender'")] },
            PropertyDef { name: "image_sequence", kind: "BoolProperty", args: &[("name", "'Detect Image Sequences'"), ("default", "False"), ("description", "'Import sequentially numbered images as an animated image sequence instead of separate planes'")] },
            PropertyDef { name: "offset", kind: "BoolProperty", args: &[("name", "'Offset Planes'"), ("default", "True"), ("description", "'Offset planes from each other. If disabled, multiple planes will be created at the same location'")] },
            PropertyDef { name: "offset_axis", kind: "EnumProperty", args: &[("name", "'Offset Direction'"), ("default", "'+X'"), ("items", "(('+X', '+X', 'Side by Side to the Left'), ('+Y', '+Y', 'Side by Side, Downward'), ('+Z', '+Z', 'Stacked Above'), ('-X', '-X', 'Side by Side to the Right'), ('-Y', '-Y', 'Side by Side, Upward'), ('-Z', '-Z', 'Stacked Below'))"), ("description", "\"How planes are oriented relative to each others' local axis\"")] },
            PropertyDef { name: "offset_amount", kind: "FloatProperty", args: &[("name", "'Offset Distance'"), ("soft_min", "0"), ("default", "0.1"), ("description", "'Set distance between each plane'"), ("subtype", "'DISTANCE'"), ("unit", "'LENGTH'")] },
            PropertyDef { name: "align_axis", kind: "EnumProperty", args: &[("name", "'Align'"), ("default", "'CAM_AX'"), ("items", "AXIS_MODES"), ("description", "'How to align the planes'")] },
            PropertyDef { name: "prev_align_axis", kind: "EnumProperty", args: &[("items", "AXIS_MODES + (('NONE', '', ''),)"), ("default", "'NONE'"), ("options", "{'HIDDEN', 'SKIP_SAVE'}")] },
            PropertyDef { name: "align_track", kind: "BoolProperty", args: &[("name", "'Track Camera'"), ("default", "False"), ("description", "'Add a constraint to make the planes track the camera'")] },
            PropertyDef { name: "size_mode", kind: "EnumProperty", args: &[("name", "'Size Mode'"), ("default", "'ABSOLUTE'"), ("items", "(('ABSOLUTE', 'Absolute', 'Use absolute size'), ('CAMERA', 'Scale to Camera Frame', 'Scale to fit or fill the camera frame'), ('DPI', 'Pixels per Inch', 'Scale based on pixels per inch'), ('DPBU', 'Pixels per Blender Unit', 'Scale based on pixels per Blender Unit'))"), ("update", "update_size_mode"), ("description", "'Method for computing the plane size'")] },
            PropertyDef { name: "fill_mode", kind: "EnumProperty", args: &[("name", "'Scale'"), ("default", "'FILL'"), ("items", "(('FILL', 'Fill', 'Fill camera frame, spilling outside the frame'), ('FIT', 'Fit', 'Fit entire image within the camera frame'))"), ("description", "'Method to scale the plane with the camera frame'")] },
            PropertyDef { name: "height", kind: "FloatProperty", args: &[("name", "'Height'"), ("description", "'Height of the created plane'"), ("default", "1.0"), ("min", "0.001"), ("soft_min", "0.001"), ("subtype", "'DISTANCE'"), ("unit", "'LENGTH'")] },
            PropertyDef { name: "factor", kind: "FloatProperty", args: &[("name", "'Definition'"), ("min", "1.0"), ("default", "600.0"), ("description", "'Number of pixels per inch or Blender Unit'")] },
        ],
        methods: &[
        MethodDef { name: "update_size_mode", args: &["self", "_context"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &[],
            layout: &[],
            checks: &[("if", "self.size_mode == 'CAMERA'"), ("if", "self.prev_align_axis != 'NONE'")], assignments: &[("self.prev_align_axis", "self.align_axis"), ("self.align_axis", "'CAM'"), ("self.align_axis", "self.prev_align_axis"), ("self.prev_align_axis", "'NONE'")],
            returns: &[], raises: &[], control_flow: &["if self.size_mode == 'CAMERA'", "if self.prev_align_axis != 'NONE'"],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "draw_import_config", args: &["self", "_context"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["layout.panel('import_image_plane_options', default_closed=False)", "header.label(text='Options')", "body.row()", "row.prop(self, 'relative')", "body.prop(self, 'force_reload')", "body.prop(self, 'image_sequence')"],
            layout: &[
                LayoutNode { kind: "panel", receiver: "layout", target: "import_image_plane_options", text: "", icon: "", args: "'import_image_plane_options', default_closed=False" },
                LayoutNode { kind: "label", receiver: "header", target: "", text: "Options", icon: "", args: "text='Options'" },
                LayoutNode { kind: "row", receiver: "body", target: "", text: "", icon: "", args: "" },
                LayoutNode { kind: "set:active", receiver: "row", target: "active", text: "", icon: "", args: "bpy.data.is_saved" },
                LayoutNode { kind: "prop", receiver: "row", target: "relative", text: "", icon: "", args: "self, 'relative'" },
                LayoutNode { kind: "prop", receiver: "body", target: "force_reload", text: "", icon: "", args: "self, 'force_reload'" },
                LayoutNode { kind: "prop", receiver: "body", target: "image_sequence", text: "", icon: "", args: "self, 'image_sequence'" },
            ],
            checks: &[("if", "body")], assignments: &[("layout", "self.layout"), ("(header, body)", "layout.panel('import_image_plane_options', default_closed=False)"), ("row", "body.row()"), ("row.active", "bpy.data.is_saved")],
            returns: &[], raises: &[], control_flow: &["if body"],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "draw_spatial_config", args: &["self", "_context"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["layout.panel('import_image_plane_transform', default_closed=False)", "header.label(text='Transform')", "body.prop(self, 'size_mode')", "body.prop(self, 'height')", "body.prop(self, 'fill_mode')", "body.prop(self, 'factor')", "body.row()", "row.prop(self, 'align_axis')", "body.prop(self, 'align_track')", "body.prop(self, 'offset')", "body.column()", "col.prop(self, 'offset_axis')", "col.prop(self, 'offset_amount', text='Distance')"],
            layout: &[
                LayoutNode { kind: "panel", receiver: "layout", target: "import_image_plane_transform", text: "", icon: "", args: "'import_image_plane_transform', default_closed=False" },
                LayoutNode { kind: "label", receiver: "header", target: "", text: "Transform", icon: "", args: "text='Transform'" },
                LayoutNode { kind: "prop", receiver: "body", target: "size_mode", text: "", icon: "", args: "self, 'size_mode'" },
                LayoutNode { kind: "prop", receiver: "body", target: "height", text: "", icon: "", args: "self, 'height'" },
                LayoutNode { kind: "prop", receiver: "body", target: "fill_mode", text: "", icon: "", args: "self, 'fill_mode'" },
                LayoutNode { kind: "prop", receiver: "body", target: "factor", text: "", icon: "", args: "self, 'factor'" },
                LayoutNode { kind: "row", receiver: "body", target: "", text: "", icon: "", args: "" },
                LayoutNode { kind: "set:enabled", receiver: "row", target: "enabled", text: "", icon: "", args: "'CAM' not in self.size_mode" },
                LayoutNode { kind: "prop", receiver: "row", target: "align_axis", text: "", icon: "", args: "self, 'align_axis'" },
                LayoutNode { kind: "prop", receiver: "body", target: "align_track", text: "", icon: "", args: "self, 'align_track'" },
                LayoutNode { kind: "prop", receiver: "body", target: "offset", text: "", icon: "", args: "self, 'offset'" },
                LayoutNode { kind: "column", receiver: "body", target: "", text: "", icon: "", args: "" },
                LayoutNode { kind: "set:enabled", receiver: "col", target: "enabled", text: "", icon: "", args: "self.offset" },
                LayoutNode { kind: "prop", receiver: "col", target: "offset_axis", text: "", icon: "", args: "self, 'offset_axis'" },
                LayoutNode { kind: "prop", receiver: "col", target: "offset_amount", text: "Distance", icon: "", args: "self, 'offset_amount', text='Distance'" },
            ],
            checks: &[("if", "body"), ("if", "self.size_mode == 'ABSOLUTE'"), ("if", "self.size_mode == 'CAMERA'"), ("if", "'CAM' in self.align_axis")], assignments: &[("layout", "self.layout"), ("(header, body)", "layout.panel('import_image_plane_transform', default_closed=False)"), ("row", "body.row()"), ("row.enabled", "'CAM' not in self.size_mode"), ("col", "body.column()"), ("col.enabled", "self.offset")],
            returns: &[], raises: &[], control_flow: &["if body", "if self.size_mode == 'ABSOLUTE'", "if self.size_mode == 'CAMERA'", "if 'CAM' in self.align_axis"],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["self.draw_import_config(context)", "MaterialProperties_MixIn.draw_material_config(self, context)", "TextureProperties_MixIn.draw_texture_config(self, context)", "self.draw_spatial_config(context)"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "use_property_split", text: "", icon: "", args: "True" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True")],
            returns: &[], raises: &[], control_flow: &[],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "invoke", args: &["self", "context", "_event"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["self.report({'ERROR'}, rpt_('Cannot generate materials for unknown {:s} render engine').format(engine))", "rpt_('Cannot generate materials for unknown {:s} render engine').format(engine)", "rpt_('Cannot generate materials for unknown {:s} render engine')", "self.report({'WARNING'}, rpt_(\"Generating Cycles/EEVEE compatible material, but won't be visible with {:s} engine\").format(engine))", "rpt_(\"Generating Cycles/EEVEE compatible material, but won't be visible with {:s} engine\").format(engine)", "rpt_(\"Generating Cycles/EEVEE compatible material, but won't be visible with {:s} engine\")", "self.invoke_popup(context)"],
            layout: &[],
            checks: &[("if", "engine not in COMPATIBLE_ENGINES"), ("if", "engine == 'BLENDER_WORKBENCH'")], assignments: &[("engine", "context.scene.render.engine")],
            returns: &["{'CANCELLED'}", "self.invoke_popup(context)"], raises: &[], control_flow: &["if engine not in COMPATIBLE_ENGINES", "if engine == 'BLENDER_WORKBENCH'"],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["bpy.ops.object.mode_set(mode='OBJECT')", "self.import_images(context)"],
            layout: &[],
            checks: &[("if", "not bpy.data.is_saved"), ("if", "context.active_object and context.active_object.mode != 'OBJECT'")], assignments: &[("self.relative", "False"), ("editmode", "context.preferences.edit.use_enter_edit_mode"), ("context.preferences.edit.use_enter_edit_mode", "False"), ("ret_code", "self.import_images(context)"), ("context.preferences.edit.use_enter_edit_mode", "editmode")],
            returns: &["ret_code"], raises: &[], control_flow: &["if not bpy.data.is_saved", "if context.active_object and context.active_object.mode != 'OBJECT'"],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "import_images", args: &["self", "context"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["tuple(load_images((fn.name for fn in self.files), self.directory, force_reload=self.force_reload, find_sequences=self.image_sequence))", "load_images((fn.name for fn in self.files), self.directory, force_reload=self.force_reload, find_sequences=self.image_sequence)", "self.report({'WARNING'}, 'Please select at least one image')", "self.single_image_spec_to_plane(context, img_spec)", "context.view_layer.update()", "offset_planes(planes, self.offset_amount, offset_axis)", "compute_camera_size(context, plane.location, self.fill_mode, plane.dimensions.x / plane.dimensions.y)", "plane.select_set(True)", "self.report({'INFO'}, rpt_('Added {:d} Image Plane(s)').format(len(planes)))", "rpt_('Added {:d} Image Plane(s)').format(len(planes))", "rpt_('Added {:d} Image Plane(s)')", "len(planes)"],
            layout: &[],
            checks: &[("if", "not images"), ("if", "self.offset"), ("if", "self.size_mode == 'CAMERA' and offset_axis.z")], assignments: &[("for fn", "self.files"), ("for img_spec", "images"), ("images", "tuple(load_images((fn.name for fn in self.files), self.directory, force_reload=self.force_reload, find_sequences=self.image_sequence))"), ("planes", "[self.single_image_spec_to_plane(context, img_spec) for img_spec in images]"), ("offset_axis", "self.axis_id_to_vector[self.offset_axis]"), ("for plane", "planes"), ("(x, y)", "compute_camera_size(context, plane.location, self.fill_mode, plane.dimensions.x / plane.dimensions.y)"), ("plane.dimensions", "(x, y, 0.0)"), ("for plane", "planes")],
            returns: &["{'CANCELLED'}", "{'FINISHED'}"], raises: &[], control_flow: &["if not images", "if self.offset", "if self.size_mode == 'CAMERA' and offset_axis.z", "for plane in planes", "for plane in planes"],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "single_image_spec_to_plane", args: &["self", "context", "img_spec"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["bpy.path.display_name_from_filepath(img_spec.image.filepath)", "self.apply_image_options(img_spec.image)", "create_cycles_material(self, context, img_spec, name)", "self.create_image_plane(context, name, img_spec)", "plane.data.materials.append(material)"],
            layout: &[],
            checks: &[], assignments: &[("name", "bpy.path.display_name_from_filepath(img_spec.image.filepath)"), ("material", "create_cycles_material(self, context, img_spec, name)"), ("plane", "self.create_image_plane(context, name, img_spec)")],
            returns: &["plane"], raises: &[], control_flow: &[],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "apply_image_options", args: &["self", "image"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["bpy.path.relpath(image.filepath)"],
            layout: &[],
            checks: &[("if", "not self.use_transparency"), ("if", "self.relative")], assignments: &[("image.alpha_mode", "'NONE'"), ("image.filepath", "bpy.path.relpath(image.filepath)")],
            returns: &[], raises: &[], control_flow: &["if not self.use_transparency", "if self.relative", "try", "except ValueError", "pass"],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "apply_material_options", args: &["self", "material", "slot"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &[],
            layout: &[],
            checks: &[("if", "self.use_transparency"), ("ifexp", "shader == 'EMISSION'")], assignments: &[("shader", "self.shader"), ("material.alpha", "0.0"), ("material.specular_alpha", "0.0"), ("slot.use_map_alpha", "True"), ("material.alpha", "1.0"), ("material.specular_alpha", "1.0"), ("slot.use_map_alpha", "False"), ("material.specular_intensity", "0"), ("material.diffuse_intensity", "1.0"), ("material.use_transparency", "self.use_transparency"), ("material.transparency_method", "'Z_TRANSPARENCY'"), ("material.use_shadeless", "shader == 'SHADELESS'"), ("material.use_transparent_shadows", "shader == 'DIFFUSE'"), ("material.emit", "self.emit_strength if shader == 'EMISSION' else 0.0")],
            returns: &[], raises: &[], control_flow: &["if self.use_transparency"],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "create_image_plane", args: &["self", "context", "name", "img_spec"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["self.compute_plane_size(context, img_spec)", "bpy.ops.mesh.primitive_plane_add('INVOKE_REGION_WIN')", "bpy.ops.object.mode_set(mode='OBJECT')", "bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)", "center_in_camera(context.scene.camera, plane, translate_axis)", "self.align_plane(context, plane)"],
            layout: &[],
            checks: &[("if", "plane.mode != 'OBJECT'"), ("if", "self.size_mode == 'CAMERA'"), ("ifexp", "offset_axis[i]")], assignments: &[("for i", "(0, 1)"), ("(width, height)", "self.compute_plane_size(context, img_spec)"), ("plane", "context.active_object"), ("plane.dimensions", "(width, height, 0.0)"), ("plane.data.name", "name"), ("plane.name", "name"), ("offset_axis", "self.axis_id_to_vector[self.offset_axis]"), ("translate_axis", "[0 if offset_axis[i] else 1 for i in (0, 1)]")],
            returns: &["plane"], raises: &[], control_flow: &["if plane.mode != 'OBJECT'", "if self.size_mode == 'CAMERA'"],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "compute_plane_size", args: &["self", "context", "img_spec"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["compute_camera_size(context, context.scene.cursor.location, self.fill_mode, px / py)"],
            layout: &[],
            checks: &[("if", "px == 0 or py == 0"), ("if", "self.size_mode == 'ABSOLUTE'"), ("if", "self.size_mode == 'CAMERA'"), ("if", "self.size_mode == 'DPI'")], assignments: &[("(px, py)", "img_spec.size"), ("px", "1"), ("py", "1"), ("y", "self.height"), ("x", "px / py * y"), ("(x, y)", "compute_camera_size(context, context.scene.cursor.location, self.fill_mode, px / py)"), ("fact", "1 / self.factor / context.scene.unit_settings.scale_length * 0.0254"), ("x", "px * fact"), ("y", "py * fact"), ("fact", "1 / self.factor"), ("x", "px * fact"), ("y", "py * fact")],
            returns: &["(x, y)"], raises: &[], control_flow: &["if px == 0 or py == 0", "if self.size_mode == 'ABSOLUTE'", "if self.size_mode == 'CAMERA'", "if self.size_mode == 'DPI'"],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "align_plane", args: &["self", "context", "plane"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["Vector((0.0, 0.0, 1.0))", "max(map(abs, axis))", "map(abs, axis)", "Vector([n / mag if abs(n) == mag else 0.0 for n in axis])", "abs(n)", "Vector((0.0, 0.0, 1.0))", "plane.constraints.new('COPY_ROTATION')", "bpy.ops.object.visual_transform_apply()", "plane.constraints.clear()", "plane.constraints.new('LOCKED_TRACK')"],
            layout: &[],
            checks: &[("if", "'CAM' in self.align_axis"), ("if", "camera is not None"), ("ifexp", "abs(n) == mag"), ("if", "not axis.z"), ("if", "axis.y > 0"), ("if", "axis.y < 0"), ("if", "axis.x > 0"), ("if", "axis.x < 0"), ("if", "axis.z < 0"), ("if", "self.align_axis == 'CAM'"), ("if", "not self.align_track"), ("if", "self.align_axis == 'CAM_AX' and self.align_track")], assignments: &[("for n", "axis"), ("camera", "context.scene.camera"), ("axis", "camera.matrix_world @ Vector((0.0, 0.0, 1.0)) - camera.matrix_world.col[3].xyz"), ("mag", "max(map(abs, axis))"), ("axis", "Vector([n / mag if abs(n) == mag else 0.0 for n in axis])"), ("axis", "Vector((0.0, 0.0, 1.0))"), ("self.align_axis", "'+Z'"), ("axis", "self.axis_id_to_vector[self.align_axis]"), ("plane.rotation_euler.x", "pi / 2"), ("plane.rotation_euler.z", "pi"), ("plane.rotation_euler.z", "0"), ("plane.rotation_euler.z", "pi / 2"), ("plane.rotation_euler.z", "-pi / 2"), ("plane.rotation_euler.y", "pi"), ("constraint", "plane.constraints.new('COPY_ROTATION')"), ("constraint.target", "camera"), ("constraint.use_x", "True"), ("constraint.use_y", "True"), ("constraint.use_z", "True"), ("constraint", "plane.constraints.new('LOCKED_TRACK')"), ("constraint.target", "camera"), ("constraint.track_axis", "'TRACK_Z'"), ("constraint.lock_axis", "'LOCK_Y'")],
            returns: &[], raises: &[], control_flow: &["if 'CAM' in self.align_axis", "if camera is not None", "if not axis.z", "if axis.y > 0", "if axis.y < 0", "if axis.x > 0", "if axis.x < 0", "if axis.z < 0", "if self.align_axis == 'CAM'", "if not self.align_track", "if self.align_axis == 'CAM_AX' and self.align_track"],
            other_statements: &["from math import pi"],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "IMAGE_OT_convert_to_mesh_plane", bases: &["MaterialProperties_MixIn", "TextureProperties_MixIn", "Operator"], decorators: &[],
        keywords: &[],
        doc: "Convert selected reference images to textured mesh plane",
        bl_idname: "image.convert_to_mesh_plane", bl_label: "Convert Image Empty to Mesh Plane", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["PRESET", "REGISTER", "UNDO"],
        attrs: &[("__doc__", "Convert selected reference images to textured mesh plane"), ("bl_idname", "'image.convert_to_mesh_plane'"), ("bl_label", "'Convert Image Empty to Mesh Plane'"), ("bl_options", "{'REGISTER', 'PRESET', 'UNDO'}"), ("name_from: EnumProperty(name='Name After', items=[('OBJECT', 'Source Object', 'Name after object source with a suffix'), ('IMAGE', 'Source Image', 'Name from loaded image')], default='OBJECT', description='Name for new mesh object and material')", ""), ("delete_ref: BoolProperty(name='Delete Reference Object', default=True, description='Delete empty image object once mesh plane is created')", "")],
        properties: &[
            PropertyDef { name: "name_from", kind: "EnumProperty", args: &[("name", "'Name After'"), ("items", "[('OBJECT', 'Source Object', 'Name after object source with a suffix'), ('IMAGE', 'Source Image', 'Name from loaded image')]"), ("default", "'OBJECT'"), ("description", "'Name for new mesh object and material'")] },
            PropertyDef { name: "delete_ref", kind: "BoolProperty", args: &[("name", "'Delete Reference Object'"), ("default", "True"), ("description", "'Delete empty image object once mesh plane is created'")] },
        ],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            doc: "", return_annotation: "",
            calls: &["ob.select_get()", "cls._is_object_empty_image(ob)"],
            layout: &[],
            checks: &[], assignments: &[("ob", "context.object")],
            returns: &["ob is not None and ob.select_get() and cls._is_object_empty_image(ob)"], raises: &[], control_flow: &[],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "_is_object_empty_image", args: &["ob"], decorators: &["staticmethod"],
            doc: "", return_annotation: "",
            calls: &[],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &["ob.type == 'EMPTY' and ob.empty_display_type == 'IMAGE' and (ob.data is not None)"], raises: &[], control_flow: &[],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "invoke", args: &["self", "context", "_event"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["self.report({'ERROR'}, rpt_('Cannot generate materials for unknown {:s} render engine').format(engine))", "rpt_('Cannot generate materials for unknown {:s} render engine').format(engine)", "rpt_('Cannot generate materials for unknown {:s} render engine')", "self.report({'WARNING'}, rpt_(\"Generating Cycles/EEVEE compatible material, but won't be visible with {:s} engine\").format(engine))", "rpt_(\"Generating Cycles/EEVEE compatible material, but won't be visible with {:s} engine\").format(engine)", "rpt_(\"Generating Cycles/EEVEE compatible material, but won't be visible with {:s} engine\")", "context.window_manager.invoke_props_dialog(self)"],
            layout: &[],
            checks: &[("if", "engine not in COMPATIBLE_ENGINES"), ("if", "engine == 'BLENDER_WORKBENCH'")], assignments: &[("scene", "context.scene"), ("engine", "scene.render.engine")],
            returns: &["{'CANCELLED'}", "context.window_manager.invoke_props_dialog(self)"], raises: &[], control_flow: &["if engine not in COMPATIBLE_ENGINES", "if engine == 'BLENDER_WORKBENCH'"],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["self._is_object_empty_image(ob)", "bpy.path.display_name(img.name, title_case=False)", "get_ref_object_space_coord(ob)", "bpy.data.meshes.new(name)", "mesh.from_pydata(obj_space_corners, [], face)", "bpy.data.objects.new(name, mesh)", "mesh.uv_layers.new(name='UVMap')", "collection.objects.link(plane)", "ImageSpec(img, (img.size[0], img.size[1]), img_user.frame_start, img_user.frame_offset, img_user.frame_duration)", "create_cycles_material(self, context, img_spec, name)", "plane.data.materials.append(material)", "collection.objects.unlink(ob)", "plane.select_set(True)", "self.report({'ERROR'}, 'No images converted')", "self.report({'INFO'}, rpt_('{:d} image(s) converted to mesh plane(s)').format(converted))", "rpt_('{:d} image(s) converted to mesh plane(s)').format(converted)", "rpt_('{:d} image(s) converted to mesh plane(s)')"],
            layout: &[],
            checks: &[("if", "not self._is_object_empty_image(ob)"), ("if", "self.name_from == 'IMAGE'"), ("assert", "self.name_from == 'OBJECT'"), ("if", "self.delete_ref"), ("if", "not converted")], assignments: &[("for ob", "context.selected_objects"), ("selected_objects", "[ob for ob in context.selected_objects]"), ("converted", "0"), ("for ob", "selected_objects"), ("img", "ob.data"), ("img_user", "ob.image_user"), ("ob_name", "ob.name"), ("name", "bpy.path.display_name(img.name, title_case=False)"), ("name", "ob.name"), ("obj_space_corners", "get_ref_object_space_coord(ob)"), ("face", "[(0, 1, 3, 2)]"), ("mesh", "bpy.data.meshes.new(name)"), ("plane", "bpy.data.objects.new(name, mesh)"), ("users_collection", "ob.users_collection"), ("for collection", "users_collection"), ("plane.parent", "ob.parent"), ("plane.matrix_local", "ob.matrix_local"), ("plane.matrix_parent_inverse", "ob.matrix_parent_inverse"), ("img_spec", "ImageSpec(img, (img.size[0], img.size[1]), img_user.frame_start, img_user.frame_offset, img_user.frame_duration)"), ("material", "create_cycles_material(self, context, img_spec, name)"), ("for collection", "users_collection"), ("mesh.name", "ob_name"), ("plane.name", "ob_name"), ("converted +=", "1")],
            returns: &["{'CANCELLED'}", "{'FINISHED'}"], raises: &[], control_flow: &["for ob in selected_objects", "if not self._is_object_empty_image(ob)", "continue", "if self.name_from == 'IMAGE'", "for collection in users_collection", "if self.delete_ref", "for collection in users_collection", "if not converted"],
            other_statements: &["assert self.name_from == 'OBJECT'"],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["layout.column(align=False)", "col.prop(self, 'name_from')", "col.prop(self, 'delete_ref')", "layout.separator()", "MaterialProperties_MixIn.draw_material_config(self, context)", "TextureProperties_MixIn.draw_texture_config(self, context)"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "use_property_split", text: "", icon: "", args: "True" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "align=False" },
                LayoutNode { kind: "prop", receiver: "col", target: "name_from", text: "", icon: "", args: "self, 'name_from'" },
                LayoutNode { kind: "prop", receiver: "col", target: "delete_ref", text: "", icon: "", args: "self, 'delete_ref'" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("col", "layout.column(align=False)")],
            returns: &[], raises: &[], control_flow: &[],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
    MethodDef { name: "find_image_sequences", args: &["files"], decorators: &[],
        doc: "", return_annotation: "",
        calls: &["re.compile('[0-9]')", "re.compile('[0-9]+')", "iter(sorted(files))", "sorted(files)", "num_regex.sub('#', filename)", "list(map(int, nums_regex.findall(filename)))", "map(int, nums_regex.findall(filename))", "nums_regex.findall(filename)", "zip(count(), matches, new_matches)", "count()", "zip(count(), matches, new_matches)", "count()"],
        layout: &[],
        checks: &[("if", "new_pattern == pattern"), ("if", "segment is None"), ("if", "prev != cur"), ("if", "i == segment"), ("if", "prev != cur"), ("if", "prev_file"), ("if", "length > 1"), ("if", "prev_file"), ("if", "length > 1")], assignments: &[("num_regex", "re.compile('[0-9]')"), ("nums_regex", "re.compile('[0-9]+')"), ("files", "iter(sorted(files))"), ("prev_file", "None"), ("pattern", "''"), ("matches", "[]"), ("segment", "None"), ("length", "1"), ("for filename", "files"), ("new_pattern", "num_regex.sub('#', filename)"), ("new_matches", "list(map(int, nums_regex.findall(filename)))"), ("for (i, prev, cur)", "zip(count(), matches, new_matches)"), ("segment", "i"), ("for (i, prev, cur)", "zip(count(), matches, new_matches)"), ("prev", "prev + length"), ("length +=", "1"), ("prev_file", "filename"), ("matches", "new_matches"), ("pattern", "new_pattern"), ("segment", "None"), ("length", "1")],
        returns: &["yield (prev_file, matches[segment], length)", "yield (prev_file, 1, 1)", "yield (prev_file, matches[segment], length)", "yield (prev_file, 1, 1)"], raises: &[], control_flow: &["for filename in files", "if new_pattern == pattern", "if segment is None", "for (i, prev, cur) in zip(count(), matches, new_matches)", "if prev != cur", "break", "for (i, prev, cur) in zip(count(), matches, new_matches)", "if i == segment", "if prev != cur", "break", "continue", "if prev_file", "if length > 1", "if prev_file", "if length > 1"],
        other_statements: &["from itertools import count", "import re", "(yield (prev_file, matches[segment], length))", "(yield (prev_file, 1, 1))", "(yield (prev_file, matches[segment], length))", "(yield (prev_file, 1, 1))"],
        nested_functions: &[],
        nested_methods: &[] },
    MethodDef { name: "load_images", args: &["filenames", "directory", "force_reload=False", "frame_start=1", "find_sequences=False"], decorators: &[],
        doc: "", return_annotation: "",
        calls: &["find_image_sequences(filenames)", "zip(filenames, repeat(1), repeat(1))", "repeat(1)", "repeat(1)", "os.path.isfile(bpy.path.abspath(os.path.join(directory, filename)))", "bpy.path.abspath(os.path.join(directory, filename))", "os.path.join(directory, filename)", "load_image(filename, directory, check_existing=True, force_reload=force_reload)", "tuple(image.size)", "ImageSpec(image, size, frame_start, offset - 1, frames)"],
        layout: &[],
        checks: &[("if", "find_sequences"), ("if", "not os.path.isfile(bpy.path.abspath(os.path.join(directory, filename)))"), ("if", "image.source == 'MOVIE'"), ("if", "frames > 1")], assignments: &[("file_iter", "find_image_sequences(filenames)"), ("file_iter", "zip(filenames, repeat(1), repeat(1))"), ("for (filename, offset, frames)", "file_iter"), ("image", "load_image(filename, directory, check_existing=True, force_reload=force_reload)"), ("size", "tuple(image.size)"), ("frames", "image.frame_duration"), ("frames", "image.frame_duration"), ("image.source", "'SEQUENCE'")],
        returns: &["yield ImageSpec(image, size, frame_start, offset - 1, frames)"], raises: &[], control_flow: &["if find_sequences", "for (filename, offset, frames) in file_iter", "if not os.path.isfile(bpy.path.abspath(os.path.join(directory, filename)))", "continue", "if image.source == 'MOVIE'", "if frames > 1"],
        other_statements: &["import os", "from itertools import repeat", "from bpy_extras.image_utils import load_image", "(yield ImageSpec(image, size, frame_start, offset - 1, frames))"],
        nested_functions: &[],
        nested_methods: &[] },
    MethodDef { name: "offset_planes", args: &["planes", "gap", "axis"], decorators: &[],
        doc: "", return_annotation: "",
        calls: &["Vector()", "abs((prior.dimensions + current.dimensions).dot(axis))", "(prior.dimensions + current.dimensions).dot(axis)"],
        layout: &[],
        checks: &[], assignments: &[("prior", "planes[0]"), ("offset", "Vector()"), ("for current", "planes[1:]"), ("local_offset", "abs((prior.dimensions + current.dimensions).dot(axis)) / 2.0 + gap"), ("offset +=", "local_offset * axis"), ("current.location", "current.matrix_world @ offset"), ("prior", "current")],
        returns: &[], raises: &[], control_flow: &["for current in planes[1:]"],
        other_statements: &[],
        nested_functions: &[],
        nested_methods: &[] },
    MethodDef { name: "compute_camera_size", args: &["context", "center", "fill_mode", "aspect"], decorators: &[],
        doc: "", return_annotation: "",
        calls: &["camera.data.view_frame(scene=scene)", "Vector([max((v[i] for v in view_frame)) for i in range(3)])", "max((v[i] for v in view_frame))", "range(3)", "Vector([min((v[i] for v in view_frame)) for i in range(3)])", "min((v[i] for v in view_frame))", "range(3)", "world_to_camera_view(scene, camera, center)"],
        layout: &[],
        checks: &[("if", "camera.type == 'ORTHO'"), ("if", "fill_mode == 'FILL' and aspect > camera_aspect or (fill_mode == 'FIT' and aspect < camera_aspect)")], assignments: &[("for v", "view_frame"), ("for i", "range(3)"), ("for v", "view_frame"), ("for i", "range(3)"), ("scene", "context.scene"), ("camera", "scene.camera"), ("view_frame", "camera.data.view_frame(scene=scene)"), ("frame_size", "Vector([max((v[i] for v in view_frame)) for i in range(3)]) - Vector([min((v[i] for v in view_frame)) for i in range(3)])"), ("camera_aspect", "frame_size.x / frame_size.y"), ("frame_size", "frame_size.xy"), ("distance", "world_to_camera_view(scene, camera, center).z"), ("frame_size", "distance * frame_size.xy / -view_frame[0].z"), ("match_axis", "0"), ("match_aspect", "aspect"), ("match_axis", "1"), ("match_aspect", "1.0 / aspect"), ("frame_size[1 - match_axis]", "frame_size[match_axis] / match_aspect")],
        returns: &["frame_size"], raises: &[], control_flow: &["if camera.type == 'ORTHO'", "if fill_mode == 'FILL' and aspect > camera_aspect or (fill_mode == 'FIT' and aspect < camera_aspect)"],
        other_statements: &[],
        nested_functions: &[],
        nested_methods: &[] },
    MethodDef { name: "center_in_camera", args: &["camera", "ob", "axis=(1, 1)"], decorators: &[],
        doc: "", return_annotation: "",
        calls: &["delta.dot(camera_matrix_col[0].xyz)", "delta.dot(camera_matrix_col[1].xyz)"],
        layout: &[],
        checks: &[], assignments: &[("camera_matrix_col", "camera.matrix_world.col"), ("location", "ob.location"), ("delta", "camera_matrix_col[3].xyz - location"), ("camera_x_mag", "delta.dot(camera_matrix_col[0].xyz) * axis[0]"), ("camera_y_mag", "delta.dot(camera_matrix_col[1].xyz) * axis[1]"), ("offset", "camera_matrix_col[0].xyz * camera_x_mag + camera_matrix_col[1].xyz * camera_y_mag"), ("ob.location", "location + offset")],
        returns: &[], raises: &[], control_flow: &[],
        other_statements: &[],
        nested_functions: &[],
        nested_methods: &[] },
    MethodDef { name: "get_ref_object_space_coord", args: &["ob"], decorators: &[],
        doc: "", return_annotation: "",
        calls: &["max(res_x, res_y)", "obj_space_corners.append((nco_x, nco_y, 0))"],
        layout: &[],
        checks: &[], assignments: &[("size", "ob.empty_display_size"), ("(x, y)", "ob.empty_image_offset"), ("img", "ob.data"), ("(res_x, res_y)", "img.size"), ("scaling", "1.0 / max(res_x, res_y)"), ("corners", "[(0.0, 0.0), (res_x, 0.0), (0.0, res_y), (res_x, res_y)]"), ("obj_space_corners", "[]"), ("for co", "corners"), ("nco_x", "(co[0] + x * res_x) * size * scaling"), ("nco_y", "(co[1] + y * res_y) * size * scaling")],
        returns: &["obj_space_corners"], raises: &[], control_flow: &["for co in corners"],
        other_statements: &[],
        nested_functions: &[],
        nested_methods: &[] },
    MethodDef { name: "apply_texture_options", args: &["self", "texture", "img_spec"], decorators: &[],
        doc: "", return_annotation: "",
        calls: &[],
        layout: &[],
        checks: &[("if", "img_spec.image.source == 'SEQUENCE'")], assignments: &[("image_user", "texture.image_user"), ("image_user.use_auto_refresh", "self.use_auto_refresh"), ("image_user.frame_start", "img_spec.frame_start"), ("image_user.frame_offset", "img_spec.frame_offset"), ("image_user.frame_duration", "img_spec.frame_duration"), ("image_user.use_auto_refresh", "True")],
        returns: &[], raises: &[], control_flow: &["if img_spec.image.source == 'SEQUENCE'"],
        other_statements: &[],
        nested_functions: &[],
        nested_methods: &[] },
    MethodDef { name: "create_cycles_texnode", args: &["self", "node_tree", "img_spec"], decorators: &[],
        doc: "", return_annotation: "",
        calls: &["node_tree.nodes.new('ShaderNodeTexImage')", "apply_texture_options(self, tex_image, img_spec)"],
        layout: &[],
        checks: &[], assignments: &[("tex_image", "node_tree.nodes.new('ShaderNodeTexImage')"), ("tex_image.image", "img_spec.image"), ("tex_image.show_texture", "True"), ("tex_image.interpolation", "self.interpolation"), ("tex_image.extension", "self.extension")],
        returns: &["tex_image"], raises: &[], control_flow: &[],
        other_statements: &[],
        nested_functions: &[],
        nested_methods: &[] },
    MethodDef { name: "create_cycles_material", args: &["self", "context", "img_spec", "name"], decorators: &[],
        doc: "", return_annotation: "",
        calls: &["bpy.data.materials.get((name, None))", "bpy.data.materials.new(name=name)", "material.node_tree.nodes.clear()", "node_tree.nodes.new('ShaderNodeOutputMaterial')", "create_cycles_texnode(self, node_tree, img_spec)", "node_tree.nodes.new('ShaderNodeBsdfPrincipled')", "get_shadeless_node(node_tree)", "node_tree.nodes.new('ShaderNodeBsdfPrincipled')", "node_tree.links.new(core_shader.inputs[0], tex_image.outputs['Color'])", "node_tree.links.new(core_shader.inputs['Emission Color'], tex_image.outputs['Color'])", "node_tree.links.new(core_shader.inputs['Alpha'], tex_image.outputs['Alpha'])", "node_tree.nodes.new('ShaderNodeBsdfTransparent')", "node_tree.nodes.new('ShaderNodeMixShader')", "node_tree.links.new(mix_shader.inputs['Fac'], tex_image.outputs['Alpha'])", "node_tree.links.new(mix_shader.inputs[1], bsdf_transparent.outputs['BSDF'])", "node_tree.links.new(mix_shader.inputs[2], core_shader.outputs[0])", "node_tree.links.new(out_node.inputs['Surface'], core_shader.outputs[0])", "auto_align_nodes(node_tree)"],
        layout: &[],
        checks: &[("if", "self.overwrite_material"), ("if", "material is None"), ("if", "self.shader == 'PRINCIPLED'"), ("if", "self.shader == 'SHADELESS'"), ("if", "self.shader == 'EMISSION'"), ("if", "self.shader in {'PRINCIPLED', 'SHADELESS'}"), ("if", "self.shader == 'EMISSION'"), ("if", "self.use_transparency"), ("if", "self.shader in {'PRINCIPLED', 'EMISSION'}")], assignments: &[("material", "None"), ("material", "bpy.data.materials.get((name, None))"), ("material", "bpy.data.materials.new(name=name)"), ("material.surface_render_method", "self.render_method"), ("material.use_backface_culling", "self.use_backface_culling"), ("material.use_transparency_overlap", "self.show_transparent_back"), ("node_tree", "material.node_tree"), ("out_node", "node_tree.nodes.new('ShaderNodeOutputMaterial')"), ("tex_image", "create_cycles_texnode(self, node_tree, img_spec)"), ("core_shader", "node_tree.nodes.new('ShaderNodeBsdfPrincipled')"), ("core_shader", "get_shadeless_node(node_tree)"), ("core_shader", "node_tree.nodes.new('ShaderNodeBsdfPrincipled')"), ("core_shader.inputs['Emission Strength'].default_value", "self.emit_strength"), ("core_shader.inputs['Base Color'].default_value", "(0.0, 0.0, 0.0, 1.0)"), ("core_shader.inputs['Specular IOR Level'].default_value", "0.0"), ("bsdf_transparent", "node_tree.nodes.new('ShaderNodeBsdfTransparent')"), ("mix_shader", "node_tree.nodes.new('ShaderNodeMixShader')"), ("core_shader", "mix_shader")],
        returns: &["material"], raises: &[], control_flow: &["if self.overwrite_material", "if material is None", "if self.shader == 'PRINCIPLED'", "if self.shader == 'SHADELESS'", "if self.shader == 'EMISSION'", "if self.shader in {'PRINCIPLED', 'SHADELESS'}", "if self.shader == 'EMISSION'", "if self.use_transparency", "if self.shader in {'PRINCIPLED', 'EMISSION'}"],
        other_statements: &[],
        nested_functions: &[],
        nested_methods: &[] },
    MethodDef { name: "get_input_nodes", args: &["node", "links"], decorators: &[],
        doc: "", return_annotation: "",
        calls: &["set()", "set()", "done_links.add(link)", "sorted_nodes.append(nd)", "done_links.add(link)", "done_nodes.add(nd)"],
        layout: &[],
        checks: &[("comprehension-if", "lnk.to_node == node"), ("if", "nd in done_nodes"), ("if", "link.to_socket == socket")], assignments: &[("for lnk", "links"), ("input_links", "{lnk for lnk in links if lnk.to_node == node}"), ("sorted_nodes", "[]"), ("done_nodes", "set()"), ("for socket", "node.inputs"), ("done_links", "set()"), ("for link", "input_links"), ("nd", "link.from_node"), ("input_links -=", "done_links")],
        returns: &["sorted_nodes"], raises: &[], control_flow: &["for socket in node.inputs", "for link in input_links", "if nd in done_nodes", "if link.to_socket == socket"],
        other_statements: &[],
        nested_functions: &[],
        nested_methods: &[] },
    MethodDef { name: "auto_align_nodes", args: &["node_tree"], decorators: &[],
        doc: "", return_annotation: "",
        calls: &["align(output_node)"],
        layout: &[],
        checks: &[("if", "node.type in {'OUTPUT_MATERIAL', 'GROUP_OUTPUT'}")], assignments: &[("x_gap", "200"), ("y_gap", "180"), ("nodes", "node_tree.nodes"), ("links", "node_tree.links"), ("output_node", "None"), ("for node", "nodes"), ("output_node", "node")],
        returns: &[""], raises: &[], control_flow: &["for node in nodes", "if node.type in {'OUTPUT_MATERIAL', 'GROUP_OUTPUT'}", "break"],
        other_statements: &[],
        nested_functions: &["align"],
        nested_methods: &[
            MethodDef { name: "align", args: &["to_node"], decorators: &[],
                doc: "", return_annotation: "",
                calls: &["get_input_nodes(to_node, links)", "enumerate(from_nodes)", "min(node.location.x, to_node.location.x - x_gap)", "len(from_nodes)", "len(from_nodes)", "align(node)"],
                layout: &[],
                checks: &[], assignments: &[("from_nodes", "get_input_nodes(to_node, links)"), ("for (i, node)", "enumerate(from_nodes)"), ("node.location.x", "min(node.location.x, to_node.location.x - x_gap)"), ("node.location.y", "to_node.location.y"), ("node.location.y -=", "i * y_gap"), ("node.location.y +=", "(len(from_nodes) - 1) * y_gap / len(from_nodes)")],
                returns: &[], raises: &[], control_flow: &["for (i, node) in enumerate(from_nodes)"],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
        ] },
    MethodDef { name: "clean_node_tree", args: &["node_tree"], decorators: &[],
        doc: "", return_annotation: "",
        calls: &["list(nodes)", "nodes.remove(node)"],
        layout: &[],
        checks: &[("if", "not node.type == 'OUTPUT_MATERIAL'")], assignments: &[("nodes", "node_tree.nodes"), ("for node", "list(nodes)")],
        returns: &["node_tree.nodes[0]"], raises: &[], control_flow: &["for node in list(nodes)", "if not node.type == 'OUTPUT_MATERIAL'"],
        other_statements: &[],
        nested_functions: &[],
        nested_methods: &[] },
    MethodDef { name: "get_shadeless_node", args: &["dest_node_tree"], decorators: &[],
        doc: "", return_annotation: "",
        calls: &["bpy.data.node_groups.get((node_group_name, None))", "bpy.data.node_groups.new(node_group_name, 'ShaderNodeTree')", "node_tree.nodes.new('NodeGroupOutput')", "node_tree.nodes.new('NodeGroupInput')", "node_tree.interface.new_socket('Shader', in_out='OUTPUT', socket_type='NodeSocketShader')", "node_tree.interface.new_socket('Color', in_out='INPUT', socket_type='NodeSocketColor')", "node_tree.nodes.new('ShaderNodeBsdfDiffuse')", "node_tree.links.new(diffuse_shader.inputs[0], input_node.outputs[0])", "node_tree.nodes.new('ShaderNodeEmission')", "node_tree.links.new(emission_shader.inputs[0], input_node.outputs[0])", "node_tree.nodes.new('ShaderNodeLightPath')", "node_tree.nodes.new('ShaderNodeMath')", "node_tree.links.new(unrefracted_depth.inputs[0], ray_depth)", "node_tree.links.new(unrefracted_depth.inputs[1], transmission_depth)", "node_tree.nodes.new('ShaderNodeMath')", "node_tree.links.new(refracted.inputs[1], unrefracted_depth.outputs[0])", "node_tree.nodes.new('ShaderNodeMath')", "node_tree.links.new(reflection_limit.inputs[1], ray_depth)", "node_tree.nodes.new('ShaderNodeMath')", "node_tree.links.new(camera_reflected.inputs[0], reflection_limit.outputs[0])", "node_tree.links.new(camera_reflected.inputs[1], is_glossy_ray)", "node_tree.nodes.new('ShaderNodeMath')", "node_tree.links.new(shadow_or_reflect.inputs[0], camera_reflected.outputs[0])", "node_tree.links.new(shadow_or_reflect.inputs[1], is_shadow_ray)", "node_tree.nodes.new('ShaderNodeMath')", "node_tree.links.new(shadow_or_reflect_or_refract.inputs[0], shadow_or_reflect.outputs[0])", "node_tree.links.new(shadow_or_reflect_or_refract.inputs[1], refracted.outputs[0])", "node_tree.nodes.new('ShaderNodeMixShader')", "node_tree.links.new(mix_shader.inputs[0], shadow_or_reflect_or_refract.outputs[0])", "node_tree.links.new(mix_shader.inputs[1], diffuse_shader.outputs[0])", "node_tree.links.new(mix_shader.inputs[2], emission_shader.outputs[0])", "node_tree.links.new(output_node.inputs[0], mix_shader.outputs[0])", "auto_align_nodes(node_tree)", "dest_node_tree.nodes.new('ShaderNodeGroup')"],
        layout: &[],
        checks: &[("if", "(node_tree := bpy.data.node_groups.get((node_group_name, None))) is None")], assignments: &[("node_group_name", "'IAP_SHADELESS'"), ("node_tree", "bpy.data.node_groups.get((node_group_name, None))"), ("node_tree", "bpy.data.node_groups.new(node_group_name, 'ShaderNodeTree')"), ("output_node", "node_tree.nodes.new('NodeGroupOutput')"), ("input_node", "node_tree.nodes.new('NodeGroupInput')"), ("diffuse_shader", "node_tree.nodes.new('ShaderNodeBsdfDiffuse')"), ("emission_shader", "node_tree.nodes.new('ShaderNodeEmission')"), ("light_path", "node_tree.nodes.new('ShaderNodeLightPath')"), ("is_glossy_ray", "light_path.outputs['Is Glossy Ray']"), ("is_shadow_ray", "light_path.outputs['Is Shadow Ray']"), ("ray_depth", "light_path.outputs['Ray Depth']"), ("transmission_depth", "light_path.outputs['Transmission Depth']"), ("unrefracted_depth", "node_tree.nodes.new('ShaderNodeMath')"), ("unrefracted_depth.operation", "'SUBTRACT'"), ("unrefracted_depth.label", "'Bounce Count'"), ("refracted", "node_tree.nodes.new('ShaderNodeMath')"), ("refracted.operation", "'SUBTRACT'"), ("refracted.label", "'Camera or Refracted'"), ("refracted.inputs[0].default_value", "1.0"), ("reflection_limit", "node_tree.nodes.new('ShaderNodeMath')"), ("reflection_limit.operation", "'SUBTRACT'"), ("reflection_limit.label", "'Limit Reflections'"), ("reflection_limit.inputs[0].default_value", "2.0"), ("camera_reflected", "node_tree.nodes.new('ShaderNodeMath')"), ("camera_reflected.operation", "'MULTIPLY'"), ("camera_reflected.label", "'Camera Ray to Glossy'"), ("shadow_or_reflect", "node_tree.nodes.new('ShaderNodeMath')"), ("shadow_or_reflect.operation", "'MAXIMUM'"), ("shadow_or_reflect.label", "'Shadow or Reflection?'"), ("shadow_or_reflect_or_refract", "node_tree.nodes.new('ShaderNodeMath')"), ("shadow_or_reflect_or_refract.operation", "'MAXIMUM'"), ("shadow_or_reflect_or_refract.label", "'Shadow, Reflect or Refract?'"), ("mix_shader", "node_tree.nodes.new('ShaderNodeMixShader')"), ("group_node", "dest_node_tree.nodes.new('ShaderNodeGroup')"), ("group_node.node_tree", "node_tree")],
        returns: &["group_node"], raises: &[], control_flow: &["if (node_tree := bpy.data.node_groups.get((node_group_name, None))) is None"],
        other_statements: &[],
        nested_functions: &[],
        nested_methods: &[] },
];
pub const REGISTERED_CLASSES: &[&str] = &["IMAGE_OT_import_as_mesh_planes", "IMAGE_OT_convert_to_mesh_plane"];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[("__all__", "('classes',)"), ("COMPATIBLE_ENGINES", "{'CYCLES', 'BLENDER_EEVEE', 'BLENDER_WORKBENCH'}"), ("ImageSpec", "namedtuple('ImageSpec', ('image', 'size', 'frame_start', 'frame_offset', 'frame_duration'))"), ("classes", "(IMAGE_OT_import_as_mesh_planes, IMAGE_OT_convert_to_mesh_plane)")];
pub const SCRIPT_CALLS: &[&str] = &[];
pub const TOP_LEVEL: &[(&str, &str)] = &[("assign", "__all__"), ("import", "from collections import namedtuple"), ("import", "import bpy"), ("import", "from bpy.types import Operator"), ("import", "from bpy.props import StringProperty, BoolProperty, EnumProperty, FloatProperty, CollectionProperty"), ("import", "from bpy.app.translations import pgettext_rpt as rpt_, contexts as i18n_contexts"), ("import", "from mathutils import Vector"), ("import", "from bpy_extras.object_utils import AddObjectHelper, world_to_camera_view"), ("import", "from bpy_extras.io_utils import ImportHelper"), ("assign", "COMPATIBLE_ENGINES"), ("assign", "ImageSpec"), ("function", "find_image_sequences"), ("function", "load_images"), ("function", "offset_planes"), ("function", "compute_camera_size"), ("function", "center_in_camera"), ("function", "get_ref_object_space_coord"), ("class", "MaterialProperties_MixIn"), ("class", "TextureProperties_MixIn"), ("function", "apply_texture_options"), ("function", "create_cycles_texnode"), ("function", "create_cycles_material"), ("function", "get_input_nodes"), ("function", "auto_align_nodes"), ("function", "clean_node_tree"), ("function", "get_shadeless_node"), ("class", "IMAGE_OT_import_as_mesh_planes"), ("class", "IMAGE_OT_convert_to_mesh_plane"), ("assign", "classes")];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 4); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 13); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "MaterialProperties_MixIn"); assert!(class_by_name("MaterialProperties_MixIn").is_some()); }
    #[test] fn last_class() { assert_eq!(CLASSES[CLASSES.len() - 1].name, "IMAGE_OT_convert_to_mesh_plane"); }
    #[test] fn idname_lookup() { assert_eq!(class_by_idname("image.import_as_mesh_planes").map(|c| c.name), Some("IMAGE_OT_import_as_mesh_planes")); assert_eq!(operator_idnames().len(), 2); }
    #[test] fn layout_count() { assert_eq!(layout_node_count(), 44); }
    #[test] fn property_count_matches() { assert_eq!(property_count(), 30); }
    #[test] fn method_count_matches() { assert_eq!(method_count(), 33); }
    #[test] fn registered_count() { assert_eq!(REGISTERED_CLASSES.len(), 2); }
    #[test] fn constants_count() { assert_eq!(CONSTANTS.len(), 4); }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
    #[test] fn original_identity() { assert_eq!(ORIGINAL_PATH, "scripts/startup/bl_operators/image_as_planes.py"); assert_eq!(ORIGINAL_LINES, 1218); }
    #[test] fn status_written() { assert!(STATUS.starts_with("written")); }
}
