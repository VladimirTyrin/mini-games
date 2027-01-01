use mg_core::{Bot, Budget, CoreRng, Game, HasBots, PlayerSpec, Slot, Viewer};
use mg_snake::{BotKind, EndCause, Settings, Snake};
use mg_snake_lab::{ModelError, Net, PolicyBot, net};

/// The network against one bot of `kind`, to the end.
fn play(kind: BotKind, seed: u64) -> Snake {
    let mut game = Snake::new(&Settings::default(), &[PlayerSpec::BOT; 2]).unwrap();
    let mut bots: [Box<dyn Bot<Snake>>; 2] = [
        Box::new(PolicyBot::new(net().unwrap())),
        Snake::make_bot(kind),
    ];
    let mut rng = CoreRng::new(seed);
    while !game.status().is_finished() {
        let commands: Vec<_> = Slot::all(2)
            .zip(&mut bots)
            .filter_map(|(slot, bot)| {
                let mut budget = Budget::new(Snake::default_bot_budget(kind));
                let command = bot.decide(&game, slot, &mut rng, &mut budget)?;
                Some((slot, command))
            })
            .collect();
        for (slot, command) in commands {
            game.apply_command(slot, &command).unwrap();
        }
        for event in game.roll_world(&mut rng) {
            game.apply_world(&event).unwrap();
        }
        game.step();
    }
    game
}

#[test]
fn the_network_beats_a_random_snake_and_ends_matches_it_has_won() {
    let ends: Vec<_> = (0..10)
        .map(|seed| {
            play(BotKind::Random, seed)
                .view(Viewer::Spectator)
                .end
                .unwrap()
        })
        .collect();
    let wins = ends
        .iter()
        .filter(|end| end.winners == [Slot::new(0)])
        .count();
    assert!(wins >= 9, "{wins} of 10");
    // Not in every game: ahead on points it also wins by ramming the rival, and dies with it.
    assert!(ends.iter().any(|end| end.cause == EndCause::VictoryClaimed));
}

#[test]
fn a_network_of_another_shape_is_refused() {
    for size in [0, 4, 1_547_336, 1_547_341] {
        assert!(matches!(
            Net::from_bytes(&vec![0; size]),
            Err(ModelError::NetSize { .. })
        ));
    }
}
