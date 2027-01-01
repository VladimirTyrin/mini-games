use mg_core::{
    Bot, Budget, CoreRng, Game, GameSettings, HasBots, PlayerKind, PlayerSpec, Slot, Viewer,
};
use mg_snake::{BotKind, Command, DeadSnakeBehavior, Settings, Snake, View, WallCollisionMode};
use mg_snake_lab::{Sight, Turn};

use crate::chair::Chair;
use crate::{Cli, Failure};

const FOR_FOOD: f32 = 0.05;
const FOR_DYING: f32 = -0.3;
/// Shared out over the rivals it outlives.
const FOR_OUTLIVING_ALL: f32 = 0.5;
const FOR_WINNING: f32 = 1.0;

/// One game after another.
#[derive(Debug)]
pub(crate) struct Table {
    cli: Cli,
    rng: CoreRng,
    game: Snake,
    view: View,
    ticks: u32,
    /// By seat; the trainer plays where there is none.
    bots: Vec<Option<BuiltIn>>,
    chairs: Vec<Chair>,
}

#[derive(Debug)]
struct BuiltIn {
    kind: BotKind,
    bot: Box<dyn Bot<Snake>>,
}

impl BuiltIn {
    fn new(kind: BotKind) -> Self {
        Self {
            kind,
            bot: Snake::make_bot(kind),
        }
    }

    fn decide(&mut self, game: &Snake, slot: Slot, rng: &mut CoreRng) -> Option<Command> {
        let mut budget = Budget::new(Snake::default_bot_budget(self.kind));
        self.bot.decide(game, slot, rng, &mut budget)
    }
}

impl Table {
    pub(crate) fn new(cli: &Cli, index: u64) -> Result<Self, Failure> {
        let mut rng = CoreRng::derive(cli.seed, index);
        let seating = Seating::draw(cli, &mut rng)?;
        let mut table = Self {
            cli: cli.clone(),
            view: seating.game.view(Viewer::Spectator),
            game: seating.game,
            bots: seating.bots,
            rng,
            ticks: 0,
            chairs: (0..cli.chairs).map(|_| Chair::default()).collect(),
        };
        table.look();
        Ok(table)
    }

    pub(crate) fn chairs(&self) -> &[Chair] {
        &self.chairs
    }

    pub(crate) fn play_tick(&mut self, turns: &[Turn]) -> Result<(), Failure> {
        let mut commands: Vec<(Slot, Command)> = Vec::new();
        for ((slot, bot), turn) in Slot::all(self.bots.len()).zip(&mut self.bots).zip(turns) {
            let command = match bot {
                Some(bot) => bot.decide(&self.game, slot, &mut self.rng),
                None => self
                    .view
                    .snakes
                    .get(slot.index())
                    .filter(|snake| snake.is_alive())
                    .and_then(|snake| turn.command(snake.direction)),
            };
            commands.extend(command.map(|command| (slot, command)));
        }
        for (slot, command) in commands {
            self.game
                .apply_command(slot, &command)
                .map_err(|refusal| format!("{command:?} is refused: {refusal:?}"))?;
        }
        for event in self.game.roll_world(&mut self.rng) {
            self.game
                .apply_world(&event)
                .map_err(|refusal| format!("{event:?} is refused: {refusal:?}"))?;
        }
        self.game.step();
        // Winning is never put off.
        let after = self.game.view(Viewer::Spectator);
        if let Some(winner) = after.victory_claimable_by {
            self.game
                .apply_command(winner, &Command::ClaimVictory)
                .map_err(|refusal| format!("the victory is refused: {refusal:?}"))?;
        }
        self.ticks += 1;
        let after = self.game.view(Viewer::Spectator);
        self.reward(&after);
        self.view = after;
        let is_trainer_playing = self.chairs.iter().any(|chair| chair.sight.is_some());
        if self.view.end.is_some() || self.ticks >= self.cli.longest_game || !is_trainer_playing {
            for chair in &mut self.chairs {
                chair.is_over |= chair.sight.is_some();
            }
            let seating = Seating::draw(&self.cli, &mut self.rng)?;
            self.game = seating.game;
            self.bots = seating.bots;
            self.view = self.game.view(Viewer::Spectator);
            self.ticks = 0;
        }
        self.look();
        Ok(())
    }

