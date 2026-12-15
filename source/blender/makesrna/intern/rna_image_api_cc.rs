//! Image RNA API functions (save, pack, unpack, reload, scale, GPU texture), ported from
//! `source/blender/makesrna/intern/rna_image_api.cc` (upstream commit 7d892b4e).
//!
//! The registration tables below carry the struct/property/function/enum
//! definitions of the original file: identifiers, labels, descriptions,
//! SDNA backing, ranges, defaults, update callbacks and accessor names,
//! with enum values resolved against the DNA/RNA headers. Scoped enum
//! tables that share a local name upstream are suffixed (`name#2`, ...).
//! The model section implements the accessor, update and collection
//! behaviour of the runtime half over local stand-in DNA structs.
//! Write-only phase: this file is not yet module-wired or compiled.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_image_api.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: usize = 424;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: BKE image save/pack/GPU-texture/file IO is performed by the caller from returned ImageEffect values; scene/context/render-settings resolution is supplied by the caller; the unpack-method enum table is defined in rna_packedfile.cc and referenced by name only";

/// One entry of an RNA enum item table, with the numeric value resolved
/// against the DNA/RNA headers and the original symbolic expression kept.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EnumItem {
    pub value: i64,
    pub value_expr: &'static str,
    pub identifier: &'static str,
    pub icon: i64,
    pub icon_expr: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    /// Preprocessor condition guarding the item upstream, empty if none.
    pub condition: &'static str,
}

/// A named RNA enum item table defined in this file.
#[derive(Debug, Clone, Copy)]
pub struct EnumTable {
    pub name: &'static str,
    pub items: &'static [EnumItem],
}

impl EnumTable {
    pub fn by_identifier(&self, identifier: &str) -> Option<&'static EnumItem> {
        self.items.iter().find(|item| item.identifier == identifier)
    }
    pub fn by_value(&self, value: i64) -> Option<&'static EnumItem> {
        self.items.iter().find(|item| item.value == value)
    }
    /// Separator rows upstream carry an empty identifier.
    pub fn is_separator(item: &EnumItem) -> bool {
        item.identifier.is_empty()
    }
}

/// RNA struct registration data (name, base, label, SDNA backing).
#[derive(Debug, Clone, Copy)]
pub struct StructDef {
    pub name: &'static str,
    pub base: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub sdna: &'static str,
    pub flags: &'static [&'static str],
}

/// RNA property registration data. Ranges, defaults, update notifiers and
/// accessor names are kept as the exact upstream expressions so nothing is
/// silently approximated; `range_bounds` evaluates the common bound forms.
#[derive(Debug, Clone, Copy)]
pub struct PropDef {
    pub struct_name: &'static str,
    pub kind: &'static str,
    pub identifier: &'static str,
    /// Extra builder arguments after the identifier (array length, subtype).
    pub extra: &'static [&'static str],
    pub label: &'static str,
    pub description: &'static str,
    pub sdna: &'static str,
    pub range: &'static str,
    pub soft_range: &'static str,
    pub default_value: &'static str,
    pub step: &'static str,
    pub precision: &'static str,
    /// Enum item table name (local or external) for enum properties.
    pub items: &'static str,
    pub struct_type: &'static str,
    pub update: &'static str,
    pub funcs: &'static str,
    pub flags: &'static [&'static str],
}

impl PropDef {
    pub fn is_editable(&self) -> bool {
        !self.flags.iter().any(|flag| *flag == "editable(false)")
    }
    pub fn range_bounds(&self) -> Option<(f64, f64)> {
        parse_range(self.range)
    }
    pub fn soft_range_bounds(&self) -> Option<(f64, f64)> {
        parse_range(self.soft_range)
    }
    /// Clamp a numeric value into the hard range, when one is declared.
    pub fn clamp(&self, value: f64) -> f64 {
        match self.range_bounds() {
            Some((lo, hi)) => value.clamp(lo, hi),
            None => value,
        }
    }
}

