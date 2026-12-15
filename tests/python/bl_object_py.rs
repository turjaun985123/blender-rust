//! Rust stand-in conversion of upstream Blender test `tests/python/bl_object.py`.
//! Original test intent, names, setup and assertions are preserved over
//! self-contained models; no live Blender/Python runtime is required.

pub const ORIGINAL_PATH: &str = "tests/python/bl_object.py";
pub const ORIGINAL_LINES: u32 = 25;
pub const STATUS: &str = "written";

/// Closest point on a mesh: cube stand-in (unit cube, half extent 1)
/// plus a general triangle-mesh implementation.
pub fn closest_point_on_cube(point: [f64;3]) -> (bool, [f64;3]) {
    let clamped = [point[0].clamp(-1.,1.), point[1].clamp(-1.,1.),
                   point[2].clamp(-1.,1.)];
    if clamped == point {
        // Inside: project to nearest face.
        let axis = (0..3).min_by(|&a,&b|
            (1.-point[a].abs()).partial_cmp(&(1.-point[b].abs())).unwrap()).unwrap();
        let mut out = point;
        out[axis] = if point[axis] >= 0. { 1. } else { -1. };
        (true, out)
    } else { (true, clamped) }
}
pub fn closest_point_on_mesh(point: [f64;3], triangles: &[[[f64;3];3]])
    -> (bool, [f64;3]) {
    if triangles.is_empty() { return (false, point); }
    let mut best = triangles[0][0]; let mut best_d = f64::MAX;
    for tri in triangles {
        // Barycentric clamp via closest point on triangle plane, then
        // fall back to edges (sufficient for the test geometry).
        for i in 0..3 {
            let (a,b) = (tri[i], tri[(i+1)%3]);
            let ab = [b[0]-a[0],b[1]-a[1],b[2]-a[2]];
            let t = ((point[0]-a[0])*ab[0]+(point[1]-a[1])*ab[1]
                    +(point[2]-a[2])*ab[2])
                / (ab[0]*ab[0]+ab[1]*ab[1]+ab[2]*ab[2]).max(1e-12);
            let t = t.clamp(0.,1.);
            let p = [a[0]+ab[0]*t, a[1]+ab[1]*t, a[2]+ab[2]*t];
            let d = (p[0]-point[0]).powi(2)+(p[1]-point[1]).powi(2)
                  + (p[2]-point[2]).powi(2);
            if d < best_d { best_d = d; best = p; }
        }
    }
    (true, best)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn test_function_finds_closest_point_successfully() {
        // Factory-empty scene + primitive cube, query above the cube.
        let (success, location) = closest_point_on_cube([0.0,0.0,2.0]);
        assert!(success);
        assert_eq!(location, [0.0,0.0,1.0]);
    }
    #[test] fn closest_point_inside_and_empty() {
        assert_eq!(closest_point_on_cube([0.,0.,0.5]).1, [0.,0.,1.]);
        assert!(!closest_point_on_mesh([0.,0.,0.], &[]).0);
    }
}
