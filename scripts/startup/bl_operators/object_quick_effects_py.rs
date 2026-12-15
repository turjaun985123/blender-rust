//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_operators/object_quick_effects.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order, with full call arguments), poll comparisons and call
//! sequences are preserved as data over local stand-in types; no Blender
//! host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_operators/object_quick_effects.py";
pub const ORIGINAL_LINES: u32 = 671;
pub const STATUS: &str = "written-partial: bpy runtime/host objects, RNA registration and operator execution not modelled; registration/property/layout/call/check/assignment tables extracted in full as data over stand-ins";
pub const MODULE_DOC: &str = "";
pub const IMPORTS: &[&str] = &["mathutils: Vector", "bpy", "bpy.types: Operator", "bpy.props: BoolProperty, EnumProperty, FloatProperty, IntProperty", "bpy.app.translations: pgettext_rpt as rpt_, pgettext_data as data_", "QuickFur.execute: os", "QuickFur.execute: collections: namedtuple"];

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
        name: "ObjectModeOperator", bases: &[], decorators: &[],
        keywords: &[],
        doc: "",
        bl_idname: "", bl_label: "", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            doc: "", return_annotation: "",
            calls: &[],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &["context.mode == 'OBJECT'"], raises: &[], control_flow: &[],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "QuickFur", bases: &["ObjectModeOperator", "Operator"], decorators: &[],
        keywords: &[],
        doc: "Add a fur setup to the selected objects",
        bl_idname: "object.quick_fur", bl_label: "Quick Fur", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["REGISTER", "UNDO"],
        attrs: &[("__doc__", "Add a fur setup to the selected objects"), ("bl_idname", "'object.quick_fur'"), ("bl_label", "'Quick Fur'"), ("bl_options", "{'REGISTER', 'UNDO'}"), ("density: EnumProperty(name='Density', items=(('LOW', 'Low', ''), ('MEDIUM', 'Medium', ''), ('HIGH', 'High', '')), default='MEDIUM')", ""), ("length: FloatProperty(name='Length', min=0.001, max=100, soft_min=0.01, soft_max=10, default=0.1, subtype='DISTANCE')", ""), ("radius: FloatProperty(name='Hair Radius', min=0.0, max=10, soft_min=0.0001, soft_max=0.1, default=0.001, subtype='DISTANCE')", ""), ("view_percentage: FloatProperty(name='View Percentage', min=0.0, max=1.0, default=1.0, subtype='FACTOR')", ""), ("apply_hair_guides: BoolProperty(name='Apply Hair Guides', default=True)", ""), ("use_noise: BoolProperty(name='Noise', default=True)", ""), ("use_frizz: BoolProperty(name='Frizz', default=True)", "")],
        properties: &[
            PropertyDef { name: "density", kind: "EnumProperty", args: &[("name", "'Density'"), ("items", "(('LOW', 'Low', ''), ('MEDIUM', 'Medium', ''), ('HIGH', 'High', ''))"), ("default", "'MEDIUM'")] },
            PropertyDef { name: "length", kind: "FloatProperty", args: &[("name", "'Length'"), ("min", "0.001"), ("max", "100"), ("soft_min", "0.01"), ("soft_max", "10"), ("default", "0.1"), ("subtype", "'DISTANCE'")] },
            PropertyDef { name: "radius", kind: "FloatProperty", args: &[("name", "'Hair Radius'"), ("min", "0.0"), ("max", "10"), ("soft_min", "0.0001"), ("soft_max", "0.1"), ("default", "0.001"), ("subtype", "'DISTANCE'")] },
            PropertyDef { name: "view_percentage", kind: "FloatProperty", args: &[("name", "'View Percentage'"), ("min", "0.0"), ("max", "1.0"), ("default", "1.0"), ("subtype", "'FACTOR'")] },
            PropertyDef { name: "apply_hair_guides", kind: "BoolProperty", args: &[("name", "'Apply Hair Guides'"), ("default", "True")] },
            PropertyDef { name: "use_noise", kind: "BoolProperty", args: &[("name", "'Noise'"), ("default", "True")] },
            PropertyDef { name: "use_frizz", kind: "BoolProperty", args: &[("name", "'Frizz'"), ("default", "True")] },
        ],
        methods: &[
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["self.report({'ERROR'}, 'Select at least one mesh object')", "os.path.join(bpy.utils.system_resource('DATAFILES'), 'assets', 'nodes', 'procedural_hair_node_assets.blend')", "bpy.utils.system_resource('DATAFILES')", "attr_name_pairs.append(('noise', 'Hair Curves Noise'))", "attr_name_pairs.append(('frizz', 'Frizz Hair Curves'))", "namedtuple('NodeGroupData', tuple((v for v, _ in attr_name_pairs)))", "tuple((v for v, _ in attr_name_pairs))", "bpy.data.libraries.load(asset_library_filepath, link=True, pack=True, set_fake=False)", "data_dst.node_groups.extend([name for _, name in attr_name_pairs])", "NodeGroupData(*(node_groups_name_map[name] for _, name in attr_name_pairs))", "bpy.data.materials.new(data_('Fur Material'))", "data_('Fur Material')", "len(mesh.uv_layers)", "context.temp_override(active_object=mesh_object)", "bpy.ops.object.curves_empty_hair_add()", "curves.materials.append(material)", "curves_object.modifiers.new(name=data_('Generate'), type='NODES')", "data_('Generate')", "curves_object.modifiers.new(name=data_('Set Hair Curve Profile'), type='NODES')", "data_('Set Hair Curve Profile')", "curves_object.modifiers.new(name=data_('Interpolate Hair Curves'), type='NODES')", "data_('Interpolate Hair Curves')", "curves_object.modifiers.new(name=data_('Hair Curves Noise'), type='NODES')", "data_('Hair Curves Noise')", "curves_object.modifiers.new(name=data_('Frizz Hair Curves'), type='NODES')", "data_('Frizz Hair Curves')", "context.temp_override(object=curves_object)", "bpy.ops.object.modifier_apply(modifier=generate_modifier.name)", "curves_object.modifiers.move(0, len(curves_object.modifiers) - 1)", "len(curves_object.modifiers)", "hasattr(modifier, 'show_group_selector')", "self.report({'WARNING'}, 'Mesh has no face area')", "self.report({'WARNING'}, 'Mesh UV map required')", "self.report({'WARNING'}, 'Unable to apply \"Generate\" modifier')"],
            layout: &[],
            checks: &[("comprehension-if", "obj.type == 'MESH'"), ("if", "not mesh_objects"), ("if", "self.density == 'LOW'"), ("if", "self.density == 'MEDIUM'"), ("if", "self.density == 'HIGH'"), ("if", "self.use_noise"), ("if", "self.use_frizz"), ("if", "len(mesh.uv_layers) == 0"), ("if", "area == 0.0"), ("if", "self.use_noise"), ("if", "self.use_frizz"), ("if", "self.apply_hair_guides"), ("if", "hasattr(modifier, 'show_group_selector')"), ("if", "mesh_with_zero_area"), ("if", "mesh_missing_uv_map"), ("if", "modifier_apply_error and (not mesh_with_zero_area)")], assignments: &[("for obj", "context.selected_objects"), ("for (v, _)", "attr_name_pairs"), ("for (_, name)", "attr_name_pairs"), ("for id", "data_dst.node_groups"), ("for (_, name)", "attr_name_pairs"), ("mesh_objects", "[obj for obj in context.selected_objects if obj.type == 'MESH']"), ("count", "1000"), ("count", "10000"), ("count", "100000"), ("asset_library_filepath", "os.path.join(bpy.utils.system_resource('DATAFILES'), 'assets', 'nodes', 'procedural_hair_node_assets.blend')"), ("attr_name_pairs", "[('generate', 'Generate Hair Curves'), ('interpolate', 'Interpolate Hair Curves'), ('radius', 'Set Hair Curve Profile')]"), ("NodeGroupData", "namedtuple('NodeGroupData', tuple((v for v, _ in attr_name_pairs)))"), ("(data_src, data_dst)", "bpy.data.libraries.load(asset_library_filepath, link=True, pack=True, set_fake=False)"), ("node_groups_name_map", "{id.name: id for id in data_dst.node_groups}"), ("node_groups", "NodeGroupData(*(node_groups_name_map[name] for _, name in attr_name_pairs))"), ("material", "bpy.data.materials.new(data_('Fur Material'))"), ("mesh_with_zero_area", "False"), ("mesh_missing_uv_map", "False"), ("modifier_apply_error", "False"), ("for mesh_object", "mesh_objects"), ("mesh", "mesh_object.data"), ("mesh_missing_uv_map", "True"), ("curves_object", "context.active_object"), ("curves", "curves_object.data"), ("area", "0.0"), ("for poly", "mesh.polygons"), ("area +=", "poly.area"), ("mesh_with_zero_area", "True"), ("density", "10"), ("density", "count / area"), ("generate_modifier", "curves_object.modifiers.new(name=data_('Generate'), type='NODES')"), ("generate_modifier.node_group", "node_groups.generate"), ("generate_modifier.properties.inputs.Input_12.value", "True"), ("generate_modifier.properties.inputs.Input_20.value", "self.length"), ("generate_modifier.properties.inputs.Input_22.value", "material"), ("generate_modifier.properties.inputs.Input_15.value", "density * 0.01"), ("radius_modifier", "curves_object.modifiers.new(name=data_('Set Hair Curve Profile'), type='NODES')"), ("radius_modifier.node_group", "node_groups.radius"), ("radius_modifier.properties.inputs.Input_3.value", "self.radius"), ("interpolate_modifier", "curves_object.modifiers.new(name=data_('Interpolate Hair Curves'), type='NODES')"), ("interpolate_modifier.node_group", "node_groups.interpolate"), ("interpolate_modifier.properties.inputs.Input_12.value", "True"), ("interpolate_modifier.properties.inputs.Input_15.value", "density"), ("interpolate_modifier.properties.inputs.Input_17.value", "self.view_percentage"), ("interpolate_modifier.properties.inputs.Input_24.value", "True"), ("noise_modifier", "curves_object.modifiers.new(name=data_('Hair Curves Noise'), type='NODES')"), ("noise_modifier.node_group", "node_groups.noise"), ("frizz_modifier", "curves_object.modifiers.new(name=data_('Frizz Hair Curves'), type='NODES')"), ("frizz_modifier.node_group", "node_groups.frizz"), ("modifier_apply_error", "True"), ("for modifier", "curves_object.modifiers"), ("modifier.show_group_selector", "False")],
            returns: &["{'CANCELLED'}", "{'FINISHED'}"], raises: &[], control_flow: &["if not mesh_objects", "if self.density == 'LOW'", "if self.density == 'MEDIUM'", "if self.density == 'HIGH'", "if self.use_noise", "if self.use_frizz", "with bpy.data.libraries.load(asset_library_filepath, link=True, pack=True, set_fake=False) as (data_src, data_dst)", "for mesh_object in mesh_objects", "if len(mesh.uv_layers) == 0", "continue", "with context.temp_override(active_object=mesh_object)", "for poly in mesh.polygons", "if area == 0.0", "if self.use_noise", "if self.use_frizz", "if self.apply_hair_guides", "with context.temp_override(object=curves_object)", "try", "except Exception", "for modifier in curves_object.modifiers", "if hasattr(modifier, 'show_group_selector')", "if mesh_with_zero_area", "if mesh_missing_uv_map", "if modifier_apply_error and (not mesh_with_zero_area)"],
            other_statements: &["import os", "from collections import namedtuple", "del data_src", "del node_groups_name_map"],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "QuickExplode", bases: &["ObjectModeOperator", "Operator"], decorators: &[],
        keywords: &[],
        doc: "Make selected objects explode",
        bl_idname: "object.quick_explode", bl_label: "Quick Explode", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["REGISTER", "UNDO"],
        attrs: &[("__doc__", "Make selected objects explode"), ("bl_idname", "'object.quick_explode'"), ("bl_label", "'Quick Explode'"), ("bl_options", "{'REGISTER', 'UNDO'}"), ("style: EnumProperty(name='Explode Style', items=(('EXPLODE', 'Explode', ''), ('BLEND', 'Blend', '')), default='EXPLODE')", ""), ("amount: IntProperty(name='Number of Pieces', min=2, max=10000, soft_min=2, soft_max=10000, default=100)", ""), ("frame_duration: IntProperty(name='Duration', min=1, max=300000, soft_min=1, soft_max=10000, default=50)", ""), ("frame_start: IntProperty(name='Start Frame', min=1, max=300000, soft_min=1, soft_max=10000, default=1)", ""), ("frame_end: IntProperty(name='End Frame', min=1, max=300000, soft_min=1, soft_max=10000, default=10)", ""), ("velocity: FloatProperty(name='Outwards Velocity', min=0, max=300000, soft_min=0, soft_max=10, default=1)", ""), ("fade: BoolProperty(name='Fade', description='Fade the pieces over time', default=True)", "")],
        properties: &[
            PropertyDef { name: "style", kind: "EnumProperty", args: &[("name", "'Explode Style'"), ("items", "(('EXPLODE', 'Explode', ''), ('BLEND', 'Blend', ''))"), ("default", "'EXPLODE'")] },
            PropertyDef { name: "amount", kind: "IntProperty", args: &[("name", "'Number of Pieces'"), ("min", "2"), ("max", "10000"), ("soft_min", "2"), ("soft_max", "10000"), ("default", "100")] },
            PropertyDef { name: "frame_duration", kind: "IntProperty", args: &[("name", "'Duration'"), ("min", "1"), ("max", "300000"), ("soft_min", "1"), ("soft_max", "10000"), ("default", "50")] },
            PropertyDef { name: "frame_start", kind: "IntProperty", args: &[("name", "'Start Frame'"), ("min", "1"), ("max", "300000"), ("soft_min", "1"), ("soft_max", "10000"), ("default", "1")] },
            PropertyDef { name: "frame_end", kind: "IntProperty", args: &[("name", "'End Frame'"), ("min", "1"), ("max", "300000"), ("soft_min", "1"), ("soft_max", "10000"), ("default", "10")] },
            PropertyDef { name: "velocity", kind: "FloatProperty", args: &[("name", "'Outwards Velocity'"), ("min", "0"), ("max", "300000"), ("soft_min", "0"), ("soft_max", "10"), ("default", "1")] },
            PropertyDef { name: "fade", kind: "BoolProperty", args: &[("name", "'Fade'"), ("description", "'Fade the pieces over time'"), ("default", "True")] },
        ],
        methods: &[
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["context.copy()", "self.report({'ERROR'}, 'Active object is not a mesh')", "mesh_objects.insert(0, obj_act)", "len(mesh_objects)", "self.report({'ERROR'}, 'Select two mesh objects')", "self.report({'ERROR'}, 'Select at least one mesh object')", "self.report({'ERROR'}, rpt_('Object {!r} already has a particle system').format(obj.name))", "rpt_('Object {!r} already has a particle system').format(obj.name)", "rpt_('Object {!r} already has a particle system')", "context.temp_override(**context_override)", "bpy.ops.object.particle_system_add()", "obj.modifiers.new(name=data_('Explode'), type='EXPLODE')", "data_('Explode')", "obj.data.uv_layers.new(name=data_('Explode fade'))", "data_('Explode fade')", "object_ensure_material(obj, data_('Explode Fade'))", "data_('Explode Fade')", "nodes.new('ShaderNodeOutputMaterial')", "nodes.new('ShaderNodeBsdfPrincipled')", "nodes.new('ShaderNodeMixShader')", "mat.node_tree.links.new(node_surface.outputs[0], node_mix.inputs[1])", "mat.node_tree.links.new(node_mix.outputs['Shader'], node_out_mat.inputs['Surface'])", "nodes.new('ShaderNodeBsdfTransparent')", "mat.node_tree.links.new(node_trans.outputs['BSDF'], node_mix.inputs[2])", "nodes.new('ShaderNodeValToRGB')", "mat.node_tree.links.new(node_ramp.outputs['Alpha'], node_mix.inputs['Fac'])", "nodes.new('ShaderNodeSeparateXYZ')", "mat.node_tree.links.new(node_sep.outputs['X'], node_ramp.inputs['Fac'])", "nodes.new('ShaderNodeUVMap')", "mat.node_tree.links.new(node_uv.outputs['UV'], node_sep.inputs['Vector'])", "context.temp_override(**context_override)", "bpy.ops.particle.new_target()", "bpy.ops.particle.new_target()"],
            layout: &[],
            checks: &[("comprehension-if", "obj.type == 'MESH' and obj != obj_act"), ("if", "obj_act is None or obj_act.type != 'MESH'"), ("if", "self.style == 'BLEND' and len(mesh_objects) != 2"), ("if", "not mesh_objects"), ("if", "obj.particle_systems"), ("if", "self.style == 'BLEND'"), ("if", "self.fade"), ("if", "self.style == 'BLEND'"), ("if", "obj == to_obj"), ("if", "self.style == 'BLEND'"), ("if", "obj == from_obj")], assignments: &[("for obj", "context.selected_objects"), ("context_override", "context.copy()"), ("obj_act", "context.active_object"), ("mesh_objects", "[obj for obj in context.selected_objects if obj.type == 'MESH' and obj != obj_act]"), ("self.style", "'EXPLODE'"), ("for obj", "mesh_objects"), ("from_obj", "mesh_objects[1]"), ("to_obj", "mesh_objects[0]"), ("for obj", "mesh_objects"), ("context_override['object']", "obj"), ("settings", "obj.particle_systems[-1].settings"), ("settings.count", "self.amount"), ("settings.frame_end", "self.frame_end - self.frame_duration"), ("settings.frame_start", "self.frame_start"), ("settings.lifetime", "self.frame_duration"), ("settings.normal_factor", "self.velocity"), ("settings.render_type", "'NONE'"), ("explode", "obj.modifiers.new(name=data_('Explode'), type='EXPLODE')"), ("explode.use_edge_cut", "True"), ("explode.show_dead", "False"), ("uv", "obj.data.uv_layers.new(name=data_('Explode fade'))"), ("explode.particle_uv", "uv.name"), ("mat", "object_ensure_material(obj, data_('Explode Fade'))"), ("mat.surface_render_method", "'DITHERED'"), ("nodes", "mat.node_tree.nodes"), ("node_out_mat", "nodes.new('ShaderNodeOutputMaterial')"), ("node_surface", "nodes.new('ShaderNodeBsdfPrincipled')"), ("nodes.active", "node_out_mat"), ("node_x", "node_surface.location[0]"), ("node_y", "node_surface.location[1] - 400"), ("offset_x", "200"), ("node_out_mat.location[0]", "node_x + node_surface.width + offset_x"), ("node_mix", "nodes.new('ShaderNodeMixShader')"), ("node_mix.location", "(node_x - offset_x, node_y)"), ("offset_x +=", "200"), ("node_trans", "nodes.new('ShaderNodeBsdfTransparent')"), ("node_trans.location", "(node_x - offset_x, node_y)"), ("offset_x +=", "200"), ("node_ramp", "nodes.new('ShaderNodeValToRGB')"), ("node_ramp.location", "(node_x - offset_x, node_y)"), ("offset_x +=", "200"), ("color_ramp", "node_ramp.color_ramp"), ("color_ramp.elements[0].color[3]", "0.0"), ("color_ramp.elements[1].color[3]", "1.0"), ("color_ramp.elements[0].position", "0.333"), ("color_ramp.elements[1].position", "0.666"), ("color_ramp.elements[0].color[3]", "1.0"), ("color_ramp.elements[1].color[3]", "0.0"), ("node_sep", "nodes.new('ShaderNodeSeparateXYZ')"), ("node_sep.location", "(node_x - offset_x, node_y)"), ("offset_x +=", "200"), ("node_uv", "nodes.new('ShaderNodeUVMap')"), ("node_uv.location", "(node_x - offset_x, node_y)"), ("node_uv.uv_map", "uv.name"), ("settings.physics_type", "'KEYED'"), ("settings.use_emit_random", "False"), ("settings.rotation_mode", "'NOR'"), ("psys", "obj.particle_systems[-1]"), ("context_override['particle_system']", "obj.particle_systems[-1]"), ("psys.targets[1].object", "to_obj"), ("psys.targets[0].object", "from_obj"), ("settings.normal_factor", "-self.velocity"), ("explode.show_unborn", "False"), ("explode.show_dead", "True"), ("settings.factor_random", "self.velocity"), ("settings.angular_velocity_factor", "self.velocity / 10.0")],
            returns: &["{'CANCELLED'}", "{'CANCELLED'}", "{'CANCELLED'}", "{'CANCELLED'}", "{'FINISHED'}"], raises: &[], control_flow: &["if obj_act is None or obj_act.type != 'MESH'", "if self.style == 'BLEND' and len(mesh_objects) != 2", "if not mesh_objects", "for obj in mesh_objects", "if obj.particle_systems", "if self.style == 'BLEND'", "for obj in mesh_objects", "with context.temp_override(**context_override)", "if self.fade", "if self.style == 'BLEND'", "if obj == to_obj", "if self.style == 'BLEND'", "with context.temp_override(**context_override)", "if obj == from_obj"],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "invoke", args: &["self", "context", "_event"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["self.execute(context)"],
            layout: &[],
            checks: &[], assignments: &[("self.frame_start", "context.scene.frame_current"), ("self.frame_end", "self.frame_start + self.frame_duration")],
            returns: &["self.execute(context)"], raises: &[], control_flow: &[],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "QuickSmoke", bases: &["ObjectModeOperator", "Operator"], decorators: &[],
        keywords: &[],
        doc: "Use selected objects as smoke emitters",
        bl_idname: "object.quick_smoke", bl_label: "Quick Smoke", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["REGISTER", "UNDO"],
        attrs: &[("__doc__", "Use selected objects as smoke emitters"), ("bl_idname", "'object.quick_smoke'"), ("bl_label", "'Quick Smoke'"), ("bl_options", "{'REGISTER', 'UNDO'}"), ("style: EnumProperty(name='Smoke Style', items=(('SMOKE', 'Smoke', ''), ('FIRE', 'Fire', ''), ('BOTH', 'Smoke & Fire', '')), default='SMOKE')", ""), ("show_flows: BoolProperty(name='Render Smoke Objects', description='Keep the smoke objects visible during rendering', default=False)", "")],
        properties: &[
            PropertyDef { name: "style", kind: "EnumProperty", args: &[("name", "'Smoke Style'"), ("items", "(('SMOKE', 'Smoke', ''), ('FIRE', 'Fire', ''), ('BOTH', 'Smoke & Fire', ''))"), ("default", "'SMOKE'")] },
            PropertyDef { name: "show_flows", kind: "BoolProperty", args: &[("name", "'Render Smoke Objects'"), ("description", "'Keep the smoke objects visible during rendering'"), ("default", "False")] },
        ],
        methods: &[
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["self.report({'ERROR'}, 'Built without Fluid modifier')", "Vector((100000.0, 100000.0, 100000.0))", "self.report({'ERROR'}, 'Select at least one mesh object')", "obj.modifiers.new(name=data_('Fluid'), type='FLUID')", "data_('Fluid')", "obj_bb_minmax(obj, min_co, max_co)", "bpy.ops.mesh.primitive_cube_add()", "data_('Smoke Domain')", "Vector((0.0, 0.0, 1.0))", "Vector((1.0, 1.0, 2.0))", "obj.modifiers.new(name=data_('Fluid'), type='FLUID')", "data_('Fluid')", "bpy.ops.object.material_slot_add()", "bpy.data.materials.new(data_('Smoke Domain Material'))", "data_('Smoke Domain Material')", "nodes.clear()", "nodes.new(type='ShaderNodeOutputMaterial')", "grid_location(6, 1)", "nodes.new(type='ShaderNodeVolumePrincipled')", "grid_location(4, 1)", "links.new(node_principled.outputs['Volume'], node_out.inputs['Volume'])"],
            layout: &[],
            checks: &[("comprehension-if", "obj.type == 'MESH'"), ("if", "not bpy.app.build_options.fluid"), ("if", "not mesh_objects"), ("if", "not self.show_flows"), ("if", "self.style == {'FIRE', 'BOTH'}"), ("if", "bpy.app.build_options.openvdb"), ("if", "self.style in {'FIRE', 'BOTH'}")], assignments: &[("for obj", "context.selected_objects"), ("mesh_objects", "[obj for obj in context.selected_objects if obj.type == 'MESH']"), ("min_co", "Vector((100000.0, 100000.0, 100000.0))"), ("max_co", "-min_co"), ("for obj", "mesh_objects"), ("fluid", "obj.modifiers.new(name=data_('Fluid'), type='FLUID')"), ("fluid.fluid_type", "'FLOW'"), ("fluid.flow_settings.flow_type", "self.style"), ("fluid.flow_settings.flow_behavior", "'INFLOW'"), ("fluid.flow_settings.surface_distance", "1.0"), ("obj.display_type", "'WIRE'"), ("obj", "context.active_object"), ("obj.name", "data_('Smoke Domain')"), ("obj.location", "0.5 * (max_co + min_co) + Vector((0.0, 0.0, 1.0))"), ("obj.scale", "0.5 * (max_co - min_co) + Vector((1.0, 1.0, 2.0))"), ("fluid", "obj.modifiers.new(name=data_('Fluid'), type='FLUID')"), ("fluid.fluid_type", "'DOMAIN'"), ("fluid.domain_settings.cfl_condition", "4.0"), ("fluid.domain_settings.use_noise", "True"), ("fluid.domain_settings.cache_data_format", "'OPENVDB'"), ("mat", "bpy.data.materials.new(data_('Smoke Domain Material'))"), ("obj.material_slots[0].material", "mat"), ("tree", "mat.node_tree"), ("nodes", "tree.nodes"), ("links", "tree.links"), ("node_out", "nodes.new(type='ShaderNodeOutputMaterial')"), ("node_out.location", "grid_location(6, 1)"), ("node_principled", "nodes.new(type='ShaderNodeVolumePrincipled')"), ("node_principled.location", "grid_location(4, 1)"), ("node_principled.inputs['Density'].default_value", "5.0"), ("node_principled.inputs['Blackbody Intensity'].default_value", "1.0")],
            returns: &["{'CANCELLED'}", "{'CANCELLED'}", "{'FINISHED'}"], raises: &[], control_flow: &["if not bpy.app.build_options.fluid", "if not mesh_objects", "for obj in mesh_objects", "if not self.show_flows", "if self.style == {'FIRE', 'BOTH'}", "if bpy.app.build_options.openvdb", "if self.style in {'FIRE', 'BOTH'}"],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "QuickLiquid", bases: &["Operator"], decorators: &[],
        keywords: &[],
        doc: "Make selected objects liquid",
        bl_idname: "object.quick_liquid", bl_label: "Quick Liquid", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["REGISTER", "UNDO"],
        attrs: &[("__doc__", "Make selected objects liquid"), ("bl_idname", "'object.quick_liquid'"), ("bl_label", "'Quick Liquid'"), ("bl_options", "{'REGISTER', 'UNDO'}"), ("show_flows: BoolProperty(name='Render Liquid Objects', description='Keep the liquid objects visible during rendering', default=False)", "")],
        properties: &[
            PropertyDef { name: "show_flows", kind: "BoolProperty", args: &[("name", "'Render Liquid Objects'"), ("description", "'Keep the liquid objects visible during rendering'"), ("default", "False")] },
        ],
        methods: &[
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["self.report({'ERROR'}, 'Built without Fluid modifier')", "Vector((100000.0, 100000.0, 100000.0))", "self.report({'ERROR'}, 'Select at least one mesh object')", "obj.modifiers.new(name=data_('Fluid'), type='FLUID')", "data_('Fluid')", "obj_bb_minmax(obj, min_co, max_co)", "bpy.ops.mesh.primitive_cube_add(align='WORLD')", "data_('Liquid Domain')", "Vector((0.0, 0.0, -1.0))", "Vector((1.0, 1.0, 2.0))", "obj.modifiers.new(name=data_('Fluid'), type='FLUID')", "data_('Fluid')", "bpy.ops.object.shade_smooth()", "bpy.ops.object.material_slot_add()", "bpy.data.materials.new(data_('Liquid Domain Material'))", "data_('Liquid Domain Material')", "nodes.clear()", "nodes.new(type='ShaderNodeOutputMaterial')", "grid_location(6, 1)", "nodes.new(type='ShaderNodeBsdfGlass')", "grid_location(4, 1)", "links.new(node_glass.outputs['BSDF'], node_out.inputs['Surface'])", "nodes.new(type='ShaderNodeVolumeAbsorption')", "grid_location(4, 2)", "links.new(node_absorption.outputs['Volume'], node_out.inputs['Volume'])"],
            layout: &[],
            checks: &[("comprehension-if", "obj.type == 'MESH'"), ("if", "not bpy.app.build_options.fluid"), ("if", "not mesh_objects"), ("if", "area.type == 'VIEW_3D'"), ("if", "space.type == 'VIEW_3D'"), ("if", "not self.show_flows"), ("if", "bpy.app.build_options.openvdb")], assignments: &[("for obj", "context.selected_objects"), ("mesh_objects", "[obj for obj in context.selected_objects if obj.type == 'MESH']"), ("min_co", "Vector((100000.0, 100000.0, 100000.0))"), ("max_co", "-min_co"), ("for area", "bpy.context.screen.areas"), ("for space", "area.spaces"), ("space.shading.type", "'WIREFRAME'"), ("for obj", "mesh_objects"), ("fluid", "obj.modifiers.new(name=data_('Fluid'), type='FLUID')"), ("fluid.fluid_type", "'FLOW'"), ("fluid.flow_settings.flow_type", "'LIQUID'"), ("fluid.flow_settings.flow_behavior", "'GEOMETRY'"), ("fluid.flow_settings.surface_distance", "0.0"), ("obj.display_type", "'WIRE'"), ("obj", "context.active_object"), ("obj.name", "data_('Liquid Domain')"), ("obj.location", "0.5 * (max_co + min_co) + Vector((0.0, 0.0, -1.0))"), ("obj.scale", "0.5 * (max_co - min_co) + Vector((1.0, 1.0, 2.0))"), ("fluid", "obj.modifiers.new(name=data_('Fluid'), type='FLUID')"), ("fluid.fluid_type", "'DOMAIN'"), ("fluid.domain_settings.use_collision_border_front", "True"), ("fluid.domain_settings.use_collision_border_back", "True"), ("fluid.domain_settings.use_collision_border_right", "True"), ("fluid.domain_settings.use_collision_border_left", "True"), ("fluid.domain_settings.use_collision_border_top", "True"), ("fluid.domain_settings.use_collision_border_bottom", "True"), ("fluid.domain_settings.cache_data_format", "'OPENVDB'"), ("fluid.domain_settings.cache_mesh_format", "'BOBJECT'"), ("fluid.domain_settings.domain_type", "'LIQUID'"), ("fluid.domain_settings.color_ramp_field", "'PHI'"), ("fluid.domain_settings.use_slice", "True"), ("fluid.domain_settings.display_thickness", "0.02"), ("mat", "bpy.data.materials.new(data_('Liquid Domain Material'))"), ("obj.material_slots[0].material", "mat"), ("tree", "mat.node_tree"), ("nodes", "tree.nodes"), ("links", "tree.links"), ("node_out", "nodes.new(type='ShaderNodeOutputMaterial')"), ("node_out.location", "grid_location(6, 1)"), ("node_glass", "nodes.new(type='ShaderNodeBsdfGlass')"), ("node_glass.location", "grid_location(4, 1)"), ("node_glass.inputs['IOR'].default_value", "1.33"), ("node_absorption", "nodes.new(type='ShaderNodeVolumeAbsorption')"), ("node_absorption.location", "grid_location(4, 2)"), ("node_absorption.inputs['Color'].default_value", "(0.8, 0.9, 1.0, 1.0)")],
            returns: &["{'CANCELLED'}", "{'CANCELLED'}", "{'FINISHED'}"], raises: &[], control_flow: &["if not bpy.app.build_options.fluid", "if not mesh_objects", "for area in bpy.context.screen.areas", "if area.type == 'VIEW_3D'", "for space in area.spaces", "if space.type == 'VIEW_3D'", "for obj in mesh_objects", "if not self.show_flows", "if bpy.app.build_options.openvdb"],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
    MethodDef { name: "object_ensure_material", args: &["obj", "mat_name"], decorators: &[],
        doc: "Use an existing material or add a new one.\n    ", return_annotation: "",
        calls: &["bpy.data.materials.new(mat_name)", "mat.node_tree.nodes.clear()", "obj.data.materials.append(mat)"],
        layout: &[],
        checks: &[("if", "mat"), ("if", "mat is None"), ("if", "mat_slot")], assignments: &[("mat", "None"), ("mat_slot", "None"), ("for mat_slot", "obj.material_slots"), ("mat", "mat_slot.material"), ("mat", "bpy.data.materials.new(mat_name)"), ("mat_slot.material", "mat")],
        returns: &["mat"], raises: &[], control_flow: &["for mat_slot in obj.material_slots", "if mat", "break", "if mat is None", "if mat_slot"],
        other_statements: &[],
        nested_functions: &[],
        nested_methods: &[] },
    MethodDef { name: "obj_bb_minmax", args: &["obj", "min_co", "max_co"], decorators: &[],
        doc: "", return_annotation: "",
        calls: &["range(0, 8)", "Vector(obj.bound_box[i])", "min(bb_vec[0], min_co[0])", "min(bb_vec[1], min_co[1])", "min(bb_vec[2], min_co[2])", "max(bb_vec[0], max_co[0])", "max(bb_vec[1], max_co[1])", "max(bb_vec[2], max_co[2])"],
        layout: &[],
        checks: &[], assignments: &[("for i", "range(0, 8)"), ("bb_vec", "obj.matrix_world @ Vector(obj.bound_box[i])"), ("min_co[0]", "min(bb_vec[0], min_co[0])"), ("min_co[1]", "min(bb_vec[1], min_co[1])"), ("min_co[2]", "min(bb_vec[2], min_co[2])"), ("max_co[0]", "max(bb_vec[0], max_co[0])"), ("max_co[1]", "max(bb_vec[1], max_co[1])"), ("max_co[2]", "max(bb_vec[2], max_co[2])")],
        returns: &[], raises: &[], control_flow: &["for i in range(0, 8)"],
        other_statements: &[],
        nested_functions: &[],
        nested_methods: &[] },
    MethodDef { name: "grid_location", args: &["x", "y"], decorators: &[],
        doc: "", return_annotation: "",
        calls: &[],
        layout: &[],
        checks: &[], assignments: &[],
        returns: &["(x * 200, y * 150)"], raises: &[], control_flow: &[],
        other_statements: &[],
        nested_functions: &[],
        nested_methods: &[] },
];
pub const REGISTERED_CLASSES: &[&str] = &["QuickExplode", "QuickFur", "QuickSmoke", "QuickLiquid"];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[("classes", "(QuickExplode, QuickFur, QuickSmoke, QuickLiquid)")];
pub const SCRIPT_CALLS: &[&str] = &[];
pub const TOP_LEVEL: &[(&str, &str)] = &[("import", "from mathutils import Vector"), ("import", "import bpy"), ("import", "from bpy.types import Operator"), ("import", "from bpy.props import BoolProperty, EnumProperty, FloatProperty, IntProperty"), ("import", "from bpy.app.translations import pgettext_rpt as rpt_, pgettext_data as data_"), ("function", "object_ensure_material"), ("class", "ObjectModeOperator"), ("class", "QuickFur"), ("class", "QuickExplode"), ("function", "obj_bb_minmax"), ("function", "grid_location"), ("class", "QuickSmoke"), ("class", "QuickLiquid"), ("assign", "classes")];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 5); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 3); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "ObjectModeOperator"); assert!(class_by_name("ObjectModeOperator").is_some()); }
    #[test] fn last_class() { assert_eq!(CLASSES[CLASSES.len() - 1].name, "QuickLiquid"); }
    #[test] fn idname_lookup() { assert_eq!(class_by_idname("object.quick_fur").map(|c| c.name), Some("QuickFur")); assert_eq!(operator_idnames().len(), 4); }
    #[test] fn layout_count() { assert_eq!(layout_node_count(), 0); }
    #[test] fn property_count_matches() { assert_eq!(property_count(), 17); }
    #[test] fn method_count_matches() { assert_eq!(method_count(), 9); }
    #[test] fn registered_count() { assert_eq!(REGISTERED_CLASSES.len(), 4); }
    #[test] fn constants_count() { assert_eq!(CONSTANTS.len(), 1); }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
    #[test] fn original_identity() { assert_eq!(ORIGINAL_PATH, "scripts/startup/bl_operators/object_quick_effects.py"); assert_eq!(ORIGINAL_LINES, 671); }
    #[test] fn status_written() { assert!(STATUS.starts_with("written")); }
}
