//! Rust port of upstream Blender file `source/blender/gpu/GPU_shader_builtin.hh`.
//! Upstream commit: 7d892b4e. Builtin shader catalogue and config variants.
//! Backend/device calls are recorded as actions over CPU stand-ins;
//! no GL/Vulkan/Metal call is issued. Original behaviour reimplemented
//! in own words; no copied upstream code. Written, unverified (no build).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/GPU_shader_builtin.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 209;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: builtin shader compilation and cache omitted; descriptors recorded";

/// Builtin shaders in upstream order; the descriptor name for each is
/// available through `descriptor_name`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum BuiltinShader {
    #[default]
    Text = 0,
    KeyframeShape = 1,
    SimpleLighting = 2,
    ImageRectColor2d = 3,
    ImageDesaturateColor2d = 4,
    IconMulti = 5,
    Checker2d = 6,
    DiagStripes2d = 7,
    LineDashedUniformColor3d = 8,
    ImageOverlaysMerge2d = 9,
    ImageOverlaysStereoMerge2d = 10,
    ImageShuffleColor2d = 11,
    GpencilStroke = 12,
    AreaBorders2d = 13,
    RoundedCornerMask2d = 14,
    WidgetBase2d = 15,
    WidgetBaseInst2d = 16,
    WidgetShadow2d = 17,
    NodeSocket2d = 18,
    NodeSocketInst2d = 19,
    Nodelink2d = 20,
    PointVaryingSizeVaryingColor3d = 21,
    PointUniformSizeUniformColorAa2d = 22,
    PointUniformSizeUniformColorAa3d = 23,
    PointUniformSizeUniformColorOutlineAa2d = 24,
    ClippedUniformColor3d = 25,
    PolylineClippedUniformColor3d = 26,
    SequencerStrips = 27,
    SequencerThumbs = 28,
    SequencerScopeRaster = 29,
    SequencerScopeResolve = 30,
    SequencerZebra = 31,
    UpdateMipmapsUnorm8_2d = 32,
    UpdateMipmapsUnorm8Layered2d = 33,
    UpdateMipmapsUnorm8888_2d = 34,
    UpdateMipmapsUnorm8888Layered2d = 35,
    UpdateMipmapsSfloat16_2d = 36,
    UpdateMipmapsSfloat16Layered2d = 37,
    UpdateMipmapsSfloat16161616_2d = 38,
    UpdateMipmapsSfloat16161616Layered2d = 39,
    UpdateMipmapsSfloat32_2d = 40,
    UpdateMipmapsSfloat32Layered2d = 41,
    UpdateMipmapsSfloat32323232_2d = 42,
    UpdateMipmapsSfloat32323232Layered2d = 43,
    UpdateMipmapsSrgba8888_2d = 44,
    UpdateMipmapsSrgba8888Layered2d = 45,
    FlatColor3d = 46,
    PolylineFlatColor3d = 47,
    PointFlatColor3d = 48,
    SmoothColor3d = 49,
    PolylineSmoothColor3d = 50,
    UniformColor3d = 51,
    PolylineUniformColor3d = 52,
    PointUniformColor3d = 53,
    Image3d = 54,
    ImageSceneLinearToRec709Srgb3d = 55,
    ImageColor3d = 56,
    ImageColorSceneLinearToRec709Srgb3d = 57,
}
pub const BUILTIN_SHADER_LEN: usize = 58;
pub const BUILTIN_NAMES: [&str; BUILTIN_SHADER_LEN] = [
    "Text",
    "KeyframeShape",
    "SimpleLighting",
    "ImageRectColor2d",
    "ImageDesaturateColor2d",
    "IconMulti",
    "Checker2d",
    "DiagStripes2d",
    "LineDashedUniformColor3d",
    "ImageOverlaysMerge2d",
    "ImageOverlaysStereoMerge2d",
    "ImageShuffleColor2d",
    "GpencilStroke",
    "AreaBorders2d",
    "RoundedCornerMask2d",
    "WidgetBase2d",
    "WidgetBaseInst2d",
    "WidgetShadow2d",
    "NodeSocket2d",
    "NodeSocketInst2d",
    "Nodelink2d",
    "PointVaryingSizeVaryingColor3d",
    "PointUniformSizeUniformColorAa2d",
    "PointUniformSizeUniformColorAa3d",
    "PointUniformSizeUniformColorOutlineAa2d",
    "ClippedUniformColor3d",
    "PolylineClippedUniformColor3d",
    "SequencerStrips",
    "SequencerThumbs",
    "SequencerScopeRaster",
    "SequencerScopeResolve",
    "SequencerZebra",
    "UpdateMipmapsUnorm8_2d",
    "UpdateMipmapsUnorm8Layered2d",
    "UpdateMipmapsUnorm8888_2d",
    "UpdateMipmapsUnorm8888Layered2d",
    "UpdateMipmapsSfloat16_2d",
    "UpdateMipmapsSfloat16Layered2d",
    "UpdateMipmapsSfloat16161616_2d",
    "UpdateMipmapsSfloat16161616Layered2d",
    "UpdateMipmapsSfloat32_2d",
    "UpdateMipmapsSfloat32Layered2d",
    "UpdateMipmapsSfloat32323232_2d",
    "UpdateMipmapsSfloat32323232Layered2d",
    "UpdateMipmapsSrgba8888_2d",
    "UpdateMipmapsSrgba8888Layered2d",
    "FlatColor3d",
    "PolylineFlatColor3d",
    "PointFlatColor3d",
    "SmoothColor3d",
    "PolylineSmoothColor3d",
    "UniformColor3d",
    "PolylineUniformColor3d",
    "PointUniformColor3d",
    "Image3d",
    "ImageSceneLinearToRec709Srgb3d",
    "ImageColor3d",
    "ImageColorSceneLinearToRec709Srgb3d",
];
impl BuiltinShader {
    pub fn descriptor_name(self) -> &'static str {
        BUILTIN_NAMES[self as usize]
    }
    pub fn from_index(index: u32) -> Option<Self> {
        if (index as usize) < BUILTIN_SHADER_LEN {
            // Discriminants are dense from 0; rebuild via the name table
            // length check above and a match-free transmute-free path:
            // iterate is avoided by trusting the dense repr through
            // `from_name` on the indexed name.
            Self::from_name(BUILTIN_NAMES[index as usize])
        } else {
            None
        }
    }
    pub fn from_name(name: &str) -> Option<Self> {
        BUILTIN_NAMES.iter().position(|n| *n == name)
            .map(|i| ALL_BUILTINS[i])
    }
    pub fn is_mipmap_update(self) -> bool {
        self.descriptor_name().starts_with("UpdateMipmaps")
    }
    pub fn is_2d(self) -> bool { self.descriptor_name().contains("2d") }
}

