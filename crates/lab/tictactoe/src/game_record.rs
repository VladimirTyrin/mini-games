use std::io::{self, Write};

use mg_tictactoe::{Command, Mark};

use crate::place;
use crate::tree_search::SearchedMove;

/// A finished game for the trainer.
#[derive(Clone, Debug, Default)]
pub struct GameRecord {
    /// The first moves, random ones, say nothing about how to play.
    pub opening_moves: u8,
    /// `None`: a draw.
    pub winner: Option<Mark>,
    pub moves: Vec<MoveRecord>,
}

#[derive(Clone, Debug, Default)]
pub struct MoveRecord {
    pub cell: u8,
    /// How much of a tree search went into each cell, in 255ths. Empty when the move itself is
    /// all there is to learn.
    pub search_shares: Vec<(u8, u8)>,
}

impl MoveRecord {
    /// The most visited move; `None` when there were no moves.
    pub fn of_search(moves: &[SearchedMove]) -> Option<Self> {
        let total: u32 = moves.iter().map(|searched| searched.visits).sum();
        let chosen = moves.first()?;
        let search_shares = moves
            .iter()
            .filter_map(|searched| {
                let share = u64::from(searched.visits) * 255 / u64::from(total.max(1));
                let cell = u8::try_from(searched.cell).ok()?;
                (share > 0).then_some((cell, u8::try_from(share).ok()?))
            })
            .collect();
        Some(Self {
            cell: u8::try_from(chosen.cell).ok()?,
            search_shares,
        })
    }

    pub fn command(&self) -> Command {
        place(u16::from(self.cell))
    }
}

impl GameRecord {
    /// `ml/tictactoe/games.py` reads it back.
    pub fn write(&self, out: &mut impl Write) -> io::Result<()> {
        let winner = match self.winner {
            None => 0,
            Some(Mark::X) => 1,
            Some(Mark::O) => 2,
        };
        let moves = u8::try_from(self.moves.len()).map_err(io::Error::other)?;
        out.write_all(&[self.opening_moves, winner, moves])?;
        for played in &self.moves {
            let shares = u8::try_from(played.search_shares.len()).map_err(io::Error::other)?;
            out.write_all(&[played.cell, shares])?;
            for &(cell, share) in &played.search_shares {
                out.write_all(&[cell, share])?;
            }
        }
        Ok(())
    }
}
