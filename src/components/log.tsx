import type { JSX } from "nsh";
import { Text, View } from "nsh";

import { COLUMN, ROW, type } from "../lib/sizes";
import { ink, type Tone } from "../theme";

/** Log entry. */
export interface LogEntry {
  /** Time/step text in the `at` column. */
  at?: string;
  /** Source/level text in the `source` column. */
  source?: string;
  /** Message text; wraps. */
  message: string;
  /** Entry ink. */
  tone?: Tone;
  /** Mark glyph (default from `TONE_MARK`). */
  mark?: string;
}

/** Log props. */
export interface LogProps {
  /** Entries. */
  entries: readonly LogEntry[];
  /** `at` column width in cells; `0` omits it. @default 8 */
  atWidth?: number;
  /** `source` column width in cells; `0` omits it. @default 8 */
  sourceWidth?: number;
  /** Draw the mark column. @default true */
  marks?: boolean;
  /** Footer line. */
  footer?: string;
}

/** Default mark per tone. */
const TONE_MARK: Record<Tone, string> = {
  default: " ",
  muted: " ",
  faint: " ",
  brand: "▸",
  success: "✓",
  warning: "!",
  info: "i",
  danger: "✕",
};

/** One log row with optional mark, `at` and `source` columns. */
export function LogLine(props: { entry: LogEntry; at: number; source: number; marks: boolean }) {
  const tone = () => props.entry.tone ?? "default";
  return (
    <View style={{ flexDirection: "row", alignItems: "flex-start" }}>
      <If when={props.marks}>
        <Text
          class={`font-mono ${ink[tone() === "default" ? "faint" : tone()]}`}
          style={{ fontSize: type.small, lineHeight: ROW, width: 16 }}
        >
          {`${props.entry.mark ?? TONE_MARK[tone()]} `}
        </Text>
      </If>
      <If when={props.at > 0 && Boolean(props.entry.at)}>
        <Text class="font-mono text-faint" style={{ fontSize: type.small, lineHeight: ROW, width: (props.at + 1) * COLUMN }}>
          {`${props.entry.at ?? ""} `}
        </Text>
      </If>
      <If when={props.source > 0 && Boolean(props.entry.source)}>
        <Text
          class={`font-mono ${ink[tone() === "default" ? "muted" : tone()]}`}
          style={{ fontSize: type.small, lineHeight: ROW, width: (props.source + 1) * COLUMN }}
        >
          {`${props.entry.source ?? ""} `}
        </Text>
      </If>
      <Text
        class={`font-mono ${ink[tone()]}`}
        style={{ fontSize: type.small, lineHeight: ROW, flexGrow: 1, flexShrink: 1, minWidth: 0 }}
      >
        {props.entry.message}
      </Text>
    </View>
  );
}

/** Vertical list of `LogLine` rows with optional footer. */
export function Log(props: LogProps) {
  const at = () => props.atWidth ?? 8;
  const source = () => props.sourceWidth ?? 8;
  const marks = () => props.marks ?? true;
  return (
    <View style={{ flexDirection: "column", gap: 0 }}>
      <Each of={props.entries}>
        {(entry) => <LogLine entry={entry()} at={at()} source={source()} marks={marks()} />}
      </Each>
      <If when={props.footer}>
        <Text class="font-mono text-faint" style={{ fontSize: type.micro, lineHeight: ROW }}>
          {props.footer ?? ""}
        </Text>
      </If>
    </View>
  );
}

/** Monospace message line for custom rows. */
export function LogMessage(props: { children?: JSX.Element; tone?: Tone }) {
  return (
    <Text class={`font-mono ${ink[props.tone ?? "default"]}`} style={{ fontSize: type.small, lineHeight: ROW }}>
      {props.children}
    </Text>
  );
}

