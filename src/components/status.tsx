import type { JSX } from "nsh";
import { Text, View } from "nsh";

import { ink, marks, type Tone } from "../theme";
import { ROW, type } from "../lib/sizes";

/** Status props. */
export interface StatusProps {
  /** Status text. */
  children?: JSX.Element;
  /** Mark and optional text ink. */
  tone?: Tone;
  /** Mark style. @default "dot" */
  mark?: "dot" | "ring" | "none";
  /** Use tone ink for the text as well. */
  strong?: boolean;
}

/** Mark plus status text using `marks().dot` or `marks().ring`. */
export function Status(props: StatusProps) {
  const kind = () => props.mark ?? "dot";
  const glyph = () => {
    const current = marks();
    if (kind() === "none") return "";
    return `${kind() === "ring" ? current.ring : current.dot} `;
  };
  return (
    <View style={{ flexDirection: "row", alignItems: "center" }}>
      <If when={kind() !== "none"}>
        <Text class={`font-mono ${ink[props.tone ?? "muted"]}`} style={{ fontSize: type.small, lineHeight: ROW }}>
          {glyph()}
        </Text>
      </If>
      <Text
        class={`font-mono ${props.strong ? ink[props.tone ?? "default"] : "text-foreground"}`}
        style={{ fontSize: type.small, lineHeight: ROW }}
      >
        {props.children}
      </Text>
    </View>
  );
}
