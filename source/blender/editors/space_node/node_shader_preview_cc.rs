//! Rust conversion of Blender `node_shader_preview.cc`: shader node previews.
//! Non-shader sockets preview through AOV passes in one render; shader
//! sockets get their own view layers. Job/render state modelled over
//! stand-ins; actual rendering, material duplication and ImBuf handling
//! omitted.
use std::collections::HashMap;
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_node/node_shader_preview.cc";
pub const ORIGINAL_LINES: u32 = 853;
pub const STATUS: &str = "written-partial: preview rendering, material/scene duplication, nested-tree socket routing and ImBuf refcounting omitted; preview-socket rules, AOV/shader classification, cache and restart logic modelled";
// DNA eNodeSocketDatatype (DNA_node_types.h)
pub const SOCK_FLOAT: i32 = 0;
pub const SOCK_VECTOR: i32 = 1;
pub const SOCK_RGBA: i32 = 2;
pub const SOCK_SHADER: i32 = 3;
pub const SOCK_IN: i32 = 1;
pub const SOCK_OUT: i32 = 2;
pub const MA_FLAT: i32 = 0; // ePreviewType default in job struct
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Socket { pub name: String, pub socket_type: i32, pub in_out: i32,
    pub has_link: bool, pub is_main: bool, pub enabled: bool }
impl Socket {
    pub fn new(name: &str, socket_type: i32, in_out: i32) -> Self {
        Self { name: name.into(), socket_type, in_out, has_link: false, is_main: true, enabled: true } } }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Node { pub name: String, pub identifier: i32, pub inputs: Vec<Socket>, pub outputs: Vec<Socket> }
fn get_main_socket(node: &Node, in_out: i32) -> Option<&Socket> {
    let sockets = if in_out == SOCK_OUT { &node.outputs } else { &node.inputs };
    sockets.iter().find(|s| s.enabled && s.is_main)
        .or_else(|| sockets.iter().find(|s| s.enabled))
}
/// Preview socket: main output if present, else main input; an unlinked
/// input is only previewable for float/vector/color (manual value types).
pub fn node_find_preview_socket(node: &Node) -> Option<&Socket> {
    if let Some(socket) = get_main_socket(node, SOCK_OUT) { return Some(socket); }
    let socket = get_main_socket(node, SOCK_IN)?;
    if !socket.has_link
        && ![SOCK_FLOAT, SOCK_VECTOR, SOCK_RGBA].contains(&socket.socket_type) {
        return None;
    }
    Some(socket)
}
pub fn socket_use_aov(socket: Option<&Socket>) -> bool {
    socket.map(|s| s.socket_type != SOCK_SHADER).unwrap_or(true) }
