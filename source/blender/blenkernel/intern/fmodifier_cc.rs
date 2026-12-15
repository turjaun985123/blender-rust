// Rust port of upstream Blender file `source/blender/blenkernel/intern/fmodifier.cc` (commit 7d892b4e).
// Self-contained: modifier data is an enum instead of `void *`, the F-Curve
// is reduced to key extents plus an evaluation closure where needed.
// Omissions: exact BLI Perlin/turbulence noise values (a deterministic
// value-noise fbm with the same parameters/combination modes is used);
// unique naming / flag-ensuring helpers from fcurve.cc are approximated.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/fmodifier.cc";
pub const ORIGINAL_LINES: u32 = 1635;
pub const STATUS: &str = "written-partial";
pub const FMODIFIER_TYPE_NULL: i16 = 0;
pub const FMODIFIER_TYPE_GENERATOR: i16 = 1;
pub const FMODIFIER_TYPE_FN_GENERATOR: i16 = 2;
pub const FMODIFIER_TYPE_ENVELOPE: i16 = 3;
pub const FMODIFIER_TYPE_CYCLES: i16 = 4;
pub const FMODIFIER_TYPE_NOISE: i16 = 5;
pub const FMODIFIER_TYPE_FILTER: i16 = 6;
pub const FMODIFIER_TYPE_PYTHON: i16 = 7;
pub const FMODIFIER_TYPE_LIMITS: i16 = 8;
pub const FMODIFIER_TYPE_STEPPED: i16 = 9;
pub const FMODIFIER_TYPE_SMOOTH: i16 = 10;
pub const FMODIFIER_NUM_TYPES: i16 = 11;
pub const FMODIFIER_FLAG_DISABLED: i16 = 1 << 0;
pub const FMODIFIER_FLAG_ACTIVE: i16 = 1 << 2;
pub const FMODIFIER_FLAG_MUTED: i16 = 1 << 3;
pub const FMODIFIER_FLAG_RANGERESTRICT: i16 = 1 << 4;
pub const FMODIFIER_FLAG_USEINFLUENCE: i16 = 1 << 5;
pub const FCM_GENERATOR_POLYNOMIAL: i32 = 0;
pub const FCM_GENERATOR_POLYNOMIAL_FACTORISED: i32 = 1;
pub const FCM_GENERATOR_ADDITIVE: i32 = 1 << 0;
pub const FCM_GENERATOR_FN_SIN: i32 = 0;
pub const FCM_GENERATOR_FN_COS: i32 = 1;
pub const FCM_GENERATOR_FN_TAN: i32 = 2;
pub const FCM_GENERATOR_FN_SQRT: i32 = 3;
pub const FCM_GENERATOR_FN_LN: i32 = 4;
pub const FCM_GENERATOR_FN_SINC: i32 = 5;
pub const FCM_EXTRAPOLATE_NONE: i16 = 0;
pub const FCM_EXTRAPOLATE_CYCLIC: i16 = 1;
pub const FCM_EXTRAPOLATE_CYCLIC_OFFSET: i16 = 2;
pub const FCM_EXTRAPOLATE_MIRROR: i16 = 3;
pub const FCM_LIMIT_XMIN: i32 = 1 << 0;
pub const FCM_LIMIT_XMAX: i32 = 1 << 1;
pub const FCM_LIMIT_YMIN: i32 = 1 << 2;
pub const FCM_LIMIT_YMAX: i32 = 1 << 3;
pub const FCM_NOISE_MODIF_REPLACE: i16 = 0;
pub const FCM_NOISE_MODIF_ADD: i16 = 1;
pub const FCM_NOISE_MODIF_SUBTRACT: i16 = 2;
pub const FCM_NOISE_MODIF_MULTIPLY: i16 = 3;
pub const FCM_STEPPED_NO_BEFORE: i32 = 1 << 0;
pub const FCM_STEPPED_NO_AFTER: i32 = 1 << 1;
pub const FMI_TYPE_EXTRAPOLATION: i16 = 0;
pub const FMI_TYPE_INTERPOLATION: i16 = 1;
pub const FMI_TYPE_REPLACE_VALUES: i16 = 2;
pub const FMI_TYPE_GENERATE_CURVE: i16 = 3;
pub const FMI_REQUIRES_ORIGINAL_DATA: i16 = 1 << 0;
pub const FMI_REQUIRES_NOTHING: i16 = 1 << 1;
pub const FMI_REQUIRES_RUNTIME_CHECK: i16 = 1 << 2;
pub const FCURVE_MOD_OFF: i32 = 1 << 6; // FCurve flag: modifiers disabled

#[derive(Clone, Debug, PartialEq)]
pub struct FModGenerator { pub mode: i32, pub flag: i32, pub poly_order: u32,
                           pub coefficients: Vec<f32> }
impl Default for FModGenerator {
    fn default() -> Self { Self { mode: 0, flag: 0, poly_order: 1,
                                  coefficients: vec![0.0, 1.0] } } }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FModFunctionGenerator { pub ty: i32, pub flag: i32, pub amplitude: f32,
    pub phase_multiplier: f32, pub phase_offset: f32, pub value_offset: f32 }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FcmEnvelopeData { pub time: f32, pub min: f32, pub max: f32 }
