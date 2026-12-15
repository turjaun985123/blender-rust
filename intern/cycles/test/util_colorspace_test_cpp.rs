//! Rust port of upstream Blender file `intern/cycles/test/util_colorspace_test.cpp` (Cycles test).
//! Self-contained: the code under test is a local stand-in, cases mirror upstream.
pub const ORIGINAL_PATH: &str = "intern/cycles/test/util_colorspace_test.cpp";
pub const ORIGINAL_LINES: u32 = 45;
pub const STATUS: &str = "written-partial: OCIO default config replaced by local XYZ-matrix table for the named scene-linear spaces";

//! Scene-linear interop ID detection for known working spaces.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transform { pub rows: [[f32; 4]; 3] }
pub fn xyz_to_rec709() -> Transform {
    Transform { rows: [[3.2409699,-1.5373832,-0.4986108,0.0],
                       [-0.9692436,1.8759675,0.0415551,0.0],
                       [0.0556301,-0.2039770,1.0569715,0.0]] }
}
pub fn xyz_to_rec2020() -> Transform {
    Transform { rows: [[1.7166512,-0.3556708,-0.2533663,0.0],
                       [-0.6666844,1.6164812,0.0157685,0.0],
                       [0.0176399,-0.0427706,0.9421031,0.0]] }
}
pub fn xyz_to_acescg() -> Transform {
    // Inverse of the AP1-to-XYZ matrix used upstream.
    let m = [[0.652238f32,0.128237,0.169983],[0.267672,0.674340,0.057988],
             [-0.005382,0.001369,1.093071]];
    let (a,b,c,d,e,f,g,h,i) = (m[0][0],m[0][1],m[0][2],m[1][0],m[1][1],m[1][2],
                               m[2][0],m[2][1],m[2][2]);
    let det = a*(e*i-f*h) - b*(d*i-f*g) + c*(d*h-e*g);
    let s = 1.0 / det;
    Transform { rows: [
        [(e*i-f*h)*s,(c*h-b*i)*s,(b*f-c*e)*s,0.0],
        [(f*g-d*i)*s,(a*i-c*g)*s,(c*d-a*f)*s,0.0],
        [(d*h-e*g)*s,(b*g-a*h)*s,(a*e-b*d)*s,0.0]] }
}
fn equal_threshold(a: &Transform, b: &Transform, eps: f32) -> bool {
    a.rows.iter().zip(b.rows).all(|(x, y)| x.iter().zip(y).all(|(p, q)| (p - q).abs() <= eps))
}
/// XYZ-to-scene-linear matrix for a named space in the OCIO default config
/// (P3-D65 matrix is the standard XYZ D65 to linear P3 one).
pub fn xyz_to_scene_linear(scene_linear: &str) -> Option<Transform> {
    match scene_linear {
        "Linear Rec.709 (sRGB)" => Some(xyz_to_rec709()),
        "Linear Rec.2020" => Some(xyz_to_rec2020()),
        "ACEScg" => Some(xyz_to_acescg()),
        "Linear P3-D65" => Some(Transform { rows: [
            [2.4934969,-0.9313836,-0.4027108,0.0],
            [-0.8294890,1.7626641,0.0236247,0.0],
            [0.0358458,-0.0761724,0.9568845,0.0]] }),
        _ => None,
    }
}
pub fn scene_linear_interop_id(scene_linear: &str, srgb_encoded: bool) -> &'static str {
    let Some(xyz) = xyz_to_scene_linear(scene_linear) else { return "unknown" };
    let (lin, srgb) = if equal_threshold(&xyz, &xyz_to_rec709(), 0.0001) {
        ("lin_rec709_scene", "srgb_rec709_scene")
    } else if equal_threshold(&xyz, &xyz_to_rec2020(), 0.0001) {
        ("lin_rec2020_scene", "srgb_rec2020_scene")
    } else if equal_threshold(&xyz, &xyz_to_acescg(), 0.0001) {
        ("lin_ap1_scene", "srgb_ap1_scene")
    } else {
        ("unknown", "unknown")
    };
    if srgb_encoded { srgb } else { lin }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn scene_linear_interop_id_cases() {
        assert_eq!(scene_linear_interop_id("Linear Rec.709 (sRGB)", false), "lin_rec709_scene");
        assert_eq!(scene_linear_interop_id("Linear Rec.709 (sRGB)", true), "srgb_rec709_scene");
        assert_eq!(scene_linear_interop_id("Linear Rec.2020", false), "lin_rec2020_scene");
        assert_eq!(scene_linear_interop_id("Linear Rec.2020", true), "srgb_rec2020_scene");
        assert_eq!(scene_linear_interop_id("ACEScg", false), "lin_ap1_scene");
        assert_eq!(scene_linear_interop_id("ACEScg", true), "srgb_ap1_scene");
        assert_eq!(scene_linear_interop_id("Linear P3-D65", false), "unknown");
    }
}
