import type { JSX } from "nsh";
import { Text, View } from "nsh";

import { ink, marks, type Tone } from "../theme";
import { ROW, type } from "../lib/sizes";

/** Spark props. */
export interface SparkProps {
  /** Readings, scaled to floor..ceiling. */
  values: readonly number[];
  /** Trace ink. @default "brand" */
  tone?: Tone;
  /** Label before the trace. */
  label?: string;
  /** Reading after the trace. */
  reading?: string;
  /** Scale floor. @default min(values) */
  floor?: number;
  /** Scale ceiling. @default max(values) */
  ceiling?: number;
}

/** Sparkline using `marks().spark`. */
export function Spark(props: SparkProps) {
  const heights = () => marks().spark;
  const floor = () => props.floor ?? Math.min(...props.values);
  const ceiling = () => props.ceiling ?? Math.max(...props.values);
  const step = () => {
    const span = ceiling() - floor();
    return span > 0 ? span : 1;
  };
  const bar = (value: number) => {
    const scaled = Math.max(0, Math.min(1, (value - floor()) / step()));
    const steps = heights();
    return steps[Math.min(steps.length - 1, Math.round(scaled * (steps.length - 1)))];
  };
  return (
    <View style={{ flexDirection: "row", alignItems: "center" }}>
      <If when={props.label}>
        <Text class="font-mono text-muted-foreground" style={{ fontSize: type.small, lineHeight: ROW }}>
          {`${props.label ?? ""} `}
        </Text>
      </If>
      <Text class={`font-mono ${ink[props.tone ?? "brand"]}`} style={{ fontSize: type.body, lineHeight: ROW }}>
        {props.values.map((value) => bar(value)).join("")}
      </Text>
      <If when={props.reading}>
        <Text class="font-mono text-foreground" style={{ fontSize: type.small, lineHeight: ROW }}>
          {` ${props.reading ?? ""}`}
        </Text>
      </If>
    </View>
  );
}