#[derive(Clone, Debug, PartialEq)]
pub struct FModEnvelope { pub data: Vec<FcmEnvelopeData>, pub midval: f32,
                          pub min: f32, pub max: f32 }
impl Default for FModEnvelope {
    fn default() -> Self { Self { data: Vec::new(), midval: 0.0, min: -1.0, max: 1.0 } } }
#[derive(Clone, Debug, PartialEq)]
pub struct FModCycles { pub before_mode: i16, pub after_mode: i16,
                        pub before_cycles: i32, pub after_cycles: i32 }
impl Default for FModCycles {
    fn default() -> Self { Self { before_mode: FCM_EXTRAPOLATE_CYCLIC,
        after_mode: FCM_EXTRAPOLATE_CYCLIC, before_cycles: 0, after_cycles: 0 } } }
#[derive(Clone, Debug, PartialEq)]
pub struct FModNoise { pub size: f32, pub strength: f32, pub phase: f32,
    pub offset: f32, pub depth: i32, pub modification: i16,
    pub lacunarity: f32, pub roughness: f32, pub legacy_noise: bool }
impl Default for FModNoise {
    fn default() -> Self { Self { size: 1.0, strength: 1.0, phase: 1.0, offset: 0.0,
        depth: 0, modification: FCM_NOISE_MODIF_REPLACE, lacunarity: 2.0,
        roughness: 0.5, legacy_noise: false } } }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RectF { pub xmin: f32, pub xmax: f32, pub ymin: f32, pub ymax: f32 }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FModLimits { pub flag: i32, pub rect: RectF }
#[derive(Clone, Debug, PartialEq)]
pub struct FModStepped { pub flag: i32, pub step_size: f32, pub offset: f32,
                         pub start_frame: f32, pub end_frame: f32 }
impl Default for FModStepped {
    fn default() -> Self { Self { flag: 0, step_size: 2.0, offset: 0.0,
                                  start_frame: 0.0, end_frame: 0.0 } } }
#[derive(Clone, Debug, PartialEq)]
pub struct FModSmooth { pub sigma: f32, pub filter_width: i32 }
impl Default for FModSmooth {
    fn default() -> Self { Self { sigma: 0.33, filter_width: 6 } } }

