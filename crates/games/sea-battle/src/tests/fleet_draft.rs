use crate::{Cell, DraftRoom, FleetDraft, Orientation, Ship, ShipToPlace};

fn cell(x: u8, y: u8) -> Cell {
    Cell::new(x, y).unwrap()
}

fn draft(cells: &[(u8, u8)]) -> FleetDraft {
    FleetDraft::new(cells.iter().map(|&(x, y)| cell(x, y)))
}

fn with(base: &[(u8, u8)], more: &[(u8, u8)]) -> FleetDraft {
    draft(&[base, more].concat())
}

fn is_open(draft: &FleetDraft, x: u8, y: u8) -> bool {
    draft.open_cells().contains(&cell(x, y))
}

#[test]
fn cells_sharing_a_side_are_one_ship() {
    let ship = |x, y, length, orientation| Ship::new(cell(x, y), length, orientation).unwrap();
    assert_eq!(
        draft(&[(2, 3), (3, 3), (4, 3), (7, 7)]).ships(),
        vec![
            ship(2, 3, 3, Orientation::Horizontal),
            ship(7, 7, 1, Orientation::Horizontal)
        ]
    );
    assert_eq!(
        draft(&[(5, 1), (5, 2)]).ships(),
        vec![ship(5, 1, 2, Orientation::Vertical)]
    );
    assert_eq!(
        draft(&[(0, 0), (1, 0), (3, 0)]).ships(),
        vec![
            ship(0, 0, 2, Orientation::Horizontal),
            ship(3, 0, 1, Orientation::Horizontal)
        ]
    );
}

#[test]
fn no_bend_no_corner_touch_no_ship_longer_than_four() {
    let three = draft(&[(0, 0), (1, 0), (2, 0)]);
    assert!(is_open(&three, 3, 0));
    assert!(!is_open(&three, 0, 1));
    assert!(!is_open(&three, 3, 1));
    assert!(is_open(&three, 5, 5));
    assert!(!draft(&[(0, 0), (1, 0), (2, 0), (3, 0), (4, 0)]).keeps_to_rules());
}

#[test]
fn no_more_ships_of_a_length_than_the_fleet_has() {
    let three = |y| [(0, y), (1, y), (2, y)];
    // Three ships of three may still be the four and the two threes.
    let three_threes = [three(0), three(2), three(4)].concat();
    assert!(draft(&three_threes).keeps_to_rules());
    // A fourth has no ship left to become.
    assert!(!with(&three_threes, &three(6)).keeps_to_rules());
}

/// The whole fleet but one three-decker.
const ALL_BUT_A_THREE: [(u8, u8); 17] = [
    (0, 0),
    (1, 0),
    (2, 0),
    (3, 0),
    (0, 2),
    (1, 2),
    (2, 2),
    (5, 0),
    (6, 0),
    (8, 0),
    (9, 0),
    (4, 2),
    (5, 2),
    (0, 4),
    (2, 4),
    (4, 4),
    (6, 4),
];

#[test]
fn two_lone_decks_may_wait_for_the_cell_that_joins_them() {
    let both_ends = with(&ALL_BUT_A_THREE, &[(0, 9), (2, 9)]);
    assert!(both_ends.keeps_to_rules());
    assert!(is_open(&both_ends, 1, 9));
}

#[test]
fn lone_decks_need_decks_left_to_join_them() {
    // Two of three decks left: a lone deck and a pair still make a three-decker, a fourth group
    // of a single deck could no longer join any.
    let begun = with(&ALL_BUT_A_THREE, &[(0, 9)]);
    assert!(is_open(&begun, 2, 9));
    assert!(is_open(&begun, 5, 9));
    assert!(!with(&ALL_BUT_A_THREE, &[(0, 9), (2, 9), (9, 9)]).keeps_to_rules());
}

#[test]
fn every_deck_placed_leaves_no_lone_deck_over() {
    // The sea a player reached: the whole fleet but a two-decker, and two lone decks too many.
    let reached = [
        (1, 0),
        (2, 0),
        (6, 0),
        (0, 2),
        (1, 2),
        (2, 2),
        (4, 2),
        (5, 2),
        (7, 2),
        (9, 2),
        (3, 4),
        (4, 4),
        (5, 4),
        (6, 4),
        (9, 4),
        (2, 6),
        (3, 6),
        (4, 6),
        (8, 7),
    ];
    let one_deck_left = draft(&reached);
    assert!(one_deck_left.keeps_to_rules());
    assert!(!is_open(&one_deck_left, 4, 9), "a sixth lone deck");
    assert!(
        is_open(&one_deck_left, 8, 8),
        "a lone deck grown into the two-decker"
    );
    assert!(!with(&reached, &[(4, 9)]).keeps_to_rules());
}

#[test]
fn says_when_the_ships_not_yet_started_have_no_room() {
    // Everything but the four-decker, spread so that no straight run of four free cells is left.
    let crowded = draft(&[
        (1, 4),
        (2, 4),
        (3, 4),
        (7, 6),
        (8, 6),
        (9, 6),
        (8, 1),
        (9, 1),
        (2, 8),
        (3, 8),
        (7, 8),
        (7, 9),
        (4, 1),
        (5, 3),
        (4, 6),
        (0, 8),
    ]);
    assert!(crowded.keeps_to_rules());
    assert_eq!(crowded.room(), DraftRoom::Full);
    assert_eq!(draft(&[(0, 0), (1, 0)]).room(), DraftRoom::Fits);
}

#[test]
fn tells_which_ships_are_on_the_sea() {
    let placed: Vec<ShipToPlace> = draft(&[(0, 0), (1, 0), (5, 5)])
        .ships_to_place()
        .into_iter()
        .filter(|ship| ship.is_placed)
        .collect();
    assert_eq!(
        placed,
        vec![
            ShipToPlace {
                length: 2,
                is_placed: true
            },
            ShipToPlace {
                length: 1,
                is_placed: true
            }
        ]
    );
}
