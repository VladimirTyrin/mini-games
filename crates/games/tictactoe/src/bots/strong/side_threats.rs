use super::cell_threats::CellThreats;
use super::window_worth::WindowWorth;

/// One side's share of a [`super::threat_board::ThreatBoard`], kept up to date window by window.
#[derive(Debug)]
pub(crate) struct SideThreats {
    pub(crate) cells: Vec<CellThreats>,
    /// Windows one mark short of a line with no mark of the other side.
    pub(crate) winning_windows: u32,
    /// The same, two marks short.
    pub(crate) four_windows: u32,
    pub(crate) evaluation: i32,
}

impl SideThreats {
    pub(crate) fn new(cells: usize) -> Self {
        Self {
            cells: vec![CellThreats::default(); cells],
            winning_windows: 0,
            four_windows: 0,
            evaluation: 0,
        }
    }

    /// The window over `cells` was worth `old` marks of this side and is now worth `new`.
    pub(crate) fn revalue_window(
        &mut self,
        cells: &[u16],
        old: usize,
        new: usize,
        worth: &WindowWorth,
    ) {
        self.evaluation += worth.points(new) - worth.points(old);
        let one_short = worth.win_cells - 1;
        let two_short = worth.win_cells - 2;
        self.winning_windows =
            self.winning_windows + u32::from(new == one_short) - u32::from(old == one_short);
        self.four_windows =
            self.four_windows + u32::from(new == two_short) - u32::from(old == two_short);
        let (old, new) = (worth.threats(old), worth.threats(new));
        for &cell in cells {
            if let Some(threats) = self.cells.get_mut(usize::from(cell)) {
                threats.replace(old, new);
            }
        }
    }
}
