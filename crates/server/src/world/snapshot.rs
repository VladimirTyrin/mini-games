use mg_amoebae::{Life, PlayerSlot, ViewArea, World};
use mg_protocol::proto;

/// Wider than this, food would be a pixel or two on any screen: the snapshot leaves it out.
const FOOD_HIDDEN_ABOVE_HALF_SIDE: f32 = 3000.0;

fn units(value: f32) -> u32 {
    // `as` saturates: negative and NaN become 0.
    value.round() as u32
}

/// Refills `snapshot` with what `area` shows. Its arrays keep their capacity from tick to tick,
/// so once they have grown to the busiest view this allocates nothing.
pub(super) fn fill(
    world: &World,
    area: ViewArea,
    own: Option<PlayerSlot>,
    snapshot: &mut proto::AmoebaeSnapshot,
) {
    snapshot.tick = world.tick().0;
    snapshot.view_center_x = units(area.center.x);
    snapshot.view_center_y = units(area.center.y);
    snapshot.view_half_side = units(area.half_side);
    snapshot.own = own.and_then(|slot| {
        let status = world.status_of(slot)?;
        let life = match status.life {
            Life::Alive { .. } if status.protected => proto::AmoebaeLife::Protected,
            Life::Alive { .. } => proto::AmoebaeLife::Alive,
            Life::Dead { .. } => proto::AmoebaeLife::Dead,
        };
        Some(proto::AmoebaeSelf {
            slot: slot.index() as u32,
            life: life as i32,
            mass: units(status.mass.get()),
        })
    });

    let reach = area.snapshot_area();
    snapshot.cell_ids.clear();
    snapshot.cell_owners.clear();
    snapshot.cell_x.clear();
    snapshot.cell_y.clear();
    snapshot.cell_radii.clear();
    world.for_each_cell_in(reach, |cell| {
        snapshot.cell_ids.push(cell.id.0);
        snapshot.cell_owners.push(cell.owner.index() as u32);
        snapshot.cell_x.push(units(cell.position.x));
        snapshot.cell_y.push(units(cell.position.y));
        snapshot.cell_radii.push(units(cell.radius));
    });

    snapshot.food_x.clear();
    snapshot.food_y.clear();
    if area.half_side <= FOOD_HIDDEN_ABOVE_HALF_SIDE {
        world.for_each_food_in(reach, |food| {
            snapshot.food_x.push(units(food.position.x));
            snapshot.food_y.push(units(food.position.y));
        });
    }

    snapshot.ejected_x.clear();
    snapshot.ejected_y.clear();
    world.for_each_ejected_in(reach, |blob| {
        snapshot.ejected_x.push(units(blob.position.x));
        snapshot.ejected_y.push(units(blob.position.y));
    });

    snapshot.virus_x.clear();
    snapshot.virus_y.clear();
    snapshot.virus_radii.clear();
    world.for_each_virus_in(reach, |virus| {
        snapshot.virus_x.push(units(virus.position.x));
        snapshot.virus_y.push(units(virus.position.y));
        snapshot.virus_radii.push(units(virus.radius));
    });
}
