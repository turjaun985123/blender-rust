//! Bridge between the add-on and the `_cycles` C module: session
//! lifecycle calls, command-line overrides and render-pass listing.
//! `_cycles`/bpy pointers are stand-ins (opaque handles).

pub const ORIGINAL_PATH: &str = "intern/cycles/blender/addon/engine.py";
pub const ORIGINAL_LINES: u32 = 287;
pub const STATUS: &str = "written-partial: _cycles C module and bpy pointers are stand-ins";

pub type Pointer = usize;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ArgumentDecl {
    pub name: &'static str,
    pub help: &'static str,
    pub action: &'static str,
    pub default: Option<&'static str>,
}
pub const ARGUMENT_PARSER_DESCRIPTION: &str = "Cycles Addon argument parser";
pub const ARGUMENTS: &[ArgumentDecl] = &[
    ArgumentDecl { name: "--cycles-print-stats",
        help: "Print rendering statistics to stderr",
        action: "store_true", default: None },
    ArgumentDecl { name: "--cycles-device",
        help: "Set the device to use for Cycles, overriding user preferences and the scene setting.Valid options are 'CPU', 'CUDA', 'OPTIX', 'HIP', 'ONEAPI', or 'METAL'.Additionally, you can append '+CPU' to any GPU type for hybrid rendering.",
        action: "store", default: None },
];
pub const VALID_DEVICE_OVERRIDES: &[&str] =
    &["CPU", "CUDA", "OPTIX", "HIP", "ONEAPI", "METAL"];

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CommandLine {
    pub print_stats: bool,
    pub device: Option<String>,
}

/// Parse arguments after `--`; None when there is no `--` separator.
pub fn parse_command_line(argv: &[String]) -> Option<CommandLine> {
    let sep = argv.iter().position(|a| a == "--")?;
    let mut out = CommandLine::default();
    let args = &argv[sep + 1..];
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--cycles-print-stats" => out.print_stats = true,
            "--cycles-device" => {
                if let Some(value) = args.get(i + 1) {
                    out.device = Some(value.clone()); i += 1;
                }
            }
            arg if arg.starts_with("--cycles-device=") => {
                out.device = Some(arg["--cycles-device=".len()..].to_string());
            }
            _ => {} // parse_known_args: ignore the rest
        }
        i += 1;
    }
    Some(out)
}

pub trait CyclesModule {
    fn init(&mut self, path: &str, user_path: &str, background: bool);
    fn exit(&mut self);
    fn enable_print_stats(&mut self);
    fn set_device_override(&mut self, device: &str) -> bool;
    fn create(&mut self, engine: Pointer, prefs: Pointer, data: Pointer,
              screen: Pointer, region: Pointer, v3d: Pointer,
              rv3d: Pointer, preview_osl: bool) -> Pointer;
    fn free(&mut self, session: Pointer);
    fn render(&mut self, session: Pointer, depsgraph: Pointer);
    fn render_frame_finish(&mut self, session: Pointer);
    fn draw(&mut self, session: Pointer, depsgraph: Pointer,
            screen: Pointer, space_image: Pointer);
    fn bake(&mut self, session: Pointer, depsgraph: Pointer, obj: Pointer,
            pass_type: i32, pass_filter: i32, width: i32, height: i32);
    fn debug_flags_update(&mut self, scene: Pointer);
    fn debug_flags_reset(&mut self);
    fn reset(&mut self, session: Pointer, data: Pointer, depsgraph: Pointer);
    fn sync(&mut self, session: Pointer, depsgraph: Pointer);
    fn view_draw(&mut self, session: Pointer, depsgraph: Pointer,
                 v3d: Pointer, rv3d: Pointer);
    fn view_pause(&mut self, session: Pointer, pause: bool);
    fn available_devices(&mut self) -> Vec<String>;
    fn with_osl(&self) -> bool;
    fn osl_version(&self) -> String;
    fn with_path_guiding(&self) -> bool;
    fn with_debug(&self) -> bool;
    fn system_info(&mut self) -> String;
}

