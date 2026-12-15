//! `GPUBatch` type: drawable geometry container and draw calls.
//!
//! Python-bridge logic modelled over stand-in records. The CPython C-API
//! runtime and live GPU backend are named omissions in `STATUS`; no
//! upstream C++ is copied.

pub const ORIGINAL_PATH: &str = "source/blender/python/gpu/gpu_py_batch.cc";
pub const ORIGINAL_LINES: u32 = 793;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/PyTypeObject creation, refcounting, argument parsing); live GPU backend calls (GPU_batch_create/draw, GPU_shader_bind)";

pub const TYPE_NAME: &str = "GPUBatch";
pub const METHODS: &[&str] = &[
    "vertbuf_add", "program_set", "draw", "draw_instanced", "draw_range",
    "_program_use_begin", "_program_use_end",
];
pub const NEW_KEYWORDS: &[&str] = &["type", "buf", "elem"];
/// Maximum vertex buffers per batch.
pub const VBO_MAX_LEN: usize = 16;
pub const PRIM_POINTS: i32 = 0;
pub const PRIM_LINES: i32 = 1;
pub const PRIM_LINE_STRIP: i32 = 3;
pub const PRIM_LINE_LOOP: i32 = 4;
pub const PRIM_TRI_FAN: i32 = 6;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct VertBuf {
    pub vertex_len: i32,
    pub stride: i32,
    pub attrs: Vec<VertAttr>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VertAttr {
    pub name: String,
    pub offset: i32,
    /// Component type name, e.g. "F32", "U8".
    pub comp_type: String,
    /// Fetch mode name, e.g. "FLOAT".
    pub fetch_mode: String,
}
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Shader {
    pub id: i32,
    pub is_builtin: bool,
    pub builtin_name: Option<String>,
    pub is_polyline: bool,
    pub is_point_shader: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Batch {
    pub prim_type: i32,
    pub verts: Vec<VertBuf>,
    pub has_elem: bool,
    pub shader: Option<Shader>,
    /// Held Python references (buffers, then at most one shader).
    pub references: Vec<String>,
}
/// `GPUBatch(type=..., buf=..., elem=None)`, keyword-only. LINE_LOOP and
/// TRI_FAN warn as deprecated. Missing `buf` is a `TypeError` naming
/// the argument and position 2.
pub fn new_batch(gpu_is_init: bool, prim_type: Option<i32>,
                 buf: Option<VertBuf>, has_elem: bool)
    -> Result<(Batch, Option<&'static str>), String>
{
    if !gpu_is_init {
        return Err("GPU functions for drawing requires the gpu module to be \
                    initialized. See gpu.init.".to_string());
    }
    let prim_type = prim_type.unwrap_or(10);
    let warning = match prim_type {
        PRIM_LINE_LOOP => Some("'LINE_LOOP' is deprecated. Please use \
            'LINE_STRIP' and close the segment."),
        PRIM_TRI_FAN => Some("'TRI_FAN' is deprecated. Please use \
            'TRI_STRIP' or 'TRIS' and try modifying your vertices or \
            indices to match the topology."),
        _ => None,
    };
    let buf = buf.ok_or_else(||
        "GPUBatch.__new__() missing required argument 'buf' (pos 2)".to_string())?;
    let mut references = vec!["buf".to_string()];
    if has_elem { references.push("elem".to_string()); }
    Ok((Batch { prim_type, verts: vec![buf], has_elem, shader: None,
                references }, warning))
}
impl Batch {
    pub fn is_program_or_error(&self) -> Result<(), &'static str> {
        if self.shader.is_none() {
            Err("batch does not have any program assigned to it")
        } else { Ok(()) }
    }
    /// Add attributes for existing vertices; vertex count must match
    /// the first buffer and the batch caps at `VBO_MAX_LEN` buffers.
    pub fn vertbuf_add(&mut self, buf: VertBuf) -> Result<(), String> {
        if self.verts[0].vertex_len != buf.vertex_len {
            return Err(format!("Expected {} length, got {}",
                               self.verts[0].vertex_len, buf.vertex_len));
        }
        if self.verts.len() >= VBO_MAX_LEN {
            return Err(format!(
                "Maximum number of vertex buffers exceeded: {VBO_MAX_LEN}"));
        }
        self.references.push("buf".to_string());
        self.verts.push(buf);
        Ok(())
    }
    /// Assign and bind even when unchanged (scripts may rely on the bind
    /// side effect); the held reference is replaced only on change.
    pub fn shader_set(&mut self, shader: Shader) {
        let changed = self.shader.as_ref().map(|s| s.id) != Some(shader.id);
        self.shader = Some(shader);
        if changed {
            self.references.retain(|r| r.as_str() != "shader");
            self.references.push("shader".to_string());
        }
    }
    /// Deprecated; warns once upstream.
    pub fn program_set(&mut self, shader: Shader) -> &'static str {
        self.shader_set(shader);
        "Calls to GPUBatch.program_set are deprecated.Please set the shader \
         via the 'program' parameter when calling \
         GPUBatch.draw/draw_instanced/draw_range."
    }
    /// POLYLINE compatibility: 4-byte aligned stride/offsets, `pos` must
    /// be F32/FLOAT fetch, `color` F32 or U8. Other shaders unchecked.
    pub fn shader_check_compatibility(&self) -> Option<&'static str> {
        let shader = self.shader.as_ref()?;
        if !shader.is_polyline { return None; }
        for vert in &self.verts {
            if vert.stride % 4 != 0 {
                return Some("For POLYLINE shaders, only 4-byte aligned \
                             formats are supported");
            }
            let mut pos_found = false;
            let mut col_found = false;
            for attr in &vert.attrs {
                if attr.offset % 4 != 0 {
                    return Some("For POLYLINE shaders, only 4-byte aligned \
                                 attributes are supported");
                }
                if !pos_found && attr.name == "pos" {
                    if attr.comp_type != "F32" {
                        return Some("For POLYLINE shaders, the 'pos' \
                                     attribute needs to be 'F32'");
                    }
                    if attr.fetch_mode != "FLOAT" {
                        return Some("For POLYLINE shaders, the 'pos' \
                                     attribute must use the 'FLOAT' fetch type");
                    }
                    pos_found = true;
                } else if !col_found && attr.name == "color" {
                    if attr.comp_type != "F32" && attr.comp_type != "U8" {
                        return Some("For POLYLINE shaders, the 'color' \
                                     attribute needs to be 'F32' or 'U8'");
                    }
                    col_found = true;
                }
                if pos_found && col_found { break; }
            }
        }
        None
    }
    pub fn point_shader_mismatch(&self) -> bool {
        self.prim_type == PRIM_POINTS
            && self.shader.as_ref().map(|s| !s.is_point_shader).unwrap_or(false)
    }
}
pub const POINT_SIZE_WARNING: &str = "Drawing points requires a shader that \
    writes `gl_PointSize`, otherwise the point size is undefined. The draw \
    call is skipped on Vulkan and Metal. Set `gl_PointSize` in the vertex \
    shader, or use a builtin point shader such as `POINT_FLAT_COLOR` or \
    `POINT_UNIFORM_COLOR`.";
