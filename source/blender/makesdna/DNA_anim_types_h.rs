// Rust port of `source/blender/makesdna/DNA_anim_types.h` (Blender makesdna DNA definitions).
//
// Data definitions only: struct field order, names, types, padding fields,
// default values and enum/flag values follow the original so layouts stay
// .blend-compatible on 64-bit. Pointers become owning `Option<Box<T>>`
// handles (raw pointers for `void *` / `char *`); flag enums with bitwise
// operators become transparent wrapper structs so combinations are valid
// values. Neighbour types used by value are duplicated locally; pointer-only
// neighbours are opaque handles. C++ defaulted copy/constructors from
// DNA_DEFINE_CXX_METHODS are covered by `Default`/`Clone` derives/impls.
// #![allow(non_camel_case_types, non_snake_case, dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_anim_types.h";
pub const ORIGINAL_LINES: usize = 803;
pub const STATUS: &str = "written-partial: FCurve methods not ported: rna_path, rna_path_parsed, rna_path_set, rna_path_set_move; NlaStrip methods not ported: runtime_get; static_assert not reproduced: std::is_same_v<decltype(ActionSlot::handle), decltype(AnimData::slot_handle)>; static_assert not reproduced: std::is_same_v<decltype(ActionSlot::handle), decltype(NlaStrip::action_slot_handle)>; static_assert not reproduced: std::is_same_v<decltype(ActionSlot::identifier), decltype(AnimData::last_slot_identifier)>";


/// Doubly-linked list head (first/last), as stored in .blend files.
#[derive(Debug, PartialEq)]
#[repr(C)]
pub struct ListBaseT<T> {
    pub first: Option<Box<T>>,
    pub last: *mut T,
}
impl<T> Default for ListBaseT<T> {
    fn default() -> Self { Self { first: None, last: core::ptr::null_mut() } }
}
impl<T: Clone> Clone for ListBaseT<T> {
    fn clone(&self) -> Self { Self { first: self.first.clone(), last: self.last } }
}
impl<T> ListBaseT<T> {
    pub fn is_empty(&self) -> bool { self.first.is_none() }
}

/// Opaque handle types: only ever referenced through pointers in
/// this file, so no layout is duplicated for them here.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct AssetMetaData { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct BezTriple { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct ExprPyLike_Parsed { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct IDOverrideLibrary { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct IDProperty { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct ID_Runtime { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct Library { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct LibraryWeakReference { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct LookupIndex { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct LookupKey { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct Member { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct bAction { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct bActionGroup { pub _opaque: [u8; 0] }

#[derive(Debug, Clone, PartialEq)]
pub enum Item { Member(Member), LookupIndex(LookupIndex), LookupKey(LookupKey) }
pub type ParsedRNAPathRef<'a> = &'a [Item];

/// `bke::FCurveRuntimeFlag` (`BKE_fcurve.hh`), flag set stored as `i8`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct FCurveRuntimeFlag(pub i8);
impl FCurveRuntimeFlag {
    pub const SKIP: Self = Self(1 << 0);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for FCurveRuntimeFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for FCurveRuntimeFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for FCurveRuntimeFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for FCurveRuntimeFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for FCurveRuntimeFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for FCurveRuntimeFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// `bke::FCurveRuntime` (`BKE_fcurve.hh`); only forward-declared in
/// `DNA_anim_types.h` and referenced through a pointer, so it is not
/// part of the DNA layout. `parsed_rna_path` is upstream
/// `std::optional<ParsedRNAPath<>>`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct FCurveRuntime {
    pub curval: f32,
    pub flag: FCurveRuntimeFlag,
    pub parsed_rna_path: Option<Vec<Item>>,
}

/// `bke::NlaStripRuntime` (`BKE_sound_types.hh`); only forward-declared
/// in `DNA_anim_types.h` and referenced through a pointer, so it is not
/// part of the DNA layout. Upstream `speaker_handle` is an
/// `AUD_SequenceEntry` (`std::shared_ptr<void>`); ownership lives in
/// the sound code, so a raw pointer stands in for it here.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct NlaStripRuntime {
    pub speaker_handle: *mut core::ffi::c_void,
}
impl Default for NlaStripRuntime {
    fn default() -> Self { Self { speaker_handle: core::ptr::null_mut() } }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug)]
