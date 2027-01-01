use mg_yatzy::{
    BotKind, Category, Command, DICE, Dice, DiceMode, DiceSet, EndReason, Entry, Face, Points,
    RawSettings, Refusal, SheetView, UPPER_BONUS, UPPER_BONUS_FROM, View, WorldEvent, Yatzy,
};

use crate::proto::{
    YatzyBotKind as WireBotKind, YatzyCategory as WireCategory, YatzyDiceMode as WireDiceMode,
    YatzyEndReason as WireEndReason, YatzyRefusal as WireYatzyRefusal, game_command, game_settings,
    game_view, game_world_event, yatzy_command, yatzy_world_event,
};
use crate::{WireBots, WireError, WireGame, WireRefusal, malformed_refusal, proto, slot_to_wire};

impl WireGame for Yatzy {
    fn settings_from_wire(settings: &proto::GameSettings) -> Result<RawSettings, WireError> {
        let game_settings::Game::Yatzy(settings) =
            settings.game.as_ref().ok_or(WireError::Missing("game"))?
        else {
            return Err(WireError::WrongGame);
        };
        let dice_mode = match WireDiceMode::try_from(settings.dice_mode) {
            Ok(WireDiceMode::WritePoints) => DiceMode::WritePoints,
            Ok(WireDiceMode::EnterDice) => DiceMode::EnterDice,
            Ok(WireDiceMode::ThrowHere) => DiceMode::ThrowHere,
            Ok(WireDiceMode::Unspecified) => return Err(WireError::Missing("dice_mode")),
            Err(_) => return Err(WireError::UnknownEnumValue("dice_mode")),
        };
        Ok(RawSettings { dice_mode })
    }

    fn settings_to_wire(settings: &RawSettings) -> proto::GameSettings {
        proto::GameSettings {
            game: Some(game_settings::Game::Yatzy(proto::YatzySettings {
                dice_mode: dice_mode_to_wire(settings.dice_mode).into(),
            })),
        }
    }

    fn command_from_wire(command: &proto::GameCommand) -> Result<Command, WireError> {
        let game_command::Game::Yatzy(command) =
            command.game.as_ref().ok_or(WireError::Missing("game"))?
        else {
            return Err(WireError::WrongGame);
        };
        match command
            .command
            .as_ref()
            .ok_or(WireError::Missing("command"))?
        {
            yatzy_command::Command::Throw(throw) => {
                if throw.places.len() > DICE {
                    return Err(WireError::OutOfRange("places"));
                }
                DiceSet::from_places(throw.places.iter().copied())
                    .map(Command::Throw)
                    .ok_or(WireError::OutOfRange("places"))
            }
            yatzy_command::Command::EnterDice(entered) => {
                Ok(Command::EnterDice(dice_from_wire(&entered.dice)?))
            }
            yatzy_command::Command::Score(score) => {
                Ok(Command::Score(category_from_wire(score.category)?))
            }
            yatzy_command::Command::WritePoints(written) => Ok(Command::WritePoints {
                category: category_from_wire(written.category)?,
                points: Points::new(written.points).ok_or(WireError::OutOfRange("points"))?,
            }),
            yatzy_command::Command::Undo(_) => Ok(Command::Undo),
        }
    }

    fn command_to_wire(command: &Command) -> proto::GameCommand {
        let command = match *command {
            Command::Throw(thrown) => yatzy_command::Command::Throw(proto::YatzyThrow {
                places: places_to_wire(thrown),
            }),
            Command::EnterDice(dice) => yatzy_command::Command::EnterDice(proto::YatzyEnterDice {
                dice: dice_to_wire(dice),
            }),
            Command::Score(category) => yatzy_command::Command::Score(proto::YatzyScore {
                category: category_to_wire(category).into(),
            }),
            Command::WritePoints { category, points } => {
                yatzy_command::Command::WritePoints(proto::YatzyWritePoints {
                    category: category_to_wire(category).into(),
                    points: points.get(),
                })
            }
            Command::Undo => yatzy_command::Command::Undo(proto::YatzyUndo {}),
        };
        proto::GameCommand {
            game: Some(game_command::Game::Yatzy(proto::YatzyCommand {
                command: Some(command),
            })),
        }
    }

    fn world_event_from_wire(event: &proto::GameWorldEvent) -> Result<WorldEvent, WireError> {
        let game_world_event::Game::Yatzy(event) =
            event.game.as_ref().ok_or(WireError::Missing("game"))?
        else {
            return Err(WireError::WrongGame);
        };
        match event.event.as_ref().ok_or(WireError::Missing("event"))? {
            yatzy_world_event::Event::DiceLanded(landed) => {
                Ok(WorldEvent::DiceLanded(dice_from_wire(&landed.dice)?))
            }
        }
    }

