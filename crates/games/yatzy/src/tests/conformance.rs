use mg_core::conformance::{self, Conformance, Setup};
use mg_core::{BotSeat, CoreRng, Game, HasBots, PlayerSpec, Slot, Viewer};

use crate::{
    BotKind, Category, Command, Dice, DiceMode, DiceSet, Face, Points, RawSettings, Yatzy,
};

const HUMAN: PlayerSpec = PlayerSpec::HUMAN;
const BOT: PlayerSpec = PlayerSpec::BOT;

fn setup(dice_mode: DiceMode, players: Vec<PlayerSpec>) -> Setup<Yatzy> {
    Setup::new(RawSettings { dice_mode }, players)
}

fn some_dice(rng: &mut CoreRng) -> Dice {
    Dice([(); 5].map(|()| *rng.pick(&Face::ALL).unwrap()))
}

impl Conformance for Yatzy {
    fn sample_setups() -> Vec<Setup<Self>> {
        let mut setups = vec![
            setup(DiceMode::ThrowHere, vec![HUMAN, BOT]),
            setup(DiceMode::ThrowHere, vec![BOT, HUMAN, BOT, BOT]),
            setup(DiceMode::ThrowHere, vec![BOT, BOT, BOT]),
        ];
        for mode in [
            DiceMode::WritePoints,
            DiceMode::EnterDice,
            DiceMode::ThrowHere,
        ] {
            setups.push(setup(mode, vec![HUMAN]));
            setups.push(setup(mode, vec![HUMAN; 2]));
            setups.push(setup(mode, vec![HUMAN; 4]));
        }
        setups
    }

    fn invalid_setups() -> Vec<Setup<Self>> {
        vec![
            setup(DiceMode::ThrowHere, vec![]),
            setup(DiceMode::ThrowHere, vec![HUMAN; 5]),
            setup(DiceMode::WritePoints, vec![HUMAN, BOT]),
            setup(DiceMode::EnterDice, vec![BOT, BOT]),
        ]
    }

    /// Bot levels by seat, so every level plays.
    fn bots_for(players: &[PlayerSpec]) -> Vec<BotSeat<Self>> {
        const LEVELS: [BotKind; 4] = [BotKind::Easy, BotKind::Medium, BotKind::Hard, BotKind::Easy];
        Slot::all(players.len())
            .zip(LEVELS)
            .zip(players)
            .filter(|(_, spec)| !spec.is_human())
            .map(|((slot, kind), _)| BotSeat {
                slot,
                bot: Yatzy::make_bot(kind),
                budget_nodes: Yatzy::default_bot_budget(kind),
            })
            .collect()
    }

    /// Mostly what the mode takes, sometimes a command of another mode.
    fn arbitrary_command(game: &Self, _slot: Slot, rng: &mut CoreRng) -> Command {
        let view = game.view(Viewer::Spectator);
        let category = *rng.pick(&Category::ALL).unwrap();
        let places = (0..5).filter(|_| rng.chance(1, 2)).collect::<Vec<_>>();
        let throw = Command::Throw(if view.table.is_none() {
            DiceSet::ALL
        } else {
            DiceSet::from_places(places).unwrap()
        });
        let points = view
            .possible_points
            .iter()
            .find(|line| line.category == category)
            .and_then(|line| rng.pick(&line.points).copied())
            .unwrap_or(Points::ZERO);
        let write = Command::WritePoints { category, points };
        let enter = Command::EnterDice(some_dice(rng));
        match (rng.below(12), view.dice_mode) {
            (0, _) => Command::Undo,
            (1, _) => throw,
            (2, _) => enter,
            (3, _) => write,
            (4..=7, DiceMode::ThrowHere) => throw,
            (4..=7, DiceMode::EnterDice) => enter,
            (_, DiceMode::WritePoints) => write,
            _ => Command::Score(category),
        }
    }

    fn check_invariants(&self) -> Result<(), String> {
        let view = self.view(Viewer::Spectator);
        for sheet in &view.sheets {
            let written: u32 = sheet
                .entries
                .iter()
                .flatten()
                .map(|points| points.get())
                .sum();
            if sheet.total != written + sheet.bonus {
                return Err(format!("total {} of {sheet:?}", sheet.total));
            }
            if (sheet.bonus > 0) != (sheet.upper_sum >= 63) {
                return Err(format!("bonus of {sheet:?}"));
            }
        }
        if view.current.is_some() == view.end.is_some() {
            return Err("a running game has a turn, a finished one has none".into());
        }
        Ok(())
    }
}

#[test]
fn passes_conformance() {
    conformance::run_all::<Yatzy>(20);
}

/// Pins the rules: if this value changes, a rule changed — update it deliberately.
const GOLDEN_HASH: u64 = 0x2daa_3561_4c40_64e4;

#[test]
fn scripted_hash_is_pinned() {
    let setup = setup(DiceMode::ThrowHere, vec![HUMAN; 2]);
    let hash = conformance::scripted_hash(&setup, 42);
    assert_eq!(hash, GOLDEN_HASH, "pin GOLDEN_HASH = {hash:#018x}");
}