/// Apply parsed command line; Err(1) models `sys.exit(1)` when the
/// device override is rejected.
pub fn apply_command_line(module: &mut dyn CyclesModule,
                          argv: &[String]) -> Result<(), i32> {
    let Some(args) = parse_command_line(argv) else { return Ok(()) };
    if args.print_stats { module.enable_print_stats(); }
    if let Some(device) = args.device {
        if !module.set_device_override(&device) { return Err(1); }
    }
    Ok(())
}

pub fn init(module: &mut dyn CyclesModule, addon_dir: &str,
            config_user_resource: &str, background: bool,
            argv: &[String]) -> Result<(), i32> {
    // user_path = dirname(abspath(user_resource('CONFIG', path='')))
    let user_path = std::path::Path::new(config_user_resource)
        .parent().map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_default();
    module.init(addon_dir, &user_path, background);
    apply_command_line(module, argv)
}

pub fn exit(module: &mut dyn CyclesModule) { module.exit(); }

/// Screen pointer comes from whichever of region/v3d/rv3d is given
/// first (region wins, then v3d, then rv3d).
#[derive(Clone, Copy, Debug, Default)]
pub struct CreatePointers {
    pub engine: Pointer,
    pub prefs: Pointer,
    pub data: Pointer,
    pub region: Option<(Pointer, Pointer)>, // (screen, region)
    pub v3d: Option<(Pointer, Pointer)>,
    pub rv3d: Option<(Pointer, Pointer)>,
}

pub fn create(module: &mut dyn CyclesModule, ptrs: CreatePointers,
              preview_osl: bool) -> Pointer {
    let mut screen = 0;
    let mut region = 0;
    let mut v3d = 0;
    let mut rv3d = 0;
    if let Some((s, r)) = ptrs.region { screen = s; region = r; }
    if let Some((s, v)) = ptrs.v3d { if screen == 0 { screen = s; } v3d = v; }
    if let Some((s, r)) = ptrs.rv3d { if screen == 0 { screen = s; } rv3d = r; }
    module.create(ptrs.engine, ptrs.prefs, ptrs.data, screen, region,
        v3d, rv3d, preview_osl)
}

/// Engine session holder mirroring the Python attribute checks:
/// some calls guard on session presence, others assume it.
#[derive(Clone, Copy, Debug, Default)]
pub struct EngineSession { pub session: Option<Pointer> }

impl EngineSession {
    pub fn free(&mut self, module: &mut dyn CyclesModule) {
        if let Some(session) = self.session.take() { module.free(session); }
    }
    pub fn render(&self, module: &mut dyn CyclesModule, depsgraph: Pointer) {
        if let Some(session) = self.session { module.render(session, depsgraph); }
    }
    pub fn render_frame_finish(&self, module: &mut dyn CyclesModule) {
        if let Some(session) = self.session {
            module.render_frame_finish(session);
        }
    }
    pub fn draw(&self, module: &mut dyn CyclesModule, depsgraph: Pointer,
                screen: Pointer, space_image: Pointer) {
        if let Some(session) = self.session {
            module.draw(session, depsgraph, screen, space_image);
        }
    }
    pub fn bake(&self, module: &mut dyn CyclesModule, depsgraph: Pointer,
                obj: Pointer, pass_type: i32, pass_filter: i32,
                width: i32, height: i32) {
        if let Some(session) = self.session {
            module.bake(session, depsgraph, obj, pass_type, pass_filter,
                width, height);
        }
    }
    pub fn reset(&self, module: &mut dyn CyclesModule, data: Pointer,
                 depsgraph: Pointer, scene: Pointer,
                 use_cycles_debug: bool, show_developer_ui: bool) {
        if use_cycles_debug && show_developer_ui {
            module.debug_flags_update(scene);
        } else {
            module.debug_flags_reset();
        }
        if let Some(session) = self.session {
            module.reset(session, data, depsgraph);
        }
    }
    pub fn sync(&self, module: &mut dyn CyclesModule, depsgraph: Pointer) {
        if let Some(session) = self.session { module.sync(session, depsgraph); }
    }
    pub fn view_draw(&self, module: &mut dyn CyclesModule,
                     depsgraph: Pointer, v3d: Pointer, rv3d: Pointer) {
        if let Some(session) = self.session {
            module.view_draw(session, depsgraph, v3d, rv3d);
        }
    }
    pub fn view_pause(&self, module: &mut dyn CyclesModule, pause: bool) {
        if let Some(session) = self.session {
            module.view_pause(session, pause);
        }
    }
}

