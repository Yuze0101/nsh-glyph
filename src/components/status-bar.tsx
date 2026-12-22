import type { JSX } from "nsh";
import { Text, View } from "nsh";

import { ink, repeat, strokes, type Tone } from "../theme";
import { ROW, type } from "../lib/sizes";

/** Status bar item. */
export interface StatusItem {
  /** Item label. */
  label: string;
  /** Item value. */
  value: string;
  /** Value ink. */
  tone?: Tone;
}

/** StatusBar props. */
export interface StatusBarProps {
  /** Items in row order. */
  items: readonly StatusItem[];
  /** Leading mode text in brand ink. */
  mode?: string;
  /** Trailing text. */
  trailing?: string;
  /** Draw the rule above the bar. @default true */
  rule?: boolean;
}

/** Optional top rule, mode segment, items row and trailing text. */
export function StatusBar(props: StatusBarProps) {
  const current = () => strokes();
  return (
    <View style={{ flexDirection: "column" }}>
      <If when={props.rule ?? true}>
        <View style={{ flexDirection: "row" }}>
          <Text
            class="font-mono text-line"
            style={{
              fontSize: type.body,
              lineHeight: ROW,
              flexGrow: 1,
              flexShrink: 1,
              minWidth: 0,
              numberOfLines: 1,
              textOverflow: "clip",
            }}
          >
            {repeat(current().horizontal, 320)}
          </Text>
        </View>
      </If>
      <View style={{ flexDirection: "row", alignItems: "center" }}>
        <If when={props.mode}>
          <Text class="font-mono text-brand font-bold" style={{ fontSize: type.small, lineHeight: ROW }}>
            {` ${props.mode ?? ""} `}
          </Text>
          <Text class="font-mono text-line" style={{ fontSize: type.small, lineHeight: ROW }}>
            {current().vertical}
          </Text>
        </If>
        <View style={{ flexDirection: "row", alignItems: "center", flexGrow: 1, flexShrink: 1, minWidth: 0, columnGap: 12 }}>
          <Each of={props.items} key={(item) => item.label}>
            {(item) => (
              <View style={{ flexDirection: "row", alignItems: "center" }}>
                <Text class="font-mono text-faint" style={{ fontSize: type.micro, lineHeight: ROW }}>
                  {`${item().label} `}
                </Text>
                <Text
                  class={`font-mono ${ink[item().tone ?? "default"]}`}
                  style={{ fontSize: type.small, lineHeight: ROW }}
                >
                  {item().value}
                </Text>
              </View>
            )}
          </Each>
        </View>
        <If when={props.trailing}>
          <Text class="font-mono text-muted-foreground" style={{ fontSize: type.micro, lineHeight: ROW }}>
            {`${props.trailing ?? ""} `}
          </Text>
        </If>
      </View>
    </View>
  );
}

/** Wrapping row of key hints. */
export function StatusKeys(props: { children?: JSX.Element }) {
  return <View style={{ flexDirection: "row", flexWrap: "wrap", columnGap: 12 }}>{props.children}</View>;
}