pub const ALL_BUILTINS: [BuiltinShader; BUILTIN_SHADER_LEN] = [
    BuiltinShader::Text,
    BuiltinShader::KeyframeShape,
    BuiltinShader::SimpleLighting,
    BuiltinShader::ImageRectColor2d,
    BuiltinShader::ImageDesaturateColor2d,
    BuiltinShader::IconMulti,
    BuiltinShader::Checker2d,
    BuiltinShader::DiagStripes2d,
    BuiltinShader::LineDashedUniformColor3d,
    BuiltinShader::ImageOverlaysMerge2d,
    BuiltinShader::ImageOverlaysStereoMerge2d,
    BuiltinShader::ImageShuffleColor2d,
    BuiltinShader::GpencilStroke,
    BuiltinShader::AreaBorders2d,
    BuiltinShader::RoundedCornerMask2d,
    BuiltinShader::WidgetBase2d,
    BuiltinShader::WidgetBaseInst2d,
    BuiltinShader::WidgetShadow2d,
    BuiltinShader::NodeSocket2d,
    BuiltinShader::NodeSocketInst2d,
    BuiltinShader::Nodelink2d,
    BuiltinShader::PointVaryingSizeVaryingColor3d,
    BuiltinShader::PointUniformSizeUniformColorAa2d,
    BuiltinShader::PointUniformSizeUniformColorAa3d,
    BuiltinShader::PointUniformSizeUniformColorOutlineAa2d,
    BuiltinShader::ClippedUniformColor3d,
    BuiltinShader::PolylineClippedUniformColor3d,
    BuiltinShader::SequencerStrips,
    BuiltinShader::SequencerThumbs,
    BuiltinShader::SequencerScopeRaster,
    BuiltinShader::SequencerScopeResolve,
    BuiltinShader::SequencerZebra,
    BuiltinShader::UpdateMipmapsUnorm8_2d,
    BuiltinShader::UpdateMipmapsUnorm8Layered2d,
    BuiltinShader::UpdateMipmapsUnorm8888_2d,
    BuiltinShader::UpdateMipmapsUnorm8888Layered2d,
    BuiltinShader::UpdateMipmapsSfloat16_2d,
    BuiltinShader::UpdateMipmapsSfloat16Layered2d,
    BuiltinShader::UpdateMipmapsSfloat16161616_2d,
    BuiltinShader::UpdateMipmapsSfloat16161616Layered2d,
    BuiltinShader::UpdateMipmapsSfloat32_2d,
    BuiltinShader::UpdateMipmapsSfloat32Layered2d,
    BuiltinShader::UpdateMipmapsSfloat32323232_2d,
    BuiltinShader::UpdateMipmapsSfloat32323232Layered2d,
    BuiltinShader::UpdateMipmapsSrgba8888_2d,
    BuiltinShader::UpdateMipmapsSrgba8888Layered2d,
    BuiltinShader::FlatColor3d,
    BuiltinShader::PolylineFlatColor3d,
    BuiltinShader::PointFlatColor3d,
    BuiltinShader::SmoothColor3d,
    BuiltinShader::PolylineSmoothColor3d,
    BuiltinShader::UniformColor3d,
    BuiltinShader::PolylineUniformColor3d,
    BuiltinShader::PointUniformColor3d,
    BuiltinShader::Image3d,
    BuiltinShader::ImageSceneLinearToRec709Srgb3d,
    BuiltinShader::ImageColor3d,
    BuiltinShader::ImageColorSceneLinearToRec709Srgb3d,
];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u32)]
pub enum ShaderConfig {
    #[default]
    Default = 0, Clipped = 1,
}
pub const SHADER_CONFIG_LEN: usize = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ShaderId(pub u32);

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BuiltinAction {
    Get { shader: BuiltinShader, config: ShaderConfig },
    WarmUp,
    FreeAll,
}

