//! Legacy grease-pencil modifier bookkeeping: which ID links each
//! modifier type holds, which owned sub-data must be released with
//! it, and the sanitising applied after blend-file read.
//!
//! Self-contained: IDs are opaque `u64` handles, owned sub-data
//! (curve mappings, colour bands, segment arrays, deform caches) is
//! modelled as owned payloads whose drop is the free. Exact DNA
//! struct sizes / blend IO belong to the DNA layer (see STATUS).

use std::collections::HashMap;

pub const ORIGINAL_PATH: &str =
    "source/blender/blenkernel/intern/grease_pencil_modifiers.cc";
pub const ORIGINAL_LINES: usize = 566;
pub const STATUS: &str = "written-partial: exact DNA struct byte sizes and BLO blend-read of CurveMapping/ColorBand/segment arrays (modelled as owned payloads + sanitise pass); lattice/shrinkwrap cache internals are opaque payloads";

/// `GpencilModifierType` values from DNA_grease_pencil_modifier_types.h.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum GpencilModifierType {
    None = 0,
    Noise = 1,
    Subdiv = 2,
    Thick = 3,
    Tint = 4,
    Array = 5,
    Build = 6,
    Opacity = 7,
    Color = 8,
    Lattice = 9,
    Simplify = 10,
    Smooth = 11,
    Hook = 12,
    Offset = 13,
    Mirror = 14,
    Armature = 15,
    Time = 16,
    Multiply = 17,
    Texture = 18,
    Lineart = 19,
    Length = 20,
    WeightProximity = 21,
    Dash = 22,
    WeightAngle = 23,
    Shrinkwrap = 24,
    Envelope = 25,
    Outline = 26,
}
pub const NUM_GREASEPENCIL_MODIFIER_TYPES: i32 = 27;

impl GpencilModifierType {
    pub fn from_i32(value: i32) -> Option<Self> {
        use GpencilModifierType::*;
        Some(match value {
            0 => None, 1 => Noise, 2 => Subdiv, 3 => Thick, 4 => Tint,
            5 => Array, 6 => Build, 7 => Opacity, 8 => Color, 9 => Lattice,
            10 => Simplify, 11 => Smooth, 12 => Hook, 13 => Offset,
            14 => Mirror, 15 => Armature, 16 => Time, 17 => Multiply,
            18 => Texture, 19 => Lineart, 20 => Length,
            21 => WeightProximity, 22 => Dash, 23 => WeightAngle,
            24 => Shrinkwrap, 25 => Envelope, 26 => Outline,
            _ => return None,
        })
    }
    /// DNA struct that stores this modifier (base struct for `None`
    /// and for any out-of-range value, as upstream falls back).
    pub fn dna_struct_name(self) -> &'static str {
        use GpencilModifierType::*;
        match self {
            None => "GpencilModifierData",
            Noise => "NoiseGpencilModifierData",
            Subdiv => "SubdivGpencilModifierData",
            Thick => "ThickGpencilModifierData",
            Tint => "TintGpencilModifierData",
            Array => "ArrayGpencilModifierData",
            Build => "BuildGpencilModifierData",
            Opacity => "OpacityGpencilModifierData",
            Color => "ColorGpencilModifierData",
            Lattice => "LatticeGpencilModifierData",
            Simplify => "SimplifyGpencilModifierData",
            Smooth => "SmoothGpencilModifierData",
            Hook => "HookGpencilModifierData",
            Offset => "OffsetGpencilModifierData",
            Mirror => "MirrorGpencilModifierData",
            Armature => "ArmatureGpencilModifierData",
            Time => "TimeGpencilModifierData",
            Multiply => "MultiplyGpencilModifierData",
            Texture => "TextureGpencilModifierData",
            Lineart => "LineartGpencilModifierData",
            Length => "LengthGpencilModifierData",
            WeightProximity => "WeightProxGpencilModifierData",
            Dash => "DashGpencilModifierData",
            WeightAngle => "WeightAngleGpencilModifierData",
            Shrinkwrap => "ShrinkwrapGpencilModifierData",
            Envelope => "EnvelopeGpencilModifierData",
            Outline => "OutlineGpencilModifierData",
        }
    }
}

/// A stored type is usable only strictly between None and the count:
/// `None` itself marks a dead/unknown modifier after read.
pub fn gpencil_modifier_type_valid(ty: i32) -> bool {
    ty > 0 && ty < NUM_GREASEPENCIL_MODIFIER_TYPES
}

