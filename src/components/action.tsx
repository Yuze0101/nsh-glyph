import type { JSX } from "nsh";
import { split, Text, View } from "nsh";
import { Button, type ButtonProps } from "nsh/base";

import { ink, type Tone } from "../theme";
import { ROW, type } from "../lib/sizes";

/**
 * The look of an action: a bracketed label, drawn the way a terminal draws a
 * menu entry, `[ SAVE ]`, with the brackets of the active fidelity.
 */
export type ActionVariant = "default" | "primary" | "danger" | "quiet";

/** An action's props: the base button's, plus its look's axes. */
export type ActionProps = Omit<ButtonProps, "children"> & {
  /** The ink of the action. `primary` is the one commitment of a decision
   * area, `danger` a destructive one, `quiet` a toolbar's own action.
   * @default "default"
   */
  variant?: ActionVariant;
  /** The glyph before the label (`>` for a prompt's own action). */
  glyph?: string;
  /** The label; it is drawn in brackets. */
  children?: string;
  /** The tone of the label when `variant` is not enough (a state's action). */
  tone?: Tone;
};

/** The ink class of each variant's label. */
const face: Record<ActionVariant, string> = {
  default: "text-foreground",
  primary: "text-brand font-bold",
  danger: "text-destructive",
  quiet: "text-muted-foreground",
};

/**
 * A `nsh/base` Button in the library's look: its label in brackets, the
 * brackets and the label dimmed while disabled, the action keeping its shape
 * while the keyboard focus is on it. Behavior, the keyboard, the disabled and
 * the busy states stay in `nsh/base`; this adds the characters and the ink.
 */
export function Action(props: ActionProps) {
  const [, rest] = split(props, [
    "class",
    "classList",
    "style",
    "activeStyle",
    "hoverStyle",
    "focusVisibleStyle",
    "disabledStyle",
    "selectedStyle",
    "variant",
    "glyph",
    "tone",
    "children",
    "onPress",
    "onPressDown",
    "onPressUp",
  ]);
  const current = () => face[props.variant ?? "default"];
  return (
    <Button
      {...rest}
      onPress={props.onPress}
      onPressDown={props.onPressDown}
      onPressUp={props.onPressUp}
      class={`flex-row items-center ${props.class ?? ""}`}
      classList={props.classList ?? undefined}
      style={[{ paddingHorizontal: 2, paddingVertical: 0, minHeight: ROW }, props.style ?? null]}
      hoverStyle={props.hoverStyle}
      activeStyle={props.activeStyle}
      focusVisibleStyle={props.focusVisibleStyle}
      disabledStyle={props.disabledStyle}
    >
      <Text class={`font-mono ${current()}`} style={{ fontSize: type.small, lineHeight: ROW }}>
        {"["}
      </Text>
      <If when={props.glyph}>
        <Text class={`font-mono ${current()}`} style={{ fontSize: type.small, lineHeight: ROW }}>
          {`${props.glyph ?? ""} `}
        </Text>
      </If>
      <Text class={`font-mono ${current()}`} style={{ fontSize: type.small, lineHeight: ROW }}>
        {` ${props.children ?? ""} `}
      </Text>
      <Text class={`font-mono ${current()}`} style={{ fontSize: type.small, lineHeight: ROW }}>
        {"]"}
      </Text>
    </Button>
  );
}

/** A run of actions on one row, with a gap between them. */
export function ActionRow(props: { children?: JSX.Element; gap?: number }) {
  return (
    <View style={{ flexDirection: "row", flexWrap: "wrap", alignItems: "center", columnGap: props.gap ?? 12 }}>
      {props.children}
    </View>
  );
}

export { ink };
