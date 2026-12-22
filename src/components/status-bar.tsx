import type { JSX } from "nsh";
import { Text, View } from "nsh";

import { ink, repeat, strokes, type Tone } from "../theme";
import { ROW, type } from "../lib/sizes";

/** One cell of a status bar: a word, its reading, and what it means. */
export interface StatusItem {
  /** What the cell is about (`cpu`, `mem`, `nodes`). */
  label: string;
  /** The reading itself (`62%`, `3 / 6`, `idle`). */
  value: string;
  /** The reading's ink; a value out of range takes `warning` or `danger`. */
  tone?: Tone;
}

/** A status bar's props. */
export interface StatusBarProps {
  /** The cells, left to right; they share the row and the last one meets the end. */
  items: readonly StatusItem[];
  /** A segment at the leading edge, in the brand's ink: the app's name, a mode. */
  mode?: string;
  /** A segment at the trailing edge, over the items: a clock, a session. */
  trailing?: string;
  /** The bar's edge: a rule above it by default. */
  rule?: boolean;
}

/**
 * The bottom row of an operator interface: the mode at one end, the readings
 * in the middle, the clock at the other, on one line that never wraps. The
 * cells are text, so the bar keeps its shape in a narrow window and in a
 * terminal alike; a reading that matters carries a tone, and the words carry
 * it when colour does not.
 */
export function StatusBar(props: StatusBarProps) {
  const current = () => strokes();
  return (
    <View style={{ flexDirection: "column" }}>
      <If when={props.rule ?? true}>
        <View style={{ flexDirection: "row" }}>
          <Text
            class="font-mono text-line"
            style={{
              fontSize: type.body,
              lineHeight: ROW,
              flexGrow: 1,
              flexShrink: 1,
              minWidth: 0,
              numberOfLines: 1,
              textOverflow: "clip",
            }}
          >
            {repeat(current().horizontal, 320)}
          </Text>
        </View>
      </If>
      <View style={{ flexDirection: "row", alignItems: "center" }}>
        <If when={props.mode}>
          <Text class="font-mono text-brand font-bold" style={{ fontSize: type.small, lineHeight: ROW }}>
            {` ${props.mode ?? ""} `}
          </Text>
          <Text class="font-mono text-line" style={{ fontSize: type.small, lineHeight: ROW }}>
            {current().vertical}
          </Text>
        </If>
        <View style={{ flexDirection: "row", alignItems: "center", flexGrow: 1, flexShrink: 1, minWidth: 0, columnGap: 12 }}>
          <Each of={props.items} key={(item) => item.label}>
            {(item) => (
              <View style={{ flexDirection: "row", alignItems: "center" }}>
                <Text class="font-mono text-faint" style={{ fontSize: type.micro, lineHeight: ROW }}>
                  {`${item().label} `}
                </Text>
                <Text
                  class={`font-mono ${ink[item().tone ?? "default"]}`}
                  style={{ fontSize: type.small, lineHeight: ROW }}
                >
                  {item().value}
                </Text>
              </View>
            )}
          </Each>
        </View>
        <If when={props.trailing}>
          <Text class="font-mono text-muted-foreground" style={{ fontSize: type.micro, lineHeight: ROW }}>
            {`${props.trailing ?? ""} `}
          </Text>
        </If>
      </View>
    </View>
  );
}

/** The keys a page accepts, on the status bar's own row above it. */
export function StatusKeys(props: { children?: JSX.Element }) {
  return <View style={{ flexDirection: "row", flexWrap: "wrap", columnGap: 12 }}>{props.children}</View>;
}