    fn world_event_to_wire(event: &WorldEvent) -> proto::GameWorldEvent {
        let WorldEvent::DiceLanded(dice) = *event;
        proto::GameWorldEvent {
            game: Some(game_world_event::Game::Yatzy(proto::YatzyWorldEvent {
                event: Some(yatzy_world_event::Event::DiceLanded(
                    proto::YatzyDiceLanded {
                        dice: dice_to_wire(dice),
                    },
                )),
            })),
        }
    }

    fn view_to_wire(view: &View) -> proto::GameView {
        proto::GameView {
            game: Some(game_view::Game::Yatzy(proto::YatzyView {
                dice_mode: dice_mode_to_wire(view.dice_mode).into(),
                sheets: view.sheets.iter().map(sheet_to_wire).collect(),
                current_slot: view.current.map(slot_to_wire),
                dice: view
                    .table
                    .map_or(Vec::new(), |table| dice_to_wire(table.dice)),
                thrown: view
                    .table
                    .map_or(Vec::new(), |table| places_to_wire(table.thrown)),
                throws_left: u32::from(view.throws_left),
                throw_count: view.throw_count,
                offers: lines_to_wire(&view.offers),
                possible_points: view
                    .possible_points
                    .iter()
                    .map(|line| proto::YatzyPossiblePoints {
                        category: category_to_wire(line.category).into(),
                        points: line.points.iter().map(|points| points.get()).collect(),
                    })
                    .collect(),
                last_entry: view.last_entry.map(entry_to_wire),
                undo_slot: view.undo_by.map(slot_to_wire),
                winner_slots: view.winners.iter().copied().map(slot_to_wire).collect(),
                end_reason: view
                    .end
                    .map_or(WireEndReason::Unspecified, end_reason_to_wire)
                    .into(),
                bonus_from: UPPER_BONUS_FROM,
                bonus: UPPER_BONUS,
            })),
        }
    }
}

impl WireBots for Yatzy {
    fn bot_kind_from_wire(kind: &proto::BotKind) -> Result<BotKind, WireError> {
        let kind = match kind.game.as_ref().ok_or(WireError::Missing("game"))? {
            proto::bot_kind::Game::Yatzy(kind) => *kind,
            _ => return Err(WireError::WrongGame),
        };
        match WireBotKind::try_from(kind) {
            Ok(WireBotKind::Easy) => Ok(BotKind::Easy),
            Ok(WireBotKind::Medium) => Ok(BotKind::Medium),
            Ok(WireBotKind::Hard) => Ok(BotKind::Hard),
            Ok(WireBotKind::Unspecified) => Err(WireError::Missing("bot_kind")),
            Err(_) => Err(WireError::UnknownEnumValue("bot_kind")),
        }
    }

    fn bot_kind_to_wire(kind: BotKind) -> proto::BotKind {
        let kind = match kind {
            BotKind::Easy => WireBotKind::Easy,
            BotKind::Medium => WireBotKind::Medium,
            BotKind::Hard => WireBotKind::Hard,
        };
        proto::BotKind {
            game: Some(proto::bot_kind::Game::Yatzy(kind.into())),
        }
    }
}

fn dice_mode_to_wire(mode: DiceMode) -> WireDiceMode {
    match mode {
        DiceMode::WritePoints => WireDiceMode::WritePoints,
        DiceMode::EnterDice => WireDiceMode::EnterDice,
        DiceMode::ThrowHere => WireDiceMode::ThrowHere,
    }
}

fn end_reason_to_wire(reason: EndReason) -> WireEndReason {
    match reason {
        EndReason::SheetsFull => WireEndReason::SheetsFull,
        EndReason::OthersLeft => WireEndReason::OthersLeft,
        EndReason::Abandoned => WireEndReason::Abandoned,
    }
}

fn dice_from_wire(pips: &[u32]) -> Result<Dice, WireError> {
    let pips: [u32; DICE] = pips.try_into().map_err(|_| WireError::OutOfRange("dice"))?;
    let mut faces = [Face::One; DICE];
    for (face, pips) in faces.iter_mut().zip(pips) {
        *face = Face::new(pips).ok_or(WireError::OutOfRange("dice"))?;
    }
    Ok(Dice(faces))
}