/// Deprecation warning for wide/smooth lines or points drawn with the
/// legacy builtin shaders; returns the replacement shader name.
pub fn legacy_builtin_warning(prim_type: i32, builtin: &str,
                              line_width: f32, line_smooth: bool)
    -> Option<String>
{
    let is_line = matches!(prim_type, PRIM_LINES | PRIM_LINE_STRIP | PRIM_LINE_LOOP);
    if is_line && (line_width > 1.0 || line_smooth) {
        let replacement = match builtin {
            "GPU_SHADER_3D_FLAT_COLOR" => "GPU_SHADER_3D_POLYLINE_FLAT_COLOR",
            "GPU_SHADER_3D_SMOOTH_COLOR" => "GPU_SHADER_3D_POLYLINE_SMOOTH_COLOR",
            "GPU_SHADER_3D_UNIFORM_COLOR" => "GPU_SHADER_3D_POLYLINE_UNIFORM_COLOR",
            _ => return None,
        };
        return Some(format!(
            "Calling GPUBatch.draw to draw wide or smooth lines with \
             {builtin} is deprecated. Use {replacement} instead."));
    }
    if prim_type == PRIM_POINTS {
        // Note the asymmetric mapping upstream: SMOOTH -> POINT_FLAT,
        // UNIFORM -> POINT_SMOOTH.
        let replacement = match builtin {
            "GPU_SHADER_3D_FLAT_COLOR" | "GPU_SHADER_3D_SMOOTH_COLOR" =>
                "GPU_SHADER_3D_POINT_FLAT_COLOR",
            "GPU_SHADER_3D_UNIFORM_COLOR" => "GPU_SHADER_3D_POINT_SMOOTH_COLOR",
            _ => return None,
        };
        return Some(format!(
            "Calling GPUBatch.draw to draw points with {builtin} is \
             deprecated. Use {replacement} instead."));
    }
    None
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DrawOutcome { Drawn, SkippedPointShader }
/// Shared draw prelude: set shader, point-size gate (skipped off
/// OpenGL), then `draw` additionally checks POLYLINE compatibility.
pub fn draw(batch: &mut Batch, shader: Option<Shader>, backend_is_opengl: bool)
    -> Result<(DrawOutcome, Vec<String>), String>
{
    let mut warnings = Vec::new();
    match shader {
        None => {
            warnings.push("Calling GPUBatch.draw without specifying a shader \
                is deprecated. Please provide a valid GPUShader as the \
                'shader' parameter.".to_string());
            batch.is_program_or_error().map_err(str::to_string)?;
        }
        Some(s) => batch.shader_set(s),
    }
    if batch.point_shader_mismatch() {
        warnings.push(POINT_SIZE_WARNING.to_string());
        if !backend_is_opengl {
            return Ok((DrawOutcome::SkippedPointShader, warnings));
        }
    }
    if let Some(error) = batch.shader_check_compatibility() {
        return Err(error.to_string());
    }
    Ok((DrawOutcome::Drawn, warnings))
}
pub fn draw_instanced(batch: &mut Batch, program: Shader,
                      instance_start: i32, instance_count: i32,
                      backend_is_opengl: bool)
    -> (DrawOutcome, (i32, i32), Vec<String>)
{
    batch.shader_set(program);
    let mut warnings = Vec::new();
    if batch.point_shader_mismatch() {
        warnings.push(POINT_SIZE_WARNING.to_string());
        if !backend_is_opengl {
            return (DrawOutcome::SkippedPointShader,
                    (instance_start, instance_count), warnings);
        }
    }
    (DrawOutcome::Drawn, (instance_start, instance_count), warnings)
}
pub fn draw_range(batch: &mut Batch, program: Shader, elem_start: i32,
                  elem_count: i32, backend_is_opengl: bool)
    -> (DrawOutcome, (i32, i32), Vec<String>)
{
    batch.shader_set(program);
    let mut warnings = Vec::new();
    if batch.point_shader_mismatch() {
        warnings.push(POINT_SIZE_WARNING.to_string());
        if !backend_is_opengl {
            return (DrawOutcome::SkippedPointShader,
                    (elem_start, elem_count), warnings);
        }
    }
    (DrawOutcome::Drawn, (elem_start, elem_count), warnings)
}
impl Batch {
    pub fn program_use_begin(&self) -> Result<(), &'static str> {
        self.is_program_or_error()
    }
    pub fn program_use_end(&self) -> Result<(), &'static str> {
        self.is_program_or_error()
    }
    /// GC traverse/clear/is_gc over the references list.
    pub fn tp_is_gc(&self) -> bool { !self.references.is_empty() }
    pub fn tp_clear(&mut self) { self.references.clear(); }
}
#[cfg(test)]
mod tests { use super::*;
    fn vert(len: i32) -> VertBuf {
        VertBuf { vertex_len: len, stride: 16, attrs: vec![] }
    }
    #[test] fn construction() {
        let (mut batch, warn) = new_batch(true, Some(PRIM_LINE_LOOP),
                                          Some(vert(3)), true).unwrap();
        assert!(warn.is_some());
        assert_eq!(batch.references.len(), 2);
        assert!(new_batch(true, Some(2), None, false).is_err());
        assert!(batch.vertbuf_add(vert(4)).is_err());
        assert!(batch.vertbuf_add(vert(3)).is_ok());
    }
    #[test] fn draw_paths() {
        let (mut batch, _) = new_batch(true, Some(PRIM_POINTS),
                                       Some(vert(1)), false).unwrap();
        assert!(draw(&mut batch, None, false).is_err());
        let shader = Shader { id: 1, is_point_shader: false,
                              ..Default::default() };
        let (outcome, warnings) = draw(&mut batch, Some(shader), false).unwrap();
        assert_eq!(outcome, DrawOutcome::SkippedPointShader);
        assert_eq!(warnings.len(), 1);
        let (outcome, _) = draw(&mut batch, None, true).unwrap();
        assert_eq!(outcome, DrawOutcome::Drawn);
    }
    #[test] fn polyline_and_legacy() {
        let (mut batch, _) = new_batch(true, Some(1), Some(VertBuf {
            vertex_len: 2, stride: 6, attrs: vec![] }), false).unwrap();
        batch.shader_set(Shader { id: 1, is_polyline: true,
                                  ..Default::default() });
        assert!(batch.shader_check_compatibility().is_some());
        assert!(legacy_builtin_warning(1, "GPU_SHADER_3D_FLAT_COLOR",
                                       2.0, false).is_some());
        assert!(legacy_builtin_warning(1, "GPU_SHADER_3D_FLAT_COLOR",
                                       1.0, false).is_none());
        assert!(legacy_builtin_warning(0, "GPU_SHADER_3D_UNIFORM_COLOR",
                                       1.0, false).unwrap()
                .contains("POINT_SMOOTH"));
    }
}
