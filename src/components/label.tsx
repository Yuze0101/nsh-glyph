import type { JSX } from "nsh";
import { Text, View } from "nsh";

import { ink, type Tone } from "../theme";
import { ROW, type } from "../lib/sizes";

/** Label props. */
export interface LabelProps {
  /** Text content. */
  children?: JSX.Element;
  /** Text ink. */
  tone?: Tone;
  /** Type step. @default "body" */
  size?: "micro" | "small" | "body" | "title" | "display";
  /** Bold weight. */
  bold?: boolean;
}

/** Font size per type step. */
const SIZE = { micro: type.micro, small: type.small, body: type.body, title: type.title, display: type.display } as const;

/** Monospace text at a type step and ink. */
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

/** Growing single-line label truncated with an ellipsis. */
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
