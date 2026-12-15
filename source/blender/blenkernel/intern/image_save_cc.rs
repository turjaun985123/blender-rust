//! Image saving: save-option setup/update, post-save state transitions,
//! single/UDIM/multiview dispatch planning and OpenEXR pass planning.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/image_save.cc";
pub const ORIGINAL_LINES: u32 = 1284;
pub const STATUS: &str = "written-partial: file encoders (IMB write, OpenEXR writer), OCIO colour management, render-result acquisition, stamp/stereo compositing modelled as writer closures and pass plans; option sanitisation, dispatch and post-save logic implemented";

// DNA values (DNA_image_types.h, DNA_image_enums.h, DNA_scene_types.h).
pub const IMA_SRC_FILE: i16 = 1;
pub const IMA_SRC_SEQUENCE: i16 = 2;
pub const IMA_SRC_MOVIE: i16 = 3;
pub const IMA_SRC_GENERATED: i16 = 4;
pub const IMA_SRC_VIEWER: i16 = 5;
pub const IMA_SRC_TILED: i16 = 6;
pub const IMA_TYPE_IMAGE: i16 = 0;
pub const IMA_TYPE_MULTILAYER: i16 = 1;
pub const IMA_TYPE_R_RESULT: i16 = 4;
pub const IMA_TYPE_COMPOSITE: i16 = 5;
pub const IMA_GEN_TILE: i32 = 1 << 1;
pub const IMA_VIEW_AS_RENDER: i32 = 1 << 11;
pub const IMA_AUTOSAVE_TEMPPACK: i32 = 1 << 17;
pub const R_IMF_IMTYPE_PNG: i16 = 17;
pub const R_IMF_IMTYPE_OPENEXR: i16 = 23;
pub const R_IMF_IMTYPE_MULTILAYER: i16 = 28;
pub const R_IMF_IMTYPE_JPEG90: i16 = 4;
pub const R_IMF_VIEWS_INDIVIDUAL: i16 = 0;
pub const R_IMF_VIEWS_STEREO_3D: i16 = 1;
pub const R_IMF_VIEWS_MULTIVIEW: i16 = 2;
pub const R_IMF_CHAN_DEPTH_8: i16 = 1 << 1;
pub const R_IMF_CHAN_DEPTH_16: i16 = 1 << 4;
pub const R_IMF_FLAG_PREVIEW_JPG: i32 = 1 << 1;
pub const R_IMF_EXR_FLAG_MULTIPART: i32 = 1 << 0;
pub const IMA_CHAN_FLAG_BW: i32 = 1 << 0;
pub const IMA_CHAN_FLAG_BW_A: i32 = 1 << 1;
pub const IMA_CHAN_FLAG_RGB: i32 = 1 << 2;
pub const IMA_CHAN_FLAG_RGBA: i32 = 1 << 3;
pub const IB_BITMAPDIRTY: i32 = 1 << 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i16)]
pub enum ImColorMode {
    Bw = 8,
    BwA = 16,
    Rgb = 24,
    Rgba = 32,
}
impl ImColorMode {
    pub fn channels(self) -> usize {
        self as usize / 8
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ImageFormatData {
    pub imtype: i16,
    pub color_mode: ImColorMode,
    pub quality: i16,
    pub depth: i16,
    pub views_format: i16,
    pub flag: i32,
    pub exr_flag: i32,
    pub exr_codec: i32,
    pub linear_colorspace: String,
    pub stereo3d_format: i32,
}

impl Default for ImageFormatData {
    fn default() -> Self {
        Self {
            imtype: R_IMF_IMTYPE_PNG,
            color_mode: ImColorMode::Rgba,
            quality: 90,
            depth: R_IMF_CHAN_DEPTH_8,
            views_format: R_IMF_VIEWS_INDIVIDUAL,
            flag: 0,
            exr_flag: R_IMF_EXR_FLAG_MULTIPART,
            exr_codec: 0,
            linear_colorspace: String::new(),
            stereo3d_format: 0,
        }
    }
}

pub fn imtype_requires_linear_float(imtype: i16) -> bool {
    matches!(imtype, R_IMF_IMTYPE_OPENEXR | R_IMF_IMTYPE_MULTILAYER | 21 /* RADHDR */)
}
pub fn imtype_valid_channels(imtype: i16) -> i32 {
    match imtype {
        R_IMF_IMTYPE_JPEG90 => IMA_CHAN_FLAG_BW | IMA_CHAN_FLAG_RGB,
        _ => IMA_CHAN_FLAG_BW | IMA_CHAN_FLAG_BW_A | IMA_CHAN_FLAG_RGB | IMA_CHAN_FLAG_RGBA,
    }
}
pub fn imtype_extension(imtype: i16) -> &'static str {
    match imtype {
        R_IMF_IMTYPE_OPENEXR | R_IMF_IMTYPE_MULTILAYER => ".exr",
        R_IMF_IMTYPE_JPEG90 => ".jpg",
        _ => ".png",
    }
}

#[derive(Clone, Debug, Default)]
pub struct Image {
    pub name: String,
    pub source: i16,
    pub ty: i16,
    pub flag: i32,
    pub filepath: String,
    pub colorspace: String,
    pub views_format: i16,
    pub stereo3d_format: i32,
    pub is_multiview: bool,
    pub is_stereo: bool,
    pub tiles: Vec<i32>,
    pub tile_gen_flags: Vec<i32>,
    pub view_names: Vec<String>,
}

#[derive(Clone, Debug, Default)]
pub struct ImBuf {
    pub width: i32,
    pub height: i32,
    pub has_byte: bool,
    pub has_float: bool,
    pub color_mode: ImColorMode,
    pub userflags: i32,
    pub fileframe: i32,
    pub filepath: String,
    pub ftype: i32,
    pub foptions: i32,
    pub alpha_test: bool,
}
impl Default for ImColorMode {
    fn default() -> Self {
        ImColorMode::Rgba
    }
}

#[derive(Clone, Debug)]
pub struct ImageSaveOptions {
    pub filepath: String,
    pub im_format: ImageFormatData,
    pub save_as_render: bool,
    pub save_copy: bool,
    pub do_newpath: bool,
    pub relative: bool,
    pub orig_imtype: i16,
    pub orig_colorspace: String,
    pub prev_save_as_render: bool,
    pub prev_imtype: i16,
}

impl Default for ImageSaveOptions {
    fn default() -> Self {
        Self {
            filepath: String::new(),
            im_format: ImageFormatData::default(),
            save_as_render: false,
            save_copy: false,
            do_newpath: false,
            relative: false,
            orig_imtype: 0,
            orig_colorspace: String::new(),
            prev_save_as_render: false,
            prev_imtype: 0,
        }
    }
}

pub struct SaveOptionsInit<'a> {
    pub scene_format: &'a ImageFormatData,
    pub scene_quality: i16,
    pub guess_path: bool,
    pub save_as_render: bool,
    pub last_image_path: &'a str,
    pub blendfile_path: &'a str,
    pub is_data_colorspace: bool,
    pub default_byte_colorspace: &'a str,
}

