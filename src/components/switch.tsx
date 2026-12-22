import type { JSX } from "nsh";
import { platform, split, Text, View } from "nsh";
import { Switch as BaseSwitch, type SwitchProps as BaseSwitchProps } from "nsh/base";

import { ink } from "../theme";
import { ROW, type } from "../lib/sizes";

/** A switch's props: the base switch's, plus the label and the words of its two states. */
export type ToggleProps = Omit<BaseSwitchProps, "children"> & {
  /** The label after the switch. */
  children?: string;
  /** The word a terminal shows while it is on (`on` by default). */
  onLabel?: string;
  /** The word a terminal shows while it is off (`off` by default). */
  offLabel?: string;
};

/**
 * A switch: `[on ] notify` in a terminal, a bracketed pair of words on the
 * desktops and the web, where `nsh/base` lets the app draw the track. The
 * behaviour (presses, keyboard, the switch role and its value) stays in
 * `nsh/base`; this only says the words.
 */
export function Switch(props: ToggleProps) {
  const [, rest] = split(props, ["children", "onLabel", "offLabel", "class", "checked", "onChange", "trackClass", "thumbClass"]);
  return (
    <BaseSwitch
      {...rest}
      checked={props.checked}
      onChange={props.onChange}
      class={`flex-row items-center ${props.class ?? ""}`}
      style={{ paddingHorizontal: 0, paddingVertical: 0, minHeight: ROW }}
      trackClass={isTerminal ? "" : "w-8 border border-border px-0 py-0"}
      thumbClass={isTerminal ? "" : "w-3 bg-brand checked:translate-x-3"}
    >
      <View style={{ flexDirection: "row", alignItems: "center" }}>
        <If when={!isTerminal}>
          <Text
            class={`font-mono ${props.checked ? "text-brand font-bold" : "text-muted-foreground"}`}
            style={{ fontSize: type.small, lineHeight: ROW }}
          >
            {`[${props.checked ? (props.onLabel ?? "on") : (props.offLabel ?? "off")}] `}
          </Text>
        </If>
        <Text class={`font-mono ${ink.default}`} style={{ fontSize: type.small, lineHeight: ROW }}>
          {props.children ?? ""}
        </Text>
      </View>
    </BaseSwitch>
  );
}

/** A terminal draws its own `[on ]` / `[off]` before the children. */
const isTerminal = platform.idiom === "terminal";

/** A row of switches in a settings block. */
export function SwitchRow(props: { children?: JSX.Element }) {
  return <View style={{ flexDirection: "column", gap: 0 }}>{props.children}</View>;
}