/// One parameter (or return value) of an RNA function.
#[derive(Debug, Clone, Copy)]
pub struct ParamDef {
    pub kind: &'static str,
    pub identifier: &'static str,
    pub extra: &'static [&'static str],
    pub label: &'static str,
    pub description: &'static str,
    pub range: &'static str,
    pub soft_range: &'static str,
    pub default_value: &'static str,
    pub items: &'static str,
    pub struct_type: &'static str,
    pub flags: &'static [&'static str],
}

impl ParamDef {
    pub fn is_return(&self) -> bool {
        self.flags.iter().any(|flag| *flag == "function_return")
    }
    pub fn is_output(&self) -> bool {
        self.flags.iter().any(|flag| *flag == "function_output")
    }
    pub fn is_required(&self) -> bool {
        self.flags.iter().any(|flag| *flag == "required")
    }
}

/// RNA function registration data.
#[derive(Debug, Clone, Copy)]
pub struct FunctionDef {
    pub struct_name: &'static str,
    pub identifier: &'static str,
    pub impl_name: &'static str,
    pub description: &'static str,
    pub flags: &'static [&'static str],
    pub params: &'static [ParamDef],
}

impl FunctionDef {
    pub fn inputs(&self) -> Vec<&'static ParamDef> {
        self.params
            .iter()
            .filter(|param| !param.is_return() && !param.is_output())
            .collect()
    }
    pub fn return_param(&self) -> Option<&'static ParamDef> {
        self.params.iter().find(|param| param.is_return())
    }
}

/// Evaluate a `"min, max"` range expression. Handles plain numbers and the
/// bound constants used in this file; returns `None` for anything else.
pub fn parse_range(range: &str) -> Option<(f64, f64)> {
    let (lo, hi) = range.split_once(',')?;
    Some((parse_bound(lo.trim())?, parse_bound(hi.trim())?))
}

pub fn parse_bound(text: &str) -> Option<f64> {
    let (sign, rest) = match text.strip_prefix('-') {
        Some(rest) => (-1.0, rest.trim()),
        None => (1.0, text),
    };
    let magnitude = match rest {
        "FLT_MAX" => f32::MAX as f64,
        "INT_MAX" => i32::MAX as f64,
        "INT_MIN" => return Some(i32::MIN as f64),
        "FLT_EPSILON" => f32::EPSILON as f64,
        other => other.trim_end_matches(['f', 'F']).parse::<f64>().ok()?,
    };
    Some(sign * magnitude)
}

pub fn struct_def(name: &str) -> Option<&'static StructDef> {
    STRUCTS.iter().find(|def| def.name == name)
}

pub fn properties_of(struct_name: &str) -> Vec<&'static PropDef> {
    PROPERTIES
        .iter()
        .filter(|prop| prop.struct_name == struct_name)
        .collect()
}

pub fn property(struct_name: &str, identifier: &str) -> Option<&'static PropDef> {
    PROPERTIES
        .iter()
        .find(|prop| prop.struct_name == struct_name && prop.identifier == identifier)
}

pub fn enum_table(name: &str) -> Option<&'static EnumTable> {
    ENUM_TABLES.iter().find(|table| table.name == name)
}

pub fn function_def(struct_name: &str, identifier: &str) -> Option<&'static FunctionDef> {
    FUNCTIONS
        .iter()
        .find(|func| func.struct_name == struct_name && func.identifier == identifier)
}


pub static STRUCTS: &[StructDef] = &[
    StructDef { name: "ImagePackedFile", base: "", label: "", description: "", sdna: "", flags: &["api:RNA_api_image_packed_file"] },
    StructDef { name: "Image", base: "", label: "", description: "", sdna: "", flags: &["api:RNA_api_image"] },
];

pub static PROPERTIES: &[PropDef] = &[
];

