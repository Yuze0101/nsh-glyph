/**
 * nsh-ascii: an interface drawn on a character grid, on every platform NSH
 * runs on.
 *
 * The parts of the grid come from `theme`: the inks, the strokes and the
 * fidelity switch. The components are the ones an operator interface is made
 * of: partitions, rules, labels, keycaps, meters and prompt lines.
 */

export {
  type Fidelity,
  type FrameInk,
  type Marks,
  type Strokes,
  type Tone,
  edge,
  fidelity,
  fill,
  frameInk,
  ink,
  isColoured,
  marks,
  repeat,
  setFidelity,
  surface,
  strokes,
} from "./theme";

export {
  type FrameProps,
  Frame,
  FrameBody,
  FrameBottom,
  FrameEdge,
  FrameTop,
  Line,
} from "./lib/frame";

export { COLUMN, cells, fixed, gap, line, ROW, type } from "./lib/sizes";

export {
  type Align,
  headerText,
  pad,
  rowText,
  tableWidth,
  truncate,
  width,
} from "./lib/text";

export { type PartitionProps, Partition } from "./components/partition";
export { type RuleProps, Rule } from "./components/rule";
export { type LabelProps, Label, LabelFill } from "./components/label";
export { type KeyProps, Key, KeyHints, Caret } from "./components/key";
export { type MeterProps, Meter } from "./components/meter";
export { type StatusProps, Status } from "./components/status";
export { type ActionProps, type ActionVariant, Action, ActionRow } from "./components/action";
export { type SparkProps, Spark } from "./components/spark";
export { type Column, type GridProps, type GridRow, Grid } from "./components/grid";
export { type FieldProps, Field, PromptLine } from "./components/field";
export { type CheckProps, Check, CheckList, checkMark } from "./components/check";
export { type ChoiceProps, Choice, ChoiceGroup, ChoiceRow } from "./components/choice";
export { type TabItem, type TabStripProps, TabPanel, Tabs } from "./components/tabs";
export { type ToggleProps, Switch, SwitchRow } from "./components/switch";
export { type StatusBarProps, type StatusItem, StatusBar, StatusKeys } from "./components/status-bar";
export { type LogEntry, type LogProps, Log, LogLine, LogMessage } from "./components/log";
export { type OutlineProps, Outline, OutlinePane } from "./components/outline";
