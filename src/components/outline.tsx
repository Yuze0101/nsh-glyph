import type { JSX } from "nsh";
import { platform, Text, View } from "nsh";
import { Tree, type TreeItem, type TreeProps } from "nsh/base";

import { ink, marks } from "../theme";
import { ROW, type } from "../lib/sizes";

/** An outline's props: the base tree's, minus the parts this look draws. */
export type OutlineProps = Omit<TreeProps, "renderItem" | "itemClass" | "itemStyle"> & {
  /** The items: each with its id, its label and its children. */
  items: TreeItem[];
  /** The ink of a row's label; `muted` by default so the structure leads. */
  tone?: "default" | "muted" | "faint";
};

/**
 * A tree of items drawn as a terminal draws a file tree: a disclosure mark,
 * the label, one row each, the selected row in the brand's ink. The
 * virtualization, the keyboard (arrows, Home and End, typeahead), the
 * expanded and selected values and the tree role stay in `nsh/base`'s `Tree`;
 * this only says how a row looks outside a terminal, since a terminal already
 * draws its own `▸` and `▾`.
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

/** One row outside a terminal: the disclosure mark, the label. */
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

/** A terminal's `Tree` already draws `▸ ` and `▾ `, two cells a level. */
const isTerminal = platform.idiom === "terminal";

/** The outline's content beside it: a preview pane the app fills. */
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
