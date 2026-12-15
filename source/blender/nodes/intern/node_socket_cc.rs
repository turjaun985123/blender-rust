//! Rust port of `source/blender/nodes/intern/node_socket.cc`: socket refresh/verification and standard socket type registration.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/intern/node_socket.cc";
pub const ORIGINAL_LINES: u32 = 2915;
pub const STATUS: &str = "written-partial: RNA struct generation, ID datablocks and animation remapping represented by type-definition records; refresh/verify logic and registration table implemented";
/// Socket datatypes verified against DNA_node_types.h; subtypes against RNA_types.hh.
pub mod sock {
    pub const CUSTOM: i32 = -1; pub const FLOAT: i32 = 0; pub const VECTOR: i32 = 1;
    pub const RGBA: i32 = 2; pub const SHADER: i32 = 3; pub const BOOLEAN: i32 = 4;
    pub const INT: i32 = 6; pub const STRING: i32 = 7; pub const OBJECT: i32 = 8;
    pub const IMAGE: i32 = 9; pub const GEOMETRY: i32 = 10; pub const COLLECTION: i32 = 11;
    pub const TEXTURE: i32 = 12; pub const MATERIAL: i32 = 13; pub const ROTATION: i32 = 14;
    pub const MENU: i32 = 15; pub const MATRIX: i32 = 16; pub const BUNDLE: i32 = 17;
    pub const CLOSURE: i32 = 18; pub const FONT: i32 = 19; pub const SCENE: i32 = 20;
    pub const TEXT_ID: i32 = 21; pub const MASK: i32 = 22; pub const SOUND: i32 = 23;
    pub const INT_VECTOR: i32 = 24; pub const DYNAMIC: i32 = 25;
    pub const IN: i32 = 1 << 0; pub const OUT: i32 = 1 << 1;
    pub const FLAG_HIDDEN: u32 = 1 << 1;
}
pub mod subtype {
    pub const NONE: &str = "PROP_NONE"; pub const FILEPATH: &str = "PROP_FILEPATH";
    pub const UNSIGNED: &str = "PROP_UNSIGNED"; pub const PERCENTAGE: &str = "PROP_PERCENTAGE";
    pub const FACTOR: &str = "PROP_FACTOR"; pub const MASS: &str = "PROP_MASS";
    pub const ANGLE: &str = "PROP_ANGLE"; pub const TIME: &str = "PROP_TIME";
    pub const TIME_ABSOLUTE: &str = "PROP_TIME_ABSOLUTE"; pub const DISTANCE: &str = "PROP_DISTANCE";
    pub const WAVELENGTH: &str = "PROP_WAVELENGTH";
    pub const COLOR_TEMPERATURE: &str = "PROP_COLOR_TEMPERATURE";
    pub const FREQUENCY: &str = "PROP_FREQUENCY"; pub const PIXEL: &str = "PROP_PIXEL";
    pub const WAVELENGTH_UM: &str = "PROP_WAVELENGTH_UM";
    pub const TRANSLATION: &str = "PROP_TRANSLATION"; pub const DIRECTION: &str = "PROP_DIRECTION";
    pub const VELOCITY: &str = "PROP_VELOCITY"; pub const ACCELERATION: &str = "PROP_ACCELERATION";
    pub const EULER: &str = "PROP_EULER"; pub const XYZ: &str = "PROP_XYZ";
}
/// Standard socket link limits: one input link, effectively unlimited outputs.
pub const STANDARD_INPUT_LINK_LIMIT: u32 = 1;
pub const UNLIMITED_LINK_LIMIT: u32 = 0xFFF;

pub fn socket_type_supports_fields(socket_type: i32) -> bool {
    matches!(socket_type, sock::FLOAT | sock::VECTOR | sock::RGBA | sock::BOOLEAN |
             sock::INT | sock::ROTATION | sock::MENU | sock::MATRIX | sock::STRING)
}
pub fn socket_type_supports_attributes(socket_type: i32) -> bool {
    matches!(socket_type, sock::FLOAT | sock::VECTOR | sock::RGBA | sock::BOOLEAN |
             sock::INT | sock::ROTATION | sock::MATRIX)
}
pub fn socket_type_supports_grids(socket_type: i32) -> bool {
    matches!(socket_type, sock::FLOAT | sock::VECTOR | sock::INT | sock::BOOLEAN)
}

