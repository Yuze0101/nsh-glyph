import { Text, View } from "nsh";

import { type FrameInk, frameInk, repeat, strokes } from "../theme";
import { ROW, type } from "../lib/sizes";

/** Rule props. */
export interface RuleProps {
  /** Stroke ink. @default "quiet" */
  ink?: FrameInk;
  /** Use `━` instead of the fidelity horizontal stroke. */
  heavy?: boolean;
  /** Label near the leading edge. */
  label?: string;
  /** Meta near the trailing edge. */
  meta?: string;
}

/** Horizontal character rule with optional label and meta. */
export function Rule(props: RuleProps) {
  const current = () => strokes();
  return (
    <View style={{ flexDirection: "row", alignItems: "center" }}>
      <Text class={`font-mono ${frameInk[props.ink ?? "quiet"]}`} style={{ fontSize: type.body, lineHeight: ROW }}>
        {current().horizontal}
      </Text>
      <If when={props.label}>
        <Text class={`font-mono ${frameInk[props.ink ?? "quiet"]}`} style={{ fontSize: type.body, lineHeight: ROW }}>
          {" "}
        </Text>
        <Text class="font-mono text-muted-foreground" style={{ fontSize: type.small, lineHeight: ROW }}>
          {props.label ?? ""}
        </Text>
        <Text class={`font-mono ${frameInk[props.ink ?? "quiet"]}`} style={{ fontSize: type.body, lineHeight: ROW }}>
          {" "}
        </Text>
      </If>
      <Text
        class={`font-mono ${frameInk[props.ink ?? "quiet"]}`}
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
        {repeat(props.heavy ? "━" : current().horizontal, 320)}
      </Text>
      <If when={props.meta}>
        <Text class="font-mono text-faint" style={{ fontSize: type.micro, lineHeight: ROW }}>
          {` ${props.meta ?? ""}`}
        </Text>
      </If>
      <Text class={`font-mono ${frameInk[props.ink ?? "quiet"]}`} style={{ fontSize: type.body, lineHeight: ROW }}>
        {current().horizontal}
      </Text>
    </View>
  );
}
