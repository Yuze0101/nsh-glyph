import type { JSX } from "nsh";
import { Text, View } from "nsh";

import { COLUMN, ROW, type } from "../lib/sizes";
import { ink, type Tone } from "../theme";

/** One line of a log: when it happened, where, and what it said. */
export interface LogEntry {
  /** The time or the step (`12:04:31`, `#12`), drawn in the faint ink. */
  at?: string;
  /** The source or level (`api`, `warn`), drawn in its own ink. */
  source?: string;
  /** The message itself; it wraps rather than being cut, since a log line is
   * read in full. */
  message: string;
  /** What the line means: a warning takes the warning ink, a failure the
   * danger ink, `faint` a line the reader can skip. */
  tone?: Tone;
  /** The mark in front of the line; by default one for the tone. */
  mark?: string;
}

/** A log's props. */
export interface LogProps {
  /** The entries, oldest first. */
  entries: readonly LogEntry[];
  /** The width of the `at` column in cells; `0` leaves the column out. */
  atWidth?: number;
  /** The width of the `source` column in cells; `0` leaves the column out. */
  sourceWidth?: number;
  /** Whether each line starts with a mark of its tone. */
  marks?: boolean;
  /** A line under the entries: a count, a key. */
  footer?: string;
}

/** The mark a line of each tone carries. */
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

/** One line of a log: its mark, its time and source columns, its message. */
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

/**
 * A block of log lines: time, source, message, one per row, aligned by cells.
 * The shape is the one a terminal gives output, where the message wraps and
 * the columns stay in line; an operator interface reads a log far more often
 * than it reads a card, so this is a first class layout rather than a list of
 * lines the app assembles.
 */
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

/** A log line's message as a paragraph, for a caller drawing its own row. */
export function LogMessage(props: { children?: JSX.Element; tone?: Tone }) {
  return (
    <Text class={`font-mono ${ink[props.tone ?? "default"]}`} style={{ fontSize: type.small, lineHeight: ROW }}>
      {props.children}
    </Text>
  );
}