fn strip_extension(path: &str) -> String {
    match path.rfind('.') {
        Some(dot) if !path[dot..].contains('/') => path[..dot].to_string(),
        _ => path.to_string(),
    }
}
fn ensure_extension(path: &mut String, imtype: i16) {
    let ext = imtype_extension(imtype);
    if !path.to_lowercase().ends_with(ext) {
        *path = format!("{}{}", strip_extension(path), ext);
    }
}
fn make_safe_filename(name: &str) -> String {
    name.chars()
        .map(|c| if c.is_alphanumeric() || matches!(c, '.' | '-' | '_') { c } else { '_' })
        .collect()
}

/// Initialise save options from the image/scene. Returns false when there
/// is no image buffer to save.
pub fn bke_image_save_options_init(
    image: &Image,
    ibuf: Option<&ImBuf>,
    init: &SaveOptionsInit,
) -> (ImageSaveOptions, bool) {
    let mut opts = ImageSaveOptions {
        save_as_render: image.source == IMA_SRC_VIEWER || init.save_as_render,
        ..ImageSaveOptions::default()
    };
    let Some(ibuf) = ibuf else {
        opts.orig_imtype = opts.im_format.imtype;
        opts.prev_imtype = opts.im_format.imtype;
        opts.prev_save_as_render = opts.save_as_render;
        return (opts, false);
    };
    let mut ima_colorspace = image.colorspace.clone();
    if opts.save_as_render {
        opts.im_format = init.scene_format.clone();
        if !image.is_multiview {
            opts.im_format.stereo3d_format = image.stereo3d_format;
            opts.im_format.views_format = image.views_format;
        }
    } else {
        opts.im_format.color_mode = ibuf.color_mode;
        if image.source == IMA_SRC_GENERATED && !init.is_data_colorspace {
            ima_colorspace = init.default_byte_colorspace.to_string();
        }
        opts.im_format.stereo3d_format = image.stereo3d_format;
        opts.im_format.views_format = image.views_format;
    }
    if !opts.save_as_render {
        opts.im_format.linear_colorspace = ima_colorspace;
    }
    opts.filepath = image.filepath.clone();
    if image.source == IMA_SRC_MOVIE {
        opts.filepath = format!("{}_{:04}", strip_extension(&opts.filepath), ibuf.fileframe);
        ensure_extension(&mut opts.filepath, opts.im_format.imtype);
    }
    // Sanitise.
    if opts.im_format.color_mode == ImColorMode::BwA
        && imtype_valid_channels(opts.im_format.imtype) & IMA_CHAN_FLAG_BW_A == 0
    {
        opts.im_format.color_mode = ImColorMode::Rgba;
    }
    if opts.im_format.quality == 0 {
        opts.im_format.quality = init.scene_quality;
    }
    if init.guess_path && opts.filepath.is_empty() {
        let is_prev_save = init.last_image_path != "//" && !init.last_image_path.is_empty();
        if opts.save_as_render {
            opts.filepath = if is_prev_save {
                init.last_image_path.to_string()
            } else {
                format!("{}/Untitled", init.blendfile_path.trim_end_matches('/'))
            };
        } else {
            let base = if is_prev_save { init.last_image_path } else { init.blendfile_path };
            let dir = match base.rfind('/') {
                Some(slash) => &base[..slash],
                None => "",
            };
            opts.filepath = format!("{dir}/{}", make_safe_filename(&image.name));
        }
        if image.source == IMA_SRC_TILED && !opts.filepath.contains("<UDIM>") {
            opts.filepath.push_str(".<UDIM>");
        }
    }
    opts.orig_imtype = opts.im_format.imtype;
    opts.orig_colorspace = opts.im_format.linear_colorspace.clone();
    opts.prev_save_as_render = opts.save_as_render;
    opts.prev_imtype = opts.im_format.imtype;
    (opts, true)
}

