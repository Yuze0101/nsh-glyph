import { signal } from "nsh";

/**
 * Character-set fidelity. `unicode` uses box drawing and geometric marks;
 * `ascii` uses ASCII glyphs; `mono` also reports `isColoured() === false`.
 */
export type Fidelity = "unicode" | "ascii" | "mono";

/** Glyphs for the active fidelity. */
export interface Marks {
  readonly check: string;
  readonly cross: string;
  readonly dot: string;
  readonly ring: string;
  readonly caret: string;
  readonly caretDown: string;
  readonly arrow: string;
  readonly ellipsis: string;
  readonly bullet: string;
  /** Bar glyphs. */
  readonly bars: readonly string[];
  /** Sparkline glyphs, lowest to highest. */
  readonly spark: readonly string[];
}

const unicodeMarks: Marks = {
  check: "✓",
  cross: "✕",
  dot: "●",
  ring: "○",
  caret: "▸",
  caretDown: "▾",
  arrow: "›",
  ellipsis: "…",
  bullet: "•",
  bars: ["░", "▒", "▓", "█"],
  spark: ["▁", "▂", "▃", "▄", "▅", "▆", "▇", "█"],
};

const asciiMarks: Marks = {
  check: "x",
  cross: "X",
  dot: "*",
  ring: "o",
  caret: ">",
  caretDown: "v",
  arrow: ">",
  ellipsis: "...",
  bullet: "*",
  bars: [".", ":", "+", "#"],
  spark: [".", ":", ";", "+", "*", "#", "%", "@"],
};

/** Active fidelity signal. */
export const fidelity = signal<Fidelity>("unicode");

/** Sets the active fidelity. */
export function setFidelity(next: Fidelity): void {
  fidelity.set(next);
}

/** Marks for the active fidelity. */
export function marks(): Marks {
  return fidelity() === "unicode" ? unicodeMarks : asciiMarks;
}

/** False only in `mono`; not currently read by components. */
export function isColoured(): boolean {
  return fidelity() !== "mono";
}

/** Box-drawing stroke set. */
export interface Strokes {
  readonly topLeft: string;
  readonly topRight: string;
  readonly bottomLeft: string;
  readonly bottomRight: string;
  readonly horizontal: string;
  readonly vertical: string;
}

/** Unicode box-drawing strokes. */
export const STROKES_UNICODE: Strokes = {
  topLeft: "╭",
  topRight: "╮",
  bottomLeft: "╰",
  bottomRight: "╯",
  horizontal: "─",
  vertical: "│",
};

/** ASCII stroke set. */
export const STROKES_ASCII: Strokes = {
  topLeft: "+",
  topRight: "+",
  bottomLeft: "+",
  bottomRight: "+",
  horizontal: "-",
  vertical: "|",
};

/** Strokes for the active fidelity (`mono` uses ASCII). */
export function strokes(): Strokes {
  return fidelity() === "unicode" ? STROKES_UNICODE : STROKES_ASCII;
}

/** Repeats `glyph` `count` times. */
export function repeat(glyph: string, count: number): string {
  return Array.from({ length: count }, () => glyph).join("");
}
