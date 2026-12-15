//! Rust port of upstream Blender file `intern/libmv/libmv/tracking/kalman_filter.h`.
//! Upstream commit: 7d892b4e. Written, unverified (write-only program).
//! MIT-licensed libmv (Copyright (c) libmv authors); no upstream code copied.
//! Kalman filter (namespace mv upstream): predict Step and
//! measurement Update with innovation covariance and Kalman gain.
//! NOTE upstream gain is hardcoded Matrix<T,6,2> and the convenience
//! Update(state,mean) overload calls Update with mismatched argument
//! order (would not compile if instantiated); both generalized here.

pub const ORIGINAL_PATH: &str = "intern/libmv/libmv/tracking/kalman_filter.h";
pub const ORIGINAL_LINES: u32 = 106;
pub const STATUS: &str = "written-partial: fixed-size Eigen matrices replaced by Vec-based matrices; upstream hardcoded 6x2 gain and broken Update overload fixed to generic N/K";

/// Dense Gaussian elimination with partial pivoting; None if singular.
pub fn solve_linear(mut a: Vec<Vec<f64>>, mut b: Vec<f64>) -> Option<Vec<f64>> {
    let n=b.len();
    for col in 0..n {
        let mut piv=col;
        for r in col+1..n { if a[r][col].abs()>a[piv][col].abs() { piv=r; } }
        if a[piv][col].abs() < 1e-300 { return None; }
        a.swap(col,piv); b.swap(col,piv);
        let d=a[col][col];
        for r in 0..n { if r!=col { let f=a[r][col]/d;
            for c in col..n { a[r][c]-=f*a[col][c]; } b[r]-=f*b[col]; } }
    }
    Some((0..n).map(|i| b[i]/a[i][i]).collect())
}
/// Smallest-eigenvalue eigenvector of a symmetric matrix (cyclic Jacobi).
pub fn smallest_eigenvector_sym(input:&[Vec<f64>])->Vec<f64>{
    let n=input.len(); let mut a=input.to_vec();
    let mut v=vec![vec![0.0;n];n]; for i in 0..n { v[i][i]=1.0; }
    for _ in 0..100 {
        let mut off=0.0; for i in 0..n { for j in i+1..n { off+=a[i][j]*a[i][j]; } }
        if off < 1e-30 { break; }
        for p in 0..n { for q in p+1..n {
            if a[p][q].abs() < 1e-300 { continue; }
            let theta=0.5*((a[q][q]-a[p][p])/a[p][q]).atan();
            let (s,c)=(theta.sin(),theta.cos());
            for k in 0..n {
                let (akp,akq)=(a[k][p],a[k][q]);
                a[k][p]=c*akp-s*akq; a[k][q]=s*akp+c*akq;
            }
            for k in 0..n {
                let (apk,aqk)=(a[p][k],a[q][k]);
                a[p][k]=c*apk-s*aqk; a[q][k]=s*apk+c*aqk;
            }
            for k in 0..n {
                let (vkp,vkq)=(v[k][p],v[k][q]);
                v[k][p]=c*vkp-s*vkq; v[k][q]=s*vkp+c*vkq;
            }
        } }
    }
    let mut idx=0; for i in 1..n { if a[i][i]<a[idx][idx] { idx=i; } }
    (0..n).map(|i| v[i][idx]).collect()
}
/// Null vector of a homogeneous system A x = 0 (least squares, |x|=1).
pub fn null_vector(rows:&[Vec<f64>], n:usize)->Vec<f64>{
    let mut ata=vec![vec![0.0;n];n];
    for row in rows { for i in 0..n { for j in 0..n { ata[i][j]+=row[i]*row[j]; } } }
    smallest_eigenvector_sym(&ata)
}
/// One Gauss-Newton / Levenberg step helper: solves (J^T J + lam I) d = -J^T r.
pub fn lm_step(jac:&[Vec<f64>], res:&[f64], lambda:f64)->Option<Vec<f64>>{
    let n=jac.first().map_or(0,|r| r.len());
    let mut ata=vec![vec![0.0;n];n]; let mut atb=vec![0.0;n];
    for (row,&r) in jac.iter().zip(res) {
        for i in 0..n { atb[i]-=row[i]*r; for j in 0..n { ata[i][j]+=row[i]*row[j]; } }
    }
    for i in 0..n { ata[i][i]+=lambda; }
    solve_linear(ata,atb)
}

