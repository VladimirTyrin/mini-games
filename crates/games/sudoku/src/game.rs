use std::collections::VecDeque;

use mg_core::{
    Awaiting, Clock, CommandError, CoreRng, Game, GameInfo, Outcome, OutcomeKind, PlayerSpec,
    ScoreKind, SetupError, Slot, StateHasher, Status, Viewer,
};

use crate::io::{Command, WorldEvent};
use crate::model::{Cell, CellChange, CellIndex, Digit, Grid, UndoStep};
use crate::rules::{Phase, Refusal, UNDO_DEPTH, generate};
use crate::settings::{Checking, Level, Settings};
use crate::view::View;

const PLAYER: Slot = Slot::new(0);

#[derive(Clone, Debug)]
pub struct Sudoku {
    settings: Settings,
    phase: Phase,
    grid: Grid,
    /// Oldest first; at most [`UNDO_DEPTH`] moves.
    history: VecDeque<UndoStep>,
    last_changed: Option<CellIndex>,
}

impl Sudoku {
    pub fn settings(&self) -> &Settings {
        &self.settings
    }

    pub fn phase(&self) -> Phase {
        self.phase
    }

    pub fn grid(&self) -> &Grid {
        &self.grid
    }

    fn place(&mut self, cell: CellIndex, digit: Digit) -> Result<UndoStep, Refusal> {
        let before = self.grid.at(cell);
        match before {
            Cell::Given(_) => return Err(Refusal::GivenCell),
            Cell::Filled(placed) if placed == digit => return Err(Refusal::SameDigit),
            Cell::Filled(_) | Cell::Open(_) => {}
        }
        let mut changes = vec![CellChange { cell, before }];
        self.grid.put(cell, Cell::Filled(digit));
        for peer in cell.peers() {
            if let Cell::Open(notes) = self.grid.at(peer)
                && notes.contains(digit)
            {
                changes.push(CellChange {
                    cell: peer,
                    before: Cell::Open(notes),
                });
                self.grid.put(peer, Cell::Open(notes.without(digit)));
            }
        }
        Ok(UndoStep { changes })
    }

    fn erase(&mut self, cell: CellIndex) -> Result<UndoStep, Refusal> {
        let before = self.grid.at(cell);
        match before {
            Cell::Given(_) => return Err(Refusal::GivenCell),
            Cell::Open(notes) if notes.is_empty() => return Err(Refusal::NothingToErase),
            Cell::Filled(_) | Cell::Open(_) => {}
        }
        self.grid.put(cell, Cell::BLANK);
        Ok(UndoStep {
            changes: vec![CellChange { cell, before }],
        })
    }

    fn toggle_note(&mut self, cell: CellIndex, digit: Digit) -> Result<UndoStep, Refusal> {
        let before = self.grid.at(cell);
        let notes = match before {
            Cell::Given(_) => return Err(Refusal::GivenCell),
            Cell::Filled(_) => return Err(Refusal::CellFilled),
            Cell::Open(notes) => notes,
        };
        self.grid.put(cell, Cell::Open(notes.toggled(digit)));
        Ok(UndoStep {
            changes: vec![CellChange { cell, before }],
        })
    }

    fn undo(&mut self) -> Result<(), Refusal> {
        let step = self.history.pop_back().ok_or(Refusal::NothingToUndo)?;
        for change in step.changes.iter().rev() {
            self.grid.put(change.cell, change.before);
        }
        self.last_changed = step.changes.first().map(|change| change.cell);
        Ok(())
    }

    fn record(&mut self, step: UndoStep) {
        self.last_changed = step.changes.first().map(|change| change.cell);
        if self.history.len() == UNDO_DEPTH {
            self.history.pop_front();
        }
        self.history.push_back(step);
        if self.grid.is_full() && self.grid.conflicts().next().is_none() {
            self.phase = Phase::Solved;
        }
    }

    fn shows_conflicts(&self) -> bool {
        match self.settings.checking {
            Checking::Live => true,
            Checking::WhenFull => self.grid.is_full(),
        }
    }
}

impl Game for Sudoku {
    type Settings = Settings;
    type Command = Command;
    type WorldEvent = WorldEvent;
    type View = View;
    type Secret = ();
    type Refusal = Refusal;

    const INFO: GameInfo = GameInfo {
        id: "sudoku",
        name: "Sudoku",
        min_players: 1,
        max_players: 1,
        has_bots: false,
        cooperative: true,
        scores: ScoreKind::WinFlag,
    };

    fn new(settings: &Settings, players: &[PlayerSpec]) -> Result<Self, SetupError> {
        SetupError::check_player_count(
            players.len(),
            Self::INFO.min_players,
            Self::INFO.max_players,
        )?;
        if players.iter().any(|player| !player.is_human()) {
            return Err(SetupError::InvalidPlayers("Sudoku has no bots".into()));
        }
        Ok(Self {
            settings: *settings,
            phase: Phase::Dealing,
            grid: Grid::default(),
            history: VecDeque::new(),
            last_changed: None,
        })
    }

