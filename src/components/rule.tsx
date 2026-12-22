import { Text, View } from "nsh";

import { type FrameInk, frameInk, repeat, strokes } from "../theme";
import { ROW, type } from "../lib/sizes";

/** A rule's props: its ink, whether it is heavy, and the marks at its ends. */
export interface RuleProps {
  /** Which ink the strokes take: a hairline by default. */
  ink?: FrameInk;
  /** The row is filled twice over, for a boundary between whole sections. */
  heavy?: boolean;
  /** A short label set into the rule, left of center (a section's name). */
  label?: string;
  /** A short label at the rule's trailing end. */
  meta?: string;
}

/**
 * A horizontal rule drawn from characters, thinner than a partition and
 * louder than a gap: it separates groups inside a partition (a header from
 * its rows, one block of output from the next) without drawing a box.
 */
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
