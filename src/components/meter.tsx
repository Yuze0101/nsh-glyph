import type { JSX } from "nsh";
import { Text, View } from "nsh";

import { edge, fill, ink, type Tone } from "../theme";
import { ROW, type } from "../lib/sizes";

/** A meter's props. */
export interface MeterProps {
  /** How full it is, from 0 to 1. */
  value: number;
  /** How many cells the track takes: the meter's full width. */
  total?: number;
  /** The ink of the filled cells. */
  tone?: Tone;
  /** The line it belongs to, before the track (`cpu`). */
  label?: string;
  /** The reading after the track (`62%`); the caller formats it, so a meter
   * never guesses what its unit is. */
  reading?: string;
  /** Draw the filled part as a bar of block elements (`████░░`) instead of a
   * heavy rule (`━━━━──`). A terminal's progress is usually the rule. */
  style?: "rule" | "blocks";
}

/** The heavy and light strokes a rule meter is drawn with, and the block pair. */
const HEAVY = "━";
const LIGHT = "─";
const SOLID = "█";
const EMPTY = "░";

/**
 * A meter: a labelled reading bar, the shape an operator interface repeats
 * (a CPU share, a queue depth, a download). The filled share is drawn in the
 * tone's colour, and in a heavier glyph than the rest, so the value reads
 * without colour; in a monochrome terminal the glyph carries it alone.
 */
export function Meter(props: MeterProps) {
  const total = () => props.total ?? 20;
  const filled = () => {
    if (!Number.isFinite(props.value) || total() <= 0) return 0;
    return Math.max(0, Math.min(total(), Math.round(props.value * total())));
  };
  const rule = () => props.style !== "blocks";
  return (
    <View style={{ flexDirection: "row", alignItems: "center" }}>
      <If when={props.label}>
        <Text class="font-mono text-muted-foreground" style={{ fontSize: type.small, lineHeight: ROW }}>
          {`${props.label ?? ""} `}
        </Text>
      </If>
      <Text class={`font-mono ${ink[props.tone ?? "brand"]}`} style={{ fontSize: type.body, lineHeight: ROW }}>
        {(rule() ? HEAVY : SOLID).repeat(filled())}
      </Text>
      <Text class="font-mono text-faint" style={{ fontSize: type.body, lineHeight: ROW }}>
        {(rule() ? LIGHT : EMPTY).repeat(total() - filled())}
      </Text>
      <If when={props.reading}>
        <Text class="font-mono text-foreground" style={{ fontSize: type.small, lineHeight: ROW }}>
          {` ${props.reading ?? ""}`}
        </Text>
      </If>
    </View>
  );
}

export { edge, fill };
