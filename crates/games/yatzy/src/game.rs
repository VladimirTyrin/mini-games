use mg_core::{
    Awaiting, Clock, CommandError, CoreRng, Game, GameInfo, Outcome, OutcomeKind, PlayerSpec,
    ScoreKind, SetupError, Slot, StateHasher, Status, Viewer,
};

use crate::io::{Command, WorldEvent};
use crate::model::{Category, Dice, DiceSet, Face, Points, Seats, Sheet, Table, hash_dice};
use crate::rules::{EndReason, Refusal, THROWS_PER_TURN, can_give, points_for, possible_points};
use crate::settings::{DiceMode, Settings};
use crate::view::{CategoryPoints, Entry, SheetView, TableDice, View};

const MAX_SEATS: u8 = 4;

/// How long a throw rolls on screen, with a moment to read it.
const THROW_SETTLE_MS: u32 = 1_250;
/// A line just written, seen before the next player throws.
const ENTRY_SETTLE_MS: u32 = 900;

/// Players take turns to fill a sheet of fifteen categories, one a turn; most points win. The
/// dice are thrown here or on a real table ([`DiceMode`]); the mode decides only how a turn's
/// result gets here, the rest of the state does not depend on it.
#[derive(Clone, Debug)]
pub struct Yatzy {
    dice_mode: DiceMode,
    seats: Seats,
    sheets: Vec<Sheet>,
    /// `None` once the game is over.
    turn: Option<Slot>,
    table: Table,
    throw_count: u32,
    /// Everything written, oldest first: at most one entry a line of every sheet.
    entries: Vec<Entry>,
    end: Option<EndReason>,
}

impl Yatzy {
    pub(crate) fn table(&self) -> Table {
        self.table
    }

    pub(crate) fn sheet(&self, slot: Slot) -> Option<&Sheet> {
        self.sheets.get(slot.index())
    }

    pub(crate) fn turn(&self) -> Option<Slot> {
        self.turn
    }

    fn end(&mut self, reason: EndReason) {
        self.end = Some(reason);
        self.turn = None;
        self.table = Table::Empty;
    }

    /// The turn goes to the next seat in play with a line to fill, or the game is over.
    fn pass_turn_from(&mut self, slot: Slot) {
        self.table = Table::Empty;
        let mut next = slot;
        for _ in 0..self.seats.count() {
            let Some(candidate) = self.seats.next_after(next) else {
                break;
            };
            if self.sheet(candidate).is_some_and(|sheet| !sheet.is_full()) {
                self.turn = Some(candidate);
                return;
            }
            next = candidate;
        }
        self.end(EndReason::SheetsFull);
    }

    fn free_line(
        &mut self,
        slot: Slot,
        category: Category,
    ) -> Result<&mut Sheet, CommandError<Refusal>> {
        self.sheets
            .get_mut(slot.index())
            .filter(|sheet| sheet.get(category).is_none())
            .ok_or(CommandError::Illegal(Refusal::CategoryTaken))
    }

    fn write(&mut self, entry: Entry) -> Result<(), CommandError<Refusal>> {
        self.free_line(entry.slot, entry.category)?
            .set(entry.category, Some(entry.points));
        self.entries.push(entry);
        self.pass_turn_from(entry.slot);
        Ok(())
    }

    fn throw(&mut self, thrown: DiceSet) -> Result<(), CommandError<Refusal>> {
        let (before, throws) = match self.table {
            Table::Empty => (None, 0),
            Table::Lying { dice, throws, .. } => (Some(dice), throws),
            Table::Rolling { .. } => return Err(CommandError::Busy),
        };
        if throws >= THROWS_PER_TURN {
            return Err(CommandError::Illegal(Refusal::NoThrowsLeft));
        }
        if thrown.is_empty() {
            return Err(CommandError::Illegal(Refusal::NoDiceToThrow));
        }
        if before.is_none() && thrown != DiceSet::ALL {
            return Err(CommandError::Illegal(Refusal::FirstThrowTakesAllDice));
        }
        self.table = Table::Rolling {
            before,
            thrown,
            throws: throws.saturating_add(1),
        };
        Ok(())
    }

    fn undoable_entry(&self) -> Option<&Entry> {
        self.entries
            .last()
            .filter(|_| self.dice_mode.has_real_dice() && self.end.is_none())
    }

    fn undo(&mut self, slot: Slot) -> Result<(), CommandError<Refusal>> {
        if !self.dice_mode.has_real_dice() {
            return Err(CommandError::Illegal(Refusal::WrongDiceMode));
        }
        let Some(entry) = self.undoable_entry().copied() else {
            return Err(CommandError::Illegal(Refusal::NothingToUndo));
        };
        if entry.slot != slot {
            return Err(CommandError::Illegal(Refusal::NotYourEntry));
        }
        self.entries.pop();
        if let Some(sheet) = self.sheets.get_mut(slot.index()) {
            sheet.set(entry.category, None);
        }
        self.turn = Some(slot);
        self.table = entry.dice.map_or(Table::Empty, Table::entered);
        Ok(())
    }

