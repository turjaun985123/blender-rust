//! Rust port of `source/blender/blenkernel/intern/camera.cc`.
//! Camera datablock defaults, CameraParams/viewplane/projection matrix,
//! view border + render border, view frame, frame-fit to coords,
//! multi-view (stereo) matrices/shift, background images, DOF distance.
//! Matrices are column-major [col][row] as in Blender (`float[4][4]`).
//! Omitted (named): blend-file IO + Cycles compatibility IDProps,
//! depsgraph/scene display-point iteration for fit-to-scene (coords
//! variant implemented), pose-channel lookup (caller passes position).
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/camera.cc";
pub const ORIGINAL_LINES: u32 = 1484;
pub const STATUS: &str = "written-partial";

pub const DEFAULT_SENSOR_WIDTH: f32 = 36.0;
pub const DEFAULT_SENSOR_HEIGHT: f32 = 24.0;
pub const CAMERA_PARAM_ZOOM_INIT_CAMOB: f32 = 1.0;
pub const CAMERA_PARAM_ZOOM_INIT_PERSP: f32 = 2.0;
pub const CAM_SHOWPASSEPARTOUT: u32 = 1 << 0;
pub const CAM_BGIMG_FLAG_EXPANDED: u32 = 1 << 0;
pub const CAM_BGIMG_FLAG_CAMERA_ASPECT: u32 = 1 << 1;
pub const CAM_BGIMG_FLAG_OVERRIDE_LIBRARY_LOCAL: u32 = 1 << 2;
pub const IMA_ANIM_ALWAYS: u32 = 1 << 0;
pub const CAM_S3D_SPHERICAL: u32 = 1 << 0;

