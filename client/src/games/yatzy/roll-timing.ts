/**
 * How long one die tumbles, and how much later each next one starts. The last lands before the
 * core lets a bot go on (`THROW_SETTLE_MS` in the game crate).
 */
export const ROLL_MS = 820;
export const ROLL_STAGGER_MS = 45;
/** From a throw until every die lies still. */
export const ROLL_SETTLED_MS = ROLL_MS + 4 * ROLL_STAGGER_MS;
