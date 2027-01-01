import { t } from "@/i18n";
import { YatzyCategory } from "@/proto/minigames/v2/yatzy_pb";

export const UPPER: readonly YatzyCategory[] = [
  YatzyCategory.ONES,
  YatzyCategory.TWOS,
  YatzyCategory.THREES,
  YatzyCategory.FOURS,
  YatzyCategory.FIVES,
  YatzyCategory.SIXES,
];

export const LOWER: readonly YatzyCategory[] = [
  YatzyCategory.PAIR,
  YatzyCategory.TWO_PAIRS,
  YatzyCategory.THREE_OF_A_KIND,
  YatzyCategory.FOUR_OF_A_KIND,
  YatzyCategory.FULL_HOUSE,
  YatzyCategory.SMALL_STRAIGHT,
  YatzyCategory.LARGE_STRAIGHT,
  YatzyCategory.YATZY,
  YatzyCategory.CHANCE,
];

export function categoryName(category: YatzyCategory): string {
  return t.games.yatzy.categories[category];
}

/** What the line gives, in a few characters: "25", or what is added up. */
export function categoryHint(category: YatzyCategory): string {
  return t.games.yatzy.hints[category];
}

/** The die face an upper line counts; `null` for a lower line. */
export function faceOf(category: YatzyCategory): number | null {
  const index = UPPER.indexOf(category);
  return index < 0 ? null : index + 1;
}

/** A sign for a lower line where its name does not fit; the same in every language. */
export const LOWER_SIGNS: Partial<Record<YatzyCategory, string>> = {
  [YatzyCategory.PAIR]: "×2",
  [YatzyCategory.TWO_PAIRS]: "2+2",
  [YatzyCategory.THREE_OF_A_KIND]: "×3",
  [YatzyCategory.FOUR_OF_A_KIND]: "×4",
  [YatzyCategory.FULL_HOUSE]: "3+2",
  [YatzyCategory.SMALL_STRAIGHT]: "4↗",
  [YatzyCategory.LARGE_STRAIGHT]: "5↗",
  [YatzyCategory.YATZY]: "×5",
  [YatzyCategory.CHANCE]: "?",
};