fn dice_to_wire(dice: Dice) -> Vec<u32> {
    dice.0.iter().map(|face| face.pips()).collect()
}

fn places_to_wire(set: DiceSet) -> Vec<u32> {
    (0..)
        .zip(0..DICE)
        .filter(|(_, place)| set.contains(*place))
        .map(|(wire, _)| wire)
        .collect()
}

fn category_from_wire(value: i32) -> Result<Category, WireError> {
    let wire =
        WireCategory::try_from(value).map_err(|_| WireError::UnknownEnumValue("category"))?;
    Category::ALL
        .into_iter()
        .find(|category| category_to_wire(*category) == wire)
        .ok_or(WireError::Missing("category"))
}

fn category_to_wire(category: Category) -> WireCategory {
    match category {
        Category::Ones => WireCategory::Ones,
        Category::Twos => WireCategory::Twos,
        Category::Threes => WireCategory::Threes,
        Category::Fours => WireCategory::Fours,
        Category::Fives => WireCategory::Fives,
        Category::Sixes => WireCategory::Sixes,
        Category::Pair => WireCategory::Pair,
        Category::TwoPairs => WireCategory::TwoPairs,
        Category::ThreeOfAKind => WireCategory::ThreeOfAKind,
        Category::FourOfAKind => WireCategory::FourOfAKind,
        Category::FullHouse => WireCategory::FullHouse,
        Category::SmallStraight => WireCategory::SmallStraight,
        Category::LargeStraight => WireCategory::LargeStraight,
        Category::Yatzy => WireCategory::Yatzy,
        Category::Chance => WireCategory::Chance,
    }
}

/// The lines that hold points, in the order of the sheet.
fn lines_to_wire(lines: &[Option<Points>; Category::COUNT]) -> Vec<proto::YatzyLine> {
    Category::ALL
        .into_iter()
        .zip(lines)
        .filter_map(|(category, points)| {
            Some(proto::YatzyLine {
                category: category_to_wire(category).into(),
                points: (*points)?.get(),
            })
        })
        .collect()
}

fn sheet_to_wire(sheet: &SheetView) -> proto::YatzySheet {
    proto::YatzySheet {
        lines: lines_to_wire(&sheet.entries),
        upper_sum: sheet.upper_sum,
        bonus: sheet.bonus,
        total: sheet.total,
        has_left: sheet.has_left,
    }
}

fn entry_to_wire(entry: Entry) -> proto::YatzyEntry {
    proto::YatzyEntry {
        slot: slot_to_wire(entry.slot),
        category: category_to_wire(entry.category).into(),
        points: entry.points.get(),
        dice: entry.dice.map_or(Vec::new(), dice_to_wire),
    }
}

impl WireRefusal for Refusal {
    fn refusal_to_wire(self) -> proto::refusal::Reason {
        let refusal = match self {
            Refusal::CategoryTaken => WireYatzyRefusal::CategoryTaken,
            Refusal::ImpossiblePoints => WireYatzyRefusal::ImpossiblePoints,
            Refusal::NoThrowsLeft => WireYatzyRefusal::NoThrowsLeft,
            Refusal::NoDiceYet => WireYatzyRefusal::NoDiceYet,
            Refusal::NothingToUndo => WireYatzyRefusal::NothingToUndo,
            Refusal::NotYourEntry => WireYatzyRefusal::NotYourEntry,
            Refusal::WrongDiceMode
            | Refusal::NoDiceToThrow
            | Refusal::FirstThrowTakesAllDice
            | Refusal::NoThrowDue
            | Refusal::KeptDiceChanged => return malformed_refusal(),
        };
        proto::refusal::Reason::Yatzy(refusal.into())
    }

    fn refusal_from_wire(value: i32) -> Option<Self> {
        Some(match WireYatzyRefusal::try_from(value).ok()? {
            WireYatzyRefusal::Unspecified => return None,
            WireYatzyRefusal::CategoryTaken => Refusal::CategoryTaken,
            WireYatzyRefusal::ImpossiblePoints => Refusal::ImpossiblePoints,
            WireYatzyRefusal::NoThrowsLeft => Refusal::NoThrowsLeft,
            WireYatzyRefusal::NoDiceYet => Refusal::NoDiceYet,
            WireYatzyRefusal::NothingToUndo => Refusal::NothingToUndo,
            WireYatzyRefusal::NotYourEntry => Refusal::NotYourEntry,
        })
    }
}

#[cfg(test)]
#[path = "yatzy_tests.rs"]
mod tests;