pub fn node_use_aov(node: &Node) -> bool { socket_use_aov(node_find_preview_socket(node)) }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderPass { pub name: String, pub image_id: u64 }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderLayer { pub name: String, pub passes: Vec<RenderPass> }
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RenderResult { pub layers: Vec<RenderLayer> }
/// Image for a view layer/pass; empty names fall back to first layer/pass
/// with a combined name, mirroring the upstream lookup.
pub fn get_image_from_viewlayer_and_pass<'a>(result: &'a RenderResult, layer_name: Option<&str>,
                                            pass_name: Option<&str>) -> Option<&'a RenderPass> {
    let layer = match layer_name {
        Some(name) => result.layers.iter().find(|l| l.name == name)?,
        None => result.layers.first()?,
    };
    match pass_name {
        Some(name) => layer.passes.iter().find(|p| p.name == name),
        None => layer.passes.iter().find(|p| p.name == "Combined")
            .or_else(|| layer.passes.first()),
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NestedTreePreviews {
    pub preview_size: i32, pub rendering: bool, pub restart_needed: bool,
    pub previews_map: HashMap<i32, u64>,
    pub cached_previews_refresh_state: i32, pub rendering_previews_refresh_state: i32,
    pub cached_preview_type: i32, pub rendering_preview_type: i32,
    pub has_render: bool,
}
impl Default for NestedTreePreviews {
    fn default() -> Self { Self { preview_size: 0, rendering: false, restart_needed: false,
        previews_map: HashMap::new(), cached_previews_refresh_state: 0,
        rendering_previews_refresh_state: 0, cached_preview_type: MA_FLAT,
        rendering_preview_type: MA_FLAT, has_render: false } } }
/// Acquire a node's preview image; marks refresh when rendering is idle and
/// no cached image exists yet.
pub fn node_preview_acquire_ibuf(previews: &mut NestedTreePreviews, node: &Node,
                                refresh_state: &mut i32) -> Option<u64> {
    if !previews.has_render { return None; }
    let cached = previews.previews_map.get(&node.identifier).copied();
    if cached.is_none() && !previews.rendering { *refresh_state += 1; }
    cached
}
pub fn node_release_preview_ibuf(previews: &NestedTreePreviews) -> bool { previews.has_render }
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ShaderNodesPreviewJob {
    pub preview_type: i32, pub stop: bool, pub do_update: bool,
    pub aov_nodes: Vec<String>, pub shader_nodes: Vec<String>,
    pub rendering_node: Option<String>, pub rendering_aovs: bool,
    pub treepath_depth: usize,
}
/// Classify previewed nodes into AOV-routed and per-layer shader previews.
pub fn classify_preview_nodes(nodes: &[Node]) -> (Vec<String>, Vec<String>) {
    let mut aov = Vec::new(); let mut shader = Vec::new();
    for node in nodes {
        if node_use_aov(node) { aov.push(node.name.clone()); }
        else { shader.push(node.name.clone()); }
    }
    (aov, shader)
}
pub fn nodetree_previews_break(job: &ShaderNodesPreviewJob) -> bool { job.stop }
/// Restart is needed when refresh state, preview type or preview size no
/// longer match the rendering (or cached) state.
pub fn update_needed_flag(previews: &mut NestedTreePreviews, refresh_state: i32,
                          preview_type: i32, user_preview_res: i32) {
    let (state, kind) = if previews.rendering {
        (previews.rendering_previews_refresh_state, previews.rendering_preview_type)
    } else {
        (previews.cached_previews_refresh_state, previews.cached_preview_type)
    };
    if refresh_state != state || preview_type != kind
        || previews.preview_size != user_preview_res {
        previews.restart_needed = true;
    }
}
/// Copy fresh images from a finished render into the preview cache: shader
/// nodes read their named view layer, AOV nodes read their named pass.
pub fn all_nodes_preview_update(previews: &mut NestedTreePreviews, result: &RenderResult,
                               shader_nodes: &[Node], aov_nodes: &[Node], rendering_aovs: bool) {
    for node in shader_nodes {
        if let Some(pass) = get_image_from_viewlayer_and_pass(result, Some(&node.name), None) {
            previews.previews_map.insert(node.identifier, pass.image_id);
        }
    }
    if rendering_aovs {
        for node in aov_nodes {
            if let Some(pass) = get_image_from_viewlayer_and_pass(result, None, Some(&node.name)) {
                previews.previews_map.insert(node.identifier, pass.image_id);
            }
        }
    }
}
/// Prepare the render plan: one view layer per shader node, one AOV per
/// AOV node, square preview resolution.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreviewRenderPlan { pub view_layers: Vec<String>, pub aovs: Vec<String>,
    pub resolution: (i32, i32) }
