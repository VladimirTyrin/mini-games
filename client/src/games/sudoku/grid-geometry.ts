export const SIZE = 9;
export const CELLS = SIZE * SIZE;

export function rowOf(cell: number): number {
  return Math.floor(cell / SIZE);
}

export function columnOf(cell: number): number {
  return cell % SIZE;
}

export function boxOf(cell: number): number {
  return Math.floor(rowOf(cell) / 3) * 3 + Math.floor(columnOf(cell) / 3);
}

/** Shares a row, a column or a box with `other`, and is not `other`. */
export function sees(cell: number, other: number): boolean {
  return (
    cell !== other &&
    (rowOf(cell) === rowOf(other) || columnOf(cell) === columnOf(other) || boxOf(cell) === boxOf(other))
  );
}

/** The cell of box `box` (reading order) at `position` within it (reading order). */
export function cellInBox(box: number, position: number): number {
  const row = Math.floor(box / 3) * 3 + Math.floor(position / 3);
  const column = (box % 3) * 3 + (position % 3);
  return row * SIZE + column;
}

/** The cell an arrow key moves the selection to, wrapping round the edges. */
export function moved(cell: number, rows: number, columns: number): number {
  const row = (rowOf(cell) + rows + SIZE) % SIZE;
  const column = (columnOf(cell) + columns + SIZE) % SIZE;
  return row * SIZE + column;
}
