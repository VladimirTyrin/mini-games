use std::io::Write;

use mg_core::Slot;
use mg_tictactoe_lab::{Beginning, Judgement, MoveRecord, TreeSearch, Visit};

use crate::judge_process::{JudgeProcess, Stones, stones_of};
use crate::self_play_game::SelfPlayGame;
use crate::{Cli, Failure};

/// Plays many games side by side. Each goes on until it needs a position judged; then all those
/// positions are judged at once, which is what a graphics card is good at.
pub(crate) fn play(
    cli: &Cli,
    threads: usize,
    program: &str,
    arguments: &[String],
    out: &mut impl Write,
) -> Result<(), Failure> {
    let mut judge = JudgeProcess::start(program, arguments)?;
    let mut indices = 0..cli.games;
    let mut games: Vec<NetGame> = indices
        .by_ref()
        .take(cli.at_once)
        .map(|index| NetGame::new(cli, index))
        .collect::<Result<_, _>>()?;
    while !games.is_empty() {
        advance_all(&mut games, threads)?;
        let mut going_on = Vec::with_capacity(games.len());
        for game in games {
            if let Stage::Over = game.stage {
                game.played.into_record().write(out)?;
                // Joins the others in the next round.
                if let Some(index) = indices.next() {
                    going_on.push(NetGame::new(cli, index)?);
                }
            } else {
                going_on.push(game);
            }
        }
        games = going_on;
        let waiting: Vec<&mut NetGame> = games
            .iter_mut()
            .filter(|game| game.waiting.is_some())
            .collect();
        let positions: Vec<Stones> = waiting.iter().filter_map(|game| game.waiting).collect();
        if positions.is_empty() {
            continue;
        }
        for (game, judgement) in waiting.into_iter().zip(judge.judge(&positions)?) {
            game.resume(&judgement);
        }
    }
    judge.finish()
}

fn advance_all(games: &mut [NetGame], threads: usize) -> Result<(), Failure> {
    let share = games.len().div_ceil(threads);
    std::thread::scope(|scope| {
        let workers: Vec<_> = games
            .chunks_mut(share)
            .map(|games| scope.spawn(|| games.iter_mut().try_for_each(NetGame::advance)))
            .collect();
        workers
            .into_iter()
            .try_for_each(|worker| worker.join().map_err(|_| "a worker panicked")?)
    })
}

#[derive(Debug)]
struct NetGame {
    played: SelfPlayGame,
    visits: u32,
    stage: Stage,
    /// The position to judge before the game can go on.
    waiting: Option<Stones>,
}

#[derive(Debug)]
enum Stage {
    BetweenMoves,
    Searching {
        slot: Slot,
        search: Box<TreeSearch>,
        progress: Progress,
    },
    Over,
}

#[derive(Clone, Copy, Debug)]
enum Progress {
    /// The root is not judged yet.
    Opening,
    VisitsLeft(u32),
}

impl NetGame {
    fn new(cli: &Cli, index: u32) -> Result<Self, Failure> {
        Ok(Self {
            played: SelfPlayGame::new(cli, index)?,
            visits: cli.visits,
            stage: Stage::BetweenMoves,
            waiting: None,
        })
    }

    /// Plays until a position needs judging or the game is over.
    fn advance(&mut self) -> Result<(), Failure> {
        while self.waiting.is_none() {
            match &mut self.stage {
                Stage::Over => return Ok(()),
                Stage::BetweenMoves => self.begin_move()?,
                Stage::Searching {
                    slot,
                    search,
                    progress: Progress::VisitsLeft(0) | Progress::Opening,
                } => {
                    let chosen =
                        MoveRecord::of_search(&search.moves()).ok_or("the net did not move")?;
                    self.played.play(*slot, chosen)?;
                    self.stage = Stage::BetweenMoves;
                }
                Stage::Searching {
                    search,
                    progress: Progress::VisitsLeft(left),
                    ..
                } => {
                    *left -= 1;
                    if search.visit() == Visit::NeedsJudgement {
                        self.waiting = Some(stones_of(search.board(), search.to_move()));
                    }
                }
            }
        }
        Ok(())
    }

    fn begin_move(&mut self) -> Result<(), Failure> {
        let Some(slot) = self.played.next_to_think()? else {
            self.stage = Stage::Over;
            return Ok(());
        };
        let mark = self.played.game.mark_of(slot).ok_or("nobody sits there")?;
        let mut search = Box::new(TreeSearch::new(&self.played.game, mark));
        match search.begin() {
            Beginning::Forced(forced) => {
                let chosen = MoveRecord::of_search(&[forced]).ok_or("the net did not move")?;
                self.played.play(slot, chosen)?;
            }
            Beginning::NeedsJudgement => {
                self.waiting = Some(stones_of(search.board(), mark));
                self.stage = Stage::Searching {
                    slot,
                    search,
                    progress: Progress::Opening,
                };
            }
        }
        Ok(())
    }

    fn resume(&mut self, judgement: &Judgement) {
        self.waiting = None;
        if let Stage::Searching {
            search, progress, ..
        } = &mut self.stage
        {
            search.resume(judgement);
            if let Progress::Opening = progress {
                search.add_noise(&mut self.played.rng);
                *progress = Progress::VisitsLeft(self.visits);
            }
        }
    }
}
