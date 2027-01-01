use crate::model::LineDirection;
use crate::settings::{Dimensions, WinLength};

/// Every place on the board where a winning line fits ("window"), and which windows run through
/// each cell. Cells and windows are plain indices.
#[derive(Debug)]
pub(crate) struct LineWindows {
    win_cells: usize,
    /// `win_cells` cells per window.
    cells: Vec<u16>,
    /// Windows through cell `i`: `windows[first_window[i]..first_window[i + 1]]`.
    windows: Vec<u16>,
    first_window: Vec<u32>,
}

impl LineWindows {
    pub(crate) fn new(dimensions: Dimensions, win_length: WinLength) -> Self {
        let win_cells = win_length.cells();
        let mut cells: Vec<u16> = Vec::new();
        let mut through: Vec<Vec<u16>> = vec![Vec::new(); dimensions.cell_count()];
        let mut window_count: u16 = 0;
        for start in dimensions.points() {
            for direction in LineDirection::ALL {
                let window: Vec<u16> = (0..win_length.get())
                    .map_while(|step| direction.walk(start, i32::try_from(step).ok()?))
                    .map_while(|point| u16::try_from(dimensions.index_of(point)?).ok())
                    .collect();
                if window.len() < win_cells {
                    continue;
                }
                for &cell in &window {
                    if let Some(windows) = through.get_mut(usize::from(cell)) {
                        windows.push(window_count);
                    }
                }
                cells.extend(window);
                window_count += 1;
            }
        }
        let mut windows = Vec::new();
        let mut first_window = vec![0];
        for of_cell in through {
            windows.extend(of_cell);
            first_window.push(windows.len() as u32);
        }
        Self {
            win_cells,
            cells,
            windows,
            first_window,
        }
    }

    pub(crate) fn window_count(&self) -> usize {
        self.cells.len() / self.win_cells
    }

    pub(crate) fn cells_of(&self, window: u16) -> &[u16] {
        let start = usize::from(window) * self.win_cells;
        self.cells
            .get(start..start + self.win_cells)
            .unwrap_or_default()
    }

    pub(crate) fn through(&self, cell: u16) -> &[u16] {
        let cell = usize::from(cell);
        let (Some(&start), Some(&end)) =
            (self.first_window.get(cell), self.first_window.get(cell + 1))
        else {
            return &[];
        };
        self.windows
            .get(start as usize..end as usize)
            .unwrap_or_default()
    }
}