pub static FUNCTIONS: &[FunctionDef] = &[
    FunctionDef { struct_name: "ImagePackedFile", identifier: "save", impl_name: "rna_ImagePackedFile_save", description: "Save the packed file to its filepath", flags: &["use_main", "use_reports"], params: &[] },
    FunctionDef { struct_name: "Image", identifier: "save_render", impl_name: "rna_Image_save_render", description: "Save image to a specific path using a scenes render settings", flags: &["use_context", "use_reports"], params: &[ParamDef { kind: "string", identifier: "filepath", extra: &["PROP_FILEPATH"], label: "", description: "Output path", range: "", soft_range: "", default_value: "", items: "", struct_type: "", flags: &["required"] }, ParamDef { kind: "pointer", identifier: "scene", extra: &[], label: "", description: "Scene to take image parameters from", range: "", soft_range: "", default_value: "", items: "", struct_type: "Scene", flags: &[] }, ParamDef { kind: "int", identifier: "quality", extra: &[], label: "Quality", description: "Quality for image formats that support lossy compression, uses default quality if not specified", range: "0, 100", soft_range: "", default_value: "", items: "", struct_type: "", flags: &[] }] },
    FunctionDef { struct_name: "Image", identifier: "save", impl_name: "rna_Image_save", description: "Save image", flags: &["use_main", "use_context", "use_reports"], params: &[ParamDef { kind: "string", identifier: "filepath", extra: &["PROP_FILEPATH"], label: "", description: "Output path, uses image data-block filepath if not specified", range: "", soft_range: "", default_value: "", items: "", struct_type: "", flags: &[] }, ParamDef { kind: "int", identifier: "quality", extra: &[], label: "Quality", description: "Quality for image formats that support lossy compression, uses default quality if not specified", range: "0, 100", soft_range: "", default_value: "", items: "", struct_type: "", flags: &[] }, ParamDef { kind: "bool", identifier: "save_copy", extra: &[], label: "Save Copy", description: "Save the image as a copy, without updating current image's filepath", range: "", soft_range: "", default_value: "", items: "", struct_type: "", flags: &[] }] },
    FunctionDef { struct_name: "Image", identifier: "pack", impl_name: "rna_Image_pack", description: "Pack an image as embedded data into the .blend file", flags: &["use_main", "use_context", "use_reports"], params: &[ParamDef { kind: "string", identifier: "data", extra: &["PROP_BYTESTRING"], label: "data", description: "Raw data (bytes, exact content of the embedded file)", range: "", soft_range: "", default_value: "", items: "", struct_type: "", flags: &[] }, ParamDef { kind: "int", identifier: "data_len", extra: &[], label: "data_len", description: "length of given data (mandatory if data is provided)", range: "0, INT_MAX", soft_range: "", default_value: "", items: "", struct_type: "", flags: &[] }] },
    FunctionDef { struct_name: "Image", identifier: "unpack", impl_name: "rna_Image_unpack", description: "Save an image packed in the .blend file to disk", flags: &["use_main", "use_reports"], params: &[ParamDef { kind: "enum", identifier: "method", extra: &[], label: "method", description: "How to unpack", range: "", soft_range: "", default_value: "PF_USE_LOCAL", items: "rna_enum_unpack_method_items", struct_type: "", flags: &[] }] },
    FunctionDef { struct_name: "Image", identifier: "reload", impl_name: "rna_Image_reload", description: "Reload the image from its source path", flags: &["use_main"], params: &[] },
    FunctionDef { struct_name: "Image", identifier: "update", impl_name: "rna_Image_update", description: "Update the display image from the floating-point buffer", flags: &["use_reports"], params: &[] },
    FunctionDef { struct_name: "Image", identifier: "scale", impl_name: "rna_Image_scale", description: "Scale the buffer of the image, in pixels", flags: &["use_reports"], params: &[ParamDef { kind: "int", identifier: "width", extra: &[], label: "", description: "Width", range: "1, INT_MAX", soft_range: "", default_value: "1", items: "", struct_type: "", flags: &["required"] }, ParamDef { kind: "int", identifier: "height", extra: &[], label: "", description: "Height", range: "1, INT_MAX", soft_range: "", default_value: "1", items: "", struct_type: "", flags: &["required"] }, ParamDef { kind: "int", identifier: "frame", extra: &[], label: "Frame", description: "Frame (for image sequences)", range: "0, INT_MAX", soft_range: "", default_value: "", items: "", struct_type: "", flags: &[] }, ParamDef { kind: "int", identifier: "tile_index", extra: &[], label: "Tile", description: "Tile index (for tiled images)", range: "0, INT_MAX", soft_range: "", default_value: "", items: "", struct_type: "", flags: &[] }] },
    FunctionDef { struct_name: "Image", identifier: "gl_touch", impl_name: "rna_Image_gl_touch", description: "Delay the image from being cleaned from the cache due inactivity", flags: &["use_reports"], params: &[ParamDef { kind: "int", identifier: "frame", extra: &[], label: "Frame", description: "Frame of image sequence or movie", range: "0, INT_MAX", soft_range: "", default_value: "", items: "", struct_type: "", flags: &[] }, ParamDef { kind: "int", identifier: "layer_index", extra: &[], label: "Layer", description: "Index of layer that should be loaded", range: "0, INT_MAX", soft_range: "", default_value: "", items: "", struct_type: "", flags: &[] }, ParamDef { kind: "int", identifier: "pass_index", extra: &[], label: "Pass", description: "Index of pass that should be loaded", range: "0, INT_MAX", soft_range: "", default_value: "", items: "", struct_type: "", flags: &[] }, ParamDef { kind: "int", identifier: "error", extra: &[], label: "Error", description: "OpenGL error value", range: "INT_MIN, INT_MAX", soft_range: "", default_value: "", items: "", struct_type: "", flags: &["function_return"] }] },
    FunctionDef { struct_name: "Image", identifier: "gl_load", impl_name: "rna_Image_gl_load", description: "Load the image into an OpenGL texture. On success, image.bindcode will contain the OpenGL texture bindcode. Colors read from the texture will be in scene linear color space and have premultiplied or straight alpha matching the image alpha mode.", flags: &["use_reports"], params: &[ParamDef { kind: "int", identifier: "frame", extra: &[], label: "Frame", description: "Frame of image sequence or movie", range: "0, INT_MAX", soft_range: "", default_value: "", items: "", struct_type: "", flags: &[] }, ParamDef { kind: "int", identifier: "layer_index", extra: &[], label: "Layer", description: "Index of layer that should be loaded", range: "0, INT_MAX", soft_range: "", default_value: "", items: "", struct_type: "", flags: &[] }, ParamDef { kind: "int", identifier: "pass_index", extra: &[], label: "Pass", description: "Index of pass that should be loaded", range: "0, INT_MAX", soft_range: "", default_value: "", items: "", struct_type: "", flags: &[] }, ParamDef { kind: "int", identifier: "error", extra: &[], label: "Error", description: "OpenGL error value", range: "INT_MIN, INT_MAX", soft_range: "", default_value: "", items: "", struct_type: "", flags: &["function_return"] }] },
    FunctionDef { struct_name: "Image", identifier: "gl_free", impl_name: "rna_Image_gl_free", description: "Free the image from OpenGL graphics memory", flags: &[], params: &[] },
    FunctionDef { struct_name: "Image", identifier: "filepath_from_user", impl_name: "rna_Image_filepath_from_user", description: "Return the absolute path to the filepath of an image frame specified by the image user", flags: &[], params: &[ParamDef { kind: "pointer", identifier: "image_user", extra: &[], label: "", description: "Image user of the image to get filepath for", range: "", soft_range: "", default_value: "", items: "", struct_type: "ImageUser", flags: &[] }, ParamDef { kind: "string", identifier: "filepath", extra: &["PROP_FILEPATH"], label: "File Path", description: "The resulting filepath from the image and its user", range: "", soft_range: "", default_value: "", items: "", struct_type: "", flags: &["buffer(FILE_MAX)", "function_output"] }] },
    FunctionDef { struct_name: "Image", identifier: "buffers_free", impl_name: "rna_Image_buffers_free", description: "Free the image buffers from memory", flags: &[], params: &[] },
];

