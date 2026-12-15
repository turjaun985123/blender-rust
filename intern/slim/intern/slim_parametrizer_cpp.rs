//! Parametrization drivers on top of the solver: writing UVs back
//! into the chart's flat (column-major) array, blending interactive
//! results with the original map, merging updated pin sets for live
//! unwrap, and the per-chart / live / single-iteration entry points.
//! `slim_solve`, `correct_map_surface_area_if_necessary` and
//! `setup_slim_data` are recorded as actions; a solver failure is
//! represented by invalid data and flips `succeeded` to false, as
//! upstream's exception handler does.

pub const ORIGINAL_PATH: &str = "intern/slim/intern/slim_parametrizer.cpp";
pub const ORIGINAL_LINES: u32 = 157;
pub const STATUS: &str = "written-partial: slim_solve, correct_map_surface_area_if_necessary and setup_slim_data recorded as actions, not executed";

/// Solver-state stand-in (fields touched here).
#[derive(Clone, Debug, Default)]
pub struct SlimData {
    pub valid: bool,
    pub v_o: Vec<[f64; 2]>,
    pub old_uvs: Vec<[f64; 2]>,
    pub b: Vec<usize>,
    pub bc: Vec<[f64; 2]>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    SlimSolve { iter_num: i32 },
    CorrectMapSurfaceAreaIfNecessary,
    SetupSlimData,
}

#[derive(Clone, Debug, Default)]
pub struct MatrixTransferChart {
    pub verts_num: usize,
    pub succeeded: bool,
    /// Column-major #verts×2 UV array: all u, then all v.
    pub uv_matrices: Vec<f64>,
    pub data: Option<Box<SlimData>>,
    pub actions: Vec<Action>,
}

#[derive(Clone, Debug, Default)]
pub struct PinnedVertexData {
    pub pinned_vertex_indices: Vec<i32>,
    /// Flattened row-major pin positions.
    pub pinned_vertex_positions_2d: Vec<f64>,
    pub selected_pins: Vec<i32>,
}

#[derive(Clone, Debug, Default)]
pub struct MatrixTransfer {
    pub n_iterations: i32,
    pub charts: Vec<MatrixTransferChart>,
}

/// Writes `uv` into the chart array: `uv_matrices[i] = u_i`,
/// `uv_matrices[verts + i] = v_i`. No-op for a failed chart.
fn transfer_uvs_back_to_native_part(chart: &mut MatrixTransferChart, uv: &[[f64; 2]]) {
    if !chart.succeeded {
        return;
    }
    let n = chart.verts_num;
    for i in 0..n {
        chart.uv_matrices[i] = uv[i][0];
        chart.uv_matrices[n + i] = uv[i][1];
    }
}

/// `blend · original + (1 − blend) · current`.
fn get_interactive_result_blended_with_original(blend: f32, slim_data: &SlimData) -> Vec<[f64; 2]> {
    let blend = blend as f64;
    slim_data
        .old_uvs
        .iter()
        .zip(&slim_data.v_o)
        .map(|(old, cur)| {
            [
                blend * old[0] + (1.0 - blend) * cur[0],
                blend * old[1] + (1.0 - blend) * cur[1],
            ]
        })
        .collect()
}

/// Replaces the pin set with `pinned_vertex_data`, keeping the old
/// position for pins that existed before and are not selected (the
/// user is only dragging the selected ones). All three index lists
/// are sorted; two monotone pointers walk the old/selected lists.
fn adjust_pins(slim_data: &mut SlimData, pinned_vertex_data: &PinnedVertexData) {
    if !slim_data.valid {
        return;
    }
    let indices = &pinned_vertex_data.pinned_vertex_indices;
    let positions = &pinned_vertex_data.pinned_vertex_positions_2d;
    let selected = &pinned_vertex_data.selected_pins;
    let old_indices = std::mem::take(&mut slim_data.b);
    let old_positions = std::mem::take(&mut slim_data.bc);
    slim_data.b = Vec::with_capacity(indices.len());
    slim_data.bc = Vec::with_capacity(indices.len());

    let mut old_pointer = 0;
    let mut selected_pointer = 0;
    for (new_pointer, &pinned_vertex_index) in indices.iter().enumerate() {
        slim_data.b.push(pinned_vertex_index as usize);
        while old_pointer < old_indices.len()
            && (old_indices[old_pointer] as i32) < pinned_vertex_index
        {
            old_pointer += 1;
        }
        let old_valid = old_pointer < old_indices.len()
            && old_indices[old_pointer] as i32 == pinned_vertex_index;
        while selected_pointer < selected.len() && selected[selected_pointer] < pinned_vertex_index
        {
            selected_pointer += 1;
        }
        let pin_selected =
            selected_pointer < selected.len() && selected[selected_pointer] == pinned_vertex_index;
        if !pin_selected && old_valid {
            slim_data.bc.push(old_positions[old_pointer]);
        } else {
            slim_data.bc.push([
                positions[2 * new_pointer],
                positions[2 * new_pointer + 1],
            ]);
        }
    }
}

