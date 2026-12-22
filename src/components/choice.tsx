import { platform, split, Text, View } from "nsh";
import { Radio, RadioGroup, type RadioGroupProps, type RadioProps } from "nsh/base";

import { ink, marks } from "../theme";
import { ROW, type } from "../lib/sizes";

/**
 * A terminal's own radio is drawn by `nsh/base` as `[●] ` before the children,
 * so the library adds no mark there and only styles the label.
 */
const isTerminal = platform.idiom === "terminal";

/** A choice's props: the base radio's, plus the label. */
export type ChoiceProps = Omit<RadioProps, "children"> & {
  /** The label after the mark. */
  children?: string;
};

/**
 * One option of a set: a dot in brackets, `(●) fast  ( ) careful`, the shape a
 * terminal's settings row takes. Presses, keyboard and the radio role stay in
 * `nsh/base`'s `Radio`, whose group holds the value.
 */
export function Choice(props: ChoiceProps) {
  const [, rest] = split(props, ["children", "class", "checked", "onChange"]);
  return (
    <Radio
      {...rest}
      checked={props.checked}
      onChange={props.onChange}
      class={`flex-row items-center ${props.class ?? ""}`}
      style={{ paddingHorizontal: 0, paddingVertical: 0, minHeight: ROW }}
    >
      <View style={{ flexDirection: "row", alignItems: "center" }}>
        <If when={!isTerminal}>
          <Text class="font-mono text-muted-foreground" style={{ fontSize: type.small, lineHeight: ROW }}>
            {"("}
          </Text>
          <Text
            class={`font-mono ${props.checked ? "text-brand font-bold" : "text-muted-foreground"}`}
            style={{ fontSize: type.small, lineHeight: ROW }}
          >
            {props.checked ? marks().dot : " "}
          </Text>
          <Text class="font-mono text-muted-foreground" style={{ fontSize: type.small, lineHeight: ROW }}>
            {") "}
          </Text>
        </If>
        <Text class={`font-mono ${ink.default}`} style={{ fontSize: type.small, lineHeight: ROW }}>
          {props.children ?? ""}
        </Text>
      </View>
    </Radio>
  );
}

/** The set a choice belongs to: one value, arrow keys between the options. */
export function ChoiceGroup(props: Omit<RadioGroupProps, "children"> & { children?: ReturnType<typeof Choice> | unknown }) {
  return (
    <RadioGroup {...props} class={`${props.class ?? ""}`} style={[{ gap: 0 }, props.style ?? null]}>
      {props.children as never}
    </RadioGroup>
  );
}

/** A run of options side by side on one row. */
export function ChoiceRow(props: { children?: unknown }) {
  return <View style={{ flexDirection: "row", flexWrap: "wrap", columnGap: 16 }}>{props.children as never}</View>;
}
