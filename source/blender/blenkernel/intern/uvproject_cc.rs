//! Rust port of upstream `source/blender/blenkernel/intern/uvproject.cc`.
//! Projecting 3D points to UVs from a camera or from the current view
//! (used by "Project from View" UV unwrapping).
//!
//! Matrices are column-major `[[f32; 4]; 4]` indexed `[col][row]`, matching
//! Blender's `float[4][4]` layout, so `mul_m4_v4` semantics carry over.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/uvproject.cc";
pub const ORIGINAL_LINES: u32 = 203;
pub const STATUS: &str = "written";

/// Camera types (`eCamera_Type` in DNA_camera_types.h).
pub const CAM_PERSP: i8 = 0;
pub const CAM_ORTHO: i8 = 1;
pub const CAM_PANO: i8 = 2;
pub const CAM_CUSTOM: i8 = 3;

pub type Mat4 = [[f32; 4]; 4];

pub const MAT4_IDENTITY: Mat4 = [
    [1.0, 0.0, 0.0, 0.0],
    [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0],
    [0.0, 0.0, 0.0, 1.0],
];

/// `mul_m4_v4`: transform a homogeneous point in place.
pub fn mul_m4_v4(m: &Mat4, v: &mut [f32; 4]) {
    let src = *v;
    for row in 0..4 {
        v[row] = m[0][row] * src[0] + m[1][row] * src[1] + m[2][row] * src[2] + m[3][row] * src[3];
    }
}

/// `mul_v3_m4v3`: transform a 3D point (implicit w = 1, no divide).
pub fn mul_v3_m4v3(m: &Mat4, src: [f32; 3]) -> [f32; 3] {
    let mut v = [src[0], src[1], src[2], 1.0];
    mul_m4_v4(m, &mut v);
    [v[0], v[1], v[2]]
}

/// Determinant of a 4x4 (cofactor expansion along the first row).
pub fn determinant_m4(m: &Mat4) -> f32 {
    let det3 = |a: [[f32; 3]; 3]| -> f32 {
        a[0][0] * (a[1][1] * a[2][2] - a[2][1] * a[1][2])
            - a[1][0] * (a[0][1] * a[2][2] - a[2][1] * a[0][2])
            + a[2][0] * (a[0][1] * a[1][2] - a[1][1] * a[0][2])
    };
    let minor = |skip_col: usize| -> [[f32; 3]; 3] {
        let mut out = [[0.0f32; 3]; 3];
        let mut c = 0;
        for col in 0..4 {
            if col == skip_col {
                continue;
            }
            for row in 1..4 {
                out[c][row - 1] = m[col][row];
            }
            c += 1;
        }
        out
    };
    m[0][0] * det3(minor(0)) - m[1][0] * det3(minor(1)) + m[2][0] * det3(minor(2))
        - m[3][0] * det3(minor(3))
}

/// General 4x4 inverse via Gauss-Jordan; `None` when (near-)singular,
/// mirroring `invert_m4` returning false.
pub fn invert_m4(m: &Mat4) -> Option<Mat4> {
    // Augmented matrix in row-major scratch space.
    let mut a = [[0.0f32; 8]; 4];
    for col in 0..4 {
        for row in 0..4 {
            a[row][col] = m[col][row];
        }
        a[row][4 + row] = 1.0;
    }
    for col in 0..4 {
        // Partial pivot.
        let mut pivot = col;
        for row in (col + 1)..4 {
            if a[row][col].abs() > a[pivot][col].abs() {
                pivot = row;
            }
        }
        if a[pivot][col].abs() < 1e-12 {
            return None;
        }
        a.swap(col, pivot);
        let inv_pivot = 1.0 / a[col][col];
        for j in 0..8 {
            a[col][j] *= inv_pivot;
        }
        for row in 0..4 {
            if row != col {
                let factor = a[row][col];
                if factor != 0.0 {
                    for j in 0..8 {
                        a[row][j] -= factor * a[col][j];
                    }
                }
            }
        }
    }
    let mut out = MAT4_IDENTITY;
    for col in 0..4 {
        for row in 0..4 {
            out[col][row] = a[row][4 + col];
        }
    }
    Some(out)
}

/// `normalize_m4`: divide each basis column by its length, dropping scale.
pub fn normalize_m4(m: &mut Mat4) {
    for col in 0..3 {
        let len = (m[col][0] * m[col][0] + m[col][1] * m[col][1] + m[col][2] * m[col][2]).sqrt();
        if len != 0.0 {
            for row in 0..3 {
                m[col][row] /= len;
            }
        }
    }
}

