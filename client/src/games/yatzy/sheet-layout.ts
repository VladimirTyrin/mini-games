/** How the rows are named: the badge and the name, the name alone (it may wrap), the badge alone. */
export type LabelStyle = "full" | "name" | "badge";

export interface SheetLayout {
  /** The upper half beside the lower one instead of above it. */
  readonly split: boolean;
  readonly rowPx: number;
  /** Of the whole table, the total under the halves included. */
  readonly heightPx: number;
  readonly labelPx: number;
  readonly columnPx: number;
  readonly fontPx: number;
  readonly labels: LabelStyle;
  /** Room for what each line gives, next to its name. */
  readonly hints: boolean;
}

/** Names, 15 categories, the upper sum, the bonus and the total. */
const SHEET_ROWS = 19;
/** Of each half: names and nine lines on the right, as high on the left. */
const HALF_ROWS = 10;
/** The upper half has a row less to show: its sum and bonus take three between them. */
export const SPLIT_SUMMARY_ROWS = 1.5;
/** Lower rows than this are hard to hit: the halves go side by side. */
const COMFORTABLE_ROW_PX = 32;
/** Enough for rows that are only read. */
const READABLE_ROW_PX = 20;
const MAX_ROW_PX = 58;
const MIN_COLUMN_PX = 28;
const MIN_NAME_PX = 62;
const BADGE_ONLY_PX = 36;
const BADGE_FONT_PX = 12;
/** Names may wrap between words, not inside one ("Фулл-хаус", "Четвёрки"). */
const LONGEST_WORD_EM = 5.4;
const MIN_FULL_FONT_PX = 12;
const MAX_FONT_PX = 21;
/** A badge and the longest name ("Four of a kind", "Большой стрит") on one line. */
const FULL_LABEL_EM = 10.2;
const FULL_PADDING_PX = 14;
const HINT_EM = 6.5;
/** Three digits with air around them. */
const COLUMN_EM = 3.2;
export const SPLIT_GAP_PX = 8;

const clamp = (low: number, value: number, high: number) => Math.max(low, Math.min(high, value));

/**
 * Fits the score sheet of `seats` players into `width` × `height`, as large as it goes.
 * `splitInPlay`: the game is over and the sheet only read; it keeps the arrangement it was filled
 * in while that stays readable.
 */
export function sheetLayout(
  width: number,
  height: number,
  seats: number,
  splitInPlay?: boolean,
): SheetLayout {
  const singleRow = Math.floor(height / SHEET_ROWS);
  const split = splitInPlay || singleRow < (splitInPlay === false ? READABLE_ROW_PX : COMFORTABLE_ROW_PX);
  // The total goes under both halves, for it is the sum of both.
  const splitRow = Math.floor((height - SPLIT_GAP_PX) / (HALF_ROWS + 1));
  const rowPx = clamp(18, split ? splitRow : singleRow, MAX_ROW_PX);
  const heightPx = split ? rowPx * (HALF_ROWS + 1) + SPLIT_GAP_PX : rowPx * SHEET_ROWS;
  const room = Math.floor(split ? (width - SPLIT_GAP_PX) / 2 : width);
  // Full names in as large a type as the rows and the width take.
  const widestFont = (room - FULL_PADDING_PX) / (FULL_LABEL_EM + seats * COLUMN_EM);
  const fontPx = Math.floor(Math.min(rowPx * 0.4, MAX_FONT_PX, widestFont));
  if (fontPx >= MIN_FULL_FONT_PX) {
    const fullPx = Math.ceil(fontPx * FULL_LABEL_EM + FULL_PADDING_PX);
    const hintPx = Math.ceil(fontPx * HINT_EM);
    const hints = !split && room - seats * fontPx * COLUMN_EM >= fullPx + hintPx;
    const labelPx = hints ? fullPx + hintPx : fullPx;
    const columnPx = Math.floor(Math.min((room - labelPx) / seats, fontPx * 8));
    return { split, rowPx, heightPx, labelPx, columnPx, fontPx, labels: "full", hints };
  }
  const withNames = room - seats * MIN_COLUMN_PX >= MIN_NAME_PX;
  const labelPx = withNames ? Math.floor(clamp(MIN_NAME_PX, room - seats * 44, 108)) : BADGE_ONLY_PX;
  return {
    split,
    rowPx,
    heightPx,
    labelPx,
    columnPx: Math.floor((room - labelPx) / seats),
    fontPx: withNames ? clamp(11, Math.floor((labelPx - 8) / LONGEST_WORD_EM), 14) : BADGE_FONT_PX,
    labels: withNames ? "name" : "badge",
    hints: false,
  };
}