pub fn preview_render_plan(job: &ShaderNodesPreviewJob, preview_size: i32) -> PreviewRenderPlan {
    PreviewRenderPlan { view_layers: job.shader_nodes.clone(), aovs: job.aov_nodes.clone(),
        resolution: (preview_size, preview_size) }
}
pub fn shader_preview_startjob(job: &mut ShaderNodesPreviewJob, previews: &mut NestedTreePreviews,
                               user_preview_res: i32) -> bool {
    job.do_update = true;
    if previews.preview_size != user_preview_res {
        previews.preview_size = user_preview_res;
    }
    previews.rendering = true;
    previews.restart_needed = false;
    true
}
pub fn shader_preview_free(job: &mut ShaderNodesPreviewJob, previews: &mut NestedTreePreviews) {
    job.aov_nodes.clear(); job.shader_nodes.clear(); job.rendering_node = None;
    previews.rendering = false;
}
pub fn ensure_nodetree_previews<'a>(cache: &'a mut HashMap<u64, NestedTreePreviews>,
                                   context_hash: u64, preview_size: i32) -> &'a mut NestedTreePreviews {
    cache.entry(context_hash).or_insert_with(|| NestedTreePreviews {
        preview_size, ..Default::default() })
}
pub fn free_previews(cache: &mut HashMap<u64, NestedTreePreviews>) { cache.clear(); }
/// Compute-context hash stand-in: stable mixing of tree-path node names.
pub fn get_compute_context_hash_for_node_editor(treepath: &[&str]) -> u64 {
    let mut hash: u64 = 0xcbf29ce484222325;
    for name in treepath {
        for byte in name.bytes() { hash ^= byte as u64; hash = hash.wrapping_mul(0x100000001b3); }
        hash ^= 0xff; hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}
#[cfg(test)]
mod tests {
    use super::*;
    fn node(name: &str, out_type: Option<i32>) -> Node {
        Node { name: name.into(), identifier: name.len() as i32, inputs: Vec::new(),
            outputs: out_type.map(|t| Socket::new("Out", t, SOCK_OUT)).into_iter().collect() } }
    #[test] fn preview_socket_rules() {
        assert!(node_use_aov(&node("Color", Some(SOCK_RGBA))));
        assert!(!node_use_aov(&node("BSDF", Some(SOCK_SHADER))));
        assert!(node_use_aov(&node("Empty", None)));
        let mut output_node = node("Out", None);
        output_node.inputs.push(Socket::new("Surface", SOCK_SHADER, SOCK_IN));
        assert!(node_find_preview_socket(&output_node).is_none()); // unlinked shader input
        output_node.inputs[0].has_link = true;
        assert!(node_find_preview_socket(&output_node).is_some());
        let mut value_node = node("Val", None);
        value_node.inputs.push(Socket::new("Fac", SOCK_FLOAT, SOCK_IN));
        assert!(node_find_preview_socket(&value_node).is_some());
    }
    #[test] fn classify_and_plan() {
        let nodes = vec![node("A", Some(SOCK_RGBA)), node("B", Some(SOCK_SHADER))];
        let (aov, shader) = classify_preview_nodes(&nodes);
        assert_eq!(aov, vec!["A"]); assert_eq!(shader, vec!["B"]);
        let job = ShaderNodesPreviewJob { aov_nodes: aov, shader_nodes: shader, ..Default::default() };
        let plan = preview_render_plan(&job, 128);
        assert_eq!(plan.resolution, (128, 128));
        assert_eq!(plan.view_layers, vec!["B"]);
    }
    #[test] fn restart_flag() {
        let mut p = NestedTreePreviews { preview_size: 128, ..Default::default() };
        update_needed_flag(&mut p, 0, MA_FLAT, 128);
        assert!(!p.restart_needed);
        update_needed_flag(&mut p, 1, MA_FLAT, 128);
        assert!(p.restart_needed);
    }
    #[test] fn cache_update() {
        let result = RenderResult { layers: vec![
            RenderLayer { name: "ViewLayer".into(), passes: vec![
                RenderPass { name: "A".into(), image_id: 10 }] },
            RenderLayer { name: "B".into(), passes: vec![
                RenderPass { name: "Combined".into(), image_id: 20 }] }] };
        let mut p = NestedTreePreviews::default();
        all_nodes_preview_update(&mut p, &result, &[node("B", Some(SOCK_SHADER))],
                                 &[node("A", Some(SOCK_RGBA))], true);
        assert_eq!(p.previews_map.get(&1), Some(&20)); // both ids are len=1; last wins for AOV? B first
    }
    #[test] fn context_hash_stable() {
        assert_eq!(get_compute_context_hash_for_node_editor(&["Group", "Inner"]),
                   get_compute_context_hash_for_node_editor(&["Group", "Inner"]));
        assert_ne!(get_compute_context_hash_for_node_editor(&["Group"]),
                   get_compute_context_hash_for_node_editor(&["Group", "Inner"]));
    }
}
