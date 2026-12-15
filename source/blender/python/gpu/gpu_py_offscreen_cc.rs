//! `GPUOffScreen` type.
//!
//! Python-bridge logic modelled over stand-in records. The CPython C-API
//! runtime and any live backend are named omissions in `STATUS`; no
//! upstream C++ is copied, only the public API shape and verified
//! constants are reproduced.

pub const ORIGINAL_PATH: &str = "source/blender/python/gpu/gpu_py_offscreen.cc";
pub const ORIGINAL_LINES: u32 = 696;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/PyTypeObject creation, refcounting, argument parsing); live GPU backend calls (GPU_offscreen, viewport draw_view3d rendering)";

pub const TYPE_NAME: &str = "GPUOffScreen";
pub const CONTEXT_TYPE_NAME: &str = "OffScreenStackContext";
pub const METHODS: &[&str] = &["bind", "unbind", "draw_view3d", "free"];
pub const GETSET: &[&str] = &["width", "height", "texture_color"];
/// Default `format` keyword of `GPUOffScreen(width, height, *, format=...)`.
pub const DEFAULT_FORMAT: &str = "RGBA8";
pub const KEYWORDS: &[&str] = &["width", "height", "format"];
pub const DRAW_VIEW3D_KEYWORDS: &[&str] = &[
    "scene", "view_layer", "view3d", "region", "view_matrix",
    "projection_matrix", "do_color_management", "draw_background",
];

#[derive(Debug, Clone, PartialEq)]
pub enum OffScreenError { Freed, NoContext, CreateFailed(String), AlreadyInUse }
impl OffScreenError {
    pub fn message(&self) -> String {
        match self {
            Self::Freed => "GPU offscreen was freed, no further access is valid".into(),
            Self::NoContext => "gpu.offscreen.new(...) failed with 'No active GPU context found'".into(),
            Self::CreateFailed(e) => format!("gpu.offscreen.new(...) failed with '{e}'"),
            Self::AlreadyInUse => "Already in use".into(),
        }
    }
}

/// Stand-in offscreen target. `bound` models bind/unbind pairing;
/// `restore` on the stack context returns to the previous target.
#[derive(Debug, Clone, PartialEq)]
pub struct GpuOffScreen {
    pub width: i32,
    pub height: i32,
    pub format: String,
    pub bound: bool,
    freed: bool,
}
impl GpuOffScreen {
    pub fn new(width: i32, height: i32, format: Option<&str>, has_context: bool)
        -> Result<Self, OffScreenError>
    {
        if !has_context { return Err(OffScreenError::NoContext); }
        if width <= 0 || height <= 0 {
            return Err(OffScreenError::CreateFailed("unknown error".into()));
        }
        Ok(Self {
            width, height,
            format: format.unwrap_or(DEFAULT_FORMAT).to_string(),
            bound: false, freed: false,
        })
    }
    fn valid(&self) -> Result<(), OffScreenError> {
        if self.freed { Err(OffScreenError::Freed) } else { Ok(()) }
    }
    pub fn width(&self) -> Result<i32, OffScreenError> { self.valid()?; Ok(self.width) }
    pub fn height(&self) -> Result<i32, OffScreenError> { self.valid()?; Ok(self.height) }
    /// `texture_color`: descriptor of the attached color texture.
    pub fn texture_color(&self) -> Result<TextureColorDesc, OffScreenError> {
        self.valid()?;
        Ok(TextureColorDesc { width: self.width, height: self.height,
                              format: self.format.clone(), shared_reference: true })
    }
    pub fn bind(&mut self) -> Result<(), OffScreenError> {
        self.valid()?; self.bound = true; Ok(())
    }
    /// `unbind(restore=True)` by default.
    pub fn unbind(&mut self, restore: bool) -> Result<bool, OffScreenError> {
        self.valid()?; self.bound = false; Ok(restore)
    }
    /// `with offscreen.bind():` stack context; re-entering is an error.
    pub fn bind_context(&mut self) -> Result<OffScreenStackContext, OffScreenError> {
        self.bind()?;
        Ok(OffScreenStackContext { entered: true, restore: true })
    }
    pub fn exit_context(&mut self, ctx: &mut OffScreenStackContext)
        -> Result<(), OffScreenError>
    {
        if !ctx.entered { return Err(OffScreenError::AlreadyInUse); }
        ctx.entered = false;
        self.unbind(ctx.restore).map(|_| ())
    }
    /// Argument record for `draw_view3d(...)`; defaults verified upstream:
    /// `do_color_management=False`, `draw_background=True`.
    pub fn draw_view3d(&self, args: &DrawView3dArgs) -> Result<(), OffScreenError> {
        self.valid()?;
        if args.scene.is_empty() || args.region.is_empty() {
            return Err(OffScreenError::CreateFailed("missing scene/region".into()));
        }
        Ok(())
    }
    pub fn free(&mut self) -> Result<(), OffScreenError> {
        self.valid()?; self.freed = true; self.bound = false; Ok(())
    }
    pub fn is_freed(&self) -> bool { self.freed }
}
#[derive(Debug, Clone, PartialEq)]
pub struct TextureColorDesc {
    pub width: i32, pub height: i32, pub format: String, pub shared_reference: bool,
}
#[derive(Debug, Clone, PartialEq)]
pub struct OffScreenStackContext { pub entered: bool, pub restore: bool }
#[derive(Debug, Clone, PartialEq)]
pub struct DrawView3dArgs {
    pub scene: String, pub view_layer: String, pub view3d: String,
    pub region: String, pub view_matrix: [[f32; 4]; 4],
    pub projection_matrix: [[f32; 4]; 4],
    pub do_color_management: bool, pub draw_background: bool,
}
impl Default for DrawView3dArgs {
    fn default() -> Self {
        let id = [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]];
        Self { scene: String::new(), view_layer: String::new(), view3d: String::new(),
               region: String::new(), view_matrix: id, projection_matrix: id,
               do_color_management: false, draw_background: true }
    }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn lifecycle() {
        assert!(GpuOffScreen::new(64, 64, None, false).is_err());
        let mut o = GpuOffScreen::new(64, 32, None, true).unwrap();
        assert_eq!(o.format, "RGBA8");
        let mut ctx = o.bind_context().unwrap();
        assert!(o.bound);
        o.exit_context(&mut ctx).unwrap();
        assert!(!o.bound);
        o.free().unwrap();
        assert_eq!(o.width(), Err(OffScreenError::Freed));
    }
    #[test] fn draw_defaults() {
        let a = DrawView3dArgs::default();
        assert!(!a.do_color_management && a.draw_background);
    }
}