#[derive(Clone, Debug, PartialEq)]
pub enum FModifierData {
    Generator(FModGenerator), FnGenerator(FModFunctionGenerator),
    Envelope(FModEnvelope), Cycles(FModCycles), Noise(FModNoise),
    Limits(FModLimits), Stepped(FModStepped), Smooth(FModSmooth),
}
#[derive(Clone, Debug, PartialEq)]
pub struct FModifier {
    pub name: String, pub ty: i16, pub flag: i16, pub influence: f32,
    pub sfra: f32, pub efra: f32, pub blendin: f32, pub blendout: f32,
    pub data: Option<FModifierData>,
}
impl FModifier {
    fn new(ty: i16) -> Self { Self { name: String::new(), ty, flag: 0, influence: 1.0,
        sfra: 0.0, efra: 0.0, blendin: 0.0, blendout: 0.0, data: new_data(ty) } }
}
/// Minimal F-Curve view: key/sample extents and modifier-off flag.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FCurveView {
    pub first_key: Option<[f32; 2]>, pub last_key: Option<[f32; 2]>,
    pub modifiers_off: bool,
}
/// Per-modifier evaluation storage (cycles y-offset is the only user).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TFcmedCycles { pub cycyofs: f32 }
#[derive(Clone, Debug, Default)]
pub struct FModifiersStackStorage {
    pub buffer: Vec<TFcmedCycles>, pub size_per_modifier: usize,
    pub modifier_count: usize,
}
impl FModifiersStackStorage {
    pub fn new(modifiers: &[FModifier]) -> Self {
        Self { buffer: vec![TFcmedCycles::default(); modifiers.len()],
               size_per_modifier: evaluate_fmodifiers_storage_size_per_modifier(modifiers),
               modifier_count: modifiers.len() } }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FModifierTypeInfo {
    pub ty: i16, pub acttype: i16, pub requires_flag: i16,
    pub name: &'static str, pub struct_name: &'static str,
    pub storage_size: usize, pub has_time_eval: bool, pub has_value_eval: bool,
}
const TYPE_INFO: [Option<FModifierTypeInfo>; FMODIFIER_NUM_TYPES as usize] = [
    None,
    Some(FModifierTypeInfo { ty: 1, acttype: FMI_TYPE_GENERATE_CURVE,
        requires_flag: FMI_REQUIRES_NOTHING, name: "Generator",
        struct_name: "FMod_Generator", storage_size: 0,
        has_time_eval: false, has_value_eval: true }),
    Some(FModifierTypeInfo { ty: 2, acttype: FMI_TYPE_GENERATE_CURVE,
        requires_flag: FMI_REQUIRES_NOTHING, name: "Built-In Function",
        struct_name: "FMod_FunctionGenerator", storage_size: 0,
        has_time_eval: false, has_value_eval: true }),
    Some(FModifierTypeInfo { ty: 3, acttype: FMI_TYPE_REPLACE_VALUES,
        requires_flag: 0, name: "Envelope", struct_name: "FMod_Envelope",
        storage_size: 0, has_time_eval: false, has_value_eval: true }),
    Some(FModifierTypeInfo { ty: 4, acttype: FMI_TYPE_EXTRAPOLATION,
        requires_flag: FMI_REQUIRES_ORIGINAL_DATA, name: "Cycles",
        struct_name: "FMod_Cycles", storage_size: 4,
        has_time_eval: true, has_value_eval: true }),
    Some(FModifierTypeInfo { ty: 5, acttype: FMI_TYPE_REPLACE_VALUES,
        requires_flag: 0, name: "Noise", struct_name: "FMod_Noise",
        storage_size: 0, has_time_eval: false, has_value_eval: true }),
    None, None, // Filter / Python: never implemented, removed upstream
    Some(FModifierTypeInfo { ty: 8, acttype: FMI_TYPE_GENERATE_CURVE,
        requires_flag: FMI_REQUIRES_RUNTIME_CHECK, name: "Limits",
        struct_name: "FMod_Limits", storage_size: 0,
        has_time_eval: true, has_value_eval: true }),
    Some(FModifierTypeInfo { ty: 9, acttype: FMI_TYPE_GENERATE_CURVE,
        requires_flag: FMI_REQUIRES_RUNTIME_CHECK, name: "Stepped",
        struct_name: "FMod_Stepped", storage_size: 0,
        has_time_eval: true, has_value_eval: false }),
    Some(FModifierTypeInfo { ty: 10, acttype: FMI_TYPE_REPLACE_VALUES,
        requires_flag: FMI_REQUIRES_ORIGINAL_DATA, name: "Smooth",
        struct_name: "FMod_Smooth", storage_size: 0,
        has_time_eval: false, has_value_eval: true }),
];
pub fn get_fmodifier_typeinfo(ty: i16) -> Option<&'static FModifierTypeInfo> {
    if (FMODIFIER_TYPE_NULL..FMODIFIER_NUM_TYPES).contains(&ty) {
        TYPE_INFO[ty as usize].as_ref()
    } else { None }
}
pub fn fmodifier_get_typeinfo(fcm: &FModifier) -> Option<&'static FModifierTypeInfo> {
    get_fmodifier_typeinfo(fcm.ty)
}
fn new_data(ty: i16) -> Option<FModifierData> {
    Some(match ty {
        FMODIFIER_TYPE_GENERATOR => FModifierData::Generator(FModGenerator::default()),
        FMODIFIER_TYPE_FN_GENERATOR => FModifierData::FnGenerator(
            FModFunctionGenerator { amplitude: 1.0, phase_multiplier: 1.0,
                                    ..FModFunctionGenerator::default() }),
        FMODIFIER_TYPE_ENVELOPE => FModifierData::Envelope(FModEnvelope::default()),
        FMODIFIER_TYPE_CYCLES => FModifierData::Cycles(FModCycles::default()),
        FMODIFIER_TYPE_NOISE => FModifierData::Noise(FModNoise::default()),
        FMODIFIER_TYPE_LIMITS => FModifierData::Limits(FModLimits::default()),
        FMODIFIER_TYPE_STEPPED => FModifierData::Stepped(FModStepped::default()),
        FMODIFIER_TYPE_SMOOTH => FModifierData::Smooth(FModSmooth::default()),
        _ => return None,
    })
}