/// Auto-update colour space when save-as-render or file type changes.
/// `scene_colorspace` / `type_colorspace` stand in for the OCIO lookups.
pub fn bke_image_save_options_update(
    opts: &mut ImageSaveOptions,
    image: &Image,
    scene_format: &ImageFormatData,
    is_data_colorspace: bool,
    type_colorspace: &str,
) {
    if opts.save_as_render {
        if !opts.prev_save_as_render {
            if image.ty == IMA_TYPE_R_RESULT || image.ty == IMA_TYPE_COMPOSITE {
                opts.im_format = scene_format.clone();
            } else {
                opts.im_format.linear_colorspace = scene_format.linear_colorspace.clone();
            }
        }
    } else if opts.prev_save_as_render
        || imtype_requires_linear_float(opts.im_format.imtype)
            != imtype_requires_linear_float(opts.prev_imtype)
    {
        if is_data_colorspace {
            // Data spaces stay put across format changes.
        } else if imtype_requires_linear_float(opts.im_format.imtype)
            == imtype_requires_linear_float(opts.orig_imtype)
        {
            opts.im_format.linear_colorspace = opts.orig_colorspace.clone();
        } else {
            opts.im_format.linear_colorspace = type_colorspace.to_string();
        }
    }
    opts.prev_save_as_render = opts.save_as_render;
    opts.prev_imtype = opts.im_format.imtype;
}

pub fn image_save_update_filepath(
    image: &mut Image,
    filepath: &str,
    opts: &ImageSaveOptions,
    relbase: &str,
) {
    if opts.do_newpath {
        image.filepath = filepath.to_string();
        if opts.relative && !relbase.is_empty() {
            if let Some(stripped) = image.filepath.strip_prefix(relbase) {
                image.filepath = format!("//{}", stripped.trim_start_matches('/'));
            }
        }
    }
}