/// ID-walk callback flags (BKE_lib_query.hh).
pub const IDWALK_CB_NOP: i32 = 0;
pub const IDWALK_CB_USER: i32 = 1 << 12;
/// `LIB_ID_CREATE_NO_USER_REFCOUNT` (BKE_lib_id.hh).
pub const LIB_ID_CREATE_NO_USER_REFCOUNT: i32 = 1 << 1;
/// `eGpencilModifierFlag_OverrideLibrary_Local`.
pub const GP_MODIFIER_FLAG_OVERRIDE_LIBRARY_LOCAL: i32 = 1 << 0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum IdRole {
    Material,
    OutlineMaterial,
    Object,
    Target,
    AuxTarget,
    TargetMaterial,
    SourceCollection,
    SourceObject,
    SourceCamera,
    LightContourObject,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IdLinkSpec {
    pub role: IdRole,
    pub cb_flag: i32,
}

const fn user(role: IdRole) -> IdLinkSpec {
    IdLinkSpec { role, cb_flag: IDWALK_CB_USER }
}
const fn nop(role: IdRole) -> IdLinkSpec {
    IdLinkSpec { role, cb_flag: IDWALK_CB_NOP }
}

/// The ID pointers each type exposes to the library walker, in walk
/// order. Materials are user-counted; object/collection/camera
/// references are not.
pub fn id_link_specs(ty: GpencilModifierType) -> &'static [IdLinkSpec] {
    use GpencilModifierType as T;
    use IdRole as R;
    // Statics per shape keep this allocation-free.
    static NONE: &[IdLinkSpec] = &[];
    static MATERIAL: &[IdLinkSpec] = &[user(R::Material)];
    static MATERIAL_OBJECT: &[IdLinkSpec] = &[user(R::Material), nop(R::Object)];
    static OBJECT: &[IdLinkSpec] = &[nop(R::Object)];
    static LINEART: &[IdLinkSpec] = &[
        user(R::TargetMaterial),
        nop(R::SourceCollection),
        nop(R::SourceObject),
        nop(R::SourceCamera),
        nop(R::LightContourObject),
    ];
    static SHRINKWRAP: &[IdLinkSpec] =
        &[nop(R::Target), nop(R::AuxTarget), user(R::Material)];
    static OUTLINE: &[IdLinkSpec] =
        &[user(R::Material), user(R::OutlineMaterial), nop(R::Object)];
    match ty {
        T::None => NONE,
        T::Noise | T::Subdiv | T::Thick | T::Opacity | T::Color | T::Simplify
        | T::Smooth | T::Offset | T::Time | T::Multiply | T::Texture | T::Length
        | T::Dash | T::WeightAngle | T::Envelope => MATERIAL,
        T::Tint | T::Array | T::Lattice | T::Hook | T::Mirror
        | T::WeightProximity => MATERIAL_OBJECT,
        T::Build | T::Armature => OBJECT,
        T::Lineart => LINEART,
        T::Shrinkwrap => SHRINKWRAP,
        T::Outline => OUTLINE,
    }
}

/// Owned sub-data released with the modifier. Payloads are opaque
/// here; presence/absence drives the free and blend-read logic.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OwnedData {
    /// CurveMapping (noise/thick/tint/opacity/color/smooth intensity,
    /// hook falloff).
    pub curve_mapping: Option<Vec<f32>>,
    /// ColorBand (tint only).
    pub color_band: Option<Vec<[f32; 4]>>,
    /// Segment array (time/dash), each segment back-points at its
    /// modifier upstream; here the count is what read-validation fixes.
    pub segments: Option<Vec<i32>>,
    /// Lattice deform cache / shrinkwrap BVH cache.
    pub cache: Option<Vec<u8>>,
}

impl OwnedData {
    pub fn is_empty(&self) -> bool {
        self.curve_mapping.is_none()
            && self.color_band.is_none()
            && self.segments.is_none()
            && self.cache.is_none()
    }
    fn clear(&mut self) {
        *self = OwnedData::default();
    }
}

#[derive(Clone, Debug)]
pub struct GpencilModifierData {
    pub ty: GpencilModifierType,
    pub mode: i32,
    pub flag: i32,
    pub ui_expand_flag: i16,
    pub name: String,
    pub error: Option<String>,
    /// ID handle per role; missing/`None` means a null pointer.
    pub links: HashMap<IdRole, Option<u64>>,
    pub owned: OwnedData,
}

