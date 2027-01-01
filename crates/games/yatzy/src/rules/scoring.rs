use crate::model::{Category, DICE, Dice, Face, Points};

/// The sum of ones to sixes that earns the bonus.
pub const UPPER_BONUS_FROM: u32 = 63;
pub const UPPER_BONUS: u32 = 35;

const FULL_HOUSE: Points = Points::constant::<25>();
const SMALL_STRAIGHT: Points = Points::constant::<30>();
const LARGE_STRAIGHT: Points = Points::constant::<40>();
const YATZY: Points = Points::constant::<50>();

/// What `dice` give in `category`; zero when they do not make it. Pairs and kinds score all five
/// dice (the house rule), not only the matching ones.
pub(crate) fn points_for(category: Category, dice: Dice) -> Points {
    let has = |wanted: usize| Face::ALL.iter().any(|face| dice.count(*face) >= wanted);
    let numbers_with = |wanted: usize| {
        Face::ALL
            .iter()
            .filter(|face| dice.count(**face) >= wanted)
            .count()
    };
    let when = |made: bool, points: Points| if made { points } else { Points::ZERO };
    let sum = Points::of_sum(dice.sum());
    match category {
        Category::Ones
        | Category::Twos
        | Category::Threes
        | Category::Fours
        | Category::Fives
        | Category::Sixes => category.upper_face().map_or(Points::ZERO, |face| {
            Points::of_sum(
                dice.0
                    .iter()
                    .filter(|shown| **shown == face)
                    .map(|shown| shown.pips())
                    .sum(),
            )
        }),
        Category::Pair => when(has(2), sum),
        Category::TwoPairs => when(numbers_with(2) >= 2, sum),
        Category::ThreeOfAKind => when(has(3), sum),
        Category::FourOfAKind => when(has(4), sum),
        Category::FullHouse => when(has(3) && numbers_with(2) == 2, FULL_HOUSE),
        Category::SmallStraight => when(longest_run(dice) >= 4, SMALL_STRAIGHT),
        Category::LargeStraight => when(longest_run(dice) >= 5, LARGE_STRAIGHT),
        Category::Yatzy => when(has(DICE), YATZY),
        Category::Chance => sum,
    }
}

/// Numbers in a row, whatever else lies there.
fn longest_run(dice: Dice) -> usize {
    let mut longest = 0;
    let mut run = 0;
    for face in Face::ALL {
        run = if dice.count(face) > 0 { run + 1 } else { 0 };
        longest = longest.max(run);
    }
    longest
}

/// Every throw of five dice, the order of the dice aside.
pub(crate) fn every_throw() -> impl Iterator<Item = Dice> {
    let from = |least: Face| Face::ALL.into_iter().filter(move |face| *face >= least);
    from(Face::One).flat_map(move |a| {
        from(a).flat_map(move |b| {
            from(b).flat_map(move |c| {
                from(c).flat_map(move |d| from(d).map(move |e| Dice([a, b, c, d, e])))
            })
        })
    })
}

/// The points a category can hold, ascending, zero included (any category may be given up). A test
/// holds them against every throw there is.
pub(crate) fn possible_points(category: Category) -> Vec<Points> {
    let made: Vec<u32> = match category {
        Category::Ones
        | Category::Twos
        | Category::Threes
        | Category::Fours
        | Category::Fives
        | Category::Sixes => category
            .upper_face()
            .into_iter()
            .flat_map(|face| (1..=5).map(move |count| count * face.pips()))
            .collect(),
        Category::Pair | Category::ThreeOfAKind | Category::FourOfAKind | Category::Chance => {
            (5..=30).collect()
        }
        // From 1-1-1-2-2 to 6-6-6-5-5.
        Category::TwoPairs => (7..=28).collect(),
        Category::FullHouse => vec![FULL_HOUSE.get()],
        Category::SmallStraight => vec![SMALL_STRAIGHT.get()],
        Category::LargeStraight => vec![LARGE_STRAIGHT.get()],
        Category::Yatzy => vec![YATZY.get()],
    };
    [0].into_iter()
        .chain(made)
        .filter_map(Points::new)
        .collect()
}

pub(crate) fn can_give(category: Category, points: Points) -> bool {
    possible_points(category).contains(&points)
}
