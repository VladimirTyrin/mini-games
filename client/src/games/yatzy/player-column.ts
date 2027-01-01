/** One player as the board shows them: a column of the sheet and a line of the standings. */
export interface PlayerColumn {
  readonly slot: number;
  readonly name: string;
  readonly isBot: boolean;
  readonly tone: SeatTone;
}

export interface SeatTone {
  readonly text: string;
  readonly token: string;
  readonly column: string;
}

const TONES: readonly [SeatTone, ...SeatTone[]] = [
  { text: "text-emerald-300", token: "bg-emerald-600", column: "bg-emerald-400/12" },
  { text: "text-sky-300", token: "bg-sky-600", column: "bg-sky-400/12" },
  { text: "text-amber-300", token: "bg-amber-600", column: "bg-amber-400/12" },
  { text: "text-fuchsia-300", token: "bg-fuchsia-600", column: "bg-fuchsia-400/12" },
];

export function seatTone(slot: number): SeatTone {
  return TONES[slot % TONES.length] ?? TONES[0];
}
