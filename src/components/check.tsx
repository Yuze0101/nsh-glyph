import type { JSX } from "nsh";
import { platform, split, Text, View } from "nsh";
import { Checkbox as BaseCheckbox, type CheckboxProps as BaseCheckboxProps } from "nsh/base";

import { ink, marks } from "../theme";
import { ROW, type } from "../lib/sizes";

/** A check's props: the base checkbox, plus the label's ink. */
export type CheckProps = Omit<BaseCheckboxProps, "children" | "indicator"> & {
  /** The label after the box. */
  children?: string;
  /** The box's own marks: `x` when checked, `-` when mixed (the default). */
  on?: string;
  /** The box's mark when nothing is chosen (a blank by default). */
  off?: string;
  /** The mixed mark: a partial selection under a "select all". */
  mixed?: string;
};

/**
 * A checkbox drawn the way a terminal draws one: `[x] verbose`, with the mark
 * of the active fidelity inside the brackets. Presses, the keyboard, the
 * checked/mixed states and the screen reader's value stay in `nsh/base`.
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

/**
 * A terminal's own checkbox is drawn by `nsh/base` as `[x] ` before the
 * children, so the library adds no mark there and only styles the label.
 */
const isTerminal = platform.idiom === "terminal";

/** The marks a check draws with, so a caller can build its own row. */
export function checkMark(on: boolean, mixed: boolean, unicode: boolean): string {
  if (mixed) return "-";
  if (on) return unicode ? marks().check : "x";
  return " ";
}

/** A group of checks under one title, the shape a settings dialog draws. */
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
