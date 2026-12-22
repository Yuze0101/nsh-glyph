/** Type sizes and line heights in points, spacing steps, grid constants, and numeric helpers. */

/** Font sizes in points. */
export const type = {
  /** Micro text (meta, hints, footers). */
  micro: 10,
  /** Small text (labels, cells, buttons). */
  small: 11,
  /** Body text. */
  body: 12,
  /** Title text. */
  title: 13,
  /** Display text. */
  display: 16,
} as const;

/** Line heights in points, one per type step. */
export const line = {
  micro: 14,
  small: 16,
  body: 18,
  title: 20,
  display: 24,
} as const;

/** Spacing steps in points. */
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

/** Row height in points. */
export const ROW = 16;

/** Character-column width in points. */
export const COLUMN = 8;

/** Frame edge height in rows (not re-exported from `index.ts`). */
export const EDGE = 1;

/** Minimum label width assumption (not re-exported from `index.ts`). */
export const MIN_LABEL = 3;

/** Formats a number with fixed decimals. */
export function fixed(value: number, decimals = 1): string {
  return value.toFixed(decimals);
}

/** Clamps `fraction * total` to whole cells in `0..total`. */
export function cells(fraction: number, total: number): number {
  if (!Number.isFinite(fraction) || total <= 0) return 0;
  return Math.max(0, Math.min(total, Math.round(fraction * total)));
}