/// Field of view from focal length and sensor size (`focallength_to_fov`).
pub fn focallength_to_fov(focal_length: f32, sensor: f32) -> f32 {
    2.0 * (0.5 * sensor / focal_length).atan()
}

/// The camera fields this file reads (DNA `Camera` subset).
#[derive(Debug, Clone, Copy)]
pub struct Camera {
    pub cam_type: i8,
    pub lens: f32,
    pub sensor_x: f32,
    pub ortho_scale: f32,
    pub shiftx: f32,
    pub shifty: f32,
}

impl Default for Camera {
    fn default() -> Self {
        Camera {
            cam_type: CAM_PERSP,
            lens: 50.0,
            sensor_x: 36.0,
            ortho_scale: 6.0,
            shiftx: 0.0,
            shifty: 0.0,
        }
    }
}

/// Precomputed camera projection state.
#[derive(Debug, Clone, Copy)]
pub struct ProjCameraInfo {
    pub camangle: f32,
    pub camsize: f32,
    pub xasp: f32,
    pub yasp: f32,
    pub shiftx: f32,
    pub shifty: f32,
    pub rotmat: Mat4,
    pub caminv: Mat4,
    pub do_persp: bool,
    pub do_pano: bool,
    pub do_rotmat: bool,
}

/// Project one point through the camera described by `uci`.
pub fn bke_uvproject_from_camera(source: [f32; 3], uci: &ProjCameraInfo) -> [f32; 2] {
    let mut pv4 = [source[0], source[1], source[2], 1.0];
    if uci.do_rotmat {
        mul_m4_v4(&uci.rotmat, &mut pv4);
    }
    mul_m4_v4(&uci.caminv, &mut pv4);

    let mut target = [0.0f32; 2];
    if uci.do_pano {
        let angle = pv4[0].atan2(-pv4[2]) / (std::f32::consts::PI * 2.0);
        if !uci.do_persp {
            target[0] = angle;
            target[1] = pv4[1] / uci.camsize;
        } else {
            let len2d = (pv4[0] * pv4[0] + pv4[2] * pv4[2]).sqrt();
            target[0] = angle * (std::f32::consts::PI / uci.camangle);
            target[1] = pv4[1] / (len2d * (uci.camsize * 2.0));
        }
    } else {
        if pv4[2] == 0.0 {
            pv4[2] = 0.00001;
        }
        if !uci.do_persp {
            target[0] = pv4[0] / uci.camsize;
            target[1] = pv4[1] / uci.camsize;
        } else {
            target[0] = (-pv4[0] * ((1.0 / uci.camsize) / pv4[2])) / 2.0;
            target[1] = (-pv4[1] * ((1.0 / uci.camsize) / pv4[2])) / 2.0;
        }
    }

    target[0] *= uci.xasp;
    target[1] *= uci.yasp;
    target[0] += uci.shiftx;
    target[1] += uci.shifty;
    target
}

/// Project through a view: object matrix, then perspective matrix, then a
/// window-size normalisation that compensates the view matrix scaling.
pub fn bke_uvproject_from_view(
    source: [f32; 3],
    persmat: &Mat4,
    rotmat: &Mat4,
    winx_in: f32,
    winy_in: f32,
) -> [f32; 2] {
    let (mut winx, mut winy) = (winx_in, winy_in);
    let mut pv4 = [source[0], source[1], source[2], 1.0];
    mul_m4_v4(rotmat, &mut pv4);
    mul_m4_v4(persmat, &mut pv4);

    let mut target = [0.0f32; 2];
    if pv4[3].abs() > 0.00001 {
        target[0] = winx / 2.0 + (winx / 2.0) * pv4[0] / pv4[3];
        target[1] = winy / 2.0 + (winy / 2.0) * pv4[1] / pv4[3];
    } else {
        target[0] = winx / 2.0 + (winx / 2.0) * pv4[0];
        target[1] = winy / 2.0 + (winy / 2.0) * pv4[1];
    }

    let (mut x, mut y) = (0.0f32, 0.0f32);
    if winx > winy {
        y = (winx - winy) / 2.0;
        winy = winx;
    } else {
        x = (winy - winx) / 2.0;
        winx = winy;
    }
    target[0] = (x + target[0]) / winx;
    target[1] = (y + target[1]) / winy;
    target
}

