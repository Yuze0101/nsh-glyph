import type { JSX } from "nsh";
import { Text, View } from "nsh";

import { ink, marks, type Tone } from "../theme";
import { ROW, type } from "../lib/sizes";

/** A status word's props. */
export interface StatusProps {
  /** The state's name: `online`, `degraded`, `offline`. */
  children?: JSX.Element;
  /** What the state means: the colour of its mark and, with `strong`, of the word. */
  tone?: Tone;
  /** The mark before the word. `dot` (the default) is filled, `ring` hollow;
   * `none` leaves it out, for a column that already carries one. */
  mark?: "dot" | "ring" | "none";
  /** The word takes the tone's ink too, not the foreground's. */
  strong?: boolean;
}

/**
 * A state as an operator reads it: one mark and one word, `● online`. The mark
 * is a glyph of the active fidelity, so a monochrome terminal or a font
 * without the geometric block still shows a readable sign; colour is a second
 * reading and never the only one.
 */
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