/// Cache of builtin shader handles keyed by (shader, config).
#[derive(Clone, Debug, Default)]
pub struct BuiltinShaderCache {
    pub entries: Vec<((BuiltinShader, ShaderConfig), ShaderId)>,
    next_id: u32,
    pub actions: Vec<BuiltinAction>,
}
impl BuiltinShaderCache {
    pub fn new() -> Self { Self { next_id: 1, ..Self::default() } }
    pub fn get_with_config(&mut self, shader: BuiltinShader,
                           config: ShaderConfig) -> ShaderId {
        self.actions.push(BuiltinAction::Get { shader, config });
        if let Some((_, id)) = self.entries.iter()
            .find(|(key, _)| *key == (shader, config)) {
            return *id;
        }
        let id = ShaderId(self.next_id);
        self.next_id += 1;
        self.entries.push(((shader, config), id));
        id
    }
    pub fn get(&mut self, shader: BuiltinShader) -> ShaderId {
        self.get_with_config(shader, ShaderConfig::Default)
    }
    /// Pre-compile every builtin in the default config.
    pub fn warm_up(&mut self) {
        self.actions.push(BuiltinAction::WarmUp);
        for shader in ALL_BUILTINS {
            self.get(shader);
        }
    }
    pub fn free_all(&mut self) {
        self.entries.clear();
        self.actions.push(BuiltinAction::FreeAll);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn catalogue_and_cache() {
        assert_eq!(BUILTIN_SHADER_LEN, ALL_BUILTINS.len());
        assert_eq!(BuiltinShader::from_index(0), Some(BuiltinShader::Text));
        assert_eq!(BuiltinShader::from_index(9999), None);
        assert!(BuiltinShader::UpdateMipmapsUnorm8_2d.is_mipmap_update());
        let mut cache = BuiltinShaderCache::new();
        let a = cache.get(BuiltinShader::UniformColor3d);
        let b = cache.get(BuiltinShader::UniformColor3d);
        assert_eq!(a, b);
        let c = cache.get_with_config(BuiltinShader::UniformColor3d,
                                      ShaderConfig::Clipped);
        assert_ne!(a, c);
        cache.free_all();
        assert!(cache.entries.is_empty());
    }
}