pub static ENUM_TABLES: &[EnumTable] = &[
];


// ---------------------------------------------------------------------------
// Local stand-in model for the Image data this API file operates on, plus
// the save / pack / unpack / reload / scale / GPU-texture logic of the
// runtime half. File and GPU work becomes returned `ImageEffect` values
// describing the operation for the caller to perform; report-list errors
// become `Report` entries carrying the upstream message text.
// ---------------------------------------------------------------------------

pub const IMA_SRC_FILE: i32 = 1;
pub const IMA_SRC_SEQUENCE: i32 = 2;
pub const IMA_SRC_MOVIE: i32 = 3;
pub const IMA_SRC_GENERATED: i32 = 4;
pub const IMA_SRC_VIEWER: i32 = 5;
pub const IMA_SRC_TILED: i32 = 6;
pub const IMA_NOCOLLECT: i32 = 1 << 5;
/// Default unpack method (`PF_USE_LOCAL`).
pub const PF_USE_LOCAL: i32 = 5;
/// Returned by the GL load/touch functions on failure.
pub const GL_INVALID_OPERATION: i32 = 0x0502;
pub const GL_NO_ERROR: i32 = 0;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    pub is_error: bool,
    pub message: String,
}

impl Report {
    pub fn error(message: String) -> Self {
        Self { is_error: true, message }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImageEffect {
    Notifier(&'static str),
    WriteFile { path: String, bytes: Vec<u8> },
    SaveImage { path: String, quality: i32, save_copy: bool, from_render_settings: bool },
    Reload { path: String },
    SignalReload,
    FreeGpuTextureCaches,
    FreeBuffers { keep_render_result: bool },
    MarkFullPartialUpdate,
    ByteFromFloat,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PackedFile {
    pub filepath: String,
    pub data: Vec<u8>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ImageUser {
    pub frame: i32,
    pub layer: i32,
    pub pass: i32,
    pub tile: i32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Image {
    /// Name without the two-letter ID prefix.
    pub name: String,
    pub filepath: String,
    pub source: i32,
    pub flag: i32,
    pub editable: bool,
    pub packed_file: Option<PackedFile>,
    pub packed_files: Vec<PackedFile>,
    pub has_image_data: bool,
    pub has_float_buffer: bool,
    pub width: i32,
    pub height: i32,
    /// Tile numbers for tiled images, in collection order.
    pub tiles: Vec<i32>,
    pub is_multilayer: bool,
    pub gpu_texture_present: bool,
    pub buffers_present: bool,
    /// Quality from the scene render settings, used when none is given.
    pub render_quality: i32,
}

impl Default for Image {
    fn default() -> Self {
        Self {
            name: String::new(),
            filepath: String::new(),
            source: IMA_SRC_FILE,
            flag: 0,
            editable: true,
            packed_file: None,
            packed_files: Vec::new(),
            has_image_data: false,
            has_float_buffer: false,
            width: 0,
            height: 0,
            tiles: Vec::new(),
            is_multilayer: false,
            gpu_texture_present: false,
            buffers_present: false,
            render_quality: 90,
        }
    }
}

impl Image {
    pub fn has_packedfile(&self) -> bool {
        self.packed_file.is_some() || !self.packed_files.is_empty()
    }

    fn no_data_report(&self) -> Report {
        Report::error(format!("Image '{}' does not have any image data", self.name))
    }

    fn resolve_quality(&self, quality: i32) -> i32 {
        if quality != 0 {
            quality.clamp(0, 100)
        } else {
            self.render_quality
        }
    }

    /// `save_render`: always a copy; quality 0 keeps render-settings quality.
    pub fn save_render(
        &self,
        path: &str,
        quality: i32,
        save_succeeds: bool,
    ) -> (Vec<ImageEffect>, Vec<Report>) {
        let mut effects = Vec::new();
        let mut reports = Vec::new();
        if !self.has_image_data {
            reports.push(self.no_data_report());
        } else if save_succeeds {
            effects.push(ImageEffect::SaveImage {
                path: path.to_string(),
                quality: self.resolve_quality(quality),
                save_copy: true,
                from_render_settings: true,
            });
        } else {
            reports.push(Report::error(format!(
                "Image '{}' could not be saved to '{}'",
                self.name, path
            )));
        }
        effects.push(ImageEffect::Notifier("NC_IMAGE|NA_EDITED"));
        (effects, reports)
    }

    /// `save`: empty path keeps the image filepath; `save_copy` controls
    /// whether the image filepath is updated by the save.
    pub fn save(
        &mut self,
        path: &str,
        quality: i32,
        save_copy: bool,
        save_succeeds: bool,
    ) -> (Vec<ImageEffect>, Vec<Report>) {
        let mut effects = Vec::new();
        let mut reports = Vec::new();
        if !self.has_image_data {
            reports.push(self.no_data_report());
        } else {
            let target = if path.is_empty() { self.filepath.clone() } else { path.to_string() };
            if save_succeeds {
                effects.push(ImageEffect::SaveImage {
                    path: target.clone(),
                    quality: self.resolve_quality(quality),
                    save_copy,
                    from_render_settings: false,
                });
                if !save_copy {
                    self.filepath = target;
                }
            } else {
                reports.push(Report::error(format!(
                    "Image '{}' could not be saved to '{}'",
                    self.name, self.filepath
                )));
            }
        }
        effects.push(ImageEffect::Notifier("NC_IMAGE|NA_EDITED"));
        (effects, reports)
    }

    /// `pack`: embed raw bytes when given, otherwise pack from the filepath.
    pub fn pack(&mut self, data: Option<&[u8]>) -> Vec<ImageEffect> {
        let bytes = data.map_or_else(Vec::new, <[u8]>::to_vec);
        self.packed_file = Some(PackedFile { filepath: self.filepath.clone(), data: bytes });
        vec![ImageEffect::Notifier("NC_IMAGE|NA_EDITED")]
    }

    /// `unpack` validation, in upstream order.
    pub fn unpack(&mut self, method: i32) -> (Vec<ImageEffect>, Vec<Report>) {
        if !self.has_packedfile() {
            return (Vec::new(), vec![Report::error("Image not packed".to_string())]);
        }
        if !self.editable {
            return (Vec::new(), vec![Report::error("Image is not editable".to_string())]);
        }
        if self.source == IMA_SRC_MOVIE || self.source == IMA_SRC_SEQUENCE {
            return (
                Vec::new(),
                vec![Report::error(
                    "Unpacking movies or image sequences not supported".to_string(),
                )],
            );
        }
        let _ = method;
        let mut effects = Vec::new();
        if let Some(packed) = self.packed_file.take() {
            effects.push(ImageEffect::WriteFile { path: packed.filepath, bytes: packed.data });
        }
        for packed in self.packed_files.drain(..) {
            effects.push(ImageEffect::WriteFile { path: packed.filepath, bytes: packed.data });
        }
        (effects, Vec::new())
    }

    pub fn reload(&self) -> Vec<ImageEffect> {
        vec![
            ImageEffect::SignalReload,
            ImageEffect::Reload { path: self.filepath.clone() },
            ImageEffect::Notifier("NC_IMAGE|NA_EDITED"),
        ]
    }

    /// `update`: refresh the byte buffer from float data and mark the whole
    /// image for partial update.
    pub fn update(&self) -> (Vec<ImageEffect>, Vec<Report>) {
        if !self.has_image_data {
            return (Vec::new(), vec![self.no_data_report()]);
        }
        let mut effects = Vec::new();
        if self.has_float_buffer {
            effects.push(ImageEffect::ByteFromFloat);
        }
        effects.push(ImageEffect::MarkFullPartialUpdate);
        (effects, Vec::new())
    }

    /// `scale`: for tiled images the tile index resolves to a tile number.
    pub fn scale(
        &mut self,
        width: i32,
        height: i32,
        frame: i32,
        tile_index: i32,
        load_succeeds: bool,
    ) -> (Vec<ImageEffect>, Vec<Report>) {
        let mut user = ImageUser { frame, ..ImageUser::default() };
        if self.source == IMA_SRC_TILED {
            if let Some(tile_number) = self.tiles.get(tile_index.max(0) as usize) {
                user.tile = *tile_number;
            }
        }
        let _ = user;
        if !load_succeeds {
            return (
                Vec::new(),
                vec![Report::error(format!(
                    "Image '{}' failed to load image buffer",
                    self.name
                ))],
            );
        }
        self.width = width;
        self.height = height;
        (vec![ImageEffect::Notifier("NC_IMAGE|NA_EDITED")], Vec::new())
    }

    /// `gl_load` / `gl_touch`: acquire the GPU texture; failure reports and
    /// returns the GL error code.
    pub fn gl_load(
        &mut self,
        frame: i32,
        layer_index: i32,
        pass_index: i32,
    ) -> (i32, Vec<Report>) {
        let user = ImageUser { frame, layer: layer_index, pass: pass_index, tile: 0 };
        let _ = user;
        if !self.has_image_data {
            return (
                GL_INVALID_OPERATION,
                vec![Report::error(format!(
                    "Failed to load image texture '{}'",
                    self.name
                ))],
            );
        }
        self.gpu_texture_present = true;
        (GL_NO_ERROR, Vec::new())
    }

    pub fn gl_touch(
        &mut self,
        frame: i32,
        layer_index: i32,
        pass_index: i32,
    ) -> (i32, Vec<Report>) {
        self.gl_load(frame, layer_index, pass_index)
    }

    /// `gl_free` also makes the image collectable again.
    pub fn gl_free(&mut self) -> Vec<ImageEffect> {
        self.gpu_texture_present = false;
        self.flag &= !IMA_NOCOLLECT;
        vec![ImageEffect::FreeGpuTextureCaches]
    }

    /// Filepath for an image user: frame numbers replace a run of `#`
    /// placeholders in the filepath.
    pub fn filepath_from_user(&self, user: &ImageUser) -> String {
        let path = &self.filepath;
        if let Some(start) = path.find('#') {
            let end = path[start..].find(|c| c != '#').map_or(path.len(), |offset| start + offset);
            let width = end - start;
            return format!(
                "{}{:0width$}{}",
                &path[..start],
                user.frame,
                &path[end..],
                width = width
            );
        }
        path.clone()
    }

    pub fn buffers_free(&mut self) -> Vec<ImageEffect> {
        self.buffers_present = false;
        vec![ImageEffect::FreeBuffers { keep_render_result: true }]
    }
}

/// `ImagePackedFile.save`: write the packed bytes to its filepath.
pub fn packed_file_save(
    packed: &PackedFile,
    blendfile_path: &str,
    write_succeeds: bool,
) -> (Vec<ImageEffect>, Vec<Report>) {
    if !write_succeeds {
        return (
            Vec::new(),
            vec![Report::error(format!(
                "Could not save packed file to disk as '{}'",
                packed.filepath
            ))],
        );
    }
    let _ = blendfile_path;
    (
        vec![ImageEffect::WriteFile { path: packed.filepath.clone(), bytes: packed.data.clone() }],
        Vec::new(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn image() -> Image {
        Image {
            name: "Render Result".to_string(),
            filepath: "//render.png".to_string(),
            has_image_data: true,
            ..Image::default()
        }
    }

    #[test]
    fn registration_tables_are_populated() {
        assert_eq!(STRUCTS.len(), 2);
        assert_eq!(FUNCTIONS.len(), 13);
        let save = function_def("Image", "save").unwrap();
        assert_eq!(save.impl_name, "rna_Image_save");
        let unpack = function_def("Image", "unpack").unwrap();
        assert_eq!(unpack.params[0].items, "rna_enum_unpack_method_items");
        assert_eq!(unpack.params[0].default_value, "PF_USE_LOCAL");
    }

    #[test]
    fn save_quality_and_copy_rules() {
        let mut img = image();
        let (effects, reports) = img.save("//out.png", 250, false, true);
        assert!(reports.is_empty());
        assert!(effects.contains(&ImageEffect::SaveImage {
            path: "//out.png".to_string(),
            quality: 100,
            save_copy: false,
            from_render_settings: false,
        }));
        assert_eq!(img.filepath, "//out.png");
        let (effects, _) = img.save_render("//copy.png", 0, true);
        assert!(effects.iter().any(|effect| matches!(
            effect,
            ImageEffect::SaveImage { quality: 90, save_copy: true, .. }
        )));
        let empty = Image::default();
        let (_, reports) = empty.save_render("//x.png", 0, true);
        assert_eq!(reports.len(), 1);
    }

    #[test]
    fn pack_unpack_validation() {
        let mut img = image();
        let (_, reports) = img.unpack(PF_USE_LOCAL);
        assert_eq!(reports[0].message, "Image not packed");
        img.pack(Some(&[1, 2, 3]));
        assert!(img.has_packedfile());
        img.source = IMA_SRC_MOVIE;
        let (_, reports) = img.unpack(PF_USE_LOCAL);
        assert!(reports[0].message.contains("not supported"));
        img.source = IMA_SRC_FILE;
        let (effects, reports) = img.unpack(PF_USE_LOCAL);
        assert!(reports.is_empty());
        assert!(matches!(effects[0], ImageEffect::WriteFile { .. }));
        assert!(!img.has_packedfile());
    }

    #[test]
    fn gl_load_and_free() {
        let mut img = image();
        img.flag |= IMA_NOCOLLECT;
        assert_eq!(img.gl_load(1, 0, 0).0, GL_NO_ERROR);
        assert!(img.gpu_texture_present);
        img.gl_free();
        assert!(!img.gpu_texture_present);
        assert_eq!(img.flag & IMA_NOCOLLECT, 0);
        let mut empty = Image::default();
        assert_eq!(empty.gl_touch(1, 0, 0).0, GL_INVALID_OPERATION);
    }

    #[test]
    fn filepath_from_user_and_scale() {
        let mut img = image();
        img.filepath = "//seq/frame_####.png".to_string();
        img.source = IMA_SRC_SEQUENCE;
        let user = ImageUser { frame: 42, ..ImageUser::default() };
        assert_eq!(img.filepath_from_user(&user), "//seq/frame_0042.png");
        img.source = IMA_SRC_TILED;
        img.tiles = vec![1001, 1002];
        let (_, reports) = img.scale(512, 256, 1, 1, true);
        assert!(reports.is_empty());
        assert_eq!((img.width, img.height), (512, 256));
    }

    #[test]
    fn packed_file_save_reports_failure() {
        let packed = PackedFile { filepath: "//a.png".to_string(), data: vec![9] };
        let (effects, reports) = packed_file_save(&packed, "//scene.blend", false);
        assert!(effects.is_empty());
        assert!(reports[0].message.contains("//a.png"));
        let (effects, _) = packed_file_save(&packed, "//scene.blend", true);
        assert_eq!(effects.len(), 1);
    }
}
