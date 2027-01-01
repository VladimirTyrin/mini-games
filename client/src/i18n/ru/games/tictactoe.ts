import type { Messages } from "../../messages";

export const tictactoe: Messages["games"]["tictactoe"] = {
  title: "Крестики-нолики",
  tagline: "N в ряд на большом поле",
  inARow: (count) => `${count} в ряд`,
  facts: {
    hostStarts: "начинает хост",
    guestStarts: "начинает гость",
    randomStart: "первый ход по жребию",
  },
  bots: {
    minimax: "Умный бот",
    random: "Случайный бот",
    strong: "Сильный бот",
    intuition: "Интуитивный бот",
  },
  botNotes: {
    minimax: "Считает на несколько ходов вперёд, но может пропустить долгую атаку",
    random: "Ставит знак где попало рядом с другими: обыграть легко",
    strong: "Самый сильный: видит далеко вперёд и строит атаки, которые трудно остановить",
    intuition:
      "Ходит по наитию и сразу: чувствует хорошие места, но может не заметить ловушку. Играет только в пять в ряд",
  },
  controls: {
    keyboard: "Щёлкни по клетке, чтобы поставить свой знак",
    touch: "Нажми на клетку, чтобы поставить свой знак",
  },
  settings: {
    inARowToWin: "В ряд для победы",
    firstMove: "Первый ход",
    firstMoveHelp: "Играет крестиками",
  },
  board: {
    draw: "Ничья",
    nobodyWins: "Победителя нет",
    wins: (name) => `Победа: ${name}`,
    opponentLeft: "Соперник вне игры — победа",
    gameOver: "Игра окончена",
    youWin: "Победа",
    youLose: "Поражение",
    choosingFirst: "Выбираем, кто начнёт…",
    playersTurn: (name) => `Ходит ${name}`,
    yourTurn: "Твой ход",
    opponentsTurn: "Ход соперника",
    youPlayBeforeMark: "(ты играешь",
    youPlayAfterMark: ")",
  },
  marks: {
    x: "Крестик",
    o: "Нолик",
  },
};