    fn winners(&self) -> Vec<Slot> {
        if self.end.is_none() || self.end == Some(EndReason::Abandoned) {
            return Vec::new();
        }
        let totals = |slot: &Slot| self.sheet(*slot).map(Sheet::total);
        let best = self.seats.in_play().filter_map(|slot| totals(&slot)).max();
        self.seats
            .in_play()
            .filter(|slot| totals(slot) == best)
            .collect()
    }
}

impl Game for Yatzy {
    type Settings = Settings;
    type Command = Command;
    type WorldEvent = WorldEvent;
    type View = View;
    type Secret = ();
    type Refusal = Refusal;

    const INFO: GameInfo = GameInfo {
        id: "yatzy",
        name: "Yatzy",
        min_players: 1,
        max_players: MAX_SEATS,
        has_bots: true,
        cooperative: false,
        scores: ScoreKind::Points,
    };

    fn new(settings: &Settings, players: &[PlayerSpec]) -> Result<Self, SetupError> {
        SetupError::check_player_count(
            players.len(),
            Self::INFO.min_players,
            Self::INFO.max_players,
        )?;
        if settings.dice_mode.has_real_dice() && players.iter().any(|player| !player.is_human()) {
            return Err(SetupError::InvalidPlayers(
                "bots cannot throw real dice".into(),
            ));
        }
        Ok(Self {
            dice_mode: settings.dice_mode,
            seats: Seats::new(players),
            sheets: vec![Sheet::default(); players.len()],
            turn: Some(Slot::new(0)),
            table: Table::Empty,
            throw_count: 0,
            entries: Vec::new(),
            end: None,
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
        if self.end.is_some() {
            return Err(CommandError::GameOver);
        }
        if !self.seats.is_in_play(slot) {
            return Err(CommandError::NotPlaying);
        }
        // Out of turn: the next player is already on by the time a slip is noticed.
        if *command == Command::Undo {
            return self.undo(slot);
        }
        if self.turn != Some(slot) {
            return Err(CommandError::NotYourTurn);
        }
        match (*command, self.dice_mode) {
            (Command::Throw(thrown), DiceMode::ThrowHere) => self.throw(thrown),
            (Command::EnterDice(dice), DiceMode::EnterDice) => {
                self.table = Table::entered(dice);
                Ok(())
            }
            (Command::Score(category), DiceMode::EnterDice | DiceMode::ThrowHere) => {
                let Some(dice) = self.table.dice() else {
                    return Err(CommandError::Illegal(Refusal::NoDiceYet));
                };
                self.write(Entry {
                    slot,
                    category,
                    points: points_for(category, dice),
                    dice: Some(dice),
                })
            }
            (Command::WritePoints { category, points }, DiceMode::WritePoints) => {
                if !can_give(category, points) {
                    return Err(CommandError::Illegal(Refusal::ImpossiblePoints));
                }
                self.write(Entry {
                    slot,
                    category,
                    points,
                    dice: None,
                })
            }
            _ => Err(CommandError::Illegal(Refusal::WrongDiceMode)),
        }
    }

    fn roll_world(&self, rng: &mut CoreRng) -> Vec<WorldEvent> {
        let Table::Rolling { before, thrown, .. } = self.table else {
            return Vec::new();
        };
        let mut dice = before.unwrap_or(Dice([Face::One; crate::model::DICE]));
        for (place, face) in dice.0.iter_mut().enumerate() {
            if thrown.contains(place)
                && let Some(landed) = rng.pick(&Face::ALL)
            {
                *face = *landed;
            }
        }
        vec![WorldEvent::DiceLanded(dice)]
    }

    fn apply_world(&mut self, event: &WorldEvent) -> Result<(), CommandError<Refusal>> {
        let WorldEvent::DiceLanded(dice) = *event;
        let Table::Rolling {
            before,
            thrown,
            throws,
        } = self.table
        else {
            return Err(CommandError::Illegal(Refusal::NoThrowDue));
        };
        let keeps_the_rest = before.is_none_or(|before| {
            before
                .0
                .iter()
                .zip(&dice.0)
                .enumerate()
                .all(|(place, (lay, lies))| thrown.contains(place) || lay == lies)
        });
        if !keeps_the_rest {
            return Err(CommandError::Illegal(Refusal::KeptDiceChanged));
        }
        self.table = Table::Lying {
            dice,
            thrown,
            throws,
        };
        self.throw_count = self.throw_count.saturating_add(1);
        Ok(())
    }

    fn drop_player(&mut self, slot: Slot) {
        if self.end.is_some() || !self.seats.is_in_play(slot) {
            return;
        }
        self.seats.remove(slot);
        let remaining = self.seats.in_play().count();
        if remaining == 1 {
            self.end(EndReason::OthersLeft);
        } else if remaining == 0 || (self.seats.has_people() && !self.seats.any_human_in_play()) {
            self.end(EndReason::Abandoned);
        } else if self.turn == Some(slot) {
            self.pass_turn_from(slot);
        }
    }

    fn has_left_play(&self, slot: Slot) -> bool {
        !self.seats.is_in_play(slot)
    }

    fn settle_ms(&self) -> u32 {
        match self.table {
            Table::Lying { throws, .. } if throws > 0 => THROW_SETTLE_MS,
            _ if self.entries.is_empty() => 0,
            _ => ENTRY_SETTLE_MS,
        }
    }

    fn awaiting(&self) -> Awaiting {
        match (self.turn, self.table) {
            (Some(slot), Table::Empty | Table::Lying { .. }) => Awaiting::Turn(slot),
            _ => Awaiting::Nobody,
        }
    }

    fn status(&self) -> Status {
        let Some(end) = self.end else {
            return Status::InProgress;
        };
        let winners = self.winners();
        let in_play = self.seats.in_play().count();
        let (kind, winners) = match end {
            EndReason::Abandoned if self.seats.is_group() => (OutcomeKind::Draw, Vec::new()),
            EndReason::Abandoned => (OutcomeKind::Defeat, Vec::new()),
            _ if !self.seats.is_group() => (OutcomeKind::Victory, Vec::new()),
            _ if in_play > 1 && winners.len() == in_play => (OutcomeKind::Draw, Vec::new()),
            _ => (OutcomeKind::Winner, winners),
        };
        Status::Finished(Outcome {
            kind,
            winners,
            scores: self
                .sheets
                .iter()
                .map(|sheet| i64::from(sheet.total()))
                .collect(),
        })
    }

    fn view(&self, _viewer: Viewer) -> View {
        let offers = Category::ALL.map(|category| {
            let dice = self.table.dice()?;
            let sheet = self.sheet(self.turn?)?;
            sheet
                .get(category)
                .is_none()
                .then(|| points_for(category, dice))
        });
        View {
            dice_mode: self.dice_mode,
            sheets: Slot::all(self.seats.count())
                .zip(&self.sheets)
                .map(|(slot, sheet)| SheetView {
                    entries: Category::ALL.map(|category| sheet.get(category)),
                    upper_sum: sheet.upper_sum(),
                    bonus: sheet.bonus(),
                    total: sheet.total(),
                    has_left: !self.seats.is_in_play(slot),
                })
                .collect(),
            current: self.turn,
            table: match self.table {
                Table::Lying { dice, thrown, .. } => Some(TableDice { dice, thrown }),
                Table::Empty | Table::Rolling { .. } => None,
            },
            throws_left: match (self.dice_mode, self.turn, self.table) {
                (DiceMode::ThrowHere, Some(_), Table::Empty) => THROWS_PER_TURN,
                (
                    DiceMode::ThrowHere,
                    Some(_),
                    Table::Lying { throws, .. } | Table::Rolling { throws, .. },
                ) => THROWS_PER_TURN.saturating_sub(throws),
                _ => 0,
            },
            throw_count: self.throw_count,
            offers,
            possible_points: if self.dice_mode == DiceMode::WritePoints {
                Category::ALL
                    .into_iter()
                    .map(|category| CategoryPoints {
                        category,
                        points: possible_points(category),
                    })
                    .collect()
            } else {
                Vec::new()
            },
            last_entry: self.entries.last().copied(),
            undo_by: self
                .undoable_entry()
                .map(|entry| entry.slot)
                .filter(|slot| self.seats.is_in_play(*slot)),
            winners: self.winners(),
            end: self.end,
        }
    }

    fn hash_state(&self, hasher: &mut StateHasher) {
        hasher.u8(self.dice_mode.code());
        self.seats.hash(hasher);
        for sheet in &self.sheets {
            sheet.hash(hasher);
        }
        hasher.u8(self.turn.map_or(u8::MAX, Slot::get));
        self.table.hash(hasher);
        hasher.u32(self.throw_count);
        hasher.length(self.entries.len());
        for entry in &self.entries {
            hasher.u8(entry.slot.get());
            hasher.length(entry.category.index());
            hasher.u32(Points::get(entry.points));
            hash_dice(entry.dice, hasher);
        }
        hasher.u8(self.end.map_or(0, EndReason::code));
    }
}
