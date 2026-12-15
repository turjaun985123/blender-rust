//! Cycles XML scene reader. Pugixml and the scene/node system are
//! stand-ins: a small XML parser plus a scene model capturing what
//! the reader creates (camera, shaders, meshes, lights, objects).
//! Attribute parsing, triangulation, subdivision layout, transform
//! composition and include/state scoping match the original.

pub const ORIGINAL_PATH: &str = "intern/cycles/app/cycles_xml.cpp";
pub const ORIGINAL_LINES: u32 = 884;
pub const STATUS: &str = "written-partial: pugixml, node_xml property application, OSL node creation and scene node system are stand-ins";

pub type Float3 = [f32; 3];
pub type Float4 = [f32; 4];
pub type Transform = [[f32; 4]; 4];

pub fn transform_identity() -> Transform {
    [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0],
     [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]]
}
pub fn transform_multiply(a: &Transform, b: &Transform) -> Transform {
    let mut out = [[0.0; 4]; 4];
    for i in 0..4 {
        for j in 0..4 { out[i][j] = (0..4).map(|k| a[i][k] * b[k][j]).sum(); }
    }
    out
}
pub fn transform_translate(t: Float3) -> Transform {
    let mut m = transform_identity();
    m[0][3] = t[0]; m[1][3] = t[1]; m[2][3] = t[2];
    m
}
pub fn transform_scale(s: Float3) -> Transform {
    [[s[0], 0.0, 0.0, 0.0], [0.0, s[1], 0.0, 0.0],
     [0.0, 0.0, s[2], 0.0], [0.0, 0.0, 0.0, 1.0]]
}
pub fn transform_rotate(angle_rad: f32, axis: Float3) -> Transform {
    let len = (axis[0] * axis[0] + axis[1] * axis[1]
        + axis[2] * axis[2]).sqrt();
    if len == 0.0 { return transform_identity(); }
    let (x, y, z) = (axis[0] / len, axis[1] / len, axis[2] / len);
    let (s, c) = angle_rad.sin_cos();
    let t = 1.0 - c;
    [[t * x * x + c, t * x * y - s * z, t * x * z + s * y, 0.0],
     [t * x * y + s * z, t * y * y + c, t * y * z - s * x, 0.0],
     [t * x * z - s * y, t * y * z + s * x, t * z * z + c, 0.0],
     [0.0, 0.0, 0.0, 1.0]]
}
pub fn deg2radf(deg: f32) -> f32 { deg * (std::f32::consts::PI / 180.0) }

// ---- Minimal XML parser (pugixml stand-in) --------------------------------

#[derive(Clone, Debug, Default, PartialEq)]
pub struct XmlNode {
    pub name: String,
    pub attributes: Vec<(String, String)>,
    pub children: Vec<XmlNode>,
}

impl XmlNode {
    pub fn attribute(&self, name: &str) -> Option<&str> {
        self.attributes.iter().find(|(n, _)| n == name)
            .map(|(_, v)| v.as_str())
    }
    pub fn child(&self, name: &str) -> Option<&XmlNode> {
        self.children.iter().find(|c| c.name == name)
    }
}

fn unescape(text: &str) -> String {
    text.replace("&lt;", "<").replace("&gt;", ">")
        .replace("&quot;", "\"").replace("&apos;", "'")
        .replace("&amp;", "&")
}

