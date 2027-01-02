use mg_core::{Budget, CoreRng, Game, GameSettings, HasBots, PlayerSpec, Slot, Viewer};
use mg_snake::{BotKind, Settings, Sight, Snake, Turn};
use mg_snake_lab::net;

/// `neural` in the game is this network in whole numbers. Rounding may change its mind only where
/// two turns look about as good.
#[test]
fn the_network_in_the_game_is_the_trained_one() {
    let net = net().unwrap();
    let mut rng = CoreRng::new(3);
    let (mut judged, mut changed, mut worst) = (0, 0, 0.0_f32);
    for (width, seats) in [(15, 2), (10, 3), (25, 6)] {
        let mut raw = Settings::default().to_raw();
        raw.field_width = width;
        let players = vec![PlayerSpec::BOT; seats];
        let mut game = Snake::new(&Settings::parse(raw).unwrap(), &players).unwrap();
        for _ in 0..250 {
            let view = game.view(Viewer::Spectator);
            if view.end.is_some() {
                break;
            }
            for slot in Slot::all(seats) {
                // It claims the victory without asking the network.
                let is_asked = view.victory_claimable_by != Some(slot);
                let Some(sight) = Sight::of(&view, slot).filter(|_| is_asked) else {
                    continue;
                };
                let liking = net.judge(&sight);
                let command = Snake::make_bot(BotKind::Neural).decide(
                    &game,
                    slot,
                    &mut rng,
                    &mut Budget::new(0),
                );
                let heading = view.snakes[slot.index()].direction;
                let turn = Turn::of_command(command.as_ref(), heading);
                let place = Turn::ALL.iter().position(|&other| other == turn).unwrap();
                let lost = liking.into_iter().fold(f32::MIN, f32::max) - liking[place];
                judged += 1;
                changed += usize::from(lost > 0.0);
                worst = worst.max(lost);
                if let Some(command) = command {
                    game.apply_command(slot, &command).unwrap();
                }
            }
            for event in game.roll_world(&mut rng) {
                game.apply_world(&event).unwrap();
            }
            game.step();
        }
    }
    assert!(judged > 500, "{judged}");
    assert!(
        changed * 20 < judged && worst < 0.5,
        "{changed} of {judged}, {worst}"
    );
}
