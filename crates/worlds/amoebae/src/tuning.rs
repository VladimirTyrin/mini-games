//! Every number of the game in one place, to be tuned by playing. Distances are world units,
//! speeds world units per second, durations ticks unless the name says otherwise.

pub const TICKS_PER_SECOND: u32 = 25;
pub(crate) const SECONDS_PER_TICK: f32 = 1.0 / TICKS_PER_SECOND as f32;

pub const MAP_SIDE: f32 = 6000.0;

pub const MAX_PEOPLE: usize = 100;
/// Bots fill the world up to this many players, people included.
pub const TARGET_POPULATION: usize = 20;
/// People and bots together never exceed this: bots never outnumber `TARGET_POPULATION`.
pub const MAX_PLAYERS: usize = MAX_PEOPLE + TARGET_POPULATION;

pub const MAX_PIECES: usize = 16;
pub(crate) const MAX_LIVE_CELLS: usize = MAX_PLAYERS * MAX_PIECES;
/// Cells eaten or merged during a tick stay in storage until it ends. A player's live pieces never
/// exceed `MAX_PIECES`, and what one player can lose and grow back within a tick stays under as
/// many again, while a leaving player's cells go at once: twice the live limit always has room,
/// so adding a cell never fails.
pub(crate) const CELL_CAPACITY: usize = 2 * MAX_LIVE_CELLS;

pub const RADIUS_PER_SQRT_MASS: f32 = 10.0;
pub(crate) const START_MASS: f32 = 10.0;
pub(crate) const MAX_CELL_MASS: f32 = 22_500.0;

/// Speed of a cell of mass 1; it falls as mass^SPEED_MASS_EXPONENT.
pub(crate) const SPEED_AT_UNIT_MASS: f32 = 700.0;
pub(crate) const SPEED_MASS_EXPONENT: f32 = 0.35;

/// A cell eats another of at most 1/EAT_RATIO its mass...
pub(crate) const EAT_RATIO: f32 = 1.25;
/// ...once it covers the victim's centre and this share of the victim's radius beyond it.
pub(crate) const COVER_SHARE: f32 = 0.6;

pub(crate) const SPAWN_PROTECTION_TICKS: u64 = 3 * TICKS_PER_SECOND as u64;
pub(crate) const SPAWN_CANDIDATES: usize = 12;

/// Cells heavier than this lose DECAY_PER_SECOND of their mass every second.
pub(crate) const DECAY_START_MASS: f32 = 400.0;
pub(crate) const DECAY_PER_SECOND: f32 = 0.002;

pub const FOOD_MASS: f32 = 1.0;
pub const FOOD_RADIUS: f32 = 9.0;
pub(crate) const FOOD_TARGET: usize = 1800;
pub(crate) const FOOD_SPAWN_PER_TICK: usize = 20;

pub(crate) const MIN_SPLIT_MASS: f32 = 36.0;
pub(crate) const SPLIT_SPEED: f32 = 1800.0;
/// The share of a launched piece's boost kept from one tick to the next.
pub(crate) const BOOST_KEPT_PER_TICK: f32 = 0.88;
/// Pieces moving faster than this from a split do not push each other apart yet.
pub(crate) const FLYING_SPEED: f32 = 250.0;
pub(crate) const MERGE_DELAY_BASE_TICKS: u64 = 10 * TICKS_PER_SECOND as u64;
/// Heavier pieces wait longer before they may merge: this many ticks per unit of mass.
pub(crate) const MERGE_DELAY_TICKS_PER_MASS: f32 = 0.25;

pub(crate) const MIN_EJECT_MASS: f32 = 32.0;
pub(crate) const EJECT_COST: f32 = 16.0;
pub const EJECTED_MASS: f32 = 12.0;
pub(crate) const EJECT_SPEED: f32 = 1400.0;
pub(crate) const EJECTED_KEPT_PER_TICK: f32 = 0.86;
pub(crate) const EJECT_INTERVAL_TICKS: u64 = 3;
/// A blob just thrown cannot be eaten at once, or its own cell would swallow it back.
pub(crate) const EJECTED_EDIBLE_AFTER_TICKS: u64 = 5;
pub(crate) const MAX_EJECTED: usize = 1000;
/// Blobs nobody eats dry up after this long; with the storage full, a new blob takes the place of
/// the oldest, so ejecting never stops working.
pub(crate) const EJECTED_LIFETIME_TICKS: u64 = 60 * TICKS_PER_SECOND as u64;

pub(crate) const VIRUS_MASS: f32 = 100.0;
pub(crate) const VIRUS_TARGET: usize = 25;
pub(crate) const MAX_VIRUSES: usize = 40;
pub(crate) const VIRUS_SPAWN_INTERVAL_TICKS: u64 = TICKS_PER_SECOND as u64;
pub(crate) const VIRUS_FEEDS_TO_SHOOT: u8 = 7;
/// Shots one virus can fire in a tick (each its own way); more feeds in one tick only reset it.
pub(crate) const VIRUS_SHOTS_PER_TICK: usize = 4;
pub(crate) const VIRUS_SHOT_SPEED: f32 = 1500.0;
pub(crate) const VIRUS_KEPT_PER_TICK: f32 = 0.9;
/// A popped cell breaks into pieces no lighter than this (as far as its mass allows).
pub(crate) const POP_MIN_PIECE_MASS: f32 = 16.0;
pub(crate) const POP_SPEED: f32 = 1200.0;

/// The view's half side: VIEW_BASE + VIEW_PER_SQRT_MASS · √(total mass), and at least the spread
/// of one's pieces plus VIEW_MARGIN.
pub(crate) const VIEW_BASE: f32 = 450.0;
pub(crate) const VIEW_PER_SQRT_MASS: f32 = 24.0;
pub(crate) const VIEW_MARGIN: f32 = 300.0;
/// Snapshots cover the view grown by this share, so nothing pops in at the screen's edge while
/// the camera follows.
pub(crate) const SNAPSHOT_MARGIN_SHARE: f32 = 0.15;

pub const BOT_NAME_COUNT: u8 = 24;
pub(crate) const BOT_THINK_INTERVAL_TICKS: u64 = 4;
pub(crate) const BOT_RESPAWN_TICKS: u64 = 2 * TICKS_PER_SECOND as u64;
/// A bot told to leave goes at once while it is this light; heavier ones stay until eaten.
pub(crate) const BOT_LEAVE_AT_ONCE_MASS: f32 = 60.0;