    fn clock(&self) -> Clock {
        Clock::TurnBased
    }

    fn apply_command(
        &mut self,
        slot: Slot,
        command: &Command,
    ) -> Result<(), CommandError<Refusal>> {
        if slot != PLAYER {
            return Err(CommandError::NotPlaying);
        }
        match self.phase {
            Phase::Dealing => return Err(CommandError::Illegal(Refusal::NotDealtYet)),
            Phase::Solved | Phase::Abandoned => return Err(CommandError::GameOver),
            Phase::Playing => {}
        }
        let step = match *command {
            Command::Place { cell, digit } => self.place(cell, digit),
            Command::Erase { cell } => self.erase(cell),
            Command::ToggleNote { cell, digit } => self.toggle_note(cell, digit),
            Command::Undo => return self.undo().map_err(CommandError::Illegal),
        };
        self.record(step.map_err(CommandError::Illegal)?);
        Ok(())
    }

    fn roll_world(&self, rng: &mut CoreRng) -> Vec<WorldEvent> {
        if self.phase == Phase::Dealing {
            vec![WorldEvent::PuzzleDealt(generate(self.settings.level, rng))]
        } else {
            Vec::new()
        }
    }

    fn apply_world(&mut self, event: &WorldEvent) -> Result<(), CommandError<Refusal>> {
        let WorldEvent::PuzzleDealt(givens) = event;
        if self.phase != Phase::Dealing {
            return Err(CommandError::Illegal(Refusal::AlreadyDealt));
        }
        self.grid = Grid::dealt(givens).ok_or(CommandError::Illegal(Refusal::ClashingDeal))?;
        self.phase = if self.grid.is_full() {
            Phase::Solved
        } else {
            Phase::Playing
        };
        Ok(())
    }

    fn drop_player(&mut self, slot: Slot) {
        if slot == PLAYER && !self.phase.is_over() {
            self.phase = Phase::Abandoned;
        }
    }

    /// The player's turn even while `Dealing`: the authority deals in the very first frame.
    fn awaiting(&self) -> Awaiting {
        if self.phase.is_over() {
            Awaiting::Nobody
        } else {
            Awaiting::Turn(PLAYER)
        }
    }

    fn status(&self) -> Status {
        let kind = match self.phase {
            Phase::Dealing | Phase::Playing => return Status::InProgress,
            Phase::Solved => OutcomeKind::Victory,
            Phase::Abandoned => OutcomeKind::Defeat,
        };
        Status::Finished(Outcome {
            kind,
            winners: Vec::new(),
            scores: vec![i64::from(kind == OutcomeKind::Victory)],
        })
    }

    fn view(&self, _viewer: Viewer) -> View {
        View {
            level: self.settings.level,
            checking: self.settings.checking,
            phase: self.phase,
            cells: self.grid.cells().to_vec(),
            conflicts: if self.shows_conflicts() {
                self.grid.conflicts().collect()
            } else {
                Vec::new()
            },
            placed: std::array::from_fn(|bit| {
                Digit::new(bit as u32 + 1).map_or(0, |digit| {
                    u8::try_from(self.grid.count_of(digit)).unwrap_or(u8::MAX)
                })
            }),
            can_undo: !self.history.is_empty(),
            last_changed: self.last_changed,
        }
    }

    fn hash_state(&self, hasher: &mut StateHasher) {
        hasher.u8(match self.settings.level {
            Level::Easy => 0,
            Level::Medium => 1,
            Level::Hard => 2,
            Level::Expert => 3,
        });
        hasher.u8(match self.settings.checking {
            Checking::WhenFull => 0,
            Checking::Live => 1,
        });
        hasher.u8(match self.phase {
            Phase::Dealing => 0,
            Phase::Playing => 1,
            Phase::Solved => 2,
            Phase::Abandoned => 3,
        });
        for cell in self.grid.cells() {
            hash_cell(hasher, *cell);
        }
        hasher.length(self.history.len());
        for step in &self.history {
            hasher.length(step.changes.len());
            for change in &step.changes {
                hasher.u32(change.cell.get());
                hash_cell(hasher, change.before);
            }
        }
        hasher.u32(self.last_changed.map_or(u32::MAX, CellIndex::get));
    }
}

fn hash_cell(hasher: &mut StateHasher, cell: Cell) {
    match cell {
        Cell::Given(digit) => {
            hasher.u8(0);
            hasher.u8(digit.get());
        }
        Cell::Filled(digit) => {
            hasher.u8(1);
            hasher.u8(digit.get());
        }
        Cell::Open(notes) => {
            hasher.u8(2);
            hasher.u16(notes.bits());
        }
    }
}
