import type { JSX } from "nsh";
import { platform, split, Text, View } from "nsh";
import { Checkbox as BaseCheckbox, type CheckboxProps as BaseCheckboxProps } from "nsh/base";

import { ink, marks } from "../theme";
import { ROW, type } from "../lib/sizes";

/** Check props: base checkbox props plus custom marks. */
export type CheckProps = Omit<BaseCheckboxProps, "children" | "indicator"> & {
  /** Label text. */
  children?: string;
  /** Checked mark (default `marks().check`). */
  on?: string;
  /** Unchecked mark (default space). */
  off?: string;
  /** Indeterminate mark (default `-`). */
  mixed?: string;
};

/**
 * Wraps `nsh/base` `Checkbox`. Outside terminals it draws `[mark]`; on
 * terminals the base checkbox draws its own mark.
 */
export function Check(props: CheckProps) {
  const [, rest] = split(props, ["children", "on", "off", "mixed", "class", "checked", "indeterminate", "onChange"]);
  const mark = () => {
    const current = marks();
    if (props.indeterminate) return props.mixed ?? "-";
    return props.checked ? (props.on ?? current.check) : (props.off ?? " ");
  };
  return (
    <BaseCheckbox
      {...rest}
      checked={props.checked}
      indeterminate={props.indeterminate}
      onChange={props.onChange}
      class={`flex-row items-center ${props.class ?? ""}`}
      style={{ paddingHorizontal: 0, paddingVertical: 0, minHeight: ROW }}
    >
      <View style={{ flexDirection: "row", alignItems: "center" }}>
        <If when={!isTerminal}>
          <Text class="font-mono text-muted-foreground" style={{ fontSize: type.small, lineHeight: ROW }}>
            {"["}
          </Text>
          <Text
            class={`font-mono ${props.checked || props.indeterminate ? "text-brand font-bold" : "text-muted-foreground"}`}
            style={{ fontSize: type.small, lineHeight: ROW }}
          >
            {mark()}
          </Text>
          <Text class="font-mono text-muted-foreground" style={{ fontSize: type.small, lineHeight: ROW }}>
            {"] "}
          </Text>
        </If>
        <Text class={`font-mono ${ink.default}`} style={{ fontSize: type.small, lineHeight: ROW }}>
          {props.children ?? ""}
        </Text>
      </View>
    </BaseCheckbox>
  );
}

/** True on terminal idiom; evaluated at module load. */
const isTerminal = platform.idiom === "terminal";

/** Mark helper for custom rows. */
export function checkMark(on: boolean, mixed: boolean, unicode: boolean): string {
  if (mixed) return "-";
  if (on) return unicode ? marks().check : "x";
  return " ";
}

/** Column of checks with an optional title. */
export function CheckList(props: { title?: string; children?: JSX.Element }) {
  return (
    <View style={{ gap: 0 }}>
      <If when={props.title}>
        <Text class="font-mono text-faint" style={{ fontSize: type.micro, lineHeight: ROW }}>
          {props.title ?? ""}
        </Text>
      </If>
      {props.children}
    </View>
  );
}