pub fn parse_xml(source: &str) -> Result<XmlNode, String> {
    let bytes = source.as_bytes();
    let mut pos = 0usize;
    fn skip_misc(source: &str, pos: &mut usize) {
        loop {
            while *pos < source.len()
                && source.as_bytes()[*pos].is_ascii_whitespace() { *pos += 1; }
            if source[*pos..].starts_with("<?") {
                match source[*pos..].find("?>") {
                    Some(end) => *pos += end + 2,
                    None => { *pos = source.len(); return; }
                }
            } else if source[*pos..].starts_with("<!--") {
                match source[*pos..].find("-->") {
                    Some(end) => *pos += end + 3,
                    None => { *pos = source.len(); return; }
                }
            } else if source[*pos..].starts_with("<!") {
                match source[*pos..].find('>') {
                    Some(end) => *pos += end + 1,
                    None => { *pos = source.len(); return; }
                }
            } else { return; }
        }
    }
    fn parse_element(source: &str, pos: &mut usize) -> Result<XmlNode, String> {
        skip_misc(source, pos);
        let rest = &source[*pos..];
        if !rest.starts_with('<') {
            return Err(format!("expected element at byte {}", *pos));
        }
        let tag_end = rest.find('>')
            .ok_or_else(|| "unterminated tag".to_string())?;
        let inside = &rest[1..tag_end];
        let self_closing = inside.ends_with('/');
        let inside = inside.trim_end_matches('/').trim();
        let mut parts = inside.splitn(2, char::is_whitespace);
        let name = parts.next().unwrap_or_default().to_string();
        let attr_text = parts.next().unwrap_or_default();
        let mut attributes = Vec::new();
        let mut rest_attr = attr_text;
        loop {
            rest_attr = rest_attr.trim_start();
            if rest_attr.is_empty() { break; }
            let eq = rest_attr.find('=')
                .ok_or_else(|| format!("bad attribute in <{name}>"))?;
            let attr_name = rest_attr[..eq].trim().to_string();
            let after = rest_attr[eq + 1..].trim_start();
            let quote = after.chars().next()
                .filter(|c| *c == '"' || *c == '\'')
                .ok_or_else(|| "attribute value must be quoted".to_string())?;
            let value_end = after[1..].find(quote)
                .ok_or_else(|| "unterminated attribute value".to_string())?;
            attributes.push((attr_name, unescape(&after[1..1 + value_end])));
            rest_attr = &after[1 + value_end + 1..];
        }
        *pos += tag_end + 1;
        let mut node = XmlNode { name, attributes, children: Vec::new() };
        if self_closing { return Ok(node); }
        loop {
            skip_misc(source, pos);
            // Skip text content.
            while *pos < source.len() && source.as_bytes()[*pos] != b'<' {
                *pos += 1;
            }
            if *pos >= source.len() {
                return Err(format!("unterminated element <{}>", node.name));
            }
            if source[*pos..].starts_with("</") {
                let end = source[*pos..].find('>')
                    .ok_or_else(|| "unterminated closing tag".to_string())?;
                *pos += end + 1;
                return Ok(node);
            }
            node.children.push(parse_element(source, pos)?);
        }
    }
    let _ = bytes;
    parse_element(source, &mut pos)
}

// ---- Attribute reading ------------------------------------------------------

fn atoi(text: &str) -> i32 {
    let text = text.trim_start();
    let (sign, digits) = match text.strip_prefix('-') {
        Some(rest) => (-1, rest),
        None => (1, text.strip_prefix('+').unwrap_or(text)),
    };
    let number: String = digits.chars()
        .take_while(|c| c.is_ascii_digit()).collect();
    sign * number.parse::<i32>().unwrap_or(0)
}
fn atof(text: &str) -> f32 {
    let text = text.trim_start();
    let mut end = 0;
    for (i, c) in text.char_indices() {
        if c.is_ascii_digit() || matches!(c, '.' | '-' | '+' | 'e' | 'E') {
            end = i + c.len_utf8();
        } else { break; }
    }
    text[..end].parse::<f32>().unwrap_or(0.0)
}
fn split_tokens(text: &str) -> Vec<&str> { text.split_whitespace().collect() }

pub fn xml_read_int(node: &XmlNode, name: &str) -> Option<i32> {
    node.attribute(name).map(atoi)
}
pub fn xml_read_int_array(node: &XmlNode, name: &str) -> Option<Vec<i32>> {
    node.attribute(name)
        .map(|v| split_tokens(v).iter().map(|t| atoi(t)).collect())
}
pub fn xml_read_float(node: &XmlNode, name: &str) -> Option<f32> {
    node.attribute(name).map(atof)
}
pub fn xml_read_float_array(node: &XmlNode, name: &str) -> Option<Vec<f32>> {
    node.attribute(name)
        .map(|v| split_tokens(v).iter().map(|t| atof(t)).collect())
}
pub fn xml_read_float3(node: &XmlNode, name: &str) -> Option<Float3> {
    let array = xml_read_float_array(node, name)?;
    (array.len() == 3).then(|| [array[0], array[1], array[2]])
}
pub fn xml_read_float3_array(node: &XmlNode, name: &str)
    -> Option<Vec<Float3>> {
    let array = xml_read_float_array(node, name)?;
    Some(array.chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect())
}
pub fn xml_read_float4(node: &XmlNode, name: &str) -> Option<Float4> {
    let array = xml_read_float_array(node, name)?;
    (array.len() == 4).then(|| [array[0], array[1], array[2], array[3]])
}
pub fn xml_read_string(node: &XmlNode, name: &str) -> Option<String> {
    node.attribute(name).map(|v| v.to_string())
}
pub fn xml_equal_string(node: &XmlNode, name: &str, value: &str) -> bool {
    node.attribute(name)
        .is_some_and(|v| v.eq_ignore_ascii_case(value))
}

