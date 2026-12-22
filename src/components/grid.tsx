import type { JSX } from "nsh";
import { Text, View } from "nsh";

import { ink, type Tone } from "../theme";
import { ROW, type } from "../lib/sizes";
import { headerText, pad, type Align, type Column } from "../lib/text";
import { GridLine } from "./grid-line";

/** One row of a grid: its cells in the columns' order, and its state. */
export interface GridRow {
  /** The cells, one per column, as text. A cell the grid truncates is cut
   * with the ellipsis of the active fidelity. */
  cells: readonly string[];
  /** The row's ink: `required` (a fault) is drawn in the danger colour. */
  tone?: Extract<Tone, "default" | "muted" | "faint" | "danger" | "warning" | "success">;
  /** The row is the one the keyboard is on: it gets the caret's column. */
  active?: boolean;
}

/** A grid's props. */
export interface GridProps {
  /** The columns: their titles, widths in cells and where each cell sits. */
  columns: readonly Column[];
  /** The rows, in the order they are read. */
  rows: readonly GridRow[];
  /** The caret's column is drawn in front of the active row; `true` by default. */
  caret?: boolean;
  /** The rule under the header, drawn with the active fidelity's strokes.
   * @default true
   */
  headerRule?: boolean;
  /** The number of cells between two columns, two by default. */
  gap?: number;
  /** A line under the grid: the count, the key that pages it. */
  footer?: string;
}

/** A caret column's width in cells. */
const CARET = 2;

/** A cell's text, truncated and padded to its column, as the grid draws it. */
function cellText(value: string, column: Column): string {
  return pad(value, column.width, column.align as Align | undefined);
}

/** The column rule under the header, one stroke per cell. */
function columnRule(columns: readonly Column[], gapCells: number): string {
  return columns
    .map((column) => "─".repeat(column.width))
    .join("─".repeat(gapCells));
}

/**
 * A table of aligned text: the shape a terminal gives data. Columns are padded
 * by cells (wide characters count two), so a row of Chinese, Japanese or
 * Korean text stays in line, and a row that is too long is cut with the
 * ellipsis of the active fidelity rather than pushing the columns apart.
 *
 * The grid draws text, not widgets: a cell that needs an action is a `Action`
 * in a `GridRow`'s own `render`, or a `Log` line. It is meant for the dense
 * half of an interface, where a desktop toolkit's table would be too heavy.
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

/** A grid's total width in cells, for a caller that has to size the box around it. */
export { tableWidth } from "../lib/text";

/** One cell of a grid's header, exported so a caller can draw its own header row. */
export function GridHead(props: { children?: JSX.Element }) {
  return (
    <Text class="font-mono text-muted-foreground" style={{ fontSize: type.small, lineHeight: ROW }}>
      {props.children}
    </Text>
  );
}

export { cellText };
export type { Column } from "../lib/text";