pub fn available_devices(module: &mut dyn CyclesModule) -> Vec<String> {
    module.available_devices()
}
pub fn with_osl(module: &dyn CyclesModule) -> bool { module.with_osl() }
pub fn osl_version(module: &dyn CyclesModule) -> String { module.osl_version() }
pub fn with_path_guiding(module: &dyn CyclesModule) -> bool {
    module.with_path_guiding()
}
pub fn system_info(module: &mut dyn CyclesModule) -> String {
    module.system_info()
}

// ---- Render passes -------------------------------------------------------

#[derive(Clone, Debug, Default)]
pub struct ViewLayerPasses {
    pub use_pass_z: bool, pub use_pass_mist: bool,
    pub use_pass_position: bool, pub use_pass_normal: bool,
    pub use_pass_vector: bool, pub use_pass_uv: bool,
    pub use_pass_object_index: bool, pub use_pass_material_index: bool,
    pub use_pass_diffuse_direct: bool, pub use_pass_diffuse_indirect: bool,
    pub use_pass_diffuse_color: bool, pub use_pass_glossy_direct: bool,
    pub use_pass_glossy_indirect: bool, pub use_pass_glossy_color: bool,
    pub use_pass_transmission_direct: bool,
    pub use_pass_transmission_indirect: bool,
    pub use_pass_transmission_color: bool,
    pub use_pass_emit: bool, pub use_pass_environment: bool,
    pub use_pass_ambient_occlusion: bool,
    pub use_pass_cryptomatte_object: bool,
    pub use_pass_cryptomatte_material: bool,
    pub use_pass_cryptomatte_asset: bool,
    pub pass_cryptomatte_depth: i32,
    pub use_motion_blur: bool,
    // srl.cycles
    pub use_pass_volume_direct: bool, pub use_pass_volume_indirect: bool,
    pub use_pass_volume_scatter: bool, pub use_pass_volume_transmit: bool,
    pub use_pass_volume_majorant: bool, pub use_pass_shadow_catcher: bool,
    pub pass_debug_sample_count: bool, pub pass_render_time: bool,
    pub use_denoising: bool, pub denoising_store_passes: bool,
    pub denoising_store_motion_passes: bool,
    pub aovs: Vec<Aov>,
    pub lightgroups: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct Aov { pub name: String, pub is_valid: bool, pub is_value: bool }

#[derive(Clone, Debug, Default)]
pub struct ScenePassSettings {
    pub device_is_cpu: bool,
    pub use_denoising: bool,
    pub use_motion_blur: bool,
    pub use_guiding: bool,
    pub with_debug: bool,
}

/// (name, channel ids, channel type)
pub type RenderPass = (String, &'static str, &'static str);

pub fn list_render_passes(scene: &ScenePassSettings,
                          srl: &ViewLayerPasses) -> Vec<RenderPass> {
    let mut passes: Vec<RenderPass> = vec![("Combined".into(), "RGBA", "COLOR")];
    let mut push = |cond: bool, name: &str, channels: &'static str,
                    kind: &'static str, passes: &mut Vec<RenderPass>| {
        if cond { passes.push((name.into(), channels, kind)); }
    };
    // Data passes.
    push(srl.use_pass_z, "Depth", "Z", "VALUE", &mut passes);
    push(srl.use_pass_mist, "Mist", "Z", "VALUE", &mut passes);
    push(srl.use_pass_position, "Position", "XYZ", "VECTOR", &mut passes);
    push(srl.use_pass_normal, "Normal", "XYZ", "VECTOR", &mut passes);
    push(srl.use_pass_vector, "Vector", "XYZW", "VECTOR", &mut passes);
    push(srl.use_pass_uv, "UV", "UVA", "VECTOR", &mut passes);
    push(srl.use_pass_object_index, "Object Index", "X", "VALUE", &mut passes);
    push(srl.use_pass_material_index, "Material Index", "X", "VALUE", &mut passes);
    // Light passes.
    push(srl.use_pass_diffuse_direct, "Diffuse Direct", "RGB", "COLOR", &mut passes);
    push(srl.use_pass_diffuse_indirect, "Diffuse Indirect", "RGB", "COLOR", &mut passes);
    push(srl.use_pass_diffuse_color, "Diffuse Color", "RGB", "COLOR", &mut passes);
    push(srl.use_pass_glossy_direct, "Glossy Direct", "RGB", "COLOR", &mut passes);
    push(srl.use_pass_glossy_indirect, "Glossy Indirect", "RGB", "COLOR", &mut passes);
    push(srl.use_pass_glossy_color, "Glossy Color", "RGB", "COLOR", &mut passes);
    push(srl.use_pass_transmission_direct, "Transmission Direct", "RGB", "COLOR", &mut passes);
    push(srl.use_pass_transmission_indirect, "Transmission Indirect", "RGB", "COLOR", &mut passes);
    push(srl.use_pass_transmission_color, "Transmission Color", "RGB", "COLOR", &mut passes);
    push(srl.use_pass_volume_direct, "Volume Direct", "RGB", "COLOR", &mut passes);
    push(srl.use_pass_volume_indirect, "Volume Indirect", "RGB", "COLOR", &mut passes);
    push(srl.use_pass_volume_scatter, "Volume Scatter", "RGB", "COLOR", &mut passes);
    push(srl.use_pass_volume_transmit, "Volume Transmit", "RGB", "COLOR", &mut passes);
    push(srl.use_pass_volume_majorant, "Volume Majorant", "Z", "VALUE", &mut passes);
    push(srl.use_pass_emit, "Emission", "RGB", "COLOR", &mut passes);
    push(srl.use_pass_environment, "Environment", "RGB", "COLOR", &mut passes);
    push(srl.use_pass_ambient_occlusion, "Ambient Occlusion", "RGB", "COLOR", &mut passes);
    push(srl.use_pass_shadow_catcher, "Shadow Catcher", "RGB", "COLOR", &mut passes);
    // Debug passes.
    push(srl.pass_debug_sample_count, "Debug Sample Count", "X", "VALUE", &mut passes);
    if srl.pass_render_time && scene.device_is_cpu {
        passes.push(("Render Time".into(), "X", "VALUE"));
    }
    // Cryptomatte: lowercase rgba keeps OpenEXR DWA lossless.
    let crypto_depth = (16.min(srl.pass_cryptomatte_depth) + 1) / 2;
    for (cond, prefix) in [
        (srl.use_pass_cryptomatte_object, "CryptoObject"),
        (srl.use_pass_cryptomatte_material, "CryptoMaterial"),
        (srl.use_pass_cryptomatte_asset, "CryptoAsset"),
    ] {
        if cond {
            for i in 0..crypto_depth {
                passes.push((format!("{prefix}{i:02}"), "rgba", "COLOR"));
            }
        }
    }
    // Denoising passes.
    if scene.use_denoising && srl.use_denoising {
        passes.push(("Noisy Image".into(), "RGBA", "COLOR"));
        if srl.use_pass_shadow_catcher {
            passes.push(("Noisy Shadow Catcher".into(), "RGB", "COLOR"));
        }
    }
    if srl.denoising_store_passes {
        for (name, channels, kind) in [
            ("Denoising Albedo", "RGB", "COLOR"),
            ("Denoising Specular Albedo", "RGB", "COLOR"),
            ("Denoising Normal", "XYZ", "VECTOR"),
            ("Denoising Roughness", "X", "VALUE"),
            ("Denoising Depth", "Z", "VALUE"),
        ] { passes.push((name.into(), channels, kind)); }
        if srl.denoising_store_motion_passes
            && !(scene.use_motion_blur && srl.use_motion_blur) {
            passes.push(("Denoising Backward Motion".into(), "XYZ", "VECTOR"));
            passes.push(("Denoising Specular Motion".into(), "XYZ", "VECTOR"));
        }
    }
    // Custom AOV passes.
    for aov in &srl.aovs {
        if !aov.is_valid { continue; }
        if aov.is_value { passes.push((aov.name.clone(), "X", "VALUE")); }
        else { passes.push((aov.name.clone(), "RGBA", "COLOR")); }
    }
    for lightgroup in &srl.lightgroups {
        passes.push((format!("Combined_{lightgroup}"), "RGB", "COLOR"));
    }
    if scene.with_debug && scene.use_guiding {
        passes.push(("Guiding Color".into(), "RGB", "COLOR"));
        passes.push(("Guiding Probability".into(), "X", "VALUE"));
        passes.push(("Guiding Average Roughness".into(), "X", "VALUE"));
    }
    passes
}

