use crate::bots::{BotMind, BotName, Character};
use crate::model::PlayerSlot;
use crate::tuning::{BOT_LEAVE_AT_ONCE_MASS, BOT_NAME_COUNT, BOT_RESPAWN_TICKS, MAX_PLAYERS};
use crate::world::{Life, PlayerKind, World};

impl World {
    /// Keeps the bots at `bots_wanted`: extra ones leave (the lightest first; heavy ones stay
    /// until eaten), missing ones come back from the leaving or join anew.
    pub(crate) fn manage_population(&mut self) {
        let wanted = self.bots_wanted();
        let mut staying = self.bots(false).count();
        while staying > wanted {
            let lightest = self.bots(false).min_by(|a, b| {
                self.total_mass_of(*a)
                    .get()
                    .total_cmp(&self.total_mass_of(*b).get())
            });
            let Some(slot) = lightest else { break };
            self.set_leaving(slot, true);
            staying -= 1;
        }
        while staying < wanted {
            let returning = self.bots(true).next();
            if let Some(slot) = returning {
                self.set_leaving(slot, false);
            } else if !self.add_bot() {
                break;
            }
            staying += 1;
        }
        for index in 0..MAX_PLAYERS {
            let Some(slot) = PlayerSlot::new(index) else {
                continue;
            };
            let Some(player) = self.player(slot) else {
                continue;
            };
            let PlayerKind::Bot(mind) = player.kind else {
                continue;
            };
            let small = self.total_mass_of(slot).get() < BOT_LEAVE_AT_ONCE_MASS;
            if mind.leaving && (small || !player.life.is_alive()) {
                self.remove_player(slot);
            }
        }
    }

    pub(crate) fn respawn_bots(&mut self) {
        for index in 0..MAX_PLAYERS {
            let Some(slot) = PlayerSlot::new(index) else {
                continue;
            };
            let Some(player) = self.player(slot) else {
                continue;
            };
            if let (PlayerKind::Bot(mind), Life::Dead { since }) = (player.kind, player.life)
                && !mind.leaving
                && self.tick >= since + BOT_RESPAWN_TICKS
            {
                self.spawn_player(slot);
            }
        }
    }

    fn bots(&self, leaving: bool) -> impl Iterator<Item = PlayerSlot> + '_ {
        self.players
            .iter()
            .enumerate()
            .filter_map(move |(index, player)| match player {
                Some(player) => match &player.kind {
                    PlayerKind::Bot(mind) if mind.leaving == leaving => PlayerSlot::new(index),
                    _ => None,
                },
                None => None,
            })
    }

    fn set_leaving(&mut self, slot: PlayerSlot, leaving: bool) {
        if let Some(player) = self.player_mut(slot)
            && let PlayerKind::Bot(mind) = &mut player.kind
        {
            mind.leaving = leaving;
        }
    }

    fn add_bot(&mut self) -> bool {
        let mut taken = [false; BOT_NAME_COUNT as usize];
        for player in self.players.iter().flatten() {
            if let PlayerKind::Bot(mind) = player.kind
                && let Some(flag) = taken.get_mut(usize::from(mind.name.index()))
            {
                *flag = true;
            }
        }
        let free = taken.iter().filter(|taken| !**taken).count() as u32;
        let pick = self.rng.below(free.max(1)) as usize;
        let name = taken
            .iter()
            .enumerate()
            .filter(|(_, taken)| !**taken)
            .nth(pick)
            .and_then(|(index, _)| BotName::new(index as u8))
            .or_else(|| BotName::new(self.rng.below(u32::from(BOT_NAME_COUNT)) as u8));
        let Some(name) = name else { return false };
        let character = if self.rng.chance(1, 2) {
            Character::Aggressive
        } else {
            Character::Cautious
        };
        let mind = BotMind {
            character,
            name,
            leaving: false,
        };
        match self.add_player(PlayerKind::Bot(mind)) {
            Some(slot) => {
                self.spawn_player(slot);
                true
            }
            None => false,
        }
    }
}