#[repr(C)]
pub struct FModifier {
    pub next: Option<Box<FModifier>>,
    pub prev: Option<Box<FModifier>>,
    pub curve: Option<Box<FCurve>>,
    pub data: *mut core::ffi::c_void,
    pub name: [u8; 64],
    pub r#type: eFModifier_Types,
    pub flag: eFModifier_Flags,
    pub ui_expand_flag: i16,
    pub _pad: [u8; 6],
    pub influence: f32,
    pub sfra: f32,
    pub efra: f32,
    pub blendin: f32,
    pub blendout: f32,
}
impl Default for FModifier {
    fn default() -> Self {
        Self {
            next: None,
            prev: None,
            curve: None,
            data: core::ptr::null_mut(),
            name: core::array::from_fn(|_| 0),
            r#type: eFModifier_Types::FMODIFIER_TYPE_NULL,
            flag: eFModifier_Flags(0),
            ui_expand_flag: 0,
            _pad: core::array::from_fn(|_| 0),
            influence: 0.0,
            sfra: 0.0,
            efra: 0.0,
            blendin: 0.0,
            blendout: 0.0,
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct FMod_Generator {
    pub coefficients: Option<Box<f32>>,
    pub arraysize: u32,
    pub poly_order: i32,
    pub mode: eFMod_Generator_Modes,
    pub flag: eFMod_Generator_Flags,
}
impl Default for FMod_Generator {
    fn default() -> Self {
        Self {
            coefficients: None,
            arraysize: 0,
            poly_order: 0,
            mode: eFMod_Generator_Modes::FCM_GENERATOR_POLYNOMIAL,
            flag: eFMod_Generator_Flags::FCM_GENERATOR_ADDITIVE,
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct FMod_FunctionGenerator {
    pub amplitude: f32,
    pub phase_multiplier: f32,
    pub phase_offset: f32,
    pub value_offset: f32,
    pub r#type: eFMod_Generator_Functions,
    pub flag: eFMod_Generator_Flags,
}
impl Default for FMod_FunctionGenerator {
    fn default() -> Self {
        Self {
            amplitude: 0.0,
            phase_multiplier: 0.0,
            phase_offset: 0.0,
            value_offset: 0.0,
            r#type: eFMod_Generator_Functions::FCM_GENERATOR_FN_SIN,
            flag: eFMod_Generator_Flags::FCM_GENERATOR_ADDITIVE,
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct FCM_EnvelopeData {
    pub min: f32,
    pub max: f32,
    pub time: f32,
    pub f1: i16,
    pub f2: i16,
}
impl Default for FCM_EnvelopeData {
    fn default() -> Self {
        Self {
            min: 0.0,
            max: 0.0,
            time: 0.0,
            f1: 0,
            f2: 0,
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct FMod_Envelope {
    pub data: Option<Box<FCM_EnvelopeData>>,
    pub totvert: i32,
    pub midval: f32,
    pub min: f32,
    pub max: f32,
}
impl Default for FMod_Envelope {
    fn default() -> Self {
        Self {
            data: None,
            totvert: 0,
            midval: 0.0,
            min: 0.0,
            max: 0.0,
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct FMod_Cycles {
    pub before_mode: eFMod_Cycling_Modes,
    pub after_mode: eFMod_Cycling_Modes,
    pub before_cycles: i16,
    pub after_cycles: i16,
}
impl Default for FMod_Cycles {
    fn default() -> Self {
        Self {
            before_mode: eFMod_Cycling_Modes::FCM_EXTRAPOLATE_NONE,
            after_mode: eFMod_Cycling_Modes::FCM_EXTRAPOLATE_NONE,
            before_cycles: 0,
            after_cycles: 0,
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct FMod_Limits {
    pub rect: rctf,
    pub flag: eFMod_Limit_Flags,
    pub _pad: [u8; 4],
}
impl Default for FMod_Limits {
    fn default() -> Self {
        Self {
            rect: Default::default(),
            flag: eFMod_Limit_Flags::FCM_LIMIT_XMIN,
            _pad: core::array::from_fn(|_| 0),
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct FMod_Noise {
    pub size: f32,
    pub strength: f32,
    pub phase: f32,
    pub offset: f32,
    pub roughness: f32,
    pub lacunarity: f32,
    pub depth: i16,
    pub modification: eFMod_Noise_Modifications,
    pub legacy_noise: i8,
    pub _pad: [u8; 3],
}
impl Default for FMod_Noise {
    fn default() -> Self {
        Self {
            size: 0.0,
            strength: 0.0,
            phase: 0.0,
            offset: 0.0,
            roughness: 0.0,
            lacunarity: 0.0,
            depth: 0,
            modification: eFMod_Noise_Modifications::FCM_NOISE_MODIF_REPLACE,
            legacy_noise: 0,
            _pad: core::array::from_fn(|_| 0),
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct FMod_Stepped {
    pub step_size: f32,
    pub offset: f32,
    pub start_frame: f32,
    pub end_frame: f32,
    pub flag: eFMod_Stepped_Flags,
}
impl Default for FMod_Stepped {
    fn default() -> Self {
        Self {
            step_size: 0.0,
            offset: 0.0,
            start_frame: 0.0,
            end_frame: 0.0,
            flag: eFMod_Stepped_Flags::FCM_STEPPED_NO_BEFORE,
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct FMod_Smooth {
    pub sigma: f32,
    pub filter_width: i32,
}
impl Default for FMod_Smooth {
    fn default() -> Self {
        Self {
            sigma: 0.0,
            filter_width: 0,
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct DriverTarget {
    pub id: Option<Box<ID>>,
    pub rna_path: *mut core::ffi::c_char,
    pub pchan_name: [u8; 64],
    pub transChan: eDriverTarget_TransformChannels,
    pub rotation_mode: eDriverTarget_RotationMode,
    pub _pad: [u8; 5],
    pub flag: eDriverTarget_Flag,
    pub options: eDriverTarget_Options,
    pub idtype: i32,
    pub context_property: eDriverTarget_ContextProperty,
    pub fallback_value: f32,
}
impl Default for DriverTarget {
    fn default() -> Self {
        Self {
            id: None,
            rna_path: core::ptr::null_mut(),
            pchan_name: core::array::from_fn(|_| Default::default()),
            transChan: eDriverTarget_TransformChannels::DTAR_TRANSCHAN_LOCX,
            rotation_mode: eDriverTarget_RotationMode::DTAR_ROTMODE_AUTO,
            _pad: core::array::from_fn(|_| 0),
            flag: eDriverTarget_Flag(0),
            options: eDriverTarget_Options::DTAR_OPTION_USE_FALLBACK,
            idtype: 0,
            context_property: eDriverTarget_ContextProperty::DTAR_CONTEXT_PROPERTY_ACTIVE_SCENE,
            fallback_value: 0.0,
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct DriverVar {
    pub next: Option<Box<DriverVar>>,
    pub prev: Option<Box<DriverVar>>,
    pub name: [u8; 64],
    pub targets: [DriverTarget; 8],
    pub num_targets: i8,
    pub r#type: eDriverVar_Types,
    pub flag: eDriverVar_Flags,
    pub curval: f32,
}
impl Default for DriverVar {
    fn default() -> Self {
        Self {
            next: None,
            prev: None,
            name: core::array::from_fn(|_| 0),
            targets: core::array::from_fn(|_| Default::default()),
            num_targets: 0,
            r#type: eDriverVar_Types::DVAR_TYPE_SINGLE_PROP,
            flag: eDriverVar_Flags(0),
            curval: 0.0,
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug)]
#[repr(C)]
pub struct ChannelDriver {
    pub variables: ListBaseT<DriverVar>,
    pub expression: [u8; 256],
    pub expr_comp: *mut core::ffi::c_void,
    pub expr_simple: Option<Box<ExprPyLike_Parsed>>,
    pub curval: f32,
    pub influence: f32,
    pub r#type: eDriver_Types,
    pub flag: eDriver_Flags,
}
impl Default for ChannelDriver {
    fn default() -> Self {
        Self {
            variables: ListBaseT::default(),
            expression: core::array::from_fn(|_| Default::default()),
            expr_comp: core::ptr::null_mut(),
            expr_simple: None,
            curval: 0.0,
            influence: 0.0,
            r#type: eDriver_Types::DRIVER_TYPE_AVERAGE,
            flag: eDriver_Flags(0),
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct FPoint {
    pub vec: [f32; 2],
    pub flag: i32,
    pub _pad: [u8; 4],
}
impl Default for FPoint {
    fn default() -> Self {
        Self {
            vec: core::array::from_fn(|_| 0.0),
            flag: 0,
            _pad: core::array::from_fn(|_| 0),
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct FCurve {
    pub next: Option<Box<FCurve>>,
    pub prev: Option<Box<FCurve>>,
    pub grp: Option<Box<bActionGroup>>,
    pub driver: Option<Box<ChannelDriver>>,
    pub modifiers: ListBaseT<FModifier>,
    pub bezt: Option<Box<BezTriple>>,
    pub fpt: Option<Box<FPoint>>,
    pub totvert: u32,
    pub active_keyframe_index: i32,
    pub flag: eFCurve_Flags,
    pub extend: eFCurve_Extend,
    pub auto_smoothing: eFCurve_Smoothing,
    pub _pad: [u8; 5],
    pub local_view_bits: u16,
    pub array_index: i32,
    pub rna_path_ptr: *mut core::ffi::c_char,
    pub color_mode: eFCurve_Coloring,
    pub color: [f32; 3],
    pub prev_norm_factor: f32,
    pub prev_offset: f32,
    pub runtime: Option<Box<FCurveRuntime>>,
}
impl Default for FCurve {
    fn default() -> Self {
        Self {
            next: None,
            prev: None,
            grp: None,
            driver: None,
            modifiers: ListBaseT::default(),
            bezt: None,
            fpt: None,
            totvert: 0,
            active_keyframe_index: 0,
            flag: eFCurve_Flags(0),
            extend: eFCurve_Extend::FCURVE_EXTRAPOLATE_CONSTANT,
            auto_smoothing: eFCurve_Smoothing::FCURVE_SMOOTH_NONE,
            _pad: core::array::from_fn(|_| 0),
            local_view_bits: 0,
            array_index: 0,
            rna_path_ptr: core::ptr::null_mut(),
            color_mode: eFCurve_Coloring::FCURVE_COLOR_AUTO_RAINBOW,
            color: core::array::from_fn(|_| 0.0),
            prev_norm_factor: 0.0,
            prev_offset: 0.0,
            runtime: None,
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct NlaStrip {
    pub next: Option<Box<NlaStrip>>,
    pub prev: Option<Box<NlaStrip>>,
    pub strips: ListBaseT<NlaStrip>,
    pub act: Option<Box<bAction>>,
    pub action_slot_handle: i32,
    pub last_slot_identifier: [u8; 258],
    pub _pad0: [u8; 2],
    pub fcurves: ListBaseT<FCurve>,
    pub modifiers: ListBaseT<FModifier>,
    pub name: [u8; 64],
    pub influence: f32,
    pub strip_time: f32,
    pub start: f32,
    pub end: f32,
    pub actstart: f32,
    pub actend: f32,
    pub repeat: f32,
    pub scale: f32,
    pub blendin: f32,
    pub blendout: f32,
    pub blendmode: eNlaStrip_Blend_Mode,
    pub extendmode: eNlaStrip_Extrapolate_Mode,
    pub _pad1: [u8; 2],
    pub r#type: eNlaStrip_Type,
    pub flag: eNlaStrip_Flag,
    pub _pad2: [u8; 4],
    pub orig_strip: Option<Box<NlaStrip>>,
    pub runtime: Option<Box<NlaStripRuntime>>,
}
impl Default for NlaStrip {
    fn default() -> Self {
        Self {
            next: None,
            prev: None,
            strips: ListBaseT::default(),
            act: None,
            action_slot_handle: 0,
            last_slot_identifier: core::array::from_fn(|_| Default::default()),
            _pad0: core::array::from_fn(|_| 0),
            fcurves: ListBaseT::default(),
            modifiers: ListBaseT::default(),
            name: core::array::from_fn(|_| 0),
            influence: 0.0,
            strip_time: 0.0,
            start: 0.0,
            end: 0.0,
            actstart: 0.0,
            actend: 0.0,
            repeat: 0.0,
            scale: 0.0,
            blendin: 0.0,
            blendout: 0.0,
            blendmode: eNlaStrip_Blend_Mode::NLASTRIP_MODE_REPLACE,
            extendmode: eNlaStrip_Extrapolate_Mode::NLASTRIP_EXTEND_HOLD,
            _pad1: core::array::from_fn(|_| 0),
            r#type: eNlaStrip_Type::NLASTRIP_TYPE_CLIP,
            flag: eNlaStrip_Flag(0),
            _pad2: core::array::from_fn(|_| 0),
            orig_strip: None,
            runtime: None,
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct NlaTrack {
    pub next: Option<Box<NlaTrack>>,
    pub prev: Option<Box<NlaTrack>>,
    pub strips: ListBaseT<NlaStrip>,
    pub flag: eNlaTrack_Flag,
    pub index: i32,
    pub name: [u8; 64],
}
impl Default for NlaTrack {
    fn default() -> Self {
        Self {
            next: None,
            prev: None,
            strips: ListBaseT::default(),
            flag: eNlaTrack_Flag(0),
            index: 0,
            name: core::array::from_fn(|_| 0),
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct KS_Path {
    pub next: Option<Box<KS_Path>>,
    pub prev: Option<Box<KS_Path>>,
    pub id: Option<Box<ID>>,
    pub group: [u8; 64],
    pub idtype: i32,
    pub groupmode: eKSP_Grouping,
    pub flag: eKSP_Settings,
    pub rna_path: *mut core::ffi::c_char,
    pub array_index: i32,
    pub keyingflag: eInsertKeyFlags,
    pub keyingoverride: eInsertKeyFlags,
}
impl Default for KS_Path {
    fn default() -> Self {
        Self {
            next: None,
            prev: None,
            id: None,
            group: core::array::from_fn(|_| Default::default()),
            idtype: 0,
            groupmode: eKSP_Grouping::KSP_GROUP_NAMED,
            flag: eKSP_Settings(0),
            rna_path: core::ptr::null_mut(),
            array_index: 0,
            keyingflag: eInsertKeyFlags(0),
            keyingoverride: eInsertKeyFlags(0),
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct KeyingSet {
    pub next: Option<Box<KeyingSet>>,
    pub prev: Option<Box<KeyingSet>>,
    pub paths: ListBaseT<KS_Path>,
    pub idname: [u8; 64],
    pub name: [u8; 64],
    pub description: [u8; 1024],
    pub typeinfo: [u8; 64],
    pub active_path: i32,
    pub flag: eKS_Settings,
    pub keyingflag: eInsertKeyFlags,
    pub keyingoverride: eInsertKeyFlags,
    pub _pad: [u8; 6],
}
impl Default for KeyingSet {
    fn default() -> Self {
        Self {
            next: None,
            prev: None,
            paths: ListBaseT::default(),
            idname: core::array::from_fn(|_| Default::default()),
            name: core::array::from_fn(|_| 0),
            description: core::array::from_fn(|_| Default::default()),
            typeinfo: core::array::from_fn(|_| Default::default()),
            active_path: 0,
            flag: eKS_Settings(0),
            keyingflag: eInsertKeyFlags(0),
            keyingoverride: eInsertKeyFlags(0),
            _pad: core::array::from_fn(|_| 0),
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct AnimOverride {
    pub next: Option<Box<AnimOverride>>,
    pub prev: Option<Box<AnimOverride>>,
    pub rna_path: *mut core::ffi::c_char,
    pub array_index: i32,
    pub value: f32,
}
impl Default for AnimOverride {
    fn default() -> Self {
        Self {
            next: None,
            prev: None,
            rna_path: core::ptr::null_mut(),
            array_index: 0,
            value: 0.0,
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct AnimData {
    pub action: Option<Box<bAction>>,
    pub slot_handle: i32,
    pub last_slot_identifier: [u8; 258],
    pub _pad0: [u8; 2],
    pub tmpact: Option<Box<bAction>>,
    pub tmp_slot_handle: i32,
    pub tmp_last_slot_identifier: [u8; 258],
    pub _pad1: [u8; 2],
    pub nla_tracks: ListBaseT<NlaTrack>,
    pub act_track: Option<Box<NlaTrack>>,
    pub actstrip: Option<Box<NlaStrip>>,
    pub drivers: ListBaseT<FCurve>,
    pub overrides: ListBaseT<AnimOverride>,
    pub driver_array: Option<Box<Option<Box<FCurve>>>>,
    pub flag: eAnimData_Flag,
    pub act_blendmode: eNlaStrip_Blend_Mode,
    pub act_extendmode: eNlaStrip_Extrapolate_Mode,
    pub act_influence: f32,
    pub _pad2: [u8; 4],
}
impl Default for AnimData {
    fn default() -> Self {
        Self {
            action: None,
            slot_handle: 0,
            last_slot_identifier: core::array::from_fn(|_| Default::default()),
            _pad0: core::array::from_fn(|_| 0),
            tmpact: None,
            tmp_slot_handle: 0,
            tmp_last_slot_identifier: core::array::from_fn(|_| Default::default()),
            _pad1: core::array::from_fn(|_| 0),
            nla_tracks: ListBaseT::default(),
            act_track: None,
            actstrip: None,
            drivers: ListBaseT::default(),
            overrides: ListBaseT::default(),
            driver_array: None,
            flag: eAnimData_Flag(0),
            act_blendmode: eNlaStrip_Blend_Mode::NLASTRIP_MODE_REPLACE,
            act_extendmode: eNlaStrip_Extrapolate_Mode::NLASTRIP_EXTEND_HOLD,
            act_influence: 0.0,
            _pad2: core::array::from_fn(|_| 0),
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct IdAdtTemplate {
    pub id: ID,
    pub adt: Option<Box<AnimData>>,
}
impl Default for IdAdtTemplate {
    fn default() -> Self {
        Self {
            id: Default::default(),
            adt: None,
        }
    }
}

// ---- Duplicated neighbour types (used by value in this file) ----

// From DNA_anim_enums.h:
/// Enumeration stored as `i16` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i16)]
pub enum eFModifier_Types {
    FMODIFIER_TYPE_NULL = 0,
    FMODIFIER_TYPE_GENERATOR = 1,
    FMODIFIER_TYPE_FN_GENERATOR = 2,
    FMODIFIER_TYPE_ENVELOPE = 3,
    FMODIFIER_TYPE_CYCLES = 4,
    FMODIFIER_TYPE_NOISE = 5,
    FMODIFIER_TYPE_FILTER = 6,
    FMODIFIER_TYPE_PYTHON = 7,
    FMODIFIER_TYPE_LIMITS = 8,
    FMODIFIER_TYPE_STEPPED = 9,
    FMODIFIER_TYPE_SMOOTH = 10,
    FMODIFIER_NUM_TYPES = 11,
}
impl Default for eFModifier_Types { fn default() -> Self { Self::FMODIFIER_TYPE_NULL } }

// From DNA_anim_enums.h:
/// Flag set (originally an enum with bitwise operators); stored as `i16`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eFModifier_Flags(pub i16);
impl eFModifier_Flags {
    pub const FMODIFIER_FLAG_DISABLED: Self = Self(1);
    pub const FMODIFIER_FLAG_EXPANDED: Self = Self(2);
    pub const FMODIFIER_FLAG_ACTIVE: Self = Self(4);
    pub const FMODIFIER_FLAG_MUTED: Self = Self(8);
    pub const FMODIFIER_FLAG_RANGERESTRICT: Self = Self(16);
    pub const FMODIFIER_FLAG_USEINFLUENCE: Self = Self(32);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eFModifier_Flags { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eFModifier_Flags { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eFModifier_Flags { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eFModifier_Flags { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eFModifier_Flags { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eFModifier_Flags { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

// From DNA_anim_enums.h:
/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum eFMod_Generator_Modes {
    FCM_GENERATOR_POLYNOMIAL = 0,
    FCM_GENERATOR_POLYNOMIAL_FACTORISED = 1,
}
impl Default for eFMod_Generator_Modes { fn default() -> Self { Self::FCM_GENERATOR_POLYNOMIAL } }

// From DNA_anim_enums.h:
/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum eFMod_Generator_Flags {
    FCM_GENERATOR_ADDITIVE = 1,
}
impl Default for eFMod_Generator_Flags { fn default() -> Self { Self::FCM_GENERATOR_ADDITIVE } }

// From DNA_anim_enums.h:
/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum eFMod_Generator_Functions {
    FCM_GENERATOR_FN_SIN = 0,
    FCM_GENERATOR_FN_COS = 1,
    FCM_GENERATOR_FN_TAN = 2,
    FCM_GENERATOR_FN_SQRT = 3,
    FCM_GENERATOR_FN_LN = 4,
    FCM_GENERATOR_FN_SINC = 5,
}
impl Default for eFMod_Generator_Functions { fn default() -> Self { Self::FCM_GENERATOR_FN_SIN } }

// From DNA_anim_enums.h:
/// Enumeration stored as `i16` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i16)]
pub enum eFMod_Cycling_Modes {
    FCM_EXTRAPOLATE_NONE = 0,
    FCM_EXTRAPOLATE_CYCLIC = 1,
    FCM_EXTRAPOLATE_CYCLIC_OFFSET = 2,
    FCM_EXTRAPOLATE_MIRROR = 3,
}
impl Default for eFMod_Cycling_Modes { fn default() -> Self { Self::FCM_EXTRAPOLATE_NONE } }

// From DNA_vec_types.h:
/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct rctf {
    pub xmin: f32,
    pub xmax: f32,
    pub ymin: f32,
    pub ymax: f32,
}
impl Default for rctf {
    fn default() -> Self {
        Self {
            xmin: 0.0,
            xmax: 0.0,
            ymin: 0.0,
            ymax: 0.0,
        }
    }
}

// From DNA_anim_enums.h:
/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum eFMod_Limit_Flags {
    FCM_LIMIT_XMIN = 1,
    FCM_LIMIT_XMAX = 2,
    FCM_LIMIT_YMIN = 4,
    FCM_LIMIT_YMAX = 8,
}
impl Default for eFMod_Limit_Flags { fn default() -> Self { Self::FCM_LIMIT_XMIN } }

// From DNA_anim_enums.h:
/// Enumeration stored as `i16` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i16)]
pub enum eFMod_Noise_Modifications {
    FCM_NOISE_MODIF_REPLACE = 0,
    FCM_NOISE_MODIF_ADD = 1,
    FCM_NOISE_MODIF_SUBTRACT = 2,
    FCM_NOISE_MODIF_MULTIPLY = 3,
}
impl Default for eFMod_Noise_Modifications { fn default() -> Self { Self::FCM_NOISE_MODIF_REPLACE } }

// From DNA_anim_enums.h:
/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum eFMod_Stepped_Flags {
    FCM_STEPPED_NO_BEFORE = 1,
    FCM_STEPPED_NO_AFTER = 2,
}
impl Default for eFMod_Stepped_Flags { fn default() -> Self { Self::FCM_STEPPED_NO_BEFORE } }

// From DNA_anim_enums.h:
/// Enumeration stored as `i16` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i16)]
pub enum eDriverTarget_TransformChannels {
    DTAR_TRANSCHAN_LOCX = 0,
    DTAR_TRANSCHAN_LOCY = 1,
    DTAR_TRANSCHAN_LOCZ = 2,
    DTAR_TRANSCHAN_ROTX = 3,
    DTAR_TRANSCHAN_ROTY = 4,
    DTAR_TRANSCHAN_ROTZ = 5,
    DTAR_TRANSCHAN_SCALEX = 6,
    DTAR_TRANSCHAN_SCALEY = 7,
    DTAR_TRANSCHAN_SCALEZ = 8,
    DTAR_TRANSCHAN_SCALE_AVG = 9,
    DTAR_TRANSCHAN_ROTW = 10,
    MAX_DTAR_TRANSCHAN_TYPES = 11,
}
impl Default for eDriverTarget_TransformChannels { fn default() -> Self { Self::DTAR_TRANSCHAN_LOCX } }

// From DNA_anim_enums.h:
/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum eDriverTarget_RotationMode {
    DTAR_ROTMODE_AUTO = 0,
    DTAR_ROTMODE_EULER_XYZ = 1,
    DTAR_ROTMODE_EULER_XZY = 2,
    DTAR_ROTMODE_EULER_YXZ = 3,
    DTAR_ROTMODE_EULER_YZX = 4,
    DTAR_ROTMODE_EULER_ZXY = 5,
    DTAR_ROTMODE_EULER_ZYX = 6,
    DTAR_ROTMODE_QUATERNION = 7,
    DTAR_ROTMODE_SWING_TWIST_X = 8,
    DTAR_ROTMODE_SWING_TWIST_Y = 9,
    DTAR_ROTMODE_SWING_TWIST_Z = 10,
}
impl eDriverTarget_RotationMode {
    // C++ enum aliases (duplicate discriminants are not Rust variants).
    pub const DTAR_ROTMODE_EULER_MIN: Self = Self::DTAR_ROTMODE_EULER_XYZ;
    pub const DTAR_ROTMODE_EULER_MAX: Self = Self::DTAR_ROTMODE_EULER_ZYX;
}
impl Default for eDriverTarget_RotationMode { fn default() -> Self { Self::DTAR_ROTMODE_AUTO } }

// From DNA_anim_enums.h:
/// Flag set (originally an enum with bitwise operators); stored as `i16`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eDriverTarget_Flag(pub i16);
impl eDriverTarget_Flag {
    pub const DTAR_FLAG_STRUCT_REF: Self = Self(1);
    pub const DTAR_FLAG_ID_OB_ONLY: Self = Self(2);
    pub const DTAR_FLAG_LOCALSPACE: Self = Self(4);
    pub const DTAR_FLAG_LOCAL_CONSTS: Self = Self(8);
    pub const DTAR_FLAG_INVALID: Self = Self(16);
    pub const DTAR_FLAG_FALLBACK_USED: Self = Self(32);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eDriverTarget_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eDriverTarget_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eDriverTarget_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eDriverTarget_Flag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eDriverTarget_Flag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eDriverTarget_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

// From DNA_anim_enums.h:
/// Enumeration stored as `i16` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i16)]
pub enum eDriverTarget_Options {
    DTAR_OPTION_USE_FALLBACK = 1,
}
impl Default for eDriverTarget_Options { fn default() -> Self { Self::DTAR_OPTION_USE_FALLBACK } }

// From DNA_anim_enums.h:
/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum eDriverTarget_ContextProperty {
    DTAR_CONTEXT_PROPERTY_ACTIVE_SCENE = 0,
    DTAR_CONTEXT_PROPERTY_ACTIVE_VIEW_LAYER = 1,
}
impl Default for eDriverTarget_ContextProperty { fn default() -> Self { Self::DTAR_CONTEXT_PROPERTY_ACTIVE_SCENE } }

// From DNA_anim_enums.h:
/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum eDriverVar_Types {
    DVAR_TYPE_SINGLE_PROP = 0,
    DVAR_TYPE_ROT_DIFF = 1,
    DVAR_TYPE_LOC_DIFF = 2,
    DVAR_TYPE_TRANSFORM_CHAN = 3,
    DVAR_TYPE_CONTEXT_PROP = 4,
    MAX_DVAR_TYPES = 5,
}
impl Default for eDriverVar_Types { fn default() -> Self { Self::DVAR_TYPE_SINGLE_PROP } }

// From DNA_anim_enums.h:
/// Flag set (originally an enum with bitwise operators); stored as `i16`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eDriverVar_Flags(pub i16);
impl eDriverVar_Flags {
    pub const DVAR_FLAG_ERROR: Self = Self(1);
    pub const DVAR_FLAG_INVALID_NAME: Self = Self(2);
    pub const DVAR_FLAG_INVALID_START_NUM: Self = Self(4);
    pub const DVAR_FLAG_INVALID_START_CHAR: Self = Self(8);
    pub const DVAR_FLAG_INVALID_HAS_SPACE: Self = Self(16);
    pub const DVAR_FLAG_INVALID_HAS_DOT: Self = Self(32);
    pub const DVAR_FLAG_INVALID_HAS_SPECIAL: Self = Self(64);
    pub const DVAR_FLAG_INVALID_PY_KEYWORD: Self = Self(128);
    pub const DVAR_FLAG_INVALID_EMPTY: Self = Self(256);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eDriverVar_Flags { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eDriverVar_Flags { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eDriverVar_Flags { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eDriverVar_Flags { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eDriverVar_Flags { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eDriverVar_Flags { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

// From DNA_anim_enums.h:
/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum eDriver_Types {
    DRIVER_TYPE_AVERAGE = 0,
    DRIVER_TYPE_PYTHON = 1,
    DRIVER_TYPE_SUM = 2,
    DRIVER_TYPE_MIN = 3,
    DRIVER_TYPE_MAX = 4,
}
impl Default for eDriver_Types { fn default() -> Self { Self::DRIVER_TYPE_AVERAGE } }

// From DNA_anim_enums.h:
/// Flag set (originally an enum with bitwise operators); stored as `i32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eDriver_Flags(pub i32);
impl eDriver_Flags {
    pub const DRIVER_FLAG_INVALID: Self = Self(1);
    pub const DRIVER_FLAG_DEPRECATED: Self = Self(2);
    pub const DRIVER_FLAG_RECOMPILE: Self = Self(8);
    pub const DRIVER_FLAG_RENAMEVAR: Self = Self(16);
    pub const DRIVER_FLAG_PYTHON_BLOCKED: Self = Self(32);
    pub const DRIVER_FLAG_USE_SELF: Self = Self(64);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eDriver_Flags { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eDriver_Flags { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eDriver_Flags { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eDriver_Flags { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eDriver_Flags { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eDriver_Flags { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

// From DNA_anim_enums.h:
/// Flag set (originally an enum with bitwise operators); stored as `i16`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eFCurve_Flags(pub i16);
impl eFCurve_Flags {
    pub const FCURVE_VISIBLE: Self = Self(1);
    pub const FCURVE_SELECTED: Self = Self(2);
    pub const FCURVE_ACTIVE: Self = Self(4);
    pub const FCURVE_PROTECTED: Self = Self(8);
    pub const FCURVE_MUTED: Self = Self(16);
    pub const FCURVE_AUTO_HANDLES: Self = Self(32);
    pub const FCURVE_MOD_OFF: Self = Self(64);
    pub const FCURVE_DISABLED: Self = Self(1024);
    pub const FCURVE_INT_VALUES: Self = Self(2048);
    pub const FCURVE_DISCRETE_VALUES: Self = Self(4096);
    pub const FCURVE_TAGGED: Self = Self(4097);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eFCurve_Flags { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eFCurve_Flags { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eFCurve_Flags { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eFCurve_Flags { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eFCurve_Flags { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eFCurve_Flags { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

// From DNA_anim_enums.h:
/// Enumeration stored as `i16` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i16)]
pub enum eFCurve_Extend {
    FCURVE_EXTRAPOLATE_CONSTANT = 0,
    FCURVE_EXTRAPOLATE_LINEAR = 1,
}
impl Default for eFCurve_Extend { fn default() -> Self { Self::FCURVE_EXTRAPOLATE_CONSTANT } }

// From DNA_anim_enums.h:
/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum eFCurve_Smoothing {
    FCURVE_SMOOTH_NONE = 0,
    FCURVE_SMOOTH_CONT_ACCEL = 1,
}
impl Default for eFCurve_Smoothing { fn default() -> Self { Self::FCURVE_SMOOTH_NONE } }

// From DNA_anim_enums.h:
/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum eFCurve_Coloring {
    FCURVE_COLOR_AUTO_RAINBOW = 0,
    FCURVE_COLOR_AUTO_RGB = 1,
    FCURVE_COLOR_AUTO_YRGB = 3,
    FCURVE_COLOR_CUSTOM = 2,
}
impl Default for eFCurve_Coloring { fn default() -> Self { Self::FCURVE_COLOR_AUTO_RAINBOW } }

// From DNA_anim_enums.h:
/// Enumeration stored as `i16` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i16)]
pub enum eNlaStrip_Blend_Mode {
    NLASTRIP_MODE_REPLACE = 0,
    NLASTRIP_MODE_ADD = 1,
    NLASTRIP_MODE_SUBTRACT = 2,
    NLASTRIP_MODE_MULTIPLY = 3,
    NLASTRIP_MODE_COMBINE = 4,
}
impl Default for eNlaStrip_Blend_Mode { fn default() -> Self { Self::NLASTRIP_MODE_REPLACE } }

// From DNA_anim_enums.h:
/// Enumeration stored as `i16` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i16)]
pub enum eNlaStrip_Extrapolate_Mode {
    NLASTRIP_EXTEND_HOLD = 0,
    NLASTRIP_EXTEND_HOLD_FORWARD = 1,
    NLASTRIP_EXTEND_NOTHING = 2,
}
impl Default for eNlaStrip_Extrapolate_Mode { fn default() -> Self { Self::NLASTRIP_EXTEND_HOLD } }

// From DNA_anim_enums.h:
/// Enumeration stored as `i16` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i16)]
pub enum eNlaStrip_Type {
    NLASTRIP_TYPE_CLIP = 0,
    NLASTRIP_TYPE_TRANSITION = 1,
    NLASTRIP_TYPE_META = 2,
    NLASTRIP_TYPE_SOUND = 3,
}
impl Default for eNlaStrip_Type { fn default() -> Self { Self::NLASTRIP_TYPE_CLIP } }

// From DNA_anim_enums.h:
/// Flag set (originally an enum with bitwise operators); stored as `u32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eNlaStrip_Flag(pub u32);
impl eNlaStrip_Flag {
    pub const NLASTRIP_FLAG_ACTIVE: Self = Self(1);
    pub const NLASTRIP_FLAG_SELECT: Self = Self(2);
    pub const NLASTRIP_FLAG_TWEAKUSER: Self = Self(16);
    pub const NLASTRIP_FLAG_USR_INFLUENCE: Self = Self(32);
    pub const NLASTRIP_FLAG_USR_TIME: Self = Self(64);
    pub const NLASTRIP_FLAG_USR_TIME_CYCLIC: Self = Self(128);
    pub const NLASTRIP_FLAG_SYNC_LENGTH: Self = Self(512);
    pub const NLASTRIP_FLAG_AUTO_BLENDS: Self = Self(1024);
    pub const NLASTRIP_FLAG_REVERSE: Self = Self(2048);
    pub const NLASTRIP_FLAG_MUTED: Self = Self(4096);
    pub const NLASTRIP_FLAG_INVALID_LOCATION: Self = Self(268435456);
    pub const NLASTRIP_FLAG_NO_TIME_MAP: Self = Self(536870912);
    pub const NLASTRIP_FLAG_TEMP_META: Self = Self(1073741824);
    pub const NLASTRIP_FLAG_EDIT_TOUCHED: Self = Self(2147483648);
    pub const fn bits(self) -> u32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eNlaStrip_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eNlaStrip_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eNlaStrip_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eNlaStrip_Flag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eNlaStrip_Flag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eNlaStrip_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

// From DNA_anim_enums.h:
/// Flag set (originally an enum with bitwise operators); stored as `i32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eNlaTrack_Flag(pub i32);
impl eNlaTrack_Flag {
    pub const NLATRACK_ACTIVE: Self = Self(1);
    pub const NLATRACK_SELECTED: Self = Self(2);
    pub const NLATRACK_MUTED: Self = Self(4);
    pub const NLATRACK_SOLO: Self = Self(8);
    pub const NLATRACK_PROTECTED: Self = Self(16);
    pub const NLATRACK_DISABLED: Self = Self(1024);
    pub const NLATRACK_TEMPORARILY_ADDED: Self = Self(2048);
    pub const NLATRACK_OVERRIDELIBRARY_LOCAL: Self = Self(65536);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eNlaTrack_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eNlaTrack_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eNlaTrack_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eNlaTrack_Flag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eNlaTrack_Flag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eNlaTrack_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

// From DNA_anim_enums.h:
/// Enumeration stored as `i16` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i16)]
pub enum eKSP_Grouping {
    KSP_GROUP_NAMED = 0,
    KSP_GROUP_NONE = 1,
    KSP_GROUP_KSNAME = 2,
}
impl Default for eKSP_Grouping { fn default() -> Self { Self::KSP_GROUP_NAMED } }

// From DNA_anim_enums.h:
/// Flag set (originally an enum with bitwise operators); stored as `i16`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eKSP_Settings(pub i16);
impl eKSP_Settings {
    pub const KSP_FLAG_WHOLE_ARRAY: Self = Self(1);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eKSP_Settings { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eKSP_Settings { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eKSP_Settings { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eKSP_Settings { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eKSP_Settings { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eKSP_Settings { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

// From DNA_anim_enums.h:
/// Flag set (originally an enum with bitwise operators); stored as `i16`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eInsertKeyFlags(pub i16);
impl eInsertKeyFlags {
    pub const INSERTKEY_NOFLAGS: Self = Self(0);
    pub const INSERTKEY_NEEDED: Self = Self(1);
    pub const INSERTKEY_MATRIX: Self = Self(2);
    pub const INSERTKEY_FAST: Self = Self(4);
    pub const INSERTKEY_REPLACE: Self = Self(16);
    pub const INSERTKEY_NO_USERPREF: Self = Self(64);
    pub const INSERTKEY_OVERWRITE_FULL: Self = Self(128);
    pub const INSERTKEY_CYCLE_AWARE: Self = Self(512);
    pub const INSERTKEY_AVAILABLE: Self = Self(1024);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eInsertKeyFlags { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eInsertKeyFlags { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eInsertKeyFlags { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eInsertKeyFlags { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eInsertKeyFlags { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eInsertKeyFlags { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

// From DNA_anim_enums.h:
/// Flag set (originally an enum with bitwise operators); stored as `i16`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eKS_Settings(pub i16);
impl eKS_Settings {
    pub const KEYINGSET_ABSOLUTE: Self = Self(2);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eKS_Settings { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eKS_Settings { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eKS_Settings { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eKS_Settings { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eKS_Settings { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eKS_Settings { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

// From DNA_anim_enums.h:
/// Flag set (originally an enum with bitwise operators); stored as `i32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eAnimData_Flag(pub i32);
impl eAnimData_Flag {
    pub const ADT_NLA_SOLO_TRACK: Self = Self(1);
    pub const ADT_NLA_EVAL_OFF: Self = Self(2);
    pub const ADT_NLA_EDIT_ON: Self = Self(4);
    pub const ADT_NLA_EDIT_NOMAP: Self = Self(8);
    pub const ADT_NLA_SKEYS_COLLAPSED: Self = Self(16);
    pub const ADT_NLA_EVAL_UPPER_TRACKS: Self = Self(32);
    pub const ADT_DRIVERS_COLLAPSED: Self = Self(1024);
    pub const ADT_UI_SELECTED: Self = Self(16384);
    pub const ADT_UI_ACTIVE: Self = Self(32768);
    pub const ADT_CURVES_NOT_VISIBLE: Self = Self(65536);
    pub const ADT_CURVES_ALWAYS_VISIBLE: Self = Self(131072);
    pub const ADT_UI_EXPANDED: Self = Self(262144);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eAnimData_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eAnimData_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eAnimData_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eAnimData_Flag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eAnimData_Flag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eAnimData_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

// From DNA_ID.h:
/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug)]
#[repr(C)]
pub struct ID {
    pub next: *mut core::ffi::c_void,
    pub prev: *mut core::ffi::c_void,
    pub newid: Option<Box<ID>>,
    pub lib: Option<Box<Library>>,
    pub asset_data: Option<Box<AssetMetaData>>,
    pub name: [u8; 258],
    pub flag: i16,
    pub tag: i32,
    pub us: i32,
    pub icon_id: i32,
    pub recalc: u32,
    pub recalc_up_to_undo_push: u32,
    pub recalc_after_undo_push: u32,
    pub session_uid: u32,
    pub deep_hash: IDHash,
    pub properties: Option<Box<IDProperty>>,
    pub system_properties: Option<Box<IDProperty>>,
    pub _pad1: *mut core::ffi::c_void,
    pub override_library: Option<Box<IDOverrideLibrary>>,
    pub orig_id: Option<Box<ID>>,
    pub py_instance: *mut core::ffi::c_void,
    pub library_weak_reference: Option<Box<LibraryWeakReference>>,
    pub runtime: Option<Box<ID_Runtime>>,
}
impl Default for ID {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
            newid: None,
            lib: None,
            asset_data: None,
            name: core::array::from_fn(|_| 0),
            flag: 0,
            tag: 0,
            us: 0,
            icon_id: 0,
            recalc: 0,
            recalc_up_to_undo_push: 0,
            recalc_after_undo_push: 0,
            session_uid: 0,
            deep_hash: Default::default(),
            properties: None,
            system_properties: None,
            _pad1: core::ptr::null_mut(),
            override_library: None,
            orig_id: None,
            py_instance: core::ptr::null_mut(),
            library_weak_reference: None,
            runtime: None,
        }
    }
}
impl ID {
    /// Two-character type code packed from the first name bytes.
    pub fn id_type(&self) -> i16 { i16::from_le_bytes([self.name[0], self.name[1]]) }
}

// From DNA_ID.h:
/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct IDHash {
    pub data: [u8; 16],
}
impl Default for IDHash {
    fn default() -> Self {
        Self {
            data: Default::default(),
        }
    }
}
impl IDHash {
    pub fn hash(&self) -> u64 { u64::from_le_bytes(self.data[..8].try_into().unwrap()) }
    pub fn get_null() -> Self { Self::default() }
    pub fn is_null(&self) -> bool { *self == Self::get_null() }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn struct_layout_sizes() {
        assert_eq!(core::mem::size_of::<FModifier>(), 128, "FModifier");
        assert_eq!(core::mem::size_of::<FMod_Generator>(), 24, "FMod_Generator");
        assert_eq!(core::mem::size_of::<FMod_FunctionGenerator>(), 24, "FMod_FunctionGenerator");
        assert_eq!(core::mem::size_of::<FCM_EnvelopeData>(), 16, "FCM_EnvelopeData");
        assert_eq!(core::mem::size_of::<FMod_Envelope>(), 24, "FMod_Envelope");
        assert_eq!(core::mem::size_of::<FMod_Cycles>(), 8, "FMod_Cycles");
        assert_eq!(core::mem::size_of::<FMod_Limits>(), 24, "FMod_Limits");
        assert_eq!(core::mem::size_of::<FMod_Noise>(), 32, "FMod_Noise");
        assert_eq!(core::mem::size_of::<FMod_Stepped>(), 20, "FMod_Stepped");
        assert_eq!(core::mem::size_of::<FMod_Smooth>(), 8, "FMod_Smooth");
        assert_eq!(core::mem::size_of::<DriverTarget>(), 104, "DriverTarget");
        assert_eq!(core::mem::size_of::<DriverVar>(), 920, "DriverVar");
        assert_eq!(core::mem::size_of::<ChannelDriver>(), 304, "ChannelDriver");
        assert_eq!(core::mem::size_of::<FPoint>(), 16, "FPoint");
        assert_eq!(core::mem::size_of::<FCurve>(), 128, "FCurve");
        assert_eq!(core::mem::size_of::<NlaStrip>(), 472, "NlaStrip");
        assert_eq!(core::mem::size_of::<NlaTrack>(), 104, "NlaTrack");
        assert_eq!(core::mem::size_of::<KS_Path>(), 112, "KS_Path");
        assert_eq!(core::mem::size_of::<KeyingSet>(), 1264, "KeyingSet");
        assert_eq!(core::mem::size_of::<AnimOverride>(), 32, "AnimOverride");
        assert_eq!(core::mem::size_of::<AnimData>(), 632, "AnimData");
        assert_eq!(core::mem::size_of::<IdAdtTemplate>(), 416, "IdAdtTemplate");
    }
    #[test] fn struct_defaults() {
        assert_eq!(FModifier::default().ui_expand_flag, 0);
        assert_eq!(FMod_Generator::default().arraysize, 0);
        assert_eq!(FCM_EnvelopeData::default().f1, 0);
        assert_eq!(FMod_Envelope::default().totvert, 0);
        assert_eq!(FMod_Cycles::default().before_cycles, 0);
        assert_eq!(FMod_Noise::default().depth, 0);
    }
}

// manual Clone/PartialEq (c_void fields): tools/fix_dna_clone_eq.py
impl Clone for FModifier {
    fn clone(&self) -> Self {
        Self { next: self.next.clone(), prev: self.prev.clone(), curve: self.curve.clone(), data: self.data, name: self.name.clone(), r#type: self.r#type.clone(), flag: self.flag.clone(), ui_expand_flag: self.ui_expand_flag.clone(), _pad: self._pad.clone(), influence: self.influence.clone(), sfra: self.sfra.clone(), efra: self.efra.clone(), blendin: self.blendin.clone(), blendout: self.blendout.clone() }
    }
}
impl PartialEq for FModifier {
    fn eq(&self, other: &Self) -> bool {
        self.next == other.next && self.prev == other.prev && self.curve == other.curve && self.data == other.data && self.name == other.name && self.r#type == other.r#type && self.flag == other.flag && self.ui_expand_flag == other.ui_expand_flag && self._pad == other._pad && self.influence == other.influence && self.sfra == other.sfra && self.efra == other.efra && self.blendin == other.blendin && self.blendout == other.blendout
    }
}
impl Clone for ChannelDriver {
    fn clone(&self) -> Self {
        Self { variables: self.variables.clone(), expression: self.expression.clone(), expr_comp: self.expr_comp, expr_simple: self.expr_simple.clone(), curval: self.curval.clone(), influence: self.influence.clone(), r#type: self.r#type.clone(), flag: self.flag.clone() }
    }
}
impl PartialEq for ChannelDriver {
    fn eq(&self, other: &Self) -> bool {
        self.variables == other.variables && self.expression == other.expression && self.expr_comp == other.expr_comp && self.expr_simple == other.expr_simple && self.curval == other.curval && self.influence == other.influence && self.r#type == other.r#type && self.flag == other.flag
    }
}
impl Clone for ID {
    fn clone(&self) -> Self {
        Self { next: self.next, prev: self.prev, newid: self.newid.clone(), lib: self.lib.clone(), asset_data: self.asset_data.clone(), name: self.name.clone(), flag: self.flag.clone(), tag: self.tag.clone(), us: self.us.clone(), icon_id: self.icon_id.clone(), recalc: self.recalc.clone(), recalc_up_to_undo_push: self.recalc_up_to_undo_push.clone(), recalc_after_undo_push: self.recalc_after_undo_push.clone(), session_uid: self.session_uid.clone(), deep_hash: self.deep_hash.clone(), properties: self.properties.clone(), system_properties: self.system_properties.clone(), _pad1: self._pad1, override_library: self.override_library.clone(), orig_id: self.orig_id.clone(), py_instance: self.py_instance, library_weak_reference: self.library_weak_reference.clone(), runtime: self.runtime.clone() }
    }
}
impl PartialEq for ID {
    fn eq(&self, other: &Self) -> bool {
        self.next == other.next && self.prev == other.prev && self.newid == other.newid && self.lib == other.lib && self.asset_data == other.asset_data && self.name == other.name && self.flag == other.flag && self.tag == other.tag && self.us == other.us && self.icon_id == other.icon_id && self.recalc == other.recalc && self.recalc_up_to_undo_push == other.recalc_up_to_undo_push && self.recalc_after_undo_push == other.recalc_after_undo_push && self.session_uid == other.session_uid && self.deep_hash == other.deep_hash && self.properties == other.properties && self.system_properties == other.system_properties && self._pad1 == other._pad1 && self.override_library == other.override_library && self.orig_id == other.orig_id && self.py_instance == other.py_instance && self.library_weak_reference == other.library_weak_reference && self.runtime == other.runtime
    }
}
