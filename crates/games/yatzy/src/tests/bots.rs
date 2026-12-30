use mg_core::{Authority, BotSeat, Budget, CoreRng, Game, HasBots, PlayerSpec, Slot, Viewer};

use crate::{
    BOT_BUDGET, BotKind, Category, Command, Dice, DiceMode, DiceSet, Face, Settings, WorldEvent,
    Yatzy,
};

const ME: Slot = Slot::new(0);
const HERE: Settings = Settings {
    dice_mode: DiceMode::ThrowHere,
};

/// The mean total of `kind` alone over `games` sheets.
fn mean_total(kind: BotKind, games: u64) -> u32 {
    let total: u32 = (0..games)
        .map(|seed| {
            let bot = BotSeat {
                slot: ME,
                bot: Yatzy::make_bot(kind),
                budget_nodes: BOT_BUDGET,
            };
            let mut authority =
                Authority::<Yatzy>::new(&HERE, &[PlayerSpec::BOT], seed, vec![bot]).unwrap();
            while !authority.game().status().is_finished() {
                authority.run_bots();
                authority.seal_frame();
            }
            assert_eq!(authority.rejected_bot_commands(), 0);
            authority.game().view(Viewer::Spectator).sheets[0].total
        })
        .sum();
    total / u32::try_from(games).unwrap()
}

fn decide(kind: BotKind, game: &Yatzy) -> Command {
    Yatzy::make_bot(kind)
        .decide(game, ME, &mut CoreRng::new(1), &mut Budget::new(BOT_BUDGET))
        .unwrap()
}

fn game_with(pips: [u32; 5]) -> Yatzy {
    let mut game = Yatzy::new(&HERE, &[PlayerSpec::BOT]).unwrap();
    game.apply_command(ME, &Command::Throw(DiceSet::ALL))
        .unwrap();
    let dice = Dice(pips.map(|pips| Face::new(pips).unwrap()));
    game.apply_world(&WorldEvent::DiceLanded(dice)).unwrap();
    game
}

/// The exact means (docs/yatzy.md): about 261 for the medium bot, 302 for the hard one.
#[test]
fn each_level_scores_clearly_more_than_the_one_below() {
    let easy = mean_total(BotKind::Easy, 40);
    let medium = mean_total(BotKind::Medium, 40);
    let hard = mean_total(BotKind::Hard, 40);
    assert!(easy + 25 < medium, "easy {easy}, medium {medium}");
    assert!(medium + 15 < hard, "medium {medium}, hard {hard}");
}

#[test]
fn planning_bots_write_a_yatzy_at_once() {
    let game = game_with([2, 2, 2, 2, 2]);
    for kind in [BotKind::Medium, BotKind::Hard] {
        assert_eq!(decide(kind, &game), Command::Score(Category::Yatzy));
    }
}

#[test]
fn the_hard_bot_keeps_four_alike_and_throws_the_fifth() {
    let game = game_with([6, 6, 3, 6, 6]);
    assert_eq!(
        decide(BotKind::Hard, &game),
        Command::Throw(DiceSet::from_places([2]).unwrap())
    );
}
