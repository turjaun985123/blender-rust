// Rust port of `source/blender/nodes/shader/node_shader_util.cc`: shader node polls, GPU stack conversion and execution.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/shader/node_shader_util.cc";
pub const ORIGINAL_LINES: u32 = 629;
pub const STATUS: &str = "written-partial: GPU material/link creation represented by plan records; color-management luminance and XYZ matrix supplied by caller";

pub const SOCK_CUSTOM: i32 = -1;
pub const SOCK_FLOAT: i32 = 0;
pub const SOCK_VECTOR: i32 = 1;
pub const SOCK_RGBA: i32 = 2;
pub const SOCK_SHADER: i32 = 3;
pub const SOCK_BOOLEAN: i32 = 4;
pub const SOCK_INT: i32 = 6;
pub const SOCK_STRING: i32 = 7;
pub const SOCK_ROTATION: i32 = 14;
pub const SOCK_MENU: i32 = 15;
pub const SOCK_BUNDLE: i32 = 17;
pub const SOCK_CLOSURE: i32 = 18;

pub const NODE_CLASS_TEXTURE: i32 = 13;
pub const NODE_CLASS_OUTPUT: i32 = 1;
pub const NODE_ACTIVE: i32 = 1 << 4;
pub const NODE_ACTIVE_TEXTURE: i32 = 1 << 14;
pub const NODE_ACTIVE_PAINT_CANVAS: i32 = 1 << 19;
pub const SH_NODE_TEX_IMAGE: i32 = 143;
pub const SH_NODE_ATTRIBUTE: i32 = 129;
pub const NODE_GROUP: i32 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShaderFrom { Object, LineStyle, World }

pub fn sh_node_poll_default(tree_idname: &str) -> Result<(), &'static str> {
    if tree_idname != "ShaderNodeTree" {
        return Err("Not a shader node tree");
    }
    Ok(())
}
pub fn sh_geo_poll_default(tree_idname: &str) -> Result<(), &'static str> {
    if !matches!(tree_idname, "ShaderNodeTree" | "GeometryNodeTree") {
        return Err("Not a shader or geometry node tree");
    }
    Ok(())
}
pub fn common_poll_default(tree_idname: &str) -> Result<(), &'static str> {
    if !matches!(tree_idname,
        "ShaderNodeTree" | "GeometryNodeTree" | "CompositorNodeTree") {
        return Err("Not a shader, geometry, or compositor node tree");
    }
    Ok(())
}
#[derive(Clone, Debug, PartialEq)]
pub struct NodeTypeBase {
    pub idname: String,
    pub legacy_type: Option<i16>,
    pub poll: &'static str,
    pub insert_link: &'static str,
    pub gather_link_search_ops: &'static str,
}
pub fn sh_node_type_base(idname: &str, legacy_type: Option<i16>) -> NodeTypeBase {
    NodeTypeBase { idname: idname.to_string(), legacy_type,
        poll: "sh_node_poll_default", insert_link: "node_insert_link_default",
        gather_link_search_ops: "search_link_ops_for_basic_node" }
}
pub fn sh_geo_node_type_base(idname: &str, legacy_type: Option<i16>) -> NodeTypeBase {
    NodeTypeBase { poll: "sh_geo_poll_default",
        ..sh_node_type_base(idname, legacy_type) }
}
pub fn common_node_type_base(idname: &str, legacy_type: Option<i16>) -> NodeTypeBase {
    NodeTypeBase { poll: "common_poll_default",
        ..sh_node_type_base(idname, legacy_type) }
}
pub fn line_style_shader_nodes_poll(shader_from: ShaderFrom) -> bool {
    shader_from == ShaderFrom::LineStyle
}
pub fn world_shader_nodes_poll(shader_from: ShaderFrom) -> bool {
    shader_from == ShaderFrom::World
}
pub fn object_shader_nodes_poll(shader_from: ShaderFrom) -> bool {
    shader_from == ShaderFrom::Object
}
pub fn object_cycles_shader_nodes_poll(shader_from: ShaderFrom,
                                       engine_idname: &str) -> bool {
    object_shader_nodes_poll(shader_from) && engine_idname == "CYCLES"
}
pub fn object_eevee_shader_nodes_poll(shader_from: ShaderFrom,
                                      engine_idname: &str) -> bool {
    object_shader_nodes_poll(shader_from) && engine_idname == "BLENDER_EEVEE"
}

