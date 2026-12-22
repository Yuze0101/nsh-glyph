/**
 * The library's sizes and spacing, in points. Every component reads these so
 * one change moves the whole interface: the terminal lays them out on its
 * character grid (one row is 16 points, one column 8), the desktops and the
 * web on whole points.
 */

/** The type scale. Monospace everywhere; the interface is one typeface. */
export const type = {
  /** A hint, a table's cell note, the smallest readable line. */
  micro: 10,
  /** A label, a table cell, a menu row. */
  small: 11,
  /** Body text: the line most components are made of. */
  body: 12,
  /** A panel's title. */
  title: 13,
  /** A heading over a page. */
  display: 16,
} as const;

/** Line heights, in points, one per type step. A terminal draws one row per line. */
export const line = {
  micro: 14,
  small: 16,
  body: 18,
  title: 20,
  display: 24,
} as const;

/** Spacing in character columns. One column is 8 points, one terminal cell. */
export const gap = {
  none: 0,
  hair: 2,
  tight: 4,
  snug: 6,
  base: 8,
  roomy: 12,
  wide: 16,
  page: 24,
} as const;

/** The height of one line of interface, in points: a terminal row. */
export const ROW = 16;

/** The width of one character column, in points: a terminal column. */
export const COLUMN = 8;

/** The height of a framed partition's edge: one row top and bottom plus its content. */
export const EDGE = 1;

/** How many characters wide the interface assumes the smallest readable label is. */
export const MIN_LABEL = 3;

/**
 * A number formatted as the grid wants it: aligned, fixed decimals, no
 * thousands separators the columns would have to count.
 */
export function fixed(value: number, decimals = 1): string {
  return value.toFixed(decimals);
}

/** A share as the block meters draw it: a fraction of the room, in whole cells. */
export function cells(fraction: number, total: number): number {
  if (!Number.isFinite(fraction) || total <= 0) return 0;
  return Math.max(0, Math.min(total, Math.round(fraction * total)));
}