    fn reward(&mut self, after: &View) {
        let died = |index: usize| {
            let is_alive =
                |view: &View| view.snakes.get(index).is_some_and(|snake| snake.is_alive());
            is_alive(&self.view) && !is_alive(after)
        };
        let seats = after.snakes.len();
        let deaths = (0..seats).filter(|&index| died(index)).count();
        for (index, chair) in self.chairs.iter_mut().enumerate() {
            chair.reward = 0.0;
            chair.is_over = false;
            chair.has_won = false;
            let (Some(before), Some(snake), true) = (
                self.view.snakes.get(index),
                after.snakes.get(index),
                chair.sight.is_some(),
            ) else {
                continue;
            };
            if snake.score > before.score {
                chair.reward += FOR_FOOD;
            }
            let end = after.end.as_ref();
            if end.is_some_and(|end| end.winners == [snake.slot])
                || (seats == 1 && end.is_some() && snake.is_alive())
            {
                chair.reward += FOR_WINNING;
                chair.has_won = true;
            }
            if died(index) {
                chair.reward += FOR_DYING;
                chair.is_over = true;
                chair.sight = None;
            } else if seats > 1 {
                chair.reward += FOR_OUTLIVING_ALL * deaths as f32 / (seats - 1) as f32;
            }
        }
    }

    /// Shows every snake of the trainer the field as it is now.
    fn look(&mut self) {
        for (index, chair) in self.chairs.iter_mut().enumerate() {
            let slot = Slot::try_from(index)
                .ok()
                .filter(|_| matches!(self.bots.get(index), Some(None)));
            chair.sight = slot.and_then(|slot| Sight::of(&self.view, slot));
            chair.advice = None;
            if let (true, Some(slot), Some(snake), Some(_)) = (
                self.cli.teacher,
                slot,
                self.view.snakes.get(index),
                &chair.sight,
            ) {
                let command = BuiltIn::new(BotKind::Strong).decide(&self.game, slot, &mut self.rng);
                chair.advice = Some(Turn::of_command(command.as_ref(), snake.direction));
            }
        }
    }
}

/// A new game and who plays it.
#[derive(Debug)]
struct Seating {
    game: Snake,
    bots: Vec<Option<BuiltIn>>,
}

impl Seating {
    fn draw(cli: &Cli, rng: &mut CoreRng) -> Result<Self, Failure> {
        let settings = if !cli.exam && rng.chance(cli.other_settings, 100) {
            other_settings(rng)?
        } else {
            Settings::default()
        };
        let most = u32::try_from(cli.chairs)?;
        let seats = if cli.exam {
            cli.chairs
        } else {
            rng.range_inclusive(2.min(most), most) as usize
        };
        let has_bots = cli.exam || rng.chance(cli.with_bots, 100);
        // The first seat of the shuffled ones is always the trainer's.
        let mut order: Vec<usize> = (0..seats).collect();
        rng.shuffle(&mut order);
        let mut bots: Vec<Option<BuiltIn>> = (0..seats).map(|_| None).collect();
        for &seat in order.iter().skip(1) {
            if !has_bots || !(cli.exam || rng.chance(2, 3)) {
                continue;
            }
            let kind = if cli.exam || rng.chance(4, 5) {
                BotKind::Strong
            } else {
                BotKind::Careful
            };
            if let Some(place) = bots.get_mut(seat) {
                *place = Some(BuiltIn::new(kind));
            }
        }
        let players = vec![
            PlayerSpec {
                kind: PlayerKind::Bot
            };
            seats
        ];
        Ok(Self {
            game: Snake::new(&settings, &players)?,
            bots,
        })
    }
}

fn other_settings(rng: &mut CoreRng) -> Result<Settings, Failure> {
    let mut raw = Settings::default().to_raw();
    raw.field_width = rng.range_inclusive(10, 30);
    raw.field_height = rng.range_inclusive(10, 30);
    if rng.chance(1, 2) {
        raw.wall_collision_mode = WallCollisionMode::Death;
    }
    if rng.chance(1, 4) {
        raw.dead_snake_behavior = DeadSnakeBehavior::StayOnField;
    }
    raw.max_food_count = rng.range_inclusive(1, 5);
    Ok(Settings::parse(raw)?)
}
