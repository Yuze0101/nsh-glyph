/**
 * The library's theme: the roles every component draws from, and the fidelity
 * switch that decides how coarse the grid is.
 *
 * Colors never appear as literals in a component. Each one is a role of the
 * app's `theme.json` (`foreground`, `muted-foreground`, `faint`, `line`,
 * `border`, `inset`, `brand`, `success`, `warning`, `info`, `destructive`),
 * read through a class so a theme switch reaches every frame on the next frame.
 */

export {
  type Fidelity,
  type Marks,
  type Strokes,
  fidelity,
  isColoured,
  marks,
  repeat,
  setFidelity,
  strokes,
  STROKES_ASCII,
  STROKES_UNICODE,
} from "./lib/glyphs";

/** What a line of a component means: which ink it takes. */
export type Tone =
  | "default"
  | "muted"
  | "faint"
  | "brand"
  | "success"
  | "warning"
  | "info"
  | "danger";

/** The ink class of each tone. */
export const ink: Record<Tone, string> = {
  default: "text-foreground",
  muted: "text-muted-foreground",
  faint: "text-faint",
  brand: "text-brand",
  success: "text-success",
  warning: "text-warning",
  info: "text-info",
  danger: "text-destructive",
};

/** The fill class of each tone, for a chip or a bar that carries a state. */
export const fill: Record<Tone, string> = {
  default: "bg-foreground",
  muted: "bg-muted-foreground",
  faint: "bg-faint",
  brand: "bg-brand",
  success: "bg-success",
  warning: "bg-warning",
  info: "bg-info",
  danger: "bg-destructive",
};

/** The edge class of each tone, for a box that reports a state. */
export const edge: Record<Tone, string> = {
  default: "border-border",
  muted: "border-line",
  faint: "border-line",
  brand: "border-brand",
  success: "border-success",
  warning: "border-warning",
  info: "border-info",
  danger: "border-destructive",
};

/**
 * A frame's ink: the stroke color of the box a partition, a grid or a well is
 * made of. `quiet` is a hairline (a list's separators), `strong` the outer
 * silhouette, so nesting reads as one hierarchy.
 */
export type FrameInk = "quiet" | "strong" | "accent";

/** The stroke class of a frame's ink. */
export const frameInk: Record<FrameInk, string> = {
  quiet: "text-line",
  strong: "text-border",
  accent: "text-brand",
};

/** A surface's class, by role: the page, an inset well, a raised cell. */
export const surface = {
  page: "bg-background",
  panel: "bg-background",
  raised: "bg-surface",
  inset: "bg-inset",
  card: "bg-card",
} as const;

/** The one typeface: monospace everywhere, at every size. */
export const MONO = "font-mono";
