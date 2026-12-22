import type { JSX } from "nsh";
import { split, Text, View } from "nsh";
import { Tab, Tabs as BaseTabs, type TabsProps as BaseTabsProps } from "nsh/base";

import { ink, marks, type Tone } from "../theme";
import { ROW, type } from "../lib/sizes";

/** One tab of a strip. */
export interface TabItem {
  /** What identifies the tab in `value`. */
  value: string;
  /** The title it shows. */
  title: string;
  /** A count or state after the title, in the faint ink. */
  meta?: string;
  /** The tab's own ink while it is not selected. */
  tone?: Tone;
}

/** A tab strip's props: the base tabs, plus the items it draws. */
export type TabStripProps = Omit<BaseTabsProps, "children"> & {
  /** The tabs, in order. */
  items: readonly TabItem[];
  /** The selected tab's `value`. */
  value: string;
  /** A tab was chosen. */
  onValueChange?: (value: string) => void;
  /** The gap between two tabs, in points (16 by default). */
  gap?: number;
};

/**
 * A strip of tabs drawn as a terminal names its views: bracketed titles on one
 * row, the current one carrying a caret and the brand ink. Behavior (arrow
 * keys, Home and End, the tab roles) stays in `nsh/base`'s `Tabs` and `Tab`,
 * so the strip is reachable from the keyboard exactly as a native tab list is;
 * this adds the characters.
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

/** The content of the chosen tab: drawn only while it is the value. */
export function TabPanel(props: { value: string; of: string; children?: JSX.Element }) {
  return <If when={props.value === props.of}>{props.children}</If>;
}
