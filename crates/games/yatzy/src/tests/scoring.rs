use std::collections::BTreeSet;

use mg_core::{Game, GameSettings, PlayerSpec, Slot, Viewer};

use crate::rules::{every_throw, points_for, possible_points};
use crate::{Category, Command, Dice, DiceMode, Face, Points, RawSettings, Settings, Yatzy};

fn dice(pips: [u32; 5]) -> Dice {
    Dice(pips.map(|pips| Face::new(pips).unwrap()))
}

fn points(category: Category, pips: [u32; 5]) -> u32 {
    points_for(category, dice(pips)).get()
}

#[test]
fn upper_lines_count_their_own_number() {
    assert_eq!(points(Category::Ones, [1, 1, 3, 1, 6]), 3);
    assert_eq!(points(Category::Fours, [4, 4, 4, 4, 2]), 16);
    assert_eq!(points(Category::Sixes, [1, 2, 3, 4, 5]), 0);
}

#[test]
fn pairs_and_kinds_count_all_five_dice() {
    assert_eq!(points(Category::Pair, [6, 6, 5, 4, 1]), 22);
    assert_eq!(points(Category::TwoPairs, [6, 6, 5, 5, 3]), 25);
    assert_eq!(points(Category::ThreeOfAKind, [5, 5, 5, 6, 4]), 25);
    assert_eq!(points(Category::FourOfAKind, [2, 2, 2, 2, 3]), 11);
    assert_eq!(points(Category::Chance, [1, 2, 4, 6, 6]), 19);
}

#[test]
fn a_hand_short_of_the_combination_gives_nothing() {
    assert_eq!(points(Category::Pair, [1, 2, 3, 4, 6]), 0);
    assert_eq!(points(Category::ThreeOfAKind, [2, 2, 3, 3, 6]), 0);
    assert_eq!(points(Category::FourOfAKind, [2, 2, 2, 3, 6]), 0);
    assert_eq!(points(Category::Yatzy, [2, 2, 2, 2, 6]), 0);
}

#[test]
fn more_of_a_kind_still_makes_the_smaller_combination() {
    assert_eq!(points(Category::Pair, [4, 4, 4, 4, 4]), 20);
    assert_eq!(points(Category::FourOfAKind, [4, 4, 4, 4, 4]), 20);
    assert_eq!(points(Category::Yatzy, [4, 4, 4, 4, 4]), 50);
}

#[test]
fn two_pairs_and_a_full_house_need_two_numbers() {
    assert_eq!(points(Category::TwoPairs, [4, 4, 4, 4, 2]), 0);
    assert_eq!(points(Category::FullHouse, [4, 4, 4, 4, 4]), 0);
    assert_eq!(points(Category::FullHouse, [4, 4, 4, 4, 2]), 0);
    assert_eq!(points(Category::FullHouse, [4, 2, 4, 2, 4]), 25);
    assert_eq!(points(Category::TwoPairs, [4, 2, 4, 2, 4]), 16);
}

#[test]
fn a_small_straight_is_any_four_in_a_row() {
    for run in [[1, 2, 3, 4, 6], [2, 3, 4, 5, 5], [6, 5, 4, 3, 1]] {
        assert_eq!(points(Category::SmallStraight, run), 30, "{run:?}");
        assert_eq!(points(Category::LargeStraight, run), 0, "{run:?}");
    }
    for run in [[1, 2, 3, 4, 5], [6, 3, 5, 2, 4]] {
        assert_eq!(points(Category::SmallStraight, run), 30, "{run:?}");
        assert_eq!(points(Category::LargeStraight, run), 40, "{run:?}");
    }
    assert_eq!(points(Category::SmallStraight, [1, 2, 3, 5, 6]), 0);
}

#[test]
fn a_line_offers_exactly_the_points_some_dice_give() {
    for category in Category::ALL {
        let given: BTreeSet<Points> = every_throw()
            .map(|dice| points_for(category, dice))
            .chain([Points::ZERO])
            .collect();
        let offered = possible_points(category);
        assert!(offered.iter().eq(&given), "{category:?}: {offered:?}");
    }
}

/// The score sheet the rules came from, column by column.
#[test]
fn the_sheet_these_rules_came_from_adds_up() {
    let columns = [
        (
            [3, 6, 9, 12, 15, 6, 22, 22, 23, 25, 25, 30, 40, 0, 21],
            (51, 0, 259),
        ),
        (
            [3, 4, 12, 16, 15, 18, 18, 25, 25, 11, 25, 30, 0, 0, 19],
            (68, 35, 256),
        ),
    ];
    let settings = Settings::parse(RawSettings {
        dice_mode: DiceMode::WritePoints,
    })
    .unwrap();
    let mut game = Yatzy::new(&settings, &[PlayerSpec::HUMAN; 2]).unwrap();
    for (line, category) in Category::ALL.into_iter().enumerate() {
        for (slot, (written, _)) in Slot::all(2).zip(&columns) {
            let points = Points::new(written[line]).unwrap();
            game.apply_command(slot, &Command::WritePoints { category, points })
                .unwrap();
        }
    }
    let view = game.view(Viewer::Spectator);
    for (sheet, (_, expected)) in view.sheets.iter().zip(&columns) {
        assert_eq!((sheet.upper_sum, sheet.bonus, sheet.total), *expected);
    }
    assert_eq!(view.winners, [Slot::new(0)]);
}
