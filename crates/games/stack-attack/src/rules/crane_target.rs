use mg_core::CoreRng;

use crate::model::Column;

/// A column against a wall is half as likely to get a crate as any other: nothing can push a crate
/// out of it, only a full row clears it.
const WALL_COLUMN_WEIGHT: u32 = 1;
const INNER_COLUMN_WEIGHT: u32 = 2;

fn column_weight(x: i32, field_width: i32) -> u32 {
    if x == 0 || x == field_width - 1 {
        WALL_COLUMN_WEIGHT
    } else {
        INNER_COLUMN_WEIGHT
    }
}

/// The column a new crane drops its crate into.
pub(crate) fn roll_crane_target(field_width: i32, rng: &mut CoreRng) -> Column {
    let total: u32 = (0..field_width)
        .map(|x| column_weight(x, field_width))
        .sum();
    let mut roll = rng.below(total.max(1));
    for x in 0..field_width {
        let weight = column_weight(x, field_width);
        if roll < weight {
            return Column::new(x);
        }
        roll -= weight;
    }
    Column::new(0)
}
