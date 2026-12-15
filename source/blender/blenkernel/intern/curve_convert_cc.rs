//! Creating a new legacy curve from a font or curve object.
//! Depsgraph evaluation, ID copying, vfont glyph-to-curve conversion
//! and modifier evaluation are caller-supplied closures here; those
//! live integrations are the named omission.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/curve_convert.cc";
pub const ORIGINAL_LINES: u32 = 73;
pub const STATUS: &str = "written-partial: depsgraph evaluation, ID copy, vfont conversion and modifier evaluation are caller closures; dispatch and font-curve flag handling implemented";

pub type Vec3 = [f32; 3];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObjectType { Font, CurvesLegacy, Other }

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Nurb {
    pub points: Vec<Vec3>,
    pub cyclic: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Curve {
    pub name: String,
    pub object_type: ObjectType,
    pub is_3d: bool,
    pub dimensions: u8,
    pub nurbs: Vec<Nurb>,
}

impl Default for ObjectType {
    fn default() -> Self { ObjectType::Other }
}

#[derive(Clone, Debug)]
pub struct Object {
    pub object_type: ObjectType,
    pub curve: Curve,
}

/// Dimension is 3 only for 3D curves; font curves become 2D.
pub fn dimension_update(curve: &mut Curve) {
    curve.dimensions = if curve.is_3d { 3 } else { 2 };
}

fn curve_from_font_object(object: &Object,
    evaluated_nurbs: impl FnOnce(&Object) -> Vec<Nurb>) -> Curve {
    let mut new_curve = object.curve.clone();
    new_curve.nurbs = evaluated_nurbs(object);
    new_curve.object_type = ObjectType::CurvesLegacy;
    new_curve.is_3d = false;
    dimension_update(&mut new_curve);
    new_curve
}

fn curve_from_curve_object(object: &Object, apply_modifiers: bool,
    evaluated: impl FnOnce(&Object) -> Curve,
    with_modifiers: impl FnOnce(&Curve) -> Vec<Nurb>) -> Curve {
    let evaluated_curve = evaluated(object);
    let mut new_curve = evaluated_curve.clone();
    if apply_modifiers {
        new_curve.nurbs = with_modifiers(&evaluated_curve);
    }
    new_curve
}

/// `None` for objects that are neither font nor legacy curve.
pub fn curve_new_from_object(object: &Object, apply_modifiers: bool,
    font_nurbs: impl FnOnce(&Object) -> Vec<Nurb>,
    evaluated: impl FnOnce(&Object) -> Curve,
    with_modifiers: impl FnOnce(&Curve) -> Vec<Nurb>) -> Option<Curve> {
    match object.object_type {
        ObjectType::Font => Some(curve_from_font_object(object, font_nurbs)),
        ObjectType::CurvesLegacy => Some(curve_from_curve_object(
            object, apply_modifiers, evaluated, with_modifiers)),
        ObjectType::Other => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn object(object_type: ObjectType) -> Object {
        Object {
            object_type,
            curve: Curve {
                name: "Curve".to_owned(), object_type,
                is_3d: true, dimensions: 3,
                nurbs: vec![Nurb { points: vec![[0.0; 3]], cyclic: false }],
            },
        }
    }
    #[test]
    fn font_becomes_2d_legacy_curve() {
        let glyph = vec![Nurb { points: vec![[1.0, 2.0, 0.0]], cyclic: true }];
        let out = curve_new_from_object(&object(ObjectType::Font), false,
            |_| glyph.clone(), |o| o.curve.clone(), |c| c.nurbs.clone())
            .expect("curve");
        assert_eq!(out.object_type, ObjectType::CurvesLegacy);
        assert!(!out.is_3d);
        assert_eq!(out.dimensions, 2);
        assert_eq!(out.nurbs, glyph);
    }
    #[test]
    fn curve_modifiers_optional_and_other_rejected() {
        let modified = vec![Nurb { points: vec![[9.0; 3]], cyclic: false }];
        let plain = curve_new_from_object(&object(ObjectType::CurvesLegacy), false,
            |_| Vec::new(), |o| o.curve.clone(), |_| modified.clone()).expect("curve");
        assert_eq!(plain.nurbs[0].points, vec![[0.0; 3]]);
        let with_mods = curve_new_from_object(&object(ObjectType::CurvesLegacy), true,
            |_| Vec::new(), |o| o.curve.clone(), |_| modified.clone()).expect("curve");
        assert_eq!(with_mods.nurbs, modified);
        assert!(curve_new_from_object(&object(ObjectType::Other), false,
            |_| Vec::new(), |o| o.curve.clone(), |c| c.nurbs.clone()).is_none());
    }
}