/// Build projection info for a camera object. `object_to_world` is the
/// camera object's matrix; `rotmat` optionally pre-transforms points
/// (usually the projected object's matrix). `None` when the camera matrix
/// cannot be inverted.
pub fn bke_uvproject_camera_info(
    camera: &Camera,
    object_to_world: &Mat4,
    rotmat: Option<&Mat4>,
    winx: f32,
    winy: f32,
) -> Option<ProjCameraInfo> {
    let do_pano = camera.cam_type == CAM_PANO;
    let do_persp = camera.cam_type == CAM_PERSP || camera.cam_type == CAM_CUSTOM;
    let camangle = focallength_to_fov(camera.lens, camera.sensor_x) / 2.0;
    let camsize = if do_persp {
        camangle.tan()
    } else {
        camera.ortho_scale
    };

    // Account for scaled cameras, then invert.
    let mut caminv = *object_to_world;
    normalize_m4(&mut caminv);
    let caminv = invert_m4(&caminv)?;

    let (xasp, yasp) = if winx > winy {
        (1.0, winx / winy)
    } else {
        (winy / winx, 1.0)
    };

    Some(ProjCameraInfo {
        camangle,
        camsize,
        xasp,
        yasp,
        // The 0.5 centres UVs in the 0..1 range.
        shiftx: 0.5 - camera.shiftx * xasp,
        shifty: 0.5 - camera.shifty * yasp,
        rotmat: rotmat.copied().unwrap_or(MAT4_IDENTITY),
        caminv,
        do_persp,
        do_pano,
        do_rotmat: rotmat.is_some(),
    })
}

/// Orthographic projection from the view rotation only.
pub fn bke_uvproject_from_view_ortho(source: [f32; 3], rotmat: &Mat4) -> [f32; 2] {
    let pv = mul_v3_m4v3(rotmat, source);
    [-pv[0], pv[2]]
}

/// Scale the aspect factors (e.g. to fit a sub-rectangle of the image).
pub fn bke_uvproject_camera_info_scale(uci: &mut ProjCameraInfo, scale_x: f32, scale_y: f32) {
    uci.xasp *= scale_x;
    uci.yasp *= scale_y;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn approx(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-5
    }

    #[test]
    fn invert_round_trip() {
        let mut m = MAT4_IDENTITY;
        m[3] = [1.0, 2.0, 3.0, 1.0];
        m[0][0] = 2.0;
        let inv = invert_m4(&m).unwrap();
        let mut v = [1.0, 1.0, 1.0, 1.0];
        mul_m4_v4(&m, &mut v);
        mul_m4_v4(&inv, &mut v);
        assert!(approx(v[0], 1.0) && approx(v[1], 1.0) && approx(v[2], 1.0));
        assert!(invert_m4(&[[0.0; 4]; 4]).is_none());
    }

    #[test]
    fn camera_centre_projects_to_uv_centre() {
        let cam = Camera::default();
        let info = bke_uvproject_camera_info(&cam, &MAT4_IDENTITY, None, 100.0, 100.0).unwrap();
        // Point straight in front of a camera looking down -Z.
        let uv = bke_uvproject_from_camera([0.0, 0.0, -5.0], &info);
        assert!(approx(uv[0], 0.5) && approx(uv[1], 0.5));
        // Off-axis point moves in +U for +X in front of the camera.
        let uv2 = bke_uvproject_from_camera([1.0, 0.0, -5.0], &info);
        assert!(uv2[0] > 0.5);
    }

    #[test]
    fn ortho_and_view_projection() {
        assert_eq!(
            bke_uvproject_from_view_ortho([2.0, 9.0, 3.0], &MAT4_IDENTITY),
            [-2.0, 3.0]
        );
        let uv = bke_uvproject_from_view(
            [0.0, 0.0, 0.0],
            &MAT4_IDENTITY,
            &MAT4_IDENTITY,
            200.0,
            100.0,
        );
        assert!(approx(uv[0], 0.5) && approx(uv[1], 0.5));
    }

    #[test]
    fn aspect_and_scale() {
        let cam = Camera::default();
        let mut info =
            bke_uvproject_camera_info(&cam, &MAT4_IDENTITY, None, 200.0, 100.0).unwrap();
        assert!(approx(info.xasp, 1.0) && approx(info.yasp, 2.0));
        bke_uvproject_camera_info_scale(&mut info, 0.5, 0.25);
        assert!(approx(info.xasp, 0.5) && approx(info.yasp, 0.5));
    }
}