#[derive(Clone, Debug, PartialEq)]
pub struct SocketTemplate {
    pub socket_type: i32, pub subtype: &'static str,
    pub identifier: String, pub name: String, pub flag: u32,
    pub val: [f32;4], pub min: f32, pub max: f32,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Socket {
    pub name: String, pub identifier: String, pub in_out: i32,
    pub socket_type: i32, pub subtype: &'static str, pub flag: u32,
    pub default_vec: [f32;4], pub min: f32, pub max: f32, pub dimensions: i32,
    pub user_hidden: bool,
}
impl Socket {
    pub fn is_user_hidden(&self) -> bool { self.user_hidden }
}
/// Create a socket from a legacy template, initializing its default value.
pub fn node_add_socket_from_template(template: &SocketTemplate, in_out: i32) -> Socket {
    let mut socket = Socket { name: template.name.clone(),
        identifier: template.identifier.clone(), in_out,
        socket_type: template.socket_type, subtype: template.subtype,
        flag: template.flag, default_vec: [0.0;4],
        min: template.min, max: template.max, dimensions: 3, user_hidden: false };
    match template.socket_type {
        sock::FLOAT => { socket.default_vec[0] = template.val[0]; }
        sock::INT => { socket.default_vec[0] = template.val[0] as i32 as f32;
            socket.min = template.min as i32 as f32;
            socket.max = template.max as i32 as f32; }
        sock::BOOLEAN => { socket.default_vec[0] =
            if template.val[0] as i32 != 0 { 1.0 } else { 0.0 }; }
        sock::VECTOR => { socket.default_vec[..3].copy_from_slice(&template.val[..3]);
            socket.dimensions = 3; }
        sock::RGBA => { socket.default_vec = template.val; }
        _ => {}
    }
    socket
}
/// Verify a socket list against templates: reuse by name (modifying type if
/// needed), create missing, drop leftovers, static sockets before dynamic.
pub fn verify_socket_template_list(existing: Vec<Socket>,
    templates: Option<&[SocketTemplate]>, in_out: i32) -> Vec<Socket> {
    let Some(templates) = templates else { return Vec::new() };
    let mut pool = existing;
    let mut result = Vec::new();
    for template in templates.iter().take_while(|t| t.socket_type != -1) {
        if let Some(pos) = pool.iter().position(|s| s.name == template.name) {
            let mut socket = pool.remove(pos);
            if socket.socket_type != template.socket_type {
                socket.socket_type = template.socket_type;
                socket.subtype = template.subtype;
            }
            socket.flag |= template.flag;
            result.push(socket);
        } else {
            result.push(node_add_socket_from_template(template, in_out));
        }
    }
    // Leftovers in `pool` are removed upstream; dynamic sockets (flagged by
    // identifier prefix convention here) stay after the static ones.
    result.extend(pool.into_iter().filter(|s| s.identifier.starts_with("dynamic")));
    result
}

#[derive(Clone, Debug, PartialEq)]
pub struct DeclSocket {
    pub name: String, pub identifier: String, pub in_out: i32,
    pub socket_type: i32, pub matches_existing: bool,
}
/// Refresh one socket from its declaration: reuse exact match, update in
/// place, or build new (links move to the new socket upstream). New sockets
/// may be hidden; user-hidden state is preserved.
pub fn refresh_node_socket(decl: &DeclSocket, old_sockets: &mut Vec<Socket>,
    hide_new_sockets: bool) -> Socket {
    if let Some(pos) = old_sockets.iter().position(|s| s.identifier == decl.identifier) {
        let mut old = old_sockets.remove(pos);
        let user_hidden = old.is_user_hidden();
        old.name = decl.name.clone();
        if decl.matches_existing && old.socket_type == decl.socket_type {
            set_hidden(&mut old, user_hidden);
            return old;
        }
        // update_or_build: rebuild when type differs, else update in place.
        let mut socket = if old.socket_type == decl.socket_type { old } else {
            Socket { name: decl.name.clone(), identifier: decl.identifier.clone(),
                in_out: decl.in_out, socket_type: decl.socket_type,
                subtype: subtype::NONE, flag: 0, default_vec: [0.0;4],
                min: f32::MIN, max: f32::MAX, dimensions: 3, user_hidden }
        };
        socket.identifier = decl.identifier.clone();
        set_hidden(&mut socket, user_hidden);
        socket
    } else {
        let mut socket = Socket { name: decl.name.clone(),
            identifier: decl.identifier.clone(), in_out: decl.in_out,
            socket_type: decl.socket_type, subtype: subtype::NONE, flag: 0,
            default_vec: [0.0;4], min: f32::MIN, max: f32::MAX,
            dimensions: 3, user_hidden: false };
        set_hidden(&mut socket, hide_new_sockets);
        socket
    }
}
fn set_hidden(socket: &mut Socket, hidden: bool) {
    if hidden { socket.flag |= sock::FLAG_HIDDEN; }
    else { socket.flag &= !sock::FLAG_HIDDEN; }
}
/// Forward-compat identifier remapping for renamed sockets (Mix/Map Range).
pub fn future_socket_identifier(node_idname: &str, socket_name: &str,
    socket_type: i32, decl_identifiers: &[&str]) -> Option<String> {
    let prefixes: &[&str] = match node_idname {
        "ShaderNodeMix" => &["A", "B", "Result"],
        "ShaderNodeMapRange" => {
            if socket_type == sock::VECTOR {
                return Some(match socket_name {
                    "From Min" => "From_Min_FLOAT3", "From Max" => "From_Max_FLOAT3",
                    "To Min" => "To_Min_FLOAT3", "To Max" => "To_Max_FLOAT3",
                    "Steps" => "Steps_FLOAT3", _ => "Vector",
                }.to_string());
            }
            return None;
        }
        _ => return None,
    };
    for prefix in prefixes {
        if socket_name.starts_with(prefix) {
            if let Some(id) = decl_identifiers.iter().find(|id| id.starts_with(prefix)) {
                return Some(id.to_string());
            }
        }
    }
    None
}
/// Group-input extension socket hidden state decides hiding new sockets.
pub fn hide_new_group_input_sockets(extension_socket_user_hidden: Option<bool>) -> bool {
    extension_socket_user_hidden.unwrap_or(false)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SocketTypeDef {
    pub maker: &'static str, pub socket_type: i32, pub subtype: &'static str,
    pub dimensions: i32, pub idname: &'static str,
    pub input_link_limit: u32, pub output_link_limit: u32,
    pub geometry_nodes_default: &'static str,
}
fn def(maker: &'static str, socket_type: i32, subtype_name: &'static str,
    dimensions: i32, idname: &'static str, default: &'static str) -> SocketTypeDef {
    SocketTypeDef { maker, socket_type, subtype: subtype_name, dimensions, idname,
        input_link_limit: STANDARD_INPUT_LINK_LIMIT,
        output_link_limit: UNLIMITED_LINK_LIMIT, geometry_nodes_default: default }
}
/// `register_standard_node_socket_types` table, in registration order.
pub fn standard_socket_types() -> Vec<SocketTypeDef> {
    use subtype::*;
    let mut types = Vec::new();
    for st in [NONE, UNSIGNED, PERCENTAGE, FACTOR, MASS, ANGLE, TIME, TIME_ABSOLUTE,
               DISTANCE, WAVELENGTH, COLOR_TEMPERATURE, FREQUENCY, PIXEL, WAVELENGTH_UM] {
        types.push(def("make_socket_type_float", sock::FLOAT, st, 1, "NodeSocketFloat", "0.0"));
    }
    for st in [NONE, UNSIGNED, PERCENTAGE, FACTOR, PIXEL] {
        types.push(def("make_socket_type_int", sock::INT, st, 1, "NodeSocketInt", "0"));
    }
    types.push(def("make_socket_type_bool", sock::BOOLEAN, NONE, 1, "NodeSocketBool", "false"));
    for dimensions in [3, 2, 4] {
        for st in [NONE, FACTOR, PERCENTAGE, TRANSLATION, DIRECTION, VELOCITY,
                   ACCELERATION, EULER, XYZ, PIXEL] {
            types.push(def("make_socket_type_vector", sock::VECTOR, st, dimensions,
                           "NodeSocketVector", "(0, 0, 0)"));
        }
    }
    for dimensions in [2, 3] {
        for st in [NONE, UNSIGNED, FACTOR, PERCENTAGE, PIXEL] {
            types.push(def("make_socket_type_int_vector", sock::INT_VECTOR, st,
                           dimensions, "NodeSocketIntVector", "(0, 0, 0)"));
        }
    }
    types.push(def("make_socket_type_rgba", sock::RGBA, NONE, 4, "NodeSocketColor", "(0, 0, 0, 0)"));
    types.push(def("make_socket_type_rotation", sock::ROTATION, NONE, 3,
                   "NodeSocketRotation", "identity quaternion"));
    types.push(def("make_socket_type_matrix", sock::MATRIX, NONE, 4,
                   "NodeSocketMatrix", "identity matrix"));
    for st in [NONE, FILEPATH] {
        types.push(def("make_socket_type_string", sock::STRING, st, 1, "NodeSocketString", "empty"));
    }
    types.push(def("make_socket_type_menu", sock::MENU, NONE, 1, "NodeSocketMenu", "empty menu"));
    types.push(def("make_standard_socket_type", sock::SHADER, NONE, 1, "NodeSocketShader", "none"));
    types.push(def("make_socket_type_geometry", sock::GEOMETRY, NONE, 1,
                   "NodeSocketGeometry", "empty geometry set"));
    for (maker, t, idname) in [
        ("make_socket_type_object", sock::OBJECT, "NodeSocketObject"),
        ("make_socket_type_collection", sock::COLLECTION, "NodeSocketCollection"),
        ("make_socket_type_texture", sock::TEXTURE, "NodeSocketTexture"),
        ("make_socket_type_image", sock::IMAGE, "NodeSocketImage"),
        ("make_socket_type_material", sock::MATERIAL, "NodeSocketMaterial"),
        ("make_socket_type_font", sock::FONT, "NodeSocketFont"),
        ("make_socket_type_scene", sock::SCENE, "NodeSocketScene"),
        ("make_socket_type_text", sock::TEXT_ID, "NodeSocketText"),
        ("make_socket_type_mask", sock::MASK, "NodeSocketMask"),
        ("make_socket_type_sound", sock::SOUND, "NodeSocketSound"),
    ] {
        types.push(def(maker, t, NONE, 1, idname, "null"));
    }
    types.push(def("make_socket_type_bundle", sock::BUNDLE, NONE, 1, "NodeSocketBundle", "null bundle"));
    types.push(def("make_socket_type_closure", sock::CLOSURE, NONE, 1, "NodeSocketClosure", "null closure"));
    let mut virtual_type = def("make_socket_type_virtual", sock::CUSTOM, NONE, 1,
                               "NodeSocketVirtual", "none");
    virtual_type.input_link_limit = UNLIMITED_LINK_LIMIT;
    types.push(virtual_type);
    types.push(def("make_socket_type_dynamic", sock::DYNAMIC, NONE, 1, "NodeSocketDynamic", "none"));
    types
}
/// Common RNA properties added to socket/interface structs.
pub const COMMON_TYPE_PROPS: &[&str] = &["type", "attribute_name", "layer_name"];
pub fn geometry_nodes_input_type_default(is_bool: bool) -> &'static str {
    if is_bool { "value_or_attribute (bool)" } else { "value_or_attribute" }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn supports_tables() {
        assert!(socket_type_supports_fields(sock::MENU));
        assert!(socket_type_supports_fields(sock::STRING));
        assert!(!socket_type_supports_attributes(sock::MENU));
        assert!(socket_type_supports_grids(sock::BOOLEAN));
        assert!(!socket_type_supports_grids(sock::RGBA));
    }
    #[test] fn template_verify_and_refresh() {
        let template = SocketTemplate { socket_type: sock::FLOAT, subtype: subtype::NONE,
            identifier: "Value".into(), name: "Value".into(), flag: 0,
            val: [0.5, 0.0, 0.0, 0.0], min: 0.0, max: 1.0 };
        let socket = node_add_socket_from_template(&template, sock::IN);
        assert_eq!(socket.default_vec[0], 0.5);
        let verified = verify_socket_template_list(vec![socket], Some(&[template]), sock::IN);
        assert_eq!(verified.len(), 1);
        assert!(verify_socket_template_list(verified, None, sock::IN).is_empty());
        let decl = DeclSocket { name: "New".into(), identifier: "New".into(),
            in_out: sock::IN, socket_type: sock::FLOAT, matches_existing: false };
        let mut old = Vec::new();
        let created = refresh_node_socket(&decl, &mut old, true);
        assert_ne!(created.flag & sock::FLAG_HIDDEN, 0);
        assert_eq!(future_socket_identifier("ShaderNodeMapRange", "From Min",
            sock::VECTOR, &[]).as_deref(), Some("From_Min_FLOAT3"));
    }
    #[test] fn registration_table() {
        let types = standard_socket_types();
        // 14 float + 5 int + 1 bool + 30 vector + 10 int-vector + rgba/rotation/
        // matrix + 2 string + menu + shader + geometry + 10 ID + bundle/closure
        // + virtual + dynamic = 82.
        assert_eq!(types.len(), 82);
        assert_eq!(types.first().unwrap().maker, "make_socket_type_float");
        assert_eq!(types.last().unwrap().idname, "NodeSocketDynamic");
        let virtual_type = types.iter().find(|t| t.idname == "NodeSocketVirtual").unwrap();
        assert_eq!(virtual_type.input_link_limit, 0xFFF);
        assert_eq!(virtual_type.output_link_limit, 0xFFF);
        assert!(types.iter().filter(|t| t.idname != "NodeSocketVirtual")
            .all(|t| t.input_link_limit == 1 && t.output_link_limit == 0xFFF));
    }
}
