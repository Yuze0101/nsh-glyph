import type { JSX } from "nsh";
import { Text, View } from "nsh";

import { ink, marks, type Tone } from "../theme";
import { ROW, type } from "../lib/sizes";

/** A sparkline's props. */
export interface SparkProps {
  /** The readings, oldest first; they are scaled to the tallest and the lowest. */
  values: readonly number[];
  /** The ink of the line. */
  tone?: Tone;
  /** The line it belongs to, before the trace (`rps`). */
  label?: string;
  /** The reading at the end, after the trace. */
  reading?: string;
  /** The value the trace's floor is drawn at; the lowest reading by default. */
  floor?: number;
  /** The value the trace's ceiling is drawn at; the tallest reading by default. */
  ceiling?: number;
}

/**
 * A sparkline: a small trace of readings, one cell per sample, drawn with the
 * eight block heights of the active fidelity. It is the smallest chart that
 * still shows a shape, which is what an operator interface needs beside a
 * number.
 */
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
