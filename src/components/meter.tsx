import type { JSX } from "nsh";
import { Text, View } from "nsh";

import { edge, fill, ink, type Tone } from "../theme";
import { ROW, type } from "../lib/sizes";

/** Meter props. */
export interface MeterProps {
  /** Fraction from 0 to 1. */
  value: number;
  /** Track width in cells. @default 20 */
  total?: number;
  /** Filled-cell ink. @default "brand" */
  tone?: Tone;
  /** Label before the track. */
  label?: string;
  /** Reading after the track. */
  reading?: string;
  /** `"rule"` uses `━`/`─` (default); `"blocks"` uses `█`/`░`. */
  style?: "rule" | "blocks";
}

/** Fixed meter glyphs. */
const HEAVY = "━";
const LIGHT = "─";
const SOLID = "█";
const EMPTY = "░";

/** Labelled reading bar; glyphs do not change with fidelity. */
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
