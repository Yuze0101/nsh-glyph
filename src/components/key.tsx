import type { JSX } from "nsh";
import { Text, View } from "nsh";

import { ink, marks, type Tone } from "../theme";
import { ROW, type } from "../lib/sizes";

/** Key props. */
export interface KeyProps {
  /** Key label. */
  children?: JSX.Element;
  /** Highlight the keycap. */
  pressed?: boolean;
  /** Action text after the keycap. */
  action?: string;
  /** Keycap ink. */
  tone?: Tone;
}

/** Keycap ink class. */
function capInk(props: KeyProps): string {
  return props.pressed ? "text-brand font-bold" : ink[props.tone ?? "default"];
}

/** Bracketed keycap with optional action text. Brackets are fixed ASCII. */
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

/** Wrapping row of keycaps. */
export function KeyHints(props: { children?: JSX.Element; gap?: number }) {
  return (
    <View style={{ flexDirection: "row", flexWrap: "wrap", columnGap: props.gap ?? 12, rowGap: 0 }}>
      {props.children}
    </View>
  );
}

/** Caret glyph using `marks().caret`, or spaces when hidden. */
export function Caret(props: { shown?: boolean; tone?: Tone }) {
  return (
    <Text class={`font-mono ${ink[props.tone ?? "brand"]}`} style={{ fontSize: type.small, lineHeight: ROW }}>
      {props.shown === false ? "  " : `${marks().caret} `}
    </Text>
  );
}