/// Post-save state transitions. Returns (error message, colorspace_changed).
pub fn image_save_post(
    image: &mut Image,
    ibuf: &mut ImBuf,
    ok: bool,
    opts: &ImageSaveOptions,
    save_copy: bool,
    filepath: &str,
    display_colorspace: Option<&str>,
) -> (Option<String>, bool) {
    if !ok {
        return (Some("Could not write image".to_string()), false);
    }
    if save_copy {
        return (None, false);
    }
    if opts.do_newpath {
        ibuf.filepath = filepath.to_string();
    }
    if image.source != IMA_SRC_TILED {
        image_save_update_filepath(image, filepath, opts, "");
    }
    ibuf.userflags &= !IB_BITMAPDIRTY;
    if image.ty == IMA_TYPE_R_RESULT {
        image.ty = IMA_TYPE_IMAGE;
        ibuf.has_byte = false;
        ibuf.has_float = false;
    }
    if image.source == IMA_SRC_GENERATED || image.source == IMA_SRC_VIEWER {
        image.source = IMA_SRC_FILE;
        image.ty = IMA_TYPE_IMAGE;
        if let Some(flag) = image.tile_gen_flags.first_mut() {
            *flag &= !IMA_GEN_TILE;
        }
    }
    let mut colorspace_changed = false;
    let linear_float = imtype_requires_linear_float(opts.im_format.imtype);
    if !opts.save_as_render || linear_float {
        if !opts.im_format.linear_colorspace.is_empty()
            && image.colorspace != opts.im_format.linear_colorspace
        {
            image.colorspace = opts.im_format.linear_colorspace.clone();
            colorspace_changed = true;
        }
    } else if let Some(name) = display_colorspace {
        if image.colorspace != name {
            image.colorspace = name.to_string();
        }
        image.flag &= !IMA_VIEW_AS_RENDER;
        colorspace_changed = true;
    }
    (None, colorspace_changed)
}

pub fn imbuf_save_post(ibuf: &mut ImBuf, colormanaged: Option<&ImBuf>) {
    if let Some(cm) = colormanaged {
        ibuf.ftype = cm.ftype;
        ibuf.foptions = cm.foptions;
        ibuf.color_mode = cm.color_mode;
    }
}

/// Which single-image pipeline applies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SavePipeline {
    MultiviewExr,
    Mono,
    IndividualViews,
    Stereo3d,
    Unsupported,
}

pub fn save_pipeline(
    im_format: &ImageFormatData,
    is_mono: bool,
    is_exr_render_result: bool,
) -> SavePipeline {
    if im_format.views_format == R_IMF_VIEWS_MULTIVIEW && is_exr_render_result {
        SavePipeline::MultiviewExr
    } else if is_mono {
        SavePipeline::Mono
    } else if im_format.views_format == R_IMF_VIEWS_INDIVIDUAL {
        SavePipeline::IndividualViews
    } else if im_format.views_format == R_IMF_VIEWS_STEREO_3D {
        SavePipeline::Stereo3d
    } else {
        SavePipeline::Unsupported
    }
}

