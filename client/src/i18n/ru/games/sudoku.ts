import type { Messages } from "../../messages";

export const sudoku: Messages["games"]["sudoku"] = {
  title: "Судоку",
  tagline: "От 1 до 9 в каждой строке, столбце и квадрате",
  levels: {
    easy: "Лёгкий",
    medium: "Средний",
    hard: "Сложный",
    expert: "Эксперт",
    unknown: "По умолчанию",
  },
  checking: {
    whenFull: "В конце",
    live: "Сразу",
  },
  facts: {
    whenFull: "проверка в конце",
    live: "конфликты видны сразу",
  },
  controls: {
    keyboard:
      "Стрелки или щелчок — выбрать клетку · 1–9 — поставить цифру, Shift+1–9 — заметку · N — режим заметок · Backspace — стереть · Z — отменить",
    touch: "Нажми на клетку, потом на цифру · ✎ — режим заметок",
  },
  settings: {
    level: "Сложность",
    levelHelp: "Для сложного и эксперта нужны продвинутые приёмы",
    checking: "Конфликты",
    checkingHelp: "Одинаковые цифры в строке, столбце или квадрате",
  },
  board: {
    dealing: "Составляем головоломку…",
    solved: "Решено!",
    abandoned: "Игра прервана",
    clashes: "Есть конфликты",
    fullWithClashes: "Сетка заполнена, но есть конфликты",
    best: (time) => `Рекорд ${time}`,
    solvedCount: (count) => `решено ${count}`,
    undo: "Отменить",
    undoWithKey: "Отменить (Z)",
    erase: "Стереть",
    eraseWithKey: "Стереть (Backspace)",
    notes: "Заметки",
    notesWithKey: "Заметки (N)",
    digitLabel: (digit, left) => `${digit}, осталось ${left}`,
    cellLabel: (row, column) => `Строка ${row}, столбец ${column}`,
    notesLabel: (digits) => `заметки ${digits}`,
    timerLabel: "Время",
  },
  end: {
    solved: "Решено",
    solvedIn: (time) => `Решено за ${time}`,
    newBest: (time) => `Решено за ${time} — новый рекорд`,
  },
};
