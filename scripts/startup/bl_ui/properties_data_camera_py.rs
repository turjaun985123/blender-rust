//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_ui/properties_data_camera.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order, with full call arguments), poll comparisons and call
//! sequences are preserved as data over local stand-in types; no Blender
//! host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_ui/properties_data_camera.py";
pub const ORIGINAL_LINES: u32 = 615;
pub const STATUS: &str = "written-partial: draw/poll bodies captured as layout/call/check data, not executable host behaviour; bpy host objects not modelled";
pub const IMPORTS: &[&str] = &["bpy", "bpy.types: Panel", "bpy.app.translations: contexts as i18n_contexts", "rna_prop_ui: PropertyPanel", "bl_ui.utils: PresetPanel", "bl_ui.space_properties: PropertiesAnimationMixin"];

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
    pub calls: &'static [&'static str],
    pub layout: &'static [LayoutNode],
    pub checks: &'static [(&'static str, &'static str)],
    pub assignments: &'static [(&'static str, &'static str)],
    pub returns: &'static [&'static str],
    pub control_flow: &'static [&'static str],
    pub nested_functions: &'static [&'static str],
}

/// Registration record for one declared class.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClassDef {
    pub name: &'static str,
    pub bases: &'static [&'static str],
    pub decorators: &'static [&'static str],
    pub bl_idname: &'static str,
    pub bl_label: &'static str,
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

/// Every operator idname referenced from any layout tree, in order.
pub fn layout_operator_targets() -> Vec<&'static str> {
    let mut out = Vec::new();
    for class in CLASSES {
        for method in class.methods {
            for node in method.layout {
                if node.kind == "operator" && !node.target.is_empty() {
                    out.push(node.target);
                }
            }
        }
    }
    for method in FUNCTIONS {
        for node in method.layout {
            if node.kind == "operator" && !node.target.is_empty() {
                out.push(node.target);
            }
        }
    }
    out
}

pub fn layout_node_count() -> usize {
    CLASSES.iter().flat_map(|c| c.methods.iter()).map(|m| m.layout.len()).sum::<usize>()
        + FUNCTIONS.iter().map(|m| m.layout.len()).sum::<usize>()
}


