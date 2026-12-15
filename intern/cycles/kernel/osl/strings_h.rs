
//! OSL interned strings: attribute, space and closure parameter names.
//! Own-word Rust mirror: shader/kernel logic over plain stand-in types;
//! no upstream code reproduced. Host/GPU/OSL runtime hooks are inputs.
pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/osl/strings.h";
pub const ORIGINAL_LINES: u32 = 144;
pub const STATUS: &str = "written";
pub type Vec3 = [f32; 3];
pub type Color = [f32; 3];
pub fn clampf(x: f32, lo: f32, hi: f32) -> f32 { if lo <= hi { x.clamp(lo, hi) } else { x.clamp(hi, lo) } }
pub fn sat(x: f32) -> f32 { clampf(x, 0.0, 1.0) }
pub fn mixf(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }
pub fn safe_div(a: f32, b: f32) -> f32 { if b != 0.0 { a / b } else { 0.0 } }
pub fn vadd(a: Vec3, b: Vec3) -> Vec3 { [a[0]+b[0], a[1]+b[1], a[2]+b[2]] }
pub fn vsub(a: Vec3, b: Vec3) -> Vec3 { [a[0]-b[0], a[1]-b[1], a[2]-b[2]] }
pub fn vscale(a: Vec3, s: f32) -> Vec3 { [a[0]*s, a[1]*s, a[2]*s] }
pub fn vmul(a: Vec3, b: Vec3) -> Vec3 { [a[0]*b[0], a[1]*b[1], a[2]*b[2]] }
pub fn vdot(a: Vec3, b: Vec3) -> f32 { a[0]*b[0] + a[1]*b[1] + a[2]*b[2] }
pub fn vlen(a: Vec3) -> f32 { vdot(a, a).sqrt() }
pub fn vnorm(a: Vec3) -> Vec3 { let l = vlen(a); if l > 0.0 { vscale(a, 1.0/l) } else { [0.0;3] } }
pub fn vcross(a: Vec3, b: Vec3) -> Vec3 { [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]] }
pub fn vmax0(a: Vec3) -> Vec3 { [a[0].max(0.0), a[1].max(0.0), a[2].max(0.0)] }
pub fn hash_u32(mut x: u32) -> u32 { x ^= x >> 16; x = x.wrapping_mul(0x7feb_352d); x ^= x >> 15; x = x.wrapping_mul(0x846c_a68b); x ^= x >> 16; x }
pub fn hash_f32(x: u32) -> f32 { (hash_u32(x) >> 8) as f32 * (1.0/16_777_216.0) }
/// Closure stand-in: kind tag plus linear weight (colour already folded in).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Closure { pub kind: &'static str, pub weight: Color }
impl Closure { pub fn new(kind: &'static str, weight: Color) -> Self { Self { kind, weight } } }
/// OSL node descriptor (own words): socket names only.
#[derive(Clone, Copy, Debug)]
pub struct ShaderDesc { pub name: &'static str, pub inputs: &'static [&'static str], pub outputs: &'static [&'static str] }
/// Interned attribute/space names known to OSL host (identifiers).
pub const STRINGS: &[&str] = &[", 0ull)

OSL_DEVICE_STRING(u_common, ", ", 14645198576927606093ull)
OSL_DEVICE_STRING(u_world, ", ", 16436542438370751598ull)
OSL_DEVICE_STRING(u_shader, ", ", 4279676006089868ull)
OSL_DEVICE_STRING(u_object, ", ", 973692718279674627ull)
OSL_DEVICE_STRING(u_ndc, ", ", 5148305047403260775ull)
OSL_DEVICE_STRING(u_screen, ", ", 14159088609039777114ull)
OSL_DEVICE_STRING(u_camera, ", ", 2159505832145726196ull)
OSL_DEVICE_STRING(u_raster, ", ", 7759263238610201778ull)

OSL_DEVICE_STRING(u_colorsystem, ", ", 1390623632464445670ull)

OSL_DEVICE_STRING(u_object_location, ", ", 7846190347358762897ull)
OSL_DEVICE_STRING(u_object_color, ", ", 12695623857059169556ull)
OSL_DEVICE_STRING(u_object_alpha, ", ", 11165053919428293151ull)
OSL_DEVICE_STRING(u_object_index, ", ", 6588325838217472556ull)
OSL_DEVICE_STRING(u_object_is_light, ", ", 13979755312845091842ull)
OSL_DEVICE_STRING(u_object_random, ", ", 15789063994977955884ull)

OSL_DEVICE_STRING(u_material_index, ", ", 741770758159634623ull)

OSL_DEVICE_STRING(u_particle_index, ", ", 9489711748229903784ull)
OSL_DEVICE_STRING(u_particle_random, ", ", 17993722202766855761ull)
OSL_DEVICE_STRING(u_particle_age, ", ", 7380730644710951109ull)
OSL_DEVICE_STRING(u_particle_lifetime, ", ", 16576828923156200061ull)
OSL_DEVICE_STRING(u_particle_location, ", ", 10309536211423573010ull)
OSL_DEVICE_STRING(u_particle_rotation, ", ", 17858543768041168459ull)
OSL_DEVICE_STRING(u_particle_size, ", ", 16461524249715420389ull)
OSL_DEVICE_STRING(u_particle_velocity, ", ", 13199101248768308863ull)
OSL_DEVICE_STRING(u_particle_angular_velocity,
                  ", ",
                  16327930120486517910ull)

OSL_DEVICE_STRING(u_bump_map_normal, ", ", 9592102745179132106ull)
OSL_DEVICE_STRING(u_curve_length, ", ", 11423459517663715453ull)
OSL_DEVICE_STRING(u_curve_random, ", ", 15293085049960492358ull)
OSL_DEVICE_STRING(u_curve_tangent_normal, ", ", 12301397394034985633ull)
OSL_DEVICE_STRING(u_curve_thickness, ", ", 10605802038397633852ull)
OSL_DEVICE_STRING(u_geom_dupli_generated, ", ", 6715607178003388908ull)
OSL_DEVICE_STRING(u_geom_dupli_uv, ", ", 1294253317490155849ull)
OSL_DEVICE_STRING(u_geom_name, ", ", 13606338128269760050ull)
OSL_DEVICE_STRING(u_geom_numpolyvertices, ", ", 382043551489988826ull)
OSL_DEVICE_STRING(u_geom_polyvertices, ", ", 1345577201967881769ull)
OSL_DEVICE_STRING(u_geom_trianglevertices, ", ", 17839267571524187074ull)
OSL_DEVICE_STRING(u_geom_undisplaced, ", ", 12431586303019276305ull)
OSL_DEVICE_STRING(u_geom_radiance, ", ", 14074080478119832841ull)
OSL_DEVICE_STRING(u_is_curve, ", ", 129742495633653138ull)
OSL_DEVICE_STRING(u_is_point, ", ", 2511357849436175953ull)
OSL_DEVICE_STRING(u_is_smooth, ", ", 857544214094480123ull)
OSL_DEVICE_STRING(u_normal_map_normal, ", ", 10718948685686827073ull)
OSL_DEVICE_STRING(u_point_position, ", ", 15684484280742966916ull)
OSL_DEVICE_STRING(u_point_radius, ", ", 9956381140398668479ull)
OSL_DEVICE_STRING(u_point_random, ", ", 5632627207092325544ull)

OSL_DEVICE_STRING(u_path_ray_length, ", ", 16391985802412544524ull)
OSL_DEVICE_STRING(u_path_ray_depth, ", ", 16643933224879500399ull)
OSL_DEVICE_STRING(u_path_diffuse_depth, ", ", 13191651286699118408ull)
OSL_DEVICE_STRING(u_path_glossy_depth, ", ", 15717768399057252940ull)
OSL_DEVICE_STRING(u_path_transparent_depth, ", ", 7821650266475578543ull)
OSL_DEVICE_STRING(u_path_transmission_depth, ", ", 15113408892323917624ull)
OSL_DEVICE_STRING(u_path_portal_depth, ", ", 12594534445945123289ull)

OSL_DEVICE_STRING(u_sensor_size, ", ", 7525693591727141378ull)
OSL_DEVICE_STRING(u_image_resolution, ", ", 5199143367706113607ull)
OSL_DEVICE_STRING(u_aperture_aspect_ratio, ", ", 8708221138893210943ull)
OSL_DEVICE_STRING(u_aperture_size, ", ", 3708482920470008383ull)
OSL_DEVICE_STRING(u_aperture_position, ", ", 12926784411960338650ull)
OSL_DEVICE_STRING(u_focal_distance, ", ", 7162995161881858159ull)

OSL_DEVICE_STRING(u_resolution, ", ", 2307859618413965908ull)
OSL_DEVICE_STRING(u_channels, ", ", 12748693449878651001ull)
OSL_DEVICE_STRING(u_format, ", ", 17018903787179094860ull)
OSL_DEVICE_STRING(u_fileformat, ", ", 4858431823914058665ull)
OSL_DEVICE_STRING(u_colorspace, ", ", 8710743381164964946ull)
OSL_DEVICE_STRING(u_exists, ", ", 11446133498368803600ull)
OSL_DEVICE_STRING(u_averagecolor, ", ", 3004396188475227877ull)

OSL_DEVICE_STRING(u_distance, ", ", 5661183123366514158ull)
OSL_DEVICE_STRING(u_index, ", ", 15907549540151602841ull)
OSL_DEVICE_STRING(u_trace, ", ", 13264932728578201327ull)
OSL_DEVICE_STRING(u_traceset_only_local, ", ", 12891670648956128852ull)
OSL_DEVICE_STRING(u_traceset_raycast, ", ", 2367107625979882517ull)
OSL_DEVICE_STRING(u_hit, ", ", 7529033939518063282ull)
OSL_DEVICE_STRING(u_hitdist, ", ", 17066342024105335641ull)
OSL_DEVICE_STRING(u_hitself, ", ", 12209754783026028319ull)
OSL_DEVICE_STRING(u_N, ", ", 4171503098073482778ull)
OSL_DEVICE_STRING(u_Ng, ", ", 8876595286590780628ull)
OSL_DEVICE_STRING(u_P, ", ", 6583699458582498608ull)
OSL_DEVICE_STRING(u_I, ", ", 939471844073562180ull)
OSL_DEVICE_STRING(u_u, ", ", 24377992418299859ull)
OSL_DEVICE_STRING(u_v, ", ", 5318568133543929321ull)

OSL_DEVICE_STRING(u_scene_time, ", ", 18068208390528818485ull)
OSL_DEVICE_STRING(u_scene_frame, ", ", 4156453089429035495ull)

OSL_DEVICE_STRING(u_beckmann, ", ", 14712237670914973463ull)
OSL_DEVICE_STRING(u_ggx, ", ", 11253504724482777663ull)
OSL_DEVICE_STRING(u_multi_ggx, ", ", 16842698693386468366ull)
OSL_DEVICE_STRING(u_single_ggx, ", ", 5831584516734923948ull)

OSL_DEVICE_STRING(u_ashikhmin_shirley, ", ", 11318482998918370922ull)
OSL_DEVICE_STRING(u_burley, ", ", 186330084368958868ull)
OSL_DEVICE_STRING(u_random_walk, ", ", 11360609267673527222ull)
OSL_DEVICE_STRING(u_random_walk_skin, ", ", 3096325052680726300ull)
OSL_DEVICE_STRING(u_random_walk_legacy, "];

pub fn is_known(name:&str)->bool{STRINGS.contains(&name)}
pub fn lookup(name:&str)->Option<usize>{STRINGS.iter().position(|s|*s==name)}
/// Device string stand-in: hash on GPU, interned id on CPU.
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct DeviceString(pub u64);
pub fn make_string(name:&str)->DeviceString{let mut h=1469598103934665603u64;for b in name.bytes(){h^=b as u64;h=h.wrapping_mul(1099511628211);}DeviceString(h)}
#[cfg(test)] mod tests{use super::*;#[test]fn known(){assert!(is_known("scene:time"));assert!(is_known("geom:uv")||is_known("NDC"));assert_ne!(make_string("a"),make_string("b"));}}
