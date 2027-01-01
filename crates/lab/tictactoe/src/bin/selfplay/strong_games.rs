use std::io::Write;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering};

use mg_core::{Bot, Budget};
use mg_tictactoe::StrongBot;

use crate::self_play_game::SelfPlayGame;
use crate::{Cli, Failure};

pub(crate) fn play(
    cli: &Cli,
    threads: usize,
    out: &mut (impl Write + Send),
) -> Result<(), Failure> {
    let out = Mutex::new(out);
    let next_game = AtomicU32::new(0);
    std::thread::scope(|scope| {
        let workers: Vec<_> = (0..threads)
            .map(|_| {
                scope.spawn(|| -> Result<(), Failure> {
                    loop {
                        let index = next_game.fetch_add(1, Ordering::Relaxed);
                        if index >= cli.games {
                            return Ok(());
                        }
                        let mut played = SelfPlayGame::new(cli, index)?;
                        while let Some(slot) = played.next_to_think()? {
                            let mut budget = Budget::new(cli.budget);
                            let command =
                                StrongBot.decide(&played.game, slot, &mut played.rng, &mut budget);
                            played.play_command(slot, command)?;
                        }
                        let mut out = out.lock().map_err(|_| "a worker failed while writing")?;
                        played.into_record().write(&mut **out)?;
                    }
                })
            })
            .collect();
        workers
            .into_iter()
            .try_for_each(|worker| worker.join().map_err(|_| "a worker panicked")?)
    })
}