// ---- Generator ----
fn generator_coefficients_resize(data: &mut FModGenerator, arraysize_new: usize) {
    data.coefficients.resize(arraysize_new, 0.0);
}
pub fn fcm_generator_verify(data: &mut FModGenerator) {
    let arraysize_new = match data.mode {
        FCM_GENERATOR_POLYNOMIAL => data.poly_order as usize + 1,
        FCM_GENERATOR_POLYNOMIAL_FACTORISED => data.poly_order as usize * 2,
        _ => return,
    };
    if data.coefficients.len() != arraysize_new {
        generator_coefficients_resize(data, arraysize_new);
    }
}
pub fn fcm_generator_evaluate(data: &FModGenerator, cvalue: &mut f32, evaltime: f32) {
    if data.poly_order == 0 { return; }
    let value = match data.mode {
        FCM_GENERATOR_POLYNOMIAL => {
            let mut power = 1.0f32; let mut sum = 0.0f32;
            for &coef in &data.coefficients { sum += coef * power; power *= evaltime; }
            sum }
        FCM_GENERATOR_POLYNOMIAL_FACTORISED => {
            let mut value = 1.0f32;
            for pair in data.coefficients.chunks_exact(2).take(data.poly_order as usize) {
                value *= pair[0] * evaltime + pair[1]; }
            value }
        _ => return,
    };
    if data.flag & FCM_GENERATOR_ADDITIVE != 0 { *cvalue += value; }
    else { *cvalue = value; }
}
// ---- Built-in function generator ----
/// Normalized sine: sin(pi x)/(pi x), 1 near zero.
pub fn sinc(x: f64) -> f64 {
    if x.abs() < 0.0001 { 1.0 } else { (std::f64::consts::PI * x).sin()
                                       / (std::f64::consts::PI * x) }
}
pub fn fcm_fn_generator_evaluate(data: &FModFunctionGenerator, cvalue: &mut f32,
                                 evaltime: f32) {
    let arg = data.phase_multiplier as f64 * evaltime as f64 + data.phase_offset as f64;
    let invalid = |cvalue: &mut f32| {
        if data.flag & FCM_GENERATOR_ADDITIVE == 0 { *cvalue = 0.0; } };
    let result: Option<f64> = match data.ty {
        FCM_GENERATOR_FN_SIN => Some(arg.sin()),
        FCM_GENERATOR_FN_COS => Some(arg.cos()),
        FCM_GENERATOR_FN_SINC => Some(sinc(arg)),
        FCM_GENERATOR_FN_TAN => {
            if ((arg - std::f64::consts::FRAC_PI_2) % std::f64::consts::PI).abs() < 1e-6 {
                invalid(cvalue); None
            } else { Some(arg.tan()) } }
        FCM_GENERATOR_FN_LN => if arg > 1.0 { Some(arg.ln()) }
                               else { invalid(cvalue); None },
        FCM_GENERATOR_FN_SQRT => if arg > 0.0 { Some(arg.sqrt()) }
                                 else { invalid(cvalue); None },
        _ => None,
    };
    if let Some(v) = result {
        let value = data.amplitude * v as f32 + data.value_offset;
        if data.flag & FCM_GENERATOR_ADDITIVE != 0 { *cvalue += value; }
        else { *cvalue = value; }
    }
}
// ---- Envelope ----
pub fn fcm_envelope_evaluate(env: &FModEnvelope, cvalue: &mut f32, evaltime: f32) {
    if env.data.is_empty() { return; }
    let first = env.data[0];
    let last = env.data[env.data.len() - 1];
    let (min, max) = if first.time >= evaltime {
        (first.min, first.max)
    } else if last.time <= evaltime {
        (last.min, last.max)
    } else {
        let mut pair = (first, last);
        for w in env.data.windows(2) {
            if w[0].time <= evaltime && w[1].time >= evaltime { pair = (w[0], w[1]); break; }
        }
        let diff = pair.1.time - pair.0.time;
        let afac = (evaltime - pair.0.time) / diff;
        let bfac = (pair.1.time - evaltime) / diff;
        (bfac * pair.0.min + afac * pair.1.min,
         bfac * pair.0.max + afac * pair.1.max)
    };
    let fac = (*cvalue - (env.midval + env.min)) / (env.max - env.min);
    *cvalue = min + fac * (max - min);
}
/// Binary search for the insertion index of an envelope point at `frame`;
/// returns `(index, exists)` with the upstream 0.0001 equality threshold.
pub fn bke_fcm_envelope_find_index(array: &[FcmEnvelopeData], frame: f32)
    -> (usize, bool) {
    const THRESH: f32 = 0.0001;
    if array.is_empty() { return (0, false); }
    if (frame - array[0].time).abs() <= THRESH { return (0, true); }
    if frame < array[0].time { return (0, false); }
    let last = array.len() - 1;
    if (frame - array[last].time).abs() <= THRESH { return (last, true); }
    if frame > array[last].time { return (array.len(), false); }
    let (mut start, mut end) = (0isize, array.len() as isize);
    let maxloop = array.len() * 2;
    for _ in 0..maxloop {
        if start > end { break; }
        let mid = start + (end - start) / 2;
        let midfra = array[mid as usize].time;
        if (frame - midfra).abs() <= THRESH { return (mid as usize, true); }
        if frame > midfra { start = mid + 1; } else { end = mid - 1; }
    }
    (start.max(0) as usize, false)
}
// ---- Cycles ----
pub fn fcm_cycles_time(fcu: Option<&FCurveView>, data: &FModCycles,
                       mut evaltime: f32, storage: &mut TFcmedCycles) -> f32 {
    storage.cycyofs = 0.0;
    let Some(fcu) = fcu else { return evaltime };
    let (Some(firstkey), Some(lastkey)) = (fcu.first_key, fcu.last_key)
        else { return evaltime };
    let (side, mode, cycles, ofs) = if evaltime < firstkey[0] && data.before_mode != 0 {
        (-1i32, data.before_mode, data.before_cycles, firstkey[0])
    } else if evaltime > lastkey[0] && data.after_mode != 0 {
        (1, data.after_mode, data.after_cycles, lastkey[0])
    } else { return evaltime };
    let cycdx = lastkey[0] - firstkey[0];
    let cycdy = lastkey[1] - firstkey[1];
    if cycdx == 0.0 { return evaltime; }
    // Double cycle count avoids precision jumps (upstream #119360).
    let cycle = side as f64 * (evaltime as f64 - ofs as f64) / cycdx as f64;
    let cyct = (evaltime - ofs) % cycdx;
    if cycles != 0 && cycle > cycles as f64 { return evaltime; }
    let mut cycyofs = 0.0f32;
    if mode == FCM_EXTRAPOLATE_CYCLIC_OFFSET {
        cycyofs = if side < 0 { ((evaltime - ofs) / cycdx).floor() }
                  else { ((evaltime - ofs) / cycdx).ceil() };
        cycyofs *= cycdy;
    }
    if cyct == 0.0 {
        evaltime = if side == 1 { lastkey[0] } else { firstkey[0] };
        if mode == FCM_EXTRAPOLATE_MIRROR && (cycle as i64) % 2 != 0 {
            evaltime = if side == 1 { firstkey[0] } else { lastkey[0] };
        }
    } else if mode == FCM_EXTRAPOLATE_MIRROR && ((cycle + 1.0) as i64) % 2 != 0 {
        evaltime = if side < 0 { firstkey[0] - cyct } else { lastkey[0] - cyct };
    } else {
        evaltime = firstkey[0] + cyct;
    }
    if evaltime < firstkey[0] { evaltime += cycdx; }
    if mode == FCM_EXTRAPOLATE_CYCLIC_OFFSET { storage.cycyofs = cycyofs; }
    evaltime
}
pub fn fcm_cycles_evaluate(cvalue: &mut f32, storage: &TFcmedCycles) {
    *cvalue += storage.cycyofs;
}
// ---- Noise (deterministic value-noise fbm; see header omission) ----
fn hash2(x: i32, y: i32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x8da6_b343)
        ^ (y as u32).wrapping_mul(0xd816_3841);
    h ^= h >> 13; h = h.wrapping_mul(0x1656_67b1); h ^= h >> 16;
    (h & 0xffff) as f32 / 65535.0
}
fn value_noise(x: f32, y: f32) -> f32 {
    let (xi, yi) = (x.floor() as i32, y.floor() as i32);
    let (xf, yf) = (x - xi as f32, y - yi as f32);
    let smooth = |t: f32| t * t * (3.0 - 2.0 * t);
    let (u, v) = (smooth(xf), smooth(yf));
    let top = hash2(xi, yi) + u * (hash2(xi + 1, yi) - hash2(xi, yi));
    let bottom = hash2(xi, yi + 1) + u * (hash2(xi + 1, yi + 1) - hash2(xi, yi + 1));
    (top + v * (bottom - top)) * 2.0 - 1.0
}
fn noise_fbm(x: f32, y: f32, depth: i32, roughness: f32, lacunarity: f32) -> f32 {
    let mut sum = 0.0; let mut amp = 1.0; let mut freq = 1.0; let mut norm = 0.0;
    for _ in 0..=depth.max(0) {
        sum += amp * value_noise(x * freq, y * freq);
        norm += amp; amp *= roughness; freq *= lacunarity;
    }
    if norm == 0.0 { 0.0 } else { sum / norm }
}
pub fn fcm_noise_evaluate(data: &FModNoise, cvalue: &mut f32, evaltime: f32) {
    let noise = if data.legacy_noise {
        // Legacy turbulence in [0,1]-ish range (see header omission).
        noise_fbm(evaltime - data.offset, data.phase, data.depth, 0.5, 2.0)
            * data.size + 0.5
    } else {
        let scale = if data.size == 0.0 { 0.0 } else { 1.0 / data.size };
        const OFFSET: f32 = 0.618_033_97; // keep full frames off lattice points
        noise_fbm((evaltime - data.offset) * scale + OFFSET, data.phase,
                  data.depth, data.roughness, data.lacunarity)
    };
    match data.modification {
        FCM_NOISE_MODIF_ADD => *cvalue += noise * data.strength,
        FCM_NOISE_MODIF_SUBTRACT => *cvalue -= noise * data.strength,
        FCM_NOISE_MODIF_MULTIPLY => *cvalue = *cvalue * noise * data.strength,
        _ => *cvalue += (noise - 0.5) * data.strength, // Replace (default)
    }
}
// ---- Limits / Stepped ----
pub fn fcm_limits_time(data: &FModLimits, evaltime: f32) -> f32 {
    if data.flag & FCM_LIMIT_XMIN != 0 && evaltime < data.rect.xmin {
        return data.rect.xmin; }
    if data.flag & FCM_LIMIT_XMAX != 0 && evaltime > data.rect.xmax {
        return data.rect.xmax; }
    evaltime
}
pub fn fcm_limits_evaluate(data: &FModLimits, cvalue: &mut f32) {
    if data.flag & FCM_LIMIT_YMIN != 0 && *cvalue < data.rect.ymin {
        *cvalue = data.rect.ymin; }
    if data.flag & FCM_LIMIT_YMAX != 0 && *cvalue > data.rect.ymax {
        *cvalue = data.rect.ymax; }
}
pub fn fcm_stepped_time(data: &FModStepped, evaltime: f32) -> f32 {
    if data.flag & FCM_STEPPED_NO_BEFORE != 0 && evaltime < data.start_frame {
        return evaltime; }
    if data.flag & FCM_STEPPED_NO_AFTER != 0 && evaltime > data.end_frame {
        return evaltime; }
    let snapblock = ((evaltime - data.offset) / data.step_size) as i32;
    snapblock as f32 * data.step_size + data.offset
}
// ---- Smooth ----
/// Gaussian-weighted average of the unmodified curve around `evaltime`
/// (integer frame), sampling integer frames in the filter window.
pub fn fcm_smooth_frame(data: &FModSmooth, evaltime: i32, default_value: f32,
                        eval_unmodified: &dyn Fn(f32) -> f32) -> f32 {
    let sigma = data.sigma;
    let filter_width = data.filter_width as f32;
    debug_assert!(filter_width >= 0.1);
    let start_frame = (evaltime as f32 - filter_width).floor() as i32;
    let end_frame = (evaltime as f32 + filter_width).ceil() as i32;
    let two_sigma_sq = 2.0 * sigma * sigma;
    let (mut total_weighted, mut total_weight) = (0.0f32, 0.0f32);
    for sample in start_frame..=end_frame {
        let distance = sample as f32 - evaltime as f32;
        let dis_norm = distance / filter_width;
        let weight = (-(dis_norm * dis_norm) / two_sigma_sq).exp();
        total_weighted += eval_unmodified(sample as f32) * weight;
        total_weight += weight;
    }
    if total_weight <= 0.0 { return default_value; }
    total_weighted / total_weight
}
pub fn fcm_smooth_evaluate(data: &FModSmooth, cvalue: &mut f32, evaltime: f32,
                           eval_unmodified: &dyn Fn(f32) -> f32) {
    if (evaltime.round() - evaltime).abs() <= f32::EPSILON {
        *cvalue = fcm_smooth_frame(data, evaltime as i32, *cvalue, eval_unmodified);
        return;
    }
    let prev_frame = evaltime.floor();
    let next_frame = evaltime.ceil();
    let prev_value = fcm_smooth_frame(data, prev_frame as i32,
                                      eval_unmodified(prev_frame), eval_unmodified);
    let next_value = fcm_smooth_frame(data, next_frame as i32,
                                      prev_value, eval_unmodified);
    *cvalue = prev_value + (next_value - prev_value) * (evaltime - prev_frame);
}