impl GpencilModifierData {
    pub fn new(ty: GpencilModifierType, name: &str) -> Self {
        Self {
            ty,
            mode: 0,
            flag: 0,
            ui_expand_flag: 0,
            name: name.to_string(),
            error: None,
            links: HashMap::new(),
            owned: OwnedData::default(),
        }
    }
    pub fn set_link(&mut self, role: IdRole, id: Option<u64>) {
        self.links.insert(role, id);
    }
    pub fn link(&self, role: IdRole) -> Option<u64> {
        self.links.get(&role).copied().flatten()
    }

    /// Which owned payloads this type is expected to release.
    fn owned_kinds(&self) -> (bool, bool, bool, bool) {
        use GpencilModifierType as T;
        // (curve_mapping, color_band, segments, cache)
        match self.ty {
            T::Noise | T::Thick | T::Opacity | T::Color | T::Smooth | T::Hook => {
                (true, false, false, false)
            }
            T::Tint => (true, true, false, false),
            T::Time | T::Dash => (false, false, true, false),
            T::Lattice | T::Shrinkwrap => (false, false, false, true),
            _ => (false, false, false, false),
        }
    }

    /// Release owned sub-data for this type (not the modifier itself).
    pub fn free_data(&mut self) {
        let (curve, band, segments, cache) = self.owned_kinds();
        if curve {
            self.owned.curve_mapping = None;
        }
        if band {
            self.owned.color_band = None;
        }
        if segments {
            self.owned.segments = None;
        }
        if cache {
            self.owned.cache = None;
        }
    }
}

/// Walk every ID link of one modifier. The callback may rewrite the
/// handle (remapping); `owner_object` is passed through untouched.
pub fn gpencil_modifier_foreach_id_link(
    md: &mut GpencilModifierData,
    owner_object: Option<u64>,
    walk: &mut dyn FnMut(Option<u64>, IdRole, &mut Option<u64>, i32),
) {
    for spec in id_link_specs(md.ty) {
        let slot = md.links.entry(spec.role).or_insert(None);
        walk(owner_object, spec.role, slot, spec.cb_flag);
    }
}

pub fn grease_pencil_modifiers_foreach_id_link(
    modifiers: &mut [GpencilModifierData],
    owner_object: Option<u64>,
    walk: &mut dyn FnMut(Option<u64>, IdRole, &mut Option<u64>, i32),
) {
    for md in modifiers {
        gpencil_modifier_foreach_id_link(md, owner_object, walk);
    }
}

/// Free one modifier: user-counted links are decremented through
/// `id_us_min` unless `flag` says the caller never took references,
/// then owned data and the error string go with it.
pub fn grease_pencil_modifier_free_ex(
    mut md: GpencilModifierData,
    flag: i32,
    id_us_min: &mut dyn FnMut(u64),
) {
    if flag & LIB_ID_CREATE_NO_USER_REFCOUNT == 0 {
        let mut decrement = |_: Option<u64>, _: IdRole, slot: &mut Option<u64>, cb: i32| {
            if cb & IDWALK_CB_USER != 0 {
                if let Some(id) = *slot {
                    id_us_min(id);
                }
            }
        };
        gpencil_modifier_foreach_id_link(&mut md, None, &mut decrement);
    }
    md.free_data();
    md.owned.clear();
    md.error = None;
    // `md` drops here: the struct itself.
}

pub fn grease_pencil_modifier_free(md: GpencilModifierData, id_us_min: &mut dyn FnMut(u64)) {
    grease_pencil_modifier_free_ex(md, 0, id_us_min);
}

