import { platform, split, Text, View } from "nsh";
import { Radio, RadioGroup, type RadioGroupProps, type RadioProps } from "nsh/base";

import { ink, marks } from "../theme";
import { ROW, type } from "../lib/sizes";

/** True on terminal idiom; evaluated at module load. */
const isTerminal = platform.idiom === "terminal";

/** Choice props: base radio props plus label. */
export type ChoiceProps = Omit<RadioProps, "children"> & {
  /** Label text. */
  children?: string;
};

/**
 * Wraps `nsh/base` `Radio`. Outside terminals it draws `(mark)`; on terminals
 * the base radio draws its own mark.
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

/** Wraps `nsh/base` `RadioGroup` with `gap: 0`. */
export function ChoiceGroup(props: Omit<RadioGroupProps, "children"> & { children?: ReturnType<typeof Choice> | unknown }) {
  return (
    <RadioGroup {...props} class={`${props.class ?? ""}`} style={[{ gap: 0 }, props.style ?? null]}>
      {props.children as never}
    </RadioGroup>
  );
}

/** Wrapping row of choices. */
export function ChoiceRow(props: { children?: unknown }) {
  return <View style={{ flexDirection: "row", flexWrap: "wrap", columnGap: 16 }}>{props.children as never}</View>;
}
