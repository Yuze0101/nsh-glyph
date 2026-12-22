/** Cell-width measurement, truncation, padding and column layout helpers. */

/** Code point ranges counted as two cells. */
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

/** Cells taken by one code point: 0, 1, or 2. */
function pointWidth(code: number): number {
  if (code === 0x200d || (code >= 0x0300 && code <= 0x036f) || (code >= 0xfe00 && code <= 0xfe0f)) return 0;
  for (const [from, to] of WIDE) if (code >= from && code <= to) return 2;
  return 1;
}

/** Total cell width of a string. */
export function width(text: string): number {
  let cells = 0;
  for (const char of text) cells += pointWidth(char.codePointAt(0) ?? 0);
  return cells;
}

/** Truncates a string to `cells`, appending `ellipsis` (default `…`). */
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

/** Column alignment. */
export type Align = "start" | "end";

/** Pads (and truncates if needed) a string to `cells`. */
export function pad(text: string, cells: number, align: Align = "start"): string {
  const cut = truncate(text, cells);
  const room = cells - width(cut);
  if (room <= 0) return cut;
  return align === "end" ? " ".repeat(room) + cut : cut + " ".repeat(room);
}

/** Grid column definition. */
export interface Column {
  /** Header text. */
  title: string;
  /** Width in cells. */
  width: number;
  /** Text alignment. */
  align?: Align;
}

/** Pads cells and joins them with `gap` spaces, trimming trailing spaces. */
export function rowText(cells: readonly string[], columns: readonly Column[], gap = 2): string {
  return columns
    .map((column, index) => pad(cells[index] ?? "", column.width, column.align))
    .join(" ".repeat(gap))
    .trimEnd();
}

/** Total width of columns plus gaps, in cells. */
export function tableWidth(columns: readonly Column[], gap = 2): number {
  return columns.reduce((total, column) => total + column.width, 0) + gap * Math.max(0, columns.length - 1);
}

/** Header row text for the columns. */
export function headerText(columns: readonly Column[], gap = 2): string {
  return rowText(columns.map((column) => column.title), columns, gap);
}
