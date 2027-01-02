use crate::io::Command;
use crate::model::Direction;

/// What a snake can do in a tick, from where it heads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Turn {
    Left,
    Straight,
    Right,
}

impl Turn {
    pub const ALL: [Self; 3] = [Self::Left, Self::Straight, Self::Right];

    pub fn from_heading(self, heading: Direction) -> Direction {
        match self {
            Self::Left => right_of(heading).opposite(),
            Self::Straight => heading,
            Self::Right => right_of(heading),
        }
    }

    /// `None` keeps the snake straight on: the game takes only real turns.
    pub fn command(self, heading: Direction) -> Option<Command> {
        (self != Self::Straight).then(|| Command::Turn(self.from_heading(heading)))
    }

    /// The turn a bot made with `command`; no command is straight on.
    pub fn of_command(command: Option<&Command>, heading: Direction) -> Self {
        let Some(Command::Turn(direction)) = command else {
            return Self::Straight;
        };
        Self::ALL
            .into_iter()
            .find(|turn| turn.from_heading(heading) == *direction)
            .unwrap_or(Self::Straight)
    }
}

fn right_of(heading: Direction) -> Direction {
    match heading {
        Direction::Up => Direction::Right,
        Direction::Right => Direction::Down,
        Direction::Down => Direction::Left,
        Direction::Left => Direction::Up,
    }
}
