// Interface template: `interface_template_matrix.cc` (upstream Blender, commit 7d892b4e).
// Rust conversion over self-contained stand-ins; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/editors/interface/templates/interface_template_matrix.cc";
pub const ORIGINAL_LINES: u32 = 229;
pub const STATUS: &str = "written";

// 4x4 matrix template: decomposition display mirroring Object Transform UI.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RotationMode { Quat, AxisAngle, EulerXyz, EulerXzy, EulerYxz, EulerYzx, EulerZxy, EulerZyx }
pub const ROTATION_MODES: &[(RotationMode, &str, &str)] = &[
    (RotationMode::Quat, "Quaternion (WXYZ)", "Quaternion rotation"),
    (RotationMode::AxisAngle, "Axis Angle", "Axis-angle rotation"),
    (RotationMode::EulerXyz, "XYZ Euler", "Euler rotation, XYZ order"),
    (RotationMode::EulerXzy, "XZY Euler", "Euler rotation, XZY order"),
    (RotationMode::EulerYxz, "YXZ Euler", "Euler rotation, YXZ order"),
    (RotationMode::EulerYzx, "YZX Euler", "Euler rotation, YZX order"),
    (RotationMode::EulerZxy, "ZXY Euler", "Euler rotation, ZXY order"),
    (RotationMode::EulerZyx, "ZYX Euler", "Euler rotation, ZYX order"),
];
pub fn rotation_mode_name(m: RotationMode) -> &'static str {
    ROTATION_MODES.iter().find(|(mode, _, _)| *mode == m).map(|(_, n, _)| *n).unwrap_or("XYZ Euler") }
/// format_coefficient: 3 decimals, negative zero normalised.
pub fn format_coefficient(v: f32) -> String { format!("{:.3}", v + 0.0) }
/// format_unit_value stand-in: length in metres / angle in degrees.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnitKind { Length, Angle }
pub fn format_unit_value(v: f32, kind: UnitKind) -> String {
    match kind { UnitKind::Length => format!("{:.3} m", v + 0.0),
                 UnitKind::Angle => format!("{:.1}\u{b0}", (v + 0.0).to_degrees()) } }
pub type Mat4 = [[f32; 4]; 4]; // column-major columns, like Blender float[4][4]
pub fn identity() -> Mat4 { [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]] }
fn col_len(m: &Mat4, c: usize) -> f32 { (m[c][0]*m[c][0]+m[c][1]*m[c][1]+m[c][2]*m[c][2]).sqrt() }
fn dot_col(m: &Mat4, a: usize, b: usize) -> f32 { m[a][0]*m[b][0]+m[a][1]*m[b][1]+m[a][2]*m[b][2] }
/// is_orthogonal_m3: basis columns mutually perpendicular (no shear).
pub fn has_shear(m: &Mat4) -> bool {
    let eps = 1e-4;
    dot_col(m,0,1).abs() > eps || dot_col(m,0,2).abs() > eps || dot_col(m,1,2).abs() > eps }
#[derive(Clone, Debug, PartialEq)]
pub struct Decomposed { pub location: [f32;3], pub quat: [f32;4], pub scale: [f32;3], pub shear: bool }
/// mat4_decompose stand-in: translation column, column lengths as scale,
/// normalised basis converted to a quaternion (w,x,y,z).
pub fn decompose(m: &Mat4) -> Decomposed {
    let scale = [col_len(m,0), col_len(m,1), col_len(m,2)];
    let mut r = [[0.0f32;3];3];
    for c in 0..3 { let s = if scale[c] == 0.0 { 1.0 } else { scale[c] };
        for row in 0..3 { r[c][row] = m[c][row] / s; } }
    // r[col][row]; trace over diagonal r[0][0]+r[1][1]+r[2][2].
    let trace = r[0][0] + r[1][1] + r[2][2];
    let quat = if trace > 0.0 {
        let s = (trace + 1.0).sqrt() * 2.0;
        [0.25*s, (r[1][2]-r[2][1])/s, (r[2][0]-r[0][2])/s, (r[0][1]-r[1][0])/s]
    } else if r[0][0] > r[1][1] && r[0][0] > r[2][2] {
        let s = (1.0 + r[0][0] - r[1][1] - r[2][2]).sqrt() * 2.0;
        [(r[1][2]-r[2][1])/s, 0.25*s, (r[1][0]+r[0][1])/s, (r[2][0]+r[0][2])/s]
    } else if r[1][1] > r[2][2] {
        let s = (1.0 + r[1][1] - r[0][0] - r[2][2]).sqrt() * 2.0;
        [(r[2][0]-r[0][2])/s, (r[1][0]+r[0][1])/s, 0.25*s, (r[2][1]+r[1][2])/s]
    } else {
        let s = (1.0 + r[2][2] - r[0][0] - r[1][1]).sqrt() * 2.0;
        [(r[0][1]-r[1][0])/s, (r[2][0]+r[0][2])/s, (r[2][1]+r[1][2])/s, 0.25*s]
    };
    Decomposed { location: [m[3][0], m[3][1], m[3][2]], quat, scale, shear: has_shear(m) }
}
pub fn quat_to_axis_angle(q: [f32;4]) -> ([f32;3], f32) {
    let w = q[0].clamp(-1.0, 1.0); let angle = 2.0 * w.acos();
    let s = (1.0 - w*w).sqrt();
    if s < 1e-6 { ([1.0,0.0,0.0], angle) } else { ([q[1]/s, q[2]/s, q[3]/s], angle) } }