/// Convert a node-stack vec4 between socket types. `luminance` is the
/// color-management luminance of an RGBA value, supplied by the caller.
/// Non-convertible source types leave the value untouched (zeroed here).
pub fn nodestack_get_vec(target_type: i32, source_type: i32,
                         from: [f32; 4], luminance: f32) -> [f32; 4] {
    let mut out = [0.0; 4];
    match target_type {
        SOCK_FLOAT | SOCK_INT => {
            out[0] = match source_type {
                SOCK_FLOAT | SOCK_INT | SOCK_BOOLEAN => from[0],
                SOCK_RGBA => luminance,
                SOCK_VECTOR => (from[0] + from[1] + from[2]) / 3.0,
                SOCK_ROTATION => (from[0] + from[1] + from[2] + from[3]) / 4.0,
                _ => 0.0,
            };
        }
        SOCK_BOOLEAN => {
            out[0] = match source_type {
                SOCK_FLOAT | SOCK_INT | SOCK_BOOLEAN => from[0],
                SOCK_RGBA => luminance,
                SOCK_VECTOR => if from[..3].iter().any(|c| *c != 0.0) { 1.0 } else { 0.0 },
                SOCK_ROTATION => if from.iter().any(|c| *c != 0.0) { 1.0 } else { 0.0 },
                _ => 0.0,
            };
        }
        SOCK_VECTOR => match source_type {
            SOCK_FLOAT | SOCK_INT | SOCK_BOOLEAN => out = [from[0]; 4],
            SOCK_VECTOR | SOCK_RGBA | SOCK_ROTATION => out = from,
            _ => {}
        },
        SOCK_RGBA => match source_type {
            SOCK_FLOAT | SOCK_INT | SOCK_BOOLEAN => {
                out = [from[0], from[0], from[0], 1.0];
            }
            SOCK_VECTOR => out = [from[0], from[1], from[2], 1.0],
            SOCK_RGBA | SOCK_ROTATION => out = from,
            _ => {}
        },
        SOCK_ROTATION => match source_type {
            SOCK_FLOAT | SOCK_INT | SOCK_BOOLEAN =>
                out = euler_to_quat([from[0]; 3]),
            SOCK_VECTOR => out = euler_to_quat([from[0], from[1], from[2]]),
            SOCK_RGBA | SOCK_ROTATION => out = from,
            _ => {}
        },
        _ => {}
    }
    out
}
/// XYZ Euler angles to quaternion (w, x, y, z) as stored in node stacks.
pub fn euler_to_quat(euler: [f32; 3]) -> [f32; 4] {
    let (cx, sx) = ((euler[0] * 0.5).cos(), (euler[0] * 0.5).sin());
    let (cy, sy) = ((euler[1] * 0.5).cos(), (euler[1] * 0.5).sin());
    let (cz, sz) = ((euler[2] * 0.5).cos(), (euler[2] * 0.5).sin());
    [
        cx * cy * cz + sx * sy * sz,
        sx * cy * cz - cx * sy * sz,
        cx * sy * cz + sx * cy * sz,
        cx * cy * sz - sx * sy * cz,
    ]
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GpuValue {
    None, Float(f32), Int(i32), Bool(bool),
    Vec2([f32; 2]), Vec3([f32; 3]), Vec4([f32; 4]), Closure,
}
#[derive(Clone, Debug, PartialEq)]
pub struct GpuNodeStack {
    pub value: GpuValue,
    pub has_link: bool,
    pub has_input: bool,
    pub has_output: bool,
    pub socket_type: i32,
    pub end: bool,
}
impl Default for GpuNodeStack {
    fn default() -> Self {
        Self { value: GpuValue::None, has_link: false, has_input: false,
               has_output: false, socket_type: SOCK_CUSTOM, end: false }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NodeStack {
    pub vec: [f32; 4],
    pub socket_type: i32,
    pub has_input: bool,
    pub has_output: bool,
    pub has_data: bool,
}

/// Build a GPU stack entry from node data. A missing stack (unknown socket
/// type) yields a none value with the socket's type.
pub fn node_gpu_stack_from_data(socket_type: i32, vector_dimensions: i32,
                               stack: Option<&NodeStack>, luminance: f32)
    -> GpuNodeStack {
    let Some(ns) = stack else {
        return GpuNodeStack { socket_type, ..GpuNodeStack::default() };
    };
    let vec = nodestack_get_vec(socket_type, ns.socket_type, ns.vec, luminance);
    let value = match socket_type {
        SOCK_FLOAT => GpuValue::Float(vec[0]),
        SOCK_INT => GpuValue::Int(vec[0] as i32),
        SOCK_BOOLEAN => GpuValue::Bool(vec[0] > 0.0),
        SOCK_VECTOR => match vector_dimensions {
            2 => GpuValue::Vec2([vec[0], vec[1]]),
            4 => GpuValue::Vec4(vec),
            _ => GpuValue::Vec3([vec[0], vec[1], vec[2]]),
        },
        SOCK_RGBA | SOCK_ROTATION => GpuValue::Vec4(vec),
        SOCK_SHADER => GpuValue::Closure,
        _ => GpuValue::None,
    };
    GpuNodeStack { value, has_link: ns.has_data,
        has_input: ns.has_input && ns.has_data, has_output: ns.has_output,
        socket_type: ns.socket_type, end: false }
}
pub fn node_data_from_gpu_stack(stack: &mut NodeStack, gpu: &GpuNodeStack) {
    stack.vec = match gpu.value {
        GpuValue::Float(f) => [f, 0.0, 0.0, 0.0],
        GpuValue::Int(i) => [i as f32, 0.0, 0.0, 0.0],
        GpuValue::Bool(b) => [if b { 1.0 } else { 0.0 }, 0.0, 0.0, 0.0],
        GpuValue::Vec2(v) => [v[0], v[1], 0.0, 0.0],
        GpuValue::Vec3(v) => [v[0], v[1], v[2], 0.0],
        GpuValue::Vec4(v) => v,
        _ => [0.0; 4],
    };
    stack.has_data = gpu.has_link;
    stack.socket_type = gpu.socket_type;
}
pub fn gpu_stack_from_data_list(sockets: &[(i32, i32)],
                                stacks: &[Option<NodeStack>],
                                luminances: &[f32]) -> Vec<GpuNodeStack> {
    let mut result: Vec<GpuNodeStack> = sockets.iter().enumerate()
        .map(|(i, (socket_type, dims))| node_gpu_stack_from_data(
            *socket_type, *dims, stacks.get(i).and_then(|s| s.as_ref()),
            luminances.get(i).copied().unwrap_or(0.0))).collect();
    result.push(GpuNodeStack { end: true, ..GpuNodeStack::default() });
    result
}
/// Write GPU outputs back; only value socket types participate, in order.
pub fn data_from_gpu_stack_list(socket_types: &[i32],
                                stacks: &mut [NodeStack],
                                gpu_stacks: &[GpuNodeStack]) {
    let mut gpu_i = 0;
    for (i, socket_type) in socket_types.iter().enumerate() {
        if matches!(*socket_type, SOCK_FLOAT | SOCK_INT | SOCK_BOOLEAN
                    | SOCK_VECTOR | SOCK_RGBA | SOCK_SHADER) {
            if let (Some(stack), Some(gpu)) =
                (stacks.get_mut(i), gpu_stacks.get(gpu_i)) {
                node_data_from_gpu_stack(stack, gpu);
            }
            gpu_i += 1;
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ActiveNodeRecord {
    pub legacy_type: i32,
    pub node_class: i32,
    pub flag: i32,
    pub group_children: Vec<ActiveNodeRecord>,
}
pub fn node_supports_active_flag(node: &ActiveNodeRecord, sub_activity: i32) -> bool {
    match sub_activity {
        NODE_ACTIVE_TEXTURE => node.node_class == NODE_CLASS_TEXTURE,
        NODE_ACTIVE_PAINT_CANVAS =>
            matches!(node.legacy_type, SH_NODE_TEX_IMAGE | SH_NODE_ATTRIBUTE),
        _ => false,
    }
}
/// Find the active texture / paint-canvas node, searching into groups.
/// Returns the path of node indices from the root tree.
pub fn node_get_active(nodes: &[ActiveNodeRecord], sub_activity: i32)
    -> Option<Vec<usize>> {
    let mut inactive: Option<usize> = None;
    let mut active_tex: Option<usize> = None;
    let mut active_group: Option<usize> = None;
    let mut has_group = false;
    for (i, node) in nodes.iter().enumerate() {
        if node.flag & sub_activity != 0 {
            active_tex = Some(i);
            if node.flag & NODE_ACTIVE != 0 { return Some(vec![i]); }
        } else if inactive.is_none() && node_supports_active_flag(node, sub_activity) {
            inactive = Some(i);
        } else if node.legacy_type == NODE_GROUP {
            if node.flag & NODE_ACTIVE != 0 { active_group = Some(i); }
            else { has_group = true; }
        }
    }
    if let Some(group_i) = active_group {
        if let Some(mut path) = node_get_active(
            &nodes[group_i].group_children, sub_activity) {
            let mut full = vec![group_i];
            full.append(&mut path);
            return Some(full);
        }
    }
    if let Some(i) = active_tex { return Some(vec![i]); }
    if has_group {
        for (i, node) in nodes.iter().enumerate() {
            if node.legacy_type == NODE_GROUP {
                if let Some(path) = node_get_active(&node.group_children, sub_activity) {
                    let child = &node.group_children[path[0]];
                    if child.flag & sub_activity != 0 || inactive.is_none() {
                        let mut full = vec![i];
                        full.extend(path);
                        return Some(full);
                    }
                }
            }
        }
    }
    inactive.map(|i| vec![i])
}
pub fn node_get_active_texture(nodes: &[ActiveNodeRecord]) -> Option<Vec<usize>> {
    node_get_active(nodes, NODE_ACTIVE_TEXTURE)
}
pub fn node_get_active_paint_canvas(nodes: &[ActiveNodeRecord]) -> Option<Vec<usize>> {
    node_get_active(nodes, NODE_ACTIVE_PAINT_CANVAS)
}

#[derive(Clone, Debug, PartialEq)]
pub struct ExecNodeRecord {
    pub node_class: i32,
    pub need_exec: bool,
    pub tmp_flag: i32,
    pub has_gpu_fn: bool,
}
/// Which nodes execute for an output node at an optional depth level:
/// output-class nodes only when they are the chosen output, others when
/// flagged need-exec (the flag is consumed). Returns executed indices.
pub fn ntree_exec_gpu_nodes(nodes: &mut [ExecNodeRecord],
                            output_node: Option<usize>,
                            depth_level: Option<i32>) -> Vec<usize> {
    let mut executed = Vec::new();
    for (i, node) in nodes.iter_mut().enumerate() {
        if let Some(depth) = depth_level {
            if node.tmp_flag != depth { continue; }
        }
        let do_it = if node.node_class == NODE_CLASS_OUTPUT {
            output_node == Some(i)
        } else {
            let need = node.need_exec;
            node.need_exec = false;
            need
        };
        if do_it && node.has_gpu_fn {
            executed.push(i);
        }
    }
    executed
}

#[derive(Clone, Debug, PartialEq)]
pub enum GpuLinkPlan {
    DifferentiateTexCoord,
    DefaultTexCoordOrco,
    Mapping { clip_min: bool, clip_max: bool, normalize: bool },
    None,
}
pub fn node_shader_gpu_bump_tex_coord() -> GpuLinkPlan {
    GpuLinkPlan::DifferentiateTexCoord
}
pub fn node_shader_gpu_default_tex_coord(has_link: bool) -> GpuLinkPlan {
    if has_link { GpuLinkPlan::None } else { GpuLinkPlan::DefaultTexCoordOrco }
}
pub const TEXMAP_CLIP_MIN: i32 = 1;
pub const TEXMAP_CLIP_MAX: i32 = 2;
pub const TEXMAP_UNIT_MATRIX: i32 = 4;
pub const TEXMAP_TYPE_NORMAL: i32 = 3;
pub fn node_shader_gpu_tex_mapping(texmap_flag: i32, texmap_type: i32) -> GpuLinkPlan {
    let clip_min = texmap_flag & TEXMAP_CLIP_MIN != 0;
    let clip_max = texmap_flag & TEXMAP_CLIP_MAX != 0;
    if clip_min || clip_max || texmap_flag & TEXMAP_UNIT_MATRIX == 0 {
        GpuLinkPlan::Mapping { clip_min, clip_max,
            normalize: texmap_type == TEXMAP_TYPE_NORMAL }
    } else {
        GpuLinkPlan::None
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct XyzToRgb { pub r: [f32; 3], pub g: [f32; 3], pub b: [f32; 3] }
pub fn get_xyz_to_rgb_for_gpu(xyz_to_rgb_columns: [[f32; 3]; 3]) -> XyzToRgb {
    let m = xyz_to_rgb_columns;
    XyzToRgb { r: [m[0][0], m[1][0], m[2][0]],
               g: [m[0][1], m[1][1], m[2][1]],
               b: [m[0][2], m[1][2], m[2][2]] }
}
pub const BSDF_SKIP_SOCKETS: &[&str] = &["Weight"];
pub const MATERIAL_LIGHTING_SKIP_SOCKETS: &[&str] =
    &["LightIndex", "ShaderZoneIO", "Weight"];
pub fn search_link_ops_filtered<'a>(socket_identifiers: &[&'a str],
                                    skip: &[&str]) -> Vec<&'a str> {
    socket_identifiers.iter().copied()
        .filter(|id| !skip.contains(id)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn polls_and_conversion() {
        assert!(sh_node_poll_default("ShaderNodeTree").is_ok());
        assert!(sh_node_poll_default("GeometryNodeTree").is_err());
        assert!(common_poll_default("CompositorNodeTree").is_ok());
        // Upstream vector->float is `(x + y + z) / 3.0f`; use exactly
        // representable components so the exact average (0.5) can be
        // asserted without f32 rounding (0.3/0.6/0.9 average to
        // 0.59999996f32, not 0.6f32).
        assert_eq!(nodestack_get_vec(SOCK_FLOAT, SOCK_VECTOR,
            [0.25, 0.5, 0.75, 0.0], 0.0)[0], 0.5);
        assert_eq!(nodestack_get_vec(SOCK_RGBA, SOCK_FLOAT,
            [0.5, 0.0, 0.0, 0.0], 0.0), [0.5, 0.5, 0.5, 1.0]);
        let gpu = node_gpu_stack_from_data(SOCK_BOOLEAN, 3,
            Some(&NodeStack { vec: [0.2, 0.0, 0.0, 0.0],
                socket_type: SOCK_FLOAT, has_input: true,
                has_output: false, has_data: true }), 0.0);
        assert_eq!(gpu.value, GpuValue::Bool(true));
    }
    #[test] fn active_search() {
        let nodes = vec![
            ActiveNodeRecord { legacy_type: SH_NODE_TEX_IMAGE,
                node_class: NODE_CLASS_TEXTURE, flag: 0, group_children: vec![] },
            ActiveNodeRecord { legacy_type: SH_NODE_TEX_IMAGE,
                node_class: NODE_CLASS_TEXTURE,
                flag: NODE_ACTIVE_TEXTURE | NODE_ACTIVE, group_children: vec![] },
        ];
        assert_eq!(node_get_active_texture(&nodes), Some(vec![1]));
    }
}