/// Colour mode enforced on the buffer before writing.
pub fn enforced_color_mode(image: &Image, ibuf: &ImBuf, opts: &ImageSaveOptions) -> ImColorMode {
    if image.ty == IMA_TYPE_R_RESULT {
        match opts.im_format.color_mode {
            ImColorMode::Rgba => ImColorMode::Rgba,
            ImColorMode::Rgb => ImColorMode::Rgb,
            ImColorMode::BwA => ImColorMode::BwA,
            ImColorMode::Bw => ibuf.color_mode,
        }
    } else if opts.im_format.color_mode == ImColorMode::Rgba
        && ibuf.userflags & IB_BITMAPDIRTY != 0
    {
        if ibuf.alpha_test { ImColorMode::Rgba } else { ImColorMode::Rgb }
    } else {
        ibuf.color_mode
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UdimTileFormat {
    None,
    Udim,
    Uvtile,
}

pub fn get_tile_strformat(filepath: &str) -> (UdimTileFormat, Option<String>) {
    if let Some(pos) = filepath.find("<UDIM>") {
        let mut pattern = filepath.to_string();
        pattern.replace_range(pos..pos + 6, "%d");
        (UdimTileFormat::Udim, Some(pattern))
    } else if let Some(pos) = filepath.find("<UVTILE>") {
        let mut pattern = filepath.to_string();
        pattern.replace_range(pos..pos + 8, "u%d_v%d");
        (UdimTileFormat::Uvtile, Some(pattern))
    } else {
        (UdimTileFormat::None, None)
    }
}

pub fn filepath_from_tile_number(pattern: &str, format: UdimTileFormat, tile_number: i32) -> String {
    match format {
        UdimTileFormat::Udim => pattern.replacen("%d", &tile_number.to_string(), 1),
        UdimTileFormat::Uvtile => {
            let u = (tile_number - 1001) % 10 + 1;
            let v = (tile_number - 1001) / 10 + 1;
            pattern.replacen("u%d_v%d", &format!("u{u}_v{v}"), 1)
        }
        UdimTileFormat::None => pattern.to_string(),
    }
}

/// Save an image, dispatching per tile for UDIM. `write_single` performs
/// the actual encode for one filepath/tile and returns success.
pub fn bke_image_save<F>(
    image: &mut Image,
    opts: &ImageSaveOptions,
    mut write_single: F,
) -> Result<bool, String>
where
    F: FnMut(&str, Option<i32>) -> bool,
{
    let mut ok = false;
    if image.source != IMA_SRC_TILED {
        ok = write_single(&opts.filepath, None);
    } else {
        let (format, pattern) = get_tile_strformat(&opts.filepath);
        let Some(pattern) = pattern else {
            return Err(format!(
                "When saving a tiled image, the path '{}' must contain a valid UDIM marker",
                opts.filepath
            ));
        };
        for &tile in &image.tiles.clone() {
            let filepath = filepath_from_tile_number(&pattern, format, tile);
            ok = write_single(&filepath, Some(tile));
            if !ok {
                break;
            }
        }
        if ok {
            for flag in &mut image.tile_gen_flags {
                *flag &= !IMA_GEN_TILE;
            }
            image_save_update_filepath(image, &opts.filepath, opts, "");
        }
    }
    if ok {
        image.flag &= !IMA_AUTOSAVE_TEMPPACK;
    }
    Ok(ok)
}

// --- EXR planning ----------------------------------------------------------

pub fn luminance(rgb: &[f32]) -> f32 {
    // Rec.709 luma coefficients used by colour management.
    0.2126 * rgb[0] + 0.7152 * rgb[1] + 0.0722 * rgb[2]
}

pub fn image_exr_from_rgb_to_bw(input: &[f32], width: usize, height: usize, channels: usize) -> Vec<f32> {
    (0..width * height).map(|i| luminance(&input[i * channels..])).collect()
}

pub fn image_exr_opaque_alpha_buffer(width: usize, height: usize) -> Vec<f32> {
    vec![1.0; width * height]
}

#[derive(Clone, Debug, PartialEq)]
pub struct ExrPassPlan {
    pub layer_pass_name: String,
    pub channel_names: String,
    pub view_name: String,
    pub colorspace: String,
    pub channels_in_buffer: usize,
    pub half_float: bool,
    /// Converted buffer when a conversion (BW / opaque alpha) is needed.
    pub converted: Option<Vec<f32>>,
}

#[derive(Clone, Debug, Default)]
pub struct RenderPassInfo {
    pub name: String,
    pub view: String,
    pub chan_id: String,
    pub channels: usize,
    pub is_color: bool,
    pub has_float: bool,
}

#[derive(Clone, Debug, Default)]
pub struct RenderLayerInfo {
    pub name: String,
    pub passes: Vec<RenderPassInfo>,
}

#[derive(Clone, Debug, Default)]
pub struct RenderResultInfo {
    pub width: usize,
    pub height: usize,
    pub have_combined: bool,
    pub view_names: Vec<String>,
    pub layers: Vec<RenderLayerInfo>,
}

/// Plan the passes an EXR write would emit (compositing result first when
/// present, then render layers), applying the single/multilayer rules.
pub fn plan_exr_passes(
    rr: &RenderResultInfo,
    im_format: Option<&ImageFormatData>,
    view: Option<&str>,
    layer: i32,
    combined_channels: usize,
) -> Vec<ExrPassPlan> {
    let multi_layer = !matches!(im_format.map(|f| f.imtype), Some(R_IMF_IMTYPE_OPENEXR));
    let layer = if !multi_layer && layer == -1 { 0 } else { layer };
    let half_float = im_format.is_some_and(|f| f.depth == R_IMF_CHAN_DEPTH_16);
    let mut plans = Vec::new();

    if rr.have_combined && (multi_layer || layer == 0) {
        for view_name in &rr.view_names {
            if view.is_some_and(|v| v != view_name) {
                continue;
            }
            let out_view = if view.is_some() { String::new() } else { view_name.clone() };
            if multi_layer {
                plans.push(ExrPassPlan {
                    layer_pass_name: "Composite.Combined".into(),
                    channel_names: "RGBA".into(),
                    view_name: out_view,
                    colorspace: "scene_linear".into(),
                    channels_in_buffer: combined_channels,
                    half_float,
                    converted: None,
                });
            } else {
                let color_mode = im_format.map_or(ImColorMode::Rgba, |f| f.color_mode);
                if color_mode == ImColorMode::Bw {
                    plans.push(ExrPassPlan {
                        layer_pass_name: String::new(),
                        channel_names: "V".into(),
                        view_name: out_view,
                        colorspace: "scene_linear".into(),
                        channels_in_buffer: 1,
                        half_float,
                        converted: None,
                    });
                } else {
                    plans.push(ExrPassPlan {
                        layer_pass_name: String::new(),
                        channel_names: if color_mode == ImColorMode::Rgba { "RGBA" } else { "RGB" }.into(),
                        view_name: out_view,
                        colorspace: "scene_linear".into(),
                        channels_in_buffer: combined_channels,
                        half_float,
                        converted: None,
                    });
                }
            }
        }
    }

    let has_multiple_layers = rr.layers.len() > 1;
    let mut nr = if rr.have_combined { 1 } else { 0 };
    for rl in &rr.layers {
        if !multi_layer && nr != layer {
            nr += 1;
            continue;
        }
        nr += 1;
        for pass in &rl.passes {
            if !multi_layer && pass.name != "Combined" && !pass.name.is_empty() {
                continue;
            }
            if view.is_some_and(|v| v != pass.view) {
                continue;
            }
            let out_view = if view.is_some() { String::new() } else { pass.view.clone() };
            let pass_half = half_float && pass.is_color;
            let colorspace = if pass.is_color { "scene_linear" } else { "data" }.to_string();
            if multi_layer {
                let name = if has_multiple_layers || !rl.name.is_empty() {
                    format!("{}.{}", rl.name, pass.name)
                } else {
                    pass.name.clone()
                };
                plans.push(ExrPassPlan {
                    layer_pass_name: name,
                    channel_names: pass.chan_id.chars().take(pass.channels).collect(),
                    view_name: out_view,
                    colorspace,
                    channels_in_buffer: pass.channels,
                    half_float: pass_half,
                    converted: None,
                });
                continue;
            }
            let required = im_format.map_or(4, |f| f.color_mode.channels());
            if required == pass.channels || (required != 1 && pass.channels != 1) {
                plans.push(ExrPassPlan {
                    layer_pass_name: String::new(),
                    channel_names: pass.chan_id.chars().take(required.min(pass.channels)).collect(),
                    view_name: out_view.clone(),
                    colorspace: colorspace.clone(),
                    channels_in_buffer: pass.channels,
                    half_float: pass_half,
                    converted: None,
                });
            } else if required == 1 {
                plans.push(ExrPassPlan {
                    layer_pass_name: String::new(),
                    channel_names: "V".into(),
                    view_name: out_view.clone(),
                    colorspace: colorspace.clone(),
                    channels_in_buffer: 1,
                    half_float: pass_half,
                    converted: None,
                });
            } else if pass.channels == 1 {
                for channel in ["R", "G", "B"] {
                    plans.push(ExrPassPlan {
                        layer_pass_name: String::new(),
                        channel_names: channel.into(),
                        view_name: out_view.clone(),
                        colorspace: colorspace.clone(),
                        channels_in_buffer: 1,
                        half_float: pass_half,
                        converted: None,
                    });
                }
            }
            if required == 4 && pass.channels < 4 {
                plans.push(ExrPassPlan {
                    layer_pass_name: String::new(),
                    channel_names: "A".into(),
                    view_name: out_view,
                    colorspace,
                    channels_in_buffer: 1,
                    half_float: pass_half,
                    converted: Some(image_exr_opaque_alpha_buffer(rr.width, rr.height)),
                });
            }
        }
    }
    plans
}

pub fn image_render_print_save_message(filepath: &str, ok: bool, err: &str) -> String {
    if ok {
        format!("Saved: '{filepath}'")
    } else {
        format!("Render error ({err}) cannot save: '{filepath}'")
    }
}

/// Render-output dispatch plan: filepaths to write and whether EXR.
pub fn plan_render_write(
    rr: &RenderResultInfo,
    format: &ImageFormatData,
    filepath_basis: &str,
    has_float_pixels: bool,
) -> Vec<(String, bool)> {
    let is_mono = rr.view_names.len() <= 1;
    let is_exr = matches!(format.imtype, R_IMF_IMTYPE_OPENEXR | R_IMF_IMTYPE_MULTILAYER)
        && has_float_pixels;
    if format.views_format == R_IMF_VIEWS_MULTIVIEW && is_exr {
        return vec![(filepath_basis.to_string(), true)];
    }
    if is_mono || format.views_format == R_IMF_VIEWS_INDIVIDUAL {
        return rr
            .view_names
            .iter()
            .map(|view| {
                let path = if is_mono {
                    filepath_basis.to_string()
                } else {
                    multiview_filepath(filepath_basis, view)
                };
                (path, is_exr)
            })
            .collect();
    }
    // Stereo 3D: single combined file (multilayer unsupported upstream).
    if format.imtype == R_IMF_IMTYPE_MULTILAYER {
        return Vec::new();
    }
    vec![(filepath_basis.to_string(), is_exr)]
}

pub fn multiview_filepath(filepath: &str, view: &str) -> String {
    let (stem, ext) = match filepath.rfind('.') {
        Some(dot) => (&filepath[..dot], &filepath[dot..]),
        None => (filepath, ""),
    };
    format!("{stem}_{view}{ext}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn init<'a>(scene: &'a ImageFormatData) -> SaveOptionsInit<'a> {
        SaveOptionsInit {
            scene_format: scene,
            scene_quality: 80,
            guess_path: true,
            save_as_render: false,
            last_image_path: "//",
            blendfile_path: "/tmp/scene.blend",
            is_data_colorspace: false,
            default_byte_colorspace: "sRGB",
        }
    }

    #[test]
    fn options_init_guess_path_and_movie() {
        let scene = ImageFormatData::default();
        let image = Image { name: "My Image".into(), source: IMA_SRC_GENERATED, ..Image::default() };
        let ibuf = ImBuf { has_byte: true, ..ImBuf::default() };
        let (opts, ok) = bke_image_save_options_init(&image, Some(&ibuf), &init(&scene));
        assert!(ok);
        assert_eq!(opts.filepath, "/tmp/My_Image");
        assert_eq!(opts.im_format.linear_colorspace, "sRGB");

        let movie = Image { source: IMA_SRC_MOVIE, filepath: "/tmp/clip.mp4".into(), ..Image::default() };
        let ibuf = ImBuf { has_byte: true, fileframe: 42, ..ImBuf::default() };
        let (opts, _) = bke_image_save_options_init(&movie, Some(&ibuf), &init(&scene));
        assert_eq!(opts.filepath, "/tmp/clip_0042.png");

        let (_, ok) = bke_image_save_options_init(&image, None, &init(&scene));
        assert!(!ok);
    }

    #[test]
    fn options_update_colorspace_rules() {
        let scene = ImageFormatData { linear_colorspace: "Linear Rec.709".into(), ..Default::default() };
        let image = Image::default();
        let mut opts = ImageSaveOptions {
            orig_imtype: R_IMF_IMTYPE_PNG,
            orig_colorspace: "sRGB".into(),
            prev_imtype: R_IMF_IMTYPE_PNG,
            ..ImageSaveOptions::default()
        };
        opts.im_format.imtype = R_IMF_IMTYPE_OPENEXR;
        bke_image_save_options_update(&mut opts, &image, &scene, false, "Linear Rec.709");
        assert_eq!(opts.im_format.linear_colorspace, "Linear Rec.709");
        opts.im_format.imtype = R_IMF_IMTYPE_PNG;
        bke_image_save_options_update(&mut opts, &image, &scene, false, "Linear Rec.709");
        assert_eq!(opts.im_format.linear_colorspace, "sRGB");
    }

    #[test]
    fn save_post_transitions() {
        let mut image = Image {
            source: IMA_SRC_GENERATED,
            ty: IMA_TYPE_IMAGE,
            colorspace: "sRGB".into(),
            tile_gen_flags: vec![IMA_GEN_TILE],
            ..Image::default()
        };
        let mut ibuf = ImBuf { userflags: IB_BITMAPDIRTY, ..ImBuf::default() };
        let opts = ImageSaveOptions { do_newpath: true, ..ImageSaveOptions::default() };
        let (err, changed) = image_save_post(&mut image, &mut ibuf, true, &opts, false, "/tmp/a.png", None);
        assert!(err.is_none() && !changed);
        assert_eq!(image.source, IMA_SRC_FILE);
        assert_eq!(image.filepath, "/tmp/a.png");
        assert_eq!(image.tile_gen_flags[0] & IMA_GEN_TILE, 0);
        assert_eq!(ibuf.userflags & IB_BITMAPDIRTY, 0);
        let (err, _) = image_save_post(&mut image, &mut ibuf, false, &opts, false, "/tmp/a.png", None);
        assert!(err.is_some());
    }

    #[test]
    fn udim_save_dispatch() {
        let mut image = Image {
            source: IMA_SRC_TILED,
            tiles: vec![1001, 1002],
            tile_gen_flags: vec![IMA_GEN_TILE, IMA_GEN_TILE],
            flag: IMA_AUTOSAVE_TEMPPACK,
            ..Image::default()
        };
        let opts = ImageSaveOptions { filepath: "/tmp/tex.<UDIM>.png".into(), ..Default::default() };
        let mut written = Vec::new();
        let ok = bke_image_save(&mut image, &opts, |path, tile| {
            written.push((path.to_string(), tile));
            true
        })
        .unwrap();
        assert!(ok);
        assert_eq!(written[0].0, "/tmp/tex.1001.png");
        assert_eq!(written[1].0, "/tmp/tex.1002.png");
        assert_eq!(image.flag & IMA_AUTOSAVE_TEMPPACK, 0);
        let bad = ImageSaveOptions { filepath: "/tmp/tex.png".into(), ..Default::default() };
        assert!(bke_image_save(&mut image, &bad, |_, _| true).is_err());
        assert_eq!(filepath_from_tile_number("t.u%d_v%d.png", UdimTileFormat::Uvtile, 1028), "t.u8_v3.png");
    }

    #[test]
    fn exr_plan_multilayer_and_single() {
        let rr = RenderResultInfo {
            width: 2,
            height: 2,
            have_combined: true,
            view_names: vec!["".into()],
            layers: vec![RenderLayerInfo {
                name: "ViewLayer".into(),
                passes: vec![
                    RenderPassInfo { name: "Combined".into(), chan_id: "RGBA".into(), channels: 4, is_color: true, has_float: true, ..Default::default() },
                    RenderPassInfo { name: "Depth".into(), chan_id: "Z".into(), channels: 1, is_color: false, has_float: true, ..Default::default() },
                ],
            }],
        };
        let multi = ImageFormatData { imtype: R_IMF_IMTYPE_MULTILAYER, ..Default::default() };
        let plans = plan_exr_passes(&rr, Some(&multi), None, -1, 4);
        let names: Vec<_> = plans.iter().map(|p| p.layer_pass_name.as_str()).collect();
        assert_eq!(names, ["Composite.Combined", "ViewLayer.Combined", "ViewLayer.Depth"]);
        let single = ImageFormatData { imtype: R_IMF_IMTYPE_OPENEXR, color_mode: ImColorMode::Rgb, ..Default::default() };
        let plans = plan_exr_passes(&rr, Some(&single), None, -1, 4);
        assert_eq!(plans[0].channel_names, "RGB");
        assert_eq!(image_exr_from_rgb_to_bw(&[1.0, 0.0, 0.0, 1.0], 1, 1, 4)[0], 0.2126);
        assert_eq!(image_exr_opaque_alpha_buffer(2, 1), vec![1.0, 1.0]);
    }

    #[test]
    fn render_write_plan() {
        let rr = RenderResultInfo { view_names: vec!["left".into(), "right".into()], ..Default::default() };
        let format = ImageFormatData { views_format: R_IMF_VIEWS_INDIVIDUAL, ..Default::default() };
        let plan = plan_render_write(&rr, &format, "/tmp/out.png", false);
        assert_eq!(plan[0].0, "/tmp/out_left.png");
        assert_eq!(plan[1].0, "/tmp/out_right.png");
        assert_eq!(
            save_pipeline(&format, false, false),
            SavePipeline::IndividualViews
        );
    }
}