/// XYZ Euler from quaternion (other orders share the display path).
pub fn quat_to_euler_xyz(q: [f32;4]) -> [f32;3] {
    let [w,x,y,z] = q;
    let sinr = 2.0*(w*x + y*z); let cosr = 1.0 - 2.0*(x*x + y*y);
    let sinp = (2.0*(w*y - z*x)).clamp(-1.0, 1.0);
    let siny = 2.0*(w*z + x*y); let cosy = 1.0 - 2.0*(y*y + z*z);
    [sinr.atan2(cosr), sinp.asin(), siny.atan2(cosy)] }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MatrixRow { pub label: String, pub value: String }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MatrixTemplate { pub shear_warning: bool, pub rows: Vec<MatrixRow>, pub mode_name: &'static str }
/// draw_matrix_template as a row plan; mode only affects display.
pub fn template_matrix(m: &Mat4, mode: RotationMode) -> MatrixTemplate {
    let d = decompose(m); let mut rows = Vec::new();
    for (i, axis) in ["Location X","Y","Z"].iter().enumerate() {
        rows.push(MatrixRow { label: axis.to_string(), value: format_unit_value(d.location[i], UnitKind::Length) }); }
    match mode {
        RotationMode::Quat => for (i, axis) in ["Rotation W","X","Y","Z"].iter().enumerate() {
            rows.push(MatrixRow { label: axis.to_string(), value: format_coefficient(d.quat[i]) }); },
        RotationMode::AxisAngle => {
            let (axis, angle) = quat_to_axis_angle(d.quat);
            rows.push(MatrixRow { label: "Rotation W".into(), value: format_unit_value(angle, UnitKind::Angle) });
            for (i, a) in ["X","Y","Z"].iter().enumerate() {
                rows.push(MatrixRow { label: a.to_string(), value: format_coefficient(axis[i]) }); } }
        _ => { let e = quat_to_euler_xyz(d.quat);
            for (i, a) in ["Rotation X","Y","Z"].iter().enumerate() {
                rows.push(MatrixRow { label: a.to_string(), value: format_unit_value(e[i], UnitKind::Angle) }); } }
    }
    rows.push(MatrixRow { label: "Mode".into(), value: rotation_mode_name(mode).into() });
    for (i, axis) in ["Scale X","Y","Z"].iter().enumerate() {
        rows.push(MatrixRow { label: axis.to_string(), value: format_coefficient(d.scale[i]) }); }
    MatrixTemplate { shear_warning: d.shear, rows, mode_name: rotation_mode_name(mode) }
}
/// Property validation: float, matrix subtype, 16 elements.
pub fn validate_matrix_prop(is_float: bool, is_matrix_subtype: bool, array_len: usize) -> Result<(), String> {
    if is_float && is_matrix_subtype && array_len == 16 { Ok(()) }
    else { Err("4x4 Matrix property not found".into()) } }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn identity_display() {
        let t = template_matrix(&identity(), RotationMode::EulerXyz);
        assert!(!t.shear_warning);
        assert_eq!(t.rows[0].value, "0.000 m");
        assert_eq!(t.rows.last().unwrap().value, "1.000");
    }
    #[test] fn translation_and_shear() {
        let mut m = identity(); m[3] = [1.0, 2.0, 3.0, 1.0]; m[1][0] = 0.5;
        let d = decompose(&m);
        assert_eq!(d.location, [1.0,2.0,3.0]); assert!(d.shear);
    }
    #[test] fn negative_zero_and_validation() {
        assert_eq!(format_coefficient(-0.0), "0.000");
        assert!(validate_matrix_prop(true, true, 16).is_ok());
        assert!(validate_matrix_prop(true, false, 16).is_err());
    }
}