/// Post-read sanitising for a modifier list: clear runtime error,
/// demote unknown types to None, drop the local-override flag for
/// linked objects, null deform caches, and keep curve mappings /
/// colour bands / segment arrays only where the type owns them
/// (segment back-pointers are implicit in this model).
pub fn grease_pencil_modifier_blend_read_data(
    modifiers: &mut [GpencilModifierData],
    object_is_linked: bool,
) {
    use GpencilModifierType as T;
    for md in modifiers {
        md.error = None;
        if !gpencil_modifier_type_valid(md.ty as i32) {
            md.ty = T::None;
        }
        if object_is_linked {
            md.flag &= !GP_MODIFIER_FLAG_OVERRIDE_LIBRARY_LOCAL;
        }
        match md.ty {
            T::Lattice | T::Shrinkwrap => md.owned.cache = None,
            _ => {}
        }
        // Payloads the (possibly demoted) type does not own cannot
        // have been read for it; drop them rather than leak.
        let (curve, band, segments, cache) = md.owned_kinds();
        if !curve {
            md.owned.curve_mapping = None;
        }
        if !band {
            md.owned.color_band = None;
        }
        if !segments {
            md.owned.segments = None;
        }
        if !cache {
            md.owned.cache = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn type_validity_and_names() {
        assert!(!gpencil_modifier_type_valid(0));
        assert!(gpencil_modifier_type_valid(1));
        assert!(gpencil_modifier_type_valid(26));
        assert!(!gpencil_modifier_type_valid(27));
        assert_eq!(
            GpencilModifierType::from_i32(21).unwrap().dna_struct_name(),
            "WeightProxGpencilModifierData"
        );
        assert!(GpencilModifierType::from_i32(99).is_none());
    }

    #[test]
    fn link_specs_match_types() {
        assert!(id_link_specs(GpencilModifierType::None).is_empty());
        let lineart = id_link_specs(GpencilModifierType::Lineart);
        assert_eq!(lineart.len(), 5);
        assert_eq!(lineart[0].cb_flag, IDWALK_CB_USER);
        assert!(lineart[1..].iter().all(|s| s.cb_flag == IDWALK_CB_NOP));
        // Every type's material link (when present) is user-counted.
        for v in 0..NUM_GREASEPENCIL_MODIFIER_TYPES {
            let ty = GpencilModifierType::from_i32(v).unwrap();
            for spec in id_link_specs(ty) {
                if matches!(spec.role, IdRole::Material | IdRole::OutlineMaterial) {
                    assert_eq!(spec.cb_flag, IDWALK_CB_USER, "{ty:?}");
                }
            }
        }
    }

    #[test]
    fn free_decrements_only_user_links() {
        let mut md = GpencilModifierData::new(GpencilModifierType::Tint, "Tint");
        md.set_link(IdRole::Material, Some(10));
        md.set_link(IdRole::Object, Some(20));
        md.owned.color_band = Some(vec![[1.0; 4]]);
        let mut decremented = Vec::new();
        grease_pencil_modifier_free(md, &mut |id| decremented.push(id));
        assert_eq!(decremented, vec![10]);

        let mut md = GpencilModifierData::new(GpencilModifierType::Tint, "Tint");
        md.set_link(IdRole::Material, Some(10));
        let mut decremented = Vec::new();
        grease_pencil_modifier_free_ex(
            md,
            LIB_ID_CREATE_NO_USER_REFCOUNT,
            &mut |id| decremented.push(id),
        );
        assert!(decremented.is_empty());
    }

    #[test]
    fn walk_can_remap() {
        let mut mods = vec![GpencilModifierData::new(GpencilModifierType::Array, "A")];
        mods[0].set_link(IdRole::Object, Some(7));
        grease_pencil_modifiers_foreach_id_link(&mut mods, Some(1), &mut |owner, role, slot, _| {
            assert_eq!(owner, Some(1));
            if role == IdRole::Object {
                *slot = Some(8);
            }
        });
        assert_eq!(mods[0].link(IdRole::Object), Some(8));
    }

    #[test]
    fn blend_read_sanitises() {
        let mut unknown = GpencilModifierData::new(GpencilModifierType::None, "?");
        unknown.error = Some("stale".into());
        unknown.flag = GP_MODIFIER_FLAG_OVERRIDE_LIBRARY_LOCAL;
        unknown.owned.curve_mapping = Some(vec![0.0]);
        let mut lattice = GpencilModifierData::new(GpencilModifierType::Lattice, "L");
        lattice.owned.cache = Some(vec![1, 2, 3]);
        let mut dash = GpencilModifierData::new(GpencilModifierType::Dash, "D");
        dash.owned.segments = Some(vec![1, 2]);
        let mut mods = vec![unknown, lattice, dash];
        grease_pencil_modifier_blend_read_data(&mut mods, true);
        assert!(mods[0].error.is_none());
        assert_eq!(mods[0].flag & GP_MODIFIER_FLAG_OVERRIDE_LIBRARY_LOCAL, 0);
        assert!(mods[0].owned.is_empty());
        assert!(mods[1].owned.cache.is_none());
        assert_eq!(mods[2].owned.segments.as_deref(), Some(&[1, 2][..]));
    }
}
