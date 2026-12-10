import { t } from "@/i18n";
import { SudokuChecking, SudokuLevel } from "@/proto/minigames/v2/sudoku_pb";

export function levelOptions(): { value: SudokuLevel; label: string }[] {
  const labels = t.games.sudoku.levels;
  return [
    { value: SudokuLevel.EASY, label: labels.easy },
    { value: SudokuLevel.MEDIUM, label: labels.medium },
    { value: SudokuLevel.HARD, label: labels.hard },
    { value: SudokuLevel.EXPERT, label: labels.expert },
  ];
}

export function levelLabel(level: SudokuLevel): string {
  return levelOptions().find((option) => option.value === level)?.label ?? t.games.sudoku.levels.unknown;
}

export function checkingOptions(): { value: SudokuChecking; label: string }[] {
  const labels = t.games.sudoku.checking;
  return [
    { value: SudokuChecking.WHEN_FULL, label: labels.whenFull },
    { value: SudokuChecking.LIVE, label: labels.live },
  ];
}
