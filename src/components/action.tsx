import type { JSX } from "nsh";
import { split, Text, View } from "nsh";
import { Button, type ButtonProps } from "nsh/base";

import { ink, type Tone } from "../theme";
import { ROW, type } from "../lib/sizes";

/** Action variant. */
export type ActionVariant = "default" | "primary" | "danger" | "quiet";

/** Action props: base button props plus variant, glyph and tone. */
export type ActionProps = Omit<ButtonProps, "children"> & {
  /** Visual variant. @default "default" */
  variant?: ActionVariant;
  /** Glyph before the label. */
  glyph?: string;
  /** Label, drawn in brackets. */
  children?: string;
  /** Accepted but not currently used for styling. */
  tone?: Tone;
};

/** Ink class per variant. */
const face: Record<ActionVariant, string> = {
  default: "text-foreground",
  primary: "text-brand font-bold",
  danger: "text-destructive",
  quiet: "text-muted-foreground",
};

/** Wraps `nsh/base` `Button` with a bracketed label. */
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

/** Wrapping row of actions. */
export function ActionRow(props: { children?: JSX.Element; gap?: number }) {
  return (
    <View style={{ flexDirection: "row", flexWrap: "wrap", alignItems: "center", columnGap: props.gap ?? 12 }}>
      {props.children}
    </View>
  );
}

export { ink };
