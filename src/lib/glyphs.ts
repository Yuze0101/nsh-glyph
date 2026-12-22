import { signal } from "nsh";

/**
 * How much of the character set the interface may use. `unicode` draws box
 * drawing, block elements and the geometric marks of a modern terminal font;
 * `ascii` replaces every one of them with seven bit ASCII; `mono` also drops
 * the accent colours, so the interface reads in one ink as a monochrome
 * terminal does.
 */
export type Fidelity = "unicode" | "ascii" | "mono";

/** A mark the components draw, in one fidelity. */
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
  /** The steps a bar meter fills with, lightest to solid. */
  readonly bars: readonly string[];
  /** The eight heights a sparkline draws. */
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

/** The active fidelity, read by every component at draw time. */
export const fidelity = signal<Fidelity>("unicode");

/** Chooses the character set the whole library draws with. */
export function setFidelity(next: Fidelity): void {
  fidelity.set(next);
}

/** The marks of the active fidelity: the same shapes, coarser strokes. */
export function marks(): Marks {
  return fidelity() === "unicode" ? unicodeMarks : asciiMarks;
}

/** Whether the active fidelity may use the accent colours. */
export function isColoured(): boolean {
  return fidelity() !== "mono";
}

/** The box drawing strokes of the active fidelity. */
export interface Strokes {
  readonly topLeft: string;
  readonly topRight: string;
  readonly bottomLeft: string;
  readonly bottomRight: string;
  readonly horizontal: string;
  readonly vertical: string;
}

/** A font with the box drawing block. */
export const STROKES_UNICODE: Strokes = {
  topLeft: "╭",
  topRight: "╮",
  bottomLeft: "╰",
  bottomRight: "╯",
  horizontal: "─",
  vertical: "│",
};

/** The same box in seven bit ASCII. */
export const STROKES_ASCII: Strokes = {
  topLeft: "+",
  topRight: "+",
  bottomLeft: "+",
  bottomRight: "+",
  horizontal: "-",
  vertical: "|",
};

/** The strokes of the active fidelity. */
export function strokes(): Strokes {
  return fidelity() === "unicode" ? STROKES_UNICODE : STROKES_ASCII;
}

/** `count` copies of `glyph`, for a run of strokes the layout will clip. */
export function repeat(glyph: string, count: number): string {
  return Array.from({ length: count }, () => glyph).join("");
}
