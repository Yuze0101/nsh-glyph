import type { JSX } from "nsh";
import { platform, Text, View } from "nsh";
import { Tree, type TreeItem, type TreeProps } from "nsh/base";

import { ink, marks } from "../theme";
import { ROW, type } from "../lib/sizes";

/** Outline props: base tree props plus items and tone. */
export type OutlineProps = Omit<TreeProps, "renderItem" | "itemClass" | "itemStyle"> & {
  /** Tree items. */
  items: TreeItem[];
  /** Label ink. @default "muted" */
  tone?: "default" | "muted" | "faint";
};

/**
 * Wraps `nsh/base` `Tree`. Outside terminals rows draw `marks().caret` for
 * folders; on terminals `renderItem` is omitted so the base tree draws rows.
 */
export function Outline(props: OutlineProps) {
  const labelInk = () => ink[props.tone ?? "muted"];
  return (
    <Tree
      {...props}
      class={props.class ?? "flex-1"}
      itemClass="flex-row items-center"
      itemStyle={{ minHeight: ROW }}
      renderItem={isTerminal ? undefined : (entry) => <OutlineRow entry={entry} labelInk={labelInk()} />}
    />
  );
}

/** Non-terminal outline row. */
function OutlineRow(props: { entry: { depth: number; label: string; folder: boolean; disabled: boolean }; labelInk: string }) {
  return (
    <View style={{ flexDirection: "row", alignItems: "center" }}>
      <Text class="font-mono text-faint" style={{ fontSize: type.small, lineHeight: ROW }}>
        {"  ".repeat(props.entry.depth)}
        {props.entry.folder ? `${marks().caret} ` : "  "}
      </Text>
      <Text
        class={`font-mono ${props.entry.disabled ? "text-faint" : props.labelInk}`}
        style={{ fontSize: type.small, lineHeight: ROW }}
      >
        {props.entry.label}
      </Text>
    </View>
  );
}

/** True on terminal idiom; evaluated at module load. */
const isTerminal = platform.idiom === "terminal";

/** Title and optional meta above children. */
export function OutlinePane(props: { title: string; children?: JSX.Element; meta?: string }) {
  return (
    <View style={{ flexDirection: "column", gap: 0 }}>
      <Text class="font-mono text-foreground font-bold" style={{ fontSize: type.small, lineHeight: ROW }}>
        {props.meta ? `${props.title}  ${props.meta}` : props.title}
      </Text>
      {props.children}
    </View>
  );
}