/// (name, channel count, channel ids, channel type) per register call.
pub fn register_passes(scene: &ScenePassSettings, srl: &ViewLayerPasses)
    -> Vec<(String, usize, &'static str, &'static str)> {
    list_render_passes(scene, srl).into_iter()
        .map(|(name, channels, kind)| (name, channels.len(), channels, kind))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn command_line_parsing() {
        assert!(parse_command_line(&["blender".into()]).is_none());
        let argv: Vec<String> = ["blender", "--", "--cycles-print-stats",
            "--cycles-device", "OPTIX+CPU", "--unknown"]
            .iter().map(|s| s.to_string()).collect();
        let parsed = parse_command_line(&argv).unwrap();
        assert!(parsed.print_stats);
        assert_eq!(parsed.device.as_deref(), Some("OPTIX+CPU"));
    }
    #[test]
    fn pass_listing() {
        let scene = ScenePassSettings { device_is_cpu: true,
            use_denoising: true, ..Default::default() };
        let srl = ViewLayerPasses { use_pass_z: true,
            use_pass_cryptomatte_object: true, pass_cryptomatte_depth: 6,
            pass_render_time: true, use_denoising: true,
            use_pass_shadow_catcher: true,
            aovs: vec![Aov { name: "Mask".into(), is_valid: true, is_value: true },
                       Aov { name: "Bad".into(), is_valid: false, is_value: false }],
            lightgroups: vec!["Key".into()],
            ..Default::default() };
        let names: Vec<String> = list_render_passes(&scene, &srl)
            .into_iter().map(|p| p.0).collect();
        assert_eq!(names[0], "Combined");
        assert!(names.contains(&"Depth".to_string()));
        assert!(names.contains(&"CryptoObject02".to_string()));
        assert!(!names.contains(&"CryptoObject03".to_string()));
        assert!(names.contains(&"Render Time".to_string()));
        assert!(names.contains(&"Noisy Shadow Catcher".to_string()));
        assert!(names.contains(&"Mask".to_string()));
        assert!(!names.contains(&"Bad".to_string()));
        assert!(names.contains(&"Combined_Key".to_string()));
    }
}
