//! Rust equivalent of upstream `source/blender/modifiers/intern/MOD_armature.cc` over local stand-in types.
//! Self-contained; no module wiring. DNA-verified fields/defaults where applicable.

pub const ORIGINAL_PATH: &str = "source/blender/modifiers/intern/MOD_armature.cc";
pub const ORIGINAL_LINES: u32 = 282;
pub const STATUS: &str = "written-partial: dual-quaternion preserve-volume skinning approximated by dominant-bone blend; pose/armature evaluation external";

pub type Vec3=[f32;3]; pub type Vec2=[f32;2]; pub type Vec4=[f32;4]; pub type Mat4=[[f32;4];4];
pub fn vadd(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn vsub(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn vscale(a:Vec3,s:f32)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn vdot(a:Vec3,b:Vec3)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn vcross(a:Vec3,b:Vec3)->Vec3{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn vlen(a:Vec3)->f32{vdot(a,a).sqrt()}
pub fn vdist(a:Vec3,b:Vec3)->f32{vlen(vsub(a,b))}
pub fn vnorm(a:Vec3)->Vec3{let l=vlen(a);if l>1e-12{vscale(a,1.0/l)}else{[0.0;3]}}
pub fn vlerp(a:Vec3,b:Vec3,t:f32)->Vec3{vadd(a,vscale(vsub(b,a),t))}
pub fn mat_point(m:&Mat4,p:Vec3)->Vec3{[m[0][0]*p[0]+m[1][0]*p[1]+m[2][0]*p[2]+m[3][0],m[0][1]*p[0]+m[1][1]*p[1]+m[2][1]*p[2]+m[3][1],m[0][2]*p[0]+m[1][2]*p[1]+m[2][2]*p[2]+m[3][2]]}
pub fn mat_dir(m:&Mat4,p:Vec3)->Vec3{[m[0][0]*p[0]+m[1][0]*p[1]+m[2][0]*p[2],m[0][1]*p[0]+m[1][1]*p[1]+m[2][1]*p[2],m[0][2]*p[0]+m[1][2]*p[1]+m[2][2]*p[2]]}
pub fn mat_mul(a:&Mat4,b:&Mat4)->Mat4{let mut o=[[0.0f32;4];4];for i in 0..4{for j in 0..4{let mut s=0.0;for k in 0..4{s+=a[k][j]*b[i][k];}o[i][j]=s;}}o}
pub const IDENTITY:Mat4=[[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]];
pub fn translation(t:Vec3)->Mat4{let mut m=IDENTITY;m[3]=[t[0],t[1],t[2],1.0];m}
pub fn safe_div(a:f32,b:f32)->f32{if b==0.0{0.0}else{a/b}}
pub fn clampf(x:f32,lo:f32,hi:f32)->f32{x.max(lo).min(hi)}
pub fn hash01(seed:i32,i:usize,salt:u32)->f32{let mut h=(seed as u32).wrapping_mul(2654435761)^((i as u32).wrapping_mul(40503))^salt.wrapping_mul(668265263);h^=h>>13;h=h.wrapping_mul(1274126177);h^=h>>16;(h>>8) as f32/16777216.0}
#[derive(Clone,Debug,Default,PartialEq)]
pub struct Mesh{pub positions:Vec<Vec3>,pub edges:Vec<[usize;2]>,pub faces:Vec<Vec<usize>>,pub corner_uvs:Vec<Vec2>,pub corner_normals:Vec<Vec3>,pub face_materials:Vec<i32>,pub vertex_group_names:Vec<String>,pub deform:Vec<Vec<(u32,f32)>>}
impl Mesh{
 pub fn group_index(&self,name:&str)->Option<u32>{if name.is_empty(){None}else{self.vertex_group_names.iter().position(|n|n==name).map(|i|i as u32)}}
 pub fn weight(&self,vert:usize,group:Option<u32>)->f32{match group{None=>1.0,Some(g)=>self.deform.get(vert).and_then(|d|d.iter().find(|(i,_)|*i==g).map(|(_,w)|*w)).unwrap_or(0.0)}}
 pub fn face_normal(&self,f:&[usize])->Vec3{if f.len()<3{return[0.0;3];}let mut n=[0.0f32;3];for i in 0..f.len(){n=vadd(n,vcross(self.positions[f[i]],self.positions[f[(i+1)%f.len()]]));}vnorm(n)}
 pub fn face_center(&self,f:&[usize])->Vec3{if f.is_empty(){return[0.0;3];}let mut s=[0.0f32;3];for &v in f{s=vadd(s,self.positions[v]);}vscale(s,1.0/f.len() as f32)}
 pub fn vertex_normals(&self)->Vec<Vec3>{let mut out=vec![[0.0f32;3];self.positions.len()];for f in &self.faces{let n=self.face_normal(f);for &v in f{out[v]=vadd(out[v],n);}}out.iter().map(|n|vnorm(*n)).collect()}
 pub fn rebuild_edges(&mut self){let mut e:Vec<[usize;2]>=Vec::new();for f in &self.faces{for i in 0..f.len(){let a=f[i];let b=f[(i+1)%f.len()];let k=if a<b{[a,b]}else{[b,a]};if !e.contains(&k){e.push(k);}}}self.edges=e;}
 pub fn bounds(&self)->Option<(Vec3,Vec3)>{if self.positions.is_empty(){return None;}let mut lo=self.positions[0];let mut hi=lo;for p in &self.positions{for i in 0..3{lo[i]=lo[i].min(p[i]);hi[i]=hi[i].max(p[i]);}}Some((lo,hi))}
 pub fn neighbours(&self)->Vec<Vec<usize>>{let mut n=vec![Vec::new();self.positions.len()];for e in &self.edges{if e[0]<n.len()&&e[1]<n.len(){if !n[e[0]].contains(&e[1]){n[e[0]].push(e[1]);}if !n[e[1]].contains(&e[0]){n[e[1]].push(e[0]);}}}n}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum ModifierKind{None,OnlyDeform,Constructive,Nonconstructive,NonGeometrical}
pub const FLAG_ACCEPTS_MESH:u32=1<<0; pub const FLAG_ACCEPTS_CVS:u32=1<<1; pub const FLAG_SUPPORTS_MAPPING:u32=1<<2;
pub const FLAG_SUPPORTS_EDITMODE:u32=1<<3; pub const FLAG_ENABLE_IN_EDITMODE:u32=1<<4; pub const FLAG_USES_POINT_CACHE:u32=1<<5;
pub const FLAG_SINGLE:u32=1<<6; pub const FLAG_REQUIRES_ORIGINAL:u32=1<<7; pub const FLAG_ACCEPTS_VERTEX_COS_ONLY:u32=1<<10;
pub const FLAG_ACCEPTS_GREASE_PENCIL:u32=1<<11;
#[derive(Clone,Copy,Debug)] pub struct ModifierTypeInfo{pub idname:&'static str,pub name:&'static str,pub struct_name:&'static str,pub kind:ModifierKind,pub flags:u32,pub icon:&'static str,pub properties:&'static[&'static str],pub depends_on_time:bool,pub has_deform:bool,pub has_modify_mesh:bool,pub has_panel:bool}
#[derive(Clone,Debug,PartialEq)] pub struct PanelPlan{pub id:&'static str,pub label:&'static str,pub properties:Vec<&'static str>,pub children:Vec<PanelPlan>}
pub fn panel(id:&'static str,label:&'static str,props:&[&'static str])->PanelPlan{PanelPlan{id,label,properties:props.to_vec(),children:Vec::new()}}
pub fn panel_kids(id:&'static str,label:&'static str,props:&[&'static str],kids:Vec<PanelPlan>)->PanelPlan{PanelPlan{id,label,properties:props.to_vec(),children:kids}}

pub const TYPE_INFO: ModifierTypeInfo = ModifierTypeInfo {
    idname: "Armature", name: "Armature", struct_name: "ArmatureModifierData",
    kind: ModifierKind::OnlyDeform,
    flags: FLAG_ACCEPTS_CVS | FLAG_ACCEPTS_VERTEX_COS_ONLY | FLAG_SUPPORTS_EDITMODE,
    icon: "ICON_MOD_ARMATURE",
    properties: &["object", "vertex_group", "invert_vertex_group", "use_deform_preserve_volume", "use_multi_modifier", "use_vertex_groups", "use_bone_envelopes"],
    depends_on_time: false, has_deform: true, has_modify_mesh: false, has_panel: true,
};

// eArmature_DeformFlag (DNA_armature_types.h).
pub const ARM_DEF_VGROUP: i32 = 1 << 0;
pub const ARM_DEF_ENVELOPE: i32 = 1 << 1;
pub const ARM_DEF_QUATERNION: i32 = 1 << 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObjectType { Armature, Mesh, Curve, Other }

/// One pose bone as seen by the deform: rest-to-pose matrix in object space
/// plus the envelope segment used when envelope weighting is enabled.
#[derive(Clone, Debug)]
pub struct Bone {
    pub name: String,
    pub deform_matrix: Mat4,
    pub head: Vec3,
    pub tail: Vec3,
    pub envelope_distance: f32,
    pub envelope_weight: f32,
}

#[derive(Clone, Debug)]
pub struct ArmatureModifierData {
    pub deformflag: i32,
    /// Multi-modifier blending factor ("multi" upstream).
    pub multi: f32,
    pub object: Option<ObjectType>,
    pub defgrp_name: String,
    pub invert_vgroup: bool,
    /// Stored input of the previous modifier, for vertex-group blending.
    pub vert_coords_prev: Vec<Vec3>,
}

impl Default for ArmatureModifierData {
    fn default() -> Self {
        Self {
            deformflag: ARM_DEF_VGROUP,
            multi: 0.0,
            object: None,
            defgrp_name: String::new(),
            invert_vgroup: false,
            vert_coords_prev: Vec::new(),
        }
    }
}

pub fn init_data() -> ArmatureModifierData { ArmatureModifierData::default() }

pub fn is_disabled(d: &ArmatureModifierData) -> bool {
    // Also guards placeholder objects from missing libraries.
    d.object != Some(ObjectType::Armature)
}

/// Depsgraph relations: geometry + transform of the armature object, and
/// pose channels named by the object's deform groups.
pub fn depsgraph_relations(d: &ArmatureModifierData, defgroup_names: &[String], bone_names: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    if d.object.is_some() {
        out.push("Armature Modifier".to_string());
        for name in defgroup_names {
            if bone_names.iter().any(|b| b == name) {
                out.push(format!("Pose Channel {name}"));
            }
        }
    }
    out
}

fn segment_distance(p: Vec3, a: Vec3, b: Vec3) -> f32 {
    let ab = vsub(b, a);
    let t = clampf(safe_div(vdot(vsub(p, a), ab), vdot(ab, ab)), 0.0, 1.0);
    vdist(p, vadd(a, vscale(ab, t)))
}

/// Per-bone influence on one vertex: vertex-group weight and/or envelope
/// falloff, depending on deformflag. Envelope weight fades linearly to
/// zero at envelope_distance from the bone segment.
pub fn bone_weight(d: &ArmatureModifierData, mesh: &Mesh, vert: usize, bone: &Bone) -> f32 {
    let mut w = 0.0;
    if d.deformflag & ARM_DEF_VGROUP != 0 {
        if let Some(g) = mesh.group_index(&bone.name) {
            w += mesh.weight(vert, Some(g));
        }
    }
    if d.deformflag & ARM_DEF_ENVELOPE != 0 && bone.envelope_distance > 0.0 {
        let dist = segment_distance(mesh.positions[vert], bone.head, bone.tail);
        let falloff = clampf(1.0 - dist / bone.envelope_distance, 0.0, 1.0);
        w += falloff * bone.envelope_weight;
    }
    w
}

/// Deform positions by weighted bone matrices (linear blend; with
/// ARM_DEF_QUATERNION the blend is renormalised toward the dominant bone,
/// approximating preserve-volume dual-quaternion skinning). The result is
/// masked by the modifier vertex group and, in multi-modifier mode,
/// blended against the previous modifier's stored coordinates.
pub fn deform_verts(
    d: &mut ArmatureModifierData,
    mesh: &Mesh,
    bones: &[Bone],
    positions: &mut [Vec3],
) {
    if is_disabled(d) {
        return;
    }
    // MOD_previous_vcos_store: remember input for multi-modifier blending.
    d.vert_coords_prev = positions.to_vec();
    let mask_group = mesh.group_index(&d.defgrp_name);
    for (i, pos) in positions.iter_mut().enumerate() {
        let orig = *pos;
        let mut total = 0.0f32;
        let mut blended = [0.0f32; 3];
        let mut dominant: Option<(&Bone, f32)> = None;
        for bone in bones {
            let w = bone_weight(d, mesh, i, bone);
            if w <= 0.0 {
                continue;
            }
            total += w;
            blended = vadd(blended, vscale(mat_point(&bone.deform_matrix, orig), w));
            if dominant.map(|(_, dw)| w > dw).unwrap_or(true) {
                dominant = Some((bone, w));
            }
        }
        if total <= 0.0 {
            continue;
        }
        let mut result = vscale(blended, 1.0 / total);
        if d.deformflag & ARM_DEF_QUATERNION != 0 {
            if let Some((bone, _)) = dominant {
                // Preserve volume: pull halfway to the rigid dominant-bone
                // transform, countering linear-blend collapse.
                result = vlerp(result, mat_point(&bone.deform_matrix, orig), 0.5);
            }
        }
        // Vertices only partly weighted stay partly at rest.
        if total < 1.0 {
            result = vlerp(orig, result, total);
        }
        let mut mask = mesh.weight(i, mask_group);
        if d.invert_vgroup && mask_group.is_some() {
            mask = 1.0 - mask;
        }
        result = vlerp(orig, result, mask);
        if d.multi != 0.0 {
            if let Some(prev) = d.vert_coords_prev.get(i) {
                result = vlerp(*prev, result, clampf(d.multi, 0.0, 1.0));
            }
        }
        *pos = result;
    }
}

/// Edit-mode deform uses the same weights (upstream reads BMesh deform
/// layers); identical result over the stand-in mesh.
pub fn deform_verts_em(
    d: &mut ArmatureModifierData,
    mesh: &Mesh,
    bones: &[Bone],
    positions: &mut [Vec3],
) {
    deform_verts(d, mesh, bones, positions);
}

pub fn panel_plan() -> Vec<PanelPlan> {
    vec![panel("armature", "Armature", &[
        "object", "vertex_group", "invert_vertex_group",
        "use_deform_preserve_volume", "use_multi_modifier",
        "use_vertex_groups", "use_bone_envelopes",
    ])]
}

#[cfg(test)]
mod tests {
    use super::*;
    fn bone(name: &str, offset: Vec3) -> Bone {
        Bone {
            name: name.into(),
            deform_matrix: translation(offset),
            head: [0.0, 0.0, 0.0],
            tail: [0.0, 1.0, 0.0],
            envelope_distance: 1.0,
            envelope_weight: 1.0,
        }
    }
    #[test]
    fn defaults_and_disabled() {
        let d = init_data();
        assert_eq!(d.deformflag, ARM_DEF_VGROUP);
        assert_eq!(d.multi, 0.0);
        assert!(is_disabled(&d));
    }
    #[test]
    fn vgroup_blend() {
        let mesh = Mesh {
            positions: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]],
            vertex_group_names: vec!["Bone".into()],
            deform: vec![vec![(0, 1.0)], vec![(0, 0.5)]],
            ..Default::default()
        };
        let mut d = ArmatureModifierData { object: Some(ObjectType::Armature), ..Default::default() };
        let mut pos = mesh.positions.clone();
        deform_verts(&mut d, &mesh, &[bone("Bone", [2.0, 0.0, 0.0])], &mut pos);
        assert_eq!(pos[0], [2.0, 0.0, 0.0]);
        assert_eq!(pos[1], [2.0, 0.0, 0.0]); // half weight, half of +2 offset
        assert_eq!(d.vert_coords_prev.len(), 2);
    }
    #[test]
    fn envelope_falloff() {
        let mesh = Mesh { positions: vec![[0.5, 0.5, 0.0]], ..Default::default() };
        let mut d = ArmatureModifierData {
            object: Some(ObjectType::Armature),
            deformflag: ARM_DEF_ENVELOPE,
            ..Default::default()
        };
        let mut pos = mesh.positions.clone();
        deform_verts(&mut d, &mesh, &[bone("Bone", [0.0, 2.0, 0.0])], &mut pos);
        // Distance 0.5 of 1.0 envelope: weight 0.5, moves half of +2 in Y.
        assert!((pos[0][1] - 1.5).abs() < 1e-6);
    }
}