// ---- Stack API ----
/// Append a modifier of `ty`; returns its index, or `None` for unknown
/// types. The first modifier in the stack becomes active. Name is made
/// unique against the stack (approximation of `BKE_fmodifier_name_set`).
pub fn add_fmodifier(modifiers: &mut Vec<FModifier>, ty: i16) -> Option<usize> {
    let fmi = get_fmodifier_typeinfo(ty)?;
    let mut fcm = FModifier::new(ty);
    let mut name = fmi.name.to_string();
    if modifiers.iter().any(|m| m.name == name) {
        for n in 1..1000 {
            let candidate = format!("{}.{n:03}", fmi.name);
            if !modifiers.iter().any(|m| m.name == candidate) {
                name = candidate; break; }
        }
    }
    fcm.name = name;
    modifiers.push(fcm);
    if modifiers.len() == 1 { modifiers[0].flag |= FMODIFIER_FLAG_ACTIVE; }
    Some(modifiers.len() - 1)
}
pub fn copy_fmodifier(src: &FModifier) -> FModifier { src.clone() }
pub fn copy_fmodifiers(dst: &mut Vec<FModifier>, src: &[FModifier]) {
    dst.clear();
    dst.extend(src.iter().cloned());
}
pub fn remove_fmodifier(modifiers: &mut Vec<FModifier>, index: usize) -> bool {
    if index >= modifiers.len() { return false; }
    modifiers.remove(index);
    true
}
pub fn free_fmodifiers(modifiers: &mut Vec<FModifier>) { modifiers.clear(); }
pub fn find_active_fmodifier(modifiers: &[FModifier]) -> Option<usize> {
    modifiers.iter().position(|m| m.flag & FMODIFIER_FLAG_ACTIVE != 0)
}
pub fn set_active_fmodifier(modifiers: &mut [FModifier], index: Option<usize>) {
    if modifiers.is_empty() { return; }
    for m in modifiers.iter_mut() { m.flag &= !FMODIFIER_FLAG_ACTIVE; }
    if let Some(i) = index {
        if let Some(m) = modifiers.get_mut(i) { m.flag |= FMODIFIER_FLAG_ACTIVE; }
    }
}
/// `mtype == 0` and `acttype == 0` means "any modifier at all"; note the
/// upstream quirk that acttype filtering applies whenever `acttype > -1`.
pub fn list_has_suitable_fmodifier(modifiers: &[FModifier], mtype: i16,
                                   acttype: i16) -> bool {
    if mtype == 0 && acttype == 0 { return !modifiers.is_empty(); }
    modifiers.iter().any(|fcm| {
        let m_ok = mtype == 0 || fcm.ty == mtype;
        let a_ok = acttype <= -1
            || fmodifier_get_typeinfo(fcm).is_some_and(|fmi| fmi.acttype == acttype);
        m_ok && a_ok })
}
pub fn evaluate_fmodifiers_storage_size_per_modifier(modifiers: &[FModifier]) -> usize {
    modifiers.iter().filter_map(fmodifier_get_typeinfo)
        .map(|fmi| fmi.storage_size).max().unwrap_or(0)
}
fn eval_fmodifier_influence(fcm: &FModifier, evaltime: f32) -> f32 {
    let influence = if fcm.flag & FMODIFIER_FLAG_USEINFLUENCE != 0 {
        fcm.influence } else { 1.0 };
    if fcm.flag & FMODIFIER_FLAG_RANGERESTRICT != 0 {
        if evaltime < fcm.sfra || evaltime > fcm.efra { return 0.0; }
        if fcm.blendin != 0.0 && evaltime >= fcm.sfra
            && evaltime <= fcm.sfra + fcm.blendin {
            return influence * (evaltime - fcm.sfra) / fcm.blendin; }
        if fcm.blendout != 0.0 && evaltime <= fcm.efra
            && evaltime >= fcm.efra - fcm.blendout {
            return influence * (evaltime - fcm.efra) / (-fcm.blendout); }
    }
    influence
}
fn in_range(fcm: &FModifier, evaltime: f32) -> bool {
    fcm.flag & FMODIFIER_FLAG_RANGERESTRICT == 0
        || (fcm.sfra <= evaltime && fcm.efra >= evaltime)
}
fn enabled(fcm: &FModifier) -> bool {
    fcm.flag & (FMODIFIER_FLAG_DISABLED | FMODIFIER_FLAG_MUTED) == 0
}
/// Time modifiers run in reverse stack order (waterfall), blended by
/// influence. Cycles storage is filled for the value pass.
pub fn evaluate_time_fmodifiers(storage: &mut FModifiersStackStorage,
                                modifiers: &[FModifier], fcu: Option<&FCurveView>,
                                cvalue: f32, mut evaltime: f32) -> f32 {
    let _ = cvalue;
    if modifiers.is_empty() { return evaltime; }
    if fcu.is_some_and(|f| f.modifiers_off) { return evaltime; }
    for (index, fcm) in modifiers.iter().enumerate().rev() {
        let Some(fmi) = fmodifier_get_typeinfo(fcm) else { continue };
        if !fmi.has_time_eval || !in_range(fcm, evaltime) || !enabled(fcm) { continue; }
        let nval = match &fcm.data {
            Some(FModifierData::Cycles(data)) => {
                let mut local = TFcmedCycles::default();
                let t = fcm_cycles_time(fcu, data, evaltime, &mut local);
                if let Some(slot) = storage.buffer.get_mut(index) { *slot = local; }
                t }
            Some(FModifierData::Limits(data)) => fcm_limits_time(data, evaltime),
            Some(FModifierData::Stepped(data)) => fcm_stepped_time(data, evaltime),
            _ => continue,
        };
        let influence = eval_fmodifier_influence(fcm, evaltime);
        evaltime += (nval - evaltime) * influence;
    }
    evaltime
}
/// Value modifiers run in stack order, blended by influence.
/// `eval_unmodified` backs the Smooth modifier.
pub fn evaluate_value_fmodifiers(storage: &FModifiersStackStorage,
                                 modifiers: &[FModifier], fcu: Option<&FCurveView>,
                                 cvalue: &mut f32, evaltime: f32,
                                 eval_unmodified: &dyn Fn(f32) -> f32) {
    if modifiers.is_empty() { return; }
    if fcu.is_some_and(|f| f.modifiers_off) { return; }
    for (index, fcm) in modifiers.iter().enumerate() {
        let Some(fmi) = fmodifier_get_typeinfo(fcm) else { continue };
        if !fmi.has_value_eval || !in_range(fcm, evaltime) || !enabled(fcm) { continue; }
        let mut nval = *cvalue;
        match &fcm.data {
            Some(FModifierData::Generator(d)) => fcm_generator_evaluate(d, &mut nval, evaltime),
            Some(FModifierData::FnGenerator(d)) =>
                fcm_fn_generator_evaluate(d, &mut nval, evaltime),
            Some(FModifierData::Envelope(d)) => fcm_envelope_evaluate(d, &mut nval, evaltime),
            Some(FModifierData::Cycles(_)) => {
                let slot = storage.buffer.get(index).copied().unwrap_or_default();
                fcm_cycles_evaluate(&mut nval, &slot); }
            Some(FModifierData::Noise(d)) => fcm_noise_evaluate(d, &mut nval, evaltime),
            Some(FModifierData::Limits(d)) => fcm_limits_evaluate(d, &mut nval),
            Some(FModifierData::Smooth(d)) =>
                fcm_smooth_evaluate(d, &mut nval, evaltime, eval_unmodified),
            _ => continue,
        }
        let influence = eval_fmodifier_influence(fcm, evaltime);
        *cvalue += (nval - *cvalue) * influence;
    }
}
/// Sample the (modifier-applied) curve at each integer frame in
/// `start..=end`, then drop the modifiers, as upstream baking does.
/// Returns the samples; empty when there are no modifiers.
pub fn fcurve_bake_modifiers(modifiers: &mut Vec<FModifier>, fcu: &FCurveView,
                             start: i32, end: i32,
                             eval_curve: &dyn Fn(f32) -> f32) -> Vec<(f32, f32)> {
    if modifiers.is_empty() { return Vec::new(); }
    let samples = (start..=end).map(|frame| {
        let t = frame as f32;
        let mut storage = FModifiersStackStorage::new(modifiers);
        let time = evaluate_time_fmodifiers(&mut storage, modifiers, Some(fcu), 0.0, t);
        let mut value = eval_curve(time);
        evaluate_value_fmodifiers(&storage, modifiers, Some(fcu), &mut value, t, eval_curve);
        (t, value) }).collect();
    free_fmodifiers(modifiers);
    samples
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn generator_and_fn() {
        let mut mods = Vec::new();
        let i = add_fmodifier(&mut mods, FMODIFIER_TYPE_GENERATOR).unwrap();
        assert!(mods[i].flag & FMODIFIER_FLAG_ACTIVE != 0);
        assert!(add_fmodifier(&mut mods, FMODIFIER_TYPE_FILTER).is_none());
        let mut storage = FModifiersStackStorage::new(&mods);
        let t = evaluate_time_fmodifiers(&mut storage, &mods, None, 0.0, 3.0);
        let mut v = 99.0;
        evaluate_value_fmodifiers(&storage, &mods, None, &mut v, t, &|_| 0.0);
        assert_eq!(v, 3.0); // default linear generator y = x
        let mut gen = FModGenerator { mode: FCM_GENERATOR_POLYNOMIAL_FACTORISED,
            flag: 0, poly_order: 2, coefficients: vec![1.0, 1.0, 1.0, -1.0] };
        fcm_generator_verify(&mut gen);
        let mut v = 0.0; fcm_generator_evaluate(&gen, &mut v, 3.0);
        assert_eq!(v, 8.0); // (x+1)(x-1) at 3
        assert!((sinc(0.0) - 1.0).abs() < 1e-9 && sinc(1.0).abs() < 1e-9); }
    #[test] fn envelope_cycles_stepped_limits() {
        let env = FModEnvelope { data: vec![
            FcmEnvelopeData { time: 0.0, min: -1.0, max: 1.0 },
            FcmEnvelopeData { time: 10.0, min: -2.0, max: 2.0 }],
            ..FModEnvelope::default() };
        let mut v = 1.0; fcm_envelope_evaluate(&env, &mut v, 5.0);
        assert!((v - 1.5).abs() < 1e-6);
        assert_eq!(bke_fcm_envelope_find_index(&env.data, 5.0), (1, false));
        assert_eq!(bke_fcm_envelope_find_index(&env.data, 10.0), (1, true));
        let fcu = FCurveView { first_key: Some([0.0, 0.0]),
                               last_key: Some([10.0, 5.0]), modifiers_off: false };
        let cycles = FModCycles { before_mode: FCM_EXTRAPOLATE_CYCLIC_OFFSET,
                                  after_mode: FCM_EXTRAPOLATE_CYCLIC_OFFSET,
                                  ..FModCycles::default() };
        let mut storage = TFcmedCycles::default();
        assert_eq!(fcm_cycles_time(Some(&fcu), &cycles, 25.0, &mut storage), 5.0);
        // Upstream: ceil((25 - 10) / 10) = 2 cycles, times cycdy 5.
        assert_eq!(storage.cycyofs, 10.0);
        let stepped = FModStepped::default();
        assert_eq!(fcm_stepped_time(&stepped, 7.0), 6.0);
        let limits = FModLimits { flag: FCM_LIMIT_YMAX,
            rect: RectF { ymax: 2.0, ..RectF::default() } };
        let mut v = 5.0; fcm_limits_evaluate(&limits, &mut v); assert_eq!(v, 2.0); }
    #[test] fn smooth_and_bake() {
        let smooth = FModSmooth::default();
        let mut v = 0.0;
        fcm_smooth_evaluate(&smooth, &mut v, 5.0, &|_| 2.0);
        assert!((v - 2.0).abs() < 1e-6);
        let mut mods = Vec::new();
        add_fmodifier(&mut mods, FMODIFIER_TYPE_GENERATOR);
        let samples = fcurve_bake_modifiers(&mut mods, &FCurveView::default(),
                                            0, 2, &|t| t * 10.0);
        assert_eq!(samples, vec![(0.0, 0.0), (1.0, 1.0), (2.0, 2.0)]);
        assert!(mods.is_empty()); } }