pub type Mat4 = [[f32;4];4];
pub type Vec3 = [f32;3];
pub fn mat4_identity() -> Mat4 {
    let mut m = [[0.0;4];4];
    for i in 0..4 { m[i][i] = 1.0; }
    m
}
pub fn mat4_mul(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut r = [[0.0;4];4];
    for c in 0..4 { for row in 0..4 {
        r[c][row] = (0..4).map(|k| a[k][row]*b[c][k]).sum();
    } }
    r
}
pub fn mat4_mul_vec3(m: &Mat4, v: Vec3) -> Vec3 {
    [0,1,2].map(|row| m[0][row]*v[0]+m[1][row]*v[1]+m[2][row]*v[2]+m[3][row])
}
pub fn mat4_translation(m: &Mat4) -> Vec3 { [m[3][0],m[3][1],m[3][2]] }
pub fn mat4_invert(m: &Mat4) -> Option<Mat4> {
    // Gauss-Jordan on augmented matrix (row-major view).
    let mut a = [[0.0f32;8];4];
    for row in 0..4 { for col in 0..4 {
        a[row][col] = m[col][row];
        a[row][4+col] = if row==col {1.0} else {0.0};
    } }
    for col in 0..4 {
        let pivot = (col..4).max_by(|&r1,&r2|
            a[r1][col].abs().partial_cmp(&a[r2][col].abs()).unwrap())?;
        if a[pivot][col].abs() < 1e-12 { return None; }
        a.swap(col, pivot);
        let d = a[col][col];
        for j in 0..8 { a[col][j] /= d; }
        for row in 0..4 {
            if row != col {
                let f = a[row][col];
                for j in 0..8 { a[row][j] -= f*a[col][j]; }
            }
        }
    }
    let mut r = [[0.0;4];4];
    for row in 0..4 { for col in 0..4 { r[col][row] = a[row][4+col]; } }
    Some(r)
}
/// Strip scale: normalize the three basis columns.
pub fn mat4_normalize(m: &Mat4) -> Mat4 {
    let mut r = *m;
    for c in 0..3 {
        let l = (r[c][0].powi(2)+r[c][1].powi(2)+r[c][2].powi(2)).sqrt();
        if l > 0.0 { for row in 0..3 { r[c][row] /= l; } }
    }
    r
}
pub fn mat4_size(m: &Mat4) -> Vec3 {
    [0,1,2].map(|c| (m[c][0].powi(2)+m[c][1].powi(2)+m[c][2].powi(2)).sqrt())
}
pub fn size_to_mat4(size: Vec3) -> Mat4 {
    let mut m = mat4_identity();
    for i in 0..3 { m[i][i] = size[i]; }
    m
}
fn dot(a: Vec3, b: Vec3) -> f32 { a[0]*b[0]+a[1]*b[1]+a[2]*b[2] }
fn sub(a: Vec3, b: Vec3) -> Vec3 { [a[0]-b[0],a[1]-b[1],a[2]-b[2]] }
fn normalize3(a: Vec3) -> Vec3 {
    let l = dot(a,a).sqrt();
    if l > 0.0 { [a[0]/l,a[1]/l,a[2]/l] } else { [0.0;3] }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CameraType { Persp, Ortho, Pano, Custom }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SensorFit { Auto, Hor, Vert }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StereoConvergence { OffAxis, Parallel, Toe }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StereoPivot { Center, Left, Right }

#[derive(Clone, Debug, PartialEq)]
pub struct StereoSettings {
    pub interocular_distance: f32, pub convergence_distance: f32,
    pub convergence_mode: StereoConvergence, pub pivot: StereoPivot,
    pub flag: u32, pub pole_merge_angle_from: f32, pub pole_merge_angle_to: f32,
}
impl Default for StereoSettings {
    fn default() -> Self { Self {
        interocular_distance: 0.065, convergence_distance: 30.0*0.065,
        convergence_mode: StereoConvergence::OffAxis,
        pivot: StereoPivot::Center, flag: 0,
        pole_merge_angle_from: 60f32.to_radians(),
        pole_merge_angle_to: 75f32.to_radians() } }
}
#[derive(Clone, Debug, PartialEq)]
pub struct DofSettings {
    pub focus_object: Option<u64>, pub focus_subtarget: String,
    pub focus_distance: f32, pub aperture_fstop: f32,
    pub aperture_rotation: f32, pub aperture_ratio: f32,
    pub aperture_blades: i32, pub flag: u32,
}
impl Default for DofSettings {
    fn default() -> Self { Self { focus_object:None, focus_subtarget:String::new(),
        focus_distance:10.0, aperture_fstop:2.8, aperture_rotation:0.0,
        aperture_ratio:1.0, aperture_blades:0, flag:0 } }
}
#[derive(Clone, Debug, PartialEq)]
pub struct BgImage {
    pub image: Option<u64>, pub clip: Option<u64>,
    pub iuser_flag: u32, pub offset: [f32;2], pub scale: f32,
    pub rotation: f32, pub alpha: f32, pub flag: u32, pub source: i32,
}
impl Default for BgImage {
    fn default() -> Self { Self { image:None, clip:None, iuser_flag:0,
        offset:[0.0;2], scale:0.0, rotation:0.0, alpha:0.0, flag:0, source:0 } }
}

#[derive(Clone, Debug)]
pub struct Camera {
    pub name: String,
    pub cam_type: CameraType,
    pub flag: u32, pub passepartalpha: f32,
    pub clip_start: f32, pub clip_end: f32,
    pub lens: f32, pub ortho_scale: f32, pub drawsize: f32,
    pub sensor_x: f32, pub sensor_y: f32,
    pub shiftx: f32, pub shifty: f32,
    pub sensor_fit: SensorFit,
    pub panorama_type: i32, pub fisheye_fov: f32, pub fisheye_lens: f32,
    pub latitude_min: f32, pub latitude_max: f32,
    pub longitude_min: f32, pub longitude_max: f32,
    pub fisheye_polynomial: [f32;5],
    pub custom_shader: Option<u64>, pub custom_filepath: String,
    pub custom_bytecode: Option<Vec<u8>>,
    pub dof: DofSettings,
    pub bg_images: Vec<BgImage>,
    pub stereo: StereoSettings,
    pub composition_guide_color: [f32;4],
}
impl Default for Camera {
    fn default() -> Self { Self {
        name: String::new(), cam_type: CameraType::Persp,
        flag: CAM_SHOWPASSEPARTOUT, passepartalpha: 0.5,
        clip_start: 0.1, clip_end: 1000.0,
        lens: 50.0, ortho_scale: 6.0, drawsize: 1.0,
        sensor_x: DEFAULT_SENSOR_WIDTH, sensor_y: DEFAULT_SENSOR_HEIGHT,
        shiftx: 0.0, shifty: 0.0, sensor_fit: SensorFit::Auto,
        panorama_type: 0, fisheye_fov: std::f32::consts::PI, fisheye_lens: 10.5,
        latitude_min: -0.5*std::f32::consts::PI,
        latitude_max: 0.5*std::f32::consts::PI,
        longitude_min: -std::f32::consts::PI,
        longitude_max: std::f32::consts::PI,
        fisheye_polynomial: [-1.1735143712967577e-05, -0.019988736953434998,
            -3.3525322965709175e-06, 3.099275275886036e-06, -2.6064646454854524e-08],
        custom_shader: None, custom_filepath: String::new(),
        custom_bytecode: None, dof: DofSettings::default(),
        bg_images: Vec::new(), stereo: StereoSettings::default(),
        composition_guide_color: [0.5,0.5,0.5,1.0] } }
}
impl Camera {
    pub fn add(name: &str) -> Self { Self { name: name.into(), ..Default::default() } }
    /// `camera_copy_data`: bg images deep-copied, bytecode duplicated.
    pub fn copy_data(&self, name: &str) -> Self {
        let mut c = self.clone();
        c.name = name.into();
        c.bg_images = self.bg_images.iter()
            .map(|b| background_image_copy(b, false)).collect();
        c
    }
    pub fn free_data(&mut self) {
        self.bg_images.clear(); self.custom_bytecode = None;
    }
    /// `camera_foreach_id`: focus object, bg image/clip, custom shader.
    pub fn foreach_id(&self) -> Vec<u64> {
        let mut v = Vec::new();
        if let Some(id) = self.dof.focus_object { v.push(id); }
        for bg in &self.bg_images {
            if let Some(id) = bg.image { v.push(id); }
            if let Some(id) = bg.clip { v.push(id); }
        }
        if let Some(id) = self.custom_shader { v.push(id); }
        v
    }
    pub fn foreach_path(&self) -> Option<&str> {
        if self.custom_filepath.is_empty() { None }
        else { Some(&self.custom_filepath) }
    }
    /// Blend-read fixups: clear scene ref (modelled), drop local
    /// override flag on bg images when linked.
    pub fn blend_read_prepare(&mut self, linked: bool) {
        if linked {
            for bg in &mut self.bg_images {
                bg.flag &= !CAM_BGIMG_FLAG_OVERRIDE_LIBRARY_LOCAL;
            }
        }
    }
}

/// `BKE_camera_object_dof_distance`; focus_pos = resolved focus object /
/// pose-channel world position when present.
pub fn object_dof_distance(cam: &Camera, is_camera_object: bool,
                           object_to_world: &Mat4,
                           focus_pos: Option<Vec3>) -> f32 {
    if !is_camera_object { return 0.0; }
    if cam.dof.focus_object.is_some() {
        if let Some(pos) = focus_pos {
            let view_dir = normalize3([object_to_world[2][0],
                                       object_to_world[2][1],
                                       object_to_world[2][2]]);
            let dof_dir = sub(mat4_translation(object_to_world), pos);
            return dot(view_dir, dof_dir).abs().max(1e-5);
        }
    }
    cam.dof.focus_distance.max(1e-5)
}
pub fn sensor_size(fit: SensorFit, sensor_x: f32, sensor_y: f32) -> f32 {
    if fit == SensorFit::Vert { sensor_y } else { sensor_x }
}
pub fn sensor_fit(fit: SensorFit, sizex: f32, sizey: f32) -> SensorFit {
    if fit == SensorFit::Auto {
        if sizex >= sizey { SensorFit::Hor } else { SensorFit::Vert }
    } else { fit }
}
pub fn frame_size(winx: f32, winy: f32, frame_aspect: f32) -> [f32;2] {
    let frame_x = winx.min(winy/frame_aspect);
    [frame_x, frame_x*frame_aspect]
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RectF { pub xmin: f32, pub ymin: f32, pub xmax: f32, pub ymax: f32 }
impl RectF {
    pub fn size_x(&self) -> f32 { self.xmax-self.xmin }
    pub fn size_y(&self) -> f32 { self.ymax-self.ymin }
    pub fn translate(&mut self, dx: f32, dy: f32) {
        self.xmin+=dx; self.xmax+=dx; self.ymin+=dy; self.ymax+=dy; }
    pub fn mul(&mut self, s: f32) {
        self.xmin*=s; self.xmax*=s; self.ymin*=s; self.ymax*=s; }
    /// Rotate corners around pivot, return expanded bounds.
    pub fn rotate_expand(&self, pivot: [f32;2], angle: f32) -> RectF {
        let (sin,cos) = angle.sin_cos();
        let mut r = RectF { xmin:f32::INFINITY, ymin:f32::INFINITY,
                            xmax:f32::NEG_INFINITY, ymax:f32::NEG_INFINITY };
        for (x,y) in [(self.xmin,self.ymin),(self.xmin,self.ymax),
                      (self.xmax,self.ymin),(self.xmax,self.ymax)] {
            let (dx,dy) = (x-pivot[0], y-pivot[1]);
            let rx = pivot[0] + dx*cos - dy*sin;
            let ry = pivot[1] + dx*sin + dy*cos;
            r.xmin=r.xmin.min(rx); r.xmax=r.xmax.max(rx);
            r.ymin=r.ymin.min(ry); r.ymax=r.ymax.max(ry);
        }
        r
    }
}

#[derive(Clone, Debug)]
pub struct CameraParams {
    pub is_ortho: bool, pub lens: f32, pub ortho_scale: f32,
    pub shiftx: f32, pub shifty: f32,
    pub sensor_x: f32, pub sensor_y: f32, pub sensor_fit: SensorFit,
    pub clip_start: f32, pub clip_end: f32,
    pub zoom: f32, pub offsetx: f32, pub offsety: f32, pub roll: f32,
    pub is_flipped_x: bool,
    pub use_aspect_override: bool, pub aspect_override: f32,
    pub ycor: f32, pub viewdx: f32, pub viewdy: f32,
    pub viewplane: RectF, pub winmat: Mat4,
}
impl Default for CameraParams {
    /// `BKE_camera_params_init`.
    fn default() -> Self { Self {
        is_ortho:false, lens:50.0, ortho_scale:6.0, shiftx:0.0, shifty:0.0,
        sensor_x:DEFAULT_SENSOR_WIDTH, sensor_y:DEFAULT_SENSOR_HEIGHT,
        sensor_fit:SensorFit::Auto, clip_start:0.1, clip_end:100.0,
        zoom:1.0, offsetx:0.0, offsety:0.0, roll:0.0, is_flipped_x:false,
        use_aspect_override:false, aspect_override:1.0,
        ycor:1.0, viewdx:0.0, viewdy:0.0,
        viewplane: RectF{xmin:0.0,ymin:0.0,xmax:0.0,ymax:0.0},
        winmat: mat4_identity() } }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ObjectKind { Camera, Light { spotsize: f32 }, Other }

impl CameraParams {
    fn sanitize(&mut self) {
        self.lens = self.lens.max(1e-9);
        self.ortho_scale = self.ortho_scale.max(1e-9);
        self.clip_end = self.clip_end.max(self.clip_start + 1e-3);
    }
    /// `BKE_camera_params_from_object`.
    pub fn from_object(&mut self, kind: ObjectKind, cam: Option<&Camera>) {
        match kind {
            ObjectKind::Camera => {
                let cam = cam.expect("camera data");
                self.is_ortho = cam.cam_type == CameraType::Ortho;
                self.lens = cam.lens;
                self.ortho_scale = cam.ortho_scale;
                self.shiftx = cam.shiftx; self.shifty = cam.shifty;
                self.sensor_x = cam.sensor_x; self.sensor_y = cam.sensor_y;
                self.sensor_fit = cam.sensor_fit;
                self.clip_start = cam.clip_start; self.clip_end = cam.clip_end;
            }
            ObjectKind::Light { spotsize } => {
                self.lens = 16.0/(spotsize*0.5).tan();
                if self.lens == 0.0 { self.lens = 35.0; }
            }
            ObjectKind::Other => self.lens = 35.0,
        }
        self.sanitize();
    }
    /// `BKE_camera_params_from_view3d` (depsgraph-resolved inputs).
    pub fn from_view3d(&mut self, view: &View3dParams) {
        self.lens = view.lens;
        self.clip_start = view.clip_start;
        self.clip_end = view.clip_end;
        match view.persp {
            Persp::CamOb => {
                if let Some(cam) = view.camera {
                    self.from_object(ObjectKind::Camera, Some(cam));
                }
                self.use_aspect_override = true;
                self.aspect_override = (view.render_ysch as f32 * view.render_yasp)
                    / (view.render_xsch as f32 * view.render_xasp);
                self.zoom = view3d_zoom_to_fac(view.camzoom);
                self.offsetx = 2.0*view.camdx*self.zoom;
                self.offsety = 2.0*view.camdy*self.zoom;
                self.roll = view.camroll;
                self.is_flipped_x = view.flip_x;
                self.shiftx *= self.zoom;
                self.shifty *= self.zoom;
                self.zoom = CAMERA_PARAM_ZOOM_INIT_CAMOB/self.zoom;
            }
            Persp::Ortho => {
                let sensor = sensor_size(self.sensor_fit, self.sensor_x, self.sensor_y);
                self.clip_end *= 0.5;
                self.clip_start = -self.clip_end;
                self.is_ortho = true;
                self.ortho_scale = view.dist*sensor/view.lens;
                self.zoom = CAMERA_PARAM_ZOOM_INIT_PERSP;
            }
            Persp::Persp => self.zoom = CAMERA_PARAM_ZOOM_INIT_PERSP,
        }
        self.sanitize();
    }
    /// `BKE_camera_params_compute_viewplane`.
    pub fn compute_viewplane(&mut self, winx: i32, winy: i32, aspx: f32, aspy: f32) {
        self.ycor = aspy/aspx;
        let winy_cor = self.ycor*winy as f32;
        let frame_aspect = if self.use_aspect_override { self.aspect_override }
                           else { winy_cor/winx as f32 };
        let frame = frame_size(winx as f32, winy_cor, frame_aspect);
        let mut pixsize = if self.is_ortho { self.ortho_scale } else {
            sensor_size(self.sensor_fit, self.sensor_x, self.sensor_y)
                * self.clip_start/self.lens
        };
        let fit = sensor_fit(self.sensor_fit, 1.0, frame_aspect);
        let viewfac = if fit == SensorFit::Hor { frame[0] } else { frame[1] };
        pixsize /= viewfac;
        pixsize *= self.zoom;
        let mut viewplane = RectF {
            xmin:-0.5*winx as f32, ymin:-0.5*self.ycor*winy as f32,
            xmax: 0.5*winx as f32, ymax: 0.5*self.ycor*winy as f32 };
        let dxy = viewplane_offset_transform(self.roll, self.is_flipped_x,
            [self.shiftx*viewfac + winx as f32*self.offsetx,
             self.shifty*viewfac + winy as f32*self.offsety]);
        viewplane.translate(dxy[0], dxy[1]);
        viewplane.mul(pixsize);
        self.viewdx = pixsize;
        self.viewdy = self.ycor*pixsize;
        self.viewplane = viewplane;
    }
    /// `BKE_camera_params_compute_matrix`.
    pub fn compute_matrix(&mut self) {
        let vp = self.viewplane;
        self.winmat = if self.is_ortho {
            orthographic_m4(vp.xmin,vp.xmax,vp.ymin,vp.ymax,
                            self.clip_start,self.clip_end)
        } else {
            perspective_m4(vp.xmin,vp.xmax,vp.ymin,vp.ymax,
                           self.clip_start,self.clip_end)
        };
    }
}
pub fn viewplane_offset_transform(roll: f32, flipped_x: bool, offset: [f32;2])
    -> [f32;2] {
    let (sin,cos) = roll.sin_cos();
    let mut r = [offset[0]*cos - offset[1]*sin,
                 offset[0]*sin + offset[1]*cos];
    if flipped_x { r[0] = -r[0]; }
    r
}
pub fn params_crop_viewplane(viewplane: &mut RectF, winx: i32, winy: i32,
                             region: [i32;4]) {
    let pix_x = viewplane.size_x()/winx as f32;
    let pix_y = viewplane.size_y()/winy as f32;
    viewplane.xmin += pix_x*region[0] as f32;
    viewplane.ymin += pix_y*region[1] as f32;
    viewplane.xmax = viewplane.xmin + pix_x*(region[2]-region[0]) as f32;
    viewplane.ymax = viewplane.ymin + pix_y*(region[3]-region[1]) as f32;
}
pub fn perspective_m4(left: f32, right: f32, bottom: f32, top: f32,
                      near: f32, far: f32) -> Mat4 {
    let mut m = [[0.0;4];4];
    m[0][0] = 2.0*near/(right-left);
    m[1][1] = 2.0*near/(top-bottom);
    m[2][0] = (right+left)/(right-left);
    m[2][1] = (top+bottom)/(top-bottom);
    m[2][2] = -(far+near)/(far-near);
    m[2][3] = -1.0;
    m[3][2] = -2.0*far*near/(far-near);
    m
}
pub fn orthographic_m4(left: f32, right: f32, bottom: f32, top: f32,
                       near: f32, far: f32) -> Mat4 {
    let mut m = mat4_identity();
    m[0][0] = 2.0/(right-left);
    m[1][1] = 2.0/(top-bottom);
    m[2][2] = -2.0/(far-near);
    m[3][0] = -(right+left)/(right-left);
    m[3][1] = -(top+bottom)/(top-bottom);
    m[3][2] = -(far+near)/(far-near);
    m
}
/// BKE_screen_view3d_zoom_to_fac.
pub fn view3d_zoom_to_fac(camzoom: i32) -> f32 {
    (std::f32::consts::SQRT_2 + camzoom as f32/50.0).powi(2)/4.0
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Persp { Persp, Ortho, CamOb }
#[derive(Clone, Copy)]
pub struct View3dParams<'a> {
    pub lens: f32, pub clip_start: f32, pub clip_end: f32,
    pub persp: Persp, pub camera: Option<&'a Camera>,
    pub render_xsch: i32, pub render_ysch: i32,
    pub render_xasp: f32, pub render_yasp: f32,
    pub camzoom: i32, pub camdx: f32, pub camdy: f32, pub camroll: f32,
    pub flip_x: bool, pub dist: f32,
}

/// `BKE_camera_view_border`.
pub fn view_border(view: &View3dParams, winx: i32, winy: i32,
                   no_shift: bool, no_zoom: bool, no_roll: bool) -> RectF {
    let mut params = CameraParams::default();
    params.from_view3d(view);
    if no_zoom { params.zoom = 1.0; }
    if no_roll { params.roll = 0.0; params.is_flipped_x = false; }
    params.compute_viewplane(winx, winy, 1.0, 1.0);
    let rect_view = params.viewplane;

    let mut params = CameraParams::default();
    params.clip_start = view.clip_start;
    params.clip_end = view.clip_end;
    if let Some(cam) = view.camera {
        params.from_object(ObjectKind::Camera, Some(cam));
    }
    if no_shift { params.shiftx = 0.0; params.shifty = 0.0; }
    params.compute_viewplane(view.render_xsch, view.render_ysch,
                             view.render_xasp, view.render_yasp);
    let rect_camera = params.viewplane;
    RectF {
        xmin: ((rect_camera.xmin-rect_view.xmin)/rect_view.size_x())*winx as f32,
        xmax: ((rect_camera.xmax-rect_view.xmin)/rect_view.size_x())*winx as f32,
        ymin: ((rect_camera.ymin-rect_view.ymin)/rect_view.size_y())*winy as f32,
        ymax: ((rect_camera.ymax-rect_view.ymin)/rect_view.size_y())*winy as f32,
    }
}
pub fn passepartout_is_opaque(show_passepartout: bool, cam: Option<&Camera>) -> bool {
    if !show_passepartout { return false; }
    let Some(cam) = cam else { return false };
    cam.flag & CAM_SHOWPASSEPARTOUT != 0 && cam.passepartalpha == 1.0
}
/// `BKE_camera_view_render_border`; returns (border, unrolled_border).
pub fn view_render_border(view: &View3dParams, winx: i32, winy: i32,
                          render_border: Option<RectF>,
                          show_passepartout: bool)
    -> Option<(RectF, RectF)> {
    let is_camera_view = view.persp == Persp::CamOb && view.camera.is_some();
    let mut border;
    if is_camera_view {
        let use_camera_frame = passepartout_is_opaque(show_passepartout, view.camera);
        if render_border.is_none() && !use_camera_frame { return None; }
        let viewborder = view_border(view, winx, winy, false, false, true);
        border = match render_border {
            Some(rb) => RectF {
                xmin: viewborder.xmin + rb.xmin*viewborder.size_x(),
                ymin: viewborder.ymin + rb.ymin*viewborder.size_y(),
                xmax: viewborder.xmin + rb.xmax*viewborder.size_x(),
                ymax: viewborder.ymin + rb.ymax*viewborder.size_y() },
            None => viewborder,
        };
        if view.flip_x {
            std::mem::swap(&mut border.xmin, &mut border.xmax);
            border.xmin = winx as f32 - border.xmin;
            border.xmax = winx as f32 - border.xmax;
        }
    } else {
        let rb = render_border?;
        border = RectF { xmin: rb.xmin*winx as f32, ymin: rb.ymin*winy as f32,
                         xmax: rb.xmax*winx as f32, ymax: rb.ymax*winy as f32 };
    }
    let unrolled = border;
    if is_camera_view && view.camroll != 0.0 {
        let pivot = [winx as f32/2.0, winy as f32/2.0];
        let angle = if view.flip_x { -view.camroll } else { view.camroll };
        border = border.rotate_expand(pivot, angle);
    }
    Some((border, unrolled))
}

/// `BKE_camera_view_frame_ex`.
pub fn view_frame_ex(scene_res: Option<(i32,i32,f32,f32)>, cam: &Camera,
                     drawsize: f32, do_clip: bool, scale: Vec3)
    -> ([f32;2],[f32;2],f32,[Vec3;4]) {
    let asp = match scene_res {
        Some((xsch,ysch,xasp,yasp)) => {
            let aspx = xsch as f32*xasp;
            let aspy = ysch as f32*yasp;
            if sensor_fit(cam.sensor_fit, aspx, aspy) == SensorFit::Hor {
                [1.0, aspy/aspx]
            } else { [aspx/aspy, 1.0] }
        }
        None => [1.0,1.0],
    };
    let (facx, facy, shift, depth, out_drawsize);
    if cam.cam_type == CameraType::Ortho {
        facx = 0.5*cam.ortho_scale*asp[0]*scale[0];
        facy = 0.5*cam.ortho_scale*asp[1]*scale[1];
        shift = [cam.shiftx*cam.ortho_scale*scale[0],
                 cam.shifty*cam.ortho_scale*scale[1]];
        depth = -drawsize*scale[2];
        out_drawsize = 0.5*cam.ortho_scale;
    } else {
        let half_sensor = 0.5*if cam.sensor_fit == SensorFit::Vert {
            cam.sensor_y } else { cam.sensor_x };
        out_drawsize = (drawsize/2.0)/((scale[0]+scale[1]+scale[2])/3.0);
        depth = out_drawsize*cam.lens/(-half_sensor)*scale[2];
        facx = out_drawsize*asp[0]*scale[0];
        facy = out_drawsize*asp[1]*scale[1];
        shift = [cam.shiftx*out_drawsize*2.0*scale[0],
                 cam.shifty*out_drawsize*2.0*scale[1]];
    }
    let mut vecs = [
        [shift[0]+facx, shift[1]+facy, depth],
        [shift[0]+facx, shift[1]-facy, depth],
        [shift[0]-facx, shift[1]-facy, depth],
        [shift[0]-facx, shift[1]+facy, depth],
    ];
    if do_clip {
        let fac = ((cam.clip_start+0.1)/-vecs[0][2])*scale[2];
        for v in vecs.iter_mut() {
            if cam.cam_type == CameraType::Ortho { v[2] *= fac; }
            else { *v = [v[0]*fac, v[1]*fac, v[2]*fac]; }
        }
    }
    (asp, shift, out_drawsize, vecs)
}
pub fn view_frame(scene_res: Option<(i32,i32,f32,f32)>, cam: &Camera) -> [Vec3;4] {
    view_frame_ex(scene_res, cam, 1.0, false, [1.0;3]).3
}

/// Frame-fit to world coords: move camera along its local axes so all
/// points project inside the frame. Returns (offset in camera space,
/// ortho scale factor). Simplified equivalent of the plane-intersection
/// solver: binary-search distance for perspective, span for ortho.
pub fn view_frame_fit_to_coords(cam: &Camera, camera_to_world: &Mat4,
                                scene_res: (i32,i32,f32,f32),
                                coords: &[Vec3]) -> Option<(Vec3,f32)> {
    if coords.len() <= 1 { return None; }
    let world_to_cam = mat4_invert(&mat4_normalize(camera_to_world))?;
    let local: Vec<Vec3> = coords.iter()
        .map(|&c| mat4_mul_vec3(&world_to_cam, c)).collect();
    let mut params = CameraParams::default();
    params.from_object(ObjectKind::Camera, Some(cam));
    params.compute_viewplane(scene_res.0, scene_res.1, scene_res.2, scene_res.3);
    let vp = params.viewplane;
    if params.is_ortho {
        // Viewplane at ortho scale: needed scale from point span.
        let (mut minx,mut maxx,mut miny,mut maxy) =
            (f32::INFINITY,f32::NEG_INFINITY,f32::INFINITY,f32::NEG_INFINITY);
        for p in &local {
            minx=minx.min(p[0]); maxx=maxx.max(p[0]);
            miny=miny.min(p[1]); maxy=maxy.max(p[1]);
        }
        let scale_x = (maxx-minx)/vp.size_x()*cam.ortho_scale;
        let scale_y = (maxy-miny)/vp.size_y()*cam.ortho_scale;
        let centre = [(minx+maxx)/2.0,(miny+maxy)/2.0,
                      local.iter().map(|p|p[2]).fold(f32::INFINITY,f32::min)];
        return Some((centre, scale_x.max(scale_y)));
    }
    // Perspective: shift camera back (+Z local) until all points inside
    // the frustum defined by viewplane/clip_start slopes.
    let slope = |v: f32| v/params.clip_start;
    let (sx_min,sx_max,sy_min,sy_max) =
        (slope(vp.xmin),slope(vp.xmax),slope(vp.ymin),slope(vp.ymax));
    let fits = |back: f32| local.iter().all(|p| {
        let z = -(p[2]-back);
        z > 0.0 && p[0]/z >= sx_min && p[0]/z <= sx_max
            && p[1]/z >= sy_min && p[1]/z <= sy_max
    });
    let (mut lo, mut hi) = (0.0f32, 1.0f32);
    while !fits(hi) && hi < 1e7 { hi *= 2.0; }
    if !fits(hi) { return None; }
    for _ in 0..60 {
        let mid = 0.5*(lo+hi);
        if fits(mid) { hi = mid; } else { lo = mid; }
    }
    Some(([0.0,0.0,hi], 1.0))
}

// ---------- Multi-view ----------
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewsFormat { Stereo3d, Multiview }
#[derive(Clone, Copy, Debug)]
pub struct RenderViews { pub multiview: bool, pub format: ViewsFormat,
                         pub xsch: i32, pub ysch: i32,
                         pub xasp: f32, pub yasp: f32 }
pub const STEREO_LEFT_NAME: &str = "left";
pub const STEREO_RIGHT_NAME: &str = "right";
fn camera_is_left(viewname: Option<&str>) -> bool {
    match viewname { Some(n) if !n.is_empty() => n != STEREO_RIGHT_NAME,
                     _ => true }
}
fn stereo_model_matrix(cam: &Camera, object_to_world: &Mat4, is_left: bool)
    -> Mat4 {
    let s = &cam.stereo;
    if (s.pivot == StereoPivot::Left && is_left)
        || (s.pivot == StereoPivot::Right && !is_left) {
        return *object_to_world;
    }
    let size = mat4_size(object_to_world);
    let sizemat = size_to_mat4(size);
    let mut fac = if s.pivot == StereoPivot::Center { 0.5 } else { 1.0 };
    let mut fac_signed = if is_left { fac } else { -fac };
    let normalized = mat4_normalize(object_to_world);
    if s.convergence_mode == StereoConvergence::Toe {
        if s.pivot == StereoPivot::Center { fac = -fac; fac_signed = -fac_signed; }
        let angle = ((s.interocular_distance*0.5)/s.convergence_distance).atan()/fac;
        let (sin,cos) = (angle*fac_signed).sin_cos();
        let mut rot = mat4_identity();
        rot[0][0]=cos; rot[0][2]=-sin; rot[2][0]=sin; rot[2][2]=cos;
        if s.pivot == StereoPivot::Center {
            let mut toe = rot;
            toe[3][0] = s.interocular_distance*fac_signed;
            mat4_mul(&mat4_mul(&normalized,&toe),&sizemat)
        } else {
            let mut toe = mat4_identity();
            toe[3][0] = -s.interocular_distance*fac_signed;
            let m = mat4_mul(&normalized,&rot);
            let m = mat4_mul(&m,&toe);
            let m = mat4_mul(&m,&rot);
            mat4_mul(&m,&sizemat)
        }
    } else {
        let mut m = normalized;
        // translate_m4 in local space: offset along local X axis.
        for row in 0..3 {
            m[3][row] += m[0][row]*(-s.interocular_distance*fac_signed);
        }
        mat4_mul(&m,&sizemat)
    }
}
pub fn multiview_model_matrix_scaled(rd: Option<&RenderViews>, cam: &Camera,
                                     object_to_world: &Mat4,
                                     viewname: Option<&str>) -> Mat4 {
    let is_multiview = rd.map_or(false, |r| r.multiview);
    if !is_multiview { return *object_to_world; }
    if rd.unwrap().format == ViewsFormat::Multiview { return *object_to_world; }
    stereo_model_matrix(cam, object_to_world, camera_is_left(viewname))
}
pub fn multiview_model_matrix(rd: Option<&RenderViews>, cam: &Camera,
                              object_to_world: &Mat4,
                              viewname: Option<&str>) -> Mat4 {
    mat4_normalize(&multiview_model_matrix_scaled(rd,cam,object_to_world,viewname))
}
pub fn multiview_view_matrix(rd: Option<&RenderViews>, cam: &Camera,
                             object_to_world: &Mat4, is_left: bool)
    -> Option<Mat4> {
    let name = if is_left { STEREO_LEFT_NAME } else { STEREO_RIGHT_NAME };
    mat4_invert(&multiview_model_matrix(rd,cam,object_to_world,Some(name)))
}
pub fn multiview_window_matrix(rd: &RenderViews, cam: &Camera,
                               viewname: Option<&str>) -> Mat4 {
    let mut params = CameraParams::default();
    params.from_object(ObjectKind::Camera, Some(cam));
    params.shiftx = multiview_shift_x(Some(rd), cam, viewname);
    params.compute_viewplane(rd.xsch, rd.ysch, rd.xasp, rd.yasp);
    params.compute_matrix();
    params.winmat
}
pub fn multiview_spherical_stereo(rd: Option<&RenderViews>, cam: &Camera,
                                  is_camera_object: bool) -> bool {
    let Some(rd) = rd.filter(|r| r.multiview) else { return false };
    if !is_camera_object { return false; }
    rd.format == ViewsFormat::Stereo3d
        && matches!(cam.cam_type, CameraType::Pano|CameraType::Persp|CameraType::Custom)
        && cam.stereo.flag & CAM_S3D_SPHERICAL != 0
}
fn stereo_shift_x(cam: &Camera, viewname: Option<&str>) -> f32 {
    let s = &cam.stereo;
    let mut shift = cam.shiftx;
    let is_left = match viewname {
        Some(n) if !n.is_empty() => n == STEREO_LEFT_NAME, _ => true };
    if s.convergence_mode != StereoConvergence::OffAxis { return shift; }
    if (s.pivot == StereoPivot::Left && is_left)
        || (s.pivot == StereoPivot::Right && !is_left) { return shift; }
    let fac = if s.pivot == StereoPivot::Center { 0.5 } else { 1.0 };
    let fac_signed = if is_left { fac } else { -fac };
    shift += ((s.interocular_distance/cam.sensor_x)
              * (cam.lens/s.convergence_distance))*fac_signed;
    shift
}
pub fn multiview_shift_x(rd: Option<&RenderViews>, cam: &Camera,
                         viewname: Option<&str>) -> f32 {
    let Some(rd) = rd.filter(|r| r.multiview) else { return cam.shiftx };
    if rd.format == ViewsFormat::Multiview { return cam.shiftx; }
    if cam.cam_type == CameraType::Pano { return cam.shiftx; }
    stereo_shift_x(cam, viewname)
}
/// Advanced multiview: find scene camera whose name ends with the view
/// suffix swapped in. `views` = (suffix) list; returns index or None
/// (keep original camera).
pub fn multiview_render_camera(camera_name: &str, view_suffix: &str,
                               all_suffixes: &[&str],
                               scene_camera_names: &[&str]) -> Option<usize> {
    let mut best: Option<(usize,String)> = None; // (suffix len, candidate)
    for suffix in all_suffixes {
        if camera_name.len() < suffix.len() { continue; }
        if best.as_ref().map_or(false, |(l,_)| suffix.len() < *l) { continue; }
        if camera_name.ends_with(suffix) {
            let candidate = format!("{}{}",
                &camera_name[..camera_name.len()-suffix.len()], view_suffix);
            best = Some((suffix.len(), candidate));
        }
    }
    let (_, candidate) = best?;
    scene_camera_names.iter().position(|n| *n == candidate)
}

// ---------- Background images ----------
pub fn background_image_new(cam: &mut Camera) -> usize {
    let mut bg = BgImage::default();
    bg.scale = 1.0;
    bg.alpha = 0.5;
    bg.iuser_flag |= IMA_ANIM_ALWAYS;
    bg.flag |= CAM_BGIMG_FLAG_EXPANDED | CAM_BGIMG_FLAG_CAMERA_ASPECT
        | CAM_BGIMG_FLAG_OVERRIDE_LIBRARY_LOCAL;
    cam.bg_images.push(bg);
    cam.bg_images.len()-1
}
pub fn background_image_copy(src: &BgImage, no_lib_override_local: bool) -> BgImage {
    let mut dst = src.clone();
    if !no_lib_override_local {
        dst.flag |= CAM_BGIMG_FLAG_OVERRIDE_LIBRARY_LOCAL;
    }
    dst
}
pub fn background_image_remove(cam: &mut Camera, index: usize) -> bool {
    if index >= cam.bg_images.len() { return false; }
    cam.bg_images.remove(index);
    true
}
pub fn background_image_clear(cam: &mut Camera) { cam.bg_images.clear(); }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sensor_and_frame() {
        assert_eq!(sensor_fit(SensorFit::Auto, 1920.0, 1080.0), SensorFit::Hor);
        assert_eq!(sensor_fit(SensorFit::Auto, 1080.0, 1920.0), SensorFit::Vert);
        assert_eq!(sensor_size(SensorFit::Vert, 36.0, 24.0), 24.0);
        let f = frame_size(1920.0, 1080.0, 1080.0/1920.0);
        assert!((f[0]-1920.0).abs()<1e-3 && (f[1]-1080.0).abs()<1e-3);
    }
    #[test]
    fn viewplane_and_matrix() {
        let cam = Camera::add("c");
        let mut p = CameraParams::default();
        p.from_object(ObjectKind::Camera, Some(&cam));
        p.compute_viewplane(1920, 1080, 1.0, 1.0);
        // Symmetric, aspect matches resolution.
        assert!((p.viewplane.xmin + p.viewplane.xmax).abs() < 1e-6);
        let aspect = p.viewplane.size_x()/p.viewplane.size_y();
        assert!((aspect - 1920.0/1080.0).abs() < 1e-4, "{aspect}");
        p.compute_matrix();
        // Near plane centre projects to NDC z=-1.
        let v = [0.0,0.0,-p.clip_start];
        let clip = [0,1,2,3].map(|row|
            p.winmat[0][row]*v[0]+p.winmat[1][row]*v[1]
            +p.winmat[2][row]*v[2]+p.winmat[3][row]);
        assert!((clip[2]/clip[3] + 1.0).abs() < 1e-4);
    }
    #[test]
    fn ortho_viewplane() {
        let mut cam = Camera::add("c");
        cam.cam_type = CameraType::Ortho; cam.ortho_scale = 6.0;
        let mut p = CameraParams::default();
        p.from_object(ObjectKind::Camera, Some(&cam));
        p.compute_viewplane(1000, 1000, 1.0, 1.0);
        assert!((p.viewplane.size_x()-6.0).abs() < 1e-4);
    }
    #[test]
    fn view_frame_corners() {
        let cam = Camera::add("c");
        let vecs = view_frame(Some((1920,1080,1.0,1.0)), &cam);
        assert!(vecs[0][2] < 0.0);
        assert!((vecs[0][0] + vecs[2][0]).abs() < 1e-6);
        assert!(vecs[0][0] > vecs[0][1]); // wider than tall
    }
    #[test]
    fn stereo_shift_and_matrix() {
        let cam = Camera::add("c");
        let rd = RenderViews { multiview:true, format:ViewsFormat::Stereo3d,
                               xsch:1920, ysch:1080, xasp:1.0, yasp:1.0 };
        let left = multiview_shift_x(Some(&rd), &cam, Some("left"));
        let right = multiview_shift_x(Some(&rd), &cam, Some("right"));
        assert!(left > 0.0 && right < 0.0 && (left+right).abs() < 1e-6);
        let ident = mat4_identity();
        let ml = multiview_model_matrix(Some(&rd), &cam, &ident, Some("left"));
        let mr = multiview_model_matrix(Some(&rd), &cam, &ident, Some("right"));
        assert!(ml[3][0] < 0.0 && mr[3][0] > 0.0);
        assert!((ml[3][0]+mr[3][0]).abs() < 1e-6);
    }
    #[test]
    fn bg_images_and_dof() {
        let mut cam = Camera::add("c");
        let i = background_image_new(&mut cam);
        assert_eq!(cam.bg_images[i].alpha, 0.5);
        assert!(background_image_remove(&mut cam, i));
        let ident = mat4_identity();
        assert_eq!(object_dof_distance(&cam, true, &ident, None), 10.0);
        assert_eq!(object_dof_distance(&cam, false, &ident, None), 0.0);
        cam.dof.focus_object = Some(1);
        let d = object_dof_distance(&cam, true, &ident, Some([0.0,0.0,-5.0]));
        assert!((d-5.0).abs() < 1e-5);
    }
    #[test]
    fn fit_to_coords_moves_back() {
        let cam = Camera::add("c");
        let ident = mat4_identity();
        let coords = vec![[-2.0,-1.0,-5.0],[2.0,1.0,-5.0],[0.0,0.0,-5.0]];
        let (offset, _) = view_frame_fit_to_coords(
            &cam, &ident, (1920,1080,1.0,1.0), &coords).unwrap();
        assert!(offset[2] > 0.0);
    }
}