// ---- Scene model -------------------------------------------------------------

#[derive(Clone, Debug, Default)]
pub struct Camera {
    pub full_width: i32,
    pub full_height: i32,
    pub matrix: Transform,
    pub need_flags_update: bool,
    pub updated: bool,
    /// Remaining attributes applied by node_xml upstream.
    pub properties: Vec<(String, String)>,
}

#[derive(Clone, Debug, Default)]
pub struct ShaderNodeModel {
    pub node_type: String,
    pub name: String,
    pub properties: Vec<(String, String)>,
}

#[derive(Clone, Debug, Default)]
pub struct ShaderGraphModel {
    pub nodes: Vec<ShaderNodeModel>,
    /// (from node, from socket, to node, to socket)
    pub connections: Vec<(String, String, String, String)>,
}

#[derive(Clone, Debug, Default)]
pub struct Shader {
    pub name: String,
    pub graph: ShaderGraphModel,
    pub properties: Vec<(String, String)>,
    pub tag_updated: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SubdivisionType { #[default] None, CatmullClark, Linear }

#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub used_shaders: Vec<Option<usize>>,
    pub subdivision_type: SubdivisionType,
    pub positions: Vec<Float3>,
    pub triangles: Vec<[i32; 3]>,
    pub smooth: Vec<bool>,
    pub shader_indices: Vec<i32>,
    pub vertex_normals: Vec<Float3>,
    /// Per-triangle-corner UVs.
    pub uvs: Vec<[f32; 2]>,
    pub uv_tangents: Vec<Float3>,
    pub uv_tangent_signs: Vec<f32>,
    pub generated: Vec<Float3>,
    // Subdivision layout.
    pub subd_start_corner: Vec<i32>,
    pub subd_num_corners: Vec<i32>,
    pub subd_ptex_offset: Vec<i32>,
    pub subd_face_corners: Vec<i32>,
    pub subd_shader: Vec<i32>,
    pub subd_smooth: Vec<bool>,
    pub subd_uvs: Vec<Float3>,
    pub subd_dicing_rate: f32,
    pub subd_object_to_world: Transform,
    pub tagged_modified: Vec<&'static str>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LightType { Point, Sun, Background, Area, Spot }

#[derive(Clone, Debug)]
pub struct Light {
    pub light_type: LightType,
    pub used_shaders: Vec<Option<usize>>,
    pub properties: Vec<(String, String)>,
}

#[derive(Clone, Debug)]
pub enum GeometryRef { Mesh(usize), Light(usize) }

#[derive(Clone, Debug)]
pub struct Object {
    pub name: String,
    pub geometry: Option<GeometryRef>,
    pub tfm: Transform,
    /// PATH_RAY_VISIBILITY_ALL & ~CAMERA for lights.
    pub visibility_all_except_camera: bool,
    pub properties: Vec<(String, String)>,
}

#[derive(Clone, Debug, Default)]
pub struct Scene {
    pub camera: Camera,
    pub film_properties: Vec<(String, String)>,
    pub integrator_properties: Vec<(String, String)>,
    pub background_properties: Vec<(String, String)>,
    pub shaders: Vec<Shader>,
    pub default_surface: Option<usize>,
    pub default_background: Option<usize>,
    pub meshes: Vec<Mesh>,
    pub lights: Vec<Light>,
    pub objects: Vec<Object>,
    pub bvh_type_static: bool,
    /// Attribute names the scene requires (need_attribute upstream).
    pub needed_attributes: Vec<String>,
}

impl Scene {
    pub fn new() -> Self {
        let mut scene = Self {
            camera: Camera { matrix: transform_identity(),
                ..Default::default() },
            ..Default::default()
        };
        scene.shaders.push(Shader { name: "default_surface".into(),
            ..Default::default() });
        scene.default_surface = Some(0);
        scene.shaders.push(Shader { name: "default_background".into(),
            ..Default::default() });
        scene.default_background = Some(1);
        scene
    }
    fn need_attribute(&self, name: &str) -> bool {
        self.needed_attributes.iter().any(|n| n == name)
    }
}

// Standard attribute names (Attribute::standard_name upstream).
pub const ATTR_VERTEX_NORMAL: &str = "vertex_normal";
pub const ATTR_UV: &str = "uv";
pub const ATTR_UV_TANGENT: &str = "uv_tangent";
pub const ATTR_UV_TANGENT_SIGN: &str = "uv_tangent_sign";
pub const ATTR_GENERATED: &str = "generated";
pub const ATTR_POSITION: &str = "position";

#[derive(Clone, Debug)]
pub struct XmlReadState {
    pub tfm: Transform,
    pub smooth: bool,
    pub shader: Option<usize>,
    pub base: String,
    pub dicing_rate: f32,
    pub object: Option<usize>,
    pub errors: Vec<String>,
}

impl Default for XmlReadState {
    fn default() -> Self {
        Self { tfm: transform_identity(), smooth: false, shader: None,
            base: String::new(), dicing_rate: 1.0, object: None,
            errors: Vec::new() }
    }
}

fn properties_of(node: &XmlNode) -> Vec<(String, String)> {
    node.attributes.clone()
}

fn path_join(base: &str, path: &str) -> String {
    if base.is_empty() || path.starts_with('/') {
        path.to_string()
    } else {
        format!("{}/{}", base.trim_end_matches('/'), path)
    }
}
fn path_dirname(path: &str) -> String {
    match path.rfind('/') {
        Some(index) => path[..index].to_string(),
        None => String::new(),
    }
}
fn path_filename(path: &str) -> String {
    path.rsplit('/').next().unwrap_or(path).to_string()
}
fn path_is_relative(path: &str) -> bool { !path.starts_with('/') }

// ---- Element readers -----------------------------------------------------------

pub fn xml_read_camera(state: &XmlReadState, scene: &mut Scene,
                       node: &XmlNode) {
    scene.camera.full_width = xml_read_int(node, "width").unwrap_or(-1);
    scene.camera.full_height = xml_read_int(node, "height").unwrap_or(-1);
    scene.camera.properties = properties_of(node);
    scene.camera.matrix = state.tfm;
    scene.camera.need_flags_update = true;
    scene.camera.updated = true;
}

/// Shader node types known to the registry stand-in; `background`
/// is renamed to avoid the scene-level name collision.
pub fn is_shader_node_type(name: &str) -> bool {
    !matches!(name, "camera" | "mesh" | "light" | "film" | "integrator"
        | "transform" | "state" | "include" | "object" | "connect")
}

pub struct ShaderGraphOptions {
    pub with_osl: bool,
    pub use_osl: bool,
}

pub fn xml_read_shader_graph(state: &mut XmlReadState, scene: &mut Scene,
                             shader_index: usize, graph_node: &XmlNode,
                             options: &ShaderGraphOptions) {
    scene.shaders[shader_index].properties = properties_of(graph_node);
    if let Some(name) = xml_read_string(graph_node, "name") {
        scene.shaders[shader_index].name = name;
    }
    let mut graph = ShaderGraphModel::default();
    // The output node is pre-registered in the local node map.
    graph.nodes.push(ShaderNodeModel { node_type: "output".into(),
        name: "output".into(), properties: Vec::new() });
    for node in &graph_node.children {
        let mut node_name = node.name.clone();
        if node_name == "connect" {
            let from = node.attribute("from").unwrap_or_default();
            let to = node.attribute("to").unwrap_or_default();
            let from_tokens = split_tokens(from);
            let to_tokens = split_tokens(to);
            if from_tokens.len() == 2 && to_tokens.len() == 2 {
                let from_known = graph.nodes.iter()
                    .any(|n| n.name == from_tokens[0]);
                let to_known = graph.nodes.iter()
                    .any(|n| n.name == to_tokens[0]);
                if !from_known {
                    state.errors.push(format!(
                        "Unknown shader node name \"{}\"", from_tokens[0]));
                }
                if !to_known {
                    state.errors.push(format!(
                        "Unknown shader node name \"{}\"", to_tokens[0]));
                }
                if from_known && to_known {
                    graph.connections.push((
                        from_tokens[0].into(), from_tokens[1].into(),
                        to_tokens[0].into(), to_tokens[1].into()));
                }
            } else {
                state.errors.push(
                    "Invalid from or to value for connect node.".into());
            }
            continue;
        }
        if node_name == "osl_shader" && options.with_osl {
            if !options.use_osl {
                state.errors.push(
                    "OSL node without using --shadingsys osl.".into());
                continue;
            }
            match xml_read_string(node, "src") {
                Some(mut filepath) => {
                    if path_is_relative(&filepath) {
                        filepath = path_join(&state.base, &filepath);
                    }
                    graph.nodes.push(ShaderNodeModel {
                        node_type: "osl_shader".into(),
                        name: xml_read_string(node, "name")
                            .unwrap_or_else(|| "osl_shader".into()),
                        properties: vec![("src".into(), filepath)],
                    });
                }
                None => {
                    state.errors.push(
                        "OSL node missing \"src\" attribute.".into());
                    continue;
                }
            }
            continue;
        }
        if node_name == "background" {
            node_name = "background_shader".into();
        }
        if !is_shader_node_type(&node_name) {
            state.errors.push(format!("Unknown shader node \"{}\"", node.name));
            continue;
        }
        let mut properties = properties_of(node);
        if node_name == "image_texture" || node_name == "environment_texture" {
            if let Some(slot) = properties.iter_mut()
                .find(|(name, _)| name == "filename") {
                slot.1 = path_join(&state.base, &slot.1);
            }
        }
        graph.nodes.push(ShaderNodeModel {
            name: xml_read_string(node, "name")
                .unwrap_or_else(|| node_name.clone()),
            node_type: node_name,
            properties,
        });
    }
    scene.shaders[shader_index].graph = graph;
    scene.shaders[shader_index].tag_updated = true;
}

pub fn xml_read_shader(state: &mut XmlReadState, scene: &mut Scene,
                       node: &XmlNode, options: &ShaderGraphOptions) {
    scene.shaders.push(Shader::default());
    let index = scene.shaders.len() - 1;
    xml_read_shader_graph(state, scene, index, node, options);
}

pub fn xml_read_background(state: &mut XmlReadState, scene: &mut Scene,
                           node: &XmlNode, options: &ShaderGraphOptions) {
    scene.background_properties = properties_of(node);
    if let Some(index) = scene.default_background {
        xml_read_shader_graph(state, scene, index, node, options);
    }
}

/// Reuse the current object's mesh when it has one, else create
/// mesh + object. Returns the mesh index.
pub fn xml_add_mesh(state: &XmlReadState, scene: &mut Scene) -> usize {
    if let Some(object_index) = state.object {
        if let Some(GeometryRef::Mesh(mesh_index)) =
            scene.objects[object_index].geometry {
            scene.objects[object_index].tfm = state.tfm;
            return mesh_index;
        }
    }
    scene.meshes.push(Mesh {
        subd_dicing_rate: 1.0,
        subd_object_to_world: transform_identity(),
        ..Default::default()
    });
    let mesh_index = scene.meshes.len() - 1;
    scene.objects.push(Object {
        name: String::new(),
        geometry: Some(GeometryRef::Mesh(mesh_index)),
        tfm: state.tfm,
        visibility_all_except_camera: false,
        properties: Vec::new(),
    });
    mesh_index
}

pub fn xml_read_mesh(state: &XmlReadState, scene: &mut Scene,
                     node: &XmlNode) {
    let mesh_index = xml_add_mesh(state, scene);
    let positions = xml_read_float3_array(node, "P").unwrap_or_default();
    let verts = xml_read_int_array(node, "verts").unwrap_or_default();
    let nverts = xml_read_int_array(node, "nverts").unwrap_or_default();
    let subdivision = if xml_equal_string(node, "subdivision", "catmull-clark") {
        SubdivisionType::CatmullClark
    } else if xml_equal_string(node, "subdivision", "linear") {
        SubdivisionType::Linear
    } else { SubdivisionType::None };
    let need_generated = scene.need_attribute(ATTR_GENERATED);
    let mesh = &mut scene.meshes[mesh_index];
    mesh.used_shaders.push(state.shader);
    mesh.subdivision_type = subdivision;
    mesh.positions = positions;

    if subdivision == SubdivisionType::None {
        // Fan triangulation of each polygon.
        let mut triangles = Vec::new();
        let mut index_offset = 0usize;
        for &count in &nverts {
            for j in 0..(count - 2).max(0) {
                triangles.push([
                    verts[index_offset],
                    verts[index_offset + j as usize + 1],
                    verts[index_offset + j as usize + 2],
                ]);
            }
            index_offset += count.max(0) as usize;
        }
        mesh.smooth = vec![state.smooth; triangles.len()];
        mesh.shader_indices = vec![0; triangles.len()];
        mesh.triangles = triangles;
        mesh.tagged_modified.extend(
            ["triangles", "shader", "smooth"]);
        if let Some(normals) = xml_read_float3_array(node, ATTR_VERTEX_NORMAL) {
            mesh.vertex_normals = normals;
        }
        // Per-corner attributes follow the same fan order.
        let corner_indices: Vec<usize> = {
            let mut indices = Vec::new();
            let mut offset = 0usize;
            for &count in &nverts {
                for j in 0..(count - 2).max(0) {
                    indices.push(offset);
                    indices.push(offset + j as usize + 1);
                    indices.push(offset + j as usize + 2);
                }
                offset += count.max(0) as usize;
            }
            indices
        };
        if let Some(uv) = xml_read_float_array(node, "UV")
            .or_else(|| xml_read_float_array(node, ATTR_UV)) {
            mesh.uvs = corner_indices.iter()
                .filter(|&&i| i * 2 + 1 < uv.len())
                .map(|&i| [uv[i * 2], uv[i * 2 + 1]]).collect();
        }
        if let Some(tangents) = xml_read_float_array(node, ATTR_UV_TANGENT) {
            mesh.uv_tangents = corner_indices.iter()
                .filter(|&&i| i * 3 + 2 < tangents.len())
                .map(|&i| [tangents[i * 3], tangents[i * 3 + 1],
                           tangents[i * 3 + 2]]).collect();
        }
        if let Some(signs) = xml_read_float_array(node, ATTR_UV_TANGENT_SIGN) {
            mesh.uv_tangent_signs = corner_indices.iter()
                .filter(|&&i| i < signs.len())
                .map(|&i| signs[i]).collect();
        }
    } else {
        mesh.subd_face_corners = verts;
        mesh.subd_shader = vec![0; nverts.len()];
        mesh.subd_smooth = vec![state.smooth; nverts.len()];
        let mut corner_index = 0;
        let mut ptex_offset = 0;
        for &count in &nverts {
            mesh.subd_start_corner.push(corner_index);
            mesh.subd_num_corners.push(count);
            corner_index += count;
            mesh.subd_ptex_offset.push(ptex_offset);
            ptex_offset += if count == 4 { 1 } else { count };
        }
        mesh.tagged_modified.extend([
            "subd_face_corners", "subd_start_corner", "subd_num_corners",
            "subd_shader", "subd_smooth", "subd_ptex_offset",
        ]);
        if let Some(uv) = xml_read_float_array(node, "UV")
            .or_else(|| xml_read_float_array(node, ATTR_UV)) {
            // Upstream stores each UV float as a packed_float3(x).
            mesh.subd_uvs = uv.iter().map(|v| [*v, *v, *v]).collect();
        }
        let mut dicing_rate = state.dicing_rate;
        if let Some(value) = xml_read_float(node, "dicing_rate") {
            dicing_rate = value;
        }
        mesh.subd_dicing_rate = dicing_rate.max(0.1);
        mesh.subd_object_to_world = state.tfm;
    }
    if need_generated {
        mesh.generated = mesh.positions.clone();
    }
}

pub fn xml_read_light(state: &XmlReadState, scene: &mut Scene,
                      node: &XmlNode) {
    let Some(light_type_name) = xml_read_string(node, "light_type") else {
        return;
    };
    let light_type = match light_type_name.as_str() {
        "point" => LightType::Point,
        "sun" => LightType::Sun,
        "background" => LightType::Background,
        "area" => LightType::Area,
        // Upstream asserts spot for anything else.
        _ => LightType::Spot,
    };
    scene.lights.push(Light {
        light_type,
        used_shaders: vec![state.shader],
        properties: properties_of(node),
    });
    let light_index = scene.lights.len() - 1;
    scene.objects.push(Object {
        name: xml_read_string(node, "name").unwrap_or_default(),
        geometry: Some(GeometryRef::Light(light_index)),
        tfm: state.tfm,
        visibility_all_except_camera: true,
        properties: Vec::new(),
    });
}

pub fn xml_read_transform(node: &XmlNode, tfm: &mut Transform) {
    if node.attribute("matrix").is_some() {
        if let Some(matrix) = xml_read_float_array(node, "matrix") {
            if matrix.len() == 16 {
                // ProjectionTransform is transposed into a Transform.
                let mut projection = transform_identity();
                for i in 0..4 {
                    for j in 0..4 {
                        projection[i][j] = matrix[j * 4 + i];
                    }
                }
                *tfm = transform_multiply(tfm, &projection);
            }
        }
    }
    if node.attribute("translate").is_some() {
        let translate = xml_read_float3(node, "translate")
            .unwrap_or([0.0; 3]);
        *tfm = transform_multiply(tfm, &transform_translate(translate));
    }
    if node.attribute("rotate").is_some() {
        let rotate = xml_read_float4(node, "rotate").unwrap_or([0.0; 4]);
        *tfm = transform_multiply(tfm, &transform_rotate(
            deg2radf(rotate[0]), [rotate[1], rotate[2], rotate[3]]));
    }
    if node.attribute("scale").is_some() {
        let scale = xml_read_float3(node, "scale").unwrap_or([0.0; 3]);
        *tfm = transform_multiply(tfm, &transform_scale(scale));
    }
}

pub fn xml_read_state(state: &mut XmlReadState, scene: &Scene,
                      node: &XmlNode) {
    if let Some(shader_name) = xml_read_string(node, "shader") {
        match scene.shaders.iter().position(|s| s.name == shader_name) {
            Some(index) => state.shader = Some(index),
            None => state.errors.push(
                format!("Unknown shader \"{shader_name}\"")),
        }
    }
    if let Some(object_name) = xml_read_string(node, "object") {
        match scene.objects.iter().position(|o| o.name == object_name) {
            Some(index) => state.object = Some(index),
            None => state.errors.push(
                format!("Unknown object \"{object_name}\"")),
        }
    }
    if let Some(dicing_rate) = xml_read_float(node, "dicing_rate") {
        state.dicing_rate = dicing_rate;
    }
    if xml_equal_string(node, "interpolation", "smooth") {
        state.smooth = true;
    } else if xml_equal_string(node, "interpolation", "flat") {
        state.smooth = false;
    }
}

pub fn xml_read_object(state: &mut XmlReadState, scene: &mut Scene,
                       node: &XmlNode) {
    scene.meshes.push(Mesh {
        subd_dicing_rate: 1.0,
        subd_object_to_world: transform_identity(),
        ..Default::default()
    });
    let mesh_index = scene.meshes.len() - 1;
    scene.objects.push(Object {
        name: xml_read_string(node, "name").unwrap_or_default(),
        geometry: Some(GeometryRef::Mesh(mesh_index)),
        tfm: state.tfm,
        visibility_all_except_camera: false,
        properties: properties_of(node),
    });
    state.object = Some(scene.objects.len() - 1);
}

pub trait FileSource {
    fn load_file(&mut self, path: &str) -> Result<String, String>;
}

pub fn xml_read_scene(state: &mut XmlReadState, scene: &mut Scene,
                      scene_node: &XmlNode, files: &mut dyn FileSource,
                      options: &ShaderGraphOptions) -> Result<(), String> {
    for node in &scene_node.children {
        let name = node.name.to_ascii_lowercase();
        match name.as_str() {
            "film" => scene.film_properties = properties_of(node),
            "integrator" => {
                scene.integrator_properties = properties_of(node);
            }
            "camera" => xml_read_camera(state, scene, node),
            "shader" => xml_read_shader(state, scene, node, options),
            "background" => xml_read_background(state, scene, node, options),
            "mesh" => xml_read_mesh(state, scene, node),
            "light" => xml_read_light(state, scene, node),
            "transform" => {
                let mut substate = state.clone();
                xml_read_transform(node, &mut substate.tfm);
                xml_read_scene(&mut substate, scene, node, files, options)?;
                state.errors.extend(substate.errors);
            }
            "state" => {
                let mut substate = state.clone();
                xml_read_state(&mut substate, scene, node);
                xml_read_scene(&mut substate, scene, node, files, options)?;
                state.errors.extend(substate.errors);
            }
            "include" => {
                if let Some(src) = xml_read_string(node, "src") {
                    xml_read_include(state, scene, &src, files, options)?;
                }
            }
            "object" => {
                let mut substate = state.clone();
                xml_read_object(&mut substate, scene, node);
                xml_read_scene(&mut substate, scene, node, files, options)?;
                state.errors.extend(substate.errors);
            }
            _ => state.errors.push(format!("Unknown node \"{}\"", node.name)),
        }
    }
    Ok(())
}

pub fn xml_read_include(state: &XmlReadState, scene: &mut Scene,
                        src: &str, files: &mut dyn FileSource,
                        options: &ShaderGraphOptions) -> Result<(), String> {
    let path = path_join(&state.base, src);
    let contents = files.load_file(&path)
        .map_err(|e| format!("\"{src}\" read error: {e}"))?;
    let document = parse_xml(&contents)
        .map_err(|e| format!("\"{src}\" read error: {e}"))?;
    let mut substate = state.clone();
    substate.base = path_dirname(&path);
    let cycles = if document.name == "cycles" {
        document
    } else {
        document.child("cycles").cloned().unwrap_or_default()
    };
    xml_read_scene(&mut substate, scene, &cycles, files, options)
}

/// Public entry (`cycles_xml.h`): load file, force static BVH.
/// Err models the upstream `exit(EXIT_FAILURE)` on read errors.
pub fn xml_read_file(scene: &mut Scene, filepath: &str,
                     files: &mut dyn FileSource,
                     options: &ShaderGraphOptions)
    -> Result<Vec<String>, String> {
    let mut state = XmlReadState {
        tfm: transform_identity(),
        shader: scene.default_surface,
        smooth: false,
        dicing_rate: 1.0,
        base: path_dirname(filepath),
        ..Default::default()
    };
    xml_read_include(&state, scene, &path_filename(filepath), files, options)?;
    scene.bvh_type_static = true;
    Ok(state.errors)
}

#[cfg(test)]
mod tests {
    use super::*;
    struct MemoryFiles(Vec<(String, String)>);
    impl FileSource for MemoryFiles {
        fn load_file(&mut self, path: &str) -> Result<String, String> {
            self.0.iter().find(|(p, _)| p == path)
                .map(|(_, c)| c.clone())
                .ok_or_else(|| "no such file".to_string())
        }
    }
    fn options() -> ShaderGraphOptions {
        ShaderGraphOptions { with_osl: false, use_osl: false }
    }
    #[test]
    fn reads_scene_with_mesh_light_and_transform() {
        let xml = r#"<cycles>
            <camera width="800" height="600"/>
            <shader name="mat">
                <diffuse_bsdf name="diffuse"/>
                <connect from="diffuse BSDF" to="output Surface"/>
            </shader>
            <state shader="mat" interpolation="smooth">
                <transform translate="1 2 3">
                    <mesh P="0 0 0  1 0 0  1 1 0  0 1 0"
                          verts="0 1 2 3" nverts="4"
                          UV="0 0  1 0  1 1  0 1"/>
                </transform>
            </state>
            <light light_type="point"/>
            <bogus/>
        </cycles>"#;
        let mut files = MemoryFiles(vec![("scene.xml".into(), xml.into())]);
        let mut scene = Scene::new();
        let errors = xml_read_file(&mut scene, "scene.xml",
            &mut files, &options()).unwrap();
        assert_eq!(scene.camera.full_width, 800);
        assert!(scene.bvh_type_static);
        assert_eq!(scene.meshes.len(), 1);
        assert_eq!(scene.meshes[0].triangles, vec![[0, 1, 2], [0, 2, 3]]);
        assert_eq!(scene.meshes[0].smooth, vec![true, true]);
        assert_eq!(scene.meshes[0].uvs.len(), 6);
        // Mesh object carries the transform translation.
        assert_eq!(scene.objects[0].tfm[0][3], 1.0);
        assert_eq!(scene.lights[0].light_type, LightType::Point);
        assert!(scene.objects[1].visibility_all_except_camera);
        assert!(errors.is_empty(), "{errors:?}");
    }
    #[test]
    fn subdivision_layout_and_include() {
        let main = r#"<cycles><include src="sub/mesh.xml"/></cycles>"#;
        let sub = r#"<cycles>
            <mesh subdivision="catmull-clark" dicing_rate="0.05"
                  P="0 0 0  1 0 0  1 1 0  0 1 0  2 0 0"
                  verts="0 1 2 3  1 4 2" nverts="4 3"/>
        </cycles>"#;
        let mut files = MemoryFiles(vec![
            ("main.xml".into(), main.into()),
            ("sub/mesh.xml".into(), sub.into()),
        ]);
        let mut scene = Scene::new();
        xml_read_file(&mut scene, "main.xml", &mut files, &options()).unwrap();
        let mesh = &scene.meshes[0];
        assert_eq!(mesh.subd_start_corner, vec![0, 4]);
        assert_eq!(mesh.subd_num_corners, vec![4, 3]);
        assert_eq!(mesh.subd_ptex_offset, vec![0, 1]);
        assert_eq!(mesh.subd_dicing_rate, 0.1); // clamped minimum
    }
    #[test]
    fn attribute_parsing() {
        let node = parse_xml(
            r#"<mesh count="3x" ratio="0.5" values="1 2.5 -3"/>"#).unwrap();
        assert_eq!(xml_read_int(&node, "count"), Some(3));
        assert_eq!(xml_read_float(&node, "ratio"), Some(0.5));
        assert_eq!(xml_read_float3(&node, "values"), Some([1.0, 2.5, -3.0]));
        assert!(xml_read_int(&node, "missing").is_none());
    }
}