pub type Matrix = Vec<Vec<f64>>;
pub type Vector = Vec<f64>;
#[derive(Clone, Debug)]
pub struct KalmanState { pub mean: Vector, pub covariance: Matrix }
fn mat_mul(a: &Matrix, b: &Matrix) -> Matrix {
    let (n,m,p) = (a.len(), b.len(), b.first().map_or(0,|r| r.len()));
    let mut out = vec![vec![0.0;p];n];
    for i in 0..n { for k in 0..m { for j in 0..p {
        out[i][j] += a[i][k]*b[k][j];
    } } }
    out
}
fn mat_vec(a: &Matrix, v: &Vector) -> Vector {
    a.iter().map(|row| row.iter().zip(v).map(|(x,y)| x*y).sum()).collect()
}
fn transpose(a: &Matrix) -> Matrix {
    let (n,m) = (a.len(), a.first().map_or(0,|r| r.len()));
    (0..m).map(|j| (0..n).map(|i| a[i][j]).collect()).collect()
}
fn mat_add(a: &Matrix, b: &Matrix) -> Matrix {
    a.iter().zip(b).map(|(ra,rb)| ra.iter().zip(rb).map(|(x,y)| x+y).collect()).collect()
}
fn mat_sub(a: &Matrix, b: &Matrix) -> Matrix {
    a.iter().zip(b).map(|(ra,rb)| ra.iter().zip(rb).map(|(x,y)| x-y).collect()).collect()
}
fn identity(n: usize) -> Matrix {
    let mut m = vec![vec![0.0;n];n];
    for i in 0..n { m[i][i]=1.0; }
    m
}
fn inverse(a: &Matrix) -> Option<Matrix> {
    let n = a.len();
    let mut cols = Vec::new();
    for j in 0..n {
        let mut e = vec![0.0;n]; e[j]=1.0;
        cols.push(solve_linear(a.clone(), e)?);
    }
    Some(transpose(&cols))
}
fn from_row_major(data: &[f64], rows: usize, cols: usize) -> Matrix {
    (0..rows).map(|i| data[i*cols..(i+1)*cols].to_vec()).collect()
}

/// Kalman filter with state dimension N and measurement dimension K
/// (upstream template parameters; row-major constructor data).
#[derive(Clone, Debug)]
pub struct KalmanFilter {
    pub state_transition: Matrix,       // N x N
    pub observation: Matrix,            // K x N
    pub process_covariance: Matrix,     // N x N
    pub default_measurement_covariance: Matrix, // K x K
}
impl KalmanFilter {
    pub fn new(state_transition: Matrix, observation: Matrix,
               process_covariance: Matrix,
               default_measurement_covariance: Matrix) -> Self {
        Self { state_transition, observation, process_covariance,
               default_measurement_covariance }
    }
    pub fn from_row_major(n: usize, k: usize,
        state_transition_data: &[f64], observation_data: &[f64],
        process_covariance_data: &[f64],
        default_measurement_covariance_data: &[f64]) -> Self {
        Self::new(from_row_major(state_transition_data,n,n),
                  from_row_major(observation_data,k,n),
                  from_row_major(process_covariance_data,n,n),
                  from_row_major(default_measurement_covariance_data,k,k))
    }
    /// Predict: mean = F mean; covariance = F P F^T + Q.
    pub fn step(&self, state: &mut KalmanState) {
        state.mean = mat_vec(&self.state_transition, &state.mean);
        state.covariance = mat_add(
            &mat_mul(&mat_mul(&self.state_transition,&state.covariance),
                     &transpose(&self.state_transition)),
            &self.process_covariance);
    }
    /// Update with explicit measurement covariance.
    pub fn update(&self, measurement_mean: &Vector,
                  measurement_covariance: &Matrix, state: &mut KalmanState) {
        let predicted = mat_vec(&self.observation,&state.mean);
        let innovation: Vector = measurement_mean.iter().zip(&predicted)
            .map(|(a,b)| a-b).collect();
        let innovation_cov = mat_add(
            &mat_mul(&mat_mul(&self.observation,&state.covariance),
                     &transpose(&self.observation)),
            measurement_covariance);
        let inv = match inverse(&innovation_cov) { Some(m) => m, None => return };
        // Kalman gain K = P H^T S^-1  (N x K; upstream hardcoded 6x2).
        let gain = mat_mul(&mat_mul(&state.covariance,&transpose(&self.observation)),&inv);
        let delta = mat_vec(&gain,&innovation);
        for i in 0..state.mean.len() { state.mean[i] += delta[i]; }
        let n = state.mean.len();
        state.covariance = mat_mul(
            &mat_sub(&identity(n),&mat_mul(&gain,&self.observation)),
            &state.covariance);
    }
    /// Update with the default measurement covariance.
    pub fn update_default(&self, state: &mut KalmanState, measurement_mean: &Vector) {
        let cov = self.default_measurement_covariance.clone();
        self.update(measurement_mean,&cov,state);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn constant_velocity_tracking() {
        // State (position, velocity), observe position.
        let kf = KalmanFilter::from_row_major(2,1,
            &[1.0,1.0, 0.0,1.0], &[1.0,0.0],
            &[0.01,0.0, 0.0,0.01], &[0.1]);
        let mut state = KalmanState { mean: vec![0.0,1.0],
            covariance: vec![vec![1.0,0.0],vec![0.0,1.0]] };
        for step in 1..=10 {
            kf.step(&mut state);
            kf.update_default(&mut state,&vec![step as f64]);
        }
        assert!((state.mean[0]-10.0).abs() < 0.5);
        assert!((state.mean[1]-1.0).abs() < 0.5);
    }
}
