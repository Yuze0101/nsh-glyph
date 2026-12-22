import { Text, View } from "nsh";

import { ink } from "../theme";
import { ROW, type } from "../lib/sizes";
import { rowText } from "../lib/text";
import type { Column } from "../lib/text";
import type { GridRow } from "./grid";

/** One row of a grid: the caret, then the cells padded to their columns. */
export function GridLine(props: { row: () => GridRow; columns: readonly Column[]; gap: number; caret: boolean }) {
  return (
    <View style={{ flexDirection: "row" }}>
      <If when={props.caret}>
        <Text
          class={`font-mono ${props.row().active ? "text-brand font-bold" : "text-faint"}`}
          style={{ fontSize: type.small, lineHeight: ROW }}
        >
          {props.row().active ? "▸ " : "  "}
        </Text>
      </If>
      <Text class={`font-mono ${ink[props.row().tone ?? "default"]}`} style={{ fontSize: type.small, lineHeight: ROW }}>
        {rowText(props.row().cells, props.columns, props.gap)}
      </Text>
    </View>
  );
}
