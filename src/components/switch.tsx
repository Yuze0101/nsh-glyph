import type { JSX } from "nsh";
import { platform, split, Text, View } from "nsh";
import { Switch as BaseSwitch, type SwitchProps as BaseSwitchProps } from "nsh/base";

import { ink } from "../theme";
import { ROW, type } from "../lib/sizes";

/** Switch props: base switch props plus label and state words. */
export type ToggleProps = Omit<BaseSwitchProps, "children"> & {
  /** Label text. */
  children?: string;
  /** On-state word. @default "on" */
  onLabel?: string;
  /** Off-state word. @default "off" */
  offLabel?: string;
};

/**
 * Wraps `nsh/base` `Switch`. Outside terminals it draws `[on]`/`[off]` and a
 * track/thumb; on terminals the base switch draws its own indicator.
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

/** True on terminal idiom; evaluated at module load. */
const isTerminal = platform.idiom === "terminal";

/** Column of switches. */
export function SwitchRow(props: { children?: JSX.Element }) {
  return <View style={{ flexDirection: "column", gap: 0 }}>{props.children}</View>;
}
