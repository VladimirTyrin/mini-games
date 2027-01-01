use std::io::{Read, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

use mg_tictactoe::{Mark, TacticalBoard};
use mg_tictactoe_lab::{BOARD_SIDE, Judgement};

use crate::Failure;

const CELLS: usize = BOARD_SIDE * BOARD_SIDE;
/// The policy and the value.
const NUMBERS: usize = CELLS + 1;

/// A position as `ml/tictactoe/judge.py` reads it: 1 for a mark of the side to move, 2 for the
/// other's.
pub(crate) type Stones = [u8; CELLS];

pub(crate) fn stones_of(board: &TacticalBoard, to_move: Mark) -> Stones {
    std::array::from_fn(|cell| match board.mark_at(cell as u16) {
        None => 0,
        Some(mark) if mark == to_move => 1,
        Some(_) => 2,
    })
}

/// `ml/tictactoe/judge.py`, running.
#[derive(Debug)]
pub(crate) struct JudgeProcess {
    child: Child,
    stdin: ChildStdin,
    stdout: ChildStdout,
}

impl JudgeProcess {
    pub(crate) fn start(program: &str, arguments: &[String]) -> Result<Self, Failure> {
        let mut child = Command::new(program)
            .args(arguments)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()?;
        let stdin = child.stdin.take().ok_or("the judge has no input")?;
        let stdout = child.stdout.take().ok_or("the judge has no output")?;
        Ok(Self {
            child,
            stdin,
            stdout,
        })
    }

    pub(crate) fn judge(&mut self, positions: &[Stones]) -> Result<Vec<Judgement>, Failure> {
        let count = u32::try_from(positions.len())?;
        self.stdin.write_all(&count.to_le_bytes())?;
        self.stdin.write_all(positions.as_flattened())?;
        self.stdin.flush()?;
        let mut answer = vec![0; positions.len() * NUMBERS * 4];
        self.stdout.read_exact(&mut answer)?;
        let (numbers, _) = answer.as_chunks::<4>();
        Ok(numbers
            .chunks(NUMBERS)
            .map(|numbers| {
                let mut numbers: Vec<f32> =
                    numbers.iter().copied().map(f32::from_le_bytes).collect();
                let value = numbers.pop().unwrap_or(0.0);
                Judgement {
                    policy: numbers,
                    value,
                }
            })
            .collect())
    }

    /// The judge stops when its input ends.
    pub(crate) fn finish(mut self) -> Result<(), Failure> {
        drop(self.stdin);
        let status = self.child.wait()?;
        if !status.success() {
            return Err(format!("the judge failed: {status}").into());
        }
        Ok(())
    }
}