pub const CLASSES: &[ClassDef] = &[
    ClassDef {
        name: "CameraButtonsPanel", bases: &[], decorators: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "PROPERTIES", bl_region_type: "WINDOW",
        bl_context: "data", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_space_type", "'PROPERTIES'"), ("bl_region_type", "'WINDOW'"), ("bl_context", "'data'")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("engine", "In cls.COMPAT_ENGINES")], assignments: &[("engine", "context.engine")],
            returns: &["context.camera and engine in cls.COMPAT_ENGINES"], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "CAMERA_PT_presets", bases: &["PresetPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Camera Presets",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Camera Presets'"), ("preset_subdir", "'camera'"), ("preset_operator", "'script.execute_preset'"), ("preset_add_operator", "'camera.preset_add'"), ("COMPAT_ENGINES", "{'BLENDER_RENDER', 'BLENDER_EEVEE', 'BLENDER_WORKBENCH'}")],
        properties: &[],
        methods: &[],
    },
    ClassDef {
        name: "CAMERA_PT_safe_areas_presets", bases: &["PresetPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Camera Presets",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Camera Presets'"), ("preset_subdir", "'safe_areas'"), ("preset_operator", "'script.execute_preset'"), ("preset_add_operator", "'camera.safe_areas_preset_add'"), ("COMPAT_ENGINES", "{'BLENDER_RENDER', 'BLENDER_EEVEE', 'BLENDER_WORKBENCH'}")],
        properties: &[],
        methods: &[],
    },
    ClassDef {
        name: "DATA_PT_context_camera", bases: &["CameraButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["HIDE_HEADER"],
        attrs: &[("bl_label", "''"), ("bl_options", "{'HIDE_HEADER'}"), ("COMPAT_ENGINES", "{'BLENDER_RENDER', 'BLENDER_EEVEE', 'BLENDER_WORKBENCH'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.template_ID", "layout.template_ID"],
            layout: &[
                LayoutNode { kind: "template_ID", receiver: "layout", target: "", text: "", icon: "", args: "(ob, 'data')" },
                LayoutNode { kind: "template_ID", receiver: "layout", target: "", text: "", icon: "", args: "(space, 'pin_id')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("ob", "context.object"), ("cam", "context.camera"), ("space", "context.space_data")],
            returns: &[], control_flow: &["if"], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_lens", bases: &["CameraButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Lens",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Lens'"), ("bl_translation_context", "i18n_contexts.id_camera"), ("COMPAT_ENGINES", "{'BLENDER_RENDER', 'BLENDER_EEVEE', 'BLENDER_WORKBENCH'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.prop", "layout.column", "col.separator", "col.prop", "col.prop", "col.prop", "col.prop", "col.prop", "col.prop", "col.prop", "col.prop", "col.column", "sub.prop", "sub.prop", "col.column", "sub.prop", "sub.prop", "col.prop", "col.prop", "col.prop", "col.prop", "col.prop", "col.prop", "col.column", "sub.prop", "sub.prop", "col.column", "sub.prop", "sub.prop", "col.column", "sub.prop", "col.prop", "col.prop", "col.prop", "col.row", "sub.prop", "col.row", "sub.prop", "sub.prop", "sub.operator", "layout.column", "col.separator", "col.column", "sub.prop", "sub.prop", "col.separator", "col.column", "sub.prop", "sub.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "prop", receiver: "layout", target: "type", text: "", icon: "", args: "(cam, 'type')" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "lens", text: "", icon: "", args: "(cam, 'lens')" },
                LayoutNode { kind: "prop", receiver: "col", target: "angle", text: "", icon: "", args: "(cam, 'angle')" },
                LayoutNode { kind: "prop", receiver: "col", target: "lens_unit", text: "", icon: "", args: "(cam, 'lens_unit')" },
                LayoutNode { kind: "prop", receiver: "col", target: "ortho_scale", text: "", icon: "", args: "(cam, 'ortho_scale')" },
                LayoutNode { kind: "prop", receiver: "col", target: "panorama_type", text: "", icon: "", args: "(cam, 'panorama_type')" },
                LayoutNode { kind: "prop", receiver: "col", target: "fisheye_fov", text: "", icon: "", args: "(cam, 'fisheye_fov')" },
                LayoutNode { kind: "prop", receiver: "col", target: "fisheye_lens", text: "Lens", icon: "", args: "(cam, 'fisheye_lens', text='Lens')" },
                LayoutNode { kind: "prop", receiver: "col", target: "fisheye_fov", text: "", icon: "", args: "(cam, 'fisheye_fov')" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "sub", target: "latitude_min", text: "Latitude Min", icon: "", args: "(cam, 'latitude_min', text='Latitude Min')" },
                LayoutNode { kind: "prop", receiver: "sub", target: "latitude_max", text: "Max", icon: "", args: "(cam, 'latitude_max', text='Max')" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "sub", target: "longitude_min", text: "Longitude Min", icon: "", args: "(cam, 'longitude_min', text='Longitude Min')" },
                LayoutNode { kind: "prop", receiver: "sub", target: "longitude_max", text: "Max", icon: "", args: "(cam, 'longitude_max', text='Max')" },
                LayoutNode { kind: "prop", receiver: "col", target: "fisheye_fov", text: "", icon: "", args: "(cam, 'fisheye_fov')" },
                LayoutNode { kind: "prop", receiver: "col", target: "fisheye_polynomial_k0", text: "K0", icon: "", args: "(cam, 'fisheye_polynomial_k0', text='K0')" },
                LayoutNode { kind: "prop", receiver: "col", target: "fisheye_polynomial_k1", text: "K1", icon: "", args: "(cam, 'fisheye_polynomial_k1', text='K1')" },
                LayoutNode { kind: "prop", receiver: "col", target: "fisheye_polynomial_k2", text: "K2", icon: "", args: "(cam, 'fisheye_polynomial_k2', text='K2')" },
                LayoutNode { kind: "prop", receiver: "col", target: "fisheye_polynomial_k3", text: "K3", icon: "", args: "(cam, 'fisheye_polynomial_k3', text='K3')" },
                LayoutNode { kind: "prop", receiver: "col", target: "fisheye_polynomial_k4", text: "K4", icon: "", args: "(cam, 'fisheye_polynomial_k4', text='K4')" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "sub", target: "central_cylindrical_range_v_min", text: "Height Min", icon: "", args: "(cam, 'central_cylindrical_range_v_min', text='Height Min')" },
                LayoutNode { kind: "prop", receiver: "sub", target: "central_cylindrical_range_v_max", text: "Max", icon: "", args: "(cam, 'central_cylindrical_range_v_max', text='Max')" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "sub", target: "central_cylindrical_range_u_min", text: "Longitude Min", icon: "", args: "(cam, 'central_cylindrical_range_u_min', text='Longitude Min')" },
                LayoutNode { kind: "prop", receiver: "sub", target: "central_cylindrical_range_u_max", text: "Max", icon: "", args: "(cam, 'central_cylindrical_range_u_max', text='Max')" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "sub", target: "central_cylindrical_radius", text: "Cylinder Radius", icon: "", args: "(cam, 'central_cylindrical_radius', text='Cylinder Radius')" },
                LayoutNode { kind: "prop", receiver: "col", target: "lens", text: "", icon: "", args: "(cam, 'lens')" },
                LayoutNode { kind: "prop", receiver: "col", target: "angle", text: "", icon: "", args: "(cam, 'angle')" },
                LayoutNode { kind: "prop", receiver: "col", target: "lens_unit", text: "", icon: "", args: "(cam, 'lens_unit')" },
                LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "sub", target: "custom_mode", text: " ", icon: "", args: "(cam, 'custom_mode', text=' ', expand=True)" },
                LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "sub", target: "custom_filepath", text: " ", icon: "", args: "(cam, 'custom_filepath', text=' ')" },
                LayoutNode { kind: "prop", receiver: "sub", target: "custom_shader", text: " ", icon: "", args: "(cam, 'custom_shader', text=' ')" },
                LayoutNode { kind: "operator", receiver: "sub", target: "object.camera_custom_update", text: "", icon: "FILE_REFRESH", args: "('object.camera_custom_update', icon='FILE_REFRESH', text='')" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "sub", target: "shift_x", text: "Shift X", icon: "", args: "(cam, 'shift_x', text='Shift X')" },
                LayoutNode { kind: "prop", receiver: "sub", target: "shift_y", text: "Y", icon: "", args: "(cam, 'shift_y', text='Y')" },
                LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "sub", target: "clip_start", text: "Clip Start", icon: "", args: "(cam, 'clip_start', text='Clip Start')" },
                LayoutNode { kind: "prop", receiver: "sub", target: "clip_end", text: "End", icon: "", args: "(cam, 'clip_end', text='End', text_ctxt=i18n_contexts.id_camera)" },
            ],
            checks: &[("cam.type", "Eq 'PERSP'"), ("cam.lens_unit", "Eq 'MILLIMETERS'"), ("cam.lens_unit", "Eq 'FOV'"), ("cam.type", "Eq 'ORTHO'"), ("cam.type", "Eq 'PANO'"), ("engine", "In {'CYCLES', 'BLENDER_EEVEE'}"), ("cam.panorama_type", "Eq 'FISHEYE_EQUIDISTANT'"), ("cam.panorama_type", "Eq 'FISHEYE_EQUISOLID'"), ("cam.panorama_type", "Eq 'EQUIRECTANGULAR'"), ("cam.panorama_type", "Eq 'FISHEYE_LENS_POLYNOMIAL'"), ("cam.panorama_type", "Eq 'CENTRAL_CYLINDRICAL'"), ("engine", "In {'BLENDER_RENDER', 'BLENDER_EEVEE', 'BLENDER_WORKBENCH'}"), ("cam.lens_unit", "Eq 'MILLIMETERS'"), ("cam.lens_unit", "Eq 'FOV'"), ("cam.type", "Eq 'CUSTOM'"), ("engine", "Eq 'CYCLES'"), ("cam.custom_mode", "Eq 'EXTERNAL'")], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("cam", "context.camera"), ("col", "layout.column()"), ("engine", "context.engine"), ("sub", "col.column(align=True)"), ("sub", "col.column(align=True)"), ("sub", "col.column(align=True)"), ("sub", "col.column(align=True)"), ("sub", "col.column(align=True)"), ("engine", "context.engine"), ("sub", "col.row()"), ("sub", "col.row(align=True)"), ("col", "layout.column()"), ("sub", "col.column(align=True)"), ("sub", "col.column(align=True)")],
            returns: &[], control_flow: &["if"], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_camera_stereoscopy", bases: &["CameraButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Stereoscopy",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Stereoscopy'"), ("COMPAT_ENGINES", "{'BLENDER_RENDER', 'BLENDER_EEVEE', 'BLENDER_WORKBENCH'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &["super().poll", "super"],
            layout: &[],
            checks: &[("render.views_format", "Eq 'STEREO_3D'")], assignments: &[("render", "context.scene.render")],
            returns: &["super().poll(context) and render.use_multiview and (render.views_format == 'STEREO_3D')"], control_flow: &[], nested_functions: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.prop", "layout.column", "col.column", "sub.prop", "col.prop", "col.separator", "col.prop", "col.column", "sub.prop", "col.column", "sub.prop", "sub.prop", "layout.column", "col.separator", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "prop", receiver: "layout", target: "convergence_mode", text: "", icon: "", args: "(st, 'convergence_mode')" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:active", receiver: "sub", target: "st.convergence_mode != 'PARALLEL'", text: "", icon: "", args: "st.convergence_mode != 'PARALLEL'" },
                LayoutNode { kind: "prop", receiver: "sub", target: "convergence_distance", text: "", icon: "", args: "(st, 'convergence_distance')" },
                LayoutNode { kind: "prop", receiver: "col", target: "interocular_distance", text: "", icon: "", args: "(st, 'interocular_distance')" },
                LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_spherical_stereo", text: "", icon: "", args: "(st, 'use_spherical_stereo')" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:active", receiver: "sub", target: "st.use_spherical_stereo", text: "", icon: "", args: "st.use_spherical_stereo" },
                LayoutNode { kind: "prop", receiver: "sub", target: "use_pole_merge", text: "", icon: "", args: "(st, 'use_pole_merge')" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "set:active", receiver: "sub", target: "st.use_pole_merge", text: "", icon: "", args: "st.use_pole_merge" },
                LayoutNode { kind: "prop", receiver: "sub", target: "pole_merge_angle_from", text: "Pole Merge Angle Start", icon: "", args: "(st, 'pole_merge_angle_from', text='Pole Merge Angle Start')" },
                LayoutNode { kind: "prop", receiver: "sub", target: "pole_merge_angle_to", text: "End", icon: "", args: "(st, 'pole_merge_angle_to', text='End')" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:active", receiver: "col", target: "not use_spherical_stereo", text: "", icon: "", args: "not use_spherical_stereo" },
                LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "pivot", text: "", icon: "", args: "(st, 'pivot')" },
            ],
            checks: &[("cam.type", "NotEq 'ORTHO'"), ("st.convergence_mode", "NotEq 'PARALLEL'")], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("render", "context.scene.render"), ("st", "context.camera.stereo"), ("cam", "context.camera"), ("is_spherical_stereo", "cam.type != 'ORTHO' and render.use_spherical_stereo"), ("use_spherical_stereo", "is_spherical_stereo and st.use_spherical_stereo"), ("col", "layout.column()"), ("sub", "col.column()"), ("sub.active", "st.convergence_mode != 'PARALLEL'"), ("sub", "col.column()"), ("sub.active", "st.use_spherical_stereo"), ("sub", "col.column(align=True)"), ("sub.active", "st.use_pole_merge"), ("col", "layout.column()"), ("col.active", "not use_spherical_stereo")],
            returns: &[], control_flow: &["if"], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_camera", bases: &["CameraButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Camera",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "'Camera'"), ("bl_options", "{'DEFAULT_CLOSED'}"), ("COMPAT_ENGINES", "{'BLENDER_RENDER', 'BLENDER_EEVEE', 'BLENDER_WORKBENCH'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw_header_preset", args: &["self", "_context"], decorators: &[],
            calls: &["CAMERA_PT_presets.draw_panel_header"],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &[], control_flow: &[], nested_functions: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.prop", "col.prop", "col.column", "sub.prop", "col.column", "sub.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "sensor_fit", text: "", icon: "", args: "(cam, 'sensor_fit')" },
                LayoutNode { kind: "prop", receiver: "col", target: "sensor_width", text: "Size", icon: "", args: "(cam, 'sensor_width', text='Size')" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "set:active", receiver: "sub", target: "cam.sensor_fit == 'HORIZONTAL'", text: "", icon: "", args: "cam.sensor_fit == 'HORIZONTAL'" },
                LayoutNode { kind: "prop", receiver: "sub", target: "sensor_width", text: "Width", icon: "", args: "(cam, 'sensor_width', text='Width')" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "set:active", receiver: "sub", target: "cam.sensor_fit == 'VERTICAL'", text: "", icon: "", args: "cam.sensor_fit == 'VERTICAL'" },
                LayoutNode { kind: "prop", receiver: "sub", target: "sensor_height", text: "Height", icon: "", args: "(cam, 'sensor_height', text='Height')" },
            ],
            checks: &[("cam.sensor_fit", "Eq 'AUTO'"), ("cam.sensor_fit", "Eq 'HORIZONTAL'"), ("cam.sensor_fit", "Eq 'VERTICAL'")], assignments: &[("layout", "self.layout"), ("cam", "context.camera"), ("layout.use_property_split", "True"), ("col", "layout.column()"), ("sub", "col.column(align=True)"), ("sub.active", "cam.sensor_fit == 'HORIZONTAL'"), ("sub", "col.column(align=True)"), ("sub.active", "cam.sensor_fit == 'VERTICAL'")],
            returns: &[], control_flow: &["if"], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_camera_dof", bases: &["CameraButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Depth of Field",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "'Depth of Field'"), ("bl_options", "{'DEFAULT_CLOSED'}"), ("COMPAT_ENGINES", "{'BLENDER_EEVEE', 'BLENDER_WORKBENCH'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw_header", args: &["self", "context"], decorators: &[],
            calls: &["camera_dof_panorama_unsupported", "layout.prop"],
            layout: &[
                LayoutNode { kind: "set:enabled", receiver: "layout", target: "not camera_dof_panorama_unsupported(context, cam)", text: "", icon: "", args: "not camera_dof_panorama_unsupported(context, cam)" },
                LayoutNode { kind: "prop", receiver: "layout", target: "use_dof", text: "", icon: "", args: "(dof, 'use_dof', text='')" },
            ],
            checks: &[], assignments: &[("cam", "context.camera"), ("dof", "cam.dof"), ("layout", "self.layout"), ("layout.enabled", "not camera_dof_panorama_unsupported(context, cam)")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["camera_dof_panorama_unsupported", "layout.label", "layout.column", "col.prop", "col.prop_search", "col.column", "sub.row", "row.prop", "row.operator"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "label", receiver: "layout", target: "", text: "Panoramic Depth of Field is not supported yet", icon: "ERROR", args: "(text='Panoramic Depth of Field is not supported yet', icon='ERROR')" },
                LayoutNode { kind: "set:active", receiver: "layout", target: "dof.use_dof and (not dof_unsupported)", text: "", icon: "", args: "dof.use_dof and (not dof_unsupported)" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "focus_object", text: "Focus on Object", icon: "", args: "(dof, 'focus_object', text='Focus on Object')" },
                LayoutNode { kind: "prop_search", receiver: "col", target: "", text: "Focus on Bone", icon: "", args: "(dof, 'focus_subtarget', dof.focus_object.data, 'bones', text='Focus on Bone')" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:active", receiver: "sub", target: "dof.focus_object is None", text: "", icon: "", args: "dof.focus_object is None" },
                LayoutNode { kind: "row", receiver: "sub", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "row", target: "focus_distance", text: "Focus Distance", icon: "", args: "(dof, 'focus_distance', text='Focus Distance')" },
                LayoutNode { kind: "operator", receiver: "row", target: "ui.eyedropper_depth", text: "", icon: "EYEDROPPER", args: "('ui.eyedropper_depth', icon='EYEDROPPER', text='')" },
            ],
            checks: &[("dof.focus_object.type", "Eq 'ARMATURE'"), ("dof.focus_object", "Is None")], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("cam", "context.camera"), ("dof", "cam.dof"), ("dof_unsupported", "camera_dof_panorama_unsupported(context, cam)"), ("layout.active", "dof.use_dof and (not dof_unsupported)"), ("col", "layout.column()"), ("sub", "col.column()"), ("sub.active", "dof.focus_object is None"), ("row", "sub.row(align=True)"), ("row.operator('ui.eyedropper_depth', icon='EYEDROPPER', text='').prop_data_path", "'scene.camera.data.dof.focus_distance'")],
            returns: &[], control_flow: &["if"], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_camera_dof_aperture", bases: &["CameraButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Aperture",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "DATA_PT_camera_dof", bl_options: &[],
        attrs: &[("bl_label", "'Aperture'"), ("bl_parent_id", "'DATA_PT_camera_dof'"), ("COMPAT_ENGINES", "{'BLENDER_EEVEE', 'BLENDER_WORKBENCH'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["camera_dof_panorama_unsupported", "layout.grid_flow", "flow.column", "col.prop", "flow.column", "col.prop", "col.prop", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:active", receiver: "layout", target: "dof.use_dof and (not camera_dof_panorama_unsupported(context, cam))", text: "", icon: "", args: "dof.use_dof and (not camera_dof_panorama_unsupported(context, cam))" },
                LayoutNode { kind: "grid_flow", receiver: "layout", target: "", text: "", icon: "", args: "(row_major=True, columns=0, even_columns=True, even_rows=False, align=False)" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "aperture_fstop", text: "", icon: "", args: "(dof, 'aperture_fstop')" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "aperture_blades", text: "", icon: "", args: "(dof, 'aperture_blades')" },
                LayoutNode { kind: "prop", receiver: "col", target: "aperture_rotation", text: "", icon: "", args: "(dof, 'aperture_rotation')" },
                LayoutNode { kind: "prop", receiver: "col", target: "aperture_ratio", text: "", icon: "", args: "(dof, 'aperture_ratio')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("cam", "context.camera"), ("dof", "cam.dof"), ("layout.active", "dof.use_dof and (not camera_dof_panorama_unsupported(context, cam))"), ("flow", "layout.grid_flow(row_major=True, columns=0, even_columns=True, even_rows=False, align=False)"), ("col", "flow.column()"), ("col", "flow.column()")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_camera_background_image", bases: &["CameraButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Background Images",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "'Background Images'"), ("bl_options", "{'DEFAULT_CLOSED'}"), ("COMPAT_ENGINES", "{'BLENDER_RENDER', 'BLENDER_EEVEE', 'BLENDER_WORKBENCH'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw_header", args: &["self", "context"], decorators: &[],
            calls: &["self.layout.prop"],
            layout: &[
                LayoutNode { kind: "prop", receiver: "self.layout", target: "show_background_images", text: "", icon: "", args: "(cam, 'show_background_images', text='')" },
            ],
            checks: &[], assignments: &[("cam", "context.camera")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.operator", "enumerate", "layout.box", "box.row", "row.prop", "row.prop", "row.prop", "row.label", "row.label", "row.prop", "row.operator", "box.row", "row.prop", "box.row", "row.template_ID", "box.template_image", "box.prop", "box.column", "column.label", "column.row().prop", "column.row", "column.box", "sub.template_image_stereo_3d", "box.prop", "box.column", "column.template_ID", "column.template_movieclip", "box.column", "column.prop", "column.prop", "box.column", "col.prop", "col.prop", "col.row().prop", "col.row", "col.row().prop", "col.row", "box.row", "row.prop", "box.column", "col.prop", "col.prop", "box.column", "col.prop", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "operator", receiver: "col", target: "view3d.camera_background_image_add", text: "Add Image", icon: "", args: "('view3d.camera_background_image_add', text='Add Image')" },
                LayoutNode { kind: "set:active", receiver: "layout", target: "cam.show_background_images", text: "", icon: "", args: "cam.show_background_images" },
                LayoutNode { kind: "box", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "row", receiver: "box", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "row", target: "show_expanded", text: "", icon: "", args: "(bg, 'show_expanded', text='', emboss=False)" },
                LayoutNode { kind: "prop", receiver: "row", target: "name", text: "", icon: "", args: "(bg.image, 'name', text='', emboss=False)" },
                LayoutNode { kind: "prop", receiver: "row", target: "name", text: "", icon: "", args: "(bg.clip, 'name', text='', emboss=False)" },
                LayoutNode { kind: "label", receiver: "row", target: "", text: "Active Clip", icon: "", args: "(text='Active Clip')" },
                LayoutNode { kind: "label", receiver: "row", target: "", text: "Not Set", icon: "", args: "(text='Not Set')" },
                LayoutNode { kind: "prop", receiver: "row", target: "show_background_image", text: "", icon: "'RESTRICT_VIEW_OFF' if bg.show_background_image else 'RESTRICT_VIEW_ON'", args: "(bg, 'show_background_image', text='', emboss=False, icon='RESTRICT_VIEW_OFF' if bg.show_background_image else 'RESTRICT_VIEW_ON')" },
                LayoutNode { kind: "operator", receiver: "row", target: "view3d.camera_background_image_remove", text: "", icon: "X", args: "('view3d.camera_background_image_remove', text='', emboss=False, icon='X')" },
                LayoutNode { kind: "row", receiver: "box", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "row", target: "source", text: "", icon: "", args: "(bg, 'source', expand=True)" },
                LayoutNode { kind: "row", receiver: "box", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "template_ID", receiver: "row", target: "", text: "", icon: "", args: "(bg, 'image', open='image.open')" },
                LayoutNode { kind: "template_image", receiver: "box", target: "", text: "", icon: "", args: "(bg, 'image', bg.image_user, compact=True)" },
                LayoutNode { kind: "prop", receiver: "box", target: "use_multiview", text: "", icon: "", args: "(bg.image, 'use_multiview')" },
                LayoutNode { kind: "column", receiver: "box", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:active", receiver: "column", target: "bg.image.use_multiview", text: "", icon: "", args: "bg.image.use_multiview" },
                LayoutNode { kind: "label", receiver: "column", target: "", text: "Views Format:", icon: "", args: "(text='Views Format:')" },
                LayoutNode { kind: "prop", receiver: "column.row()", target: "views_format", text: "", icon: "", args: "(bg.image, 'views_format', expand=True)" },
                LayoutNode { kind: "row", receiver: "column", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "box", receiver: "column", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:active", receiver: "sub", target: "bg.image.views_format == 'STEREO_3D'", text: "", icon: "", args: "bg.image.views_format == 'STEREO_3D'" },
                LayoutNode { kind: "template_image_stereo_3d", receiver: "sub", target: "", text: "", icon: "", args: "(bg.image.stereo_3d_format)" },
                LayoutNode { kind: "prop", receiver: "box", target: "use_camera_clip", text: "Active Clip", icon: "", args: "(bg, 'use_camera_clip', text='Active Clip')" },
                LayoutNode { kind: "column", receiver: "box", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:active", receiver: "column", target: "not bg.use_camera_clip", text: "", icon: "", args: "not bg.use_camera_clip" },
                LayoutNode { kind: "template_ID", receiver: "column", target: "", text: "", icon: "", args: "(bg, 'clip', open='clip.open')" },
                LayoutNode { kind: "template_movieclip", receiver: "column", target: "", text: "", icon: "", args: "(bg, 'clip', compact=True)" },
                LayoutNode { kind: "column", receiver: "box", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:active", receiver: "column", target: "has_bg", text: "", icon: "", args: "has_bg" },
                LayoutNode { kind: "prop", receiver: "column", target: "use_render_undistorted", text: "", icon: "", args: "(bg.clip_user, 'use_render_undistorted')" },
                LayoutNode { kind: "prop", receiver: "column", target: "proxy_render_size", text: "", icon: "", args: "(bg.clip_user, 'proxy_render_size')" },
                LayoutNode { kind: "column", receiver: "box", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_view_as_render", text: "", icon: "", args: "(bg.image, 'use_view_as_render')" },
                LayoutNode { kind: "prop", receiver: "col", target: "alpha", text: "", icon: "", args: "(bg, 'alpha')" },
                LayoutNode { kind: "prop", receiver: "col.row()", target: "display_depth", text: "", icon: "", args: "(bg, 'display_depth', expand=True)" },
                LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col.row()", target: "frame_method", text: "", icon: "", args: "(bg, 'frame_method', expand=True)" },
                LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "row", receiver: "box", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "row", target: "offset", text: "", icon: "", args: "(bg, 'offset')" },
                LayoutNode { kind: "column", receiver: "box", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "rotation", text: "", icon: "", args: "(bg, 'rotation')" },
                LayoutNode { kind: "prop", receiver: "col", target: "scale", text: "", icon: "", args: "(bg, 'scale')" },
                LayoutNode { kind: "column", receiver: "box", target: "", text: "", icon: "", args: "(heading='Flip', heading_ctxt=i18n_contexts.id_image)" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_flip_x", text: "X", icon: "", args: "(bg, 'use_flip_x', text='X')" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_flip_y", text: "Y", icon: "", args: "(bg, 'use_flip_y', text='Y')" },
            ],
            checks: &[("bg.source", "Eq 'IMAGE'"), ("bg.source", "Eq 'MOVIE_CLIP'"), ("bg.source", "Eq 'IMAGE'"), ("bg.image", "IsNot None"), ("bg.image.views_format", "Eq 'STEREO_3D'"), ("bg.source", "Eq 'MOVIE_CLIP'"), ("bg.image", "IsNot None")], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("layout.use_property_decorate", "False"), ("cam", "context.camera"), ("use_multiview", "context.scene.render.use_multiview"), ("col", "layout.column()"), ("for (i, bg)", "enumerate(cam.background_images)"), ("layout.active", "cam.show_background_images"), ("box", "layout.box()"), ("row", "box.row(align=True)"), ("row.operator('view3d.camera_background_image_remove', text='', emboss=False, icon='X').index", "i"), ("row", "box.row()"), ("has_bg", "False"), ("row", "box.row()"), ("has_bg", "True"), ("column", "box.column()"), ("column.active", "bg.image.use_multiview"), ("sub", "column.box()"), ("sub.active", "bg.image.views_format == 'STEREO_3D'"), ("column", "box.column()"), ("column.active", "not bg.use_camera_clip"), ("has_bg", "True"), ("column", "box.column()"), ("column.active", "has_bg"), ("col", "box.column()"), ("row", "box.row()"), ("col", "box.column()"), ("col", "box.column(heading='Flip', heading_ctxt=i18n_contexts.id_image)")],
            returns: &[], control_flow: &["for", "if"], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_camera_display", bases: &["CameraButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Viewport Display",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "'Viewport Display'"), ("bl_options", "{'DEFAULT_CLOSED'}"), ("COMPAT_ENGINES", "{'BLENDER_RENDER', 'BLENDER_EEVEE', 'BLENDER_WORKBENCH'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.prop", "layout.column", "col.prop", "col.prop", "col.prop", "col.prop", "layout.column", "col.row", "row.row", "sub.prop", "sub.row", "sub.prop", "row.prop_decorator"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "col", target: "display_size", text: "Size", icon: "", args: "(cam, 'display_size', text='Size')" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(heading='Show')" },
                LayoutNode { kind: "prop", receiver: "col", target: "show_limits", text: "Limits", icon: "", args: "(cam, 'show_limits', text='Limits')" },
                LayoutNode { kind: "prop", receiver: "col", target: "show_mist", text: "Mist", icon: "", args: "(cam, 'show_mist', text='Mist')" },
                LayoutNode { kind: "prop", receiver: "col", target: "show_sensor", text: "Sensor", icon: "", args: "(cam, 'show_sensor', text='Sensor')" },
                LayoutNode { kind: "prop", receiver: "col", target: "show_name", text: "Name", icon: "", args: "(cam, 'show_name', text='Name')" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=False, heading='Passepartout')" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "col", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "row", receiver: "row", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "sub", target: "show_passepartout", text: "", icon: "", args: "(cam, 'show_passepartout', text='')" },
                LayoutNode { kind: "row", receiver: "sub", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "set:active", receiver: "sub", target: "cam.show_passepartout", text: "", icon: "", args: "cam.show_passepartout" },
                LayoutNode { kind: "prop", receiver: "sub", target: "passepartout_alpha", text: "", icon: "", args: "(cam, 'passepartout_alpha', text='')" },
                LayoutNode { kind: "prop_decorator", receiver: "row", target: "", text: "", icon: "", args: "(cam, 'passepartout_alpha')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("cam", "context.camera"), ("col", "layout.column(align=True)"), ("col", "layout.column(heading='Show')"), ("col", "layout.column(align=False, heading='Passepartout')"), ("col.use_property_decorate", "False"), ("row", "col.row(align=True)"), ("sub", "row.row(align=True)"), ("sub", "sub.row(align=True)"), ("sub.active", "cam.show_passepartout")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_camera_display_composition_guides", bases: &["CameraButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Composition Guides",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "DATA_PT_camera_display", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "'Composition Guides'"), ("bl_parent_id", "'DATA_PT_camera_display'"), ("bl_options", "{'DEFAULT_CLOSED'}"), ("COMPAT_ENGINES", "{'BLENDER_RENDER', 'BLENDER_EEVEE', 'BLENDER_WORKBENCH'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["self.draw_panel"],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &[], control_flow: &[], nested_functions: &[] },
        MethodDef { name: "draw_panel", args: &["cls", "layout", "camera"], decorators: &["classmethod"],
            calls: &["layout.prop", "layout.column", "col.prop", "col.prop", "layout.column", "col.prop", "col.prop", "col.prop", "layout.column", "col.prop", "col.prop", "layout.column", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "prop", receiver: "layout", target: "show_composition_thirds", text: "", icon: "", args: "(camera, 'show_composition_thirds')" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(heading='Center', align=True)" },
                LayoutNode { kind: "prop", receiver: "col", target: "show_composition_center", text: "", icon: "", args: "(camera, 'show_composition_center')" },
                LayoutNode { kind: "prop", receiver: "col", target: "show_composition_center_diagonal", text: "Diagonal", icon: "", args: "(camera, 'show_composition_center_diagonal', text='Diagonal')" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(heading='Golden', align=True)" },
                LayoutNode { kind: "prop", receiver: "col", target: "show_composition_golden", text: "Ratio", icon: "", args: "(camera, 'show_composition_golden', text='Ratio')" },
                LayoutNode { kind: "prop", receiver: "col", target: "show_composition_golden_tria_a", text: "Triangle A", icon: "", args: "(camera, 'show_composition_golden_tria_a', text='Triangle A')" },
                LayoutNode { kind: "prop", receiver: "col", target: "show_composition_golden_tria_b", text: "Triangle B", icon: "", args: "(camera, 'show_composition_golden_tria_b', text='Triangle B')" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(heading='Harmony', align=True)" },
                LayoutNode { kind: "prop", receiver: "col", target: "show_composition_harmony_tri_a", text: "Triangle A", icon: "", args: "(camera, 'show_composition_harmony_tri_a', text='Triangle A')" },
                LayoutNode { kind: "prop", receiver: "col", target: "show_composition_harmony_tri_b", text: "Triangle B", icon: "", args: "(camera, 'show_composition_harmony_tri_b', text='Triangle B')" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "composition_guide_color", text: "Color", icon: "", args: "(camera, 'composition_guide_color', text='Color')" },
            ],
            checks: &[], assignments: &[("layout.use_property_split", "True"), ("col", "layout.column(heading='Center', align=True)"), ("col", "layout.column(heading='Golden', align=True)"), ("col", "layout.column(heading='Harmony', align=True)"), ("col", "layout.column()")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_camera_safe_areas", bases: &["CameraButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Safe Areas",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "'Safe Areas'"), ("bl_options", "{'DEFAULT_CLOSED'}"), ("COMPAT_ENGINES", "{'BLENDER_RENDER', 'BLENDER_EEVEE', 'BLENDER_WORKBENCH'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw_header", args: &["self", "context"], decorators: &[],
            calls: &["self.layout.prop"],
            layout: &[
                LayoutNode { kind: "prop", receiver: "self.layout", target: "show_safe_areas", text: "", icon: "", args: "(cam, 'show_safe_areas', text='')" },
            ],
            checks: &[], assignments: &[("cam", "context.camera")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        MethodDef { name: "draw_header_preset", args: &["self", "_context"], decorators: &[],
            calls: &["CAMERA_PT_safe_areas_presets.draw_panel_header"],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &[], control_flow: &[], nested_functions: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.column", "sub.prop", "sub.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:active", receiver: "layout", target: "camera.show_safe_areas", text: "", icon: "", args: "camera.show_safe_areas" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "sub", target: "title", text: "", icon: "", args: "(safe_data, 'title', slider=True)" },
                LayoutNode { kind: "prop", receiver: "sub", target: "action", text: "", icon: "", args: "(safe_data, 'action', slider=True)" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("safe_data", "context.scene.safe_areas"), ("camera", "context.camera"), ("layout.use_property_split", "True"), ("layout.active", "camera.show_safe_areas"), ("col", "layout.column()"), ("sub", "col.column()")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_camera_safe_areas_center_cut", bases: &["CameraButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Center-Cut Safe Areas",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "DATA_PT_camera_safe_areas", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "'Center-Cut Safe Areas'"), ("bl_parent_id", "'DATA_PT_camera_safe_areas'"), ("bl_options", "{'DEFAULT_CLOSED'}"), ("COMPAT_ENGINES", "{'BLENDER_RENDER', 'BLENDER_EEVEE', 'BLENDER_WORKBENCH'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw_header", args: &["self", "context"], decorators: &[],
            calls: &["layout.prop"],
            layout: &[
                LayoutNode { kind: "set:active", receiver: "layout", target: "cam.show_safe_areas", text: "", icon: "", args: "cam.show_safe_areas" },
                LayoutNode { kind: "prop", receiver: "layout", target: "show_safe_center", text: "", icon: "", args: "(cam, 'show_safe_center', text='')" },
            ],
            checks: &[], assignments: &[("cam", "context.camera"), ("layout", "self.layout"), ("layout.active", "cam.show_safe_areas")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.prop", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:active", receiver: "layout", target: "camera.show_safe_areas and camera.show_safe_center", text: "", icon: "", args: "camera.show_safe_areas and camera.show_safe_center" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "title_center", text: "", icon: "", args: "(safe_data, 'title_center', slider=True)" },
                LayoutNode { kind: "prop", receiver: "col", target: "action_center", text: "", icon: "", args: "(safe_data, 'action_center', slider=True)" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("safe_data", "context.scene.safe_areas"), ("camera", "context.camera"), ("layout.use_property_split", "True"), ("layout.active", "camera.show_safe_areas and camera.show_safe_center"), ("col", "layout.column()")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_camera_animation", bases: &["CameraButtonsPanel", "PropertiesAnimationMixin", "PropertyPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("COMPAT_ENGINES", "{'BLENDER_RENDER', 'BLENDER_EEVEE', 'BLENDER_WORKBENCH'}"), ("_animated_id_context_property", "'camera'")],
        properties: &[],
        methods: &[],
    },
    ClassDef {
        name: "DATA_PT_custom_props_camera", bases: &["CameraButtonsPanel", "PropertyPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("COMPAT_ENGINES", "{'BLENDER_RENDER', 'BLENDER_EEVEE', 'BLENDER_WORKBENCH'}"), ("_context_path", "'object.data'"), ("_property_type", "bpy.types.Camera")],
        properties: &[],
        methods: &[],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
    MethodDef { name: "camera_dof_panorama_unsupported", args: &["context", "cam"], decorators: &[],
        calls: &[],
        layout: &[],
        checks: &[("context.engine", "Eq 'BLENDER_EEVEE'"), ("cam.type", "Eq 'PANO'")], assignments: &[],
        returns: &["context.engine == 'BLENDER_EEVEE' and cam.type == 'PANO'"], control_flow: &[], nested_functions: &[] },
];
pub const REGISTERED_CLASSES: &[&str] = &["CAMERA_PT_presets", "CAMERA_PT_safe_areas_presets", "DATA_PT_context_camera", "DATA_PT_lens", "DATA_PT_camera_dof", "DATA_PT_camera_dof_aperture", "DATA_PT_camera", "DATA_PT_camera_stereoscopy", "DATA_PT_camera_safe_areas", "DATA_PT_camera_safe_areas_center_cut", "DATA_PT_camera_background_image", "DATA_PT_camera_display", "DATA_PT_camera_display_composition_guides", "DATA_PT_camera_animation", "DATA_PT_custom_props_camera"];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[("classes", "(CAMERA_PT_presets, CAMERA_PT_safe_areas_presets, DATA_PT_context_camera, DATA_PT_lens, DATA_PT_camera_dof, DATA_PT_camera_dof_aperture, DATA_PT_camera, DATA_PT_camera_stereoscopy, DATA_PT_camera_safe_areas, DATA_PT_camera_safe_areas_center_cut, DATA_PT_camera_background_image, DATA_PT_camera_display, DATA_PT_camera_display_composition_guides, DATA_PT_camera_animation, DATA_PT_custom_props_camera)")];
pub const SCRIPT_CALLS: &[&str] = &["register_class(cls)"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 16); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 1); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "CameraButtonsPanel"); assert!(class_by_name("CameraButtonsPanel").is_some()); }
    #[test] fn last_class() { assert_eq!(CLASSES[CLASSES.len() - 1].name, "DATA_PT_custom_props_camera"); }
    #[test] fn layout_count() { assert_eq!(layout_node_count(), 202); }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
    #[test] fn original_identity() { assert_eq!(ORIGINAL_PATH, "scripts/startup/bl_ui/properties_data_camera.py"); assert_eq!(ORIGINAL_LINES, 615); }
}
