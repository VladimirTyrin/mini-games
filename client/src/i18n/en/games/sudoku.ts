export const sudoku = {
  title: "Sudoku",
  tagline: "1 to 9 in every row, column and box",
  levels: {
    easy: "Easy",
    medium: "Medium",
    hard: "Hard",
    expert: "Expert",
    unknown: "Default",
  },
  checking: {
    whenFull: "When full",
    live: "At once",
  },
  facts: {
    whenFull: "checked when full",
    live: "clashes shown at once",
  },
  controls: {
    keyboard:
      "Arrows or a click pick a cell · 1–9 place a digit, Shift+1–9 a note · N switches to notes · Backspace erases · Z undoes",
    touch: "Tap a cell, then a digit · ✎ switches to notes",
  },
  settings: {
    level: "Difficulty",
    levelHelp: "Hard and Expert need advanced techniques",
    checking: "Show clashes",
    checkingHelp: "Equal digits in a row, column or box",
  },
  board: {
    dealing: "Making a puzzle…",
    solved: "Solved!",
    abandoned: "Game abandoned",
    clashes: "Some digits clash",
    fullWithClashes: "The grid is full, but some digits clash",
    best: (time: string) => `Best ${time}`,
    solvedCount: (count: number) => `${count} solved`,
    undo: "Undo",
    undoWithKey: "Undo (Z)",
    erase: "Erase",
    eraseWithKey: "Erase (Backspace)",
    notes: "Notes",
    notesWithKey: "Notes (N)",
    digitLabel: (digit: number, left: number) => `${digit}, ${left} left`,
    cellLabel: (row: number, column: number) => `Row ${row}, column ${column}`,
    notesLabel: (digits: string) => `notes ${digits}`,
    timerLabel: "Time",
  },
  end: {
    solved: "Solved",
    solvedIn: (time: string) => `Solved in ${time}`,
    newBest: (time: string) => `Solved in ${time}, a new best`,
  },
};
