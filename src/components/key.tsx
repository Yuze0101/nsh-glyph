import type { JSX } from "nsh";
import { Text, View } from "nsh";

import { ink, marks, type Tone } from "../theme";
import { ROW, type } from "../lib/sizes";

/** A key's props. */
export interface KeyProps {
  /** What the key says: `K`, `Esc`, `F10`, `↑`. */
  children?: JSX.Element;
  /** The key is the one the line is about, or is held down. */
  pressed?: boolean;
  /** The action the key runs, after the keycap (`q` `quit`). */
  action?: string;
  /** The ink of the keycap; the action is always muted. */
  tone?: Tone;
}

/** The ink of a keycap in brackets. */
function capInk(props: KeyProps): string {
  return props.pressed ? "text-brand font-bold" : ink[props.tone ?? "default"];
}

/**
 * A keycap: the name of a key in brackets, as a terminal's hint line writes
 * it, `[Esc]`. The brackets belong to the fidelity, so a font without the box
 * drawing block still draws a readable key. The action after the key is muted
 * so the eye finds the keys first.
 */
export function Key(props: KeyProps) {
  return (
    <View style={{ flexDirection: "row", alignItems: "center" }}>
      <Text class={`font-mono ${capInk(props)}`} style={{ fontSize: type.small, lineHeight: ROW }}>
        {`[${props.children}]`}
      </Text>
      <If when={props.action}>
        <Text class="font-mono text-muted-foreground" style={{ fontSize: type.small, lineHeight: ROW }}>
          {` ${props.action ?? ""}`}
        </Text>
      </If>
    </View>
  );
}

/**
 * A run of keycaps, the footer of an operator interface: the keys that matter,
 * each with its action, wrapped on the grid when the window narrows. The
 * caller gives one `Key` per entry so each keeps its shape when a translation
 * lengthens the words beside it.
 */
export function KeyHints(props: { children?: JSX.Element; gap?: number }) {
  return (
    <View style={{ flexDirection: "row", flexWrap: "wrap", columnGap: props.gap ?? 12, rowGap: 0 }}>
      {props.children}
    </View>
  );
}

/** A caret before a line that is one step out, as a menu marks its chosen row. */
export function Caret(props: { shown?: boolean; tone?: Tone }) {
  return (
    <Text class={`font-mono ${ink[props.tone ?? "brand"]}`} style={{ fontSize: type.small, lineHeight: ROW }}>
      {props.shown === false ? "  " : `${marks().caret} `}
    </Text>
  );
}
