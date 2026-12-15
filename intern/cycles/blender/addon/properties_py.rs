//! Cycles add-on RNA property definitions (`properties.py`).
//! Every enum table, property declaration and host-type attachment from
//! the original is extracted below as data. bpy/RNA registration itself
//! and `_cycles` device enumeration are stand-ins; the preference/device
//! decision logic runs over those stand-ins.

pub const ORIGINAL_PATH: &str = "intern/cycles/blender/addon/properties.py";
pub const ORIGINAL_LINES: u32 = 2219;
pub const STATUS: &str = "written-partial: bpy/RNA registration and _cycles device enumeration are stand-ins; preferences UI drawing modelled as data";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnumItem {
    pub identifier: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub number: Option<i32>,
}

const fn item(identifier: &'static str, label: &'static str, description: &'static str, number: i32) -> EnumItem {
    EnumItem { identifier, label, description, number: Some(number) }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PropertyKind { Bool, Int, Float, String, Enum, Pointer, Collection }

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DefaultValue {
    None,
    Bool(bool),
    Int(i64),
    Float(f64),
    Str(&'static str),
    /// Default computed at registration (e.g. platform-dependent device).
    Expr(&'static str),
}

#[derive(Clone, Copy, Debug)]
pub struct PropertySpec {
    pub owner: &'static str,
    pub attr: &'static str,
    pub kind: PropertyKind,
    pub name: &'static str,
    pub description: &'static str,
    pub default: DefaultValue,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub soft_min: Option<f64>,
    pub soft_max: Option<f64>,
    pub subtype: Option<&'static str>,
    pub unit: Option<&'static str>,
    pub precision: Option<i32>,
    pub step: Option<f64>,
    /// Resolved static items; empty when items come from a callback.
    pub items: &'static [EnumItem],
    /// Source of items when dynamic / by reference.
    pub items_ref: Option<&'static str>,
    pub type_ref: Option<&'static str>,
    /// `update:`/`set_transform:`/`poll:` callback, by name.
    pub callback: Option<&'static str>,
    pub translation_context: Option<&'static str>,
}

impl PropertySpec {
    /// Clamp a numeric value to the hard min/max, as RNA would.
    pub fn clamp(&self, value: f64) -> f64 {
        let mut v = value;
        if let Some(min) = self.min { v = v.max(min); }
        if let Some(max) = self.max { v = v.min(max); }
        v
    }
    pub fn enum_default_valid(&self) -> bool {
        match self.default {
            DefaultValue::Str(s) if !self.items.is_empty() => {
                self.items.iter().any(|i| i.identifier == s)
            }
            _ => true,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClassSpec {
    pub name: &'static str,
    pub bases: &'static str,
    pub slots: &'static str,
    pub bl_idname: Option<&'static str>,
    pub methods: &'static [&'static str],
}

/// `bpy.types.<host>.<attr> = PointerProperty(type=<settings_class>)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Attachment {
    pub host: &'static str,
    pub attr: &'static str,
    pub settings_class: &'static str,
    pub name: &'static str,
    pub description: &'static str,
}

pub const ENUM_DEVICES: &[EnumItem] = &[EnumItem { identifier: "CPU", label: "CPU", description: "Use CPU for rendering", number: None }, EnumItem { identifier: "GPU", label: "GPU Compute", description: "Use GPU compute device for rendering, configured in the system tab in the user preferences", number: None }];
pub const ENUM_BVH_LAYOUTS: &[EnumItem] = &[EnumItem { identifier: "BVH2", label: "BVH2", description: "", number: Some(1) }, EnumItem { identifier: "EMBREE", label: "Embree", description: "", number: Some(4) }];
pub const ENUM_BVH_TYPES: &[EnumItem] = &[EnumItem { identifier: "DYNAMIC_BVH", label: "Dynamic BVH", description: "Objects can be individually updated, at the cost of slower render time", number: None }, EnumItem { identifier: "STATIC_BVH", label: "Static BVH", description: "Any object modification requires a complete BVH rebuild, but renders faster", number: None }];
pub const ENUM_FILTER_TYPES: &[EnumItem] = &[EnumItem { identifier: "BOX", label: "Box", description: "Box filter", number: None }, EnumItem { identifier: "GAUSSIAN", label: "Gaussian", description: "Gaussian filter", number: None }, EnumItem { identifier: "BLACKMAN_HARRIS", label: "Blackman-Harris", description: "Blackman-Harris filter", number: None }];
pub const ENUM_CURVE_SHAPE: &[EnumItem] = &[EnumItem { identifier: "RIBBONS", label: "Rounded Ribbons", description: "Render curves as flat ribbons with rounded normals, for fast rendering", number: None }, EnumItem { identifier: "THICK", label: "3D Curves", description: "Render curves as circular 3D geometry, for accurate results when viewing closely", number: None }, EnumItem { identifier: "THICK_LINEAR", label: "Linear 3D Curves", description: "Render curves as circular 3D geometry, with linear interpolation between control points, for fast rendering", number: None }];
pub const ENUM_USE_LAYER_SAMPLES: &[EnumItem] = &[EnumItem { identifier: "USE", label: "Use", description: "Per render layer number of samples override scene samples", number: None }, EnumItem { identifier: "BOUNDED", label: "Bounded", description: "Bound per render layer number of samples by global samples", number: None }, EnumItem { identifier: "IGNORE", label: "Ignore", description: "Ignore per render layer number of samples", number: None }];
pub const ENUM_EMISSION_SAMPLING: &[EnumItem] = &[EnumItem { identifier: "NONE", label: "None", description: "Do not use this surface as a light for sampling", number: Some(0) }, EnumItem { identifier: "AUTO", label: "Auto", description: "Automatically determine if the surface should be treated as a light for sampling, based on estimated emission intensity", number: Some(1) }, EnumItem { identifier: "FRONT", label: "Front", description: "Treat only front side of the surface as a light, usually for closed meshes whose interior is not visible", number: Some(2) }, EnumItem { identifier: "BACK", label: "Back", description: "Treat only back side of the surface as a light for sampling", number: Some(3) }, EnumItem { identifier: "FRONT_BACK", label: "Front and Back", description: "Treat surface as a light for sampling, emitting from both the front and back side", number: Some(4) }];
pub const ENUM_VOLUME_SAMPLING: &[EnumItem] = &[EnumItem { identifier: "DISTANCE", label: "Distance", description: "Use distance sampling, best for dense volumes with lights far away", number: None }, EnumItem { identifier: "EQUIANGULAR", label: "Equiangular", description: "Use equiangular sampling, best for volumes with low density with light inside or near the volume", number: None }, EnumItem { identifier: "MULTIPLE_IMPORTANCE", label: "Multiple Importance", description: "Combine distance and equiangular sampling for volumes where neither method is ideal", number: None }];
pub const ENUM_VOLUME_INTERPOLATION: &[EnumItem] = &[EnumItem { identifier: "LINEAR", label: "Linear", description: "Good smoothness and speed", number: None }, EnumItem { identifier: "CUBIC", label: "Cubic", description: "Smoothed high quality interpolation, but slower", number: None }];
pub const ENUM_WORLD_MIS: &[EnumItem] = &[EnumItem { identifier: "NONE", label: "None", description: "Do not sample the background, faster but might cause noise for non-solid backgrounds", number: None }, EnumItem { identifier: "AUTOMATIC", label: "Auto", description: "Automatically try to determine the best setting", number: None }, EnumItem { identifier: "MANUAL", label: "Manual", description: "Manually set the resolution of the sampling map, higher values are slower and require more memory but reduce noise", number: None }];
pub const ENUM_DEVICE_TYPE: &[EnumItem] = &[EnumItem { identifier: "CPU", label: "CPU", description: "CPU", number: Some(0) }, EnumItem { identifier: "CUDA", label: "CUDA", description: "CUDA", number: Some(1) }, EnumItem { identifier: "OPTIX", label: "OptiX", description: "OptiX", number: Some(3) }, EnumItem { identifier: "HIP", label: "HIP", description: "HIP", number: Some(4) }, EnumItem { identifier: "METAL", label: "Metal", description: "Metal", number: Some(5) }, EnumItem { identifier: "ONEAPI", label: "oneAPI", description: "oneAPI", number: Some(6) }];
pub const ENUM_TEXTURE_LIMIT: &[EnumItem] = &[EnumItem { identifier: "OFF", label: "No Limit", description: "No texture size limit", number: Some(0) }, EnumItem { identifier: "128", label: "128", description: "Limit texture size to 128 pixels", number: Some(1) }, EnumItem { identifier: "256", label: "256", description: "Limit texture size to 256 pixels", number: Some(2) }, EnumItem { identifier: "512", label: "512", description: "Limit texture size to 512 pixels", number: Some(3) }, EnumItem { identifier: "1024", label: "1024", description: "Limit texture size to 1024 pixels", number: Some(4) }, EnumItem { identifier: "2048", label: "2048", description: "Limit texture size to 2048 pixels", number: Some(5) }, EnumItem { identifier: "4096", label: "4096", description: "Limit texture size to 4096 pixels", number: Some(6) }, EnumItem { identifier: "8192", label: "8192", description: "Limit texture size to 8192 pixels", number: Some(7) }];
pub const ENUM_FAST_GI_METHOD: &[EnumItem] = &[EnumItem { identifier: "REPLACE", label: "Replace", description: "Replace global illumination with ambient occlusion after a specified number of bounces", number: None }, EnumItem { identifier: "ADD", label: "Add", description: "Add ambient occlusion to diffuse surfaces", number: None }];
pub const ENUM_VIEW3D_SHADING_RENDER_PASS: &[EnumItem] = &[EnumItem { identifier: "", label: "General", description: "", number: None }, EnumItem { identifier: "COMBINED", label: "Combined", description: "Show the Combined Render pass", number: None }, EnumItem { identifier: "EMISSION", label: "Emission", description: "Show the Emission render pass", number: None }, EnumItem { identifier: "BACKGROUND", label: "Background", description: "Show the Background render pass", number: None }, EnumItem { identifier: "AO", label: "Ambient Occlusion", description: "Show the Ambient Occlusion render pass", number: None }, EnumItem { identifier: "SHADOW_CATCHER", label: "Shadow Catcher", description: "Show the Shadow Catcher render pass", number: None }, EnumItem { identifier: "", label: "Light", description: "", number: None }, EnumItem { identifier: "DIFFUSE_DIRECT", label: "Diffuse Direct", description: "Show the Diffuse Direct render pass", number: None }, EnumItem { identifier: "DIFFUSE_INDIRECT", label: "Diffuse Indirect", description: "Show the Diffuse Indirect render pass", number: None }, EnumItem { identifier: "DIFFUSE_COLOR", label: "Diffuse Color", description: "Show the Diffuse Color render pass", number: None }, EnumItem { identifier: "GLOSSY_DIRECT", label: "Glossy Direct", description: "Show the Glossy Direct render pass", number: None }, EnumItem { identifier: "GLOSSY_INDIRECT", label: "Glossy Indirect", description: "Show the Glossy Indirect render pass", number: None }, EnumItem { identifier: "GLOSSY_COLOR", label: "Glossy Color", description: "Show the Glossy Color render pass", number: None }, EnumItem { identifier: "", label: "", description: "", number: None }, EnumItem { identifier: "TRANSMISSION_DIRECT", label: "Transmission Direct", description: "Show the Transmission Direct render pass", number: None }, EnumItem { identifier: "TRANSMISSION_INDIRECT", label: "Transmission Indirect", description: "Show the Transmission Indirect render pass", number: None }, EnumItem { identifier: "TRANSMISSION_COLOR", label: "Transmission Color", description: "Show the Transmission Color render pass", number: None }, EnumItem { identifier: "VOLUME_DIRECT", label: "Volume Direct", description: "Show the Volume Direct render pass", number: None }, EnumItem { identifier: "VOLUME_INDIRECT", label: "Volume Indirect", description: "Show the Volume Indirect render pass", number: None }, EnumItem { identifier: "", label: "Data", description: "", number: None }, EnumItem { identifier: "POSITION", label: "Position", description: "Show the Position render pass", number: None }, EnumItem { identifier: "NORMAL", label: "Normal", description: "Show the Normal render pass", number: None }, EnumItem { identifier: "UV", label: "UV", description: "Show the UV render pass", number: None }, EnumItem { identifier: "MIST", label: "Mist", description: "Show the Mist render pass", number: None }, EnumItem { identifier: "DENOISING_ALBEDO", label: "Denoising Albedo", description: "Albedo pass used by denoiser", number: None }, EnumItem { identifier: "DENOISING_SPECULAR_ALBEDO", label: "Denoising Specular Albedo", description: "Specular albedo pass used by denoiser", number: None }, EnumItem { identifier: "DENOISING_NORMAL", label: "Denoising Normal", description: "Normal pass used by denoiser", number: None }, EnumItem { identifier: "DENOISING_ROUGHNESS", label: "Denoising Roughness", description: "Roughness pass used by denoiser", number: None }, EnumItem { identifier: "DENOISING_DEPTH", label: "Denoising Depth", description: "Depth pass used by denoiser", number: None }, EnumItem { identifier: "DENOISING_BACKWARD_MOTION", label: "Denoising Backward Motion", description: "Backward motion pass used by denoiser", number: None }, EnumItem { identifier: "DENOISING_SPECULAR_MOTION", label: "Denoising Specular Motion", description: "Specular motion pass used by denoiser", number: None }, EnumItem { identifier: "SAMPLE_COUNT", label: "Sample Count", description: "Per-pixel number of samples", number: None }];
pub const ENUM_VIEW3D_DEBUG_RENDER_PASS: &[EnumItem] = &[EnumItem { identifier: "MOTION", label: "Vector", description: "Show motion vectors", number: None }, EnumItem { identifier: "VOLUME_SCATTER", label: "Volume Scatter", description: "Show the contribution of scattered ray in volume", number: None }, EnumItem { identifier: "VOLUME_TRANSMIT", label: "Volume Transmit", description: "Show the contribution of transmitted ray in volume", number: None }, EnumItem { identifier: "VOLUME_MAJORANT", label: "Volume Majorant", description: "Show the majorant transmittance of the volume", number: None }];
pub const ENUM_GUIDING_DISTRIBUTION: &[EnumItem] = &[EnumItem { identifier: "PARALLAX_AWARE_VMM", label: "Parallax-Aware VMM", description: "Use Parallax-aware von Mises-Fisher models as directional distribution", number: Some(0) }, EnumItem { identifier: "DIRECTIONAL_QUAD_TREE", label: "Directional Quad Tree", description: "Use Directional Quad Trees as directional distribution", number: Some(1) }, EnumItem { identifier: "VMM", label: "VMM", description: "Use von Mises-Fisher models as directional distribution", number: Some(2) }];
pub const ENUM_GUIDING_DIRECTIONAL_SAMPLING_TYPES: &[EnumItem] = &[EnumItem { identifier: "MIS", label: "Diffuse Product MIS", description: "Guided diffuse BSDF component based on the incoming light distribution and the cosine product (closed form product)", number: Some(0) }, EnumItem { identifier: "RIS", label: "Re-sampled Importance Sampling", description: "Perform RIS sampling to guided based on the product of the incoming light distribution and the BSDF", number: Some(1) }, EnumItem { identifier: "ROUGHNESS", label: "Roughness-based", description: "Adjust the guiding probability based on the roughness of the material components", number: Some(2) }];
pub const ENUM_DENOISING_INPUT_PASSES: &[EnumItem] = &[EnumItem { identifier: "RGB", label: "None", description: "Do not use utility passes for denoising", number: Some(1) }, EnumItem { identifier: "RGB_ALBEDO", label: "Albedo", description: "Use albedo pass for denoising", number: Some(2) }, EnumItem { identifier: "RGB_ALBEDO_NORMAL", label: "Albedo and Normal", description: "Use albedo and normal passes for denoising", number: Some(3) }];
pub const ENUM_DENOISING_PREFILTER: &[EnumItem] = &[EnumItem { identifier: "NONE", label: "None", description: "No prefiltering, use when guiding passes are noise-free", number: Some(1) }, EnumItem { identifier: "FAST", label: "Fast", description: "Denoise color and guiding passes together. Improves quality when guiding passes are noisy using least amount of extra processing time", number: Some(2) }, EnumItem { identifier: "ACCURATE", label: "Accurate", description: "Prefilter noisy guiding passes before denoising color. Improves quality when guiding passes are noisy using extra processing time", number: Some(3) }];
pub const ENUM_DENOISING_QUALITY: &[EnumItem] = &[EnumItem { identifier: "HIGH", label: "High", description: "High quality", number: Some(1) }, EnumItem { identifier: "BALANCED", label: "Balanced", description: "Balanced between performance and quality", number: Some(2) }, EnumItem { identifier: "FAST", label: "Fast", description: "High performance", number: Some(3) }];
pub const ENUM_DENOISING_UPSCALE_QUALITY: &[EnumItem] = &[EnumItem { identifier: "NONE", label: "None", description: "Highest quality without upscaling", number: Some(0) }, EnumItem { identifier: "QUALITY", label: "Quality", description: "Offers higher image quality than balanced mode", number: Some(1) }, EnumItem { identifier: "BALANCED", label: "Balanced", description: "Offers both optimized performance and image quality", number: Some(2) }, EnumItem { identifier: "PERFORMANCE", label: "Performance", description: "Offers a higher performance boost than balanced mode", number: Some(3) }, EnumItem { identifier: "ULTRA_PERFORMANCE", label: "Ultra Performance", description: "Offers the highest performance boost", number: Some(4) }];
pub const ENUM_DIRECT_LIGHT_SAMPLING_TYPE: &[EnumItem] = &[EnumItem { identifier: "MULTIPLE_IMPORTANCE_SAMPLING", label: "Multiple Importance Sampling", description: "Multiple importance sampling is used to combine direct light contributions from next-event estimation and forward path tracing", number: Some(0) }, EnumItem { identifier: "FORWARD_PATH_TRACING", label: "Forward Path Tracing", description: "Direct light contributions are only sampled using forward path tracing", number: Some(1) }, EnumItem { identifier: "NEXT_EVENT_ESTIMATION", label: "Next-Event Estimation", description: "Direct light contributions are only sampled using next-event estimation", number: Some(2) }];

pub const ITEMS_CYCLESRENDERSETTINGS_BAKE_TYPE: &[EnumItem] = &[EnumItem { identifier: "COMBINED", label: "Combined", description: "", number: Some(0) }, EnumItem { identifier: "AO", label: "Ambient Occlusion", description: "", number: Some(1) }, EnumItem { identifier: "SHADOW", label: "Shadow", description: "", number: Some(2) }, EnumItem { identifier: "POSITION", label: "Position", description: "", number: Some(11) }, EnumItem { identifier: "NORMAL", label: "Normal", description: "", number: Some(3) }, EnumItem { identifier: "UV", label: "UV", description: "", number: Some(4) }, EnumItem { identifier: "ROUGHNESS", label: "Roughness", description: "", number: Some(5) }, EnumItem { identifier: "EMIT", label: "Emission", description: "", number: Some(6) }, EnumItem { identifier: "ENVIRONMENT", label: "Environment", description: "", number: Some(7) }, EnumItem { identifier: "DIFFUSE", label: "Diffuse", description: "", number: Some(8) }, EnumItem { identifier: "GLOSSY", label: "Glossy", description: "", number: Some(9) }, EnumItem { identifier: "TRANSMISSION", label: "Transmission", description: "", number: Some(10) }];
pub const ITEMS_CYCLESRENDERSETTINGS_ROLLING_SHUTTER_TYPE: &[EnumItem] = &[EnumItem { identifier: "NONE", label: "None", description: "No rolling shutter effect used", number: None }, EnumItem { identifier: "TOP", label: "Top-Bottom", description: "Sensor is being scanned from top to bottom", number: None }];
pub const ITEMS_CYCLESPREFERENCES_METALRT: &[EnumItem] = &[EnumItem { identifier: "OFF", label: "Off", description: "Disable MetalRT (uses BVH2 layout for intersection queries)", number: None }, EnumItem { identifier: "ON", label: "On", description: "Enable MetalRT for intersection queries", number: None }, EnumItem { identifier: "AUTO", label: "Auto", description: "Automatically pick the fastest intersection method", number: None }];
pub const ITEMS_CYCLESPREFERENCES_KERNEL_OPTIMIZATION_LEVEL: &[EnumItem] = &[EnumItem { identifier: "OFF", label: "Off", description: "Disable kernel optimization. Slowest rendering, no extra background CPU usage", number: None }, EnumItem { identifier: "INTERSECT", label: "Intersection only", description: "Optimize only intersection kernels. Faster rendering, negligible extra background CPU usage", number: None }, EnumItem { identifier: "FULL", label: "Full", description: "Optimize all kernels. Fastest rendering, may result in extra background CPU usage", number: None }];

pub const CLASSES: &[ClassSpec] = &[
    ClassSpec { name: "CyclesRenderSettings", bases: "bpy.types.PropertyGroup", slots: "()", bl_idname: None, methods: &["_devices_update_callback", "register", "unregister"] },
    ClassSpec { name: "CyclesCustomCameraSettings", bases: "bpy.types.PropertyGroup", slots: "()", bl_idname: None, methods: &["register", "unregister"] },
    ClassSpec { name: "CyclesMaterialSettings", bases: "bpy.types.PropertyGroup", slots: "()", bl_idname: None, methods: &["register", "unregister"] },
    ClassSpec { name: "CyclesLightSettings", bases: "bpy.types.PropertyGroup", slots: "()", bl_idname: None, methods: &["register", "unregister"] },
    ClassSpec { name: "CyclesWorldSettings", bases: "bpy.types.PropertyGroup", slots: "()", bl_idname: None, methods: &["register", "unregister"] },
    ClassSpec { name: "CyclesVisibilitySettings", bases: "bpy.types.PropertyGroup", slots: "()", bl_idname: None, methods: &["register", "unregister"] },
    ClassSpec { name: "CyclesMeshSettings", bases: "bpy.types.PropertyGroup", slots: "()", bl_idname: None, methods: &["register", "unregister"] },
    ClassSpec { name: "CyclesObjectSettings", bases: "bpy.types.PropertyGroup", slots: "()", bl_idname: None, methods: &["register", "unregister"] },
    ClassSpec { name: "CyclesCurveRenderSettings", bases: "bpy.types.PropertyGroup", slots: "()", bl_idname: None, methods: &["register", "unregister"] },
    ClassSpec { name: "CyclesRenderLayerSettings", bases: "bpy.types.PropertyGroup", slots: "()", bl_idname: None, methods: &["register", "unregister"] },
    ClassSpec { name: "CyclesDeviceSettings", bases: "bpy.types.PropertyGroup", slots: "('is_optimized', 'meets_driver_requirement')", bl_idname: None, methods: &[] },
    ClassSpec { name: "CyclesPreferences", bases: "bpy.types.AddonPreferences", slots: "()", bl_idname: Some("__package__"), methods: &["default_device", "get_device_types", "get_device_list", "find_existing_device_entry", "update_device_entries", "get_devices_for_type", "refresh_devices", "get_devices", "get_compute_device_type", "get_num_gpu_devices", "has_multi_device", "has_active_device", "has_oidn_gpu_devices", "has_dlss_gpu_devices", "has_optixdenoiser_gpu_devices", "_format_device_name", "_draw_devices", "draw_impl", "draw"] },
    ClassSpec { name: "CyclesView3DShadingSettings", bases: "bpy.types.PropertyGroup", slots: "()", bl_idname: None, methods: &[] },
];

pub const PROPERTIES: &[PropertySpec] = &[
    PropertySpec { owner: "CyclesRenderSettings", attr: "device", kind: PropertyKind::Enum, name: "Device", description: "Device to use for rendering", default: DefaultValue::Str("CPU"), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: ENUM_DEVICES, items_ref: Some("enum_devices"), type_ref: None, callback: Some("update:update_render_passes"), translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "shading_system", kind: PropertyKind::Bool, name: "Open Shading Language", description: "Use Open Shading Language", default: DefaultValue::None, min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "preview_pause", kind: PropertyKind::Bool, name: "Pause Preview", description: "Deprecated, this has no effect anymore. Use RegionView3D.pause_render instead", default: DefaultValue::None, min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: Some("set_transform:set_transform_preview_pause"), translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "use_denoising", kind: PropertyKind::Bool, name: "Use Denoising", description: "Denoise the rendered image", default: DefaultValue::Bool(true), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: Some("update:update_render_passes"), translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "denoiser", kind: PropertyKind::Enum, name: "Denoiser", description: "Denoise the image with the selected denoiser. For denoising the image after rendering", default: DefaultValue::Int(4), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: Some("enum_denoiser"), type_ref: None, callback: Some("update:update_render_passes"), translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "denoising_prefilter", kind: PropertyKind::Enum, name: "Denoising Prefilter", description: "Prefilter noisy guiding (albedo and normal) passes to improve denoising quality when using OpenImageDenoise", default: DefaultValue::Str("ACCURATE"), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: ENUM_DENOISING_PREFILTER, items_ref: Some("enum_denoising_prefilter"), type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "denoising_quality", kind: PropertyKind::Enum, name: "Denoising Quality", description: "Overall denoising quality when using OpenImageDenoise", default: DefaultValue::Str("HIGH"), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: ENUM_DENOISING_QUALITY, items_ref: Some("enum_denoising_quality"), type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "denoising_input_passes", kind: PropertyKind::Enum, name: "Denoising Input Passes", description: "Passes used by the denoiser to distinguish noise from shader and geometry detail", default: DefaultValue::Str("RGB_ALBEDO_NORMAL"), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: ENUM_DENOISING_INPUT_PASSES, items_ref: Some("enum_denoising_input_passes"), type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "denoising_use_gpu", kind: PropertyKind::Bool, name: "Denoise on GPU", description: "Perform denoising on GPU devices configured in the system tab in the user preferences. This is significantly faster than on CPU, but requires additional GPU memory. When large scenes need more GPU memory, this option can be disabled", default: DefaultValue::Bool(false), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "use_preview_denoising", kind: PropertyKind::Bool, name: "Use Viewport Denoising", description: "Denoise the image in the 3D viewport", default: DefaultValue::Bool(false), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "preview_denoiser", kind: PropertyKind::Enum, name: "Viewport Denoiser", description: "Denoise the image after each preview update with the selected denoiser", default: DefaultValue::Int(0), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: Some("enum_preview_denoiser"), type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "preview_denoising_prefilter", kind: PropertyKind::Enum, name: "Viewport Denoising Prefilter", description: "Prefilter noisy guiding (albedo and normal) passes to improve denoising quality when using OpenImageDenoise", default: DefaultValue::Str("FAST"), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: ENUM_DENOISING_PREFILTER, items_ref: Some("enum_denoising_prefilter"), type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "preview_denoising_quality", kind: PropertyKind::Enum, name: "Viewport Denoising Quality", description: "Overall denoising quality when using OpenImageDenoise", default: DefaultValue::Str("BALANCED"), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: ENUM_DENOISING_QUALITY, items_ref: Some("enum_denoising_quality"), type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "preview_denoising_input_passes", kind: PropertyKind::Enum, name: "Viewport Denoising Input Passes", description: "Passes used by the denoiser to distinguish noise from shader and geometry detail", default: DefaultValue::Str("RGB_ALBEDO"), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: ENUM_DENOISING_INPUT_PASSES, items_ref: Some("enum_denoising_input_passes"), type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "preview_denoising_start_sample", kind: PropertyKind::Int, name: "Start Denoising", description: "Sample to start denoising the preview at", default: DefaultValue::Int(1), min: Some(0.0), max: Some(16777216.0), soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "preview_denoising_use_gpu", kind: PropertyKind::Bool, name: "Denoise Preview on GPU", description: "Perform denoising on GPU devices configured in the system tab in the user preferences. This is significantly faster than on CPU, but requires additional GPU memory. When large scenes need more GPU memory, this option can be disabled", default: DefaultValue::Bool(true), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "preview_denoising_upscale_quality", kind: PropertyKind::Enum, name: "Viewport Denoising Upscale Quality", description: "Overall upscale factor and denoising quality when using DLSS", default: DefaultValue::Str("BALANCED"), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: ENUM_DENOISING_UPSCALE_QUALITY, items_ref: Some("enum_denoising_upscale_quality"), type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "samples", kind: PropertyKind::Int, name: "Samples", description: "Number of samples to render for each pixel", default: DefaultValue::Int(4096), min: Some(1.0), max: Some(16777216.0), soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "preview_samples", kind: PropertyKind::Int, name: "Viewport Samples", description: "Number of samples to render in the viewport, unlimited if 0", default: DefaultValue::Int(1024), min: Some(0.0), max: Some(16777216.0), soft_min: Some(1.0), soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "use_sample_subset", kind: PropertyKind::Bool, name: "Use Sample Subset", description: "Render a subset of the specified max samples. Typically used for distributed rendering across multiple devices", default: DefaultValue::Bool(false), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "sample_offset", kind: PropertyKind::Int, name: "Sample Subset Offset", description: "0-based index of sample to start rendering from", default: DefaultValue::Int(0), min: Some(0.0), max: Some(16777216.0), soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "sample_subset_length", kind: PropertyKind::Int, name: "Sample Subset Length", description: "The number of samples to render in this subset", default: DefaultValue::Int(2048), min: Some(1.0), max: Some(16777216.0), soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "time_limit", kind: PropertyKind::Float, name: "Time Limit", description: "Limit the render time (excluding synchronization time). Zero disables the limit", default: DefaultValue::Float(0.0), min: Some(0.0), max: None, soft_min: None, soft_max: None, subtype: None, unit: Some("TIME_ABSOLUTE"), precision: None, step: Some(100.0), items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "sampling_pattern", kind: PropertyKind::Enum, name: "Sampling Pattern", description: "Random sampling pattern used by the integrator", default: DefaultValue::Int(5), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: Some("enum_sampling_pattern"), type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "scrambling_distance", kind: PropertyKind::Float, name: "Scrambling Distance", description: "Reduce randomization between pixels to improve GPU rendering performance, at the cost of possible rendering artifacts if set too low", default: DefaultValue::Float(1.0), min: Some(0.0), max: None, soft_min: None, soft_max: Some(1.0), subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "preview_scrambling_distance", kind: PropertyKind::Bool, name: "Scrambling Distance viewport", description: "Uses the Scrambling Distance value for the viewport. Faster but may flicker", default: DefaultValue::Bool(false), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "auto_scrambling_distance", kind: PropertyKind::Bool, name: "Automatic Scrambling Distance", description: "Automatically reduce the randomization between pixels to improve GPU rendering performance, at the cost of possible rendering artifacts", default: DefaultValue::Bool(false), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "use_layer_samples", kind: PropertyKind::Enum, name: "Layer Samples", description: "How to use per view layer sample settings", default: DefaultValue::Str("USE"), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: ENUM_USE_LAYER_SAMPLES, items_ref: Some("enum_use_layer_samples"), type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "light_sampling_threshold", kind: PropertyKind::Float, name: "Light Sampling Threshold", description: "Probabilistically terminate light samples when the light contribution is below this threshold (more noise but faster rendering). Zero disables the test and never ignores lights", default: DefaultValue::Float(0.01), min: Some(0.0), max: Some(1.0), soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "use_adaptive_sampling", kind: PropertyKind::Bool, name: "Use Adaptive Sampling", description: "Automatically reduce the number of samples per pixel based on estimated noise level", default: DefaultValue::Bool(true), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "adaptive_threshold", kind: PropertyKind::Float, name: "Adaptive Sampling Threshold", description: "Noise level step to stop sampling at, lower values reduce noise at the cost of render time. Zero for automatic setting based on number of AA samples", default: DefaultValue::Float(0.01), min: Some(0.0), max: Some(1.0), soft_min: Some(0.001), soft_max: None, subtype: None, unit: None, precision: Some(4), step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "adaptive_min_samples", kind: PropertyKind::Int, name: "Adaptive Min Samples", description: "Minimum AA samples for adaptive sampling, to discover noisy features before stopping sampling. Zero for automatic setting based on noise threshold", default: DefaultValue::Int(0), min: Some(0.0), max: Some(4096.0), soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "use_preview_adaptive_sampling", kind: PropertyKind::Bool, name: "Use Adaptive Sampling", description: "Automatically reduce the number of samples per pixel based on estimated noise level, for viewport renders", default: DefaultValue::Bool(true), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "preview_adaptive_threshold", kind: PropertyKind::Float, name: "Adaptive Sampling Threshold", description: "Noise level step to stop sampling at, lower values reduce noise at the cost of render time. Zero for automatic setting based on number of AA samples, for viewport renders", default: DefaultValue::Float(0.1), min: Some(0.0), max: Some(1.0), soft_min: Some(0.001), soft_max: None, subtype: None, unit: None, precision: Some(4), step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "preview_adaptive_min_samples", kind: PropertyKind::Int, name: "Adaptive Min Samples", description: "Minimum AA samples for adaptive sampling, to discover noisy features before stopping sampling. Zero for automatic setting based on noise threshold, for viewport renders", default: DefaultValue::Int(0), min: Some(0.0), max: Some(4096.0), soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "direct_light_sampling_type", kind: PropertyKind::Enum, name: "Direct Light Sampling", description: "The type of strategy used for sampling direct light contributions", default: DefaultValue::Str("MULTIPLE_IMPORTANCE_SAMPLING"), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: ENUM_DIRECT_LIGHT_SAMPLING_TYPE, items_ref: Some("enum_direct_light_sampling_type"), type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "use_light_tree", kind: PropertyKind::Bool, name: "Light Tree", description: "Sample multiple lights more efficiently based on estimated contribution at every shading point", default: DefaultValue::Bool(true), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "min_light_bounces", kind: PropertyKind::Int, name: "Min Light Bounces", description: "Minimum number of light bounces. Setting this higher reduces noise in the first bounces, but can also be less efficient for more complex geometry like curves and volumes", default: DefaultValue::Int(0), min: Some(0.0), max: Some(1024.0), soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "min_transparent_bounces", kind: PropertyKind::Int, name: "Min Transparent Bounces", description: "Minimum number of transparent bounces. Setting this higher reduces noise in the first bounces, but can also be less efficient for more complex geometry like curves and volumes", default: DefaultValue::Int(0), min: Some(0.0), max: Some(1024.0), soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "caustics_reflective", kind: PropertyKind::Bool, name: "Reflective Caustics", description: "Use reflective caustics, resulting in a brighter image (more noise but added realism)", default: DefaultValue::Bool(true), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "caustics_refractive", kind: PropertyKind::Bool, name: "Refractive Caustics", description: "Use refractive caustics, resulting in a brighter image (more noise but added realism)", default: DefaultValue::Bool(true), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "blur_glossy", kind: PropertyKind::Float, name: "Filter Glossy", description: "Adaptively blur glossy shaders and image textures after blurry bounces, to reduce noise and improve texture cache efficiency at the cost of accuracy. Lower this value to render caustics", default: DefaultValue::Float(1.0), min: Some(0.0), max: Some(10.0), soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "use_guiding", kind: PropertyKind::Bool, name: "Guiding", description: "Use path guiding for sampling paths. Path guiding incrementally learns the light distribution of the scene and guides path into directions with high direct and indirect light contributions", default: DefaultValue::Bool(false), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: Some("update:update_render_passes"), translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "use_deterministic_guiding", kind: PropertyKind::Bool, name: "Deterministic", description: "Makes path guiding deterministic which means renderings will be reproducible with the same pixel values every time. This feature slows down training", default: DefaultValue::Bool(true), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "guiding_distribution_type", kind: PropertyKind::Enum, name: "Guiding Distribution Type", description: "Type of representation for the guiding distribution", default: DefaultValue::Str("PARALLAX_AWARE_VMM"), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: ENUM_GUIDING_DISTRIBUTION, items_ref: Some("enum_guiding_distribution"), type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "guiding_directional_sampling_type", kind: PropertyKind::Enum, name: "Directional Sampling Type", description: "Type of the directional sampling used for guiding", default: DefaultValue::Str("RIS"), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: ENUM_GUIDING_DIRECTIONAL_SAMPLING_TYPES, items_ref: Some("enum_guiding_directional_sampling_types"), type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "use_surface_guiding", kind: PropertyKind::Bool, name: "Surface Guiding", description: "Use guiding when sampling directions on a surface", default: DefaultValue::Bool(true), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "surface_guiding_probability", kind: PropertyKind::Float, name: "Surface Guiding Probability", description: "The probability of guiding a direction on a surface", default: DefaultValue::Float(0.5), min: Some(0.0), max: Some(1.0), soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "use_volume_guiding", kind: PropertyKind::Bool, name: "Volume Guiding", description: "Use guiding when sampling directions inside a volume", default: DefaultValue::Bool(true), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "guiding_training_samples", kind: PropertyKind::Int, name: "Training Samples", description: "The maximum number of samples used for training path guiding. Higher samples lead to more accurate guiding, however may also unnecessarily slow down rendering once guiding is accurate enough. A value of 0 will continue training until the last sample", default: DefaultValue::Int(128), min: Some(0.0), max: None, soft_min: Some(1.0), soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "volume_guiding_probability", kind: PropertyKind::Float, name: "Volume Guiding Probability", description: "The probability of guiding a direction inside a volume", default: DefaultValue::Float(0.5), min: Some(0.0), max: Some(1.0), soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "use_guiding_direct_light", kind: PropertyKind::Bool, name: "Guide Direct Light", description: "Consider the contribution of directly visible light sources during guiding", default: DefaultValue::Bool(true), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "use_guiding_mis_weights", kind: PropertyKind::Bool, name: "Use MIS Weights", description: "Use the MIS weight to weight the contribution of directly visible light sources during guiding", default: DefaultValue::Bool(true), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "guiding_roughness_threshold", kind: PropertyKind::Float, name: "Guiding Roughness Threshold", description: "The minimal roughness value of a material to apply guiding", default: DefaultValue::Float(0.05), min: Some(0.0), max: Some(1.0), soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "max_bounces", kind: PropertyKind::Int, name: "Max Bounces", description: "Total maximum number of bounces", default: DefaultValue::Int(12), min: Some(0.0), max: Some(1024.0), soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "diffuse_bounces", kind: PropertyKind::Int, name: "Diffuse Bounces", description: "Maximum number of diffuse reflection bounces, bounded by total maximum", default: DefaultValue::Int(4), min: Some(0.0), max: Some(1024.0), soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "glossy_bounces", kind: PropertyKind::Int, name: "Glossy Bounces", description: "Maximum number of glossy reflection bounces, bounded by total maximum", default: DefaultValue::Int(4), min: Some(0.0), max: Some(1024.0), soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "transmission_bounces", kind: PropertyKind::Int, name: "Transmission Bounces", description: "Maximum number of transmission bounces, bounded by total maximum", default: DefaultValue::Int(12), min: Some(0.0), max: Some(1024.0), soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "volume_bounces", kind: PropertyKind::Int, name: "Volume Bounces", description: "Maximum number of volumetric scattering events", default: DefaultValue::Int(4), min: Some(0.0), max: Some(1024.0), soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "transparent_max_bounces", kind: PropertyKind::Int, name: "Transparent Max Bounces", description: "Maximum number of transparent bounces. This is independent of maximum number of other bounces", default: DefaultValue::Int(8), min: Some(0.0), max: Some(1024.0), soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "volume_step_rate", kind: PropertyKind::Float, name: "Step Rate", description: "Globally adjust detail for volume rendering, on top of automatically estimated step size. Higher values reduce render time, lower values render with more detail", default: DefaultValue::Float(1.0), min: Some(0.01), max: Some(100.0), soft_min: Some(0.1), soft_max: Some(10.0), subtype: None, unit: None, precision: Some(2), step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "volume_preview_step_rate", kind: PropertyKind::Float, name: "Step Rate", description: "Globally adjust detail for volume rendering, on top of automatically estimated step size. Higher values reduce render time, lower values render with more detail", default: DefaultValue::Float(1.0), min: Some(0.01), max: Some(100.0), soft_min: Some(0.1), soft_max: Some(10.0), subtype: None, unit: None, precision: Some(2), step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "volume_max_steps", kind: PropertyKind::Int, name: "Max Steps", description: "Maximum number of steps through the volume before giving up, to avoid extremely long render times with big objects or small step sizes", default: DefaultValue::Int(1024), min: Some(2.0), max: Some(65536.0), soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "volume_biased", kind: PropertyKind::Bool, name: "Biased", description: "Default volume rendering uses null scattering, which is unbiased and has less artifacts, but could be noisier. Biased option uses ray marching, with controls for steps size and max steps", default: DefaultValue::Bool(false), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "dicing_rate", kind: PropertyKind::Float, name: "Dicing Rate", description: "Multiplier for per object adaptive subdivision size", default: DefaultValue::Float(1.0), min: Some(0.1), max: Some(1000.0), soft_min: Some(0.5), soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "preview_dicing_rate", kind: PropertyKind::Float, name: "Viewport Dicing Rate", description: "Multiplier for per object adaptive subdivision size in the viewport", default: DefaultValue::Float(8.0), min: Some(0.1), max: Some(1000.0), soft_min: Some(0.5), soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "max_subdivisions", kind: PropertyKind::Int, name: "Max Subdivisions", description: "Stop subdividing when this level is reached even if the dicing rate would produce finer tessellation", default: DefaultValue::Int(12), min: Some(0.0), max: Some(16.0), soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "dicing_camera", kind: PropertyKind::Pointer, name: "Dicing Camera", description: "Camera to use as reference point when subdividing geometry, useful to avoid crawling artifacts in animations when the scene camera is moving", default: DefaultValue::None, min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: Some("bpy.types.Object"), callback: Some("poll:lambda self, obj: obj.type == 'CAMERA'"), translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "offscreen_dicing_scale", kind: PropertyKind::Float, name: "Offscreen Dicing Scale", description: "Multiplier for dicing rate of geometry outside of the camera view. The dicing rate of objects is gradually increased the further they are outside the camera view. Lower values provide higher quality reflections and shadows for off screen objects, while higher values use less memory", default: DefaultValue::Float(4.0), min: Some(1.0), max: None, soft_min: None, soft_max: Some(25.0), subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "film_exposure", kind: PropertyKind::Float, name: "Exposure", description: "Image brightness scale", default: DefaultValue::Float(1.0), min: Some(0.0), max: Some(4294967296.0), soft_min: None, soft_max: Some(1024.0), subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "film_transparent_glass", kind: PropertyKind::Bool, name: "Transparent Glass", description: "Render transmissive surfaces as transparent, for compositing glass over another background", default: DefaultValue::Bool(false), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "film_transparent_roughness", kind: PropertyKind::Float, name: "Transparent Roughness Threshold", description: "For transparent transmission, keep surfaces with roughness above the threshold opaque", default: DefaultValue::Float(0.1), min: Some(0.0), max: Some(1.0), soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "pixel_filter_type", kind: PropertyKind::Enum, name: "Filter Type", description: "Pixel filter type", default: DefaultValue::Str("BLACKMAN_HARRIS"), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: ENUM_FILTER_TYPES, items_ref: Some("enum_filter_types"), type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "filter_width", kind: PropertyKind::Float, name: "Filter Width", description: "Pixel filter width", default: DefaultValue::Float(1.5), min: Some(0.01), max: Some(10.0), soft_min: None, soft_max: None, subtype: Some("PIXEL"), unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "use_pixel_jitter", kind: PropertyKind::Bool, name: "Use Pixel Jitter", description: "", default: DefaultValue::Bool(false), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "seed", kind: PropertyKind::Int, name: "Seed", description: "Seed value for integrator to get different noise patterns", default: DefaultValue::Int(0), min: Some(0.0), max: Some(2147483647.0), soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "use_animated_seed", kind: PropertyKind::Bool, name: "Use Animated Seed", description: "Use different seed values (and hence noise patterns) at different frames", default: DefaultValue::Bool(false), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "sample_clamp_direct", kind: PropertyKind::Float, name: "Clamp Direct", description: "If non-zero, the maximum value for a direct sample, higher values will be scaled down to avoid too much noise and slow convergence at the cost of accuracy", default: DefaultValue::Float(0.0), min: Some(0.0), max: Some(100000000.0), soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "sample_clamp_indirect", kind: PropertyKind::Float, name: "Clamp Indirect", description: "If non-zero, the maximum value for an indirect sample, higher values will be scaled down to avoid too much noise and slow convergence at the cost of accuracy", default: DefaultValue::Float(10.0), min: Some(0.0), max: Some(100000000.0), soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "debug_bvh_type", kind: PropertyKind::Enum, name: "Viewport BVH Type", description: "Choose between faster updates, or faster render", default: DefaultValue::Str("DYNAMIC_BVH"), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: ENUM_BVH_TYPES, items_ref: Some("enum_bvh_types"), type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "debug_use_spatial_splits", kind: PropertyKind::Bool, name: "Use Spatial Splits", description: "Use BVH spatial splits: longer builder time, faster render", default: DefaultValue::Bool(false), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "debug_use_hair_bvh", kind: PropertyKind::Bool, name: "Use Curves BVH", description: "Use special type BVH optimized for curves (uses more ram but renders faster)", default: DefaultValue::Bool(true), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "debug_use_compact_bvh", kind: PropertyKind::Bool, name: "Use Compact BVH", description: "Use compact BVH structure (uses less ram but renders slower)", default: DefaultValue::Bool(false), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "debug_bvh_time_steps", kind: PropertyKind::Int, name: "BVH Time Steps", description: "Split BVH primitives by this number of time steps to speed up render time in cost of memory", default: DefaultValue::Int(0), min: Some(0.0), max: Some(16.0), soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "bake_type", kind: PropertyKind::Enum, name: "Bake Type", description: "Type of pass to bake", default: DefaultValue::Str("COMBINED"), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: ITEMS_CYCLESRENDERSETTINGS_BAKE_TYPE, items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "use_camera_cull", kind: PropertyKind::Bool, name: "Use Camera Cull", description: "Allow objects to be culled based on the camera frustum", default: DefaultValue::Bool(false), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "camera_cull_margin", kind: PropertyKind::Float, name: "Camera Cull Margin", description: "Margin for the camera space culling", default: DefaultValue::Float(0.1), min: Some(0.0), max: Some(5.0), soft_min: None, soft_max: None, subtype: Some("FACTOR"), unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "use_distance_cull", kind: PropertyKind::Bool, name: "Use Distance Cull", description: "Allow objects to be culled based on the distance from camera", default: DefaultValue::Bool(false), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "distance_cull_margin", kind: PropertyKind::Float, name: "Cull Distance", description: "Cull objects which are further away from camera than this distance", default: DefaultValue::Int(50), min: Some(0.0), max: None, soft_min: None, soft_max: None, subtype: None, unit: Some("LENGTH"), precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "rolling_shutter_type", kind: PropertyKind::Enum, name: "Shutter Type", description: "Type of rolling shutter effect matching CMOS-based cameras", default: DefaultValue::Str("NONE"), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: ITEMS_CYCLESRENDERSETTINGS_ROLLING_SHUTTER_TYPE, items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "rolling_shutter_duration", kind: PropertyKind::Float, name: "Rolling Shutter Duration", description: "Scanline \"exposure\" time for the rolling shutter effect", default: DefaultValue::Float(0.1), min: Some(0.0), max: Some(1.0), soft_min: None, soft_max: None, subtype: Some("FACTOR"), unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "texture_resolution", kind: PropertyKind::Float, name: "Viewport Texture Resolution", description: "Scale factor for texture resolution used by viewport rendering", default: DefaultValue::Float(1.0), min: Some(1e-05), max: Some(1.0), soft_min: None, soft_max: None, subtype: Some("FACTOR"), unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "texture_resolution_render", kind: PropertyKind::Float, name: "Render Texture Resolution", description: "Scale factor for texture resolution used by final rendering", default: DefaultValue::Float(1.0), min: Some(1e-05), max: Some(1.0), soft_min: None, soft_max: None, subtype: Some("FACTOR"), unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "texture_limit", kind: PropertyKind::Enum, name: "Viewport Texture Limit", description: "Limit texture size used by viewport rendering", default: DefaultValue::Str("OFF"), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: ENUM_TEXTURE_LIMIT, items_ref: Some("enum_texture_limit"), type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "texture_limit_render", kind: PropertyKind::Enum, name: "Render Texture Limit", description: "Limit texture size used by final rendering", default: DefaultValue::Str("OFF"), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: ENUM_TEXTURE_LIMIT, items_ref: Some("enum_texture_limit"), type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "use_fast_gi", kind: PropertyKind::Bool, name: "Fast GI Approximation", description: "Approximate diffuse indirect light with background tinted ambient occlusion. This provides fast alternative to full global illumination, for interactive viewport rendering or final renders with reduced quality", default: DefaultValue::Bool(false), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "fast_gi_method", kind: PropertyKind::Enum, name: "Fast GI Method", description: "Fast GI approximation method", default: DefaultValue::Str("REPLACE"), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: ENUM_FAST_GI_METHOD, items_ref: Some("enum_fast_gi_method"), type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "ao_bounces", kind: PropertyKind::Int, name: "AO Bounces", description: "After this number of light bounces, use approximate global illumination. 0 disables this feature", default: DefaultValue::Int(1), min: Some(0.0), max: Some(1024.0), soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "ao_bounces_render", kind: PropertyKind::Int, name: "AO Bounces Render", description: "After this number of light bounces, use approximate global illumination. 0 disables this feature", default: DefaultValue::Int(1), min: Some(0.0), max: Some(1024.0), soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "use_auto_tile", kind: PropertyKind::Bool, name: "Auto Tile", description: "Deprecated, tiling is always enabled", default: DefaultValue::Bool(true), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "tile_size", kind: PropertyKind::Int, name: "Tile Size", description: "Render high resolution images in tiles of this size, to reduce memory usage. Tiles are cached to disk while rendering to save memory", default: DefaultValue::Int(2048), min: Some(8.0), max: Some(8192.0), soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "debug_use_cpu_avx2", kind: PropertyKind::Bool, name: "AVX2", description: "", default: DefaultValue::Bool(true), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "debug_use_cpu_sse42", kind: PropertyKind::Bool, name: "SSE42", description: "", default: DefaultValue::Bool(true), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "debug_bvh_layout", kind: PropertyKind::Enum, name: "BVH Layout", description: "", default: DefaultValue::Str("EMBREE"), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: ENUM_BVH_LAYOUTS, items_ref: Some("enum_bvh_layouts"), type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "debug_use_cuda_adaptive_compile", kind: PropertyKind::Bool, name: "Adaptive Compile", description: "Compile the Cycles GPU kernel with only the feature set required for the current scene", default: DefaultValue::Bool(false), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "debug_use_optix_debug", kind: PropertyKind::Bool, name: "OptiX Module Debug", description: "Load OptiX module in debug mode: lower logging verbosity level, enable validations, and lower optimization level", default: DefaultValue::Bool(false), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "debug_use_hip_adaptive_compile", kind: PropertyKind::Bool, name: "Adaptive Compile", description: "Compile the Cycles GPU kernel with only the feature set required for the current scene", default: DefaultValue::Bool(false), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "debug_use_metal_adaptive_compile", kind: PropertyKind::Bool, name: "Adaptive Compile", description: "Compile the Cycles GPU kernel with only the feature set required for the current scene", default: DefaultValue::Bool(false), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "debug_use_texture_cache_eviction", kind: PropertyKind::Bool, name: "Cache Eviction", description: "Evict unused tiles from the texture cache to free up memory", default: DefaultValue::Bool(true), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderSettings", attr: "debug_texture_cache_preserve_unused", kind: PropertyKind::Int, name: "Preserve Unused MB", description: "Preserve unused texture cache data, up to this amount of memory", default: DefaultValue::Int(0), min: Some(0.0), max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesMaterialSettings", attr: "emission_sampling", kind: PropertyKind::Enum, name: "Emission Sampling", description: "Sampling strategy for emissive surfaces", default: DefaultValue::Str("AUTO"), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: ENUM_EMISSION_SAMPLING, items_ref: Some("enum_emission_sampling"), type_ref: None, callback: None, translation_context: Some("i18n_contexts.id_light") },
    PropertySpec { owner: "CyclesMaterialSettings", attr: "use_bump_map_correction", kind: PropertyKind::Bool, name: "Bump Map Correction", description: "Apply corrections to solve shadow terminator artifacts caused by bump mapping", default: DefaultValue::Bool(true), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesMaterialSettings", attr: "volume_sampling", kind: PropertyKind::Enum, name: "Volume Sampling", description: "Sampling method to use for volumes", default: DefaultValue::Str("MULTIPLE_IMPORTANCE"), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: ENUM_VOLUME_SAMPLING, items_ref: Some("enum_volume_sampling"), type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesMaterialSettings", attr: "volume_interpolation", kind: PropertyKind::Enum, name: "Volume Interpolation", description: "Interpolation method to use for smoke/fire volumes", default: DefaultValue::Str("LINEAR"), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: ENUM_VOLUME_INTERPOLATION, items_ref: Some("enum_volume_interpolation"), type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesMaterialSettings", attr: "volume_step_rate", kind: PropertyKind::Float, name: "Step Rate", description: "Scale the distance between volume shader samples when rendering the volume (lower values give more accurate and detailed results, but also increased render time)", default: DefaultValue::Float(1.0), min: Some(0.001), max: Some(1000.0), soft_min: Some(0.1), soft_max: Some(10.0), subtype: None, unit: None, precision: Some(4), step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesLightSettings", attr: "max_bounces", kind: PropertyKind::Int, name: "Max Bounces", description: "Maximum number of bounces the light will contribute to the render", default: DefaultValue::Int(1024), min: Some(0.0), max: Some(1024.0), soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesLightSettings", attr: "use_multiple_importance_sampling", kind: PropertyKind::Bool, name: "Multiple Importance Sample", description: "Use multiple importance sampling for the light, reduces noise for area lights and sharp glossy materials", default: DefaultValue::Bool(true), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesLightSettings", attr: "is_portal", kind: PropertyKind::Bool, name: "Is Portal", description: "Use this area light to guide sampling of the background, note that this will make the light invisible", default: DefaultValue::Bool(false), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesLightSettings", attr: "is_caustics_light", kind: PropertyKind::Bool, name: "Shadow Caustics", description: "Generate approximate caustics in shadows of refractive surfaces. Lights, caster and receiver objects must have shadow caustics options set to enable this", default: DefaultValue::Bool(false), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesWorldSettings", attr: "is_caustics_light", kind: PropertyKind::Bool, name: "Shadow Caustics", description: "Generate approximate caustics in shadows of refractive surfaces. Lights, caster and receiver objects must have shadow caustics options set to enable this", default: DefaultValue::Bool(false), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesWorldSettings", attr: "sampling_method", kind: PropertyKind::Enum, name: "Sampling Method", description: "How to sample the background light", default: DefaultValue::Str("AUTOMATIC"), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: ENUM_WORLD_MIS, items_ref: Some("enum_world_mis"), type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesWorldSettings", attr: "sample_map_resolution", kind: PropertyKind::Int, name: "Map Resolution", description: "Importance map size is resolution x resolution/2; higher values potentially produce less noise, at the cost of memory and speed", default: DefaultValue::Int(1024), min: Some(4.0), max: Some(8192.0), soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesWorldSettings", attr: "max_bounces", kind: PropertyKind::Int, name: "Max Bounces", description: "Maximum number of bounces the background light will contribute to the render", default: DefaultValue::Int(1024), min: Some(0.0), max: Some(1024.0), soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesWorldSettings", attr: "volume_sampling", kind: PropertyKind::Enum, name: "Volume Sampling", description: "Sampling method to use for volumes", default: DefaultValue::Str("EQUIANGULAR"), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: ENUM_VOLUME_SAMPLING, items_ref: Some("enum_volume_sampling"), type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesWorldSettings", attr: "volume_interpolation", kind: PropertyKind::Enum, name: "Volume Interpolation", description: "Interpolation method to use for volumes", default: DefaultValue::Str("LINEAR"), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: ENUM_VOLUME_INTERPOLATION, items_ref: Some("enum_volume_interpolation"), type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesWorldSettings", attr: "volume_step_size", kind: PropertyKind::Float, name: "Step Size", description: "Distance between volume shader samples when rendering the volume (lower values give more accurate and detailed results, but also increased render time)", default: DefaultValue::Float(1.0), min: Some(1e-07), max: Some(100000.0), soft_min: Some(0.1), soft_max: Some(100.0), subtype: None, unit: None, precision: Some(4), step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesWorldSettings", attr: "use_shadows", kind: PropertyKind::Bool, name: "Shadows", description: "Enable shadow casting from the world", default: DefaultValue::Bool(true), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesVisibilitySettings", attr: "camera", kind: PropertyKind::Bool, name: "Camera", description: "World visibility for camera rays", default: DefaultValue::Bool(true), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: Some("update:update_world"), translation_context: None },
    PropertySpec { owner: "CyclesVisibilitySettings", attr: "diffuse", kind: PropertyKind::Bool, name: "Diffuse", description: "World visibility for diffuse reflection rays", default: DefaultValue::Bool(true), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: Some("update:update_world"), translation_context: None },
    PropertySpec { owner: "CyclesVisibilitySettings", attr: "glossy", kind: PropertyKind::Bool, name: "Glossy", description: "World visibility for glossy reflection rays", default: DefaultValue::Bool(true), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: Some("update:update_world"), translation_context: None },
    PropertySpec { owner: "CyclesVisibilitySettings", attr: "transmission", kind: PropertyKind::Bool, name: "Transmission", description: "World visibility for transmission rays", default: DefaultValue::Bool(true), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: Some("update:update_world"), translation_context: None },
    PropertySpec { owner: "CyclesVisibilitySettings", attr: "shadow", kind: PropertyKind::Bool, name: "Shadow", description: "World visibility for shadow rays", default: DefaultValue::Bool(true), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: Some("update:update_world"), translation_context: None },
    PropertySpec { owner: "CyclesVisibilitySettings", attr: "scatter", kind: PropertyKind::Bool, name: "Volume Scatter", description: "World visibility for volume scatter rays", default: DefaultValue::Bool(true), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: Some("update:update_world"), translation_context: None },
    PropertySpec { owner: "CyclesObjectSettings", attr: "use_motion_blur", kind: PropertyKind::Bool, name: "Use Motion Blur", description: "Use motion blur for this object", default: DefaultValue::Bool(true), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesObjectSettings", attr: "use_deform_motion", kind: PropertyKind::Bool, name: "Use Deformation Motion", description: "Use deformation motion blur for this object", default: DefaultValue::Bool(true), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesObjectSettings", attr: "motion_steps", kind: PropertyKind::Int, name: "Motion Steps", description: "Control accuracy of motion blur, more steps gives more memory usage (actual number of steps is 2^(steps - 1))", default: DefaultValue::Int(1), min: Some(1.0), max: Some(7.0), soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesObjectSettings", attr: "use_camera_cull", kind: PropertyKind::Bool, name: "Use Camera Cull", description: "Allow this object and its duplicators to be culled by camera space culling", default: DefaultValue::Bool(false), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesObjectSettings", attr: "use_distance_cull", kind: PropertyKind::Bool, name: "Use Distance Cull", description: "Allow this object and its duplicators to be culled by distance from camera", default: DefaultValue::Bool(false), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesObjectSettings", attr: "shadow_terminator_offset", kind: PropertyKind::Float, name: "Shadow Terminator Shading Offset", description: "Push the shadow terminator towards the light to hide artifacts on low poly geometry", default: DefaultValue::Float(0.0), min: Some(0.0), max: Some(1.0), soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesObjectSettings", attr: "shadow_terminator_geometry_offset", kind: PropertyKind::Float, name: "Shadow Terminator Geometry Offset", description: "Offset rays from the surface to reduce shadow terminator artifact on low poly geometry. Only affects triangles at grazing angles to light", default: DefaultValue::Float(0.1), min: Some(0.0), max: Some(1.0), soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesObjectSettings", attr: "ao_distance", kind: PropertyKind::Float, name: "AO Distance", description: "AO distance used for approximate global illumination (0 means use world setting)", default: DefaultValue::Float(0.0), min: Some(0.0), max: None, soft_min: None, soft_max: None, subtype: Some("DISTANCE"), unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesObjectSettings", attr: "is_caustics_caster", kind: PropertyKind::Bool, name: "Cast Shadow Caustics", description: "With refractive materials, generate approximate caustics in shadows of this object. Up to 10 bounces inside this object are taken into account. Lights, caster and receiver objects must have shadow caustics options set to enable this", default: DefaultValue::Bool(false), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesObjectSettings", attr: "is_caustics_receiver", kind: PropertyKind::Bool, name: "Receive Shadow Caustics", description: "Receive approximate caustics from refractive materials in shadows on this object. Lights, caster and receiver objects must have shadow caustics options set to enable this", default: DefaultValue::Bool(false), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesCurveRenderSettings", attr: "shape", kind: PropertyKind::Enum, name: "Shape", description: "Form of curves", default: DefaultValue::Str("RIBBONS"), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: ENUM_CURVE_SHAPE, items_ref: Some("enum_curve_shape"), type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesCurveRenderSettings", attr: "subdivisions", kind: PropertyKind::Int, name: "Subdivisions", description: "Number of subdivisions used in Cardinal curve intersection (power of 2)", default: DefaultValue::Int(2), min: Some(0.0), max: Some(24.0), soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesRenderLayerSettings", attr: "pass_debug_sample_count", kind: PropertyKind::Bool, name: "Debug Sample Count", description: "Number of samples per pixel taken, divided by the maximum number of samples. To analyze adaptive sampling", default: DefaultValue::Bool(false), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: Some("update:update_render_passes"), translation_context: None },
    PropertySpec { owner: "CyclesRenderLayerSettings", attr: "pass_render_time", kind: PropertyKind::Bool, name: "Render Time", description: "Reports time per pixel in milliseconds. Supported only on CPU render devices", default: DefaultValue::Bool(false), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: Some("update:update_render_passes"), translation_context: None },
    PropertySpec { owner: "CyclesRenderLayerSettings", attr: "use_pass_volume_direct", kind: PropertyKind::Bool, name: "Volume Direct", description: "Deliver direct volumetric scattering pass", default: DefaultValue::Bool(false), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: Some("update:update_render_passes"), translation_context: None },
    PropertySpec { owner: "CyclesRenderLayerSettings", attr: "use_pass_volume_indirect", kind: PropertyKind::Bool, name: "Volume Indirect", description: "Deliver indirect volumetric scattering pass", default: DefaultValue::Bool(false), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: Some("update:update_render_passes"), translation_context: None },
    PropertySpec { owner: "CyclesRenderLayerSettings", attr: "use_pass_volume_scatter", kind: PropertyKind::Bool, name: "Volume Scatter", description: "Contribution of paths that scattered in the volume at the primary ray", default: DefaultValue::Bool(false), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: Some("update:update_render_passes"), translation_context: None },
    PropertySpec { owner: "CyclesRenderLayerSettings", attr: "use_pass_volume_transmit", kind: PropertyKind::Bool, name: "Volume Transmit", description: "Contribution of paths that transmitted through the volume at the primary ray", default: DefaultValue::Bool(false), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: Some("update:update_render_passes"), translation_context: None },
    PropertySpec { owner: "CyclesRenderLayerSettings", attr: "use_pass_volume_majorant", kind: PropertyKind::Bool, name: "Volume Majorant", description: "Majorant transmittance of the volume", default: DefaultValue::Bool(false), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: Some("update:update_render_passes"), translation_context: None },
    PropertySpec { owner: "CyclesRenderLayerSettings", attr: "use_pass_shadow_catcher", kind: PropertyKind::Bool, name: "Shadow Catcher", description: "Pass containing shadows and light which is to be multiplied into backdrop", default: DefaultValue::Bool(false), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: Some("update:update_render_passes"), translation_context: None },
    PropertySpec { owner: "CyclesRenderLayerSettings", attr: "use_denoising", kind: PropertyKind::Bool, name: "Use Denoising", description: "Denoise the rendered image", default: DefaultValue::Bool(true), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: Some("update:update_render_passes"), translation_context: None },
    PropertySpec { owner: "CyclesRenderLayerSettings", attr: "denoising_store_passes", kind: PropertyKind::Bool, name: "Store Denoising Passes", description: "Store the denoising feature passes and the noisy image. The passes adapt to the denoiser selected for rendering", default: DefaultValue::Bool(false), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: Some("update:update_render_passes"), translation_context: None },
    PropertySpec { owner: "CyclesRenderLayerSettings", attr: "denoising_store_motion_passes", kind: PropertyKind::Bool, name: "Store Denoising Motion Passes", description: "Store the denoising motion passes, for temporal denoisers", default: DefaultValue::Bool(false), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: Some("update:update_render_passes"), translation_context: None },
    PropertySpec { owner: "CyclesRenderLayerSettings", attr: "denoising_pass_follow_reflections", kind: PropertyKind::Bool, name: "Denoising Pass Reflections", description: "Follow reflections for the denoising feature passes", default: DefaultValue::Bool(true), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: Some("update:update_render_passes"), translation_context: None },
    PropertySpec { owner: "CyclesRenderLayerSettings", attr: "denoising_pass_use_albedo_roughness_weighting", kind: PropertyKind::Bool, name: "Denoising Pass Albedo Roughness Weighting", description: "Use roughness-based weighting of the albedo for the denoising feature passes", default: DefaultValue::Bool(true), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: Some("update:update_render_passes"), translation_context: None },
    PropertySpec { owner: "CyclesDeviceSettings", attr: "id", kind: PropertyKind::String, name: "ID", description: "Unique identifier of the device", default: DefaultValue::None, min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesDeviceSettings", attr: "name", kind: PropertyKind::String, name: "Name", description: "Name of the device", default: DefaultValue::None, min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesDeviceSettings", attr: "use", kind: PropertyKind::Bool, name: "Use", description: "Use device for rendering", default: DefaultValue::Bool(true), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesDeviceSettings", attr: "type", kind: PropertyKind::Enum, name: "Type", description: "", default: DefaultValue::Str("CUDA"), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: ENUM_DEVICE_TYPE, items_ref: Some("enum_device_type"), type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesPreferences", attr: "compute_device_type", kind: PropertyKind::Enum, name: "Compute Device Type", description: "Device to use for computation (rendering with Cycles)", default: DefaultValue::Expr("CyclesPreferences.default_device()"), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: Some("CyclesPreferences.get_device_types"), type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesPreferences", attr: "devices", kind: PropertyKind::Collection, name: "", description: "", default: DefaultValue::None, min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: Some("CyclesDeviceSettings"), callback: None, translation_context: None },
    PropertySpec { owner: "CyclesPreferences", attr: "peer_memory", kind: PropertyKind::Bool, name: "Distribute memory across devices", description: "Make more room for large scenes to fit by distributing memory across interconnected devices (e.g. via NVLink) rather than duplicating it", default: DefaultValue::Bool(false), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesPreferences", attr: "metalrt", kind: PropertyKind::Enum, name: "MetalRT", description: "MetalRT for ray tracing uses less memory for scenes which use curves extensively, and can give better performance in specific cases", default: DefaultValue::Str("AUTO"), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: ITEMS_CYCLESPREFERENCES_METALRT, items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesPreferences", attr: "use_hiprt", kind: PropertyKind::Bool, name: "HIP RT", description: "HIP RT enables AMD hardware ray tracing on RDNA2 and above", default: DefaultValue::Bool(true), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesPreferences", attr: "use_oneapirt", kind: PropertyKind::Bool, name: "Embree on GPU", description: "Embree on GPU enables the use of hardware ray tracing on Intel GPUs, providing better overall performance", default: DefaultValue::Bool(true), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesPreferences", attr: "kernel_optimization_level", kind: PropertyKind::Enum, name: "Kernel Optimization", description: "Kernels can be optimized based on scene content. Optimized kernels are requested at the start of a render. If optimized kernels are not available, rendering will proceed using generic kernels until the optimized set is available in the cache. This can result in additional CPU usage for a brief time (tens of seconds)", default: DefaultValue::Str("FULL"), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: ITEMS_CYCLESPREFERENCES_KERNEL_OPTIMIZATION_LEVEL, items_ref: None, type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesView3DShadingSettings", attr: "render_pass", kind: PropertyKind::Enum, name: "Render Pass", description: "Render pass to show in the 3D Viewport", default: DefaultValue::Str("COMBINED"), min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: Some("enum_view3d_shading_render_pass + enum_view3d_debug_render_pass if use_debug else enum_view3d_shading_render_pass"), type_ref: None, callback: None, translation_context: None },
    PropertySpec { owner: "CyclesView3DShadingSettings", attr: "show_active_pixels", kind: PropertyKind::Bool, name: "Show Active Pixels", description: "When using adaptive sampling highlight pixels which are being sampled", default: DefaultValue::None, min: None, max: None, soft_min: None, soft_max: None, subtype: None, unit: None, precision: None, step: None, items: &[], items_ref: None, type_ref: None, callback: None, translation_context: None },
];

pub const ATTACHMENTS: &[Attachment] = &[
    Attachment { host: "Scene", attr: "cycles", settings_class: "CyclesRenderSettings", name: "Cycles Render Settings", description: "Cycles render settings" },
    Attachment { host: "Camera", attr: "cycles_custom", settings_class: "CyclesCustomCameraSettings", name: "Cycles Custom Camera Settings", description: "Parameters for custom (OSL-based) cameras" },
    Attachment { host: "Material", attr: "cycles", settings_class: "CyclesMaterialSettings", name: "Cycles Material Settings", description: "Cycles material settings" },
    Attachment { host: "Light", attr: "cycles", settings_class: "CyclesLightSettings", name: "Cycles Light Settings", description: "Cycles light settings" },
    Attachment { host: "World", attr: "cycles", settings_class: "CyclesWorldSettings", name: "Cycles World Settings", description: "Cycles world settings" },
    Attachment { host: "World", attr: "cycles_visibility", settings_class: "CyclesVisibilitySettings", name: "Cycles Visibility Settings", description: "Cycles visibility settings" },
    Attachment { host: "Mesh", attr: "cycles", settings_class: "CyclesMeshSettings", name: "Cycles Mesh Settings", description: "Cycles mesh settings" },
    Attachment { host: "Curve", attr: "cycles", settings_class: "CyclesMeshSettings", name: "Cycles Mesh Settings", description: "Cycles mesh settings" },
    Attachment { host: "MetaBall", attr: "cycles", settings_class: "CyclesMeshSettings", name: "Cycles Mesh Settings", description: "Cycles mesh settings" },
    Attachment { host: "Object", attr: "cycles", settings_class: "CyclesObjectSettings", name: "Cycles Object Settings", description: "Cycles object settings" },
    Attachment { host: "Scene", attr: "cycles_curves", settings_class: "CyclesCurveRenderSettings", name: "Cycles Curves Rendering Settings", description: "Cycles curves rendering settings" },
    Attachment { host: "ViewLayer", attr: "cycles", settings_class: "CyclesRenderLayerSettings", name: "Cycles ViewLayer Settings", description: "Cycles ViewLayer Settings" },
    Attachment { host: "View3DShading", attr: "cycles", settings_class: "CyclesView3DShadingSettings", name: "Cycles Settings", description: "" },
];

pub fn properties_of(owner: &str) -> impl Iterator<Item = &'static PropertySpec> + '_ {
    PROPERTIES.iter().filter(move |p| p.owner == owner)
}
pub fn property(owner: &str, attr: &str) -> Option<&'static PropertySpec> {
    PROPERTIES.iter().find(|p| p.owner == owner && p.attr == attr)
}

/// Classes registered by module `register()`, in order. Note the
/// unregister order differs (visibility/mesh swapped); both preserved.
pub const REGISTER_ORDER: &[&str] = &[
    "CyclesRenderSettings", "CyclesCustomCameraSettings", "CyclesMaterialSettings",
    "CyclesLightSettings", "CyclesWorldSettings", "CyclesVisibilitySettings",
    "CyclesMeshSettings", "CyclesObjectSettings", "CyclesCurveRenderSettings",
    "CyclesDeviceSettings", "CyclesPreferences", "CyclesRenderLayerSettings",
    "CyclesView3DShadingSettings",
];
pub const UNREGISTER_ORDER: &[&str] = &[
    "CyclesRenderSettings", "CyclesCustomCameraSettings", "CyclesMaterialSettings",
    "CyclesLightSettings", "CyclesWorldSettings", "CyclesMeshSettings",
    "CyclesObjectSettings", "CyclesVisibilitySettings", "CyclesCurveRenderSettings",
    "CyclesDeviceSettings", "CyclesPreferences", "CyclesRenderLayerSettings",
    "CyclesView3DShadingSettings",
];

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Registration {
    pub classes: Vec<&'static str>,
    pub attachments: Vec<Attachment>,
}
pub fn register() -> Registration {
    Registration { classes: REGISTER_ORDER.to_vec(), attachments: ATTACHMENTS.to_vec() }
}
pub fn unregister(reg: &mut Registration) {
    // Host attributes are deleted by each settings class; the module
    // itself only unregisters classes (View3DShading.cycles included
    // via its class, upstream leaves the pointer to class teardown).
    reg.attachments.clear();
    reg.classes.retain(|c| !UNREGISTER_ORDER.contains(c));
}

// ---- Dynamic enum callbacks -------------------------------------------

#[derive(Clone, Copy, Debug, Default)]
pub struct EnumContext {
    pub use_debug: bool,
    pub with_openimagedenoise: bool,
    pub with_dlss: bool,
    pub has_cuda_devices: bool,
    pub has_optix_devices: bool,
    pub context_present: bool,
}

pub fn enum_sampling_pattern(ctx: &EnumContext) -> Vec<EnumItem> {
    let mut items = vec![item("AUTOMATIC", "Automatic",
        "Use a blue-noise sampling pattern, which optimizes the frequency distribution of noise, for random sampling. For viewport rendering, optimize first sample quality for interactive preview", 5)];
    if ctx.use_debug {
        items.extend([
            item("SOBOL_BURLEY", "Sobol-Burley", "Use on-the-fly computed Owen-scrambled Sobol for random sampling", 0),
            item("TABULATED_SOBOL", "Tabulated Sobol", "Use pre-computed tables of Owen-scrambled Sobol for random sampling", 1),
            item("BLUE_NOISE", "Blue-Noise (pure)", "Use a blue-noise pattern, which optimizes the frequency distribution of noise, for random sampling", 2),
            item("BLUE_NOISE_FIRST", "Blue-Noise (first)", "Use a blue-noise pattern for the first sample, then use Tabulated Sobol for the remaining samples, for random sampling", 3),
            item("BLUE_NOISE_ROUND", "Blue-Noise (round)", "Use a blue-noise sequence with a length rounded up to the next power of 2, for random sampling", 4),
        ]);
    } else {
        items.extend([
            item("TABULATED_SOBOL", "Classic", "Use pre-computed tables of Owen-scrambled Sobol for random sampling", 1),
            item("BLUE_NOISE", "Blue-Noise", "Use a blue-noise pattern, which optimizes the frequency distribution of noise, for random sampling", 2),
        ]);
    }
    items
}

pub fn enum_openimagedenoise_denoiser(ctx: &EnumContext) -> Vec<EnumItem> {
    if ctx.with_openimagedenoise {
        vec![item("OPENIMAGEDENOISE", "OpenImageDenoise", "Use Intel OpenImageDenoise AI denoiser", 4)]
    } else { Vec::new() }
}
pub fn enum_dlss_denoiser(ctx: &EnumContext) -> Vec<EnumItem> {
    if ctx.with_dlss && (!ctx.context_present || ctx.has_cuda_devices) {
        vec![item("DLSS", "DLSS", "Use NVIDIA DLSS Ray Reconstruction", 8)]
    } else { Vec::new() }
}
pub fn enum_optix_denoiser(ctx: &EnumContext) -> Vec<EnumItem> {
    if !ctx.context_present || ctx.has_optix_devices {
        vec![item("OPTIX", "OptiX",
            "Use the OptiX AI denoiser with GPU acceleration, only available on NVIDIA GPUs when configured in the system tab in the user preferences", 2)]
    } else { Vec::new() }
}
pub fn enum_preview_denoiser(ctx: &EnumContext) -> Vec<EnumItem> {
    let optix = enum_optix_denoiser(ctx);
    let oidn = enum_openimagedenoise_denoiser(ctx);
    let dlss = enum_dlss_denoiser(ctx);
    let mut items = if !optix.is_empty() || !oidn.is_empty() || !dlss.is_empty() {
        vec![item("AUTO", "Automatic",
            "Use GPU accelerated denoising if supported, for the best performance. Prefer OpenImageDenoise over OptiX", 0)]
    } else {
        vec![item("AUTO", "None", "Blender was compiled without a viewport denoiser", 0)]
    };
    items.extend(optix); items.extend(oidn); items.extend(dlss);
    items
}
pub fn enum_denoiser(ctx: &EnumContext) -> Vec<EnumItem> {
    let mut items = enum_optix_denoiser(ctx);
    items.extend(enum_openimagedenoise_denoiser(ctx));
    items
}

/// View3D shading pass items; debug passes appended only in debug UI.
/// (Upstream evaluates this once at class definition time.)
pub fn view3d_shading_items(use_debug: bool) -> Vec<EnumItem> {
    let mut items = ENUM_VIEW3D_SHADING_RENDER_PASS.to_vec();
    if use_debug { items.extend_from_slice(ENUM_VIEW3D_DEBUG_RENDER_PASS); }
    items
}

// ---- Update callbacks, as events for the host to perform --------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UpdateEvent {
    UpdateRenderPasses,
    UpdateRenderEngine,
    /// Force depsgraph update via world tag (add-on props do not).
    TagWorldUpdate,
    /// Deprecated preview_pause setter: warns, returns value unchanged.
    PreviewPauseDeprecated,
    /// `_devices_update_callback`: `_cycles.debug_flags_update(scene)`.
    DebugFlagsUpdate,
}
pub const PREVIEW_PAUSE_DEPRECATION: &str =
    "'CyclesRenderSettings.preview_pause' has no effect anymore and will be removed in a future version, use RegionView3D.pause_render instead";
pub fn set_transform_preview_pause<T>(value: T) -> (T, UpdateEvent) {
    (value, UpdateEvent::PreviewPauseDeprecated)
}
pub fn update_event(callback: &str) -> Option<UpdateEvent> {
    match callback {
        "update:update_render_passes" => Some(UpdateEvent::UpdateRenderPasses),
        "update:update_render_engine" => Some(UpdateEvent::UpdateRenderEngine),
        "update:update_world" => Some(UpdateEvent::TagWorldUpdate),
        "set_transform:set_transform_preview_pause" => Some(UpdateEvent::PreviewPauseDeprecated),
        "update:_devices_update_callback" => Some(UpdateEvent::DebugFlagsUpdate),
        _ => None,
    }
}

// ---- CyclesPreferences device logic -----------------------------------

/// A device as reported by `_cycles.available_devices(type)`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AvailableDevice {
    pub id: String,
    pub name: String,
    pub device_type: String,
    pub has_execution_optimization: bool,
    pub meets_driver_requirement: bool,
    pub has_openimagedenoise: bool,
    pub has_dlss: bool,
    pub has_optix_denoiser: bool,
    pub has_peer_memory: bool,
    pub use_hardware_raytracing: bool,
}

/// Saved preference entry (`CyclesDeviceSettings`) plus runtime slots.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceEntry {
    pub id: String,
    pub name: String,
    pub use_device: bool,
    pub device_type: String,
    pub is_optimized: bool,
    pub meets_driver_requirement: bool,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct DeviceTypeSupport {
    pub cuda: bool, pub optix: bool, pub hip: bool,
    pub metal: bool, pub oneapi: bool, pub hiprt: bool,
}

#[derive(Clone, Debug)]
pub struct CyclesPreferences {
    pub compute_device_type: String,
    pub devices: Vec<DeviceEntry>,
    pub peer_memory: bool,
    pub metalrt: String,
    pub use_hiprt: bool,
    pub use_oneapirt: bool,
    pub kernel_optimization_level: String,
}

impl Default for CyclesPreferences {
    fn default() -> Self {
        Self { compute_device_type: String::new(), devices: Vec::new(),
            peer_memory: false, metalrt: "AUTO".into(), use_hiprt: true,
            use_oneapirt: true, kernel_optimization_level: "FULL".into() }
    }
}

impl CyclesPreferences {
    /// Enum number of the default compute device: Metal (5) on Apple
    /// Silicon, otherwise None (0).
    pub fn default_device(system: &str, machine: &str) -> i32 {
        if system == "Darwin" && machine == "arm64" { 5 } else { 0 }
    }

    pub fn get_device_types(support: DeviceTypeSupport) -> Vec<EnumItem> {
        let mut list = vec![item("NONE", "None", "Do not use compute device", 0)];
        if support.cuda { list.push(item("CUDA", "CUDA", "Use CUDA for GPU acceleration", 1)); }
        if support.optix { list.push(item("OPTIX", "OptiX", "Use OptiX for GPU acceleration", 3)); }
        if support.hip { list.push(item("HIP", "HIP", "Use HIP for GPU acceleration", 4)); }
        if support.metal { list.push(item("METAL", "Metal", "Use Metal for GPU acceleration", 5)); }
        if support.oneapi { list.push(item("ONEAPI", "oneAPI", "Use oneAPI for GPU acceleration", 6)); }
        list
    }

    pub fn find_existing_device_entry(&self, device: &AvailableDevice) -> Option<usize> {
        self.devices.iter().position(|e| e.id == device.id && e.device_type == device.device_type)
    }

    pub fn update_device_entries(&mut self, device_list: &[AvailableDevice]) {
        for device in device_list {
            if !matches!(device.device_type.as_str(),
                "CUDA" | "OPTIX" | "CPU" | "HIP" | "METAL" | "ONEAPI") { continue; }
            match self.find_existing_device_entry(device) {
                None => self.devices.push(DeviceEntry {
                    id: device.id.clone(), name: device.name.clone(),
                    use_device: device.device_type != "CPU",
                    device_type: device.device_type.clone(),
                    is_optimized: false, meets_driver_requirement: true,
                }),
                Some(i) => {
                    if self.devices[i].name != device.name {
                        self.devices[i].name = device.name.clone();
                    }
                }
            }
        }
    }

    /// Entries to display for a compute type: matching GPUs first, then
    /// CPU entries appended when any GPU exists and type is not CPU.
    /// Returns indices into `self.devices`.
    pub fn get_devices_for_type(&mut self, compute_device_type: &str,
                                device_list: &[AvailableDevice]) -> Vec<usize> {
        self.update_device_entries(device_list);
        let mut devices = Vec::new();
        let mut cpu_devices = Vec::new();
        for device in device_list {
            let Some(i) = self.find_existing_device_entry(device) else { continue };
            self.devices[i].is_optimized = device.has_execution_optimization;
            self.devices[i].meets_driver_requirement = device.meets_driver_requirement;
            if self.devices[i].device_type == compute_device_type { devices.push(i); }
            else if self.devices[i].device_type == "CPU" { cpu_devices.push(i); }
        }
        if !devices.is_empty() && compute_device_type != "CPU" {
            devices.extend(cpu_devices);
        }
        devices
    }

    pub const REFRESH_DEVICE_TYPES: [&'static str; 5] =
        ["CUDA", "OPTIX", "HIP", "METAL", "ONEAPI"];

    pub fn get_compute_device_type(&self) -> &str {
        if self.compute_device_type.is_empty() { "NONE" } else { &self.compute_device_type }
    }

    fn used_entry(&self, device: &AvailableDevice) -> bool {
        self.devices.iter().any(|d| d.use_device && d.id == device.id)
    }

    pub fn get_num_gpu_devices(&self, device_list: &[AvailableDevice]) -> usize {
        let compute = self.get_compute_device_type();
        if compute == "NONE" { return 0; }
        device_list.iter()
            .filter(|d| d.device_type == compute && d.meets_driver_requirement)
            .filter(|d| self.used_entry(d)).count()
    }

    /// NOTE: upstream skips devices *of* the compute type here, so this
    /// reports an enabled non-compute-type (e.g. CPU) device alongside.
    pub fn has_multi_device(&self, device_list: &[AvailableDevice]) -> bool {
        let compute = self.get_compute_device_type();
        if compute == "NONE" { return false; }
        device_list.iter()
            .filter(|d| d.device_type != compute && d.meets_driver_requirement)
            .any(|d| self.used_entry(d))
    }

    pub fn has_active_device(&self, device_list: &[AvailableDevice]) -> bool {
        self.get_num_gpu_devices(device_list) > 0
    }

    fn has_gpu_with(&self, device_list: &[AvailableDevice],
                    support: impl Fn(&AvailableDevice) -> bool) -> bool {
        if self.get_compute_device_type() == "NONE" { return false; }
        device_list.iter()
            .filter(|d| d.device_type != "CPU" && d.meets_driver_requirement && support(d))
            .any(|d| self.find_existing_device_entry(d)
                .is_some_and(|i| self.devices[i].use_device))
    }
    pub fn has_oidn_gpu_devices(&self, l: &[AvailableDevice]) -> bool {
        self.has_gpu_with(l, |d| d.has_openimagedenoise)
    }
    pub fn has_dlss_gpu_devices(&self, l: &[AvailableDevice]) -> bool {
        self.has_gpu_with(l, |d| d.has_dlss)
    }
    pub fn has_optixdenoiser_gpu_devices(&self, l: &[AvailableDevice]) -> bool {
        self.get_compute_device_type() == "OPTIX"
            && self.has_gpu_with(l, |d| d.has_optix_denoiser)
    }

    pub fn format_device_name(name: &str) -> String {
        name.replace("(TM)", "\u{2122}").replace("(tm)", "\u{2122}")
            .replace("(R)", "\u{00ae}").replace("(C)", "\u{00a9}")
    }
}

/// Minimum driver versions shown in the preferences UI.
pub mod driver_requirements {
    pub const OPTIX: &str = "580";
    pub const CUDA: &str = "580";
    pub const HIP_ADRENALIN: &str = "24.9.1";
    pub const HIP_PRO: &str = "24.Q4";
    pub const HIP_LINUX: &str = "24.30";
    pub const ROCM: &str = "6.3";
    pub const ONEAPI_WINDOWS: &str = "XX.X.101.8306";
    pub const ONEAPI_LINUX: &str = "XX.XX.37435.3";
    pub const NVIDIA_COMPUTE_CAPABILITY: &str = "5.0";
    pub const MACOS: &str = "13.0";
}

/// Requirement label lines when no compatible GPU is found, by type and
/// platform (`win`/`linux`/`darwin` prefix logic as upstream).
pub fn no_gpu_labels(device_type: &str, platform: &str) -> Vec<String> {
    use driver_requirements as r;
    let mut labels = vec!["No compatible GPUs found for Cycles".to_string()];
    match device_type {
        "CUDA" => labels.extend([
            format!("Requires NVIDIA GPU with compute capability {}", r::NVIDIA_COMPUTE_CAPABILITY),
            format!("and NVIDIA driver version {} or newer", r::CUDA)]),
        "OPTIX" => labels.extend([
            format!("Requires NVIDIA GPU with compute capability {}", r::NVIDIA_COMPUTE_CAPABILITY),
            format!("and NVIDIA driver version {} or newer", r::OPTIX)]),
        "HIP" if platform.starts_with("win") => labels.extend([
            "Requires AMD GPU with RDNA architecture".into(),
            format!("and AMD Adrenalin driver {} or newer", r::HIP_ADRENALIN),
            format!("or AMD Radeon Pro {} driver or newer", r::HIP_PRO)]),
        "HIP" if platform.starts_with("linux") => labels.extend([
            "Requires AMD GPU with RDNA architecture".into(),
            format!("and ROCm HIP Runtime {} or newer", r::ROCM),
            format!("or AMD driver version {} or newer", r::HIP_LINUX)]),
        "ONEAPI" if platform.starts_with("win") => labels.extend([
            CyclesPreferences::format_device_name("Requires Intel(R) Arc(TM) GPUs or newer Intel(R) Graphics"),
            format!("with Windows driver version {} or newer", r::ONEAPI_WINDOWS)]),
        "ONEAPI" if platform.starts_with("linux") => labels.extend([
            CyclesPreferences::format_device_name("Requires Intel(R) Arc(TM) GPUs or newer Intel(R) Graphics"),
            "  - intel-level-zero-gpu or intel-compute-runtime version".into(),
            format!("    {} or newer", r::ONEAPI_LINUX),
            "  - oneAPI Level-Zero Loader".into()]),
        "METAL" => labels.push(
            format!("Requires Apple Silicon with macOS {} or newer", r::MACOS)),
        _ => {}
    }
    labels
}

/// Detail line under a device that fails the driver requirement.
pub fn driver_detail(device_type: &str, platform: &str) -> String {
    use driver_requirements as r;
    match device_type {
        "CUDA" => format!("Requires NVIDIA driver version {} or newer", r::CUDA),
        "OPTIX" => format!("Requires NVIDIA driver version {} or newer", r::OPTIX),
        "HIP" if platform.starts_with("win") => format!(
            "Requires AMD Adrenalin driver {} or newer, or AMD Radeon Pro {} driver or newer",
            r::HIP_ADRENALIN, r::HIP_PRO),
        "HIP" if platform.starts_with("linux") => format!(
            "Requires ROCm HIP Runtime {} or newer, or AMD driver version {} or newer",
            r::ROCM, r::HIP_LINUX),
        "ONEAPI" if platform.starts_with("win") => format!(
            "Requires Windows driver version {} or newer", r::ONEAPI_WINDOWS),
        "ONEAPI" if platform.starts_with("linux") => format!(
            "Requires intel-level-zero-gpu or intel-compute-runtime version {} or newer",
            r::ONEAPI_LINUX),
        _ => "Driver upgrade required".into(),
    }
}

/// One row of the device list UI.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceRow {
    pub label: String,
    pub active: bool,
    pub detail: Option<String>,
}

pub fn device_rows(prefs: &CyclesPreferences, entries: &[DeviceEntry],
                   device_type: &str, platform: &str) -> Vec<DeviceRow> {
    let mut rows = Vec::new();
    let mut has_usable_gpu = false;
    for device in entries {
        let mut name = CyclesPreferences::format_device_name(&device.name);
        if !device.is_optimized { name += " (Unoptimized Performance)"; }
        if !device.meets_driver_requirement {
            name += " (Disabled)";
            rows.push(DeviceRow { label: name, active: false,
                detail: Some(driver_detail(&device.device_type, platform)) });
        } else {
            let mut active = true;
            if device.device_type != "CPU" {
                if device.use_device { has_usable_gpu = true; }
            } else if !has_usable_gpu {
                // CPU supplements GPU rendering; grey out with no GPU on.
                active = false;
            }
            let _ = (prefs, device_type);
            rows.push(DeviceRow { label: name, active, detail: None });
        }
    }
    rows
}

/// Which extra preference rows `draw_impl` shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DrawImpl {
    pub show_devices: bool,
    pub show_peer_memory: bool,
    pub show_kernel_optimization: bool,
    pub show_metalrt: bool,
    pub metalrt_active: bool,
    pub show_use_hiprt: bool,
    pub hiprt_active: bool,
    pub show_use_oneapirt: bool,
    pub oneapirt_active: bool,
}

pub fn draw_impl(prefs: &CyclesPreferences, devices: &[AvailableDevice],
                 machine: &str, with_embree_gpu: bool) -> DrawImpl {
    let compute = prefs.get_compute_device_type();
    if compute == "NONE" { return DrawImpl::default(); }
    let mut has_peer_memory = false;
    let mut has_enabled_rt = false;
    let mut has_disabled_rt = false;
    for device in devices {
        let used = prefs.find_existing_device_entry(device)
            .is_some_and(|i| prefs.devices[i].use_device);
        if !used || device.device_type != compute || !device.meets_driver_requirement {
            continue;
        }
        if device.has_peer_memory { has_peer_memory = true; }
        if device.use_hardware_raytracing { has_enabled_rt = true; }
        else { has_disabled_rt = true; }
    }
    // Any device without RT support disables it for all.
    let has_hardware_rt = has_enabled_rt && !has_disabled_rt;
    let mut out = DrawImpl { show_devices: true, show_peer_memory: has_peer_memory,
        ..DrawImpl::default() };
    if compute == "METAL" && machine == "arm64" {
        out.show_kernel_optimization = true;
        out.show_metalrt = true;
        out.metalrt_active = has_hardware_rt;
    }
    if compute == "HIP" {
        out.show_use_hiprt = true;
        out.hiprt_active = has_hardware_rt;
    } else if compute == "ONEAPI" && with_embree_gpu {
        out.show_use_oneapirt = true;
        out.oneapirt_active = has_hardware_rt;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    fn avail(id: &str, ty: &str) -> AvailableDevice {
        AvailableDevice { id: id.into(), name: id.into(), device_type: ty.into(),
            has_execution_optimization: true, meets_driver_requirement: true,
            has_openimagedenoise: true, has_dlss: false, has_optix_denoiser: true,
            has_peer_memory: false, use_hardware_raytracing: true }
    }
    #[test]
    fn tables_complete_and_defaults_valid() {
        assert_eq!(CLASSES.len(), 13);
        assert!(PROPERTIES.len() > 160);
        assert_eq!(ATTACHMENTS.len(), 13);
        assert!(PROPERTIES.iter().all(|p| p.enum_default_valid()));
        assert!(property("CyclesRenderSettings", "samples").is_some());
        assert!(property("CyclesPreferences", "compute_device_type").is_some());
    }
    #[test]
    fn dynamic_enums() {
        let ctx = EnumContext { context_present: true, has_optix_devices: true,
            with_openimagedenoise: true, ..Default::default() };
        assert_eq!(enum_sampling_pattern(&ctx).len(), 3);
        assert_eq!(enum_sampling_pattern(&EnumContext { use_debug: true, ..ctx }).len(), 6);
        assert_eq!(enum_preview_denoiser(&ctx)[0].label, "Automatic");
        assert_eq!(enum_denoiser(&ctx).len(), 2);
    }
    #[test]
    fn device_preference_logic() {
        let mut prefs = CyclesPreferences { compute_device_type: "CUDA".into(),
            ..Default::default() };
        let list = vec![avail("gpu0", "CUDA"), avail("cpu", "CPU")];
        let shown = prefs.get_devices_for_type("CUDA", &list);
        assert_eq!(shown.len(), 2);
        assert!(prefs.devices[shown[0]].use_device);
        assert!(!prefs.devices[shown[1]].use_device);
        assert_eq!(prefs.get_num_gpu_devices(&list), 1);
        assert!(prefs.has_active_device(&list));
        assert!(prefs.has_oidn_gpu_devices(&list));
        assert_eq!(CyclesPreferences::default_device("Darwin", "arm64"), 5);
        assert_eq!(CyclesPreferences::default_device("Linux", "x86_64"), 0);
    }
    #[test]
    fn registration_roundtrip() {
        let mut reg = register();
        assert_eq!(reg.classes.len(), 13);
        unregister(&mut reg);
        assert!(reg.classes.is_empty() && reg.attachments.is_empty());
    }
}
