import type { JSX } from "nsh";
import { split, Text, View } from "nsh";
import { Tab, Tabs as BaseTabs, type TabsProps as BaseTabsProps } from "nsh/base";

import { ink, marks, type Tone } from "../theme";
import { ROW, type } from "../lib/sizes";

/** Tab item. */
export interface TabItem {
  /** Tab value. */
  value: string;
  /** Tab title. */
  title: string;
  /** Optional meta text. */
  meta?: string;
  /** Unselected title ink. @default "muted" */
  tone?: Tone;
}

/** Tab strip props. */
export type TabStripProps = Omit<BaseTabsProps, "children"> & {
  /** Tabs in order. */
  items: readonly TabItem[];
  /** Selected tab value. */
  value: string;
  /** Selection callback. */
  onValueChange?: (value: string) => void;
  /** Column gap in points. @default 16 */
  gap?: number;
};

/**
 * Wraps `nsh/base` `Tabs` and `Tab`. Selected tab shows `marks().caret` and a
 * bold `[title]`; unselected shows `[title]` in its tone.
 */
export function Tabs(props: TabStripProps) {
  const [, rest] = split(props, [
    "items",
    "value",
    "onValueChange",
    "gap",
    "class",
    "classList",
    "style",
    "indicatorClass",
    "indicatorStyle",
    "orientation",
  ]);
  const space = () => props.gap ?? 16;
  return (
    <BaseTabs
      {...rest}
      orientation={props.orientation}
      class={`flex-row items-center ${props.class ?? ""}`}
      classList={props.classList ?? undefined}
      style={[{ columnGap: space() }, props.style ?? null]}
      indicatorClass=""
    >
      <Each of={props.items} key={(item) => item.value}>
        {(item) => (
          <Tab
            selected={props.value === item().value}
            accessibilityLabel={item().title}
            onPress={() => props.onValueChange?.(item().value)}
            style={{ paddingHorizontal: 0 }}
          >
            <View style={{ flexDirection: "row", alignItems: "center" }}>
              <Text
                class={`font-mono ${props.value === item().value ? "text-brand font-bold" : "text-faint"}`}
                style={{ fontSize: type.small, lineHeight: ROW }}
              >
                {props.value === item().value ? `${marks().caret} ` : "  "}
              </Text>
              <Text
                class={`font-mono ${props.value === item().value ? "text-foreground font-bold" : ink[item().tone ?? "muted"]}`}
                style={{ fontSize: type.small, lineHeight: ROW }}
              >
                {`[${item().title}]`}
              </Text>
              <If when={item().meta}>
                <Text class="font-mono text-faint" style={{ fontSize: type.small, lineHeight: ROW }}>
                  {` ${item().meta ?? ""}`}
                </Text>
              </If>
            </View>
          </Tab>
        )}
      </Each>
    </BaseTabs>
  );
}

/** Renders children while `value === of`. */
export function TabPanel(props: { value: string; of: string; children?: JSX.Element }) {
  return <If when={props.value === props.of}>{props.children}</If>;
}
