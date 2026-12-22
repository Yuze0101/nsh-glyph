/**
 * Tone and frame-ink class maps used by components, plus glyph/fidelity
 * re-exports.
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

/** Semantic tone of a component's text or mark. */
export type Tone =
  | "default"
  | "muted"
  | "faint"
  | "brand"
  | "success"
  | "warning"
  | "info"
  | "danger";

/** Text class for each tone. */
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

/** Background class for each tone. */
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

/** Border class for each tone. */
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

/** Ink of a frame's strokes: `quiet` (default), `strong`, or `accent`. */
export type FrameInk = "quiet" | "strong" | "accent";

/** Text class for each frame ink. */
export const frameInk: Record<FrameInk, string> = {
  quiet: "text-line",
  strong: "text-border",
  accent: "text-brand",
};

/** Background classes for page and surface roles. */
export const surface = {
  page: "bg-background",
  panel: "bg-background",
  raised: "bg-surface",
  inset: "bg-inset",
  card: "bg-card",
} as const;

/** Monospace font class. */
export const MONO = "font-mono";
