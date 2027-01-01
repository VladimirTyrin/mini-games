use super::cell_threats::CellThreats;

/// What a window with marks of one side alone is worth to that side, by how many it has.
#[derive(Debug)]
pub(crate) struct WindowWorth {
    pub(crate) win_cells: usize,
    threats: Vec<CellThreats>,
    points: Vec<i32>,
}

impl WindowWorth {
    pub(crate) fn new(win_cells: usize) -> Self {
        Self {
            win_cells,
            threats: (0..=win_cells)
                .map(|marks| CellThreats::of_window(marks, win_cells))
                .collect(),
            points: (0..=win_cells)
                .map(|marks| points(marks, win_cells))
                .collect(),
        }
    }

    /// To each of the window's empty cells.
    pub(crate) fn threats(&self, marks: usize) -> CellThreats {
        self.threats.get(marks).copied().unwrap_or_default()
    }

    /// To the side's evaluation.
    pub(crate) fn points(&self, marks: usize) -> i32 {
        self.points.get(marks).copied().unwrap_or_default()
    }
}

fn points(marks: usize, win_cells: usize) -> i32 {
    if marks == 0 {
        return 0;
    }
    match win_cells.saturating_sub(marks) {
        0 => 0,
        1 => 400,
        2 => 120,
        3 => 30,
        4 => 6,
        _ => 1,
    }
}
