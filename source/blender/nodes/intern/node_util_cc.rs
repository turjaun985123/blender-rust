//! Rust port of `source/blender/nodes/intern/node_util.cc`: storage hooks, socket labels, math availability, default values.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/intern/node_util.cc";
pub const ORIGINAL_LINES: u32 = 295;
pub const STATUS: &str = "written-partial: RNA default_value access and curve-mapping storage represented by typed stand-ins; rotation Euler/quaternion conversion implemented";
/// NodeMathOperation values verified against DNA_node_types.h.
pub mod math_op {
    pub const ADD: i32 = 0; pub const SINE: i32 = 4; pub const COSINE: i32 = 5;
    pub const TANGENT: i32 = 6; pub const ARCSINE: i32 = 7; pub const ARCCOSINE: i32 = 8;
    pub const ARCTANGENT: i32 = 9; pub const ROUND: i32 = 14; pub const ABSOLUTE: i32 = 18;
    pub const FLOOR: i32 = 20; pub const CEIL: i32 = 21; pub const FRACTION: i32 = 22;
    pub const SQRT: i32 = 23; pub const INV_SQRT: i32 = 24; pub const SIGN: i32 = 25;
    pub const EXPONENT: i32 = 26; pub const RADIANS: i32 = 27; pub const DEGREES: i32 = 28;
    pub const SINH: i32 = 29; pub const COSH: i32 = 30; pub const TANH: i32 = 31;
    pub const TRUNC: i32 = 32; pub const WRAP: i32 = 34; pub const COMPARE: i32 = 35;
    pub const MULTIPLY_ADD: i32 = 36; pub const SMOOTH_MIN: i32 = 38; pub const SMOOTH_MAX: i32 = 39;
}
pub mod combsep { pub const RGB: i32 = 0; pub const HSV: i32 = 1; pub const HSL: i32 = 2; }

#[derive(Clone, Debug, PartialEq)]
pub enum SocketValue { Int(i32), Bool(bool), Float(f32), Color([f32;4]),
    Vector([f32;3]), RotationEuler([f32;3]), None }
impl Default for SocketValue { fn default() -> Self { SocketValue::None } }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Socket { pub name: String, pub label: String, pub available: bool,
    pub default_value: SocketValue }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Node { pub custom1: i32, pub storage: Option<Vec<u8>>,
    pub inputs: Vec<Socket>, pub id_name: Option<String>, pub ui_name: String }

pub fn node_free_curves(node: &mut Node) { node.storage = None; }
pub fn node_copy_curves(dest: &mut Node, src: &Node) { dest.storage = src.storage.clone(); }
/// Initializes the curve mapping; upstream returns nullptr (unused).
pub fn node_initexec_curves(_node: &Node) -> Option<u64> { None }

pub fn node_sock_label(sock: &mut Socket, name: &str) { sock.label = name.to_string(); }
pub fn node_sock_label_clear(sock: &mut Socket) { sock.label.clear(); }

/// Second math input hidden for unary ops; third shown only for ternary ops.
pub fn node_math_update(node: &mut Node) {
    use math_op::*;
    let unary = matches!(node.custom1,
        SQRT | SIGN | CEIL | SINE | ROUND | FLOOR | COSINE | ARCSINE | TANGENT |
        ABSOLUTE | RADIANS | DEGREES | FRACTION | ARCCOSINE | ARCTANGENT |
        INV_SQRT | TRUNC | EXPONENT | COSH | SINH | TANH);
    let ternary = matches!(node.custom1, COMPARE | MULTIPLY_ADD | WRAP | SMOOTH_MIN | SMOOTH_MAX);
    if let Some(s) = node.inputs.get_mut(1) { s.available = !unary; }
    if let Some(s) = node.inputs.get_mut(2) { s.available = ternary; }
}

