import type { JSX } from "nsh";
import { Text, View } from "nsh";

import { ink, type Tone } from "../theme";
import { ROW, type } from "../lib/sizes";
import { headerText, pad, type Align, type Column } from "../lib/text";
import { GridLine } from "./grid-line";

/** Grid row data. */
export interface GridRow {
  /** Cell strings, one per column; truncated with `…`. */
  cells: readonly string[];
  /** Row ink. */
  tone?: Extract<Tone, "default" | "muted" | "faint" | "danger" | "warning" | "success">;
  /** Active row; draws the caret when `caret` is enabled. */
  active?: boolean;
}

/** Grid props. */
export interface GridProps {
  /** Column definitions. */
  columns: readonly Column[];
  /** Rows in display order. */
  rows: readonly GridRow[];
  /** Reserve a caret column. @default true */
  caret?: boolean;
  /** Draw the rule under the header. @default true */
  headerRule?: boolean;
  /** Cells between columns. @default 2 */
  gap?: number;
  /** Footer line. */
  footer?: string;
}

/** Caret column width in cells. */
const CARET = 2;

/** Pads and aligns a cell to its column. */
function cellText(value: string, column: Column): string {
  return pad(value, column.width, column.align as Align | undefined);
}

/** Header rule: `─` per column cell and gap. */
function columnRule(columns: readonly Column[], gapCells: number): string {
  return columns
    .map((column) => "─".repeat(column.width))
    .join("─".repeat(gapCells));
}

/**
 * Table of cell-aligned text: header, optional rule, rows and footer.
 * Truncation uses `…`; the caret is `▸` with a trailing space.
 */
export function Grid(props: GridProps) {
  const gapCells = () => props.gap ?? 2;
  const columns = () => props.columns;
  const showCaret = () => props.caret ?? true;
  const caretWidth = () => (showCaret() ? CARET : 0);
  const rule = () => columnRule(columns(), gapCells());
  return (
    <View style={{ flexDirection: "column" }}>
      <View style={{ flexDirection: "row" }}>
        <If when={showCaret()}>
          <Text class="font-mono text-faint" style={{ fontSize: type.small, lineHeight: ROW }}>
            {"  "}
          </Text>
        </If>
        <Text class="font-mono text-muted-foreground" style={{ fontSize: type.small, lineHeight: ROW }}>
          {headerText(columns(), gapCells())}
        </Text>
      </View>
      <If when={props.headerRule ?? true}>
        <View style={{ flexDirection: "row" }}>
          <If when={showCaret()}>
            <Text class="font-mono text-line" style={{ fontSize: type.small, lineHeight: ROW }}>
              {"  "}
            </Text>
          </If>
          <Text
            class="font-mono text-line"
            style={{
              fontSize: type.small,
              lineHeight: ROW,
              flexGrow: 1,
              flexShrink: 1,
              minWidth: 0,
              numberOfLines: 1,
              textOverflow: "clip",
            }}
          >
            {`${rule()}${"─".repeat(200)}`}
          </Text>
        </View>
      </If>
      <Each of={props.rows}>
        {(row) => (
          <GridLine row={row} columns={props.columns} gap={gapCells()} caret={showCaret()} />
        )}
      </Each>
      <If when={props.footer}>
        <Text class="font-mono text-faint" style={{ fontSize: type.micro, lineHeight: ROW }}>
          {`${" ".repeat(caretWidth())}${props.footer ?? ""}`}
        </Text>
      </If>
    </View>
  );
}

/** Re-export of `tableWidth`. */
export { tableWidth } from "../lib/text";

/** Header cell `Text` wrapper (subpath export only). */
export function GridHead(props: { children?: JSX.Element }) {
  return (
    <Text class="font-mono text-muted-foreground" style={{ fontSize: type.small, lineHeight: ROW }}>
      {props.children}
    </Text>
  );
}

export { cellText };
export type { Column } from "../lib/text";