impl MatrixTransferChart {
    /// Blended UVs back to the chart. Note the upstream order: the
    /// blend is taken first, then area correction is applied to the
    /// solver's own `v_o` (not to the blended copy being written).
    pub fn transfer_uvs_blended(&mut self, blend: f32) {
        if !self.succeeded {
            return;
        }
        let blended = get_interactive_result_blended_with_original(
            blend,
            self.data.as_ref().expect("succeeded chart has data"),
        );
        self.actions.push(Action::CorrectMapSurfaceAreaIfNecessary);
        transfer_uvs_back_to_native_part(self, &blended);
    }

    pub fn try_slim_solve(&mut self, iter_num: i32) {
        if !self.succeeded {
            return;
        }
        self.actions.push(Action::SlimSolve { iter_num });
        // Stand-in for the caught SlimFailedException.
        if !self.data.as_ref().map(|d| d.valid).unwrap_or(false) {
            self.succeeded = false;
        }
    }

    pub fn parametrize_single_iteration(&mut self) {
        self.try_slim_solve(1);
    }

    pub fn free_slim_data(&mut self) {
        self.data = None;
    }
}

impl MatrixTransfer {
    /// Live unwrap: adopt new pin positions, run 3 iterations,
    /// area-correct and write UVs back.
    pub fn parametrize_live(
        &mut self,
        chart_index: usize,
        pinned_vertex_data: &PinnedVertexData,
    ) {
        let chart = &mut self.charts[chart_index];
        if let Some(data) = chart.data.as_mut() {
            adjust_pins(data, pinned_vertex_data);
        }
        chart.try_slim_solve(3);
        chart.actions.push(Action::CorrectMapSurfaceAreaIfNecessary);
        let uv = chart.data.as_ref().map(|d| d.v_o.clone()).unwrap_or_default();
        transfer_uvs_back_to_native_part(chart, &uv);
    }

    /// Full parametrization of every chart: setup, solve
    /// `n_iterations`, area-correct, write back, free solver data.
    pub fn parametrize(&mut self) {
        for chart in self.charts.iter_mut() {
            chart.actions.push(Action::SetupSlimData);
            chart.try_slim_solve(self.n_iterations);
            chart.actions.push(Action::CorrectMapSurfaceAreaIfNecessary);
            let uv = chart.data.as_ref().map(|d| d.v_o.clone()).unwrap_or_default();
            transfer_uvs_back_to_native_part(chart, &uv);
            chart.free_slim_data();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn chart() -> MatrixTransferChart {
        MatrixTransferChart {
            verts_num: 2,
            succeeded: true,
            uv_matrices: vec![0.0; 4],
            data: Some(Box::new(SlimData {
                valid: true,
                v_o: vec![[0.1, 0.2], [0.3, 0.4]],
                old_uvs: vec![[1.0, 1.0], [0.0, 0.0]],
                b: vec![0, 2],
                bc: vec![[9.0, 9.0], [8.0, 8.0]],
            })),
            actions: Vec::new(),
        }
    }
    #[test]
    fn blended_transfer_is_column_major() {
        let mut chart = chart();
        chart.transfer_uvs_blended(0.5);
        // u: (1+.1)/2, (0+.3)/2 ; v: (1+.2)/2, (0+.4)/2
        assert_eq!(chart.uv_matrices, vec![0.55, 0.15, 0.6, 0.2]);
        assert_eq!(chart.actions, vec![Action::CorrectMapSurfaceAreaIfNecessary]);
    }
    #[test]
    fn adjust_pins_keeps_unselected_old_positions() {
        let mut chart = chart();
        let pinned = PinnedVertexData {
            pinned_vertex_indices: vec![0, 1, 2],
            pinned_vertex_positions_2d: vec![1.0, 1.0, 2.0, 2.0, 3.0, 3.0],
            selected_pins: vec![2],
        };
        let mut transfer = MatrixTransfer { n_iterations: 10, charts: vec![chart] };
        transfer.parametrize_live(0, &pinned);
        let chart = &transfer.charts[0];
        let data = chart.data.as_ref().unwrap();
        assert_eq!(data.b, vec![0, 1, 2]);
        // Pin 0 existed, unselected: old position. Pin 1 new: given.
        // Pin 2 existed but selected (dragged): given position.
        assert_eq!(data.bc, vec![[9.0, 9.0], [2.0, 2.0], [3.0, 3.0]]);
        assert_eq!(
            chart.actions,
            vec![
                Action::SlimSolve { iter_num: 3 },
                Action::CorrectMapSurfaceAreaIfNecessary
            ]
        );
        assert_eq!(chart.uv_matrices, vec![0.1, 0.3, 0.2, 0.4]);
    }
    #[test]
    fn parametrize_frees_data_and_failed_solve_marks_chart() {
        let mut bad = chart();
        bad.data.as_mut().unwrap().valid = false;
        let mut transfer = MatrixTransfer { n_iterations: 7, charts: vec![chart(), bad] };
        transfer.parametrize();
        assert!(transfer.charts[0].succeeded);
        assert!(transfer.charts[0].data.is_none());
        assert!(!transfer.charts[1].succeeded);
        assert_eq!(
            transfer.charts[0].actions,
            vec![
                Action::SetupSlimData,
                Action::SlimSolve { iter_num: 7 },
                Action::CorrectMapSurfaceAreaIfNecessary
            ]
        );
    }
}