/// Enum label lookup with "Unknown" fallback (blend/math/vector-math labels).
pub fn enum_label(items: &[(i32, &'static str)], value: i32) -> &'static str {
    items.iter().find(|(v, _)| *v == value).map(|(_, n)| *n).unwrap_or("Unknown")
}
pub fn node_blend_label(items: &[(i32, &'static str)], custom1: i32) -> &'static str { enum_label(items, custom1) }
pub fn node_math_label(items: &[(i32, &'static str)], custom1: i32) -> &'static str { enum_label(items, custom1) }
pub fn node_vector_math_label(items: &[(i32, &'static str)], custom1: i32) -> &'static str { enum_label(items, custom1) }
/// Image label: ID name without its two-letter prefix, else the UI name.
pub fn node_image_label(node: &Node) -> String {
    match &node.id_name {
        None => node.ui_name.clone(),
        Some(name) => name.chars().skip(2).collect(),
    }
}
/// Relabel the first three sockets for combine/separate color mode.
pub fn node_combsep_color_label(sockets: &mut [Socket], mode: i32) -> bool {
    if sockets.len() < 3 { return false; }
    for s in sockets.iter_mut().take(3) { node_sock_label_clear(s); }
    let labels = match mode {
        combsep::RGB => ["Red", "Green", "Blue"],
        combsep::HSL => ["Hue", "Saturation", "Lightness"],
        combsep::HSV => ["Hue", "Saturation", "Value"],
        _ => return false,
    };
    for (s, label) in sockets.iter_mut().take(3).zip(labels) { node_sock_label(s, label); }
    true
}
pub fn node_insert_link_default() -> bool { true }

pub fn node_socket_get_int(s: &Socket) -> i32 { match s.default_value { SocketValue::Int(v) => v, _ => 0 } }
pub fn node_socket_set_int(s: &mut Socket, v: i32) { s.default_value = SocketValue::Int(v); }
pub fn node_socket_get_bool(s: &Socket) -> bool { match s.default_value { SocketValue::Bool(v) => v, _ => false } }
pub fn node_socket_set_bool(s: &mut Socket, v: bool) { s.default_value = SocketValue::Bool(v); }
pub fn node_socket_get_float(s: &Socket) -> f32 { match s.default_value { SocketValue::Float(v) => v, _ => 0.0 } }
pub fn node_socket_set_float(s: &mut Socket, v: f32) { s.default_value = SocketValue::Float(v); }
pub fn node_socket_get_color(s: &Socket) -> [f32;4] { match s.default_value { SocketValue::Color(v) => v, _ => [0.0;4] } }
pub fn node_socket_set_color(s: &mut Socket, v: [f32;4]) { s.default_value = SocketValue::Color(v); }
pub fn node_socket_get_vector(s: &Socket) -> [f32;3] { match s.default_value { SocketValue::Vector(v) => v, _ => [0.0;3] } }
pub fn node_socket_set_vector(s: &mut Socket, v: [f32;3]) { s.default_value = SocketValue::Vector(v); }

/// Euler XYZ (radians) to quaternion [w,x,y,z] (`eul_to_quat`).
pub fn euler_to_quat(euler: [f32;3]) -> [f32;4] {
    let (cx, sx) = ((euler[0]*0.5).cos(), (euler[0]*0.5).sin());
    let (cy, sy) = ((euler[1]*0.5).cos(), (euler[1]*0.5).sin());
    let (cz, sz) = ((euler[2]*0.5).cos(), (euler[2]*0.5).sin());
    [cx*cy*cz + sx*sy*sz, sx*cy*cz - cx*sy*sz,
     cx*sy*cz + sx*cy*sz, cx*cy*sz - sx*sy*cz]
}
/// Quaternion [w,x,y,z] to Euler XYZ (`quat_to_eul`).
pub fn quat_to_euler(q: [f32;4]) -> [f32;3] {
    let [w,x,y,z] = q;
    let sinr_cosp = 2.0*(w*x + y*z); let cosr_cosp = 1.0 - 2.0*(x*x + y*y);
    let roll = sinr_cosp.atan2(cosr_cosp);
    let sinp = (2.0*(w*y - z*x)).clamp(-1.0, 1.0);
    let pitch = sinp.asin();
    let siny_cosp = 2.0*(w*z + x*y); let cosy_cosp = 1.0 - 2.0*(y*y + z*z);
    [roll, pitch, siny_cosp.atan2(cosy_cosp)]
}
/// Rotation default is stored as Euler in RNA, exposed as quaternion.
pub fn node_socket_get_rotation(s: &Socket) -> [f32;4] {
    match s.default_value { SocketValue::RotationEuler(e) => euler_to_quat(e),
                            _ => [1.0, 0.0, 0.0, 0.0] }
}
pub fn node_socket_set_rotation(s: &mut Socket, quat: [f32;4]) {
    s.default_value = SocketValue::RotationEuler(quat_to_euler(quat));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn math_availability() {
        let mut n = Node { custom1: math_op::SQRT,
            inputs: vec![Socket::default(); 3], ..Default::default() };
        node_math_update(&mut n);
        assert!(!n.inputs[1].available && !n.inputs[2].available);
        n.custom1 = math_op::COMPARE; node_math_update(&mut n);
        assert!(n.inputs[1].available && n.inputs[2].available);
        n.custom1 = math_op::ADD; node_math_update(&mut n);
        assert!(n.inputs[1].available && !n.inputs[2].available);
    }
    #[test] fn labels_and_rotation() {
        let mut socks = vec![Socket::default(); 3];
        assert!(node_combsep_color_label(&mut socks, combsep::HSV));
        assert_eq!(socks[2].label, "Value");
        assert!(!node_combsep_color_label(&mut socks, 99));
        let node = Node { id_name: Some("IMphoto.png".into()), ..Default::default() };
        assert_eq!(node_image_label(&node), "photo.png");
        assert_eq!(enum_label(&[(0,"Add")], 7), "Unknown");
        let mut s = Socket::default();
        node_socket_set_rotation(&mut s, euler_to_quat([0.1, -0.2, 0.3]));
        let q = node_socket_get_rotation(&s);
        let q0 = euler_to_quat([0.1, -0.2, 0.3]);
        for i in 0..4 { assert!((q[i]-q0[i]).abs() < 1e-5); }
    }
}
