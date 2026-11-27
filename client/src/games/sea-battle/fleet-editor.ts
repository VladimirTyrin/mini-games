import { type SeaBattleShip, SeaBattleOrientation } from "@/proto/minigames/v2/sea_battle_pb";

export const SIDE = 10;

/** A ship on the board: its bow (top or left end), length and direction. */
export interface EditorShip {
  x: number;
  y: number;
  length: number;
  horizontal: boolean;
}

export interface CellPoint {
  x: number;
  y: number;
}

/** Row-major index of a cell, `0..SIDE * SIDE`. */
export function cellIndex(cell: CellPoint): number {
  return cell.y * SIDE + cell.x;
}

/** The cell at a row-major index. */
export function cellAt(index: number): CellPoint {
  return { x: index % SIDE, y: Math.floor(index / SIDE) };
}

export function shipCells(ship: EditorShip): CellPoint[] {
  return Array.from({ length: ship.length }, (_, step) =>
    ship.horizontal ? { x: ship.x + step, y: ship.y } : { x: ship.x, y: ship.y + step },
  );
}

export function cellsOf(ships: readonly EditorShip[]): Set<number> {
  return new Set(ships.flatMap((ship) => shipCells(ship).map(cellIndex)));
}

export function fromWire(ship: SeaBattleShip): EditorShip {
  return {
    x: ship.bow?.x ?? 0,
    y: ship.bow?.y ?? 0,
    length: ship.length,
    horizontal: ship.orientation !== SeaBattleOrientation.VERTICAL,
  };
}

export function toWire(ship: EditorShip): {
  bow: CellPoint;
  length: number;
  orientation: SeaBattleOrientation;
} {
  return {
    bow: { x: ship.x, y: ship.y },
    length: ship.length,
    orientation: ship.horizontal ? SeaBattleOrientation.HORIZONTAL : SeaBattleOrientation.VERTICAL,
  };
}
