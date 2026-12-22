/**
 * Measuring and padding strings for the character grid.
 *
 * The grid aligns by counting cells, not by laying text out: a table pads each
 * cell to its column's width, and a terminal gives a wide character (CJK, a
 * full-width punctuation mark, most emoji) two cells. `width` counts the same
 * way NSH's terminal backend does, so a column stays aligned when its rows
 * hold Chinese, Japanese or Korean text.
 */

/** Code point ranges that take two cells in a terminal. */
const WIDE: readonly (readonly [number, number])[] = [
  [0x1100, 0x115f],
  [0x2e80, 0x303e],
  [0x3041, 0x33ff],
  [0x3400, 0x4dbf],
  [0x4e00, 0x9fff],
  [0xa000, 0xa4cf],
  [0xa960, 0xa97f],
  [0xac00, 0xd7a3],
  [0xf900, 0xfaff],
  [0xfe10, 0xfe19],
  [0xfe30, 0xfe6f],
  [0xff00, 0xff60],
  [0xffe0, 0xffe6],
  [0x1f300, 0x1f64f],
  [0x1f900, 0x1f9ff],
  [0x20000, 0x3fffd],
];

/** How many cells a code point takes: two for a wide character, none for a combining mark. */
function pointWidth(code: number): number {
  if (code === 0x200d || (code >= 0x0300 && code <= 0x036f) || (code >= 0xfe00 && code <= 0xfe0f)) return 0;
  for (const [from, to] of WIDE) if (code >= from && code <= to) return 2;
  return 1;
}

/** How many cells a string takes in a terminal's grid. */
export function width(text: string): number {
  let cells = 0;
  for (const char of text) cells += pointWidth(char.codePointAt(0) ?? 0);
  return cells;
}

/** Cuts a string to at most `cells` cells, ending it with the active ellipsis when it was longer. */
export function truncate(text: string, cells: number, ellipsis = "…"): string {
  if (cells <= 0) return "";
  if (width(text) <= cells) return text;
  const room = cells - width(ellipsis);
  if (room <= 0) return ellipsis.slice(0, cells);
  let out = "";
  let used = 0;
  for (const char of text) {
    const size = pointWidth(char.codePointAt(0) ?? 0);
    if (used + size > room) break;
    out += char;
    used += size;
  }
  return out + ellipsis;
}

/** Where a cell's text sits in its column. Numbers go to the end, names to the start. */
export type Align = "start" | "end";

/** Pads a string to `cells` cells, truncating it first when it is longer. */
export function pad(text: string, cells: number, align: Align = "start"): string {
  const cut = truncate(text, cells);
  const room = cells - width(cut);
  if (room <= 0) return cut;
  return align === "end" ? " ".repeat(room) + cut : cut + " ".repeat(room);
}

/** One column of a grid: how wide it is, where its text sits and what it is called. */
export interface Column {
  /** The header's word. */
  title: string;
  /** Its width in cells. */
  width: number;
  /** Where a cell's text sits; numbers go to the end. */
  align?: Align;
}

/** Lays out one row of cells against a column table, padded and joined by a gap of two cells. */
export function rowText(cells: readonly string[], columns: readonly Column[], gap = 2): string {
  return columns
    .map((column, index) => pad(cells[index] ?? "", column.width, column.align))
    .join(" ".repeat(gap))
    .trimEnd();
}

/** The width a row of columns takes with its gaps. */
export function tableWidth(columns: readonly Column[], gap = 2): number {
  return columns.reduce((total, column) => total + column.width, 0) + gap * Math.max(0, columns.length - 1);
}

/** The header's line, with its titles padded to their columns. */
export function headerText(columns: readonly Column[], gap = 2): string {
  return rowText(columns.map((column) => column.title), columns, gap);
}
