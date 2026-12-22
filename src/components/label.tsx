import type { JSX } from "nsh";
import { Text, View } from "nsh";

import { ink, type Tone } from "../theme";
import { ROW, type } from "../lib/sizes";

/** A key label's props. */
export interface LabelProps {
  /** The text. */
  children?: JSX.Element;
  /** The ink: `muted` by default, `faint` for a secondary note, `brand` for the
   * one line that matters. */
  tone?: Tone;
  /** The step of the type scale: `micro`, `small`, `body` (the default), `title`,
   * `display`. */
  size?: "micro" | "small" | "body" | "title" | "display";
  /** Draw the line in the heavy weight, for a heading over a group. */
  bold?: boolean;
}

/** The type step of each name. */
const SIZE = { micro: type.micro, small: type.small, body: type.body, title: type.title, display: type.display } as const;

/**
 * One line of interface text, monospace, on the row grid. Labels are the only
 * way text reaches the screen: a component that shows words draws them
 * through `Label`, so every line shares one typeface, one row height and one
 * set of inks.
 */
export function Label(props: LabelProps) {
  return (
    <Text
      class={`font-mono ${ink[props.tone ?? "default"]} ${props.bold ? "font-bold" : ""}`}
      style={{ fontSize: SIZE[props.size ?? "body"], lineHeight: ROW }}
    >
      {props.children}
    </Text>
  );
}

/** A line of text that fills its row and truncates with an ellipsis. */
export function LabelFill(props: LabelProps) {
  return (
    <View style={{ flexGrow: 1, flexShrink: 1, minWidth: 0, flexDirection: "row" }}>
      <Text
        class={`font-mono ${ink[props.tone ?? "default"]} ${props.bold ? "font-bold" : ""}`}
        style={{
          fontSize: SIZE[props.size ?? "body"],
          lineHeight: ROW,
          flexGrow: 1,
          flexShrink: 1,
          minWidth: 0,
          numberOfLines: 1,
          textOverflow: "ellipsis",
        }}
      >
        {props.children}
      </Text>
    </View>
  );
}
